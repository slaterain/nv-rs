//! The emitter controllers: `NiPSysEmitterCtlr::Update`, which the scene's controller walk runs for
//! every emitting particle system each frame, works out from its two interpolators (the birth rate, a
//! float; whether the emitter is active, a bool) how many particles were born since the last update
//! and has the emitter emit them with their ages (`EmitParticles`); and the modifier on/off controller
//! (`NiPSysModifierBoolCtlr::Update` with `NiPSysModifierActiveCtlr::SetTargetBoolValue`).
//!
//! **Floats.** The update keeps differences and sums in x87 registers between float stores, so each
//! function is written once over [`Real`] and run at the thread's precision (`Main24`, engine-core's x87 steps, on
//! main; `f64` on the AI threads), the stores rounding to a float; the counts are chopped from the register value as
//! the exe's `FISTP` under a truncating control word does. Floats the exe only moves through the x87
//! are copied with a signalling NaN quieted ([`quiet`]).

// NaN-aware as the exe: a negated comparison takes its branch when the operands are unordered too.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::data::{low16, quiet};
use super::main24::Main24;
use super::{NiTimeController, FAMILY};
use crate::native::{float_precision, Real};
use crate::{anim_keys, animation, draw_f, slot_target};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::fistp_chop;
use engine_core::{args, typed_call, Engine};

/// `NiPSysEmitterCtlr` (Xbox PDB), 0x5c bytes: an `NiPSysModifierCtlr` (an [`NiTimeController`] with
/// the birth-rate interpolator at +0x34, the modifier name +0x38 and the emitter +0x3c), the
/// emitter-active interpolator (+0x40), the last birth-rate interpolator seen (+0x44), the last scaled
/// time (+0x48), the last active state (+0x4c) and the particle ages (`NiTPrimitiveSet<float>`: buffer
/// +0x50, capacity +0x54, size +0x58).
const INTERPOLATOR: u32 = 0x34;
const EMITTER: u32 = 0x3c;
const ACTIVE_INTERPOLATOR: u32 = 0x40;
const LAST_BIRTH_RATE: u32 = 0x44;
const LAST_SCALED_TIME: u32 = 0x48;
const LAST_ACTIVE: u32 = 0x4c;
const AGES: u32 = 0x50;
/// An emitter's life span (`NiPSysEmitter::m_fLifeSpan`, +0x48) and a target system's time (+0xd4).
const EMITTER_LIFE_SPAN: u32 = 0x48;
const TARGET_TIME: u32 = 0xd4;
/// `NiPSysEmitterCtlr`'s and `NiPSysModifierActiveCtlr`'s `NiRTTI` records.
const EMITTER_CTLR_RTTI: u32 = 0x0120_24e8;
const ACTIVE_CTLR_RTTI: u32 = 0x0120_26d0;
/// "No time yet": `-FLT_MAX` as a float (`01015f5c`), the float the scaled time takes for flag 0x20
/// (`01096324`) and `-FLT_MAX` as a double (`010241b0`) the times are compared with.
const NO_TIME: u32 = 0x0101_5f5c;
const NO_TIME_FLAG: u32 = 0x0109_6324;
const NO_TIME_DOUBLE: u32 = 0x0102_41b0;
/// The `NiRTTI` records the blends are tested against: `NiBlendBoolInterpolator`'s (`011f407c`) and
/// `NiBlendFloatInterpolator`'s (`011f3e58`), and the float interpolator's (`011f3738`).
const BLEND_BOOL_RTTI: u32 = 0x011f_407c;
const BLEND_FLOAT_RTTI: u32 = 0x011f_3e58;
const FLOAT_INTERPOLATOR_RTTI: u32 = 0x011f_3738;
/// `NiBlendInterpolator`'s invalid index (the byte at `01096968`).
const INVALID_BLEND_INDEX: u32 = 0x0109_6968;
/// An `NiBlendInterpolator`'s interpolator count (+0x0e), single index (+0x0f), items (+0x14, 0x18
/// bytes each: the interpolator at +0, the update time at +0x14), single interpolator (+0x18) and
/// single time (+0x20).
const BLEND_COUNT: u32 = 0x0e;
const BLEND_SINGLE_INDEX: u32 = 0x0f;
const BLEND_ITEMS: u32 = 0x14;
const BLEND_SINGLE: u32 = 0x18;
const BLEND_SINGLE_TIME: u32 = 0x20;
const BLEND_ITEM_SIZE: u32 = 0x18;
const ITEM_UPDATE_TIME: u32 = 0x14;
/// The interpolator slots: the float update (+0x9c), the bool update (+0xa0), "active" (+0xd4,
/// no words), the channel posed (+0xf4, one word) and the own interpolator (+0xd8).
const SLOT_FLOAT_UPDATE: u32 = 0x9c;
const SLOT_BOOL_UPDATE: u32 = 0xa0;
const SLOT_ACTIVE: u32 = 0xd4;
const SLOT_POSED: u32 = 0xf4;
const SLOT_OWN: u32 = 0xd8;
/// The emitter's `EmitParticles` slot (+0xa4: time, count, ages), the set's reallocation
/// (`00c1beb0`, `thiscall`: the new capacity) and the most particles one step emits (the `u16` at
/// `011ae75c`).
const SLOT_EMIT: u32 = 0xa4;
const SET_REALLOCATE: u32 = 0x00c1_beb0;
const MAX_EMIT: u32 = 0x011a_e75c;
/// `NiBlendInterpolator::ComputeNormalizedWeights` (`00a37260`), which a built-in extender feature
/// may replace (overridable.tsv): always by address.
const COMPUTE_NORMALIZED_WEIGHTS: u32 = 0x00a3_7260;
/// The birth-rate interpolator's keys (`00533000`, `thiscall`: out count, out type, out key size).
const BIRTH_GET_KEYS: u32 = 0x0053_3000;
/// 0.5 (the double at `01011588`).
const HALF: u32 = 0x0101_1588;
/// `NiBoolKey::GenInterp` (`00a29250`, the animation keys family's).
const BOOL_GEN_INTERP: u32 = 0x00a2_9250;
/// The bool controller's target setter (+0xf4 of the controller) and the modifier's `SetActive`
/// (+0x98), its `m_bActive` (+0x14).
const SLOT_SET_TARGET_BOOL: u32 = 0xf4;
const SLOT_SET_ACTIVE: u32 = 0x98;
const MODIFIER_ACTIVE: u32 = 0x14;
/// The most active stretches one update walks.
const MAX_STRETCHES: i32 = 0x14;

