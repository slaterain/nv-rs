//! The Havok actions and modifiers: `hkpReorientAction` (the axis of the entity's body space and
//! the axis it should turn towards, with a strength and a damping) and the MOPP modifier's
//! deleting destructor.
//!
//! `hkpReorientAction` (Xbox PDB; vtable `010e6834`, 0x50 bytes, derived from `hkpUnaryAction`,
//! whose entity pointer is at `+0x18`) keeps the axis in the entity's body space at `+0x20`, the
//! axis it should turn towards at `+0x30`, the strength at `+0x40` and the damping at `+0x44`.
//! The entity's rotation quaternion is at `+0x160`, its angular velocity at `+0x1C0` and its
//! motion (an object with a vtable) at `+0xE0`.
//!
//! Floats: the vector maths is SSE (`f32` lane by lane in the exe's operand order); the x87
//! steps of the turn run at the running thread's precision (`at_precision!`); the x87 copies
//! are moves that only quiet a signalling NaN (`x87_quiet`).

use super::{agents, bodies, FAMILY};
use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::x87::{rsqrt_estimate, x87_quiet};
use engine_core::{args, typed_call, Engine};

type Vec4 = [f32; 4];

fn load(e: &Engine, at: u32) -> Vec4 {
    [0u32, 4, 8, 12].map(|lane| e.mem.f32(at.wrapping_add(lane)))
}

fn store(e: &mut Engine, at: u32, v: Vec4) {
    for (lane, value) in (0u32..).zip(v) {
        e.mem.set_f32(at.wrapping_add(4 * lane), value);
    }
}

fn zip(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

/// `SHUFPS dst, src, imm`: lanes 0 and 1 from `dst`, lanes 2 and 3 from `src`.
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

/// `z + (y + x)`: the `SHUFPS`/`ADDSS` sum of the first three lanes.
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

/// A 16-byte copy (`MOVAPS` load and store), bit for bit.
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from.wrapping_add(4 * lane));
        e.mem.set_u32(to.wrapping_add(4 * lane), word);
    }
}

/// The `RSQRTSS` estimate refined once, with the zero guard: `(0.5 r) (3 - (s r) r)`, 0 when
/// `s == 0`.
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}

/// `hkpUnaryAction::hkpUnaryAction` (`00d2b260`, `this`, then the entity and a word).
const UNARY_ACTION_CONSTRUCT: u32 = 0x00d2_b260;
/// `acos` (`00eca1d0`, the argument in ST0 as a leading `f64`).
const ACOS: u32 = 0x00ec_a1d0;
/// The vtable of the action.
const VTABLE: u32 = 0x010e_6834;
/// Four `-0.5` (the `(w * w - 0.5)` term), four `0x7fffffff` (the absolute-value mask), the
/// float `1.0` the dot product is compared with and the float pi.
const MINUS_HALF_VECTOR: u32 = 0x010c_71e0;
const ABS_MASK: u32 = 0x0101_7d10;
const ONE_F32: u32 = 0x0101_2068;
const PI_F32: u32 = 0x0102_b3c8;
/// The shared zero, three and half of the inverse length.
const ZERO_F32: u32 = 0x0101_1d78;
const THREE_F32: u32 = 0x0101_7718;
const HALF_F32: u32 = 0x0101_6248;

/// Which of the three lanes is the largest, the way the x87 compares pick it: lane 1 beats lane
/// 0 only when strictly greater (a NaN never wins), and lane 2 beats the leader only when
/// strictly greater.
fn largest_lane(v: Vec4) -> usize {
    if v[1] > v[0] {
        if v[2] > v[1] {
            2
        } else {
            1
        }
    } else if v[2] > v[0] {
        2
    } else {
        0
    }
}

