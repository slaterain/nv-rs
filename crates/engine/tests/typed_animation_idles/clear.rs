//! Clearing and reloading an `Animation`'s sequences (`engine_typed::animation::clear`): the
//! blend interpolators of every group sequence the controller manager holds (with the queued KF
//! models released twice), the interpolators of every controller of a node and its children, the
//! re-aim of every sequence on the animation's root (with and without retargeting) and the blend
//! out of one slot (the blend-time settings, the drawn-weapon skips and the anim action the
//! actor starts after).
//!
//! The world is the idle runtime's (the root's `idle_world` and `runtime_stand_ins`) with the
//! settings page added. What stands in beyond it: the sequence interpolator clear, the queued
//! model test and pop front, the model release, the manager's palette get, the palette reset,
//! the controller removal, the manager's deactivate-all and activate, the sequence retarget and
//! prepare, the fixed string's `c_str`, the sequence-to-group helper, the group's byte speed,
//! the weapon-drawn test, the animation start, the clear group and the objects' run-time type
//! and clear slots, each logging its words. The dynamic casts, the controllers' walks, the
//! settings and the anim action run as themselves.

use super::{
    block, dirty, idle_world, log_call, ret, runtime_stand_ins, words, Runtime, ANIM_ACTION,
    HELD_ANSWER, VT_FN,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::clear;

/// The run-time type descriptors the casts compare (`011c7d74` the group sequence's,
/// `011f3714` the controller kind's, `011f36bc` the first controller's, `011f36e4` the second
/// controller's and `011f4a04` the palette's): the parent word at +4 of each is nil.
const RTTI_ANIM_GROUP_SEQUENCE: u32 = 0x011c_7d74;
const RTTI_CONTROLLER_KIND: u32 = 0x011f_3714;
const RTTI_CONTROLLER_FIRST: u32 = 0x011f_36bc;
const RTTI_CONTROLLER_SECOND: u32 = 0x011f_36e4;
const RTTI_PALETTE_KIND: u32 = 0x011f_4a04;

/// The callees that are not native, so each needs a stand-in.
const SEQUENCE_CLEAR_INTERPOLATORS: u32 = 0x004e_fa50;
const MODEL_QUEUE_NOT_EMPTY: u32 = 0x0049_3830;
const KF_MODEL_RELEASE: u32 = 0x0043_bac0;
const SIMPLE_LIST_POP_FRONT: u32 = 0x0063_f7b0;
const MANAGER_PALETTE: u32 = 0x0053_7bd0;
const PALETTE_OBJECT_RESET: u32 = 0x00a6_e960;
const REMOVE_CONTROLLER: u32 = 0x00a5_c480;
const MANAGER_DEACTIVATE_ALL: u32 = 0x0048_fef0;
const SEQUENCE_RETARGET: u32 = 0x004e_edd0;
const SEQUENCE_PREPARE: u32 = 0x004e_ee00;
const MANAGER_ACTIVATE: u32 = 0x0047_aab0;
const FIXED_STRING_CSTR: u32 = 0x0043_b1b0;
const SEQUENCE_OF_GROUP: u32 = 0x0048_f7f0;
const GROUP_BYTE_SPEED: u32 = 0x0049_5520;
const ACTOR_IS_WEAPON_DRAWN: u32 = 0x008a_16d0;
const ACTOR_START_ANIMATION: u32 = 0x008b_28c0;
const ANIMATION_CLEAR_GROUP: u32 = 0x0049_6080;

/// The blend time and movement scale settings (the floats at +4 of each).
const SETTING_BLEND_TIME: u32 = 0x011c_5700;
const SETTING_MOVEMENT_SCALE: u32 = 0x011c_5728;
/// The double 30.0 the group's byte speed divides by (`0101db88`).
const DOUBLE_THIRTY: u32 = 0x0101_db88;
/// The stand-in vtables' field an object's run-time type sits in.
const RTTI_FIELD: u32 = 0x40;

/// The idle runtime's world with the settings page, the run-time types' parent words and the
/// stand-ins the clear functions call.
fn world_for(e: &mut Engine) {
    idle_world(e);
    runtime_stand_ins(e);
    e.map(0x011c_5000, 0x1000);
    for rtti in [
        RTTI_ANIM_GROUP_SEQUENCE,
        RTTI_CONTROLLER_KIND,
        RTTI_CONTROLLER_FIRST,
        RTTI_CONTROLLER_SECOND,
        RTTI_PALETTE_KIND,
    ] {
        e.mem.set_u32(rtti + 4, 0);
    }
    // The objects' run-time type (the slot 8 answer reads the caller's +0x40), a node's own
    // node (slot 0xc), a controller's clear (slot 0xc8), the process's anim action (+0x3e4)
    // and held object (+0x3e8).
    e.register(VT_FN + 8, |e, a| {
        log_call(e, VT_FN + 8, a);
        ret(e.mem.u32(a[0] + RTTI_FIELD))
    });
    e.register(VT_FN + 0xc, |e, a| {
        log_call(e, VT_FN + 0xc, a);
        ret(a[0])
    });
    e.register(VT_FN + 0xc8, |e, a| {
        log_call(e, VT_FN + 0xc8, a);
        ret(0)
    });
    e.register(VT_FN + 0x3e4, |e, a| {
        log_call(e, VT_FN + 0x3e4, a);
        ret(e.mem.u32(ANIM_ACTION))
    });
    e.register(VT_FN + 0x3e8, |e, a| {
        log_call(e, VT_FN + 0x3e8, a);
        ret(e.mem.u32(HELD_ANSWER))
    });
    e.register(SEQUENCE_CLEAR_INTERPOLATORS, |e, a| {
        log_call(e, SEQUENCE_CLEAR_INTERPOLATORS, a);
        ret(0)
    });
    e.register(MODEL_QUEUE_NOT_EMPTY, |e, a| {
        log_call(e, MODEL_QUEUE_NOT_EMPTY, a);
        ret(u32::from(e.mem.u32(a[0] + 0x104) != 0))
    });
    e.register(KF_MODEL_RELEASE, |e, a| {
        log_call(e, KF_MODEL_RELEASE, a);
        ret(0)
    });
    e.register(SIMPLE_LIST_POP_FRONT, |e, a| {
        log_call(e, SIMPLE_LIST_POP_FRONT, a);
        let next = e.mem.u32(a[0] + 4);
        if next != 0 {
            e.mem.set_u32(a[0], e.mem.u32(next));
            e.mem.set_u32(a[0] + 4, e.mem.u32(next + 4));
        } else {
            e.mem.set_u32(a[0], 0);
        }
        ret(0)
    });
    e.register(MANAGER_PALETTE, |e, a| {
        log_call(e, MANAGER_PALETTE, a);
        ret(e.mem.u32(a[0] + 0x2c))
    });
    e.register(PALETTE_OBJECT_RESET, |e, a| {
        log_call(e, PALETTE_OBJECT_RESET, a);
        ret(0)
    });
    e.register(REMOVE_CONTROLLER, |e, a| {
        log_call(e, REMOVE_CONTROLLER, a);
        let (owner, controller) = (a[0], a[1]);
        let mut previous = 0;
        let mut current = e.mem.u32(owner + 0xc);
        while current != 0 {
            if current == controller {
                let next = e.mem.u32(current + 0x30);
                if previous != 0 {
                    e.mem.set_u32(previous + 0x30, next);
                } else {
                    e.mem.set_u32(owner + 0xc, next);
                }
                break;
            }
            previous = current;
            current = e.mem.u32(current + 0x30);
        }
        ret(0)
    });
    e.register(MANAGER_DEACTIVATE_ALL, |e, a| {
        log_call(e, MANAGER_DEACTIVATE_ALL, a);
        ret(0)
    });
    e.register(SEQUENCE_RETARGET, |e, a| {
        log_call(e, SEQUENCE_RETARGET, a);
        ret(0)
    });
    e.register(SEQUENCE_PREPARE, |e, a| {
        log_call(e, SEQUENCE_PREPARE, a);
        ret(0)
    });
    e.register(MANAGER_ACTIVATE, |e, a| {
        log_call(e, MANAGER_ACTIVATE, a);
        ret(0)
    });
    e.register(FIXED_STRING_CSTR, |e, a| {
        log_call(e, FIXED_STRING_CSTR, a);
        ret(e.mem.u32(a[0]))
    });
    e.register(SEQUENCE_OF_GROUP, |e, a| {
        log_call(e, SEQUENCE_OF_GROUP, a);
        ret(a[0])
    });
    e.register(GROUP_BYTE_SPEED, |e, a| {
        log_call(e, GROUP_BYTE_SPEED, a);
        ret(e.mem.u32(a[0] + 0x14) & 0xff)
    });
    e.register(ACTOR_IS_WEAPON_DRAWN, |e, a| {
        log_call(e, ACTOR_IS_WEAPON_DRAWN, a);
        ret(e.mem.u32(a[0] + 0x1f0))
    });
    e.register(ACTOR_START_ANIMATION, |e, a| {
        log_call(e, ACTOR_START_ANIMATION, a);
        ret(0)
    });
    e.register(ANIMATION_CLEAR_GROUP, |e, a| {
        log_call(e, ANIMATION_CLEAR_GROUP, a);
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

/// An object of `size` bytes whose vtable is the stand-in's and whose run-time type cell
/// (+0x40) is `rtti`.
fn rtti_object(e: &mut Engine, size: u32, rtti: u32) -> u32 {
    let object = dirty(e, size.max(RTTI_FIELD + 4));
    let vt = vtable(e, 0xd0);
    e.mem.set_u32(object, vt);
    e.mem.set_u32(object + RTTI_FIELD, rtti);
    object
}

/// A controller manager holding `sequences`: the sequence array is inline at +0x34 (its data
/// pointer at +0x38, its count at +0x3e) and the palette `palette` sits at +0x2c.
fn manager_at(e: &mut Engine, sequences: &[u32], palette: u32) -> u32 {
    let manager = dirty(e, 0x80);
    let data = e.mem.alloc(4 * sequences.len().max(1) as u32);
    e.mem.set_u32(manager + 0x38, data);
    e.mem.set_u16(manager + 0x3e, sequences.len() as u16);
    for (i, sequence) in sequences.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *sequence);
    }
    e.mem.set_u32(manager + 0x2c, palette);
    manager
}

/// An `Animation` whose manager pointer (+0xd8) is `manager` and whose root pointer (+8) is
/// `root`.
fn animation_at(e: &mut Engine, manager: u32, root: u32) -> u32 {
    let animation = dirty(e, 0x13c);
    e.mem.set_u32(animation + 0xd8, manager);
    e.mem.set_u32(animation + 8, root);
    animation
}

/// An actor whose process at +0x68 carries the stand-in vtable (the anim action and held
/// object slots answer the runtime's cells).
fn actor_at(e: &mut Engine, weapon_drawn: u32) -> u32 {
    let actor = e.mem.alloc(0x240);
    let vt = vtable(e, 0x240);
    e.mem.set_u32(actor, vt);
    let process = e.mem.alloc(0x400);
    let process_vt = vtable(e, 0x400);
    e.mem.set_u32(process, process_vt);
    e.mem.set_u32(actor + 0x68, process);
    e.mem.set_u32(actor + 0x1f0, weapon_drawn);
    actor
}

/// A `BSAnimGroupSequence`: `rtti` at the type cell, the name string `name` (via the fixed
/// string's `c_str` stand-in) and the object count `count` at +0xc.
fn sequence_at(e: &mut Engine, rtti: u32, name: u32, count: u32) -> u32 {
    let sequence = rtti_object(e, 0x78, rtti);
    e.mem.set_u32(sequence + 8, name);
    e.mem.set_u32(sequence + 0xc, count);
    sequence
}

/// A string in guest memory.
fn text(e: &mut Engine, s: &str) -> u32 {
    let a = e.mem.alloc(s.len() as u32 + 4);
    for (i, b) in (0u32..).zip(s.bytes()) {
        e.mem.set_u8(a + i, b);
    }
    e.mem.set_u8(a + s.len() as u32, 0);
    a
}

// ---- The blend interpolators and the queued models ----

/// Clears the blend interpolators: without a manager nothing runs; with one, every group
/// sequence it holds has its interpolators cleared (a sequence of another kind is skipped) and
/// the queued models are released twice each, the list emptied.
#[test]
fn clear_blend_interps_walks_the_manager_and_the_queue() {
    Diff::new(entry!(0x0049_9080, clear::clear_blend_interps(Ptr<_>)))
        .runtime()
        .translation_calls_plainly(&[0x0065_3290])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world_for(e);
            let (animation, manager) = match case.word(0) {
                0 => (animation_at(e, 0, 0), 0),
                _ => {
                    let group = sequence_at(e, RTTI_ANIM_GROUP_SEQUENCE, 0, 0);
                    // A sequence of another kind: its own run-time type, not derived from the
                    // group sequence's.
                    let other = sequence_at(e, RTTI_PALETTE_KIND, 0, 0);
                    let manager = manager_at(e, &[group, other], 0);
                    let node2 = block(e, 8, &[0, 0]);
                    let model_b = dirty(e, 0x10);
                    let animation = animation_at(e, manager, 0);
                    // The queued models: two nodes, the first the animation's own list.
                    let model_a = dirty(e, 0x10);
                    e.mem.set_u32(animation + 0x104, model_a);
                    e.mem.set_u32(animation + 0x108, node2);
                    e.mem.set_u32(node2, model_b);
                    (animation, manager)
                }
            };
            let _ = manager;
            vec![animation]
        })
        .run()
        .assert_same();
}

