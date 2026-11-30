//! The rigid bodies' integrator, once per body and step: `hkRigidMotionUtilApplyForcesAndStep`
//! (the step without the solver: gravity, damping, the integration and the deactivation check)
//! and `hkRigidMotionUtilApplyAccumulators` (the same after the solver, from its velocity
//! accumulators). Both walk a list of motions (`hkpMotion`, Xbox PDB names below) and answer the
//! fewest frames any of them has been still.
//!
//! What each motion does in place here: the validity test of its velocities, the speed limits of
//! its quality (the float table at `010c7948`), the move of its centre of mass, the half-angle
//! rotation delta with the cosine series, the deactivation counters with the packed reference
//! orientation. The quaternion product, its normalisation, the rotation from it, the packing, the
//! rotated directions and the rows times a vector are this family's own functions, called directly;
//! the C runtime's square root is the C runtime family's.
//!
//! Floats: the SSE parts in `f32` lane by lane in the exe's order, the x87 parts at the running
//! thread's precision ([`Real`]: `f32` on main, `f64` on the Havok threads) with a float store
//! wherever the exe stores one; a double constant times a value is the product rounded once at that
//! precision. Every stack slot a callee reads, or that lies within 64 bytes behind one, is written
//! as the exe writes it, in its 0x100-byte frame.

use super::maths::{self, Vec4};
use super::FAMILY;
use crate::crt;
use crate::native::{float_precision, Real};
use engine_core::estimate;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{typed_call, Engine};

/// The float table indexed by a motion's quality bytes (`010c7948`, 256 floats).
const QUALITY_TABLE: u32 = 0x010c_7948;
/// The vector bad velocities are reset to (`01268370`, in `.data`).
const VELOCITY_RESET: u32 = 0x0126_8370;
/// The validity test's limit (`010cbf80`, `1e6` in each lane) and absolute-value mask
/// (`01017d10`).
const VELOCITY_LIMIT: f32 = 1.0e6;
const ABS_MASK: u32 = 0x7fff_ffff;
/// The doubles: `0.5` (`01011588`), `4 / pi^2` (`010ce4b0`), the largest angle `0.9` as a float
/// widened (`0106b9e8`), the cosine series' three coefficients (`010ce4a8`, `010ce4a0`,
/// `010ce498`), pi as a float widened (`0101ff40`) and the packed orientation's scale
/// (`010ce488`).
const HALF: u64 = 0x3fe0_0000_0000_0000;
const ANGLE_FACTOR: u64 = 0x3fd9_f02f_49ea_9737;
const ANGLE_LIMIT: u64 = 0x3fec_cccc_c000_0000;
const SERIES: [u64; 3] = [
    0x3fea_5597_0000_0000,
    0x3fc0_b52c_a000_0000,
    0x3fa6_bca5_4000_0000,
];
const PI: u64 = 0x4009_21fb_6000_0000;
const PACKED_SCALE: u64 = 0x3f81_9999_a000_0000;
/// The float the largest angle is replaced by (`010177e8`, `0.9`).
const ANGLE_LIMIT_FLOAT: u32 = 0x3f66_6666;

/// `004b4ab0` (the rows times a vector), `hkVector4::setRotatedDir`, `hkQuaternion::setMul`, the
/// quaternion's normalisation, the rotation from a quaternion and
/// `hkVector4Util::packQuaternionIntoInt32`.
const ROWS_TIMES_VECTOR: u32 = 0x004b_4ab0;
const SET_ROTATED_DIR: u32 = 0x00c7_f700;
const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
const QUATERNION_NORMALIZE: u32 = 0x0056_11c0;
const SET_ROTATION: u32 = 0x00cb_2d90;
const PACK_QUATERNION: u32 = 0x00d9_75d0;

fn load(e: &Engine, at: u32) -> Vec4 {
    maths::load(e, at)
}

fn store(e: &mut Engine, at: u32, v: Vec4) {
    maths::store(e, at, v);
}

/// The 16 bytes at `from` copied to `to` (`MOVAPS` through a register).
fn copy(e: &mut Engine, to: u32, from: u32) {
    for lane in [0u32, 4, 8, 12] {
        let word = e.mem.u32(from.wrapping_add(lane));
        e.mem.set_u32(to.wrapping_add(lane), word);
    }
}

fn splat_mul(factor: f32, v: Vec4) -> Vec4 {
    v.map(|lane| factor * lane)
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    core::array::from_fn(|lane| a[lane] * b[lane])
}

fn add(a: Vec4, b: Vec4) -> Vec4 {
    core::array::from_fn(|lane| a[lane] + b[lane])
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    core::array::from_fn(|lane| a[lane] - b[lane])
}

