use super::{load_vec, store_vec};
use engine_core::prelude::*;
const ANGULAR_VELOCITY: u32 = 0xe0;
const CENTRE_OF_MASS: u32 = 0x60;
const INVERSE_INERTIA: u32 = 0xc0;
const LINEAR_VELOCITY: u32 = 0xd0;
fn cross_sse(r: Vec4, v: Vec4) -> Vec4 {
    use engine_core::sse::{mulps, subps};
    let minus = mulps(shufps(v, v, 0xc9), shufps(r, r, 0xd2));
    let plus = mulps(shufps(v, v, 0xd2), shufps(r, r, 0xc9));
    subps(plus, minus)
}
fn rotation(e: &Engine, motion: u32) -> (Vec4, Vec4, Vec4) {
    (
        load_vec(e, motion + ROTATION),
        load_vec(e, motion + ROTATION + 0x10),
        load_vec(e, motion + ROTATION + 0x20),
    )
}
fn rows_times_sse(v: Vec4, r0: Vec4, r1: Vec4, r2: Vec4, z_lane_first: bool) -> Vec4 {
    use engine_core::sse::{addps, mulps};
    let low = unpcklps(r0, r1);
    let high = unpckhps(r0, r1);
    let column_x = movlhps(low, r2);
    let column_y = shufps(movhlps(column_x, low), r2, 0xd4);
    let column_z = shufps(high, r2, 0xe4);
    let part_y = mulps(splat(v, 1), column_y);
    let part_x = mulps(splat(v, 0), column_x);
    let part_z = if z_lane_first {
        mulps(splat(v, 2), column_z)
    } else {
        mulps(column_z, splat(v, 2))
    };
    addps(addps(part_y, part_x), part_z)
}
fn rows_weighted(s: Vec4, r0: Vec4, r1: Vec4, r2: Vec4, old: Vec4) -> Vec4 {
    use engine_core::sse::{addps, mulps};
    let part_y = mulps(splat(s, 1), r1);
    let part_x = mulps(splat(s, 0), r0);
    let part_z = mulps(splat(s, 2), r2);
    addps(addps(addps(part_y, part_x), part_z), old)
}
fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}
const ROTATION: u32 = 0x10;

type Vec4 = [f32; 4];
fn movhlps(a: Vec4, b: Vec4) -> Vec4 {
    [b[2], b[3], a[2], a[3]]
}
fn movlhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], a[1], b[0], b[1]]
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}

fn sum3_sse(v: Vec4) -> f32 {
    engine_core::sse::add(v[2], engine_core::sse::add(v[1], v[0]))
}

// Typed from 00d1e9f0
pub fn hkp_box_motion_apply_point_impulse(e: &mut Engine, this: Ptr, impulse: Ptr, point: Ptr) {
    use engine_core::sse::{addps, mulps, subps};
    let motion = this.addr();
    let inverse = load_vec(e, motion + INVERSE_INERTIA);
    let impulse = load_vec(e, impulse.addr());
    let linear = addps(
        mulps(splat(inverse, 3), impulse),
        load_vec(e, motion + LINEAR_VELOCITY),
    );
    store_vec(e, motion + LINEAR_VELOCITY, linear);
    let arm = subps(
        load_vec(e, point.addr()),
        load_vec(e, motion + CENTRE_OF_MASS),
    );
    let torque = cross_sse(arm, impulse);
    let (r0, r1, r2) = rotation(e, motion);
    let local = mulps(rows_times_sse(torque, r0, r1, r2, false), inverse);
    let angular = rows_weighted(local, r0, r1, r2, load_vec(e, motion + ANGULAR_VELOCITY));
    store_vec(e, motion + ANGULAR_VELOCITY, angular);
}

// Typed from 00d1eaf0
pub fn hkp_box_motion_apply_angular_impulse(e: &mut Engine, this: Ptr, impulse: Ptr) {
    let motion = this.addr();
    let (r0, r1, r2) = rotation(e, motion);
    let impulse = load_vec(e, impulse.addr());
    let inverse = load_vec(e, motion + INVERSE_INERTIA);
    let local = engine_core::sse::mulps(rows_times_sse(impulse, r0, r1, r2, true), inverse);
    let angular = rows_weighted(local, r0, r1, r2, load_vec(e, motion + ANGULAR_VELOCITY));
    store_vec(e, motion + ANGULAR_VELOCITY, angular);
}

// Typed from 00d1eba0
pub fn hkp_box_motion_get_projected_point_velocity(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    normal: Ptr,
    velocity: Ptr,
    mass_factor: Ptr,
) {
    use engine_core::sse::{mulps, subps};
    let motion = this.addr();
    let centre = load_vec(e, motion + CENTRE_OF_MASS);
    let arm = subps(load_vec(e, point.addr()), centre);
    let normal = load_vec(e, normal.addr());
    let moment = cross_sse(arm, normal);
    let linear = mulps(load_vec(e, motion + LINEAR_VELOCITY), normal);
    let angular = mulps(load_vec(e, motion + ANGULAR_VELOCITY), moment);
    let total = engine_core::sse::add(sum3_sse(angular), sum3_sse(linear));
    e.mem
        .set_u32(velocity.addr(), x87_quiet_bits(total.to_bits()));
    let (r0, r1, r2) = rotation(e, motion);
    let carried = rows_times_sse(moment, r0, r1, r2, false);
    let inverse = load_vec(e, motion + INVERSE_INERTIA);
    let weighted = mulps(mulps(inverse, carried), carried);
    let sum = sum3_sse(weighted);
    // `FLD [+0xCC]`, `FADD` the scratch float (the x87 choice of NaN).
    let base = x87_load32(e.mem.u32(motion + INVERSE_INERTIA + 0xc));
    let mass = rounded(base + x87_m32(sum.to_bits()));
    e.mem.set_u32(mass_factor.addr(), store_float(mass));
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
