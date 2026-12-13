use engine_core::prelude::*;

// Typed from 00c86480
pub fn hkp_motion_set_mass_inv(e: &mut Engine, this: Ptr, inverse_mass: u32) {
    e.mem
        .set_u32(this.addr() + 0xcc, x87_quiet_bits(inverse_mass));
}
