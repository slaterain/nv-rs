use engine_core::prelude::*;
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
// Typed from 00e3eec0
pub fn sift_down_moves_the_larger_child_up(
    e: &mut Engine,
    base: u32,
    index: i32,
    limit: i32,
    _unused_4: u32,
) {
    let mut index = index;
    let held = heap_entry(base, index);
    let object = e.mem.u32(held);
    add_reference(e, object);
    let object = e.mem.u32(held);
    let first_key = e.mem.i32(held.wrapping_add(4));
    let second_key = e.mem.i32(held.wrapping_add(8));
    let half = limit / 2;
    while index <= half {
        let mut child = index.wrapping_mul(2);
        if child < limit {
            let left = heap_entry(base, child);
            let right = heap_entry(base, child.wrapping_add(1));
            let left_first = e.mem.i32(left.wrapping_add(4));
            let right_first = e.mem.i32(right.wrapping_add(4));
            let right_is_larger = if left_first < right_first {
                true
            } else if left_first != right_first {
                false
            } else {
                e.mem.i32(left.wrapping_add(8)) < e.mem.i32(right.wrapping_add(8))
            };
            if right_is_larger {
                child = child.wrapping_add(1);
            }
        }
        let child_entry = heap_entry(base, child);
        let child_first = e.mem.i32(child_entry.wrapping_add(4));
        let moves_up = if first_key < child_first {
            true
        } else if first_key != child_first {
            false
        } else {
            second_key < e.mem.i32(child_entry.wrapping_add(8))
        };
        if !moves_up {
            break;
        }
        let target = heap_entry(base, index);
        assign_object(e, target, child_entry);
        let value = e.mem.u32(child_entry.wrapping_add(4));
        e.mem.set_u32(target.wrapping_add(4), value);
        let value = e.mem.u32(child_entry.wrapping_add(8));
        e.mem.set_u32(target.wrapping_add(8), value);
        index = child;
    }
    let target = heap_entry(base, index);
    add_reference(e, object);
    let old = e.mem.u32(target);
    remove_reference(e, old);
    e.mem.set_u32(target, object);
    e.mem.set_i32(target.wrapping_add(4), first_key);
    e.mem.set_i32(target.wrapping_add(8), second_key);
    remove_reference(e, object);
}
