//! The visibility animations (the Xbox PDB's `NiVisController`, `NiBoolInterpolator`,
//! `NiBoolTimelineInterpolator` and `NiBlendBoolInterpolator` source units): an object shown or
//! hidden by its animation each frame, the bool from bool keys (`NiBoolKey::GenInterp`, the
//! animation keys family's, in place when that family is direct), from a timeline that also catches
//! a toggle the frame stepped over, or from a weighted vote of several interpolators. The controller
//! and the blend call an interpolator's bool update directly when its slot holds one of these, else
//! through the vtable. The vote's weights are summed at the running thread's precision ([`Real`]).
//!
//! Fields as the code reads them (Xbox PDB): `NiBoolInterpolator`'s last time (+8), value byte
//! (+0xc), data (+0x10: count +8, keys +0xc, type +0x10, key size +0x14) and last index (+0x14);
//! `NiBoolTimelineInterpolator`'s the same, then its previous index (+0x18) and previous value
//! (+0x1c); `NiBlendBoolInterpolator`'s blend fields (as the point blend's) and value byte (+0x30);
//! an object's flags (+0x30, bit 0 hidden).

use super::colors::controller_start;
use super::FAMILY;
use crate::anim_keys::{bool_keys, runs_in_place};
use crate::native::{float_precision, Real};
use crate::slot_target;
use core::cmp::Ordering;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The byte that marks an unset bool (`0109a914`): read where it is.
const INVALID_BOOL: u32 = 0x0109_a914;
/// The "no value" time (`0109696c`, `-FLT_MAX`).
const NO_TIME: f32 = f32::MIN;
/// `NiBoolKey::GenInterp`, the animation keys family's.
const BOOL_GEN_INTERP: u32 = 0x00a2_9250;
/// `NiBlendInterpolator::ComputeNormalizedWeights` (`00a37260`): kNVSE hooks it, so by address.
const COMPUTE_NORMALIZED_WEIGHTS: u32 = 0x00a3_7260;
/// An interpolator's bool update (slot +0xa0, `(time, target, &value)`).
const SLOT_BOOL_UPDATE: u32 = 0xa0;
/// `NiBlendBoolInterpolator::ms_RTTI`.
const BLEND_BOOL_RTTI: u32 = 0x011f_407c;

/// The bool interpolators' fields.
const LAST_TIME: u32 = 8;
const VALUE: u32 = 0xc;
const DATA: u32 = 0x10;
const LAST_INDEX: u32 = 0x14;
const PREVIOUS_INDEX: u32 = 0x18;
const PREVIOUS_VALUE: u32 = 0x1c;

/// The word at `at`.
#[inline(always)]
fn word(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}

/// The unset bool byte.
fn invalid(e: &Engine) -> u8 {
    e.mem.u8(INVALID_BOOL)
}

/// An interpolator's bool update (slot +0xa0): the bool, timeline or blend bool interpolator's
/// directly when the slot holds it, any other through the vtable.
fn bool_slot(e: &mut Engine, interpolator: u32, time: u32, target: u32, out: u32) -> bool {
    let (this, t, out_ptr) = (Ptr::new(interpolator), f32::from_bits(time), Ptr::new(out));
    match slot_target(e, interpolator, SLOT_BOOL_UPDATE) {
        0x00a5_33c0 => typed_call!(
            FAMILY,
            0x00a5_33c0,
            bool_update(e, this, t, target, out_ptr)
        ),
        0x00a5_2d80 => typed_call!(
            FAMILY,
            0x00a5_2d80,
            timeline_update(e, this, t, target, out_ptr)
        ),
        0x00a5_6880 => typed_call!(
            FAMILY,
            0x00a5_6880,
            blend_bool_update(e, this, t, target, out_ptr)
        ),
        _ => e
            .vcall(interpolator, SLOT_BOOL_UPDATE, &args![time, target, out])
            .bool(),
    }
}

