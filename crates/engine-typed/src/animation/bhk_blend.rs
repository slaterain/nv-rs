//! `bhkBlendController::Update`: the physics blend controller each animated actor's skeleton carries
//! (its ragdoll's blend between the animation and the simulation), run every frame with the bones'
//! controllers. Most frames it only takes the time; with a blend collision object it hands the
//! object the two gains its keys give for the scaled time.
//!
//! Fields as the code reads them (Xbox PDB): the controller's flags (`u16` +8), high key time
//! (+0x18), last time (+0x20), target (+0x2c), key count (+0x48) and saved gains (+0x50, +0x54);
//! the target's collision object (+0x1c); the blend collision object's gains (+0x18, +0x1c).
//!
//! Also the ragdoll's rotation of one quaternion relative to another (`00c74ac0`), which the rigid
//! bodies call for their animated targets: SSE lane maths, the same on every thread.

use super::controllers;
use super::FAMILY;
use crate::{dispatch, slot_target};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

const FLAGS: u32 = 0x8;
const HIGH_KEY_TIME: u32 = 0x18;
const LAST_TIME: u32 = 0x20;
const TARGET: u32 = 0x2c;
const KEY_COUNT: u32 = 0x48;
const SAVED_GAIN: u32 = 0x50;
const SAVED_VELOCITY_GAIN: u32 = 0x54;
const TARGET_COLLISION_OBJECT: u32 = 0x1c;
const OBJECT_GAIN: u32 = 0x18;
const OBJECT_VELOCITY_GAIN: u32 = 0x1c;
/// `bhkBlendCollisionObject`'s `NiRTTI` record.
const BLEND_COLLISION_OBJECT_RTTI: u32 = 0x0126_7e64;
/// `NiTimeController::ComputeScaledTime`: the slot (+0xa4) and the body it holds for this class.
const SLOT_COMPUTE_SCALED_TIME: u32 = 0xa4;
const COMPUTE_SCALED_TIME: u32 = 0x00a6_cd60;
/// The controller's stop (slot +0x90).
const SLOT_STOP: u32 = 0x90;
/// The still translated steps, by address: the two gains for a time (`00c9a8c0`), `ClearKeys`
/// (`00c9a820`), `ClearForceController` (`00c9ade0`) and `RestoreOriginalGains` (`00c9abc0`).
const GAINS_AT: u32 = 0x00c9_a8c0;
const CLEAR_KEYS: u32 = 0x00c9_a820;
const CLEAR_FORCE_CONTROLLER: u32 = 0x00c9_ade0;
const RESTORE_ORIGINAL_GAINS: u32 = 0x00c9_abc0;

