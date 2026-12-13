use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d9e3f0
pub fn an_element_is_appended_with_the_running_counter(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    b: u32,
    c: u32,
) {
    let this = this.addr();
    let array = this.wrapping_add(0x20);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                0x10u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    let element = size.wrapping_shl(4).wrapping_add(e.mem.u32(array));
    e.mem.set_u32(element, a);
    e.mem.set_u32(element + 4, b);
    e.mem.set_u32(element + 8, c);
    let counter = e.mem.u32(this + 0xc);
    e.mem.set_u32(element + 0xc, counter);
    e.mem.set_u32(this + 0xc, counter.wrapping_add(1));
}
