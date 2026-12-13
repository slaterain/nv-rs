use super::layouts::HkpCharacterMotion;
use super::store_vec;
use engine_core::prelude::*;
const INERTIA_AND_MASS_INV: u32 = 0xc0;
fn write_diagonal(e: &mut Engine, out: Ptr, value: f32) {
    for row in 0..3 {
        store_vec(e, out.addr() + 0x10 * row, [0.0; 4]);
    }
    for row in 0..3 {
        e.mem.set_f32(out.addr() + 0x14 * row, value);
    }
}

// Typed from 00d1ee40
pub fn hkp_character_motion_get_inertia_inv_local(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    out: Ptr,
) {
    let value = x87_quiet(e.mem.f32(this.addr() + INERTIA_AND_MASS_INV));
    write_diagonal(e, out, value);
}
