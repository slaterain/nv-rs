use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00cd1d80
pub fn splice_replaces_a_range_without_growing(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    remove_count: i32,
    source: u32,
    insert_count: i32,
) {
    let size = e.mem.i32(this.addr() + 4);
    let tail_count = size.wrapping_sub(index).wrapping_sub(remove_count);
    let new_size = size.wrapping_sub(remove_count).wrapping_add(insert_count);
    let capacity = (e.mem.u32(this.addr() + 8) & 0x3fff_ffff) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let count = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), this, count, 4u32 as i32)
        );
    }
    let data = e.mem.u32(this.addr());
    let source_start = data.wrapping_add((index.wrapping_add(remove_count) as u32).wrapping_mul(4));
    let destination = data.wrapping_add((index.wrapping_add(insert_count) as u32).wrapping_mul(4));
    typed_call!(
        FAMILY,
        0x00d2_cc70,
        crate::havok::link_ops::hkmemutil::hk_mem_util_mem_move(
            e,
            destination,
            source_start,
            (tail_count as u32).wrapping_mul(4)
        )
    );
    let mut target = e
        .mem
        .u32(this.addr())
        .wrapping_add((index as u32).wrapping_mul(4));
    let mut from = source;
    let mut remaining = insert_count;
    while remaining > 0 {
        let word = e.mem.u32(from);
        e.mem.set_u32(target, word);
        target = target.wrapping_add(4);
        from = from.wrapping_add(4);
        remaining -= 1;
    }
    e.mem.set_i32(this.addr() + 4, new_size);
}

// Typed from 00cd1e20
pub fn insert_grows_to_the_larger_of_the_new_size_and_twice_the_capacity(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    source: u32,
    count: i32,
) {
    typed_call!(
        FAMILY,
        0x00cd_1d80,
        crate::havok::conversion_ops::hkvisualdebugger::splice_replaces_a_range_without_growing(
            e, this, allocator, index, 0i32, source, count
        )
    );
}