// ---- The controllers' interpolators ----

/// A node with `children`: the children array is inline at +0x9c (its data pointer at +0xa0,
/// its count at +0xa6), its own node itself and the first controller `controller`.
fn node_at(e: &mut Engine, controller: u32, children: &[u32]) -> u32 {
    let node = dirty(e, 0xb0);
    let vt = vtable(e, 0xd0);
    e.mem.set_u32(node, vt);
    e.mem.set_u32(node + 0xc, controller);
    let data = e.mem.alloc(4 * children.len().max(1) as u32);
    e.mem.set_u32(node + 0xa0, data);
    e.mem.set_u16(node + 0xa6, children.len() as u16);
    for (i, child) in children.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *child);
    }
    node
}

/// A controller whose run-time type is `rtti` and whose interpolator count is 0.
fn controller_at(e: &mut Engine, rtti: u32) -> u32 {
    let controller = rtti_object(e, 0x40, rtti);
    e.mem.set_u16(controller + 0x10, 0);
    // The next pointer the controller walk reads (+0x30): the last controller's is nil.
    e.mem.set_u32(controller + 0x30, 0);
    controller
}

/// Clears the controllers' interpolators: a null node returns at once; a node's controller of
/// the controller kind gets its clear slot (0, 0), one of another kind nothing; the node's
/// children are walked recursively.
#[test]
fn clear_controllers_interpolators_walks_the_node_and_its_children() {
    Diff::new(entry!(
        0x0049_9160,
        clear::clear_controllers_interpolators(Ptr)
    ))
    .runtime()
    .translation_calls_plainly(&[0x0065_3290])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world_for(e);
        let node = match case.word(0) {
            0 => 0,
            1 => {
                let kind = controller_at(e, RTTI_CONTROLLER_KIND);
                // A controller of another kind: its own run-time type, not derived from the
                // controller kind's (its parent word is nil, so the walk stops there).
                let other = controller_at(e, RTTI_PALETTE_KIND);
                e.mem.set_u32(kind + 0x30, other);
                node_at(e, kind, &[])
            }
            _ => {
                let child = node_at(e, 0, &[]);
                node_at(e, 0, &[child])
            }
        };
        vec![node]
    })
    .run()
    .assert_same();
}

