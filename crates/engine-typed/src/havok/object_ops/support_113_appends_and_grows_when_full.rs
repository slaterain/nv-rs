use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn push_byte(e: &mut Engine, array: u32, value: u8) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 1u32 as i32)
        );
    }
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    e.mem.set_u8(data.wrapping_add(size), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;

// Typed from 00e317c0
pub fn appends_and_grows_when_full(e: &mut Engine, value: u8, array: Ptr) {
    push_byte(e, array.addr(), value);
}
