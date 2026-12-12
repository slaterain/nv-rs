use super::layouts::HkpCharacterMotion;
use super::{load_vec, store_vec, zip_with};
use engine_core::prelude::*;
const INERTIA_AND_MASS_INV: u32 = 0xc0;
const ANGULAR_VELOCITY: u32 = 0xe0;

const APPLY_POINT_IMPULSE_SLOT: u32 = 0x50;
const APPLY_ANGULAR_IMPULSE_SLOT: u32 = 0x54;
// Typed from 00d1ed40
pub fn hkp_character_motion_set_inertia_local(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    matrix: Ptr,
) {
    let x = x87_quiet(e.mem.f32(matrix.addr()));
    let y = x87_quiet(e.mem.f32(matrix.addr() + 0x14));
    // `FCOM; TEST AH,5; JP`: the later value unless it is smaller.
    let larger = if y < x { x } else { y };
    let z = x87_quiet(e.mem.f32(matrix.addr() + 0x28));
    let largest = if z < larger { larger } else { z };
    // `FCOM` against 0: not above 0 (NaN included) gives 0.
    let inverse = if largest > 0.0 {
        crate::native::to_float(1.0f64 / largest as f64)
    } else {
        0.0
    };
    let inverse = x87_quiet(inverse);
    for lane in 0..3 {
        e.mem
            .set_f32(this.addr() + INERTIA_AND_MASS_INV + 4 * lane, inverse);
    }
}

// Typed from 00d1edd0
pub fn hkp_character_motion_set_inertia_inv_local(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    matrix: Ptr,
) {
    let x = x87_quiet(e.mem.f32(matrix.addr()));
    let y = x87_quiet(e.mem.f32(matrix.addr() + 0x14));
    // `FCOM; TEST AH,0x41; JNZ`: the later value unless it is larger.
    let smaller = if y > x { x } else { y };
    let z = x87_quiet(e.mem.f32(matrix.addr() + 0x28));
    let smallest = if z > smaller { smaller } else { z };
    let smallest = x87_quiet(smallest);
    for lane in 0..3 {
        e.mem
            .set_f32(this.addr() + INERTIA_AND_MASS_INV + 4 * lane, smallest);
    }
}

// Typed from 00d1ef50
pub fn hkp_character_motion_apply_angular_impulse(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    impulse: Ptr,
) {
    let me = this.addr();
    let inertia = load_vec(e, me + INERTIA_AND_MASS_INV);
    let j = load_vec(e, impulse.addr());
    let angular = load_vec(e, me + ANGULAR_VELOCITY);
    store_vec(
        e,
        me + ANGULAR_VELOCITY,
        zip_with(zip_with(inertia, j, |p, q| p * q), angular, |p, q| p + q),
    );
}

// Typed from 00d1efd0
pub fn hkp_character_motion_apply_force_ov2(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    delta_time: f32,
    force: Ptr,
    point: Ptr,
) {
    let f = load_vec(e, force.addr());
    e.with_stack(0x10, |e, impulse| {
        store_vec(e, impulse.addr(), f.map(|lane| delta_time * lane));
        e.vcall(
            this.addr(),
            APPLY_POINT_IMPULSE_SLOT,
            &args![impulse, point],
        );
    });
}

// Typed from 00d1f010
pub fn hkp_character_motion_apply_torque(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    delta_time: f32,
    torque: Ptr,
) {
    let t = load_vec(e, torque.addr());
    e.with_stack(0x10, |e, impulse| {
        store_vec(e, impulse.addr(), t.map(|lane| delta_time * lane));
        e.vcall(this.addr(), APPLY_ANGULAR_IMPULSE_SLOT, &args![impulse]);
    });
}