/// `z + (y + x)` (`ADDSS` after the shuffles).
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn dot3(v: Vec4) -> f32 {
    sum3(mul(v, v))
}

/// `RCPPS` refined once: `(r + r) - ((r * x) * r)`.
fn refined_rcp(x: Vec4) -> Vec4 {
    x.map(|lane| {
        let r = estimate::rcp(lane);
        (r + r) - (r * lane) * r
    })
}

/// A value times a double constant, the product rounded once at the thread's precision (an
/// `FMUL qword` or a product with a double the x87 holds).
#[inline(always)]
fn times<R: Real>(value: R, constant: u64) -> R {
    R::narrow(value.wide() * f64::from_bits(constant))
}

/// A float store and load (`FSTP dword`, then `FLD`).
#[inline(always)]
fn round<R: Real>(value: R) -> R {
    R::load(value.store())
}

fn table(e: &Engine, quality: u8) -> u32 {
    e.mem.u32(QUALITY_TABLE + 4 * u32::from(quality))
}

/// Whether the first three lanes of both vectors are below `1e6` in absolute value and ordered
/// (`CMPLTPS` and `CMPEQPS`, `MOVMSKPS`).
fn valid(a: Vec4, b: Vec4) -> bool {
    (0..3).all(|lane| {
        let under = |v: f32| f32::from_bits(v.to_bits() & ABS_MASK) < VELOCITY_LIMIT;
        under(a[lane]) && under(b[lane])
    })
}

/// The factor `limit / root(value)`: the C runtime's root of the x87 value stored as a float,
/// one over it stored, times the float `limit` stored.
fn limit_factor<R: Real>(e: &mut Engine, value: R, limit: u32) -> f32 {
    let wide = value.wide();
    let root = typed_call!(crt::FAMILY, 0x00ec_6040, crt::math::ci_sqrt(e, wide));
    let root = R::narrow(root).store();
    let inverse = (R::ONE / R::load(root)).store();
    f32::from_bits((R::load(inverse) * R::load(limit)).store())
}

/// `1 - product` stored as a float, `+0` when below zero (a NaN stays).
fn clamped_damping<R: Real>(product: R) -> f32 {
    let factor = (R::ONE - product).store();
    if R::load(factor) < R::ZERO {
        0.0
    } else {
        f32::from_bits(factor)
    }
}

/// `m_linearVelocity` (`+0xD0`) damped by `m_linearDamping` (`+0xB4`) and `m_angularVelocity`
/// (`+0xE0`) by `m_angularDamping` (`+0xB8`) over the step's `m_deltaTime` (`hkStepInfo` `+8`).
fn damp<R: Real>(e: &mut Engine, info: u32, state: u32) {
    let step = R::load(e.mem.u32(info + 8));
    let linear = clamped_damping(R::load(e.mem.u32(state + 0xb4)) * step);
    let damped = splat_mul(linear, load(e, state + 0xd0));
    store(e, state + 0xd0, damped);
    let angular = clamped_damping(step * R::load(e.mem.u32(state + 0xb8)));
    let damped = splat_mul(angular, load(e, state + 0xe0));
    store(e, state + 0xe0, damped);
}

/// The linear velocity gains `m_gravityFactor` (`+0x11E`, an `hkHalf`) times the gravity.
fn add_gravity(e: &mut Engine, state: u32, gravity: u32) {
    let factor = f32::from_bits(u32::from(e.mem.u16(state + 0x11e)) << 16);
    let pull = splat_mul(factor, load(e, gravity));
    let velocity = add(pull, load(e, state + 0xd0));
    store(e, state + 0xd0, velocity);
}

/// The previous centre of mass (`+0x50`) takes the current one (`+0x60`) with the step's
/// `m_startTime` (`hkStepInfo` `+0`) in its fourth lane.
fn keep_previous_centre(e: &mut Engine, info: u32, state: u32) {
    copy(e, state + 0x50, state + 0x60);
    let start = x87_quiet_bits(e.mem.u32(info));
    e.mem.set_u32(state + 0x5c, start);
}

/// The validity test of a motion's own velocities (both reset when it fails) and the previous
/// centre.
fn check_velocities(e: &mut Engine, info: u32, state: u32) {
    if !valid(load(e, state + 0xd0), load(e, state + 0xe0)) {
        copy(e, state + 0xd0, VELOCITY_RESET);
        copy(e, state + 0xe0, VELOCITY_RESET);
    }
    keep_previous_centre(e, info, state);
}

