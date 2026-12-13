use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RELEASE_HELD: u32 = 0x00c9_05b0;
fn free_words(e: &mut Engine, base: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 0x2c);
    e.mem.set_u32(base + 0x28, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(base + 0x24);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(2);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(base + 0x24, 0);
    e.mem.set_u32(base + 0x2c, 0x8000_0000);
}
// Typed from 00d26760
pub fn releases_and_frees_the_array(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let held = e.mem.u32(base + 0x18);
    e.mem.set_u32(base, 0x010c_e390);
    e.mem.set_u32(base + 0x10, 0x010c_e370);
    e.call(RELEASE_HELD, &args![held]);
    free_words(e, base);
    e.mem.set_u32(base + 0x10, 0x010c_6fb0);
    e.mem.set_u32(base, 0x0102_e388);
}
