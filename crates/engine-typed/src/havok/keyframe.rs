//! The keyframed bodies' drive, once a frame for every body an animation moves (the actors' bones,
//! ragdolls held by their animation, doors and platforms): `bhkRigidBody::ApplyHardKeyframe` (the
//! velocities that bring the body to its keyframe in one step, or a teleport when that is too far)
//! and what it calls each time: the rotation's axis, the body's velocity setters with their
//! "already within 0.001" test.
//!
//! A `bhkRigidBody` holds its `hkpRigidBody` at +8; the entity's motion is at +0xE0 (linear velocity
//! +0x1B0 of the entity, angular +0x1C0). The body's own getters (slots 0xD4, 0xD8, 0xEC, 0xF0) are
//! answered directly when the class holds this family's bodies (`bhkRigidBody`'s and
//! `bhkRigidBodyT`'s); the empty lock calls the PC build kept around the Havok accesses (`00a29680`,
//! a bare `RET`) are left out.
//!
//! Floats: the SSE lanes in `f32` in the exe's order; the x87 steps (the distance from one, the
//! inverse step, the largest velocity's square) at the running thread's precision with the
//! stores' roundings; a product of two floats (exact before its one rounding) as one `f32` product.

use super::{bodies, maths, FAMILY};
use crate::native::Real;
use crate::{animation, collision, dispatch};
use engine_core::ptr::Ptr;
use engine_core::x87::{rsqrt_estimate, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

type Vec4 = maths::Vec4;

/// The keyframe's position scale (`012681c8`, the world's units to Havok's), the squared distance
/// (`010c6090`) and the rotation tolerance (`010959f4`) below which the body is already there, the
/// velocity tolerance (0.001 at `01017d00`), the step's time (`011afe64`), the speed (`0106b798`, a
/// `double`) above which the body is teleported, the vector of four -0.5 (`010c71e0`), the zero
/// vector (`01267e30`) and the sign-clearing mask (`01017d10`).
const POSITION_SCALE: u32 = 0x0126_81c8;
const NEAR_DISTANCE_SQUARED: u32 = 0x010c_6090;
const ROTATION_TOLERANCE: u32 = 0x0109_59f4;
const VELOCITY_TOLERANCE: u32 = 0x0101_7d00;
const STEP_TIME: u32 = 0x011a_fe64;
const SPEED_LIMIT: u32 = 0x0106_b798;
const HALF_VECTOR: u32 = 0x010c_71e0;
const ZERO_VECTOR: u32 = 0x0126_7e30;
const ABSOLUTE_MASK: u32 = 0x0101_7d10;
/// The quaternion axis's constants: the zero it compares the length with (`01011d78`), 3.0
/// (`01017718`) and 0.5 (`01016248`) of the root's refinement, and the four sign bits (`010c44d0`).
const ZERO: u32 = 0x0101_1d78;
const THREE: u32 = 0x0101_7718;
const ONE_HALF: u32 = 0x0101_6248;
const SIGNS: u32 = 0x010c_44d0;

/// What stays by address: `GethkMaxLinearVelocity` (`00577b50`), the teleport's notice
/// (`005610f0`), the guard's preparation (`0040fbf0`).
const MAX_LINEAR_VELOCITY: u32 = 0x0057_7b50;
const TELEPORT_NOTICE: u32 = 0x0056_10f0;
const GUARD_PREPARE: u32 = 0x0040_fbf0;

/// The body's slots: `GetPosition` and `GetRotation` (`_ov2`), `SetPosRot`, the local and world
/// centres of mass; the motion's velocity setters.
const SLOT_POSITION: u32 = 0xd4;
const SLOT_ROTATION: u32 = 0xd8;
const SLOT_SET_POS_ROT: u32 = 0xe8;
const SLOT_CENTRE_LOCAL: u32 = 0xec;
const SLOT_CENTRE_WORLD: u32 = 0xf0;
const SLOT_MOTION_LINEAR: u32 = 0x40;
const SLOT_MOTION_ANGULAR: u32 = 0x44;

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

fn add(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

/// `z + (y + x)` of the squares, as the SSE code adds them.
fn squared_length(v: Vec4) -> f32 {
    let s = mul(v, v);
    s[2] + (s[1] + s[0])
}

/// Half of `c` turned by the quaternion `q`: `cross(q.xyz, c) * w + (w * w - 0.5) * c + dot(c, q)
/// * q` (the -0.5 the vector at `010c71e0`); callers double it.
fn rotate_half(c: Vec4, q: Vec4, bias: Vec4) -> Vec4 {
    let product = mul(c, q);
    let dot = product[2] + (product[1] + product[0]);
    let forward = mul([c[2], c[0], c[1], c[3]], [q[1], q[2], q[0], q[3]]);
    let backward = mul([c[1], c[2], c[0], c[3]], [q[2], q[0], q[1], q[3]]);
    let w = [q[3]; 4];
    let cross = mul(sub(forward, backward), w);
    let along = mul(add(mul(w, w), bias), c);
    add(cross, add(along, mul([dot; 4], q)))
}

/// The body's position (slot 0xD4): `bhkRigidBody`'s and `bhkRigidBodyT`'s directly.
pub(super) fn body_position(e: &mut Engine, this: u32, out: u32) {
    let (me, to) = (Ptr::new(this), Ptr::new(out));
    match crate::slot_target(e, this, SLOT_POSITION) {
        0x00c8_d0f0 => {
            typed_call!(FAMILY, 0x00c8_d0f0, bodies::position(e, me, to));
        }
        0x00cb_3370 => {
            typed_call!(FAMILY, 0x00cb_3370, bodies::rigid_t_position(e, me, to));
        }
        _ => {
            e.vcall(this, SLOT_POSITION, &args![out]);
        }
    }
}

/// The body's rotation (slot 0xD8): `bhkRigidBody`'s and `bhkRigidBodyT`'s directly.
pub(super) fn body_rotation(e: &mut Engine, this: u32, out: u32) {
    let (me, to) = (Ptr::new(this), Ptr::new(out));
    match crate::slot_target(e, this, SLOT_ROTATION) {
        0x00c8_d130 => {
            typed_call!(FAMILY, 0x00c8_d130, bodies::rotation(e, me, to));
        }
        0x00cb_3200 => {
            typed_call!(FAMILY, 0x00cb_3200, bodies::rigid_t_rotation(e, me, to));
        }
        _ => {
            e.vcall(this, SLOT_ROTATION, &args![out]);
        }
    }
}

/// The local centre of mass (slot 0xEC), answered where it went.
fn centre_local(e: &mut Engine, this: u32, out: u32) -> u32 {
    if crate::slot_target(e, this, SLOT_CENTRE_LOCAL) == 0x00c8_d200 {
        let (me, to) = (Ptr::new(this), Ptr::new(out));
        return typed_call!(FAMILY, 0x00c8_d200, bodies::centre_of_mass_local(e, me, to)).addr();
    }
    e.vcall(this, SLOT_CENTRE_LOCAL, &args![out]).u32()
}

/// The world centre of mass (slot 0xF0): `bhkRigidBody`'s and `bhkRigidBodyT`'s directly.
fn centre_world(e: &mut Engine, this: u32, out: u32) -> u32 {
    let (me, to) = (Ptr::new(this), Ptr::new(out));
    match crate::slot_target(e, this, SLOT_CENTRE_WORLD) {
        0x00c8_d240 => typed_call!(
            FAMILY,
            0x00c8_d240,
            bodies::centre_of_mass_in_world(e, me, to)
        )
        .addr(),
        0x00cb_32a0 => typed_call!(
            FAMILY,
            0x00cb_32a0,
            bodies::rigid_t_centre_in_world(e, me, to)
        )
        .addr(),
        _ => e.vcall(this, SLOT_CENTRE_WORLD, &args![out]).u32(),
    }
}

/// Whether every lane of `velocity` (the zero vector's lanes taken off) is within `tolerance` once
/// its sign is cleared with the mask's words (`CMPLEPS`, a NaN is not).
fn velocity_is_small(e: &Engine, velocity: Vec4, tolerance: f32) -> bool {
    let zero = maths::load(e, ZERO_VECTOR);
    (0..4u32).all(|lane| {
        let difference = velocity[lane as usize] - zero[lane as usize];
        let mask = e.mem.u32(ABSOLUTE_MASK + 4 * lane);
        f32::from_bits(difference.to_bits() & mask) <= tolerance
    })
}

/// The Havok body of a `bhkRigidBody` (+8), 0 for none or without `this`.
fn havok_body(e: &Engine, this: u32) -> u32 {
    if this == 0 {
        0
    } else {
        e.mem.u32(this.wrapping_add(8))
    }
}

/// The near keyframe's end: each velocity of the Havok body (the zero vector's without one) that
/// is not already within the tolerance of zero is set to the zero vector.
fn settle(e: &mut Engine, this: u32) {
    let tolerance = e.mem.f32(VELOCITY_TOLERANCE);
    for (offset, linear) in [(0x1b0u32, true), (0x1c0, false)] {
        let body = havok_body(e, this);
        let at = if body == 0 {
            ZERO_VECTOR
        } else {
            body.wrapping_add(offset)
        };
        let velocity = maths::load(e, at);
        if !velocity_is_small(e, velocity, tolerance) && body != 0 {
            let (entity, zero) = (Ptr::new(body), Ptr::new(ZERO_VECTOR));
            if linear {
                typed_call!(
                    FAMILY,
                    0x0056_16d0,
                    rigid_set_linear_velocity(e, entity, zero)
                );
            } else {
                typed_call!(
                    FAMILY,
                    0x0056_1800,
                    rigid_set_angular_velocity(e, entity, zero)
                );
            }
        }
    }
}

// Typed from 00c8e160
/// `bhkRigidBody::ApplyHardKeyframe` (Xbox PDB; `thiscall(this, &position, &rotation, guard)`):
/// nothing without a world whose word +0x350 is set. The keyframe is `position` times the scale at
/// `012681c8` and `rotation` turned from `wxyz` to `xyzw`. Already there (the squared distance not
/// above `010c6090` and the rotations' dot product within `010959f4` of one): only the velocities
/// not already within 0.001 of zero are zeroed. Otherwise, with a step time (none: nothing), the
/// velocity bringing the centre of mass to the keyframe in one step; above the body's largest
/// linear velocity (`00577b50`) the body is teleported (`004a3e00`, slot 0xE8); above the speed at
/// `0106b798` the guard is prepared, the teleport noticed (`005610f0`) and the linear velocity
/// zeroed, else it is set; then the angular velocity of the rotation's difference (`00c74ac0`,
/// normalised, its angle and axis), zero below an angle of 0.001.
pub fn apply_hard_keyframe(e: &mut Engine, this: Ptr, position: Ptr, rotation: Ptr, guard: Ptr) {
    let me = this.addr();
    let body = havok_body(e, me);
    let world = e.mem.u32(body.wrapping_add(8));
    if world == 0 || e.mem.u32(world.wrapping_add(0x350)) == 0 {
        return;
    }
    let scale = e.mem.f32(POSITION_SCALE);
    let at = position.addr();
    let [x, y, z] = [0u32, 4, 8].map(|lane| e.mem.f32(at.wrapping_add(lane)) * scale);
    let target = [x, y, z, 0.0];
    let r = rotation.addr();
    let rotation_bits =
        [4u32, 8, 0xc, 0].map(|lane| x87_quiet_bits(e.mem.u32(r.wrapping_add(lane))));
    let quaternion = rotation_bits.map(f32::from_bits);
    e.with_stack(0x90, |e, scratch| {
        let area = scratch.addr();
        let current_position = area;
        let current_rotation = area + 0x10;
        let local = area + 0x20;
        let wanted = area + 0x30;
        let difference = area + 0x40;
        let velocity_at = area + 0x50;
        let axis = area + 0x60;
        let converted = area + 0x70;
        let converted_rotation = area + 0x80;
        maths::store(e, wanted, quaternion);
        body_position(e, me, current_position);
        body_rotation(e, me, current_rotation);
        let near = e.mem.f32(NEAR_DISTANCE_SQUARED);
        let distance = squared_length(sub(target, maths::load(e, current_position)));
        let mut moving = near < distance;
        if !moving {
            let product = mul(quaternion, maths::load(e, current_rotation));
            let pairs = add([product[2], product[3], product[0], product[1]], product);
            let dot = pairs[1] + pairs[0];
            let dot = dot.to_bits();
            let from_one = f32::from_bits(at_precision!((R::load(dot) - R::ONE).store()));
            let tolerance = e.mem.f32(ROTATION_TOLERANCE);
            moving = from_one.abs() > tolerance;
        }
        if !moving {
            settle(e, me);
            return;
        }
        let step = e.mem.f32(STEP_TIME);
        if step == 0.0 {
            return;
        }
        let step = step.to_bits();
        let inverse_step = f32::from_bits(at_precision!((R::ONE / R::load(step)).store()));
        let centre = centre_local(e, me, local);
        let rotated = rotate_half(
            maths::load(e, centre),
            quaternion,
            maths::load(e, HALF_VECTOR),
        );
        let world_centre = centre_world(e, me, local);
        let world_centre = maths::load(e, world_centre);
        let velocity = mul(
            sub(add(add(rotated, rotated), target), world_centre),
            [inverse_step; 4],
        );
        maths::store(e, velocity_at, velocity);
        let squared = squared_length(velocity);
        let limit = e.call(MAX_LINEAR_VELOCITY, &args![me]).f32().to_bits();
        let squared_bits = squared.to_bits();
        if at_precision!(R::load(squared_bits) > R::load(limit) * R::load(limit)) {
            let (to, from) = (Ptr::new(converted), position.cast());
            typed_call!(
                dispatch::FAMILY,
                0x004a_3e00,
                dispatch::math::havok_vector(e, to, from)
            );
            for (lane, bits) in (0u32..).zip(rotation_bits) {
                e.mem.set_u32(converted_rotation + 4 * lane, bits);
            }
            e.vcall(me, SLOT_SET_POS_ROT, &args![converted, converted_rotation]);
            return;
        }
        let linear = if f64::from(squared.sqrt()) > e.global::<f64>(SPEED_LIMIT) {
            if !guard.is_null() {
                e.call(GUARD_PREPARE, &args![guard, 0u32]);
            }
            e.call(TELEPORT_NOTICE, &args![me, position]);
            if !guard.is_null() {
                let g = guard.addr();
                let count = e.mem.u32(g.wrapping_add(4)).wrapping_sub(1);
                e.mem.set_u32(g.wrapping_add(4), count);
                if count == 0 {
                    e.mem.set_u32(g, 0);
                }
            }
            ZERO_VECTOR
        } else {
            velocity_at
        };
        let linear = Ptr::new(linear);
        typed_call!(
            FAMILY,
            0x0056_1690,
            object_set_linear_velocity(e, this, linear)
        );
        let (out, a, b) = (
            Ptr::new(difference),
            Ptr::new(wanted),
            Ptr::new(current_rotation),
        );
        typed_call!(
            animation::FAMILY,
            0x00c7_4ac0,
            animation::bhk_blend::relative_rotation(e, out, a, b)
        );
        typed_call!(FAMILY, 0x0056_11c0, maths::normalize(e, out));
        let angle = typed_call!(FAMILY, 0x00c7_4c20, maths::quaternion_angle(e, out));
        let tolerance = e.mem.f32(VELOCITY_TOLERANCE);
        if tolerance > angle {
            maths::store(e, axis, [0.0; 4]);
        } else {
            typed_call!(FAMILY, 0x00c7_4c90, quaternion_axis(e, out, Ptr::new(axis)));
            let scaled = angle * inverse_step;
            let spin = mul([scaled; 4], maths::load(e, axis));
            maths::store(e, axis, spin);
        }
        typed_call!(
            FAMILY,
            0x0056_17c0,
            object_set_angular_velocity(e, this, Ptr::new(axis))
        );
    });
}

// Typed from 00c74c90
/// The rotation axis of a quaternion (no map name; `thiscall(this, &out)`): its four floats scaled
/// to unit length by the refined reciprocal root (`RSQRTSS`, one Newton step with 0.5 and 3.0; a
/// zero length gives zero), all negated when its fourth lane is below zero, stored at `out`.
pub fn quaternion_axis(e: &mut Engine, this: Ptr, out: Ptr) {
    let v = maths::load(e, this.addr());
    let squares = mul(v, v);
    let sum = squares[2] + (squares[1] + squares[0]);
    let zero = e.mem.f32(ZERO);
    let (three, half) = (e.mem.f32(THREE), e.mem.f32(ONE_HALF));
    let estimate = rsqrt_estimate(sum);
    let refined = (half * estimate) * (three - (sum * estimate) * estimate);
    let scale = if sum == zero { 0.0 } else { refined };
    let mut scaled = mul([scale; 4], v);
    if v[3] < 0.0 {
        for (lane, value) in (0u32..).zip(scaled.iter_mut()) {
            *value = f32::from_bits(value.to_bits() ^ e.mem.u32(SIGNS + 4 * lane));
        }
    }
    maths::store(e, out.addr(), scaled);
}

/// The character proxy's entity of a reference body (`004ae750`, the dispatch family's).
fn entity_of(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x004a_e750,
        dispatch::scene::character_proxy(e, this)
    )
}

// Typed from 00561690
/// Sets a body's linear velocity (no map name; `thiscall(this, &velocity)`): its entity's
/// (`004ae750`; none: nothing) through `hkpRigidBody::setLinearVelocity` (the empty lock calls
/// around it left out).
pub fn object_set_linear_velocity(e: &mut Engine, this: Ptr, velocity: Ptr) {
    let entity = entity_of(e, this);
    if entity != 0 {
        typed_call!(
            FAMILY,
            0x0056_16d0,
            rigid_set_linear_velocity(e, Ptr::new(entity), velocity)
        );
    }
}

// Typed from 005617c0
/// Sets a body's angular velocity (no map name; `thiscall(this, &velocity)`): its entity's
/// (`004ae750`; none: nothing) through `hkpRigidBody::setAngularVelocity`.
pub fn object_set_angular_velocity(e: &mut Engine, this: Ptr, velocity: Ptr) {
    let entity = entity_of(e, this);
    if entity != 0 {
        typed_call!(
            FAMILY,
            0x0056_1800,
            rigid_set_angular_velocity(e, Ptr::new(entity), velocity)
        );
    }
}

/// The motion's velocity setter (`slot` 0x40 or 0x44 of the motion at +0xE0): `hkpMotion`'s
/// (`00c864b0`, `00c864d0`) directly.
fn set_motion_velocity(e: &mut Engine, entity: Ptr, slot: u32, velocity: Ptr) {
    let motion = typed_call!(
        dispatch::FAMILY,
        0x009d_9f40,
        dispatch::scene::part_e0(e, entity)
    );
    match crate::slot_target(e, motion.addr(), slot) {
        0x00c8_64b0 if slot == SLOT_MOTION_LINEAR => {
            typed_call!(
                FAMILY,
                0x00c8_64b0,
                bodies::set_linear_velocity(e, motion, velocity)
            );
        }
        0x00c8_64d0 if slot == SLOT_MOTION_ANGULAR => {
            typed_call!(
                FAMILY,
                0x00c8_64d0,
                bodies::set_angular_velocity(e, motion, velocity)
            );
        }
        _ => {
            e.vcall(motion.addr(), slot, &args![velocity]);
        }
    }
}

// Typed from 005616d0
/// `hkpRigidBody::setLinearVelocity` (Xbox PDB; `thiscall(this, &velocity)`): unless the velocity
/// is within 0.001 (`01017d00`) of the entity's current one (`00560dc0`), the entity is activated
/// and its motion's slot 0x40 sets it.
pub fn rigid_set_linear_velocity(e: &mut Engine, this: Ptr, velocity: Ptr) {
    let epsilon = e.mem.f32(VELOCITY_TOLERANCE);
    let current = typed_call!(
        collision::FAMILY,
        0x0056_0dc0,
        collision::body::linear_velocity_of(e, this)
    );
    if typed_call!(FAMILY, 0x0056_1730, within(e, velocity, current, epsilon)) == 0 {
        typed_call!(FAMILY, 0x00c9_c1d0, bodies::activate(e, this));
        set_motion_velocity(e, this, SLOT_MOTION_LINEAR, velocity);
    }
}

// Typed from 00561800
/// `hkpRigidBody::setAngularVelocity` (Xbox PDB; `thiscall(this, &velocity)`): as the linear one
/// against the entity's angular velocity (`00560e50`), set by the motion's slot 0x44.
pub fn rigid_set_angular_velocity(e: &mut Engine, this: Ptr, velocity: Ptr) {
    let epsilon = e.mem.f32(VELOCITY_TOLERANCE);
    let current = typed_call!(
        dispatch::FAMILY,
        0x0056_0e50,
        dispatch::scene::body_vector_of(e, this)
    );
    if typed_call!(FAMILY, 0x0056_1730, within(e, velocity, current, epsilon)) == 0 {
        typed_call!(FAMILY, 0x00c9_c1d0, bodies::activate(e, this));
        set_motion_velocity(e, this, SLOT_MOTION_ANGULAR, velocity);
    }
}

/// Every lane of `a - b` (`SUBPS`), its sign cleared with the mask's words (`ANDPS`), not above
/// `epsilon` (`CMPLEPS`; a NaN is not), all four (`MOVMSKPS` against 0xF).
fn close(e: &Engine, a: u32, b: u32, epsilon: f32) -> bool {
    (0..4u32).all(|lane| {
        let difference = e.mem.f32(a.wrapping_add(4 * lane)) - e.mem.f32(b.wrapping_add(4 * lane));
        let mask = e.mem.u32(ABSOLUTE_MASK + 4 * lane);
        f32::from_bits(difference.to_bits() & mask) <= epsilon
    })
}

// Typed from 00561730
/// Whether the vector `this` is within `epsilon` of `other` in all four lanes (no map name;
/// `thiscall(this, &other, epsilon)`): 1 or 0.
pub fn within(e: &mut Engine, this: Ptr, other: Ptr, epsilon: f32) -> u32 {
    u32::from(close(e, this.addr(), other.addr(), epsilon))
}