/// The fourth lane of the rotation delta: `((1 - c1 x) - c2 x2) - x2 (x c3)`, `x2` the float
/// `x * x`.
fn cosine_series<R: Real>(x: R, squared: u32) -> u32 {
    let squared = R::load(squared);
    let value = R::ONE - times(x, SERIES[0]);
    let value = value - times(squared, SERIES[1]);
    (value - squared * times(x, SERIES[2])).store()
}

/// Where one integration keeps its vectors: the linear velocity it reads (a scaled one stored back
/// at `linear_target`, if anywhere), its copy's slot, the angular velocity (scaled in place), its
/// copy's slot, and the frame slots of the rotation and its delta.
struct Integration {
    linear: u32,
    linear_copy: u32,
    linear_target: Option<u32>,
    angular: u32,
    angular_copy: u32,
    rotation: u32,
    delta: u32,
}

/// The integration both functions share: the linear speed limit `table[+0xBC]`, the new centre of
/// mass (`+0x60`, `m_invDeltaTime` in its fourth lane), the previous rotation (`+0x70`), the half
/// angle with its squared length times `4 / pi^2` as the estimate, the largest angle
/// `table[+0xBD] * step` (0.9 at most), a larger estimate scaling the angular velocity and the half
/// angle to it, the cosine series, the rotation times the delta normalised, `m_deltaAngle`
/// (`+0xA0`, the doubled delta with `root * pi` in its fourth lane), the new rotation (`+0x80`),
/// the transform's rotation from it and its translation (`+0x40`: the centre minus the rotated
/// local centre `+0x90`).
fn integrate<R: Real>(e: &mut Engine, info: u32, state: u32, at: &Integration) {
    let linear = load(e, at.linear);
    store(e, at.linear_copy, linear);
    let top = R::load(table(e, e.mem.u8(state + 0xbc)));
    let speed_squared = R::load(dot3(linear).to_bits());
    let mut moving = linear;
    if speed_squared > top * top {
        let limit = table(e, e.mem.u8(state + 0xbc));
        let factor = limit_factor(e, speed_squared, limit);
        moving = splat_mul(factor, linear);
        if let Some(target) = at.linear_target {
            store(e, target, moving);
        }
    }
    let step_bits = e.mem.u32(info + 8);
    let step = f32::from_bits(x87_quiet_bits(step_bits));
    let moved = add(splat_mul(step, moving), load(e, state + 0x60));
    store(e, state + 0x60, moved);
    let inverse_step = x87_quiet_bits(e.mem.u32(info + 0xc));
    e.mem.set_u32(state + 0x6c, inverse_step);
    copy(e, at.rotation, state + 0x80);
    let angular_quality = e.mem.u8(state + 0xbd);
    copy(e, state + 0x70, at.rotation);
    let half = f32::from_bits(times(R::load(step_bits), HALF).store());
    let angular = load(e, at.angular);
    store(e, at.angular_copy, angular);
    let delta = splat_mul(half, angular);
    store(e, at.delta, delta);
    let estimate = times(R::load(dot3(delta).to_bits()), ANGLE_FACTOR).store();
    let allowed = R::load(table(e, angular_quality)) * R::load(step_bits);
    let mut allowed = R::load(allowed.store());
    if allowed.wide() > f64::from_bits(ANGLE_LIMIT) {
        allowed = R::load(ANGLE_LIMIT_FLOAT);
    }
    let allowed = allowed.store();
    let allowed_squared = (R::load(allowed) * R::load(allowed)).store();
    let angle = if R::load(allowed_squared) >= R::load(estimate) {
        estimate
    } else {
        // Too fast a turn: the angular velocity and the half angle scaled to the largest angle.
        let factor = limit_factor(e, R::load(estimate), allowed);
        store(e, at.angular, splat_mul(factor, angular));
        store(e, at.delta, splat_mul(factor, delta));
        allowed_squared
    };
    let angle = R::load(angle);
    let squared = (angle * angle).store();
    let cosine = cosine_series(angle, squared);
    e.mem.set_u32(at.delta + 0xc, cosine);
    let (rotation, delta) = (Ptr::new(at.rotation), Ptr::new(at.delta));
    typed_call!(
        FAMILY,
        QUATERNION_SET_MUL,
        maths::quaternion_set_mul(e, rotation, delta, rotation)
    );
    typed_call!(FAMILY, QUATERNION_NORMALIZE, maths::normalize(e, rotation));
    let delta = load(e, at.delta);
    store(e, state + 0xa0, add(delta, delta));
    let wide = angle.wide();
    let root = typed_call!(crt::FAMILY, 0x00ec_6040, crt::math::ci_sqrt(e, wide));
    let root = R::load(R::narrow(root).store());
    e.mem.set_u32(state + 0xac, times(root, PI).store());
    copy(e, state + 0x80, at.rotation);
    let (columns, rotation) = (Ptr::new(state + 0x10), Ptr::new(state + 0x80));
    typed_call!(
        FAMILY,
        SET_ROTATION,
        maths::rotation_from_quaternion(e, columns, rotation)
    );
    let rotated = maths::rotate(load(e, state + 0x90), &maths::columns(e, state + 0x10));
    let translation = sub(load(e, state + 0x60), rotated);
    store(e, state + 0x40, translation);
}

