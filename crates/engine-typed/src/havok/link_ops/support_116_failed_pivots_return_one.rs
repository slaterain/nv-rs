use super::{load_vec_wrapping as load_vec, store_vec_wrapping as store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router.wrapping_add(0x10))
}

// Typed from 00e5b8f0
pub fn failed_pivots_return_one(e: &mut Engine, constraint: u32, world: u32, target: u32) -> u32 {
    e.with_stack(0x40, |e, frame| {
        let first = frame.addr();
        let second = first.wrapping_add(0x10);
        let pair = first.wrapping_add(0x20);
        let failed = typed_call!(FAMILY,0x00e5_ad40, crate::havok::dispatch_ops::hkpconstraintutils::get_constraint_pivots(e, Ptr::new(constraint), Ptr::new(first), Ptr::new(second)));
        if failed != 0 {
            return 1;
        }
        if e.mem.u32(world.wrapping_add(0x3c)) == 0 {
            let body = e.mem.u32(constraint.wrapping_add(0x14));
            typed_call!(FAMILY,0x00dd_04d0, crate::havok::sdk::hkpconstraintchaininstance::adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short(e, Ptr::new(world), Ptr::new(body)));
        }
        let bodies = e.mem.u32(world.wrapping_add(0x38));
        let count = e.mem.u32(world.wrapping_add(0x3c));
        let last = e
            .mem
            .u32(bodies.wrapping_add(count.wrapping_mul(4)).wrapping_sub(4));
        if last == e.mem.u32(constraint.wrapping_add(0x14)) {
            typed_call!(FAMILY,0x00d5_3d30, crate::havok::dispatch_ops::hkpballsocketchaindata::push_pair_copies_both_vectors_after_the_last_element(e, Ptr::new(target), Ptr::new(first), Ptr::new(second)));
            let body = e.mem.u32(constraint.wrapping_add(0x18));
            typed_call!(FAMILY,0x00dd_04d0, crate::havok::sdk::hkpconstraintchaininstance::adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short(e, Ptr::new(world), Ptr::new(body)));
            return 0;
        }
        let second_body = e.mem.u32(constraint.wrapping_add(0x18));
        if last == second_body {
            typed_call!(FAMILY,0x00d5_3d30, crate::havok::dispatch_ops::hkpballsocketchaindata::push_pair_copies_both_vectors_after_the_last_element(e, Ptr::new(target), Ptr::new(second), Ptr::new(first)));
            let body = e.mem.u32(constraint.wrapping_add(0x14));
            typed_call!(FAMILY,0x00dd_04d0, crate::havok::sdk::hkpconstraintchaininstance::adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short(e, Ptr::new(world), Ptr::new(body)));
            return 0;
        }
        let front = e.mem.u32(bodies);
        let (vectors, other) = if front == e.mem.u32(constraint.wrapping_add(0x14)) {
            ((second, first), second_body)
        } else if front == second_body {
            ((first, second), e.mem.u32(constraint.wrapping_add(0x14)))
        } else {
            return 1;
        };
        let (lower, upper) = (load_vec(e, vectors.0), load_vec(e, vectors.1));
        store_vec(e, pair, lower);
        store_vec(e, pair.wrapping_add(0x10), upper);
        let allocator = heap_allocator(e);
        typed_call!(FAMILY,0x00e5_c440, crate::havok::link_ops::support_116_failed_pivots_return_one::the_wrappers_insert_with_the_right_counts(e, Ptr::<()>::new(target.wrapping_add(0x18)), allocator, 0, pair));
        typed_call!(FAMILY,0x00e5_c460, crate::havok::dispatch_ops::support_116_insert_shifts_the_tail_by_32_byte_elements::a_pointer_is_inserted_and_referenced(e, Ptr::new(world), other));
        0
    })
}

// Typed from 00e5c440
pub fn the_wrappers_insert_with_the_right_counts(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: u32,
    items: u32,
) {
    typed_call!(FAMILY,0x00e5_c420, crate::havok::service_ops::support_116_the_wrappers_insert_with_the_right_counts::the_wrappers_insert_with_the_right_counts(e, this, allocator, index, items, 1));
}
