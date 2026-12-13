use super::layouts::HkpCharacterMotion;
use super::{load_vec, store_vec};
use engine_core::prelude::*;
use engine_core::sse::{add as add_lanes, addps, mulps, subps};
const ANGULAR_VELOCITY: u32 = 0xe0;
const CENTER_OF_MASS: u32 = 0x60;
const INERTIA_AND_MASS_INV: u32 = 0xc0;
const LINEAR_VELOCITY: u32 = 0xd0;
fn inverse_mass(e: &Engine, this: Ptr<HkpCharacterMotion>) -> f32 {
    e.mem.f32(this.addr() + INERTIA_AND_MASS_INV + 0xc)
}

fn shuffle_c9(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn shuffle_d2(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}

type Vec4 = [f32; 4];
// Typed from 00d1eec0
pub fn hkp_character_motion_apply_point_impulse(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    impulse: Ptr,
    point: Ptr,
) {
    let me = this.addr();
    let mass_inv = inverse_mass(e, this);
    let j = load_vec(e, impulse.addr());
    let linear = load_vec(e, me + LINEAR_VELOCITY);
    store_vec(
        e,
        me + LINEAR_VELOCITY,
        addps(mulps([mass_inv; 4], j), linear),
    );

    let centre = load_vec(e, me + CENTER_OF_MASS);
    let r = subps(load_vec(e, point.addr()), centre);
    let j = load_vec(e, impulse.addr());
    let first = mulps(shuffle_c9(j), shuffle_d2(r));
    let second = mulps(shuffle_d2(j), shuffle_c9(r));
    let inertia = load_vec(e, me + INERTIA_AND_MASS_INV);
    let torque = mulps(subps(second, first), inertia);
    let angular = load_vec(e, me + ANGULAR_VELOCITY);
    store_vec(e, me + ANGULAR_VELOCITY, addps(torque, angular));
}

// Typed from 00d1ef80
pub fn hkp_character_motion_apply_force(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    delta_time: f32,
    force: Ptr,
) {
    let me = this.addr();
    let f = load_vec(e, force.addr());
    let mass_inv = inverse_mass(e, this);
    let linear = load_vec(e, me + LINEAR_VELOCITY);
    let impulse = mulps([mass_inv; 4], mulps([delta_time; 4], f));
    store_vec(e, me + LINEAR_VELOCITY, addps(impulse, linear));
}

// Typed from 00d1f050
pub fn hkp_character_motion_get_projected_point_velocity(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    point: Ptr,
    normal: Ptr,
    out_velocity: Ptr,
    out_inverse_mass: Ptr,
) {
    let me = this.addr();
    let centre = load_vec(e, me + CENTER_OF_MASS);
    let r = subps(load_vec(e, point.addr()), centre);
    let n = load_vec(e, normal.addr());
    let linear = load_vec(e, me + LINEAR_VELOCITY);
    let along = mulps(linear, n);
    let first = mulps(shuffle_c9(n), shuffle_d2(r));
    let second = mulps(shuffle_d2(n), shuffle_c9(r));
    let angular = load_vec(e, me + ANGULAR_VELOCITY);
    let turning = mulps(subps(first, second), angular);
    let turning_sum = add_lanes(turning[2], add_lanes(turning[1], turning[0]));
    let along_sum = add_lanes(along[2], add_lanes(along[1], along[0]));
    e.mem.set_f32(
        out_velocity.addr(),
        x87_quiet(add_lanes(turning_sum, along_sum)),
    );
    let mass_inv = x87_quiet(inverse_mass(e, this));
    e.mem.set_f32(out_inverse_mass.addr(), mass_inv);
}