/// One velocity's limit after the step: its squared length above `top` (a float) or NaN scales it
/// to `table[quality]`, a NaN then resets it.
fn limit_one<R: Real>(e: &mut Engine, at: u32, quality: u32, squared: f32, top: u32) {
    let squared = R::load(squared.to_bits());
    let nan = squared.wide().is_nan();
    if R::load(top) < squared || nan {
        let limit = table(e, e.mem.u8(quality));
        let factor = limit_factor(e, squared, limit);
        let scaled = splat_mul(factor, load(e, at));
        store(e, at, scaled);
        if nan {
            copy(e, at, VELOCITY_RESET);
        }
    }
}

/// The velocities brought back under their limits after the step: the linear one (its copy kept
/// at `copy`) against `table[+0xBC]` squared, the angular one against `table[+0xBD]` squared.
fn limit_velocities<R: Real>(e: &mut Engine, state: u32, copy_at: u32) {
    let angular_quality = e.mem.u8(state + 0xbd);
    let linear = load(e, state + 0xd0);
    let quality = e.mem.u8(state + 0xbc);
    let angular_top = R::load(table(e, angular_quality));
    let angular_top = (angular_top * angular_top).store();
    store(e, copy_at, linear);
    let top = R::load(table(e, quality));
    let speed_squared = dot3(linear);
    let spin_squared = dot3(load(e, state + 0xe0));
    let top = (top * top).store();
    limit_one::<R>(e, state + 0xd0, state + 0xbc, speed_squared, top);
    limit_one::<R>(e, state + 0xe0, state + 0xbd, spin_squared, angular_top);
}

/// The deactivation bookkeeping (`hkpMotion`, `hkpSolverInfo`): `m_deactivationIntegrateCounter`
/// (`+9`) counts up; on every fourth step one of the two checks runs (index 1 on a multiple of 16,
/// which restarts it; 256 sets 0xFF and checks nothing). A check keeps the larger of the motion's
/// energy and the fourth lane of `m_deactivationRefPosition[index]`, then compares the distance to
/// the reference with `m_maxDistSqrd[index]` and the packed reference orientation with the rotation
/// against `m_maxRotSqrd[index]` of `m_deactivationInfo[m_deactivationClass]`. Within both,
/// `m_deactivationNumInactiveFrames[index]` counts up (held at 64 and above); otherwise it is
/// cleared, the reference takes the centre and the orientation is packed again. Both keep
/// `m_deactivationNumInactiveFramesSelectFlag[index]` in bits 14 and up.
fn deactivation_step<R: Real>(e: &mut Engine, solver: u32, state: u32) {
    let counter = u32::from(e.mem.u8(state + 9)) + 1;
    e.mem.set_u8(state + 9, counter as u8);
    if counter & 3 != 0 {
        return;
    }
    let index = if counter & 0xf != 0 {
        0
    } else if counter == 0x100 {
        e.mem.set_u8(state + 9, 0xff);
        return;
    } else {
        e.mem.set_u8(state + 9, 0);
        1
    };
    let mut radius = R::load(e.mem.u32(state + 0xb0));
    if radius > R::ONE {
        radius = R::ONE;
    }
    let radius = round(radius);
    let speed_squared = dot3(load(e, state + 0xd0));
    let spin_squared = dot3(load(e, state + 0xe0));
    let energy = (radius * radius) * R::load(spin_squared.to_bits());
    let energy = R::load((energy + R::load(speed_squared.to_bits())).store());
    let slot = state + 0xfc + 16 * index;
    let previous = R::load(e.mem.u32(slot));
    let larger = if energy < previous { previous } else { energy };
    e.mem.set_u32(slot, larger.store());
    let class = u32::from(e.mem.u8(state + 0xbe));
    let reference = state + 0xf0 + 16 * index;
    let centre = load(e, state + 0x60);
    let distance = R::load(dot3(sub(load(e, reference), centre)).to_bits());
    let limits = solver + 0x64 + 0x1c * class;
    let max_distance = R::load(e.mem.u32(limits + 0x10 + 4 * index));
    let mut still = not_below(max_distance, distance);
    if still {
        let packed = e.mem.u32(state + 0x110 + 4 * index);
        let byte = |shift: u32| R::narrow(f64::from(((packed >> shift) & 0xff) as i32 - 0x80));
        let unpacked: Vec4 =
            [0, 8, 16, 24].map(|shift| f32::from_bits(times(byte(shift), PACKED_SCALE).store()));
        let max_rotation = f32::from_bits(u32::from(e.mem.u16(limits + 0x18 + 2 * index)) << 16);
        let turn = sub(unpacked, load(e, state + 0x80));
        let squares = mul(turn, turn);
        let total = (squares[3] + squares[1]) + (squares[2] + squares[0]);
        still = not_below(R::load(max_rotation.to_bits()), R::load(total.to_bits()));
    }
    let select = u16::from(e.mem.u8(solver + 0x125 + index));
    let frames_at = state + 0xa + 2 * index;
    let frames = e.mem.u16(frames_at) & 0x7f;
    if still {
        let next = frames - (frames >> 6) + 1;
        e.mem
            .set_u16(frames_at, (((select << 7) | frames) << 7) | next);
    } else {
        e.mem.set_u16(frames_at, ((select << 7) | frames) << 7);
        // The centre with its fourth lane cleared (`ANDPS` with `010cbfc0`).
        for lane in [0u32, 4, 8] {
            let word = e.mem.u32(state + 0x60 + lane);
            e.mem.set_u32(reference + lane, word);
        }
        e.mem.set_u32(reference + 12, 0);
        let rotation = Ptr::new(state + 0x80);
        let word = typed_call!(FAMILY, PACK_QUATERNION, maths::pack_quaternion(e, rotation));
        e.mem.set_u32(state + 0x110 + 4 * index, word);
    }
}