/// `FLD`/`FSTP` of the float at `from` into `to`: a signalling NaN is stored quiet.
fn copy_float(e: &mut Engine, to: u32, from: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

// Typed from 00c9b090
/// `bhkBlendController::Update` (`thiscall(this, update data)`, `RET 4`; the data's first float is
/// the time): needs a target, flag 8 and keys. Without a blend collision object on the target, the
/// time becomes the last time. With one, the scaled time (slot +0xa4, done here when it holds
/// `ComputeScaledTime`) selects the two gains (`00c9a8c0`); when there are any, a saved gain below 0
/// is first filled from the object's, and the gains go into the object. At the high key time (a
/// NaN never equals) with the flags masked by 6 equal to 4, the keys are cleared (with flag 0x40),
/// the force controller removed, the original gains restored and the controller stopped (slot
/// +0x90).
pub fn update(e: &mut Engine, this: Ptr, update_data: Ptr) {
    let at = this.addr();
    let target = e.mem.u32(at.wrapping_add(TARGET));
    if target == 0
        || e.mem.u8(at.wrapping_add(FLAGS)) & 8 == 0
        || e.mem.u32(at.wrapping_add(KEY_COUNT)) == 0
    {
        return;
    }
    let collision_object = e.mem.u32(target.wrapping_add(TARGET_COLLISION_OBJECT));
    let object = if collision_object == 0 {
        0
    } else {
        typed_call!(
            dispatch::FAMILY,
            0x0065_3290,
            dispatch::scene::cast(e, Ptr::new(collision_object), BLEND_COLLISION_OBJECT_RTTI)
        )
        .addr()
    };
    if object == 0 {
        copy_float(e, at.wrapping_add(LAST_TIME), update_data.addr());
        return;
    }
    let time = x87_quiet_bits(e.mem.u32(update_data.addr()));
    let scaled = if slot_target(e, at, SLOT_COMPUTE_SCALED_TIME) == COMPUTE_SCALED_TIME {
        typed_call!(
            FAMILY,
            0x00a6_cd60,
            controllers::compute_scaled_time(e, this, f32::from_bits(time))
        )
    } else {
        e.vcall(at, SLOT_COMPUTE_SCALED_TIME, &args![time]).f32()
    };
    e.with_stack(8, |e, gains| {
        let gains = gains.addr();
        let found = e
            .call(
                GAINS_AT,
                &args![at, scaled.to_bits(), gains, gains.wrapping_add(4)],
            )
            .bool();
        if found {
            if f32::from_bits(e.mem.u32(at.wrapping_add(SAVED_GAIN))) < 0.0 {
                copy_float(
                    e,
                    at.wrapping_add(SAVED_GAIN),
                    object.wrapping_add(OBJECT_GAIN),
                );
                copy_float(
                    e,
                    at.wrapping_add(SAVED_VELOCITY_GAIN),
                    object.wrapping_add(OBJECT_VELOCITY_GAIN),
                );
            }
            copy_float(e, object.wrapping_add(OBJECT_GAIN), gains);
            copy_float(
                e,
                object.wrapping_add(OBJECT_VELOCITY_GAIN),
                gains.wrapping_add(4),
            );
        }
    });
    if scaled != f32::from_bits(e.mem.u32(at.wrapping_add(HIGH_KEY_TIME))) {
        return;
    }
    let flags = e.mem.u16(at.wrapping_add(FLAGS));
    if flags & 6 != 4 {
        return;
    }
    if flags & 0x40 != 0 {
        e.call(CLEAR_KEYS, &args![at]);
    }
    e.call(CLEAR_FORCE_CONTROLLER, &args![at]);
    e.call(RESTORE_ORIGINAL_GAINS, &args![at, object]);
    e.vcall(at, SLOT_STOP, &args![]);
}

/// Four floats at `at`.
fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0u32, 4, 8, 12].map(|offset| f32::from_bits(e.mem.u32(at.wrapping_add(offset))))
}

// Typed from 00c74ac0
/// The product of a quaternion with the inverse of another (no engine-map name; `thiscall(result,
/// &a, &b)`, `RET 8`; the bhkRagdollController unit): with `v` the vector parts and `w` the fourth
/// lanes, lanes 0 to 2 are `b.w * a.v + (b.v x a.v - a.w * b.v)` (the cross product's lanes `b1 a2 -
/// b2 a1`, `b2 a0 - b0 a2`, `b0 a1 - b1 a0`), lane 3 the lane products of `a` and `b` summed `(p3 +
/// p1) + (p2 + p0)`. The exe's SSE operations lane by lane, each rounded to a float as `MULPS`,
/// `SUBPS` and `ADDPS` round, so the same on every thread.
pub fn relative_rotation(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) {
    let (a, b) = (lanes(e, a.addr()), lanes(e, b.addr()));
    let cross = [
        b[1] * a[2] - b[2] * a[1],
        b[2] * a[0] - b[0] * a[2],
        b[0] * a[1] - b[1] * a[0],
    ];
    let vector = |i: usize| b[3] * a[i] + (cross[i] - a[3] * b[i]);
    let p = [0usize, 1, 2, 3].map(|i| b[i] * a[i]);
    let w = (p[3] + p[1]) + (p[2] + p[0]);
    for (i, value) in (0u32..).zip([vector(0), vector(1), vector(2), w]) {
        e.mem
            .set_u32(this.addr().wrapping_add(4 * i), value.to_bits());
    }
}
