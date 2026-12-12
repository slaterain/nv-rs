//! The `BSAnimGroupSequence` wrapper's basics and the animation's small tail
//! (`engine_typed::animation::bs_group`): the sequence class's constructor, run-time type and
//! scalar deleting destructor, the load buffer's byte skip, the animation reset the frame
//! manager calls, `Animation::UpdateBipOnly`, the queued model count, the two lip drivers that
//! weight a sequence by a scalar, `Animation::SkipUpdate` and the static initializer of the
//! `bAnimateDoorPhysics:General` setting.
//!
//! The world is the idle runtime's. What stands in beyond it: the sequence base constructor,
//! the sequence destruct, the bip nodes' update, the animation's group clear and kill and the
//! manager's deactivate-all and activate (the game's code), the sequence's begin and end times
//! (their cells), the node's world translation and the INI collection's instance getter, each
//! logged with its words.

use super::{block, dirty, log_call, ret, Runtime, CTRL, START_GROUP_ANSWER, ZERO_VECTOR};
use engine_core::abi::Ret;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::bs_group;
use engine_typed::animation::helpers::Animation;

/// The sequence base constructor, the sequence destruct, the bip nodes' update, the group
/// clear and kill, the manager's deactivate-all and activate, the begin and end times, the
/// node's world translation and the INI collection's getter.
const SEQUENCE_BASE_CONSTRUCT: u32 = 0x00a3_16a0;
const SEQUENCE_DESTRUCT: u32 = 0x004e_eb00;
const BIP_NODE_UPDATE_BIP_ONLY: u32 = 0x004e_fe80;
const ANIMATION_CLEAR_GROUP: u32 = 0x0049_6080;
const ANIMATION_KILL_GROUPS: u32 = 0x0049_6280;
const MANAGER_DEACTIVATE_ALL: u32 = 0x0048_fef0;
const MANAGER_ACTIVATE: u32 = 0x0047_aab0;
const SEQUENCE_BEGIN_TIME: u32 = 0x0075_9450;
const SEQUENCE_END_TIME: u32 = 0x0050_8100;
const NODE_WORLD_TRANSLATION: u32 = 0x0043_c490;
const INI_COLLECTION_INSTANCE: u32 = 0x0044_f560;
/// The play group's call (`00494740`), stood in by the runtime's world; the lip driver's start
/// needs it to store the new sequence into slot 3, so this module re-registers it.
const ANIMATION_PLAY_GROUP: u32 = 0x0049_4740;
/// The `Animation` fields the tail's tests touch: slot 3's sequence, the time, the lip time,
/// the replay delays and the skip flags.
const SLOT_3: u32 = 0xe0 + 3 * 4;
/// The cells the begin and end times answer from (past the runtime's answer cells).
const BEGIN_TIME_ANSWER: u32 = CTRL + 0x60;
const END_TIME_ANSWER: u32 = CTRL + 0x64;

/// The idle runtime's world with the tail's stand-ins registered.
fn world_for(e: &mut Engine) {
    super::world_for(e);
    // The exit path's constant page.
    e.map(0x011c_1000, 0x1000);
    e.register(SEQUENCE_BASE_CONSTRUCT, |e, a| {
        log_call(e, SEQUENCE_BASE_CONSTRUCT, a);
        ret(0)
    });
    e.register(SEQUENCE_DESTRUCT, |e, a| {
        log_call(e, SEQUENCE_DESTRUCT, a);
        ret(0)
    });
    e.register(BIP_NODE_UPDATE_BIP_ONLY, |e, a| {
        log_call(e, BIP_NODE_UPDATE_BIP_ONLY, a);
        ret(0)
    });
    e.register(ANIMATION_CLEAR_GROUP, |e, a| {
        log_call(e, ANIMATION_CLEAR_GROUP, a);
        ret(0)
    });
    e.register(ANIMATION_KILL_GROUPS, |e, a| {
        log_call(e, ANIMATION_KILL_GROUPS, a);
        ret(0)
    });
    e.register(MANAGER_DEACTIVATE_ALL, |e, a| {
        log_call(e, MANAGER_DEACTIVATE_ALL, a);
        ret(0)
    });
    e.register(MANAGER_ACTIVATE, |e, a| {
        log_call(e, MANAGER_ACTIVATE, a);
        ret(0)
    });
    e.register(SEQUENCE_BEGIN_TIME, |e, a| {
        log_call(e, SEQUENCE_BEGIN_TIME, a);
        ret(e.mem.u32(BEGIN_TIME_ANSWER))
    });
    e.register(SEQUENCE_END_TIME, |e, a| {
        log_call(e, SEQUENCE_END_TIME, a);
        Ret {
            st0: e.mem.f64(END_TIME_ANSWER),
            ..Ret::default()
        }
    });
    e.register(NODE_WORLD_TRANSLATION, |e, a| {
        log_call(e, NODE_WORLD_TRANSLATION, a);
        ret(a[0] + 0x58)
    });
    e.register(0x004f_5d90, |e, a| {
        log_call(e, 0x004f_5d90, a);
        e.mem.set_f32(a[0] + 4, f32::from_bits(a[1]));
        ret(0)
    });
}

