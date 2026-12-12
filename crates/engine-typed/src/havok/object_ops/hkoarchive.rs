use engine_core::prelude::*;

// Typed from 00d607e0
pub fn hk_oarchive_is_ok(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    let writer = e.mem.u32(this.addr() + 8);
    e.vcall(writer, 0xc, &args![value]);
    value
}
