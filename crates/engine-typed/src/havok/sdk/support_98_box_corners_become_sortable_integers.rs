use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn sortable(bits: u32) -> u32 {
    ((((bits as i32) >> 31) as u32 | 0x8000_0001) ^ bits) >> 1
}
fn allocate_block(e: &mut Engine, bytes: u32) -> (u32, i32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    let request = e.mem.alloc(4);
    e.mem.set_u32(request, bytes);
    let block = e.vcall(allocator, SLOT_ALLOCATE, &args![request]).u32();
    let granted = e.mem.i32(request);
    e.mem.free(request);
    (block, granted)
}
fn capacity_word(granted: i32, unit_shift: u32) -> u32 {
    let mask = (1i32 << unit_shift) - 1;
    let units = granted.wrapping_add((granted >> 31) & mask) >> unit_shift;
    if units == 0 {
        0x8000_0000
    } else {
        units as u32
    }
}
fn free_block(e: &mut Engine, block: u32, capacity: u32, unit_shift: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    if (capacity as i32) >= 0 {
        let size = (capacity & 0x3fff_ffff) << unit_shift;
        e.vcall(allocator, SLOT_FREE, &args![block, size]);
    }
}
const SLOT_ALLOCATE: u32 = 0x0c;
const SLOT_FREE: u32 = 0x10;
// Typed from 00db0060
pub fn box_corners_become_sortable_integers(e: &mut Engine, this: u32, source: u32, value: u32) {
    let word = e.mem.u32(source);
    e.mem.set_u32(this, sortable(word));
    let word = e.mem.u32(source + 4);
    e.mem.set_u32(this + 4, sortable(word));
    let word = e.mem.u32(source + 8);
    e.mem.set_u32(this + 8, sortable(word));
    e.mem.set_u32(this + 0xc, value);
    let word = e.mem.u32(source + 0x10);
    e.mem.set_u32(this + 0x10, sortable(word).wrapping_add(1));
    let word = e.mem.u32(source + 0x14);
    e.mem.set_u32(this + 0x14, sortable(word).wrapping_add(1));
    let word = e.mem.u32(source + 0x18);
    e.mem.set_u32(this + 0x18, sortable(word).wrapping_add(1));
}

// Typed from 00db06c0
pub fn records_are_sorted_by_their_first_word_through_temporary_blocks(
    e: &mut Engine,
    blocks: u32,
    count: u32,
) {
    let rounded = count.wrapping_add(3) & 0xffff_fffc;
    // The pairs, `rounded * 8` bytes.
    let (pairs, pairs_capacity) = if rounded == 0 {
        typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        (0, 0x8000_0000)
    } else {
        let (block, granted) = allocate_block(e, rounded.wrapping_mul(8));
        (block, capacity_word(granted, 3))
    };
    let mut index = 0i32;
    while index < rounded as i32 {
        let key = e
            .mem
            .u32(blocks.wrapping_add((index as u32).wrapping_mul(0x20)));
        let at = pairs.wrapping_add((index as u32).wrapping_mul(8));
        e.mem.set_u32(at, key);
        e.mem.set_u32(at + 4, index as u32);
        index += 1;
    }
    // The sort's scratch, the same size.
    let (scratch, scratch_capacity) = if rounded == 0 {
        typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        (0, 0x8000_0000)
    } else {
        let (block, granted) = allocate_block(e, rounded.wrapping_mul(8));
        (block, capacity_word(granted, 3))
    };
    typed_call!(FAMILY,0x00da_0010, crate::havok::sdk::support_97_the_pairs_are_sorted_by_key_and_stay_stable::the_pairs_are_sorted_by_key_and_stay_stable(e, pairs, rounded as i32, scratch));
    free_block(e, scratch, scratch_capacity, 3);
    // The records in sorted order.
    let (copy, copy_capacity) = if count == 0 {
        typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        (0, 0x8000_0000)
    } else {
        let (block, granted) = allocate_block(e, count << 5);
        (block, capacity_word(granted, 5))
    };
    if (count as i32) > 0 {
        for slot in 0..count {
            let from = e
                .mem
                .u32(pairs.wrapping_add(slot.wrapping_mul(8)).wrapping_add(4));
            let source = blocks.wrapping_add(from << 5);
            let target = copy.wrapping_add(slot.wrapping_mul(0x20));
            for word in 0..8 {
                let value = e.mem.u32(source + 4 * word);
                e.mem.set_u32(target + 4 * word, value);
            }
        }
    }
    let units = (count << 5) >> 4;
    let mut unit = 0u32;
    while (unit as i32) < units as i32 {
        for word in 0..4 {
            let at = unit * 0x10 + 4 * word;
            let value = e.mem.u32(copy.wrapping_add(at));
            e.mem.set_u32(blocks.wrapping_add(at), value);
        }
        unit += 1;
    }
    free_block(e, copy, copy_capacity, 5);
    free_block(e, pairs, pairs_capacity, 3);
}