/// A `BSAnimGroupSequence`-sized block.
fn sequence_block(e: &mut Engine) -> u32 {
    block(e, 0x78, &[])
}

// ---- The sequence class ----

/// Constructs a group sequence: the base constructor runs, the vtable is the class's and the
/// group pointer starts nil.
#[test]
fn group_sequence_constructor_builds_the_base() {
    Diff::new(entry!(0x0049_baa0, bs_group::fn_0049baa0(Ptr<_>) -> Ptr<_>))
        .runtime()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _case| {
            world_for(e);
            vec![dirty(e, 0x78)]
        })
        .run()
        .assert_same();
}

/// `GetRTTI` answers the class's `NiRTTI` without touching anything.
#[test]
fn group_sequence_get_rtti_answers_the_class_rtti() {
    Diff::new(entry!(
        0x0049_bb10,
        bs_group::bs_anim_group_sequence_get_rtti(Ptr<_>) -> u32
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        vec![0x1234]
    })
    .run()
    .assert_same();
}

/// The deleting destructor runs the sequence's destruct and, with the delete bit, frees the
/// 0x78 bytes.
#[test]
fn group_sequence_deleting_destructor_deletes_when_asked() {
    Diff::new(entry!(
        0x0049_bb20,
        bs_group::bs_anim_group_sequence_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world_for(e);
        vec![dirty(e, 0x78), case.word(0)]
    })
    .run()
    .assert_same();
}

/// The load buffer's byte skip adds the count to the word at +0xc.
#[test]
fn load_buffer_skip_adds_the_count() {
    Diff::new(entry!(0x0049_bb50, bs_group::fn_0049bb50(Ptr<_>, u32)))
        .runtime()
        .inputs(&[Input::Of(&[23])])
        .setup(|e, case| {
            world_for(e);
            let buffer = block(e, 0x20, &[0, 0, 100]);
            vec![buffer, case.word(0)]
        })
        .run()
        .assert_same();
}

// ---- The reset ----

/// The frame manager's reset: the skip flag cleared, the groups cleared and killed, both idle
/// pointers let go, slot 7's sequence dropped, the manager left alone without one, and the two
/// replay delays freed and the list emptied.
#[test]
fn reset_frees_the_replay_delays() {
    Diff::new(entry!(
        0x0049_bb70,
        bs_group::fn_0049bb70(Ptr<Animation>, u32)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        let this = e.mem.alloc(0x13c);
        e.mem.set_u8(this + 0x120, 1);
        e.mem.set_u32(this + 0xfc, 0x77);
        // Two replay delays: the head cell's item, then one node {item, next}.
        let node = block(e, 8, &[0xd1, 0]);
        e.mem.set_u32(this + 0x134, 0xd0);
        e.mem.set_u32(this + 0x138, node);
        vec![this, 0]
    })
    .run()
    .assert_same();
}

// ---- UpdateBipOnly ----

/// Moves the accumulation root to the animation's translate, updates the bip nodes with it,
/// reports the root's world translation to the output and moves the root back to the zero
/// vector. Without an output nothing is reported; without a root only the bip nodes update.
#[test]
fn update_bip_only_moves_the_accumulation_root() {
    Diff::new(entry!(
        0x0049_bca0,
        bs_group::animation_update_bip_only(Ptr<_>, f32, Ptr<_>, u32)
    ))
    .runtime()
    .inputs(&[Input::Of(&[1, 1]), Input::Of(&[0, 1]), Input::Of(&[1, 0])])
    .setup(|e, case| {
        world_for(e);
        let this = e.mem.alloc(0x13c);
        let root = block(e, 0x40, &[]);
        e.mem.set_u32(this + 0x8, root);
        if case.word(1) != 0 {
            let accum = block(e, 0x80, &[]);
            e.mem.set_u32(this + 0xc, accum);
            e.mem.set_f32(this + 0x1c, 4.0);
            e.mem.set_f32(this + 0x20, 5.0);
            e.mem.set_f32(this + 0x24, 6.0);
        }
        let out = if case.word(0) != 0 {
            block(e, 0xc, &[])
        } else {
            0
        };
        vec![this, 0.5f32.to_bits(), out, 1]
    })
    .run()
    .assert_same();
}

