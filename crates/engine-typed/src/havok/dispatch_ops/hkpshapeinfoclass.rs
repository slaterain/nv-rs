use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;
// Typed from 00e00830
pub fn hkp_shape_info_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010e_8824);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 0x24);
    e.mem.set_u32(base + 0x20, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(base + 0x1c);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 6]);
    }
    e.mem.set_u32(base + 0x1c, 0);
    e.mem.set_u32(base + 0x24, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let count = e.mem.i32(base + 0x14);
    let strings = e.mem.u32(base + 0x10);
    if count > 0 {
        for index in 0..count as u32 {
            e.call(
                STRING_PTR_DESTRUCTOR,
                &args![strings.wrapping_add(4 * index)],
            );
        }
    }
    let capacity = e.mem.u32(base + 0x18);
    e.mem.set_u32(base + 0x14, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(base + 0x10);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) * 4]);
    }
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x18, 0x8000_0000);
    let reference = e.mem.u32(base + 8);
    if reference != 0 {
        e.call(REMOVE_REFERENCE, &args![reference]);
    }
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base, 0x0102_e388);
}
