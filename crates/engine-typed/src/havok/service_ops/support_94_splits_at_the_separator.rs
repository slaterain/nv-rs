use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STRING_ALLOCATOR_SLOT: u32 = 0x0c;
fn push_word_with(e: &mut Engine, array: u32, value: u32, allocator_slot: u32) {
    make_room_with(e, array, 4, allocator_slot);
    let size = e.mem.u32(array.wrapping_add(4));
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
}
fn make_room_with(e: &mut Engine, array: u32, element_size: u32, allocator_slot: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array.wrapping_add(8)) & CAPACITY_MASK;
    if e.mem.u32(array.wrapping_add(4)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(allocator_slot));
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
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;

// Typed from 00d61910
pub fn splits_at_the_separator(e: &mut Engine, this: Ptr, separator: u8, pieces: Ptr) -> i32 {
    let data = e.mem.u32(this.addr());
    push_word_with(e, pieces.addr(), data, STRING_ALLOCATOR_SLOT);
    let mut count = e.mem.i32(pieces.addr().wrapping_add(4));
    let mut found = typed_call!(FAMILY,0x00d6_1600, crate::havok::dispatch_ops::support_94_finds_a_character_below_the_end::finds_a_character_below_the_end(e, this, separator, 1_i32, 0x7fff_ffff_i32));
    while found >= 0 {
        let data = e.mem.u32(this.addr());
        e.mem.set_u8(data.wrapping_add(found as u32), 0);
        let data = e.mem.u32(this.addr());
        let next = data.wrapping_add(found as u32).wrapping_add(1);
        push_word_with(e, pieces.addr(), next, STRING_ALLOCATOR_SLOT);
        count = e.mem.i32(pieces.addr().wrapping_add(4));
        found = typed_call!(FAMILY,0x00d6_1600, crate::havok::dispatch_ops::support_94_finds_a_character_below_the_end::finds_a_character_below_the_end(e, this, separator, found.wrapping_add(1), 0x7fff_ffff_i32));
    }
    count
}