// ---- The reload of the targets ----

/// Reloads the targets: without a manager nothing runs; with one, the palette is reset, the
/// root's two controllers are removed (the walk leaves the list empty), every sequence is
/// deactivated and re-aimed (with `retarget`, given the root and the largest object count when
/// the root has no first controller left, and attached unless its name starts with `__`;
/// without, prepared and re-aimed) and every slot's sequence activated.
#[test]
fn reload_targets_reaims_the_manager_sequences() {
    Diff::new(entry!(0x0049_9240, clear::reload_targets(Ptr<_>, u8)))
        .runtime()
        .translation_calls_plainly(&[0x0065_3290])
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[1, 0])])
        .setup(|e, case| {
            world_for(e);
            let animation = match case.word(0) {
                0 => animation_at(e, 0, 0),
                _ => {
                    // The palette (its kind cast), the root with the two controllers and the
                    // sequence (its name starts with `__`, so the attach is skipped).
                    let palette = rtti_object(e, 0x20, RTTI_PALETTE_KIND);
                    let first = controller_at(e, RTTI_CONTROLLER_FIRST);
                    let second = controller_at(e, RTTI_CONTROLLER_SECOND);
                    e.mem.set_u32(first + 0x30, second);
                    let root = node_at(e, first, &[]);
                    let name = text(e, "__skipped");
                    let sequence = sequence_at(e, RTTI_ANIM_GROUP_SEQUENCE, name, 7);
                    let manager = manager_at(e, &[sequence], palette);
                    let animation = animation_at(e, manager, root);
                    e.mem.set_u32(animation + 0xe0, sequence);
                    animation
                }
            };
            vec![animation, case.word(1) as u8 as u32]
        })
        .run()
        .assert_same();
}

