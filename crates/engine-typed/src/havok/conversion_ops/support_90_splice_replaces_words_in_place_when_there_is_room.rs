use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00cde880
pub fn splice_replaces_words_in_place_when_there_is_room(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    remove: i32,
    source: u32,
    insert: i32,
) {
    let base = this.addr();
    let size = e.mem.i32(base + 4);
    let tail = size.wrapping_sub(index).wrapping_sub(remove);
    let new_size = size.wrapping_sub(remove).wrapping_add(insert);
    let capacity = (e.mem.u32(base + 8) & CAPACITY_MASK) as i32;
    if capacity < new_size {
        let mut wanted = capacity.wrapping_add(capacity);
        if new_size >= wanted {
            wanted = new_size;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), this, wanted, 2u32 as i32)
        );
    }
    let data = e.mem.u32(base);
    let after_insert = data.wrapping_add(index.wrapping_add(insert).wrapping_mul(2) as u32);
    let after_remove = data.wrapping_add(index.wrapping_add(remove).wrapping_mul(2) as u32);
    typed_call!(
        FAMILY,
        0x00d2_cc70,
        crate::havok::link_ops::hkmemutil::hk_mem_util_mem_move(
            e,
            after_insert,
            after_remove,
            tail.wrapping_mul(2) as u32
        )
    );
    let mut destination = e.mem.u32(base).wrapping_add((index as u32).wrapping_mul(2));
    let mut from = source;
    let mut remaining = insert;
    if remaining > 0 {
        loop {
            let word = e.mem.u16(from);
            e.mem.set_u16(destination, word);
            destination = destination.wrapping_add(2);
            from = from.wrapping_add(2);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    e.mem.set_i32(base + 4, new_size);
}

// Typed from 00cde920
pub fn insert_wrapper_splices_with_nothing_removed(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    source: u32,
    count: i32,
) {
    typed_call!(FAMILY,0x00cd_e880, crate::havok::conversion_ops::support_90_splice_replaces_words_in_place_when_there_is_room::splice_replaces_words_in_place_when_there_is_room(e, this, allocator, index, 0i32, source, count));
}
