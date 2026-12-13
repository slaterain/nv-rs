use super::layouts::HkpCharacterMotion;
use engine_core::prelude::*;
fn reciprocal_of_first_lane(e: &Engine, this: Ptr<HkpCharacterMotion>) -> f32 {
    let m = x87_quiet(e.mem.f32(this.addr() + INERTIA_AND_MASS_INV));
    crate::native::to_float(1.0f64 / m as f64)
}
fn write_diagonal(e: &mut Engine, out: Ptr, value: f32) {
    for row in 0..3 {
        store_vec(e, out.addr() + 0x10 * row, [0.0; 4]);
    }
    for row in 0..3 {
        e.mem.set_f32(out.addr() + 0x14 * row, value);
    }
}
const INERTIA_AND_MASS_INV: u32 = 0xc0;
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
type Vec4 = [f32; 4];
// Typed from 00d1ecc0
pub fn hkp_character_motion_get_inertia_local(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    out: Ptr,
) {
    let inverse = reciprocal_of_first_lane(e, this);
    write_diagonal(e, out, x87_quiet(inverse));
}

// Typed from 00d1ed00
pub fn hkp_character_motion_get_inertia_world(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    out: Ptr,
) {
    let inverse = reciprocal_of_first_lane(e, this);
    write_diagonal(e, out, x87_quiet(inverse));
}

// Typed from 00d1ee80
pub fn hkp_character_motion_get_inertia_inv_world(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    out: Ptr,
) {
    let value = x87_quiet(e.mem.f32(this.addr() + INERTIA_AND_MASS_INV));
    write_diagonal(e, out, value);
}
