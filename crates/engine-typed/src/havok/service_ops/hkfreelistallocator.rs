use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LARGE_BLOCK_ALLOCATOR: u32 = 0x28;
const LIST_COUNT: u32 = 0x234;
const LIST_OF_LISTS: u32 = 0x190;
const FREE_LIST_COUNT: u32 = 0x29;
const FREE_LIST_SIZE: u32 = 0x34;
const POOL: u32 = 0x240;
const POOL_END: u32 = 0x23c;
const POOL_NEXT: u32 = 0x238;
const SIZE_TABLE: u32 = 0xec;
const VTABLE: u32 = 0x010d_1464;
// Typed from 00d5ff50
pub fn hk_free_list_allocator_quit(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.i32(base + LIST_COUNT) > 0 {
        let mut next_index = 1i32;
        let mut slot = base + LIST_OF_LISTS;
        loop {
            let list = e.mem.u32(slot);
            if list != 0 {
                typed_call!(FAMILY,0x00d5_fc70, crate::havok::dispatch_ops::hkfreelistallocator::giving_back_the_last_list_moves_the_pool_down(e, this, list));
                if next_index < e.mem.i32(base + LIST_COUNT) {
                    let mut later = next_index;
                    let mut at = slot + 4;
                    loop {
                        if e.mem.u32(at) == list {
                            e.mem.set_u32(at, 0);
                        }
                        later += 1;
                        at += 4;
                        if later >= e.mem.i32(base + LIST_COUNT) {
                            break;
                        }
                    }
                }
            }
            next_index += 1;
            slot += 4;
            if next_index.wrapping_sub(1) >= e.mem.i32(base + LIST_COUNT) {
                break;
            }
        }
    }
    typed_call!(FAMILY,0x00dd_7fc0, crate::havok::service_ops::hklargeblockallocator::gives_the_segments_back_and_resets_the_state(e, Ptr::new(base + LARGE_BLOCK_ALLOCATOR)));
}

// Typed from 00d60270
pub fn hk_free_list_allocator_hk_free_list_allocator(
    e: &mut Engine,
    this: Ptr,
    parent: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    typed_call!(
        FAMILY,
        0x00cf_6da0,
        crate::havok::dispatch_ops::hkwin32criticalsection::hk_critical_section_hk_critical_section(
            e,
            Ptr::new(base + 4),
            0xfa0u32
        )
    );
    e.mem.set_u32(base + 0x24, parent);
    typed_call!(FAMILY,0x00dd_8d40, crate::havok::service_ops::hklargeblockallocator::hk_large_block_allocator_hk_large_block_allocator(e, Ptr::new(base + LARGE_BLOCK_ALLOCATOR), parent));
    e.mem.set_u32(base + LIST_COUNT, 0);
    for index in 0..=0x28u32 {
        typed_call!(
            FAMILY,
            0x00dd_7110,
            crate::havok::sdk::hkfreelist::the_default_constructor_clears_all_but_the_word_at_8(
                e,
                Ptr::new(base + POOL + index * FREE_LIST_SIZE)
            )
        );
    }
    e.mem.set_u32(base + 0xa98, 0);
    e.mem.set_u32(base + 0x1c, 0);
    e.mem.set_u32(base + 0x20, 0);
    typed_call!(FAMILY,0x00d5_fb70, crate::havok::dispatch_ops::hkfreelistallocator::hk_free_list_allocator_set_memory_soft_limit(e, this, 0x7fff_ffff));
    e.mem.set_u32(base + POOL_NEXT, base + POOL);
    e.mem.set_u32(
        base + POOL_END,
        base + POOL + FREE_LIST_COUNT * FREE_LIST_SIZE,
    );
    for index in 0..FREE_LIST_COUNT {
        e.mem.set_u32(base + SIZE_TABLE + index * 4, 0);
    }
    let list = typed_call!(FAMILY,0x00d6_0020, crate::havok::dispatch_ops::hkfreelistallocator::a_new_size_appends_a_list_and_a_known_size_gives_it_back(e, this, 0x200, 0x80, 0x1_0000));
    e.mem.set_u32(base + 0x16c, list);
    let list = typed_call!(FAMILY,0x00d6_0020, crate::havok::dispatch_ops::hkfreelistallocator::a_new_size_appends_a_list_and_a_known_size_gives_it_back(e, this, 0x100, 0x20, 0x8000));
    e.mem.set_u32(base + 0x12c, list);
    let list = typed_call!(FAMILY,0x00d6_0020, crate::havok::dispatch_ops::hkfreelistallocator::a_new_size_appends_a_list_and_a_known_size_gives_it_back(e, this, 0, 4, 0x100));
    e.mem.set_u32(base + SIZE_TABLE, list);
    let list = typed_call!(FAMILY,0x00d6_0020, crate::havok::dispatch_ops::hkfreelistallocator::a_new_size_appends_a_list_and_a_known_size_gives_it_back(e, this, 0x220, 0x80, 0x5000));
    for size in 0x210..=0x280u32 {
        e.mem.set_u32(base + SIZE_TABLE + (size >> 4) * 4, list);
    }
    for size in (0x10..=0x280u32).rev().step_by(0x10) {
        let slot = base + SIZE_TABLE + (size >> 4) * 4;
        if e.mem.u32(slot) == 0 {
            let alignment = if size < 0x40 { 0x10 } else { 0x20 };
            let block_size = if size >= 0x100 { size << 4 } else { 0x1000 };
            let list = typed_call!(FAMILY,0x00d6_0020, crate::havok::dispatch_ops::hkfreelistallocator::a_new_size_appends_a_list_and_a_known_size_gives_it_back(e, this, size, alignment, block_size));
            e.mem.set_u32(slot, list);
        }
    }
    this
}
