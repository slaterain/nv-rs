use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LARGE_BLOCK_ALLOCATOR: u32 = 0x28;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const LIST_COUNT: u32 = 0x234;
const LIST_OF_LISTS: u32 = 0x190;
fn add_freed_bytes(e: &mut Engine, base: u32, list: u32, before: u32) {
    let bytes = e
        .mem
        .u32(list + 0x28)
        .wrapping_sub(before)
        .wrapping_mul(e.mem.u32(list + 4));
    let freed = e.mem.u32(base + 0x1c).wrapping_add(bytes);
    e.mem.set_u32(base + 0x1c, freed);
}
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const FREE_LIST_SIZE: u32 = 0x34;
const VTABLE: u32 = 0x010d_1464;
// Typed from 00d5f750
pub fn hk_free_list_allocator_get_memory_statistics(e: &mut Engine, this: Ptr, stats: Ptr) {
    let base = this.addr();
    let stats = stats.addr();
    let section = base + 4;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    typed_call!(FAMILY,0x00dd_8d70, crate::havok::link_ops::hklargeblockallocator::the_heap_walk_visits_every_chunk_and_the_statistics_add_up(e, Ptr::new(base + LARGE_BLOCK_ALLOCATOR), Ptr::new(stats)));
    let mut sum_second = 0u32;
    let mut sum_fourth = 0u32;
    let mut sum_first = 0u32;
    if e.mem.i32(base + LIST_COUNT) > 0 {
        let mut slot = base + LIST_OF_LISTS;
        let mut index = 0i32;
        loop {
            let list = e.mem.u32(slot);
            let numbers = e.with_stack(0x18, |e, out| {
                typed_call!(FAMILY,0x00dd_7430, crate::havok::service_ops::hkfreelist::the_statistics_record_adds_the_block_sizes_and_counts_the_elements(e, Ptr::new(list), out));
                let at = out.addr();
                (e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 12))
            });
            if (e.mem.u32(list) != 0 || e.mem.u32(list + 0x20) < e.mem.u32(list + 0x24))
                && e.mem.u32(list + 4) > e.mem.u32(stats + 0x14)
            {
                let size = e.mem.u32(list + 4);
                e.mem.set_u32(stats + 0x14, size);
            }
            sum_second = sum_second.wrapping_add(numbers.1);
            sum_fourth = sum_fourth.wrapping_add(numbers.2);
            sum_first = sum_first.wrapping_add(numbers.0);
            slot += 4;
            index += 1;
            if index >= e.mem.i32(base + LIST_COUNT) {
                break;
            }
        }
    }
    let total = e.mem.u32(stats + 0xc).wrapping_add(sum_fourth);
    e.mem.set_u32(stats + 0xc, total);
    let used = e
        .mem
        .u32(stats + 4)
        .wrapping_add(sum_second.wrapping_sub(sum_first));
    e.mem.set_u32(stats + 4, used);
    let peak = e.mem.u32(base + 0x20);
    e.mem.set_u32(stats + 8, peak);
    let parent = e.mem.u32(base + 0x24);
    let available = e.vcall(parent, 0x18, &args![]).u32();
    if available == u32::MAX {
        e.mem.set_u32(stats + 0x10, available);
    } else {
        let total = e.mem.u32(stats + 0xc);
        e.mem.set_u32(stats + 0x10, total.wrapping_add(available));
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}

