use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0108_febc;
const CONSTRAINT_INIT: u32 = 0x00c8_9dd0;
const CONSTRAINT_VTABLE: u32 = 0x010c_5ce4;
const INSTANCE_COUNT_BASE: u32 = 0x0126_8188;
const INSTANCE_COUNT_CLASS: u32 = 0x0126_8318;
const MAKE_IDENTITY: u32 = 0x00a8_6bf0;
const TRANSFORM_MULTIPLY: u32 = 0x0062_c250;
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
const GET_CONTROLLER: u32 = 0x00a5_c570;
const REMOVE_CONTROLLER: u32 = 0x00a5_c480;
const REMOVE_OBJECTS: u32 = 0x00c6_9ee0;
const RTTI_CONTROLLER: u32 = 0x0126_81f0;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
const CHAIN_TEXT: u32 = 0x010c_5dd8;
const EMPTY_STRING: u32 = 0x0109_b220;
const INTERN_STRING: u32 = 0x00a5_b690;
const SET_MOTION: u32 = 0x00c6_a350;
const UPDATE_WITH_DATA: u32 = 0x00a5_9c60;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const NODE_CLEANUP: u32 = 0x004e_e840;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const MEMORY_MANAGER: u32 = 0x011f_6238;
fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}
// Typed from 00c88380
pub fn the_constraint_object_constructor_counts_instances_and_initializes(
    e: &mut Engine,
    this: u32,
    info: u32,
) -> u32 {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(this)));
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this, BASE_VTABLE);
    let count = e.mem.u32(INSTANCE_COUNT_BASE);
    e.mem.set_u32(INSTANCE_COUNT_BASE, count.wrapping_add(1));
    e.mem.set_u32(this, CONSTRAINT_VTABLE);
    let data = if info != 0 { info + 4 } else { 0 };
    e.call(CONSTRAINT_INIT, &args![this, data]);
    let count = e.mem.u32(INSTANCE_COUNT_CLASS);
    e.mem.set_u32(INSTANCE_COUNT_CLASS, count.wrapping_add(1));
    this
}

// Typed from 00c884c0
pub fn get_transform_recursive(e: &mut Engine, node: u32, stop: u32, out: u32) {
    visit_get_transform_recursive(e, node, stop, out)
}

fn visit_get_transform_recursive(e: &mut Engine, node: u32, stop: u32, out: u32) {
    if node == 0 {
        return;
    }
    if node == stop {
        e.call(MAKE_IDENTITY, &args![out]);
        return;
    }
    let parent = e.mem.u32(node + 0x18);
    visit_get_transform_recursive(e, parent, stop, out);
    e.with_stack(0x34, |e, result| {
        let product = e
            .call(TRANSFORM_MULTIPLY, &args![out, result, node + 0x34])
            .u32();
        copy_words(e, product, out, 13);
    });
}

// Typed from 00c886c0
pub fn weapon_object_kill(e: &mut Engine, this: u32) {
    let (word, saved) = enter_scope(e);
    let node = e.mem.u32(this + 8);
    if node != 0 {
        e.call(REMOVE_OBJECTS, &args![node, 1u32, 1u32]);
        let controller = e.call(GET_CONTROLLER, &args![node, RTTI_CONTROLLER]).u32();
        if controller != 0 {
            e.call(REMOVE_CONTROLLER, &args![node, controller]);
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c88810
pub fn weapon_object_update_chain(e: &mut Engine, this: u32) {
    let owner = e.vcall(this, 0xc, &args![]).u32();
    if owner == 0 {
        return;
    }
    let handle = e.call(INTERN_STRING, &args![CHAIN_TEXT]).u32();
    let (found, released) = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), handle);
        let found = e.vcall(owner, 0x9c, &args![slot]).u32();
        (found, e.mem.u32(slot.addr()))
    });
    let empty = e.mem.u32(EMPTY_STRING);
    if released != empty {
        e.call(INTERLOCKED_DECREMENT, &args![released.wrapping_sub(8)]);
    }
    if found == 0 {
        return;
    }
    e.with_stack(0x10, |e, block| {
        e.mem.set_f32(block.addr(), 0.0);
        for byte in 0..5 {
            e.mem.set_u8(block.addr() + 4 + byte, 0);
        }
        e.call(UPDATE_WITH_DATA, &args![this, block]);
    });
    let parent = e.mem.u32(found + 0x18);
    if parent == 0 {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(parent + 0xa6)) {
        let children = e.mem.u32(parent + 0xa0);
        let child = e.mem.u32(children + 4 * index);
        if child != 0 {
            let field = e.mem.u32(child + 0x1c);
            if field != 0 {
                e.vcall(field, 0xa8, &args![]);
                e.call(SET_MOTION, &args![child, 1u32, 0u32, 1u32, 1u32]);
            }
        }
        index += 1;
    }
}

// Typed from 00c88990
pub fn erasing_a_node_takes_over_the_next_object(e: &mut Engine, this: u32) {
    let next = e.mem.u32(this + 4);
    if next != 0 {
        let held = e.mem.u32(this);
        let after = e.mem.u32(next + 4);
        e.mem.set_u32(this + 4, after);
        if held != e.mem.u32(next) {
            if held != 0 {
                release_ni_object(e, held);
            }
            let taken = e.mem.u32(next);
            e.mem.set_u32(this, taken);
            if taken != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![taken + 4]);
            }
        }
        e.mem.set_u32(next + 4, 0);
        e.call(NODE_CLEANUP, &args![next]);
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, next]);
        return;
    }
    let held = e.mem.u32(this);
    if held != 0 {
        release_ni_object(e, held);
        e.mem.set_u32(this, 0);
    }
}