/// The word at `at`.
#[inline(always)]
fn word(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}

/// A controller's `Update` (slot +0x94, `thiscall(this, update data)`) done directly when `body`, the
/// function its slot holds, is one of this family's controllers' (the system's update controller, the
/// emitter controller, the modifier on/off controller): true when it ran, false for any other.
pub(crate) fn update_known(e: &mut Engine, controller: u32, body: u32, data: u32) -> bool {
    let (this, data) = (Ptr::new(controller), Ptr::new(data));
    match body {
        0x00c2_71c0 => typed_call!(
            FAMILY,
            0x00c2_71c0,
            super::system::update_ctlr(e, this, data)
        ),
        0x00c1_c630 => typed_call!(FAMILY, 0x00c1_c630, update(e, this, data)),
        0x00c3_2cb0 => typed_call!(FAMILY, 0x00c3_2cb0, bool_ctlr_update(e, this, data)),
        _ => return false,
    }
    true
}

/// A controller's `GetRTTI` (slot +0x08): the emitter controller's and the modifier on/off
/// controller's answered directly when the slot holds them.
pub(crate) fn controller_rtti(e: &mut Engine, controller: u32) -> u32 {
    match slot_target(e, controller, 0x08) {
        0x00c1_c2f0 => typed_call!(
            FAMILY,
            0x00c1_c2f0,
            emitter_ctlr_rtti(e, Ptr::new(controller))
        )
        .addr(),
        0x00c2_9d40 => typed_call!(
            FAMILY,
            0x00c2_9d40,
            active_ctlr_rtti(e, Ptr::new(controller))
        ),
        _ => e.vcall(controller, 0x08, &[]).u32(),
    }
}

/// `FLD dword` of the float at `at`.
#[inline(always)]
fn ld<R: Real>(e: &Engine, at: u32) -> R {
    R::load(e.mem.u32(at))
}

/// Whether the float `bits` compares equal (ordered) to the double "no time yet": `FCOMP double;
/// TEST AH,0x44`.
fn is_no_time(e: &Engine, bits: u32) -> bool {
    f64::from(f32::from_bits(bits)) == f64::from_bits(e.global::<u64>(NO_TIME_DOUBLE))
}

/// An interpolator's float update (slot +0x9c: time, target, out): the animation family's float and
/// blend float interpolators directly when the slot holds them.
fn float_update(e: &mut Engine, interpolator: u32, time: u32, target: u32, out: u32) -> bool {
    let (this, t, at) = (Ptr::new(interpolator), f32::from_bits(time), Ptr::new(out));
    match slot_target(e, interpolator, SLOT_FLOAT_UPDATE) {
        0x00a3_c6d0 => typed_call!(
            animation::FAMILY,
            0x00a3_c6d0,
            animation::interp::float_update(e, this, t, target, at)
        ),
        0x00a4_0810 => typed_call!(
            animation::FAMILY,
            0x00a4_0810,
            animation::blend_float::update(e, this, t, Ptr::new(target), at)
        ),
        _ => e
            .vcall(interpolator, SLOT_FLOAT_UPDATE, &args![time, target, out])
            .bool(),
    }
}

