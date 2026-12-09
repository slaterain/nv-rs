//! The `Animation` helpers this batch owns (`engine_typed::animation::helpers`): the
//! accumulator root translate's reset, the two `NiQuatTransform` invalidations, the animation
//! group the sequence map's entry offers, the smallest value up through the parents, the
//! manager getter, the actor's add-on flag and the add-on's detach hand-off.
//!
//! The world is the idle runtime's (the root's `idle_world` and `runtime_stand_ins`). What
//! stands in beyond it: the quaternion store (`004f5d90`), the sequence-to-group helper
//! (`0048f7f0`), the object value (`00c81b90`) and the root node's add (`004f05c0`), each not
//! native and each logging its words.

use super::{block, dirty, idle_world, log_call, ret, runtime_stand_ins, words, Runtime, VT_FN};
use engine_core::abi::Ret;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::helpers;

/// `FLT_MAX`, the executable's float at `0101d890`.
const FLOAT_MAX: u32 = 0x0101_d890;
/// The quaternion store, the sequence-to-group helper, the object value and the root node's
/// add: none of them native, so each needs a stand-in.
const QUATERNION_STORE_AT_4: u32 = 0x004f_5d90;
const SEQUENCE_OF_GROUP: u32 = 0x0048_f7f0;
const OBJECT_VALUE: u32 = 0x00c8_1b90;
const ROOT_NODE_NOTIFY: u32 = 0x004f_05c0;
/// The cell the slot 0x10 stand-in answers from (past the runtime's answer cells).
const GROUP_ANSWER: u32 = super::CTRL + 0x5c;

/// The idle runtime's world with the float constant filled and the five stand-ins registered.
fn world_for(e: &mut Engine) {
    idle_world(e);
    runtime_stand_ins(e);
    e.mem.set_f32(FLOAT_MAX, f32::from_bits(0x7f7f_ffff));
    // The sequence's slot 0x10 answer (the word the cell carries).
    e.register(VT_FN + 0x10, |e, a| {
        log_call(e, VT_FN + 0x10, a);
        ret(e.mem.u32(GROUP_ANSWER))
    });
    e.register(QUATERNION_STORE_AT_4, |e, a| {
        log_call(e, QUATERNION_STORE_AT_4, a);
        e.mem.set_f32(a[0] + 4, f32::from_bits(a[1]));
        ret(0)
    });
    e.register(SEQUENCE_OF_GROUP, |e, a| {
        log_call(e, SEQUENCE_OF_GROUP, a);
        ret(a[0])
    });
    e.register(OBJECT_VALUE, |e, a| {
        log_call(e, OBJECT_VALUE, a);
        Ret {
            st0: e.mem.f32(a[0] + 0x30) as f64,
            ..Ret::default()
        }
    });
    e.register(ROOT_NODE_NOTIFY, |e, a| {
        log_call(e, ROOT_NODE_NOTIFY, a);
        ret(0)
    });
}

/// A stand-in vtable of `slots` bytes at a fresh block, every slot its `VT_FN` answer.
fn vtable(e: &mut Engine, slots: u32) -> u32 {
    let vt = e.mem.alloc(slots.max(4));
    for slot in (0..slots).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    vt
}

// ---- The accumulator and the transform invalidations ----

/// Resets the accumulator root translate: the three words at +0x1c take the executable's
/// zero vector's (`011f426c`).
#[test]
fn reset_accum_root_translate_copies_the_zero_vector() {
    Diff::new(entry!(
        0x0049_64d0,
        helpers::reset_accum_root_translate(Ptr<_>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        vec![dirty(e, 0x13c)]
    })
    .run()
    .assert_same();
}

/// Marks a `NiQuatTransform`'s rotation invalid when `valid` is 0: the quaternion store gets
/// the rotation's address and `-FLT_MAX`, and stores the float at its +4. A `valid` of 1 does
/// nothing.
#[test]
fn rotation_invalidate_stores_the_lowest_float_when_asked() {
    Diff::new(entry!(0x0049_6470, helpers::rotation_invalidate(Ptr, u8)))
        .runtime()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0])])
        .setup(|e, case| {
            world_for(e);
            let transform = dirty(e, 0x20);
            e.mem.set_f32(transform + 4, 1.0);
            vec![transform, case.word(0) as u8 as u32]
        })
        .run()
        .assert_same();
}

/// Marks a `NiQuatTransform`'s scale (+0x1c) invalid when `valid` is 0; a `valid` of 1 leaves
/// it.
#[test]
fn scale_invalidate_stores_the_lowest_float_when_asked() {
    Diff::new(entry!(0x0049_64a0, helpers::scale_invalidate(Ptr, u8)))
        .runtime()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0])])
        .setup(|e, case| {
            world_for(e);
            let transform = dirty(e, 0x20);
            e.mem.set_f32(transform + 0x1c, 1.0);
            vec![transform, case.word(0) as u8 as u32]
        })
        .run()
        .assert_same();
}

// ---- The animation group of a map entry ----

/// The map's vtable slots, copied from the executable's (`0101ded0`): the hash and the compare
/// run as themselves.
const SEQUENCE_MAP_SLOTS: [u32; 7] = [
    0x0049_c080,
    0x0049_c4c0,
    0x0069_1e50,
    0x0049_c4e0,
    0x0045_34f0,
    0x0048_6a90,
    0x0066_6050,
];