// Typed from 00d5fac0
pub fn hk_free_list_allocator_garbage_collect(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let section = base + 4;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let mut negative_seen = false;
    loop {
        let mut chain_seen = false;
        if e.mem.i32(base + LIST_COUNT) <= 0 {
            break;
        }
        let mut slot = base + LIST_OF_LISTS;
        let mut index = 0i32;
        loop {
            let list = e.mem.u32(slot);
            let before = e.mem.u32(list + 0x28);
            if (typed_call!(
                FAMILY,
                0x00dd_7680,
                crate::havok::sdk::hkfreelist::hk_free_list_find_garbage(e, Ptr::new(list))
            ) as i32)
                < 0
            {
                negative_seen = true;
            }
            if e.mem.u32(list + 0x10) != 0 {
                chain_seen = true;
            }
            typed_call!(
                FAMILY,
                0x00dd_7360,
                crate::havok::service_ops::hkfreelist::hk_free_list_free_all_free_blocks(
                    e,
                    Ptr::new(list)
                )
            );
            add_freed_bytes(e, base, list, before);
            index += 1;
            slot += 4;
            if index >= e.mem.i32(base + LIST_COUNT) {
                break;
            }
        }
        if !chain_seen || !negative_seen {
            break;
        }
    }
    typed_call!(
        FAMILY,
        0x00dd_8790,
        crate::havok::link_ops::hklargeblockallocator::hk_large_block_allocator_garbage_collect(
            e,
            Ptr::new(base + LARGE_BLOCK_ALLOCATOR)
        )
    );
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}

// Typed from 00d5feb0
pub fn hk_free_list_allocator_incremental_garbage_collect(e: &mut Engine, this: Ptr, count: i32) {
    let base = this.addr();
    let section = base + 4;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let mut wanted = if count < 1 { 1 } else { count };
    let start = e.mem.u32(base + 0xa98);
    let mut index = start;
    // The byte out is the exe's argument word, the collected count a local next to it.
    e.with_stack(8, |e, scratch| {
        let flag_slot = scratch.addr();
        let collected_slot = flag_slot + 4;
        e.mem.set_u32(flag_slot, count as u32);
        loop {
            let list = e.mem.u32(base + LIST_OF_LISTS + index.wrapping_mul(4));
            let before = e.mem.u32(list + 0x28);
            let flag = typed_call!(FAMILY,0x00dd_7c40, crate::havok::service_ops::support_99_the_walk_answers_its_flag_pointer::the_walk_answers_its_flag_pointer(e, list, flag_slot, wanted, collected_slot));
            if e.mem.u8(flag) != 0 {
                index = index.wrapping_add(1);
                if (index as i32) >= e.mem.i32(base + LIST_COUNT) {
                    index = 0;
                }
            }
            typed_call!(FAMILY,0x00dd_7360, crate::havok::service_ops::hkfreelist::hk_free_list_free_all_free_blocks(e, Ptr::new(list)));
            wanted = wanted.wrapping_sub(e.mem.u32(collected_slot) as i32);
            add_freed_bytes(e, base, list, before);
            if wanted <= 0 || index == start {
                break;
            }
        }
    });
    e.mem.set_u32(base + 0xa98, index);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}

// Typed from 00d5ffd0
pub fn hk_free_list_allocator_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    typed_call!(
        FAMILY,
        0x00d5_ff50,
        crate::havok::service_ops::hkfreelistallocator::hk_free_list_allocator_quit(e, this)
    );
    let mut list = base + 0xa94;
    let mut remaining = 0x28i32;
    loop {
        list = list.wrapping_sub(FREE_LIST_SIZE);
        typed_call!(
            FAMILY,
            0x00dd_7200,
            crate::havok::service_ops::hkfreelist::clearing_frees_both_chains_and_zeroes_the_fields(
                e,
                Ptr::new(list)
            )
        );
        remaining -= 1;
        if remaining < 0 {
            break;
        }
    }
    typed_call!(
        FAMILY,
        0x00dd_7ec0,
        crate::havok::dispatch_ops::hklargeblockallocator::hk_large_block_allocator_destructor(
            e,
            Ptr::new(base + LARGE_BLOCK_ALLOCATOR)
        )
    );
    e.call(DELETE_CRITICAL_SECTION, &args![base + 4]);
    typed_call!(
        FAMILY,
        0x00cb_f1a0,
        crate::havok::fields::object_reset_word(e, Ptr::new(base))
    );
}

// Typed from 00d603e0
pub fn hk_free_list_allocator_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d5_ffd0,
        crate::havok::link_ops::hkfreelistallocator::hk_free_list_allocator_destructor(e, this)
    );
    this
}
