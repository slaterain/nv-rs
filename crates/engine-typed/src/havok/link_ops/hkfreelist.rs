use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COMPARE_ADDRESSES: u32 = 0x00dd_70f0;
fn chain_length(e: &Engine, head: u32) -> u32 {
    let mut count = 0u32;
    let mut element = head;
    while element != 0 {
        element = e.mem.u32(element);
        count = count.wrapping_add(1);
    }
    count
}
fn free_element_addresses(e: &mut Engine, this: Ptr, entries: u32, clear_run: bool) -> (u32, u32) {
    let base = this.addr();
    let allocator = e.mem.u32(base + 0x30);
    let bytes = entries.wrapping_mul(4);
    let array = e.vcall(allocator, 0x18, &args![bytes]).u32();
    if array == 0 {
        return (0, bytes);
    }
    let mut index = 0u32;
    let mut element = e.mem.u32(base);
    while element != 0 {
        e.mem.set_u32(array + index * 4, element);
        element = e.mem.u32(element);
        index += 1;
    }
    let mut run = e.mem.u32(base + 0x20);
    while run < e.mem.u32(base + 0x24) {
        e.mem.set_u32(array + index * 4, run);
        run = run.wrapping_add(e.mem.u32(base + 4));
        index += 1;
    }
    if clear_run {
        e.mem.set_u32(base + 0x24, 0);
        e.mem.set_u32(base + 0x20, 0);
    }
    if (entries as i32) > 1 {
        typed_call!(FAMILY,0x00dd_7d00, crate::havok::dispatch_ops::hkpworldoperationutil::hk_algorithm_quick_sort_recursive_hkp_simulation_island(e, array, 0u32 as i32, (entries - 1) as i32, COMPARE_ADDRESSES));
    }
    (array, bytes)
}
// Typed from 00dd7510
pub fn the_reinitialisation_frees_the_blocks_and_runs_the_constructor(
    e: &mut Engine,
    this: Ptr,
    element_size: u32,
    alignment: u32,
    block_size: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00dd_7200,
        crate::havok::service_ops::hkfreelist::clearing_frees_both_chains_and_zeroes_the_fields(
            e, this
        )
    );
    e.call(
        0x00dd_74b0,
        &args![this, element_size, alignment, block_size, allocator],
    )
    .u32()
}

// Typed from 00dd7650
pub fn the_wrapper_passes_its_words_on_and_returns_this(
    e: &mut Engine,
    this: Ptr,
    element_size: u32,
    alignment: u32,
    block_size: u32,
    allocator: u32,
) -> Ptr {
    e.call(
        0x00dd_74b0,
        &args![this, element_size, alignment, block_size, allocator],
    )
    .u32();
    this
}

// Typed from 00dd78f0
pub fn hk_free_list_walk_memory(
    e: &mut Engine,
    this: Ptr,
    callback: u32,
    context_a: u32,
    context_b: u32,
) {
    let base = this.addr();
    let spare = e.mem.u32(base + 0x10);
    typed_call!(
        FAMILY,
        0x00dd_72f0,
        crate::havok::dispatch_ops::hkfreelist::hk_free_list_walk_memory_block_list(
            e, this, spare, callback, context_a, context_b
        )
    );
    let head = e.mem.u32(base + 0xc);
    if head == 0 && e.mem.u32(base) == head {
        return;
    }
    let count = chain_length(e, head);
    let allocator = e.mem.u32(base + 0x30);
    let block_bytes = count.wrapping_mul(4);
    let blocks = e.vcall(allocator, 0x18, &args![block_bytes]).u32();
    if blocks == 0 {
        return;
    }
    let mut block = e.mem.u32(base + 0xc);
    let mut slot = blocks;
    while block != 0 {
        e.mem.set_u32(slot, block);
        block = e.mem.u32(block);
        slot = slot.wrapping_add(4);
    }
    if (count as i32) > 1 {
        typed_call!(FAMILY,0x00dd_7d00, crate::havok::dispatch_ops::hkpworldoperationutil::hk_algorithm_quick_sort_recursive_hkp_simulation_island(e, blocks, 0u32 as i32, (count - 1) as i32, COMPARE_ADDRESSES));
    }
    let run_length =
        e.mem.u32(base + 0x24).wrapping_sub(e.mem.u32(base + 0x20)) / e.mem.u32(base + 4);
    let free_count = run_length.wrapping_add(chain_length(e, e.mem.u32(base)));
    let (free, free_bytes) = free_element_addresses(e, this, free_count, false);
    if free == 0 {
        let allocator = e.mem.u32(base + 0x30);
        e.vcall(allocator, 8, &args![blocks]);
        return;
    }
    let free_end = free.wrapping_add(free_bytes);
    let mut cursor = free;
    let mut index = 0u32;
    let call_for = |e: &mut Engine, element: u32, flag_word: u32| {
        let element_size = e.mem.u32(base + 4);
        e.call(
            callback,
            &args![element, element_size, flag_word, context_a, context_b],
        );
    };
    if count != 0 {
        // Blocks while free elements are left to compare against.
        while index < count && cursor < free_end {
            let candidate = e.mem.u32(blocks + index * 4);
            let elements = e.mem.u32(candidate + 0xc);
            let element_size = e.mem.u32(base + 4);
            let first = e.mem.u32(candidate + 8);
            let block_end = element_size.wrapping_mul(elements).wrapping_add(first);
            let mut element = first;
            while element < block_end {
                // Past the last free element the exe still compares with the word after the
                // array (whatever the heap holds there), as here.
                let is_free = element == e.mem.u32(cursor);
                let flag = candidate & 0xffff_ff00 | u32::from(!is_free);
                call_for(e, element, flag);
                if is_free {
                    cursor = cursor.wrapping_add(4);
                }
                element = element.wrapping_add(e.mem.u32(base + 4));
            }
            index += 1;
        }
        // The remaining blocks cannot have free elements.
        while index < count {
            let candidate = e.mem.u32(blocks + index * 4);
            let mut element = e.mem.u32(candidate + 8);
            let mut counted = 0u32;
            while counted < e.mem.u32(candidate + 0xc) {
                call_for(e, element, 1);
                element = element.wrapping_add(e.mem.u32(base + 4));
                counted += 1;
            }
            index += 1;
        }
    }
    let allocator = e.mem.u32(base + 0x30);
    e.vcall(allocator, 0x1c, &args![free, free_bytes]);
    let allocator = e.mem.u32(base + 0x30);
    e.vcall(allocator, 0x1c, &args![blocks, block_bytes]);
}