/// The `NiTPointerMap` the animation keeps its sequences in: `buckets` buckets, `entries` put
/// at the head of their key's bucket.
fn map_at(e: &mut Engine, entries: &[(u32, u32)]) -> u32 {
    let buckets = 37;
    let table = e.mem.alloc(4 * buckets);
    let map = dirty(e, 0x10);
    words(e, map, &[0x0101_ded0, buckets, table, entries.len() as u32]);
    for &(k, v) in entries {
        let at = table + 4 * (k % buckets);
        let head = e.mem.u32(at);
        let node = block(e, 0xc, &[head, k, v]);
        e.mem.set_u32(at, node);
    }
    map
}

/// The group of the sequence the map entry for the key offers: with no entry, null without a
/// call; with one, the entry's slot 0x10 answers the sequence and the sequence-to-group helper
/// answers the group.
#[test]
fn get_tes_anim_group_walks_the_map_and_asks_the_sequence() {
    Diff::new(entry!(
        0x0049_6500,
        helpers::get_tes_anim_group(Ptr<_>, u16) -> Ptr
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[5])])
    .setup(|e, case| {
        world_for(e);
        words(e, 0x0101_ded0, &SEQUENCE_MAP_SLOTS);
        let sequence = dirty(e, 0x78);
        let vt = vtable(e, 0x14);
        e.mem.set_u32(sequence, vt);
        let group = dirty(e, 0x20);
        e.mem.set_u32(GROUP_ANSWER, group);
        let map = match case.word(0) {
            0 => map_at(e, &[]),
            _ => map_at(e, &[(5, sequence)]),
        };
        let animation = dirty(e, 0x13c);
        e.mem.set_u32(animation + 0xdc, map);
        vec![animation, case.word(1) as u16 as u32]
    })
    .run()
    .assert_same();
}

// ---- The smallest value up through the parents ----

/// A `NiObjectNET`-shaped object: its value at +0x30, its parent at +0x18.
fn object_at(e: &mut Engine, parent: u32, value_bits: u32) -> u32 {
    let object = dirty(e, 0x40);
    e.mem.set_u32(object + 0x18, parent);
    e.mem.set_u32(object + 0x30, value_bits);
    object
}

/// The smallest of 1.0 and the values up through the parents until the animation's accumulation
/// root (+0xc): a null object returns 1.0 with no call, an object whose parent is the root
/// stops after its own value, a chain takes every value, and a value above 1.0 loses to 1.0.
#[test]
fn lowest_parent_value_walks_the_parents() {
    Diff::new(entry!(
        0x0049_6550,
        helpers::lowest_parent_value(Ptr, Ptr) -> f32
    ))
    .runtime()
    .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world_for(e);
        let animation = dirty(e, 0x13c);
        // The chain: `object`'s parent is `middle`'s, whose parent is the root the animation
        // holds. Each object's value stand-in answers the float at its +0x30.
        let root = object_at(e, 0, 0x4000_0000); // 2.0
        let middle = object_at(e, root, 0x3e80_0000); // 0.25
        let object = object_at(e, middle, 0x3f00_0000); // 0.5
        e.mem.set_u32(animation + 0xc, root);
        let asked = match case.word(1) {
            0 => 0,
            1 => object,
            2 => middle,
            _ => root,
        };
        vec![animation, asked]
    })
    .run()
    .assert_same();
}

// ---- The manager getter, the add-on flag and the add-on's hand-off ----

/// The controller manager an animation holds: the word its `NiPointer` at +0xd8 carries.
#[test]
fn manager_of_reads_the_manager_pointer() {
    Diff::new(entry!(0x0049_6940, helpers::manager_of(Ptr<_>) -> u32))
        .runtime()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world_for(e);
            let animation = dirty(e, 0x13c);
            let manager = match case.word(0) {
                0 => 0,
                _ => dirty(e, 0x80),
            };
            e.mem.set_u32(animation + 0xd8, manager);
            vec![animation]
        })
        .run()
        .assert_same();
}

/// Stores the value in the byte at +0x14e of an actor.
#[test]
fn actor_add_on_flag_stores_the_byte() {
    Diff::new(entry!(0x0049_6960, helpers::actor_add_on_flag(Ptr, u8)))
        .runtime()
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 7, 0xff])])
        .setup(|e, case| {
            world_for(e);
            vec![dirty(e, 0x150), case.word(1) as u8 as u32]
        })
        .run()
        .assert_same();
}

/// Hands the add-on to the animation's root node when there is one (`pAnimRoot`, +8); with no
/// root the add is skipped.
#[test]
fn add_on_removed_hands_the_object_to_the_root() {
    Diff::new(entry!(0x0049_bd90, helpers::add_on_removed(Ptr<_>, Ptr)))
        .runtime()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0])])
        .setup(|e, case| {
            world_for(e);
            let animation = dirty(e, 0x13c);
            let object = dirty(e, 0x20);
            let root = match case.word(0) {
                0 => 0,
                _ => dirty(e, 0x40),
            };
            e.mem.set_u32(animation + 8, root);
            vec![animation, object]
        })
        .run()
        .assert_same();
}
