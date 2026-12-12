use engine_core::prelude::*;
fn far_distance_bits(e: &Engine) -> u32 {
    x87_quiet_bits(e.mem.u32(FAR_DISTANCE))
}
const FAR_DISTANCE: u32 = 0x0104_da48;
// Typed from 00d34770
pub fn hkp_simple_closest_contact_collector_reset(e: &mut Engine, this: Ptr) {
    let far = far_distance_bits(e);
    e.mem.set_u8(this.addr() + 8, 0);
    e.mem.set_u32(this.addr() + 0x2c, far);
    e.mem.set_u32(this.addr() + 4, far);
}