/// An interpolator's bool update (slot +0xa0: time, target, out): the animation family's bool,
/// timeline and blend bool interpolators directly when the slot holds them.
fn bool_update(e: &mut Engine, interpolator: u32, time: u32, target: u32, out: u32) -> bool {
    let (this, t, at) = (Ptr::new(interpolator), f32::from_bits(time), Ptr::new(out));
    match slot_target(e, interpolator, SLOT_BOOL_UPDATE) {
        0x00a5_33c0 => typed_call!(
            animation::FAMILY,
            0x00a5_33c0,
            animation::bools::bool_update(e, this, t, target, at)
        ),
        0x00a5_2d80 => typed_call!(
            animation::FAMILY,
            0x00a5_2d80,
            animation::bools::timeline_update(e, this, t, target, at)
        ),
        0x00a5_6880 => typed_call!(
            animation::FAMILY,
            0x00a5_6880,
            animation::bools::blend_bool_update(e, this, t, target, at)
        ),
        _ => e
            .vcall(interpolator, SLOT_BOOL_UPDATE, &args![time, target, out])
            .bool(),
    }
}

/// An interpolator's "channel posed" (slot +0xf4, one word): the bool interpolator's directly when
/// the slot holds it.
fn channel_posed(e: &mut Engine, interpolator: u32, channel: u32) -> bool {
    if slot_target(e, interpolator, SLOT_POSED) == 0x00a5_30a0 {
        typed_call!(
            animation::FAMILY,
            0x00a5_30a0,
            animation::bools::bool_channel_posed(e, Ptr::new(interpolator), channel)
        )
    } else {
        e.vcall(interpolator, SLOT_POSED, &args![channel]).bool()
    }
}

/// The run-time type test (`0043b300`, the draw family's): whether `object` is of the class of
/// `rtti` or one derived from it.
fn is_kind_of(e: &mut Engine, rtti: u32, object: u32) -> bool {
    typed_call!(
        draw_f::FAMILY,
        0x0043_b300,
        draw_f::helpers::is_kind_of(e, rtti, Ptr::new(object))
    )
}

/// `GetHighestWeightedIndex` (`00a368f0`, the animation family's) of a blend interpolator.
fn highest_weighted(e: &mut Engine, blend: u32) -> u8 {
    typed_call!(
        animation::FAMILY,
        0x00a3_68f0,
        animation::blend_float::highest_weighted_index(e, Ptr::new(blend))
    )
}

/// The update time of `interpolator`'s highest-weighted item when it is a blend of the class of
/// `rtti` (its weights normalized first, `00a37260`, by address), else "no time yet" (as the float's
/// bits).
fn blend_time(e: &mut Engine, rtti: u32, interpolator: u32) -> u32 {
    let mut time = quiet(e.global::<u32>(NO_TIME));
    if is_kind_of(e, rtti, interpolator) {
        // Overridable (kNVSE, overridable.tsv): by address.
        e.call(COMPUTE_NORMALIZED_WEIGHTS, &args![interpolator]);
        let index = highest_weighted(e, interpolator);
        if index != e.global::<u8>(INVALID_BLEND_INDEX) {
            let value = typed_call!(
                FAMILY,
                0x00c1_bb90,
                blend_item_time(e, Ptr::new(interpolator), index)
            );
            time = quiet(value.to_bits());
        }
    }
    time
}

// Typed from 00c1bb90
/// An `NiBlendInterpolator`'s update time of item `index` (`thiscall`, the index byte): the single
/// time (+0x20) when it holds one interpolator and `index` is the single index, else the item's.
pub fn blend_item_time(e: &mut Engine, this: Ptr, index: u8) -> f32 {
    let at = this.addr();
    let bits = if e.mem.u8(at.wrapping_add(BLEND_COUNT)) == 1
        && index == e.mem.u8(at.wrapping_add(BLEND_SINGLE_INDEX))
    {
        word(e, at.wrapping_add(BLEND_SINGLE_TIME))
    } else {
        let items = word(e, at.wrapping_add(BLEND_ITEMS));
        word(
            e,
            items
                .wrapping_add(u32::from(index) * BLEND_ITEM_SIZE)
                .wrapping_add(ITEM_UPDATE_TIME),
        )
    };
    f32::from_bits(quiet(bits))
}

/// The interpolator of a blend's highest-weighted item: the single interpolator when it holds one
/// and that is the index, else the item's; null for the invalid index.
fn highest_weighted_interpolator(e: &mut Engine, blend: u32) -> u32 {
    let index = highest_weighted(e, blend);
    if index == e.global::<u8>(INVALID_BLEND_INDEX) {
        return 0;
    }
    if e.mem.u8(blend.wrapping_add(BLEND_COUNT)) == 1
        && index == e.mem.u8(blend.wrapping_add(BLEND_SINGLE_INDEX))
    {
        return word(e, blend.wrapping_add(BLEND_SINGLE));
    }
    let items = word(e, blend.wrapping_add(BLEND_ITEMS));
    word(e, items.wrapping_add(u32::from(index) * BLEND_ITEM_SIZE))
}

