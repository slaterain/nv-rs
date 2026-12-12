use super::{add_lanes, load_vec, mul, shufps, store_vec};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn inertia_diagonal(e: &Engine, this: u32) -> u32 {
    let mut value = x87_quiet(e.mem.f32(this + INVERSE_INERTIA));
    if f64::from(value) < e.mem.f64(INERTIA_FLOOR) {
        value = x87_quiet(e.mem.f32(INERTIA_FLOOR_REPLACEMENT));
    }
    x87_quiet(crate::native::to_float(1.0 / f64::from(value))).to_bits()
}
fn write_diagonal(e: &mut Engine, out: u32, diagonal: u32) {
    for lane in 0..12 {
        e.mem.set_u32(out + 4 * lane, 0);
    }
    for place in [0, 0x14, 0x28] {
        e.mem.set_u32(out + place, diagonal);
    }
}
const INERTIA_FLOOR: u32 = 0x010c_9300;
const INERTIA_FLOOR_REPLACEMENT: u32 = 0x0104_da4c;
const INVERSE_INERTIA: u32 = 0xc0;
fn write_inverse_inertia(e: &mut Engine, this: u32, out: u32) {
    let diagonal = x87_quiet_bits(e.mem.u32(this + INVERSE_INERTIA));
    write_diagonal(e, out, diagonal);
}
const ANGULAR_VELOCITY: u32 = 0xe0;
const CENTRE_OF_MASS: u32 = 0x60;
const LINEAR_VELOCITY: u32 = 0xd0;

fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}

const APPLY_FORCE_SLOT: u32 = 0x50;
const APPLY_TORQUE_SLOT: u32 = 0x54;
// Typed from 00d1e1d0
pub fn hkp_sphere_motion_get_inertia_local(e: &mut Engine, this: Ptr, out: Ptr) {
    let diagonal = inertia_diagonal(e, this.addr());
    write_diagonal(e, out.addr(), diagonal);
}

// Typed from 00d1e230
pub fn hkp_sphere_motion_get_inertia_world(e: &mut Engine, this: Ptr, out: Ptr) {
    let diagonal = inertia_diagonal(e, this.addr());
    write_diagonal(e, out.addr(), diagonal);
}

// Typed from 00d1e290
pub fn hkp_sphere_motion_set_inertia_local(e: &mut Engine, this: Ptr, inertia: Ptr) {
    let first = x87_quiet(e.mem.f32(inertia.addr()));
    let second = x87_quiet(e.mem.f32(inertia.addr() + 0x14));
    let larger = if second < first { first } else { second };
    let third = x87_quiet(e.mem.f32(inertia.addr() + 0x28));
    let largest = if third < larger { larger } else { third };
    let inverse = if largest > 0.0 {
        crate::native::to_float(1.0 / f64::from(largest))
    } else {
        0.0
    };
    for lane in 0..3 {
        e.mem
            .set_f32(this.addr() + INVERSE_INERTIA + 4 * lane, inverse);
    }
}

// Typed from 00d1e390
pub fn hkp_sphere_motion_get_inertia_inv_local(e: &mut Engine, this: Ptr, out: Ptr) {
    write_inverse_inertia(e, this.addr(), out.addr());
}

// Typed from 00d1e3d0
pub fn hkp_sphere_motion_get_inertia_inv_world(e: &mut Engine, this: Ptr, out: Ptr) {
    write_inverse_inertia(e, this.addr(), out.addr());
}

// Typed from 00d1e410
pub fn hkp_sphere_motion_apply_point_impulse(e: &mut Engine, this: Ptr, impulse: Ptr, point: Ptr) {
    let base = this.addr();
    let inverse = load_vec(e, base + INVERSE_INERTIA);
    let force = load_vec(e, impulse.addr());
    let linear = engine_core::sse::addps(
        engine_core::sse::mulps(splat(inverse, 3), force),
        load_vec(e, base + LINEAR_VELOCITY),
    );
    store_vec(e, base + LINEAR_VELOCITY, linear);
    let centre = load_vec(e, base + CENTRE_OF_MASS);
    let arm = engine_core::sse::subps(load_vec(e, point.addr()), centre);
    let force = load_vec(e, impulse.addr());
    let first = engine_core::sse::mulps(shufps(force, force, 0xc9), shufps(arm, arm, 0xd2));
    let second = engine_core::sse::mulps(shufps(force, force, 0xd2), shufps(arm, arm, 0xc9));
    let torque = engine_core::sse::mulps(
        engine_core::sse::subps(second, first),
        load_vec(e, base + INVERSE_INERTIA),
    );
    let angular = engine_core::sse::addps(torque, load_vec(e, base + ANGULAR_VELOCITY));
    store_vec(e, base + ANGULAR_VELOCITY, angular);
}

// Typed from 00d1e4a0
pub fn hkp_sphere_motion_apply_angular_impulse(e: &mut Engine, this: Ptr, impulse: Ptr) {
    let base = this.addr();
    let inverse = load_vec(e, base + INVERSE_INERTIA);
    let change = mul(inverse, load_vec(e, impulse.addr()));
    let angular = add_lanes(change, load_vec(e, base + ANGULAR_VELOCITY));
    store_vec(e, base + ANGULAR_VELOCITY, angular);
}

// Typed from 00d1e4d0
pub fn hkp_sphere_motion_apply_force(e: &mut Engine, this: Ptr, delta_time: f32, force: Ptr) {
    let base = this.addr();
    let scaled = engine_core::sse::mulps([delta_time; 4], load_vec(e, force.addr()));
    let inverse_mass = splat(load_vec(e, base + INVERSE_INERTIA), 3);
    let linear = engine_core::sse::addps(
        engine_core::sse::mulps(inverse_mass, scaled),
        load_vec(e, base + LINEAR_VELOCITY),
    );
    store_vec(e, base + LINEAR_VELOCITY, linear);
}

// Typed from 00d1e520
pub fn hkp_sphere_motion_apply_force_ov2(
    e: &mut Engine,
    this: Ptr,
    delta_time: f32,
    force: Ptr,
    point: Ptr,
) {
    let scaled: Vec4 = mul([delta_time; 4], load_vec(e, force.addr()));
    e.with_stack(0x10, |e, local| {
        store_vec(e, local.addr(), scaled);
        e.vcall(this.addr(), APPLY_FORCE_SLOT, &args![local, point]);
    });
}

// Typed from 00d1e560
pub fn hkp_sphere_motion_apply_torque(e: &mut Engine, this: Ptr, delta_time: f32, torque: Ptr) {
    let scaled: Vec4 = mul([delta_time; 4], load_vec(e, torque.addr()));
    e.with_stack(0x10, |e, local| {
        store_vec(e, local.addr(), scaled);
        e.vcall(this.addr(), APPLY_TORQUE_SLOT, &args![local]);
    });
}