/// The quaternion rotation the code computes for `v`: with `c = v x q` (lane 3 is
/// `v3 * q3 - v3 * q3`), `2 * (c * w + ((w * w + k) * v + (v . q) * q))` per lane, `k` being the
/// four floats at `010c71e0` (-0.5) and `v . q` the sum of the first three products, added
/// `z + (y + x)`.
fn rotate_by_quaternion(e: &Engine, q: Vec4, v: Vec4) -> Vec4 {
    let k = load(e, MINUS_HALF_VECTOR);
    let dot = sum3(zip(v, q, |a, b| a * b));
    let w = q[3];
    let cross = zip(
        zip(shufps(v, v, 0xd2), shufps(q, q, 0xc9), |a, b| a * b),
        zip(shufps(v, v, 0xc9), shufps(q, q, 0xd2), |a, b| a * b),
        |a, b| a - b,
    );
    std::array::from_fn(|lane| {
        let sum = cross[lane] * w + ((w * w + k[lane]) * v[lane] + dot * q[lane]);
        sum + sum
    })
}

// Typed from 00e444f0
/// `hkpReorientAction::hkpReorientAction` (Xbox PDB), `RET 0x14`: the base constructor
/// (`hkpUnaryAction`, with the entity and 0), the vtable, the 16 bytes at `axis_a` to `+0x20`,
/// the 16 bytes at `axis_b` to `+0x30` and the two floats (through the x87 stack, so a
/// signalling NaN is quieted) to `+0x40` and `+0x44`. Answers `this`.
pub fn reorient_action_construct(
    e: &mut Engine,
    this: Ptr,
    entity: u32,
    axis_a: Ptr,
    axis_b: Ptr,
    strength: f32,
    damping: f32,
) -> Ptr {
    let me = this.addr();
    e.call(UNARY_ACTION_CONSTRUCT, &args![this, entity, 0u32]);
    e.mem.set_u32(me, VTABLE);
    copy_vec(e, axis_a.addr(), me.wrapping_add(0x20));
    e.mem.set_f32(me.wrapping_add(0x40), x87_quiet(strength));
    copy_vec(e, axis_b.addr(), me.wrapping_add(0x30));
    e.mem.set_f32(me.wrapping_add(0x44), x87_quiet(damping));
    this
}

// Typed from 00e44540
/// `hkpReorientAction::clone` (Xbox PDB), `RET 8`: answers 0 unless the array at `first` has
/// exactly one entry (`+4` = 1) and the one at `second` none (`+4` = 0). Otherwise a 0x50-byte
/// block comes from the memory router's allocator (slot 4), its size field (`+4`, 16 bits) is
/// set to 0x50, and it is constructed as a copy (the entity is the first word of the first
/// word of `first`; both axes and both floats are this action's) with `+0x10` copied over.
pub fn reorient_action_clone(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) -> Ptr {
    if e.mem.u32(first.addr().wrapping_add(4)) != 1 || e.mem.u32(second.addr().wrapping_add(4)) != 0
    {
        return Ptr::new(0);
    }
    let me = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![0x50u32]).u32();
    e.mem.set_u16(block.wrapping_add(4), 0x50);
    let strength = x87_quiet(e.mem.f32(me.wrapping_add(0x40)));
    let damping = x87_quiet(e.mem.f32(me.wrapping_add(0x44)));
    let entity_list = e.mem.u32(first.addr());
    let entity = e.mem.u32(entity_list);
    let copy = typed_call!(
        FAMILY,
        0x00e4_44f0,
        reorient_action_construct(
            e,
            Ptr::new(block),
            entity,
            Ptr::new(me.wrapping_add(0x20)),
            Ptr::new(me.wrapping_add(0x30)),
            strength,
            damping
        )
    );
    let word = e.mem.u32(me.wrapping_add(0x10));
    e.mem.set_u32(copy.addr().wrapping_add(0x10), word);
    copy
}