// Typed from 00c1bf90
/// `NiPSysEmitterCtlr::GetEmitterActiveInterpolator` (`thiscall`, no words): the emitter-active
/// interpolator's own interpolator (slot +0xd8) when it answers one; else, for a blend bool
/// interpolator (`00653290`'s cast), the interpolator of its highest-weighted item; else null.
pub fn emitter_active_interpolator(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    let active = word(e, at.wrapping_add(ACTIVE_INTERPOLATOR));
    let own = e.vcall(active, SLOT_OWN, &args![]).u32();
    if own != 0 {
        return Ptr::new(own);
    }
    let active = word(e, at.wrapping_add(ACTIVE_INTERPOLATOR));
    if active == 0 {
        return Ptr::NULL;
    }
    let blend = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3290,
        crate::dispatch::scene::cast(e, Ptr::new(active), BLEND_BOOL_RTTI)
    )
    .addr();
    if blend == 0 {
        return Ptr::NULL;
    }
    Ptr::new(highest_weighted_interpolator(e, blend))
}

// Typed from 00639b60
/// `NiPSysEmitterCtlr::GetBirthRateInterpolator` (`thiscall`, no words; the engine map puts its body
/// in the precipitation unit): the birth-rate interpolator when it is a float interpolator
/// (`00653270`'s cast), else for a blend float interpolator the interpolator of its highest-weighted
/// item (`00495d50`), else null. The `NiPointer`'s value is read through its getter each time.
pub fn birth_rate_interpolator(e: &mut Engine, this: Ptr) -> u32 {
    let slot = this.addr().wrapping_add(INTERPOLATOR);
    // The `NiPointer`'s value through its getter (`00559450`, the leaves family's), as the exe
    // calls it.
    let pointer = |e: &mut Engine| typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    let interpolator = pointer(e);
    let cast = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, FLOAT_INTERPOLATOR_RTTI, interpolator)
    );
    if cast != 0 {
        return cast;
    }
    let interpolator = pointer(e);
    let blend = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, BLEND_FLOAT_RTTI, interpolator)
    );
    if blend == 0 {
        return 0;
    }
    let index = highest_weighted(e, blend);
    if index == e.global::<u8>(INVALID_BLEND_INDEX) {
        return 0;
    }
    e.call(BLEND_GET_INTERPOLATOR, &args![blend, u32::from(index)])
        .u32()
}

/// `NiBlendInterpolator::GetInterpolator` (`00495d50`, `thiscall`, the index word).
const BLEND_GET_INTERPOLATOR: u32 = 0x0049_5d50;

// Typed from 00c1c2f0
/// `NiPSysEmitterCtlr::GetRTTI`: the class's `NiRTTI` record.
pub fn emitter_ctlr_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(EMITTER_CTLR_RTTI)
}

// Typed from 00c29d40
/// `NiPSysModifierActiveCtlr::GetRTTI`: the class's `NiRTTI` record.
pub fn active_ctlr_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    ACTIVE_CTLR_RTTI
}

/// The six float words [`emit`] takes, in its order: the emit time, the current and last times, the
/// window's start and stop, the rate.
type EmitWords = [u32; 6];

/// [`emit`] directly, each float copied through the x87 (a signalling NaN quieted).
fn emit_words(e: &mut Engine, this: Ptr, words: EmitWords) {
    let [time, current, last, start, stop, rate] = words.map(|w| f32::from_bits(quiet(w)));
    typed_call!(
        FAMILY,
        0x00c1_c3c0,
        emit(e, this, time, current, last, start, stop, rate)
    );
}

// Typed from 00c1c3c0
/// `NiPSysEmitterCtlr::EmitParticles` (`thiscall`, `RET 0x18`: the emit time, the current and last
/// times, the window's start and stop, the birth rate). For a positive rate and a window
/// `start < stop` the frame `last .. current` overlaps (`current > start`, `last < stop`): the
/// particles born from `last` (or the start) to `min(current, stop)` are counted (each time from the
/// start, times the rate, chopped, as 16-bit counts, at most the `u16` at `011ae75c`), their ages
/// (`(end - start) - k / rate` for each birth `k`) fill the age set, and the emitter (slot +0xa4)
/// emits them at the emit time.
#[allow(clippy::too_many_arguments)]
pub fn emit(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    current: f32,
    last: f32,
    start: f32,
    stop: f32,
    rate: f32,
) {
    if float_precision() {
        emit_in::<Main24>(
            e,
            this,
            [time, current, last, start, stop, rate].map(f32::to_bits),
        );
    } else {
        emit_in::<f64>(
            e,
            this,
            [time, current, last, start, stop, rate].map(f32::to_bits),
        );
    }
}

