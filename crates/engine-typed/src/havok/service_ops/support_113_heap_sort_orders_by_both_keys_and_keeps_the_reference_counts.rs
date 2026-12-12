use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn add_reference(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(ADD_REFERENCE, &args![object]);
    }
}
fn assign_object(e: &mut Engine, target: u32, source: u32) {
    if target == source {
        return;
    }
    let object = e.mem.u32(source);
    add_reference(e, object);
    let old = e.mem.u32(target);
    remove_reference(e, old);
    e.mem.set_u32(target, object);
}
fn heap_entry(base: u32, index: i32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(12))
        .wrapping_sub(12)
}
fn remove_reference(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00e3eff0
pub fn heap_sort_orders_by_both_keys_and_keeps_the_reference_counts(
    e: &mut Engine,
    base: u32,
    count: i32,
    extra: u32,
) {
    let mut index = count / 2;
    while index > 0 {
        typed_call!(FAMILY,0x00e3_eec0, crate::havok::dispatch_ops::support_113_sift_down_moves_the_larger_child_up::sift_down_moves_the_larger_child_up(e, base, index, count, extra));
        index -= 1;
    }
    if count < 1 {
        return;
    }
    let mut remaining = count;
    let mut last = heap_entry(base, remaining);
    loop {
        let root_object = e.mem.u32(base);
        add_reference(e, root_object);
        let first_key = e.mem.u32(base.wrapping_add(4));
        let second_key = e.mem.u32(base.wrapping_add(8));
        let object = e.mem.u32(base);
        assign_object(e, base, last);
        let value = e.mem.u32(last.wrapping_add(4));
        e.mem.set_u32(base.wrapping_add(4), value);
        let value = e.mem.u32(last.wrapping_add(8));
        e.mem.set_u32(base.wrapping_add(8), value);
        add_reference(e, object);
        let old = e.mem.u32(last);
        remove_reference(e, old);
        e.mem.set_u32(last, object);
        remaining -= 1;
        e.mem.set_u32(last.wrapping_add(4), first_key);
        e.mem.set_u32(last.wrapping_add(8), second_key);
        last = last.wrapping_sub(12);
        typed_call!(FAMILY,0x00e3_eec0, crate::havok::dispatch_ops::support_113_sift_down_moves_the_larger_child_up::sift_down_moves_the_larger_child_up(e, base, 1_i32, remaining, extra));
        remove_reference(e, object);
        if remaining < 1 {
            break;
        }
    }
}
