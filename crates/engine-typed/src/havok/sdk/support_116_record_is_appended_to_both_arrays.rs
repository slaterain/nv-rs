use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn push_slot(e: &mut Engine, array: u32, element_size: u32) -> u32 {
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff;
    if e.mem.u32(array.wrapping_add(4)) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
    let size = e.mem.u32(array.wrapping_add(4));
    let slot = e
        .mem
        .u32(array)
        .wrapping_add(size.wrapping_mul(element_size));
    e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
    slot
}
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router.wrapping_add(0x10))
}
// Typed from 00e48df0
pub fn record_is_appended_to_both_arrays(e: &mut Engine, this: Ptr, items: u32, count: i32) {
    let this = this.addr();
    let slot = push_slot(e, this.wrapping_add(0x14), 1);
    e.mem.set_u8(slot, count.to_le_bytes()[0]);
    for index in 0..count.max(0) as u32 {
        let value = e.mem.u16(items.wrapping_add(index.wrapping_mul(4)));
        let slot = push_slot(e, this.wrapping_add(8), 2);
        e.mem.set_u16(slot, value);
    }
}
