use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d0bb20
pub fn releases_the_items_and_the_array(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010c_d3c4);
    e.mem.set_u32(base + 8, 0x010c_d3b4);
    e.mem.set_u32(base + 0xc, 0x010c_d3a4);
    e.mem.set_u32(base + 0x10, 0x010c_d394);
    for slot in 0..6u32 {
        let at = base + 0x18 + slot * 4;
        let item = e.mem.u32(at);
        if item != 0 {
            e.call(0x00c9_05b0, &args![item]);
            e.mem.set_u32(at, 0);
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 0x40);
    e.mem.set_u32(base + 0x3c, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(base + 0x38);
        let bytes = (capacity & 0x3fff_ffff) * 4;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(base + 0x38, 0);
    e.mem.set_u32(base + 0x40, 0x8000_0000);
    e.mem.set_u32(base + 0x10, 0x010c_cf7c);
    e.mem.set_u32(base + 0xc, 0x010c_925c);
    e.mem.set_u32(base + 8, 0x010c_b1c4);
    e.mem.set_u32(base, 0x0102_e388);
}
