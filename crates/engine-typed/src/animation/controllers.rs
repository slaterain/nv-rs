//! The controllers' per-frame updates: `NiTimeController::DontDoUpdate` and `ComputeScaledTime` (a
//! controller's time for the frame), `NiTransformController::Update` (one bone from its
//! interpolator), `NiMultiTargetTransformController::Update` (each bone of a skeleton from its
//! interpolator), `NiControllerManager::Update` (each active sequence) and the classes' `GetRTTI`s.
//!
//! Fields as the code reads them (Xbox PDB): `NiTimeController`'s flags (`u16` +8), frequency
//! (+0xc), phase (+0x10), low and high key times (+0x14, +0x18), start time (+0x1c), last time
//! (+0x20), weighted last time (+0x24), scaled time (+0x28) and target (+0x2c);
//! `NiSingleInterpController`'s interpolator (+0x34); `NiMultiTargetTransformController`'s inline
//! interpolators (+0x34, 0x30 bytes each), targets (+0x38) and their count (`u16` +0x3c);
//! `NiControllerManager`'s active sequences (an `NiTPrimitiveSet` at +0x44: base +0, used +8) and a
//! sequence's state (+0x44). A bone's flags (+0x30), local rotation (+0x34), translation (+0x58)
//! and scale (+0x64).