fn emit_in<R: Real>(e: &mut Engine, this: Ptr, words: EmitWords) {
    let [time, current, last, start, stop, rate] = words;
    let rate_r = R::load(rate);
    let (start_r, stop_r) = (R::load(start), R::load(stop));
    let (current_r, last_r) = (R::load(current), R::load(last));
    if !(rate_r > R::ZERO) || !(stop_r > start_r) || !(current_r > start_r) || !(last_r < stop_r) {
        return;
    }
    // `FCOM ST2; TEST AH,0x41; JP`: the end is the stop when the current time is past it.
    let end = if current_r > stop_r {
        stop_r
    } else {
        current_r
    };
    let span = (end - start_r).store();
    let begin = if start_r <= last_r {
        (last_r - start_r).store()
    } else {
        0
    };
    // `FMUL ST1; FISTP` under a truncating control word: the register product chopped, its low
    // half kept.
    let born_before = low16(chop(R::load(begin) * rate_r));
    let born_by_end = low16(chop(R::load(span) * rate_r));
    let most = e.global::<u16>(MAX_EMIT);
    let count = born_by_end.wrapping_sub(born_before).min(most);
    let step = (R::ONE / rate_r).store();
    let at = this.addr();
    e.mem.set_u32(at.wrapping_add(AGES + 8), 0);
    let mut birth = u32::from(born_before);
    for _ in 0..count {
        birth = birth.wrapping_add(1);
        let k = R::narrow(f64::from(birth & 0xffff));
        let age = (R::load(span) - R::load(step) * k).store();
        add_age(e, at.wrapping_add(AGES), age);
    }
    let emitter = word(e, at.wrapping_add(EMITTER));
    let ages = word(e, at.wrapping_add(AGES));
    let time = quiet(time);
    let count = u32::from(count);
    if slot_target(e, emitter, SLOT_EMIT) == 0x00c2_20c0 {
        typed_call!(
            FAMILY,
            0x00c2_20c0,
            super::emitters::emit_particles(
                e,
                Ptr::new(emitter),
                f32::from_bits(time),
                count,
                Ptr::new(ages)
            )
        );
    } else {
        e.vcall(emitter, SLOT_EMIT, &args![time, count, ages]);
    }
}

/// `FISTP dword` of a register value under the truncating control word: the integer as a word.
fn chop<R: Real>(value: R) -> u32 {
    u32::from_ne_bytes(fistp_chop(value.wide()).to_ne_bytes())
}

/// The age set's `Add` the update inlines: a full set grows to twice its capacity (or 1) first
/// (`00c1beb0`), then the age goes at the end.
fn add_age(e: &mut Engine, set: u32, age: u32) {
    let capacity = word(e, set.wrapping_add(4));
    if word(e, set.wrapping_add(8)) == capacity {
        let wanted = if capacity > 0 {
            capacity.wrapping_add(capacity)
        } else {
            1
        };
        e.call(SET_REALLOCATE, &args![set, wanted]);
    }
    let size = word(e, set.wrapping_add(8));
    let base = word(e, set);
    e.mem
        .set_u32(base.wrapping_add(size.wrapping_mul(4)), quiet(age));
    e.mem.set_u32(set.wrapping_add(8), size.wrapping_add(1));
}

// Typed from 00c1c630
/// `NiPSysEmitterCtlr::Update` (`thiscall`, the update data, whose first word is the time): a time
/// before the last time resets the last scaled time; with a target and an emitter, flag 0x20 marks
/// the scaled time, a time that ran past the emitter's life span (no cycle bits) becomes the last
/// time, and unless `DontDoUpdate` skips, with both interpolators: the time `t` is the birth-rate
/// blend's highest-weighted update time when either blend has one, else the scaled time; flag 0x20
/// with a new birth-rate interpolator only updates the active state at `t`; otherwise a posed
/// emitter-active interpolator emits from the last scaled time to `t` ([`update_posed`]) and a keyed
/// one walks its active stretches ([`update_keyed`]).
pub fn update(e: &mut Engine, this: Ptr<NiTimeController>, time: Ptr) {
    if float_precision() {
        update_in::<Main24>(e, this, time);
    } else {
        update_in::<f64>(e, this, time);
    }
}