// Typed from 00e445b0
/// `hkpReorientAction::applyAction` (Xbox PDB), `RET 4` (the step info; its float at `+0xC` is
/// the time step): turns the entity's body-space axes (`+0x20` and `+0x30`) by its rotation
/// (`R1` and `R0` below), takes the part of `+0x30` perpendicular to `R1` and normalised
/// (`RSQRTSS`, one refinement, 0 when the squared length is 0), the angle between it and `R0`
/// (`acos` of their dot product, or pi / 0 when its absolute value is not below 1.0; a NaN
/// takes the `acos` path), the sign of that angle from the signs of the largest-magnitude
/// lanes of their cross product and of `R1`, then activates the entity and applies, through
/// slot `0x54` of the motion at `entity + 0xE0`, the vector `strength * angle * dt * R1 -
/// damping * dt * angularVelocity` (the products through the x87 stack, in `f64`).
pub fn reorient_action_apply_action(e: &mut Engine, this: Ptr, info: Ptr) {
    let me = this.addr();
    let entity = e.mem.u32(me.wrapping_add(0x18));
    let target = load(e, me.wrapping_add(0x30));
    let rotation = load(e, entity.wrapping_add(0x160));
    let rotated_target = rotate_by_quaternion(e, rotation, target);
    let axis = load(e, me.wrapping_add(0x20));
    let rotation = load(e, entity.wrapping_add(0x160));
    let rotated_axis = rotate_by_quaternion(e, rotation, axis);
    let target = load(e, me.wrapping_add(0x30));
    let along = sum3(zip(rotated_axis, target, |a, b| a * b));
    // `FLD; FCHS; FSTP`: the sign bit flips.
    let negative_along = -along;
    let perpendicular = zip(
        zip([negative_along; 4], rotated_axis, |a, b| a * b),
        target,
        |a, b| a + b,
    );
    let squared = zip(perpendicular, perpendicular, |a, b| a * b);
    let scale = inverse_length(e, sum3(squared));
    let direction = zip([scale; 4], perpendicular, |a, b| a * b);
    let dot = sum3(zip(direction, rotated_target, |a, b| a * b));
    // `FABS; FSTP; FLD; FCOMP`: below 1.0 or unordered goes to `acos`.
    let one = e.global::<f32>(ONE_F32);
    // `FCOMP` then `TEST AH,0x41`/`JP`: below 1.0 or unordered.
    let below = matches!(
        dot.abs().partial_cmp(&one),
        Some(std::cmp::Ordering::Less) | None
    );
    let mut angle = if below {
        e.call(ACOS, &args![f64::from(dot)]).f32()
    } else {
        // `FLDZ; FCOM; TEST AH,5; JP`: pi unless zero is below the dot product (a NaN has
        // already gone to `acos` above).
        let unordered = dot.is_nan();
        let zero_below = 0.0 < dot || unordered;
        if zero_below == unordered {
            x87_quiet(e.global::<f32>(PI_F32))
        } else {
            0.0
        }
    };
    let cross = zip(
        zip(
            shufps(direction, direction, 0xd2),
            shufps(rotated_target, rotated_target, 0xc9),
            |a, b| a * b,
        ),
        zip(
            shufps(direction, direction, 0xc9),
            shufps(rotated_target, rotated_target, 0xd2),
            |a, b| a * b,
        ),
        |a, b| a - b,
    );
    let mask = [0u32, 4, 8, 12].map(|lane| e.mem.u32(ABS_MASK.wrapping_add(lane)));
    let magnitude = |v: Vec4| -> Vec4 {
        std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() & mask[lane]))
    };
    let cross_lane = cross[largest_lane(magnitude(cross))];
    let axis_lane = rotated_axis[largest_lane(magnitude(rotated_axis))];
    if (cross_lane < 0.0) != (axis_lane < 0.0) {
        angle = -angle;
    }
    let time_step = e.mem.f32(info.addr().wrapping_add(0xc));
    let damping = x87_quiet(e.mem.f32(me.wrapping_add(0x44)));
    let damping_step = f32::from_bits(at_precision!((R::load(damping.to_bits())
        * R::load(time_step.to_bits()))
    .store()));
    let angular_velocity = load(e, entity.wrapping_add(0x1c0));
    let strength = x87_quiet(e.mem.f32(me.wrapping_add(0x40)));
    let turn = f32::from_bits(at_precision!(((R::load(strength.to_bits())
        * R::load(angle.to_bits()))
        * R::load(time_step.to_bits()))
    .store()));
    let turn_part = zip([turn; 4], rotated_axis, |a, b| a * b);
    let damping_part = zip([damping_step; 4], angular_velocity, |a, b| a * b);
    let applied = zip(turn_part, damping_part, |a, b| a - b);
    typed_call!(FAMILY, 0x00c9_c1d0, bodies::activate(e, Ptr::new(entity)));
    e.with_stack(0x10, |e, vector| {
        store(e, vector.addr(), applied);
        e.vcall(entity.wrapping_add(0xe0), 0x54, &args![vector]);
    });
}