/// The smaller of `least` and the larger of the two inactive frame counts (bits 0 to 6 of `+0xA`
/// and `+0xC`).
fn fewest_inactive_frames(e: &Engine, state: u32, least: i32) -> i32 {
    let second = i32::from(e.mem.u16(state + 0xc) & 0x7f);
    let first = i32::from(e.mem.u16(state + 0xa) & 0x7f);
    least.min(first.max(second))
}

/// The rows of `+0x10` times the vector at `vector`, into `out` (`004b4ab0`).
fn rows_times(e: &mut Engine, out: u32, state: u32, vector: u32) {
    let (out, rows, vector) = (Ptr::new(out), Ptr::new(state + 0x10), Ptr::new(vector));
    typed_call!(
        FAMILY,
        ROWS_TIMES_VECTOR,
        maths::rows_times_vector(e, out, rows, vector)
    );
}

/// The vector at `vector` rotated by the columns of `+0x10`, into `out` (`setRotatedDir`).
fn rotated_dir(e: &mut Engine, out: u32, state: u32, vector: u32) {
    let (out, rotation, vector) = (Ptr::new(out), Ptr::new(state + 0x10), Ptr::new(vector));
    typed_call!(
        FAMILY,
        SET_ROTATED_DIR,
        maths::set_rotated_dir(e, out, rotation, vector)
    );
}

// Typed from 00d28a30
/// `hkRigidMotionUtilApplyForcesAndStep` (engine map; cdecl with the `hkpSolverInfo`, the
/// `hkStepInfo`, the gravity, the motion list, the count and the offset of the `hkpMotion` in each
/// listed object): answers the fewest inactive frames (`0x7FFFFFFF` without motions). By the motion
/// type (`+8`): 5 nothing (not counted); 6 the gravity and the damping, the angular momentum kept
/// through the step (the angular velocity through the rows times the refined reciprocal of
/// `m_inertiaAndMassInv` `+0xC0`, rotated), the validity test, the integration, the angular
/// velocity made again from the momentum, then the limits; 7 the damping, 4 nothing, any other the
/// gravity and the damping, then the validity test and the integration. Every counted motion then
/// goes through the deactivation step.
pub fn apply_forces_and_step(
    e: &mut Engine,
    solver_info: Ptr,
    info: Ptr,
    gravity: Ptr,
    motions: Ptr,
    count: i32,
    offset: u32,
) -> i32 {
    if float_precision() {
        forces_and_step::<f32>(e, solver_info, info, gravity, motions, count, offset)
    } else {
        forces_and_step::<f64>(e, solver_info, info, gravity, motions, count, offset)
    }
}