fn update_in<R: Real>(e: &mut Engine, this: Ptr<NiTimeController>, time: Ptr) {
    let at = this.addr();
    let now = |e: &Engine| word(e, time.addr());
    if R::load(now(e)) < R::load(e.get(this, NiTimeController::m_fLastTime)) {
        let no_time = quiet(e.global::<u32>(NO_TIME));
        e.mem.set_u32(at.wrapping_add(LAST_SCALED_TIME), no_time);
    }
    if e.get(this, NiTimeController::m_pkTarget) == 0 {
        return;
    }
    let emitter = word(e, at.wrapping_add(EMITTER));
    if emitter == 0 {
        return;
    }
    let flags = e.get(this, NiTimeController::m_uFlags);
    if flags & 0x20 != 0 {
        let unknown = quiet(e.global::<u32>(NO_TIME_FLAG));
        e.set(this, NiTimeController::m_fScaledTime, unknown);
    }
    let last = e.get(this, NiTimeController::m_fLastTime);
    if !is_no_time(e, last) && flags & 6 == 0 {
        // `FLD time; FSUB last; FLD life; FCOMPP`: the difference in a register.
        let ahead = R::load(now(e)) - R::load(last);
        if ld::<R>(e, emitter.wrapping_add(EMITTER_LIFE_SPAN)) < ahead {
            let moved = quiet(now(e));
            e.set(this, NiTimeController::m_fLastTime, moved);
        }
    }
    let t_now = f32::from_bits(quiet(now(e)));
    if typed_call!(
        animation::FAMILY,
        0x00a3_6250,
        animation::controllers::dont_do_update(e, this.cast(), t_now)
    ) {
        return;
    }
    let active_slot = word(e, at.wrapping_add(ACTIVE_INTERPOLATOR));
    if active_slot == 0 || word(e, at.wrapping_add(INTERPOLATOR)) == 0 {
        return;
    }
    let active_time = blend_time(e, BLEND_BOOL_RTTI, active_slot);
    let active = typed_call!(
        FAMILY,
        0x00c1_bf90,
        emitter_active_interpolator(e, this.cast())
    )
    .addr();
    let active_known = !is_no_time(e, active_time);
    let birth_slot = word(e, at.wrapping_add(INTERPOLATOR));
    let birth_time = blend_time(e, BLEND_FLOAT_RTTI, birth_slot);
    let birth = typed_call!(FAMILY, 0x0063_9b60, birth_rate_interpolator(e, this.cast()));
    let birth_known = !is_no_time(e, birth_time);
    if active == 0 || birth == 0 {
        return;
    }
    let scaled = quiet(e.get(this, NiTimeController::m_fScaledTime));
    let t = if active_known || birth_known {
        quiet(birth_time)
    } else {
        scaled
    };
    if e.mem.u8(at.wrapping_add(8)) & 0x20 != 0
        && word(e, at.wrapping_add(LAST_BIRTH_RATE)) != birth
    {
        let target = e.get(this, NiTimeController::m_pkTarget);
        e.mem.set_u32(at.wrapping_add(LAST_SCALED_TIME), quiet(t));
        bool_update(e, active, quiet(t), target, at.wrapping_add(LAST_ACTIVE));
        e.mem.set_u32(at.wrapping_add(LAST_BIRTH_RATE), birth);
        return;
    }
    // The exe's frame from E-0x48 to E+8 (E: the stack pointer at entry); the words it passes by
    // address live at their offsets in it.
    e.with_stack(0x50, |e, frame| {
        let slot = |offset: i32| {
            frame
                .addr()
                .wrapping_add(0x48u32.wrapping_add_signed(offset))
        };
        e.mem.set_u32(at.wrapping_add(LAST_BIRTH_RATE), birth);
        let keys = typed_call!(
            animation::FAMILY,
            0x00a5_2d20,
            animation::bools::timeline_keys(
                e,
                Ptr::new(active),
                Ptr::new(slot(4)),
                Ptr::new(slot(-4)),
                Ptr::new(slot(-0x30))
            )
        );
        let count = word(e, slot(4));
        if count == 0 && !channel_posed(e, active, count) {
            return;
        }
        if channel_posed(e, active, 0) {
            update_posed::<R>(e, this, active, birth, t, frame);
        } else {
            update_keyed::<R>(e, this, birth, t, keys, count, frame);
        }
    });
}

/// [`update`] with a posed emitter-active interpolator (`frame` the exe's frame): when the active
/// value at time 0 is on, a posed birth rate emits from the last scaled time to `t` (from 0 when the
/// time wrapped); a keyed one emits over its keys, in two stretches when the time wrapped, the rate
/// taken in each stretch's middle.
fn update_posed<R: Real>(
    e: &mut Engine,
    this: Ptr<NiTimeController>,
    active: u32,
    birth: u32,
    t: u32,
    frame: Ptr,
) {
    let slot = |offset: i32| {
        frame
            .addr()
            .wrapping_add(0x48u32.wrapping_add_signed(offset))
    };
    let at = this.addr();
    let target = e.get(this, NiTimeController::m_pkTarget);
    bool_update(e, active, 0, target, slot(4));
    if e.mem.u8(slot(4)) == 0 {
        return;
    }
    let mut previous = quiet(word(e, at.wrapping_add(LAST_SCALED_TIME)));
    let target = e.get(this, NiTimeController::m_pkTarget);
    let system_time = quiet(word(e, target.wrapping_add(TARGET_TIME)));
    e.mem.set_u32(at.wrapping_add(LAST_SCALED_TIME), quiet(t));
    if e.vcall(birth, SLOT_POSED, &args![0u32]).bool() {
        let mut delta = (R::load(t) - R::load(previous)).store();
        if R::load(previous) > R::load(t) {
            previous = 0;
            delta = quiet(t);
        }
        let target = e.get(this, NiTimeController::m_pkTarget);
        if !float_update(e, birth, 0, target, slot(-0x30)) {
            return;
        }
        let rate = word(e, slot(-0x30));
        let emit_time = (R::load(delta) + R::load(system_time)).store();
        emit_words(e, this.cast(), [emit_time, t, previous, 0, t, rate]);
        return;
    }
    let keys = e
        .call(
            BIRTH_GET_KEYS,
            &args![birth, slot(-4), slot(-0x10), slot(-0x41)],
        )
        .u32();
    let size = u32::from(e.mem.u8(slot(-0x41)));
    let count = word(e, slot(-4));
    let first_time = quiet(word(e, keys));
    let last_time = quiet(word(
        e,
        keys.wrapping_add(count.wrapping_sub(1).wrapping_mul(size)),
    ));
    let half = R::narrow(e.global::<f64>(HALF));
    // What the first stretch adds to the second one's emit time (0 unless the time wrapped).
    let mut offset = 0;
    if R::load(t) < R::load(previous) {
        let stretch = R::load(last_time) - R::load(previous);
        let middle = (R::load(previous) + stretch * half).store();
        let target = e.get(this, NiTimeController::m_pkTarget);
        float_update(e, birth, quiet(middle), target, slot(-0x30));
        offset = stretch.store();
        let rate = word(e, slot(-0x30));
        let emit_time = (R::load(offset) + R::load(system_time)).store();
        emit_words(
            e,
            this.cast(),
            [emit_time, last_time, previous, first_time, last_time, rate],
        );
        previous = quiet(word(e, keys));
    }
    let stretch = R::load(t) - R::load(previous);
    let middle = (R::load(previous) + stretch * half).store();
    let target = e.get(this, NiTimeController::m_pkTarget);
    float_update(e, birth, quiet(middle), target, slot(-0x30));
    let rate = word(e, slot(-0x30));
    let emit_time = (R::load(system_time) + stretch + R::load(offset)).store();
    emit_words(
        e,
        this.cast(),
        [emit_time, t, previous, first_time, t, rate],
    );
}

