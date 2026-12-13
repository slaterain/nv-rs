use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const FREE_LIST_CLEAR: u32 = 0x00dd_7200;
const FREE_LIST_SIZE: u32 = 0x34;
const POOL_NEXT: u32 = 0x238;
const FREE_LIST_CONSTRUCTOR: u32 = 0x00dd_7650;
const LARGE_BLOCK_ALLOCATOR: u32 = 0x28;
const LIST_COUNT: u32 = 0x234;
const LIST_OF_LISTS: u32 = 0x190;
const POOL_END: u32 = 0x23c;
// Typed from 00d5fb70
pub fn hk_free_list_allocator_set_memory_soft_limit(e: &mut Engine, this: Ptr, limit: u32) {
    let section = this.addr() + 4;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    e.mem.set_u32(this.addr() + 0xa94, limit);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}

// Typed from 00d5fc70
pub fn giving_back_the_last_list_moves_the_pool_down(e: &mut Engine, this: Ptr, free_list: u32) {
    e.call(FREE_LIST_CLEAR, &args![free_list]);
    let next = e.mem.u32(this.addr() + POOL_NEXT);
    if free_list.wrapping_add(FREE_LIST_SIZE) == next {
        e.mem
            .set_u32(this.addr() + POOL_NEXT, next.wrapping_sub(FREE_LIST_SIZE));
    }
}

// Typed from 00d60020
pub fn a_new_size_appends_a_list_and_a_known_size_gives_it_back(
    e: &mut Engine,
    this: Ptr,
    element_size: u32,
    alignment: u32,
    block_size: u32,
) -> u32 {
    let base = this.addr();
    let next = e.mem.u32(base + POOL_NEXT);
    if next >= e.mem.u32(base + POOL_END) {
        panic!("FalloutNV.exe executes INT3 at 00d60034: the pool of free lists is used up");
    }
    let new_list = next;
    e.mem
        .set_u32(base + POOL_NEXT, new_list.wrapping_add(FREE_LIST_SIZE));
    if new_list != 0 {
        e.call(
            FREE_LIST_CONSTRUCTOR,
            &args![
                new_list,
                element_size,
                alignment,
                block_size,
                base + LARGE_BLOCK_ALLOCATOR
            ],
        );
    }
    let count = e.mem.u32(base + LIST_COUNT) as i32;
    let rounded = e.mem.u32(new_list + 4);
    let mut index = 0u32;
    while (index as i32) < count {
        let list = e.mem.u32(base + LIST_OF_LISTS + index * 4);
        if e.mem.u32(list + 4) == rounded {
            typed_call!(FAMILY,0x00d5_fc70, crate::havok::dispatch_ops::hkfreelistallocator::giving_back_the_last_list_moves_the_pool_down(e, Ptr::new(base), new_list));
            return e.mem.u32(base + LIST_OF_LISTS + index * 4);
        }
        index += 1;
    }
    e.mem.set_u32(
        base + LIST_OF_LISTS + (count as u32).wrapping_mul(4),
        new_list,
    );
    let stored = e.mem.u32(base + LIST_COUNT);
    e.mem.set_u32(base + LIST_COUNT, stored.wrapping_add(1));
    new_list
}
