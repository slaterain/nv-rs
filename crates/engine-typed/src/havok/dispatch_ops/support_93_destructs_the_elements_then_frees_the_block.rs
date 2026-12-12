use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
// Typed from 00d47fe0
pub fn destructs_the_elements_then_frees_the_block(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let array = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let count = e.mem.u32(array + 4) as i32;
    let data = e.mem.u32(array);
    if count > 0 {
        let mut element = data + 8;
        for _ in 0..count {
            let referenced = e.mem.u32(element);
            if referenced != 0 {
                e.call(RELEASE_REFERENCE, &args![referenced]);
            }
            e.mem.set_u32(element, 0);
            e.call(STRING_PTR_DESTRUCT, &args![element - 4]);
            e.call(STRING_PTR_DESTRUCT, &args![element - 8]);
            element += 0xc;
        }
    }
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(12);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![array, 0xc]);
    }
    this
}