/// The middle of `start .. end` as the update computes it: `0.5 * (end - start) + start`, stored.
fn middle<R: Real>(start: u32, end: u32, half: R) -> u32 {
    (half * (R::load(end) - R::load(start)) + R::load(start)).store()
}

/// [`update`] walking the emitter-active keys (`frame` the exe's frame): from the last scaled time
/// to `t`, at most 20 stretches, each active stretch emitted with the birth rate in its middle (or at
/// `t`); a wrapped time adds the controller's key range to the target's time.
fn update_keyed<R: Real>(
    e: &mut Engine,
    this: Ptr<NiTimeController>,
    birth: u32,
    t: u32,
    keys: u32,
    count: u32,
    frame: Ptr,
) {
    let slot = |offset: i32| {
        frame
            .addr()
            .wrapping_add(0x48u32.wrapping_add_signed(offset))
    };
    let at = this.addr();
    e.mem.set_u32(slot(-8), 0);
    // `NiBoolKey::GenInterp` (`00a29250`, cdecl) with the exe's six words (the key size is the whole
    // frame word the keys' getter wrote a byte of): in place when the animation keys family is
    // direct, else by address.
    let gen_interp = |e: &mut Engine, time: u32| {
        let words = [
            quiet(time),
            keys,
            word(e, slot(-4)),
            count,
            slot(-8),
            word(e, slot(-0x30)),
        ];
        if anim_keys::runs_in_place(e, BOOL_GEN_INTERP, &words) {
            let [time, keys, kind, count, last, size] = words;
            anim_keys::bool_keys::gen_interp_at(
                e,
                f32::from_bits(time),
                keys,
                kind,
                count,
                last,
                size,
            )
        } else {
            e.call(BOOL_GEN_INTERP, &words).u8()
        }
    };
    let now_active = gen_interp(e, t);
    let last_scaled = word(e, at.wrapping_add(LAST_SCALED_TIME));
    if is_no_time(e, last_scaled) {
        e.mem.set_u32(at.wrapping_add(LAST_SCALED_TIME), quiet(t));
        e.mem.set_u8(at.wrapping_add(LAST_ACTIVE), now_active);
        return;
    }
    let mut previous = quiet(last_scaled);
    let mut previous_active = e.mem.u8(at.wrapping_add(LAST_ACTIVE));
    e.mem.set_u8(at.wrapping_add(LAST_ACTIVE), now_active);
    e.mem.set_u32(at.wrapping_add(LAST_SCALED_TIME), quiet(t));
    let size = u32::from(e.mem.u8(slot(-0x30)));
    let key_at = |i: u32| keys.wrapping_add(i.wrapping_mul(size));
    let key_time = |e: &Engine, i: u32| R::load(word(e, key_at(i)));
    let key_on = |e: &Engine, i: u32| e.mem.u8(key_at(i).wrapping_add(4)) != 0;
    let half = R::narrow(e.global::<f64>(HALF));
    let now = R::load(t);
    for _ in 0..MAX_STRETCHES {
        let current = R::load(previous);
        let wrapped = current > now;
        let start = if previous_active != 0 {
            // Back from the last key: one past the last inactive key at or before the current time.
            let mut i = count;
            while i > 0 && !(key_time(e, i - 1) <= current && !key_on(e, i - 1)) {
                i -= 1;
            }
            i
        } else {
            let first_on = (0..count).find(|&i| {
                let k = key_time(e, i);
                k > current && (wrapped || k <= now) && key_on(e, i)
            });
            match first_on {
                Some(i) => i,
                None if !wrapped => return,
                None => match (0..count).find(|&i| key_time(e, i) < now && key_on(e, i)) {
                    Some(i) => i,
                    None => return,
                },
            }
        };
        let mut end = start;
        if start < count {
            while key_on(e, end) {
                end += 1;
                if end >= count {
                    break;
                }
            }
        }
        if end == count {
            end = end.wrapping_sub(1);
        }
        let end_time = key_time(e, end);
        let start_bits = quiet(word(e, key_at(start)));
        let end_bits = quiet(word(e, key_at(end)));
        let (emit_current, emit_last, from, to, sample);
        if wrapped {
            if end_time > current {
                emit_current = quiet(word(e, key_at(count.wrapping_sub(1))));
                emit_last = previous;
                from = start_bits;
                to = end_bits;
                sample = middle(from, to, half);
            } else {
                emit_current = quiet(t);
                emit_last = quiet(word(e, keys));
                from = start_bits;
                to = if R::load(end_bits) < now {
                    end_bits
                } else {
                    quiet(t)
                };
                sample = middle(from, to, half);
            }
        } else if end_time < now {
            emit_current = end_bits;
            emit_last = previous;
            from = start_bits;
            to = end_bits;
            sample = middle(from, to, half);
        } else {
            emit_current = quiet(t);
            emit_last = previous;
            from = start_bits;
            to = end_bits;
            sample = quiet(t);
        }
        let target = e.get(this, NiTimeController::m_pkTarget);
        float_update(e, birth, quiet(sample), target, slot(-0x20));
        let target = e.get(this, NiTimeController::m_pkTarget);
        let mut emit_base = quiet(word(e, target.wrapping_add(TARGET_TIME)));
        if wrapped {
            let high = e.get(this, NiTimeController::m_fHiKeyTime);
            let low = e.get(this, NiTimeController::m_fLoKeyTime);
            let range = R::load(high) - R::load(low);
            emit_base = (range + R::load(emit_base)).store();
        }
        let rate = word(e, slot(-0x20));
        let emit_time = (R::load(emit_base) + now - R::load(previous)).store();
        emit_words(
            e,
            this.cast(),
            [emit_time, emit_current, emit_last, from, to, rate],
        );
        if !(now > key_time(e, end)) {
            return;
        }
        previous = quiet(emit_current);
        previous_active = gen_interp(e, emit_current);
    }
}