fn forces_and_step<R: Real>(
    e: &mut Engine,
    solver_info: Ptr,
    info: Ptr,
    gravity: Ptr,
    motions: Ptr,
    count: i32,
    offset: u32,
) -> i32 {
    let mut least = i32::MAX;
    if count <= 0 {
        return least;
    }
    let (solver, info, gravity) = (solver_info.addr(), info.addr(), gravity.addr());
    let list = motions.addr();
    e.with_stack(0x100, |e, frame| {
        let frame = frame.addr();
        for n in 0..count as u32 {
            let state = e.mem.u32(list.wrapping_add(4 * n)).wrapping_add(offset);
            let kind = e.mem.u8(state + 8);
            if kind == 5 {
                continue;
            }
            if kind == 6 {
                add_gravity(e, state, gravity);
                damp::<R>(e, info, state);
                rows_times(e, frame + 0xd0, state, state + 0xe0);
                let momentum = mul(
                    refined_rcp(load(e, state + 0xc0)),
                    load(e, frame + 0xd0),
                );
                store(e, frame + 0xd0, momentum);
                rotated_dir(e, frame + 0xf0, state, frame + 0xd0);
                check_velocities(e, info, state);
                let at = Integration {
                    linear: state + 0xd0,
                    linear_copy: frame + 0x30,
                    linear_target: Some(state + 0xd0),
                    angular: state + 0xe0,
                    angular_copy: frame + 0x30,
                    rotation: frame + 0x40,
                    delta: frame + 0x90,
                };
                integrate::<R>(e, info, state, &at);
                rows_times(e, frame + 0xe0, state, frame + 0xf0);
                let spin = mul(load(e, frame + 0xe0), load(e, state + 0xc0));
                store(e, frame + 0xe0, spin);
                rotated_dir(e, state + 0xe0, state, frame + 0xe0);
                limit_velocities::<R>(e, state, frame + 0x30);
            } else {
                if kind != 4 && kind != 7 {
                    add_gravity(e, state, gravity);
                }
                if kind != 4 {
                    damp::<R>(e, info, state);
                }
                check_velocities(e, info, state);
                let at = Integration {
                    linear: state + 0xd0,
                    linear_copy: frame + 0x30,
                    linear_target: Some(state + 0xd0),
                    angular: state + 0xe0,
                    angular_copy: frame + 0x30,
                    rotation: frame + 0x50,
                    delta: frame + 0xa0,
                };
                integrate::<R>(e, info, state, &at);
            }
            deactivation_step::<R>(e, solver, state);
            least = fewest_inactive_frames(e, state, least);
        }
    });
    least
}

// Typed from 00d29bf0
/// `hkRigidMotionUtilApplyAccumulators` (engine map; cdecl with the `hkpSolverInfo`, the
/// `hkStepInfo`, the `hkpVelocityAccumulator`s (0x80 bytes per motion), the motion list, the count
/// and the offset): answers the fewest inactive frames like [`apply_forces_and_step`]. By the motion
/// type: 0 and 6 keep the angular momentum (the accumulator's `+0x20` times the refined reciprocal
/// of the inverse inertia, rotated), then as 3: the velocities from the accumulator (the angular
/// one rotated by the motion's columns) and the step taken with its `+0x40` and its `+0x50`
/// rotated; 4 the step with the motion's own velocities; 2 and 7 everything from the accumulator.
/// Those take the validity test of the step's two vectors, the previous centre and the integration;
/// type 6 then takes its angular velocity from the momentum (through the transposed rows, times the
/// inverse inertia, rotated). Every motion then goes through the limits and the deactivation step.
pub fn apply_accumulators(
    e: &mut Engine,
    solver_info: Ptr,
    info: Ptr,
    accumulators: Ptr,
    motions: Ptr,
    count: i32,
    offset: u32,
) -> i32 {
    if float_precision() {
        accumulators_step::<f32>(e, solver_info, info, accumulators, motions, count, offset)
    } else {
        accumulators_step::<f64>(e, solver_info, info, accumulators, motions, count, offset)
    }
}