use super::bspline::transform_slot;
use super::{bip, FAMILY};
use crate::native::{float_precision, to_float, Real};
use crate::{crt, slot_target};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiTimeController`'s fields.
const FLAGS: u32 = 0x8;
const FREQUENCY: u32 = 0xc;
const PHASE: u32 = 0x10;
const LOW_KEY_TIME: u32 = 0x14;
const HIGH_KEY_TIME: u32 = 0x18;
const START_TIME: u32 = 0x1c;
const LAST_TIME: u32 = 0x20;
const WEIGHTED_LAST_TIME: u32 = 0x24;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
/// `NiMultiTargetTransformController`'s inline interpolators, targets and their count.
const INTERPOLATORS: u32 = 0x34;
const INTERPOLATOR_SIZE: u32 = 0x30;
const TARGETS: u32 = 0x38;
const TARGET_COUNT: u32 = 0x3c;
/// `NiControllerManager`'s active sequences (`NiTPrimitiveSet`: base, used) and a sequence's state.
const ACTIVE_BASE: u32 = 0x44;
const ACTIVE_USED: u32 = 0x4c;
const SEQUENCE_STATE: u32 = 0x44;
/// A bone's flags, local rotation matrix, translation and scale.
const BONE_FLAGS: u32 = 0x30;
const BONE_ROTATE: u32 = 0x34;
const BONE_TRANSLATE: u32 = 0x58;
const BONE_SCALE: u32 = 0x64;

/// `-FLT_MAX`: the unset time and the invalid transform part (the `double` at `010241b0` the parts
/// and times are compared with); `FLT_MAX` (the `double` at `010231b0`), an unset low key time.
const UNSET: f32 = f32::MIN;
const MAX: f32 = f32::MAX;
/// The time a disabled transform controller takes (`01096324`), the invalid scale (`01096b8c`),
/// the invalid translation (`011a8400`) and rotation (`011f3704`): read where they are.
const DISABLED_TIME: u32 = 0x0109_6324;
const INVALID_SCALE: u32 = 0x0109_6b8c;
const INVALID_TRANSLATE: u32 = 0x011a_8400;
const INVALID_ROTATE: u32 = 0x011f_3704;
/// The classes' `NiRTTI` records.
const MANAGER_RTTI: u32 = 0x011f_36ac;
const MULTI_TARGET_RTTI: u32 = 0x011f_36bc;

/// `NiControllerSequence::Update` (`00a34ba0`): kNVSE hooks it (`overridable.tsv`), so by address.
const SEQUENCE_UPDATE: u32 = 0x00a3_4ba0;
/// `NiTimeController::ComputeScaledTime`, the slot (+0xa4) and the body it holds for most
/// controllers.
const SLOT_COMPUTE_SCALED_TIME: u32 = 0xa4;
const COMPUTE_SCALED_TIME: u32 = 0x00a6_cd60;
/// The interpolator's "update even when the time is unchanged" test (slot +0xd4).
const SLOT_ALWAYS_UPDATE: u32 = 0xd4;

/// The word at `at`.
#[inline(always)]
fn word(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}

/// The float at `at` as `R` (`FLD dword`).
#[inline(always)]
fn ld<R: Real>(e: &Engine, at: u32) -> R {
    R::load(e.mem.u32(at))
}

// Typed from 00a36250
/// `NiTimeController::DontDoUpdate` (`thiscall(this, time)`, `RET 4`): true (skip) for an inactive
/// controller (flag 8 clear) and for a time equal to the last time unless forced (flag 0x80, of the
/// flags read on entry). Otherwise, without flag 0x40, the force flag is cleared and the answer is
/// false; with it, the scaled time (slot +0xa4, done here when it holds `ComputeScaledTime`) skips
/// when equal to the stored one unless forced (the flags read again), else is stored, the force flag
/// cleared, and the answer false. A NaN never equals.
pub fn dont_do_update(e: &mut Engine, this: Ptr, time: f32) -> bool {
    let at = this.addr();
    let flags = e.mem.u16(at.wrapping_add(FLAGS));
    if flags & 8 == 0 {
        return true;
    }
    let time_bits = x87_quiet_bits(time.to_bits());
    if f32::from_bits(time_bits) == f32::from_bits(word(e, at.wrapping_add(LAST_TIME)))
        && flags & 0x80 == 0
    {
        return true;
    }
    if flags & 0x40 == 0 {
        let now = e.mem.u16(at.wrapping_add(FLAGS));
        e.mem.set_u16(at.wrapping_add(FLAGS), now & 0xff7f);
        return false;
    }
    let scaled = if slot_target(e, at, SLOT_COMPUTE_SCALED_TIME) == COMPUTE_SCALED_TIME {
        typed_call!(
            FAMILY,
            0x00a6_cd60,
            compute_scaled_time(e, this, f32::from_bits(time_bits))
        )
        .to_bits()
    } else {
        let wide = e
            .vcall(at, SLOT_COMPUTE_SCALED_TIME, &args![time_bits])
            .f64();
        x87_quiet_bits(to_float(wide).to_bits())
    };
    if f32::from_bits(scaled) == f32::from_bits(word(e, at.wrapping_add(SCALED_TIME)))
        && e.mem.u8(at.wrapping_add(FLAGS)) & 0x80 == 0
    {
        return true;
    }
    e.mem.set_u32(at.wrapping_add(SCALED_TIME), scaled);
    let now = e.mem.u16(at.wrapping_add(FLAGS));
    e.mem.set_u16(at.wrapping_add(FLAGS), now & 0xff7f);
    false
}

// Typed from 00a6cd60
/// `NiTimeController::ComputeScaledTime` (`thiscall(this, time)`, `RET 4`, the result in ST0): the
/// controller's time for the application time `time`. An unset start time takes `time`; the
/// elapsed time since the last time (on the first call 0 with flag 1, else `time`) times the
/// frequency is added to the weighted last time, then the phase. The thread's cache (TLS +0x2a0
/// result, +0x2a4 cycle type, +0x2a8 input, +0x2ac and +0x2b0 the key times) answers when all four
/// inputs match. Otherwise the cycle type (flag bits 1-2) folds the time into the key range (0
/// loops it, 1 mirrors it, a zero range gives the low key time, an unset range keeps it); the time
/// is clamped to the range and, with flag 0x10, reversed in it, cached and answered. At the
/// running thread's precision; each float store rounds as the exe's does.
pub fn compute_scaled_time(e: &mut Engine, this: Ptr, time: f32) -> f32 {
    if float_precision() {
        compute_scaled_time_in::<f32>(e, this, time)
    } else {
        compute_scaled_time_in::<f64>(e, this, time)
    }
}

fn compute_scaled_time_in<R: Real>(e: &mut Engine, this: Ptr, time: f32) -> f32 {
    let at = |offset: u32| this.addr().wrapping_add(offset);
    let time_bits = x87_quiet_bits(time.to_bits());
    let time_value = R::load(time_bits);
    if f32::from_bits(word(e, at(START_TIME))) == UNSET {
        e.mem.set_u32(at(START_TIME), time_bits);
    }
    let last = word(e, at(LAST_TIME));
    let delta = if f32::from_bits(last) == UNSET {
        e.mem.set_u32(at(WEIGHTED_LAST_TIME), 0);
        if e.mem.u16(at(FLAGS)) & 1 != 0 {
            0
        } else {
            time_bits
        }
    } else {
        (time_value - R::load(last)).store()
    };
    let frequency: R = ld(e, at(FREQUENCY));
    let flags = e.mem.u16(at(FLAGS));
    let weighted = (frequency * R::load(delta) + ld(e, at(WEIGHTED_LAST_TIME))).store();
    e.mem.set_u32(at(WEIGHTED_LAST_TIME), weighted);
    let scaled = (R::load(weighted) + ld(e, at(PHASE))).store();
    let cycle = u32::from(flags >> 1) & 3;
    e.mem.set_u32(at(LAST_TIME), time_bits);
    let tls = e.tls();
    let same = |e: &Engine, a: u32, b: u32| f32::from_bits(word(e, a)) == f32::from_bits(b);
    if same(e, tls.wrapping_add(0x2b0), word(e, at(HIGH_KEY_TIME)))
        && same(e, tls.wrapping_add(0x2ac), word(e, at(LOW_KEY_TIME)))
        && same(e, tls.wrapping_add(0x2a8), scaled)
        && word(e, tls.wrapping_add(0x2a4)) == cycle
    {
        return f32::from_bits(x87_quiet_bits(word(e, tls.wrapping_add(0x2a0))));
    }
    let high_bits = word(e, at(HIGH_KEY_TIME));
    e.mem.set_u32(tls.wrapping_add(0x2a4), cycle);
    e.mem
        .set_u32(tls.wrapping_add(0x2b0), x87_quiet_bits(high_bits));
    let low_bits = word(e, at(LOW_KEY_TIME));
    e.mem
        .set_u32(tls.wrapping_add(0x2ac), x87_quiet_bits(low_bits));
    e.mem
        .set_u32(tls.wrapping_add(0x2a8), x87_quiet_bits(scaled));
    let scaled_value = R::load(scaled);
    let mut result = scaled_value;
    let low = R::load(low_bits);
    if f32::from_bits(high_bits) != UNSET && f32::from_bits(low_bits) != MAX && cycle < 2 {
        let range = (R::load(high_bits) - low).store();
        let range_value = R::load(range);
        if range_value == R::ZERO {
            result = R::load(x87_quiet_bits(low_bits));
        } else if cycle == 0 {
            let past_low = R::load((scaled_value - low).store());
            let remainder = fmod(e, past_low.wide(), range_value.wide());
            let mut folded = R::load((R::load(remainder) + low).store());
            if low > folded {
                folded = R::load((folded + range_value).store());
            }
            result = folded;
        } else {
            let double_range = (range_value + range_value).store();
            let remainder = fmod(e, scaled_value.wide(), R::load(double_range).wide());
            let mut folded = R::load(remainder);
            if folded < R::ZERO {
                folded = R::load((folded + R::load(double_range)).store());
            }
            if range_value < folded {
                folded = R::load(double_range) - folded;
            }
            result = R::load((folded + low).store());
        }
    }
    let high: R = ld(e, at(HIGH_KEY_TIME));
    if high < result {
        result = high;
    } else {
        let low: R = ld(e, at(LOW_KEY_TIME));
        if low > result {
            result = low;
        }
    }
    if flags & 0x10 != 0 {
        let low: R = ld(e, at(LOW_KEY_TIME));
        let high: R = ld(e, at(HIGH_KEY_TIME));
        result = R::load((high - (result - low)).store());
    }
    let stored = x87_quiet_bits(result.store());
    e.mem.set_u32(tls.wrapping_add(0x2a0), stored);
    f32::from_bits(stored)
}

/// `_CIfmod` of `y` by `x` (the C runtime family's), its result stored as a float.
fn fmod(e: &mut Engine, y: f64, x: f64) -> u32 {
    let remainder: f64 = typed_call!(crt::FAMILY, 0x00ec_913a, crt::math::ci_fmod(e, y, x));
    x87_quiet_bits(to_float(remainder).to_bits())
}

/// The fresh transform an interpolator is handed: the invalid translation, rotation and scale.
fn fresh_transform(e: &mut Engine, transform: u32) {
    for k in 0..3u32 {
        let w = word(e, INVALID_TRANSLATE + 4 * k);
        e.mem.set_u32(transform.wrapping_add(4 * k), w);
    }
    for k in 0..4u32 {
        let w = word(e, INVALID_ROTATE + 4 * k);
        e.mem.set_u32(transform.wrapping_add(0xc + 4 * k), w);
    }
}

/// The parts of `transform` that are set go into the bone (found through `bone`, which reads it
/// again before each part as the exe does): the translation (copied), the rotation (its `X` at
/// +0x10 not `-FLT_MAX`: `NiQuaternion::ToRotation` into the local rotation) and the scale's
/// absolute value (an `FLD`/`FABS`/`FSTP`: a signalling NaN is stored quiet). A NaN counts as set.
fn apply_transform(e: &mut Engine, transform: u32, bone: impl Fn(&Engine) -> u32) {
    if f32::from_bits(word(e, transform)) != UNSET {
        let target = bone(e);
        for k in 0..3u32 {
            let w = word(e, transform.wrapping_add(4 * k));
            e.mem
                .set_u32(target.wrapping_add(BONE_TRANSLATE + 4 * k), w);
        }
    }
    if f32::from_bits(word(e, transform.wrapping_add(0x10))) != UNSET {
        let target = bone(e);
        typed_call!(
            FAMILY,
            0x004f_0180,
            bip::to_rotation(
                e,
                Ptr::new(transform.wrapping_add(0xc)),
                Ptr::new(target.wrapping_add(BONE_ROTATE))
            )
        );
    }
    let scale = word(e, transform.wrapping_add(0x1c));
    if f32::from_bits(scale) != UNSET {
        let target = bone(e);
        e.mem.set_u32(
            target.wrapping_add(BONE_SCALE),
            x87_quiet_bits(scale) & 0x7fff_ffff,
        );
    }
}

// Typed from 00a36680
/// `NiTransformController::Update` (`thiscall(this, update data)`, `RET 4`; the data's first float
/// is the time): a controller with flag 0x20 takes the disabled time as its scaled time and goes on;
/// otherwise, when [`dont_do_update`] answers true, it goes on only with an interpolator whose slot
/// +0xd4 answers true. With an interpolator, its transform `Update` (slot +0x8c) with the scaled
/// time, the target and a fresh transform; when that succeeds, the transform's set parts go into the
/// target.
pub fn transform_controller_update(e: &mut Engine, this: Ptr, update_data: Ptr) {
    let at = this.addr();
    if e.mem.u8(at.wrapping_add(FLAGS)) & 0x20 != 0 {
        let disabled = x87_quiet_bits(word(e, DISABLED_TIME));
        e.mem.set_u32(at.wrapping_add(SCALED_TIME), disabled);
    } else {
        let time = f32::from_bits(x87_quiet_bits(word(e, update_data.addr())));
        if typed_call!(FAMILY, 0x00a3_6250, dont_do_update(e, this, time)) {
            let interpolator = word(e, at.wrapping_add(INTERPOLATOR));
            if interpolator == 0 || !e.vcall(interpolator, SLOT_ALWAYS_UPDATE, &[]).bool() {
                return;
            }
        }
    }
    let interpolator = word(e, at.wrapping_add(INTERPOLATOR));
    if interpolator == 0 {
        return;
    }
    e.with_stack(0x20, |e, transform| {
        let transform = transform.addr();
        let scale = x87_quiet_bits(word(e, INVALID_SCALE));
        e.mem.set_u32(transform.wrapping_add(0x1c), scale);
        let time = x87_quiet_bits(word(e, at.wrapping_add(SCALED_TIME)));
        fresh_transform(e, transform);
        let target = word(e, at.wrapping_add(TARGET));
        if !transform_slot(e, interpolator, time, target, transform) {
            return;
        }
        let target = word(e, at.wrapping_add(TARGET));
        apply_transform(e, transform, |_| target);
    });
}

// Typed from 00a2fbe0
/// `NiMultiTargetTransformController::Update` (`thiscall(this, update data)`, `RET 4`): when active
/// (flag 8), one fresh transform is handed to the interpolator of each bone that is set and has flag
/// 2 (its slot +0x8c with the time, the bone and the transform); when that succeeds the transform's
/// set parts go into the bone (read again from the targets before each part). The count is read
/// again after each bone.
pub fn multi_target_update(e: &mut Engine, this: Ptr, update_data: Ptr) {
    let at = this.addr();
    if e.mem.u8(at.wrapping_add(FLAGS)) & 8 == 0 {
        return;
    }
    e.with_stack(0x20, |e, transform| {
        let transform = transform.addr();
        fresh_transform(e, transform);
        let scale = x87_quiet_bits(word(e, INVALID_SCALE));
        e.mem.set_u32(transform.wrapping_add(0x1c), scale);
        let bone_at = move |e: &Engine, index: u32| {
            word(e, word(e, at.wrapping_add(TARGETS)).wrapping_add(4 * index))
        };
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(at.wrapping_add(TARGET_COUNT))) {
            let bone = bone_at(e, index);
            if bone != 0 && word(e, bone.wrapping_add(BONE_FLAGS)) & 2 != 0 {
                let interpolator = word(e, at.wrapping_add(INTERPOLATORS))
                    .wrapping_add(index.wrapping_mul(INTERPOLATOR_SIZE));
                let time = x87_quiet_bits(word(e, update_data.addr()));
                if transform_slot(e, interpolator, time, bone, transform) {
                    apply_transform(e, transform, |e| bone_at(e, index));
                }
            }
            index += 1;
        }
    });
}

// Typed from 00a2e220
/// `NiControllerManager::Update` (`thiscall(this, update data)`, `RET 4`): when active (flag 8)
/// with active sequences, each is updated (`NiControllerSequence::Update` by address, kNVSE's, with
/// the data's time and 1); one left inactive (state 0) is replaced in its slot by the last active
/// sequence (not updated again this call). The count is read again after each.
pub fn manager_update(e: &mut Engine, this: Ptr, update_data: Ptr) {
    let at = this.addr();
    if e.mem.u8(at.wrapping_add(FLAGS)) & 8 == 0 || word(e, at.wrapping_add(ACTIVE_USED)) == 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let slot = |e: &Engine, i: u32| {
            word(e, at.wrapping_add(ACTIVE_BASE)).wrapping_add(i.wrapping_mul(4))
        };
        let sequence = word(e, slot(e, index));
        let time = x87_quiet_bits(word(e, update_data.addr()));
        e.call(SEQUENCE_UPDATE, &args![sequence, time, 1u32]);
        if word(e, sequence.wrapping_add(SEQUENCE_STATE)) == 0 {
            let used = word(e, at.wrapping_add(ACTIVE_USED)).wrapping_sub(1);
            e.mem.set_u32(at.wrapping_add(ACTIVE_USED), used);
            let last = word(e, slot(e, used));
            let here = slot(e, index);
            e.mem.set_u32(here, last);
            index = index.wrapping_sub(1);
        }
        index = index.wrapping_add(1);
        if index >= word(e, at.wrapping_add(ACTIVE_USED)) {
            break;
        }
    }
}

// Typed from 00a2ec40
/// `NiControllerManager::GetRTTI`: the class's `NiRTTI` record.
pub fn manager_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(MANAGER_RTTI)
}

// Typed from 00a2fbd0
/// `NiMultiTargetTransformController::GetRTTI`: the class's `NiRTTI` record.
pub fn multi_target_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(MULTI_TARGET_RTTI)
}

/// A controller's `Update` (slot +0x94, `thiscall(this, update data)`) done directly when `update`,
/// the function its slot holds, is one of this family's controllers' (the transform, multi-target,
/// manager, physics blend, material color, alpha and visibility controllers'): true when it ran,
/// false for any other, which the caller calls through the vtable.
pub(crate) fn update_known(e: &mut Engine, controller: u32, update: u32, data: u32) -> bool {
    let (this, data) = (Ptr::new(controller), Ptr::new(data));
    match update {
        0x00a3_6680 => typed_call!(
            FAMILY,
            0x00a3_6680,
            transform_controller_update(e, this, data)
        ),
        0x00a2_fbe0 => typed_call!(FAMILY, 0x00a2_fbe0, multi_target_update(e, this, data)),
        0x00a2_e220 => typed_call!(FAMILY, 0x00a2_e220, manager_update(e, this, data)),
        0x00c9_b090 => typed_call!(FAMILY, 0x00c9_b090, super::bhk_blend::update(e, this, data)),
        0x00a4_b580 => typed_call!(
            FAMILY,
            0x00a4_b580,
            super::colors::material_color_update(e, this, data)
        ),
        0x00a5_6a00 => typed_call!(
            FAMILY,
            0x00a5_6a00,
            super::colors::alpha_update(e, this, data)
        ),
        0x00a4_4e10 => typed_call!(FAMILY, 0x00a4_4e10, super::bools::vis_update(e, this, data)),
        _ => return false,
    }
    true
}

// Typed from 00495d00
/// The controller manager's sequence count (`thiscall(manager)`, no name in the engine map): the
/// size of its sequence array (`+0x34`, `NiTArray::GetSize`).
pub fn sequence_count(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0065_8930,
        crate::dispatch::scene::array_size(e, this.byte_add(0x34))
    ))
}

/// `NiTransformController::ms_RTTI` (`011f36ec`).
const TRANSFORM_CONTROLLER_RTTI: u32 = 0x011f_36ec;

// Typed from 00a36580
/// `NiTransformController::GetRTTI`: the class's `NiRTTI` record.
pub fn transform_controller_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(TRANSFORM_CONTROLLER_RTTI)
}