// Typed from 00c32cb0
/// `NiPSysModifierBoolCtlr::Update` (`thiscall`, the update data): flag 0x20 makes the scaled time
/// the float at `01096324`; otherwise, when `DontDoUpdate` skips the time, it goes on only with an
/// interpolator whose slot +0xd4 answers true. Then the interpolator's bool update (the scaled time,
/// the target, the stack word that held the argument) runs, and when it answers true that word (the
/// bool in its low byte) goes to `SetTargetBoolValue` (slot +0xf4).
pub fn bool_ctlr_update(e: &mut Engine, this: Ptr<NiTimeController>, time: Ptr) {
    let at = this.addr();
    if e.get(this, NiTimeController::m_uFlags) & 0x20 != 0 {
        let unset = quiet(e.global::<u32>(NO_TIME_FLAG));
        e.set(this, NiTimeController::m_fScaledTime, unset);
    } else {
        let now = f32::from_bits(quiet(word(e, time.addr())));
        if typed_call!(
            animation::FAMILY,
            0x00a3_6250,
            animation::controllers::dont_do_update(e, this.cast(), now)
        ) {
            let interpolator = word(e, at.wrapping_add(INTERPOLATOR));
            if interpolator == 0 || !e.vcall(interpolator, SLOT_ACTIVE, &args![]).bool() {
                return;
            }
        }
    }
    let interpolator = word(e, at.wrapping_add(INTERPOLATOR));
    if interpolator == 0 {
        return;
    }
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), time.addr());
        let scaled = quiet(e.get(this, NiTimeController::m_fScaledTime));
        let target = e.get(this, NiTimeController::m_pkTarget);
        if bool_update(e, interpolator, scaled, target, value.addr()) {
            let value = word(e, value.addr());
            if slot_target(e, at, SLOT_SET_TARGET_BOOL) == 0x00c2_9d60 {
                typed_call!(FAMILY, 0x00c2_9d60, set_target_bool(e, this.cast(), value));
            } else {
                e.vcall(at, SLOT_SET_TARGET_BOOL, &args![value]);
            }
        }
    });
}

// Typed from 00c29d60
/// `NiPSysModifierActiveCtlr::SetTargetBoolValue` (`thiscall`, the value word): when its low byte
/// differs from the modifier's `m_bActive`, the modifier's `SetActive` (slot +0x98) with the whole
/// word (a tail jump in the exe). The modifier is not checked for null.
pub fn set_target_bool(e: &mut Engine, this: Ptr, value: u32) {
    let modifier = word(e, this.addr().wrapping_add(EMITTER));
    if e.mem.u8(modifier.wrapping_add(MODIFIER_ACTIVE)) == value.to_le_bytes()[0] {
        return;
    }
    e.vcall(modifier, SLOT_SET_ACTIVE, &args![value]);
}