/// The zero vector the root moves back to sits at its executable address.
#[test]
fn the_zero_vector_is_readable() {
    Diff::new(entry!(
        0x0049_bca0,
        bs_group::animation_update_bip_only(Ptr<_>, f32, Ptr<_>, u32)
    ))
    .runtime()
    .inputs(&[Input::Of(&[1, 1])])
    .setup(|e, _case| {
        world_for(e);
        let this = e.mem.alloc(0x13c);
        let root = block(e, 0x40, &[]);
        let accum = block(e, 0x80, &[]);
        e.mem.set_u32(this + 0x8, root);
        e.mem.set_u32(this + 0xc, accum);
        e.mem.set_f32(this + 0x1c, 4.0);
        e.mem.set_f32(this + 0x20, 5.0);
        e.mem.set_f32(this + 0x24, 6.0);
        let _ = ZERO_VECTOR;
        vec![this, 0.5f32.to_bits(), block(e, 0xc, &[]), 1]
    })
    .run()
    .assert_same();
}

// ---- The queued model count ----

/// Counts the models in `kfModelList`: none, then two nodes.
#[test]
fn queued_model_count_walks_the_list() {
    Diff::new(entry!(
        0x0049_bd30,
        bs_group::fn_0049bd30(Ptr<Animation>) -> u32
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world_for(e);
        let this = e.mem.alloc(0x13c);
        if case.word(0) != 0 {
            e.mem.set_u32(this + 0x104, 0x2a);
            let node = block(e, 8, &[0x2b, 0]);
            e.mem.set_u32(this + 0x108, node);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

// ---- The lip drivers ----

/// A weight of exactly 0 with a sequence in slot 3 updates it to time 0 (its state is 0, so
/// only the note index resets) and clears the slot.
#[test]
fn lip_driver_without_a_weight_clears_the_slot() {
    Diff::new(entry!(0x0049_bdc0, bs_group::fn_0049bdc0(Ptr<_>, f32)))
        .runtime()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _case| {
            world_for(e);
            let this = e.mem.alloc(0x13c);
            let sequence = sequence_block(e);
            e.mem.set_u32(this + SLOT_3, sequence);
            vec![this, 0.0f32.to_bits()]
        })
        .run()
        .assert_same();
}

/// A weight of exactly 0 with an empty slot stops at once.
#[test]
fn lip_driver_without_a_weight_and_without_a_sequence_stops() {
    Diff::new(entry!(0x0049_bdc0, bs_group::fn_0049bdc0(Ptr<_>, f32)))
        .runtime()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _case| {
            world_for(e);
            vec![e.mem.alloc(0x13c), 0.0f32.to_bits()]
        })
        .run()
        .assert_same();
}

/// A weight with a playing sequence in slot 3: the lip time becomes begin plus the span's
/// weight, and the sequence's phase becomes the lip time minus the animation's time.
#[test]
fn lip_driver_weights_the_sequence() {
    Diff::new(entry!(0x0049_bdc0, bs_group::fn_0049bdc0(Ptr<_>, f32)))
        .runtime()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _case| {
            world_for(e);
            let this = e.mem.alloc(0x13c);
            let sequence = sequence_block(e);
            e.mem.set_u32(sequence + 0x44, 1);
            e.mem.set_u32(this + SLOT_3, sequence);
            e.mem.set_f32(this + 0xd0, 1.5);
            e.mem.set_f32(BEGIN_TIME_ANSWER, 2.0);
            e.mem.set_f64(END_TIME_ANSWER, 10.0);
            vec![this, 0.25f32.to_bits()]
        })
        .run()
        .assert_same();
}

/// A weight with an empty slot starts group 0xe1; the started sequence (state 0) updates to
/// its begin time plus the animation's time and, not playing, nothing more.
#[test]
fn lip_driver_starts_the_group_and_updates_the_new_sequence() {
    Diff::new(entry!(0x0049_bdc0, bs_group::fn_0049bdc0(Ptr<_>, f32)))
        .runtime()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _case| {
            world_for(e);
            let sequence = sequence_block(e);
            e.mem.set_u32(START_GROUP_ANSWER, sequence);
            e.register(ANIMATION_PLAY_GROUP, |e, a| {
                log_call(e, ANIMATION_PLAY_GROUP, a);
                let sequence = e.mem.u32(START_GROUP_ANSWER);
                e.mem.set_u32(a[0] + SLOT_3, sequence);
                ret(sequence)
            });
            e.mem.set_f32(BEGIN_TIME_ANSWER, 2.0);
            let this = e.mem.alloc(0x13c);
            e.mem.set_f32(this + 0xd0, 1.5);
            vec![this, 0.25f32.to_bits()]
        })
        .run()
        .assert_same();
}

