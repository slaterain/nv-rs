use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NODE_COMPARE: u32 = 0x00dd_70f0;
fn restore_stack(e: &mut Engine, cursor: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, cursor);
}
// Typed from 00dd7b40
pub fn a_block_with_all_its_elements_free_is_taken_whole(
    e: &mut Engine,
    this: u32,
    block: u32,
) -> u32 {
    let count = e.mem.u32(block + 0xc);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let stack = e.mem.u32(router);
    let borrowed = (count.wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80).wrapping_add(stack);
    e.mem.set_u32(router, borrowed);
    let start = e.mem.u32(block + 8);
    let end = e
        .mem
        .u32(block + 0xc)
        .wrapping_mul(e.mem.u32(this + 4))
        .wrapping_add(start);
    let mut taken = 0u32;
    let mut previous = this;
    let mut element = e.mem.u32(this);
    while element != 0 {
        if element >= start && element < end {
            e.mem.set_u32(stack + 4 * taken, element);
            let next = e.mem.u32(element);
            e.mem.set_u32(previous, next);
            taken += 1;
        } else {
            previous = element;
        }
        element = e.mem.u32(element);
    }
    let marker = e.mem.u32(this + 0x20);
    let whole = if marker >= start && marker < end {
        let size = e.mem.u32(this + 4);
        assert!(size != 0, "divide by zero at 00dd7bc0 (element size 0)");
        let covered = e.mem.u32(this + 0x24).wrapping_sub(marker) / size;
        if covered.wrapping_add(taken) == e.mem.u32(block + 0xc) {
            e.mem.set_u32(this + 0x20, 0);
            e.mem.set_u32(this + 0x24, 0);
            true
        } else {
            false
        }
    } else {
        taken == e.mem.u32(block + 0xc)
    };
    if whole {
        restore_stack(e, stack);
        return 1;
    }
    if (taken as i32) > 0 {
        if (taken as i32) > 1 {
            typed_call!(FAMILY,0x00dd_7d00, crate::havok::dispatch_ops::hkpworldoperationutil::hk_algorithm_quick_sort_recursive_hkp_simulation_island(e, stack, 0u32 as i32, taken.wrapping_sub(1) as i32, NODE_COMPARE));
        }
        let mut chained = e.mem.u32(stack);
        let mut index = 1u32;
        while (index as i32) < (taken as i32) {
            let next = e.mem.u32(stack + 4 * index);
            index += 1;
            e.mem.set_u32(chained, next);
            chained = next;
        }
        let last = e.mem.u32(stack + 4 * taken - 4);
        let head = e.mem.u32(this);
        e.mem.set_u32(last, head);
        let first = e.mem.u32(stack);
        e.mem.set_u32(this, first);
    }
    restore_stack(e, stack);
    0
}