/// The bool keys' value (`NiBoolKey::GenInterp` with the exe's words: in place when the animation
/// keys family is direct, else by address).
fn bool_keys_value(e: &mut Engine, words: [u32; 6]) -> u8 {
    let [time, keys, key_type, count, last_index, size] = words;
    if runs_in_place(e, BOOL_GEN_INTERP, &words) {
        let time = f32::from_bits(time);
        bool_keys::gen_interp_at(e, time, keys, key_type, count, last_index, size)
    } else {
        e.call(BOOL_GEN_INTERP, &words).u8()
    }
}

/// The value byte reported: the unset byte clears `out` and answers false, any other writes
/// whether it is non-zero and answers true.
fn report(e: &mut Engine, value: u8, out: u32) -> bool {
    if value == invalid(e) {
        e.mem.set_u8(out, 0);
        return false;
    }
    e.mem.set_u8(out, u8::from(value != 0));
    true
}

// Typed from 00a533c0
/// `NiBoolInterpolator::Update` (Xbox PDB; `thiscall(this, time, target, &value)`, `RET 0xc`; the
/// target is not read): at the last time the kept value is reported. Otherwise, with data holding
/// keys, the value becomes `NiBoolKey::GenInterp`'s (as a bool; the key size word the exe pushes is
/// the stack word that held `this` with its low byte replaced). An unset value reports false and
/// leaves the time; any other is reported and the time (moved through the x87) kept.
pub fn bool_update(e: &mut Engine, this: Ptr, time: f32, _target: u32, out: Ptr) -> bool {
    let t = this.addr();
    if time == f32::from_bits(word(e, t.wrapping_add(LAST_TIME))) {
        let value = e.mem.u8(t.wrapping_add(VALUE));
        return report(e, value, out.addr());
    }
    let time_bits = x87_quiet_bits(time.to_bits());
    let data = word(e, t.wrapping_add(DATA));
    if data != 0 {
        let count = word(e, data.wrapping_add(8));
        let size = e.mem.u8(data.wrapping_add(0x14));
        let key_type = word(e, data.wrapping_add(0x10));
        let keys = word(e, data.wrapping_add(0xc));
        if count != 0 {
            let size_word = (t & 0xffff_ff00) | u32::from(size);
            let index_at = t.wrapping_add(LAST_INDEX);
            let words = [time_bits, keys, key_type, count, index_at, size_word];
            let value = bool_keys_value(e, words);
            e.mem.set_u8(t.wrapping_add(VALUE), u8::from(value != 0));
        }
    }
    let value = e.mem.u8(t.wrapping_add(VALUE));
    if !report(e, value, out.addr()) {
        return false;
    }
    e.mem.set_u32(t.wrapping_add(LAST_TIME), time_bits);
    true
}

// Typed from 00a530a0
/// `NiBoolInterpolator::GetChannelPosed` (Xbox PDB; `thiscall`, one word, the channel, not read):
/// true when the interpolator has no data and its value is set.
pub fn bool_channel_posed(e: &mut Engine, this: Ptr, _channel: u32) -> bool {
    let t = this.addr();
    if word(e, t.wrapping_add(DATA)) != 0 {
        return false;
    }
    e.mem.u8(t.wrapping_add(VALUE)) != invalid(e)
}

// Typed from 00a52d20
/// The bool timeline interpolator's keys (no engine-map name; `thiscall(this, &count, &type,
/// &size)`): with bool data its key count, key type and key size byte stored and its keys answered;
/// without, the three cleared and 0 answered.
pub fn timeline_keys(e: &mut Engine, this: Ptr, count: Ptr, kind: Ptr, size: Ptr) -> u32 {
    let data = word(e, this.addr().wrapping_add(DATA));
    if data == 0 {
        e.mem.set_u32(count.addr(), 0);
        e.mem.set_u32(kind.addr(), 0);
        e.mem.set_u8(size.addr(), 0);
        return 0;
    }
    let n = word(e, data.wrapping_add(8));
    e.mem.set_u32(count.addr(), n);
    let key_type = word(e, data.wrapping_add(0x10));
    e.mem.set_u32(kind.addr(), key_type);
    let key_size = e.mem.u8(data.wrapping_add(0x14));
    e.mem.set_u8(size.addr(), key_size);
    word(e, data.wrapping_add(0xc))
}