fn accumulators_step<R: Real>(
    e: &mut Engine,
    solver_info: Ptr,
    info: Ptr,
    accumulators: Ptr,
    motions: Ptr,
    count: i32,
    offset: u32,
) -> i32 {
    let mut least = i32::MAX;
    if count <= 0 {
        return least;
    }
    let (solver, info) = (solver_info.addr(), info.addr());
    let (first, list) = (accumulators.addr(), motions.addr());
    e.with_stack(0x100, |e, frame| {
        let frame = frame.addr();
        for n in 0..count as u32 {
            let state = e.mem.u32(list.wrapping_add(4 * n)).wrapping_add(offset);
            let accumulator = first.wrapping_add(0x80 * n);
            let kind = e.mem.u8(state + 8);
            let steps = match kind {
                0 | 3 | 6 => {
                    if kind != 3 {
                        let angular = load(e, accumulator + 0x20);
                        let momentum = mul(refined_rcp(load(e, state + 0xc0)), angular);
                        store(e, frame + 0x80, momentum);
                        rotated_dir(e, frame + 0xd0, state, frame + 0x80);
                    }
                    copy(e, state + 0xd0, accumulator + 0x10);
                    let angular = load(e, accumulator + 0x20);
                    let rotated = maths::rotate(angular, &maths::columns(e, state + 0x10));
                    store(e, state + 0xe0, rotated);
                    copy(e, frame + 0xa0, accumulator + 0x40);
                    rotated_dir(e, frame + 0x70, state, accumulator + 0x50);
                    true
                }
                4 => {
                    copy(e, frame + 0x70, state + 0xe0);
                    copy(e, frame + 0xa0, state + 0xd0);
                    true
                }
                2 | 7 => {
                    copy(e, state + 0xd0, accumulator + 0x10);
                    copy(e, state + 0xe0, accumulator + 0x20);
                    copy(e, frame + 0x70, accumulator + 0x50);
                    copy(e, frame + 0xa0, accumulator + 0x40);
                    true
                }
                _ => false,
            };
            if steps {
                if !valid(load(e, frame + 0xa0), load(e, frame + 0x70)) {
                    copy(e, frame + 0xa0, VELOCITY_RESET);
                    copy(e, frame + 0x70, VELOCITY_RESET);
                }
                keep_previous_centre(e, info, state);
                let at = Integration {
                    linear: frame + 0xa0,
                    linear_copy: frame + 0xa0,
                    linear_target: None,
                    angular: frame + 0x70,
                    angular_copy: frame + 0x70,
                    rotation: frame + 0x40,
                    delta: frame + 0x90,
                };
                integrate::<R>(e, info, state, &at);
            }
            if kind == 6 {
                copy(e, state + 0xd0, accumulator + 0x10);
                let momentum = load(e, frame + 0xd0);
                let sum = maths::rotate(momentum, &maths::rows(e, state + 0x10));
                let spin = mul(sum, load(e, state + 0xc0));
                store(e, frame + 0xe0, spin);
                rotated_dir(e, state + 0xe0, state, frame + 0xe0);
            }
            limit_velocities::<R>(e, state, frame + 0xf0);
            deactivation_step::<R>(e, solver, state);
            least = fewest_inactive_frames(e, state, least);
        }
    });
    least
}

/// `!(a < b)` as the x87 compare takes it: true unless `a` is below `b` (a NaN gives true).
fn not_below<R: Real>(a: R, b: R) -> bool {
    a.partial_cmp(&b) != Some(core::cmp::Ordering::Less)
}

/// The damping factor `1 - damping * step`, `+0` below zero (a NaN stays): the product and the
/// difference in `f64`, stored as a float (`00d29830`'s steps at 53 bits, as its translation).
fn damping_factor(damping: f32, step: f32) -> f32 {
    let factor = (1.0 - f64::from(damping) * f64::from(step)) as f32;
    if factor < 0.0 {
        0.0
    } else {
        factor
    }
}

/// A motion's velocities damped by `+0xB4` (linear) and `+0xB8` (angular) over the step (the
/// info's `+8` through the x87).
fn damp_velocities(e: &mut Engine, info: u32, state: u32) {
    let step = f32::from_bits(x87_quiet_bits(e.mem.u32(info + 8)));
    let linear = damping_factor(e.mem.f32(state + 0xb4), step);
    let damped = splat_mul(linear, load(e, state + 0xd0));
    store(e, state + 0xd0, damped);
    let angular = damping_factor(e.mem.f32(state + 0xb8), step);
    let damped = splat_mul(angular, load(e, state + 0xe0));
    store(e, state + 0xe0, damped);
}

/// The position between the previous (`+0x50`) and the new one (`+0x60`) by `(the info's start
/// time - the previous fourth lane) * the new fourth lane` (in `f64`, stored as a float):
/// `(1 - blend) * previous + new * blend`, into `target`.
fn blend_position(e: &mut Engine, info: u32, state: u32, target: u32) {
    let blend = ((f64::from(e.mem.f32(info)) - f64::from(e.mem.f32(state + 0x5c)))
        * f64::from(e.mem.f32(state + 0x6c))) as f32;
    let kept = splat_mul(1.0 - blend, load(e, state + 0x50));
    let taken = load(e, state + 0x60).map(|lane| lane * blend);
    store(e, target, add(kept, taken));
}