// ---- The blend out ----

/// Blends the mapped slot out: slot 0x14 maps to 1, whose `movementDelta` takes the zero
/// vector; with no sequence in the slot the time is 0 and the slot clears alone (the weapon is
/// not drawn, so no start).
#[test]
fn blend_out_without_a_sequence_clears_the_slot() {
    Diff::new(entry!(0x0049_94f0, clear::blend_out(Ptr<_>, i32, u8)))
        .runtime()
        .inputs(&[Input::Of(&[0]), Input::Of(&[0x14]), Input::Of(&[0])])
        .setup(|e, case| {
            world_for(e);
            let actor = actor_at(e, 0);
            let animation = animation_at(e, 0, 0);
            e.mem.set_u32(animation + 4, actor);
            vec![animation, case.word(1), case.word(2) as u8 as u32]
        })
        .run()
        .assert_same();
}

/// Blends slot 4 out with the weapon drawn: the time comes from the settings and the group's
/// byte speed (30 over 30.0, over the scale 2.0, so 0.5), slots 5 and 6 clear instead of the
/// slot, and the actor starts the anim action of the sequence its process holds (flag set, the
/// anim action 2): with a held sequence the held path, without it the plain 0x11.
#[test]
fn blend_out_with_the_weapon_drawn_starts_the_action() {
    Diff::new(entry!(0x0049_94f0, clear::blend_out(Ptr<_>, i32, u8)))
        .runtime()
        .inputs(&[
            Input::Of(&[1]),
            Input::Of(&[4]),
            Input::Of(&[1]),
            Input::Of(&[1, 0]),
        ])
        .setup(|e, case| {
            world_for(e);
            e.mem.set_f32(SETTING_BLEND_TIME, 2.0);
            e.mem.set_f32(SETTING_MOVEMENT_SCALE, 2.0);
            words(e, DOUBLE_THIRTY, &[0, 0x403e_0000]);
            let actor = actor_at(e, 1);
            e.mem.set_u32(ANIM_ACTION, 2);
            let sequence = sequence_at(e, RTTI_ANIM_GROUP_SEQUENCE, 0, 0);
            // The held answer is the sequence itself when the case holds one (its group kind at
            // +0x10 feeds the anim action), nil otherwise.
            let held = if case.word(3) != 0 { sequence } else { 0 };
            e.mem.set_u32(HELD_ANSWER, held);
            e.mem.set_u32(sequence + 0x14, 30);
            let animation = animation_at(e, 0, 0);
            e.mem.set_u32(animation + 4, actor);
            e.mem.set_u32(animation + 0xf0, sequence);
            if held != 0 {
                // The held sequence stands for its own group: its kind word at +0x10.
                e.mem.set_u16(held + 0x10, 3);
            }
            vec![animation, case.word(1), case.word(2) as u8 as u32]
        })
        .run()
        .assert_same();
}