/// Whether a key in `from..to` (and below `count`) holds `wanted`.
fn holds(e: &Engine, keys: u32, size: u32, from: u32, to: u32, count: u32, wanted: u8) -> bool {
    let mut i = from;
    while i < to && i < count {
        if e.mem
            .u8(size.wrapping_mul(i).wrapping_add(keys).wrapping_add(4))
            == wanted
        {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

// Typed from 00a52d80
/// `NiBoolTimelineInterpolator::Update` (Xbox PDB; `thiscall(this, time, target, &value)`, `RET
/// 0xc`; the target is not read): at the last time the kept value is reported. Otherwise, with data
/// holding keys, the last index is kept as the previous one and `NiBoolKey::GenInterp` gives the new
/// value. When that equals the previous value, the keys passed over since the previous index are
/// searched for the opposite value (a toggle the frame stepped over): from the previous index + 1
/// up to the new index when the index moved forward or stayed, otherwise to the last key and then,
/// from 0, up to the new index; one found makes the value the opposite. The value byte becomes
/// whether that is non-zero, the previous value `GenInterp`'s. Then the value is reported, and a set
/// one keeps the time (moved through the x87).
pub fn timeline_update(e: &mut Engine, this: Ptr, time: f32, _target: u32, out: Ptr) -> bool {
    let t = this.addr();
    let time_bits = x87_quiet_bits(time.to_bits());
    if time == f32::from_bits(word(e, t.wrapping_add(LAST_TIME))) {
        let value = e.mem.u8(t.wrapping_add(VALUE));
        return report(e, value, out.addr());
    }
    let data = word(e, t.wrapping_add(DATA));
    if data != 0 {
        let size = u32::from(e.mem.u8(data.wrapping_add(0x14)));
        let key_type = word(e, data.wrapping_add(0x10));
        let keys = word(e, data.wrapping_add(0xc));
        let count = word(e, data.wrapping_add(8));
        if count != 0 {
            let last_index = word(e, t.wrapping_add(LAST_INDEX));
            e.mem.set_u32(t.wrapping_add(PREVIOUS_INDEX), last_index);
            let index_at = t.wrapping_add(LAST_INDEX);
            let value = bool_keys_value(e, [time_bits, keys, key_type, count, index_at, size]);
            let index = word(e, index_at);
            let mut result = value;
            if value == e.mem.u8(t.wrapping_add(PREVIOUS_VALUE)) {
                let previous = word(e, t.wrapping_add(PREVIOUS_INDEX));
                let opposite = u8::from(value == 0);
                let next = previous.wrapping_add(1);
                let found = if previous == index || next <= index {
                    holds(e, keys, size, next, index, count, opposite)
                } else {
                    holds(e, keys, size, next, u32::MAX, count, opposite)
                        || (value != opposite && holds(e, keys, size, 0, index, u32::MAX, opposite))
                };
                if found {
                    result = opposite;
                }
            }
            e.mem.set_u8(t.wrapping_add(VALUE), u8::from(result != 0));
            e.mem.set_u8(t.wrapping_add(PREVIOUS_VALUE), value);
        }
    }
    let value = e.mem.u8(t.wrapping_add(VALUE));
    if !report(e, value, out.addr()) {
        return false;
    }
    e.mem.set_u32(t.wrapping_add(LAST_TIME), time_bits);
    true
}

/// The blend bool interpolator's fields (the blend's, then its value byte).
const BLEND_FLAGS: u32 = 0xc;
const ARRAY_SIZE: u32 = 0xd;
const INTERP_COUNT: u32 = 0xe;
const ITEMS: u32 = 0x14;
const SINGLE_INTERPOLATOR: u32 = 0x18;
const SINGLE_TIME: u32 = 0x20;
const BLEND_VALUE: u32 = 0x30;
const ITEM_SIZE: u32 = 0x18;
const ITEM_WEIGHT: u32 = 8;
const ITEM_TIME: u32 = 0x14;
const MANAGER_CONTROLLED: u8 = 1;

// Typed from 00a56620
/// `NiBlendBoolInterpolator::GetRTTI` (Xbox PDB): the class's `NiRTTI` record.
pub fn blend_bool_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(BLEND_BOOL_RTTI)
}

// Typed from 00a566a0
/// `NiBlendBoolInterpolator::StoreSingleValue` (Xbox PDB; `thiscall(this, time, target, &value)`):
/// the single interpolator's bool at `time` (the single time when manager controlled, moved through
/// the x87). At the "no value" time: false, nothing written. Otherwise the single interpolator's
/// bool update (slot +0xa0) writes `out`; when it gives one the value byte becomes it (true), else
/// `out` is cleared and the value becomes the unset byte (false).
pub fn blend_bool_store_single(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    target: u32,
    out: Ptr,
) -> bool {
    let t = this.addr();
    let mut time_bits = time.to_bits();
    if e.mem.u8(t.wrapping_add(BLEND_FLAGS)) & MANAGER_CONTROLLED != 0 {
        time_bits = x87_quiet_bits(word(e, t.wrapping_add(SINGLE_TIME)));
    }
    if f32::from_bits(time_bits) == NO_TIME {
        return false;
    }
    let single = word(e, t.wrapping_add(SINGLE_INTERPOLATOR));
    if bool_slot(e, single, x87_quiet_bits(time_bits), target, out.addr()) {
        let value = e.mem.u8(out.addr());
        e.mem.set_u8(t.wrapping_add(BLEND_VALUE), value);
        return true;
    }
    e.mem.set_u8(out.addr(), 0);
    let unset = invalid(e);
    e.mem.set_u8(t.wrapping_add(BLEND_VALUE), unset);
    false
}

/// The vote at precision `R` (see [`blend_bool_blend_values`]).
fn vote<R: Real>(e: &mut Engine, this: Ptr, time: f32, target: u32, out: Ptr) -> bool {
    let t = this.addr();
    let mut sum = R::ZERO;
    let mut total = R::ONE;
    let mut valid = false;
    let weight_at = |e: &Engine, item: u32| R::load(word(e, item.wrapping_add(ITEM_WEIGHT)));
    e.with_stack(4, |e, value| {
        let value = value.addr();
        // The exe hands the address of its `target` argument's stack slot.
        e.mem.set_u32(value, target);
        let mut index = 0u8;
        while index < e.mem.u8(t.wrapping_add(ARRAY_SIZE)) {
            let offset = u32::from(index) * ITEM_SIZE;
            index = index.wrapping_add(1);
            let item = word(e, t.wrapping_add(ITEMS)).wrapping_add(offset);
            let interpolator = word(e, item);
            // Not above zero, NaN included.
            if interpolator == 0
                || f32::from_bits(word(e, item.wrapping_add(ITEM_WEIGHT))).partial_cmp(&0.0)
                    != Some(Ordering::Greater)
            {
                continue;
            }
            let mut time_bits = x87_quiet_bits(time.to_bits());
            if e.mem.u8(t.wrapping_add(BLEND_FLAGS)) & MANAGER_CONTROLLED != 0 {
                time_bits = x87_quiet_bits(word(e, item.wrapping_add(ITEM_TIME)));
            }
            if f32::from_bits(time_bits) == NO_TIME {
                total = R::load((total - weight_at(e, item)).store());
                continue;
            }
            let gave = bool_slot(e, interpolator, time_bits, target, value);
            let item = word(e, t.wrapping_add(ITEMS)).wrapping_add(offset);
            let weight = weight_at(e, item);
            if gave {
                valid = true;
                let flag = R::narrow(f64::from(e.mem.u8(value)));
                sum = R::load((weight * flag + sum).store());
            } else {
                total = R::load((total - weight).store());
            }
        }
    });
    if !valid {
        e.mem.set_u8(out.addr(), 0);
        let unset = invalid(e);
        e.mem.set_u8(t.wrapping_add(BLEND_VALUE), unset);
        return false;
    }
    let ratio = (sum / total).store();
    // Not below one half, NaN included.
    let result = u8::from(f32::from_bits(ratio).partial_cmp(&0.5) != Some(Ordering::Less));
    e.mem.set_u8(t.wrapping_add(BLEND_VALUE), result);
    e.mem.set_u8(out.addr(), result);
    true
}

// Typed from 00a56710
/// `NiBlendBoolInterpolator::BlendValues` (Xbox PDB; `thiscall(this, time, target, &value)`): the
/// weighted vote of the items' bools. The sum starts at 0 and the total at 1. Each item with an
/// interpolator and a weight above 0 (NaN not) at the "no value" time (its own when manager
/// controlled) takes its weight off the total; otherwise its bool update (slot +0xa0, into the stack
/// slot of the `target` argument) adds weight times the bool's byte to the sum, or, without a bool,
/// takes the weight off the total. Without any bool: `out` cleared, the value the unset byte, false.
/// Otherwise `sum / total` (a float) not below 0.5 (or unordered) is true, below false, as both the
/// value and `out`; the answer is true. At the running thread's precision.
pub fn blend_bool_blend_values(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    target: u32,
    out: Ptr,
) -> bool {
    if float_precision() {
        vote::<f32>(e, this, time, target, out)
    } else {
        vote::<f64>(e, this, time, target, out)
    }
}

// Typed from 00a56880
/// `NiBlendBoolInterpolator::Update` (Xbox PDB; `thiscall(this, time, target, &value)`, `RET 0xc`):
/// with one interpolator [`blend_bool_store_single`], with more `ComputeNormalizedWeights` (by
/// address) then [`blend_bool_blend_values`], with none nothing (false); the time (moved through
/// the x87) becomes the last time in every case.
pub fn blend_bool_update(e: &mut Engine, this: Ptr, time: f32, target: u32, out: Ptr) -> bool {
    let t = this.addr();
    let count = e.mem.u8(t.wrapping_add(INTERP_COUNT));
    let time_bits = x87_quiet_bits(time.to_bits());
    let quiet = f32::from_bits(time_bits);
    let answer = if count == 1 {
        typed_call!(
            FAMILY,
            0x00a5_66a0,
            blend_bool_store_single(e, this, quiet, target, out)
        )
    } else if count > 0 {
        e.call(COMPUTE_NORMALIZED_WEIGHTS, &args![this]);
        typed_call!(
            FAMILY,
            0x00a5_6710,
            blend_bool_blend_values(e, this, quiet, target, out)
        )
    } else {
        false
    };
    e.mem.set_u32(t.wrapping_add(LAST_TIME), time_bits);
    answer
}

/// A visibility target's flags (bit 0: hidden).
const OBJECT_FLAGS: u32 = 0x30;
/// The time controller's scaled time and target.
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;

// Typed from 00a44e10
/// `NiVisController::Update` (Xbox PDB; `thiscall(this, update data)`, `RET 4`): the time
/// controllers' start (forced time, `DontDoUpdate`, the interpolator's +0xd4), then the
/// interpolator's bool update (slot +0xa0) with the scaled time, the target and the argument's own
/// stack word (holding the update data's address); when it gives a bool, the target's hidden bit
/// (flags bit 0) is cleared for true and set for false, and when it was set and the bool is true
/// the byte at `update + 8` is set.
pub fn vis_update(e: &mut Engine, this: Ptr, update: Ptr) {
    let t = this.addr();
    let Some(interpolator) = controller_start(e, this, update) else {
        return;
    };
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, update.addr());
        let time = x87_quiet_bits(word(e, t.wrapping_add(SCALED_TIME)));
        let target = word(e, t.wrapping_add(TARGET));
        if !bool_slot(e, interpolator, time, target, slot) {
            return;
        }
        let target = word(e, t.wrapping_add(TARGET));
        let was_hidden = e.mem.u8(target.wrapping_add(OBJECT_FLAGS)) & 1 != 0;
        let flags = word(e, target.wrapping_add(OBJECT_FLAGS));
        let shown = e.mem.u8(slot) != 0;
        let flags = if shown { flags & !1 } else { flags | 1 };
        e.mem.set_u32(target.wrapping_add(OBJECT_FLAGS), flags);
        if was_hidden && shown {
            e.mem.set_u8(update.addr().wrapping_add(8), 1);
        }
    });
}