/// The identity inertia: the three columns at `+0x50` zeroed with `1.0` on the diagonal.
fn identity_inertia(e: &mut Engine, accumulator: u32) {
    for column in [0x50u32, 0x60, 0x70] {
        store(e, accumulator + column, [0.0; 4]);
    }
    for one in [0x50u32, 0x64, 0x78] {
        e.mem.set_f32(accumulator + one, 1.0);
    }
}

/// The accumulator's `+8`: the motion's `+0x11E` short shifted up 16 bits.
fn store_group(e: &mut Engine, state: u32, accumulator: u32) {
    let group = (e.mem.i16(state + 0x11e) as i32) << 16;
    e.mem.set_i32(accumulator + 8, group);
}

// Typed from 00d29830
/// `hkRigidMotionUtilApplyForcesAndBuildAccumulators` (engine map; cdecl with the `hkStepInfo`, the
/// motion list, the count, the offset of the motion in each listed object and the accumulators,
/// 0x80 bytes each): answers the accumulator after the last. By the motion type: 0, 3 and 6 damp
/// the velocities, transpose the motion's rotation into the accumulator's inertia columns (+0x50,
/// `hkMatrix3::setTranspose`, directly) and take type 0, the inverse inertia (+0x30), the linear
/// velocity (+0x10), the blended position (+0x40), the angular velocity through the transposed
/// columns (+0x20), the class byte (+4) and the group (+8); 2 and 7 damp and take type 0 or 2 with
/// both velocities as they are and the identity inertia; 4 takes type 1, no inverse inertia, the
/// position, the velocities and the identity; 5 type 1 and zeros; any other nothing. The blend and
/// the damping are in `f64`, stored as floats, as the translation (the solver set-up runs on the
/// Havok threads, at 53 bits).
pub fn apply_forces_and_build_accumulators(
    e: &mut Engine,
    info: Ptr,
    motions: Ptr,
    count: i32,
    offset: u32,
    accumulators: Ptr,
) -> Ptr {
    let mut accumulator = accumulators.addr();
    if count <= 0 {
        return accumulators;
    }
    let (info, list) = (info.addr(), motions.addr());
    for n in 0..count as u32 {
        let state = e.mem.u32(list.wrapping_add(4 * n)).wrapping_add(offset);
        match e.mem.u8(state + 8) {
            0 | 3 | 6 => {
                damp_velocities(e, info, state);
                let (columns, rotation) = (Ptr::new(accumulator + 0x50), Ptr::new(state + 0x10));
                typed_call!(
                    FAMILY,
                    0x00cd_4ba0,
                    maths::set_transpose(e, columns, rotation)
                );
                e.mem.set_u8(accumulator, 0);
                copy(e, accumulator + 0x30, state + 0xc0);
                copy(e, accumulator + 0x10, state + 0xd0);
                blend_position(e, info, state, accumulator + 0x40);
                let angular = load(e, state + 0xe0);
                let transposed = maths::columns(e, accumulator + 0x50);
                store(e, accumulator + 0x20, maths::rotate(angular, &transposed));
                e.mem
                    .set_u32(accumulator + 4, u32::from(e.mem.u8(state + 0xbe)));
                store_group(e, state, accumulator);
            }
            kind @ (2 | 7) => {
                e.mem.set_u8(accumulator, if kind == 7 { 2 } else { 0 });
                damp_velocities(e, info, state);
                copy(e, accumulator + 0x30, state + 0xc0);
                blend_position(e, info, state, accumulator + 0x40);
                copy(e, accumulator + 0x20, state + 0xe0);
                copy(e, accumulator + 0x10, state + 0xd0);
                identity_inertia(e, accumulator);
                e.mem
                    .set_u32(accumulator + 4, u32::from(e.mem.u8(state + 0xbe)));
                store_group(e, state, accumulator);
            }
            4 => {
                e.mem.set_u8(accumulator, 1);
                store(e, accumulator + 0x30, [0.0; 4]);
                copy(e, accumulator + 0x40, state + 0x60);
                copy(e, accumulator + 0x20, state + 0xe0);
                copy(e, accumulator + 0x10, state + 0xd0);
                identity_inertia(e, accumulator);
                store_group(e, state, accumulator);
            }
            5 => {
                e.mem.set_u32(accumulator + 8, 0);
                e.mem.set_u8(accumulator, 1);
                for column in [0x30u32, 0x10, 0x20, 0x40, 0x50, 0x60, 0x70] {
                    store(e, accumulator + column, [0.0; 4]);
                }
            }
            _ => {}
        }
        accumulator = accumulator.wrapping_add(0x80);
    }
    Ptr::new(accumulator)
}