/// The same driver on a manager: a weight of exactly 0 on a playing sequence sets its phase to
/// 0 and updates it to time 0.
#[test]
fn the_managers_lip_driver_resets_a_playing_sequence() {
    Diff::new(entry!(
        0x0049_bf10,
        bs_group::fn_0049bf10(f32, Ptr<_>, Ptr<_>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        let sequence = sequence_block(e);
        e.mem.set_u32(sequence + 0x44, 1);
        vec![0.0f32.to_bits(), block(e, 0x80, &[]), sequence]
    })
    .run()
    .assert_same();
}

/// With a weight and an inactive sequence, the manager is activated, the sequence activated
/// with it and updated to its begin time plus the time scale's seconds.
#[test]
fn the_managers_lip_driver_activates_an_inactive_sequence() {
    Diff::new(entry!(
        0x0049_bf10,
        bs_group::fn_0049bf10(f32, Ptr<_>, Ptr<_>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        let sequence = sequence_block(e);
        e.mem.set_u32(super::TIME_SCALE_OBJECT + 0x14, 1000);
        e.mem.set_f32(BEGIN_TIME_ANSWER, 2.0);
        vec![0.25f32.to_bits(), block(e, 0x80, &[]), sequence]
    })
    .run()
    .assert_same();
}

/// With a weight and a playing sequence, the phase becomes begin plus the span's weight minus
/// the time scale's seconds.
#[test]
fn the_managers_lip_driver_weights_a_playing_sequence() {
    Diff::new(entry!(
        0x0049_bf10,
        bs_group::fn_0049bf10(f32, Ptr<_>, Ptr<_>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        let sequence = sequence_block(e);
        e.mem.set_u32(sequence + 0x44, 1);
        e.mem.set_u32(super::TIME_SCALE_OBJECT + 0x14, 1000);
        e.mem.set_f32(BEGIN_TIME_ANSWER, 2.0);
        e.mem.set_f64(END_TIME_ANSWER, 10.0);
        vec![0.25f32.to_bits(), block(e, 0x80, &[]), sequence]
    })
    .run()
    .assert_same();
}

/// Nothing happens without a manager or without a sequence, and a weight of 0 on an inactive
/// sequence leaves both alone.
#[test]
fn the_managers_lip_driver_stops_without_its_parts() {
    Diff::new(entry!(
        0x0049_bf10,
        bs_group::fn_0049bf10(f32, Ptr<_>, Ptr<_>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[3])])
    .setup(|e, case| {
        world_for(e);
        let sequence = sequence_block(e);
        let manager = block(e, 0x80, &[]);
        match case.word(0) {
            0 => vec![0.0f32.to_bits(), 0, sequence],
            1 => vec![0.0f32.to_bits(), manager, 0],
            _ => vec![0.0f32.to_bits(), 0, 0],
        }
    })
    .run()
    .assert_same();
}

// ---- The tail ----

/// `SkipUpdate` stores the flag and reads nothing else.
#[test]
fn skip_update_stores_the_flag() {
    Diff::new(entry!(
        0x008e_eaa0,
        bs_group::animation_skip_update(Ptr<_>, u8)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world_for(e);
        vec![e.mem.alloc(0x13c), case.word(0) as u8 as u32]
    })
    .run()
    .assert_same();
}

/// The static initializer builds the door physics setting (its page mapped, its name the
/// executable's string) and registers its destructor with `atexit`.
#[test]
fn special_idle_auto_builds_the_setting() {
    Diff::new(entry!(0x00f3_9c20, bs_group::animation_special_idle_auto()))
        .runtime()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _case| {
            world_for(e);
            e.map(0x011c_4000, 0x1000);
            e.map(0x0127_1000, 0x1000);
            super::exit_path(e);
            // The INI collection: a fresh object whose add slot (4) is a stand-in; its
            // address goes into a cell the getter's stand-in answers from.
            let vtable = block(e, 8, &[super::VT_FN, super::VT_FN + 4]);
            let collection = block(e, 0x10, &[vtable]);
            e.mem.set_u32(CTRL + 0x70, collection);
            e.register(INI_COLLECTION_INSTANCE, |e, a| {
                log_call(e, INI_COLLECTION_INSTANCE, a);
                ret(e.mem.u32(CTRL + 0x70))
            });
            e.register(super::VT_FN + 4, |e, a| {
                log_call(e, super::VT_FN + 4, a);
                ret(0)
            });
            vec![]
        })
        .run()
        .assert_same();
}
