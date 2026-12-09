//! Diff tests for the special idle functions: the queue, the replace, the starts,
//! the frees, the sequence lookup and the working tests. The setup worlds follow
//! `idle.rs`, which read the disassembly: the idle addressable at +0x124, the
//! queued one at +0x128 and the two parked slots at +0x12c and +0x130, with the
//! queue and the replace going through the model loader's answers.

use super::{
    actor_at, animation_at, block, dirty, idle_at, idle_form_at, log_call, ret, text, vtable,
    Runtime, ADD_ANIMATION_ANSWER, ANIM_ACTION, CTRL, IDLE_FORM_BYTE_ANSWER,
    IDLE_FORM_WORD_ANSWER, IDLE_SEQUENCE_ANSWER, START_GROUP_ANSWER, VATS_OBJECT, VT_FN,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{helpers::Animation, special};
use engine_typed::pathing::PATHING;

/// The sequence of the group a form falls back to: it answers its only argument.
const SEQUENCE_OF_GROUP: u32 = 0x0048_f7f0;
/// The byte speed of a group, at +0x14 of it: the blend-out reads it as a word.
const GROUP_BYTE_SPEED: u32 = 0x0049_5520;
/// The weapon drawn flag of an actor, at +0x1f0 of it.
const ACTOR_IS_WEAPON_DRAWN: u32 = 0x008a_16d0;
/// Starting an animation on an actor: the queued and started idles call it.
const ACTOR_START_ANIMATION: u32 = 0x008b_28c0;
/// Clearing the animation group of an actor at a slot, standing in for the
/// `clear group` function under test elsewhere.
const ANIMATION_CLEAR_GROUP: u32 = 0x0049_6080;
/// The fixed string's `c_str`, which turns a form's name word into a word.
const FIXED_STRING_CSTR: u32 = 0x0043_b1b0;
/// The idle process's slot for the queue handoff, at `VT_FN` of its vtable.
const SLOT_PROCESS_SET_IDLE: u32 = 0x390;
/// The game's `remove at` of the controller manager's sequence array.
const ARRAY_REMOVE_AT: u32 = 0x00a4_7540;
/// The game's `remove at` of a string map, not reached with an empty name map.
const STRING_MAP_REMOVE_AT: u32 = 0x00e9_1fd0;
/// The blend time setting, at 0x011c_56fc, read as a float.
const SETTING_BLEND_TIME: u32 = 0x011c_5700;
/// The movement scale setting, at 0x011c_5724, read as a float.
const SETTING_MOVEMENT_SCALE: u32 = 0x011c_5728;
/// The animation sequence map's vtable, at 0x0101_ded0 in the executable.
const MAP_VTABLE: u32 = 0x0101_ded0;
/// The entry's virtual slot for its held sequence, at +0x10 of the stand-in vtable.
const ENTRY_SEQUENCE: u32 = VT_FN + 0x10;
/// The cell the slot's stand-in answers from.
const ENTRY_SEQUENCE_CELL: u32 = CTRL + 0x78;
/// The game loader's pointer, whose object's bit 1 of +0x244 the replace reads.
const GAME_LOADER_POINTER: u32 = 0x011d_df38;
/// The game's log calls, standing in for the real ones.
const LOG_QUEUE_JUST_STARTED: u32 = 0x0101_dd28;
const LOG_IDLE_FREE_JUST_STARTED: u32 = 0x0101_dd78;
/// The simple list's push back, which parks a replay delay on the animation.
const SIMPLE_LIST_PUSH_BACK: u32 = 0x0090_5820;
/// The map's slots, copied from the executable's, for its vtable.
const SEQUENCE_MAP_SLOTS: [u32; 7] = [
    0x0049_c080,
    0x0049_c4c0,
    0x0069_1e50,
    0x0049_c4e0,
    0x0045_34f0,
    0x0048_6a90,
    0x0066_6050,
];

/// The world for the special idle tests: the base world plus the helpers the
/// queue, the replace and the frees reach.
fn world_for(e: &mut Engine) {
    super::world_for(e);
    // The fixed string's c_str answers the name word it holds.
    e.register(
        FIXED_STRING_CSTR,
        |e, a| {
            log_call(e, FIXED_STRING_CSTR, &a);
            ret(e.mem.u32(a[0]))
        },
    );
    // The sequence of the group answers its argument.
    e.register(
        SEQUENCE_OF_GROUP,
        |e, a| {
            log_call(e, SEQUENCE_OF_GROUP, &a);
            ret(a[0])
        },
    );
    // The byte speed of a group, at +0x14 of it.
    e.register(
        GROUP_BYTE_SPEED,
        |e, a| {
            log_call(e, GROUP_BYTE_SPEED, &a);
            ret(e.mem.u32(a[0] + 0x14) & 0xff)
        },
    );
    // The weapon drawn flag of an actor, at +0x1f0 of it.
    e.register(
        ACTOR_IS_WEAPON_DRAWN,
        |e, a| {
            log_call(e, ACTOR_IS_WEAPON_DRAWN, &a);
            ret(e.mem.u32(a[0] + 0x1f0))
        },
    );
    // Starting an animation on an actor answers 0.
    e.register(
        ACTOR_START_ANIMATION,
        |e, a| {
            log_call(e, ACTOR_START_ANIMATION, &a);
            ret(0)
        },
    );
    // Clearing the group answers 0.
    e.register(
        ANIMATION_CLEAR_GROUP,
        |e, a| {
            log_call(e, ANIMATION_CLEAR_GROUP, &a);
            ret(0)
        },
    );
    // The idle process's slot for the queue handoff.
    e.register(
        VT_FN + SLOT_PROCESS_SET_IDLE,
        |e, a| {
            log_call(e, VT_FN + SLOT_PROCESS_SET_IDLE, &a);
            ret(0)
        },
    );
    // The entry's slot for its held sequence, answering the test's cell.
    e.register(
        ENTRY_SEQUENCE,
        |e, a| {
            log_call(e, ENTRY_SEQUENCE, &a);
            ret(e.mem.u32(ENTRY_SEQUENCE_CELL))
        },
    );
    // The vtable slot 0, which the map's destructor uses on a removed entry.
    e.register(
        VT_FN,
        |e, a| {
            log_call(e, VT_FN, &a);
            ret(0)
        },
    );
    // The game's `remove at` of the controller manager's sequence array,
    // copied from the controller manager tests.
    e.register(
        ARRAY_REMOVE_AT,
        |e, a| {
            let storage = e.mem.u32(a[0] + 4);
            let element = e.mem.u32(storage + 4 * a[2]);
            e.mem.set_u32(storage + 4 * a[2], 0);
            e.mem.set_u32(a[1], element);
            e.mem.set_u32(element + 4, e.mem.u32(element + 4) + 1);
            ret(0)
        },
    );
    // The string map's `remove at`, not reached with an empty name map.
    e.register(
        STRING_MAP_REMOVE_AT,
        |e, a| {
            log_call(e, STRING_MAP_REMOVE_AT, &a);
            ret(0)
        },
    );
    // The queue's log calls, standing in for the real ones.
    e.register(
        LOG_QUEUE_JUST_STARTED,
        |e, a| {
            log_call(e, LOG_QUEUE_JUST_STARTED, &a);
            ret(0)
        },
    );
    e.register(
        LOG_IDLE_FREE_JUST_STARTED,
        |e, a| {
            log_call(e, LOG_IDLE_FREE_JUST_STARTED, &a);
            ret(0)
        },
    );
    // The simple list's push back, which parks a replay delay on the animation.
    e.register(
        SIMPLE_LIST_PUSH_BACK,
        |e, a| {
            log_call(e, SIMPLE_LIST_PUSH_BACK, &a);
            ret(0)
        },
    );
}

/// A sequence object whose name and array size are 0, with the reference count
/// `count` and the stand-in vtable, as the queued idles and the frees see them.
fn sequence_at(e: &mut Engine, count: u32) -> u32 {
    let sequence = block(e, 0x78, &[]);
    let vt = vtable(e, 0x100);
    e.mem.set_u32(sequence, vt);
    e.mem.set_u32(sequence + 4, count);
    sequence
}

/// The model an idle holds: the group at +8 and the two counts the releases move.
fn kf_model_at(e: &mut Engine, group: u32) -> u32 {
    let kf = block(e, 0x20, &[]);
    e.mem.set_u32(kf + 8, group);
    e.mem.set_u32(kf + 0xc, 2);
    e.mem.set_u32(kf + 0x10, 2);
    kf
}

/// The animation group: its kind word at +0x10, which the map key reads.
fn group_at(e: &mut Engine, kind: u16) -> u32 {
    let group = block(e, 0x40, &[]);
    e.mem.set_u16(group + 0x10, kind);
    group
}

/// The flag object the replace reads its bit-1 of (+0x244), at the global's word.
fn flag_object_at(e: &mut Engine, set: bool) -> u32 {
    let flag = block(e, 0x248, &[]);
    e.mem.set_u32(GAME_LOADER_POINTER, flag);
    if set {
        e.mem.set_u32(flag + 0x244, 2);
    }
    flag
}

/// Writes the map's vtables, copied from the executable's, over the base slots.
fn map_vtables(e: &mut Engine) {
    e.map(0x0101_d000, 0x1000);
    super::words(
        e,
        MAP_VTABLE,
        &SEQUENCE_MAP_SLOTS,
    );
}

/// A map of 5 buckets holding `entries`, its vtable the executable's, its
/// buckets a fresh table, as the frees see them at +0xdc.
fn map_at(e: &mut Engine, entries: &[(u32, u32)]) -> u32 {
    let buckets = 5u32;
    let map = dirty(e, 0x44);
    let table = e.mem.alloc(4 * buckets);
    super::words(e, map, &[MAP_VTABLE, buckets, table, entries.len() as u32]);
    for &(key, value) in entries {
        let at = table + 4 * (key % buckets);
        let head = e.mem.u32(at);
        let node = block(e, 0xc, &[head, key, value]);
        e.mem.set_u32(at, node);
    }
    map
}

/// A controller manager holding `sequences` in its inline array at +0x34
/// (storage, capacity, size, count, step) and in its active set at +0x44
/// (storage, used), its name map at +0x50 left empty.
fn manager_at(e: &mut Engine, sequences: &[u32]) -> u32 {
    let manager = e.mem.alloc(0x7c);
    let storage = e.mem.alloc(4 * sequences.len().max(1) as u32 + 4);
    let mut present = 0u16;
    for (index, sequence) in (0u32..).zip(sequences.iter().copied()) {
        e.mem.set_u32(storage + 4 * index, sequence);
        if sequence != 0 {
            present += 1;
        }
    }
    e.mem.set_u32(manager + 0x38, storage);
    e.mem.set_u16(manager + 0x3c, sequences.len() as u16);
    e.mem.set_u16(manager + 0x3e, sequences.len() as u16);
    e.mem.set_u16(manager + 0x40, present);
    e.mem.set_u16(manager + 0x42, 10);
    let active = e.mem.alloc(4 * sequences.len().max(1) as u32 + 4);
    for (index, sequence) in (0u32..).zip(sequences.iter().copied()) {
        e.mem.set_u32(active + 4 * index, sequence);
    }
    e.mem.set_u32(manager + 0x44, active);
    e.mem.set_u32(manager + 0x48, sequences.len() as u32);
    e.mem.set_u32(manager + 0x4c, sequences.len() as u32);
    manager
}

#[test]
fn queue_without_a_current_idle_builds_and_queues_one() {
    Diff::new(entry!(
        0x0049_7ca0,
        special::special_idle_queue(Ptr<Animation>, Ptr, u32)
    ))
    .runtime()
    .inputs(&[Input::Of(&[3]), Input::Of(&[0x14])])
    .setup(|e, case| {
        world_for(e);
        let name = e.mem.alloc(0x10);
        let form = idle_form_at(e, name);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        e.mem.set_u32(animation + 4, actor);
        vec![animation, form, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn queue_gives_up_on_a_just_started_idle() {
    Diff::new(entry!(
        0x0049_7ca0,
        special::special_idle_queue(Ptr<Animation>, Ptr, u32)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0x14])])
    .setup(|e, case| {
        world_for(e);
        let name = e.mem.alloc(0x10);
        let form = idle_form_at(e, name);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        e.mem.set_u32(animation + 4, actor);
        let current = idle_at(e, 1, 0, 0, 0);
        e.mem.set_u32(current + 0x14, 0x14);
        e.mem.set_u32(animation + 0x124, current);
        let sequence = block(e, 0x48, &[]);
        e.mem.set_u32(sequence + 0x44, 2);
        let name = text(e, "just started");
        let holder = block(e, 4, &[name]);
        e.mem.set_u32(sequence + 8, holder);
        e.mem.set_u32(IDLE_SEQUENCE_ANSWER, sequence);
        e.mem.set_u32(animation + 0xe4, sequence);
        vec![animation, form, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn queue_blends_the_current_idle_out_and_parks_it() {
    Diff::new(entry!(
        0x0049_7ca0,
        special::special_idle_queue(Ptr<Animation>, Ptr, u32)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0x14])])
    .setup(|e, case| {
        world_for(e);
        e.mem.set_f32(SETTING_BLEND_TIME, 2.0);
        e.mem.set_f32(SETTING_MOVEMENT_SCALE, 2.0);
        let name = e.mem.alloc(0x10);
        let form = idle_form_at(e, name);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        e.mem.set_u32(animation + 4, actor);
        let current = idle_at(e, 1, 0, 0, 0);
        e.mem.set_u32(current + 0x14, 0x14);
        e.mem.set_u32(animation + 0x124, current);
        let sequence = block(e, 0x48, &[]);
        e.mem.set_u32(sequence + 0x44, 1);
        e.mem.set_u32(IDLE_SEQUENCE_ANSWER, sequence);
        e.mem.set_u32(animation + 0xe4, sequence);
        vec![animation, form, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn queue_for_process_hands_the_form_to_the_process() {
    Diff::new(entry!(
        0x0049_7f20,
        special::idle_queue_for_process(Ptr<Animation>, Ptr, Ptr, i32, u32)
    ))
    .runtime()
    .inputs(&[Input::Of(&[3, 1]), Input::Of(&[0, 3])])
    .setup(|e, case| {
        world_for(e);
        let name = e.mem.alloc(0x10);
        let form = idle_form_at(e, name);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        e.mem.set_u32(animation + 4, actor);
        vec![animation, form, actor, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn replace_builds_the_queued_idle_by_the_flag() {
    Diff::new(entry!(
        0x0049_8030,
        special::special_idle_replace(Ptr<Animation>, Ptr, Ptr, u32)
    ))
    .runtime()
    .inputs(&[Input::Of(&[1, 0])])
    .setup(|e, case| {
        world_for(e);
        flag_object_at(e, case.word(0) != 0);
        let name = e.mem.alloc(0x10);
        let form = idle_form_at(e, name);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        e.mem.set_u32(animation + 4, actor);
        vec![animation, form, actor, 3]
    })
    .run()
    .assert_same();
}

#[test]
fn replace_ov2_adds_the_queued_models_kf() {
    Diff::new(entry!(
        0x0049_8170,
        special::special_idle_replace_ov2(Ptr<Animation>) -> bool
    ))
    .runtime()
    .inputs(&[Input::Of(&[1, 0])])
    .setup(|e, case| {
        world_for(e);
        e.mem.set_u32(ADD_ANIMATION_ANSWER, case.word(0));
        let animation = animation_at(e);
        let queued = idle_at(e, 1, 0, 0, 0);
        let kf = kf_model_at(e, 0);
        e.mem.set_u32(queued + 0x10, kf);
        e.mem.set_u32(animation + 0x128, queued);
        vec![animation]
    })
    .run()
    .assert_same();
}

#[test]
fn loaded_answers_whether_an_idle_is_loaded() {
    Diff::new(entry!(
        0x0049_81f0,
        special::special_idle_loaded(Ptr<Animation>) -> bool
    ))
    .runtime()
    .inputs(&[Input::Of(&[0xff, 1, 0])])
    .setup(|e, case| {
        world_for(e);
        let animation = animation_at(e);
        if case.word(0) != 0xff {
            let idle = idle_at(e, case.word(0), 0, 0, 0);
            e.mem.set_u32(animation + 0x124, idle);
        }
        vec![animation]
    })
    .run()
    .assert_same();
}

/// The world of a started idle: the group and model held, the form and section set,
/// the load answered, and the group play answered with a fresh sequence.
fn started_idle_world(e: &mut Engine, animation: u32, at: u32) {
    e.mem.set_u32(ANIM_ACTION, 0);
    e.mem.set_u32(ADD_ANIMATION_ANSWER, 1);
    let sequence = block(e, 8, &[]);
    e.mem.set_u32(START_GROUP_ANSWER, sequence);
    e.mem.set_u32(IDLE_FORM_BYTE_ANSWER, 0);
    e.mem.set_u32(IDLE_FORM_WORD_ANSWER, 0);
    e.mem.set_u32(IDLE_SEQUENCE_ANSWER, sequence);
    let group = group_at(e, 1);
    let kf = kf_model_at(e, group);
    let form = block(e, 0x10, &[]);
    let idle = idle_at(e, 1, 0, 0, 0);
    e.mem.set_u32(idle + 0x10, kf);
    e.mem.set_u32(idle + 0x14, 3);
    e.mem.set_u32(idle + 0x2c, form);
    e.mem.set_u32(idle + 0x30, animation);
    e.mem.set_u32(at, idle);
}

#[test]
fn start_on_actor_needs_a_loaded_idle() {
    Diff::new(entry!(
        0x0049_8230,
        special::idle_start_on_actor(Ptr<Animation>, Ptr) -> bool
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world_for(e);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        if case.word(0) != 0 {
            started_idle_world(e, animation, animation + 0x124);
        }
        vec![animation, actor]
    })
    .run()
    .assert_same();
}

#[test]
fn start_on_actor_sets_the_action_on_the_actor() {
    Diff::new(entry!(
        0x0049_8230,
        special::idle_start_on_actor(Ptr<Animation>, Ptr) -> bool
    ))
    .runtime()
    .inputs(&[Input::Of(&[1])])
    .setup(|e, case| {
        world_for(e);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        started_idle_world(e, animation, animation + 0x124);
        let idle = e.mem.u32(animation + 0x124);
        e.mem.set_u32(idle + 0x34, actor);
        vec![animation, actor]
    })
    .run()
    .assert_same();
}

#[test]
fn start_gives_up_on_a_queued_idle_not_loaded() {
    Diff::new(entry!(
        0x0049_8290,
        special::idle_start(Ptr<Animation>) -> bool
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        let animation = animation_at(e);
        let idle = idle_at(e, 0, 0, 0, 0);
            e.mem.set_u32(animation + 0x128, idle);
        vec![animation]
    })
    .run()
    .assert_same();
}

#[test]
fn start_moves_the_queued_idle_and_starts_it() {
    Diff::new(entry!(
        0x0049_8290,
        special::idle_start(Ptr<Animation>) -> bool
    ))
    .runtime()
    .inputs(&[Input::Of(&[1])])
    .setup(|e, case| {
        world_for(e);
        let animation = animation_at(e);
        started_idle_world(e, animation, animation + 0x128);
        vec![animation]
    })
    .run()
    .assert_same();
}

#[test]
fn start_parks_a_replay_delay_on_the_list() {
    Diff::new(entry!(
        0x0049_8290,
        special::idle_start(Ptr<Animation>) -> bool
    ))
    .runtime()
    .inputs(&[Input::Of(&[1])])
    .setup(|e, case| {
        world_for(e);
        let animation = animation_at(e);
        started_idle_world(e, animation, animation + 0x128);
        e.mem.set_u32(IDLE_FORM_WORD_ANSWER, 5);
        vec![animation]
    })
    .run()
    .assert_same();
}

#[test]
fn playing_answers_whether_the_current_idle_plays() {
    Diff::new(entry!(
        0x0049_85b0,
        special::special_idle_playing(Ptr<Animation>) -> bool
    ))
    .runtime()
    .inputs(&[Input::Of(&[0xff, 2, 1])])
    .setup(|e, case| {
        world_for(e);
        let animation = animation_at(e);
        if case.word(0) != 0xff {
            let idle = idle_at(e, case.word(0), 0, 0, 0);
            e.mem.set_u32(animation + 0x124, idle);
        }
        vec![animation]
    })
    .run()
    .assert_same();
}

#[test]
fn done_playing_answers_the_current_idles_sequence() {
    Diff::new(entry!(
        0x0049_85f0,
        special::special_idle_done_playing(Ptr<Animation>) -> bool
    ))
    .runtime()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 3, 2]),
    ])
    .setup(|e, case| {
        world_for(e);
        let animation = animation_at(e);
        if case.word(0) == 0 {
            let idle = idle_at(e, 1, 0, 0, 0);
            e.mem.set_u32(animation + 0x128, idle);
        } else if case.word(0) == 2 {
            let sequence = if case.word(1) != 0 { block(e, 0x48, &[]) } else { 0 };
            e.mem.set_u32(IDLE_SEQUENCE_ANSWER, sequence);
            let idle = idle_at(e, case.word(2), 0, 0, 0);
            e.mem.set_u32(animation + 0x124, idle);
        }
        vec![animation]
    })
    .run()
    .assert_same();
}

#[test]
fn free_without_a_model_removes_a_held_nothing() {
    Diff::new(entry!(
        0x0049_8670,
        special::anim_idle_free(Ptr<Animation>, Ptr)
    ))
    .runtime()
    .family(&PATHING)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        map_vtables(e);
        let animation = animation_at(e);
        e.mem.set_u8(animation + 0xcd, 1);
        let map = map_at(e, &[]);
        e.mem.set_u32(animation + 0xdc, map);
        let idle = idle_at(e, 1, 0, 0, 0);
            e.mem.set_u32(animation + 0x124, idle);
        e.mem.set_u32(IDLE_SEQUENCE_ANSWER, 0);
        vec![animation, animation + 0x124]
    })
    .run()
    .assert_same();
}

#[test]
fn free_removes_the_entry_and_its_node() {
    Diff::new(entry!(
        0x0049_8670,
        special::anim_idle_free(Ptr<Animation>, Ptr)
    ))
    .runtime()
    .family(&PATHING)
    .inputs(&[Input::Of(&[0]), Input::Of(&[1])])
    .setup(|e, case| {
        world_for(e);
        map_vtables(e);
        let animation = animation_at(e);
        e.mem.set_u8(animation + 0xcd, 1);
        let group = group_at(e, 3);
        let kf = kf_model_at(e, group);
        let idle = idle_at(e, 1, 0, 0, 0);
        e.mem.set_u32(idle + 0x10, kf);
        e.mem.set_u32(idle + 0x14, 2);
        e.mem.set_u32(animation + 0x124, idle);
        let sequence = block(e, 0x48, &[]);
        let vt = vtable(e, 0x20);
        let entry = block(e, 0x14, &[vt]);
        let map = map_at(e, &[(3, entry)]);
        e.mem.set_u32(animation + 0xdc, map);
        e.mem.set_u32(ENTRY_SEQUENCE_CELL, sequence);
        e.mem.set_u32(IDLE_SEQUENCE_ANSWER, sequence);
        if case.word(0) != 0 {
            e.mem.set_u32(IDLE_SEQUENCE_ANSWER, 0);
        }
        vec![animation, animation + 0x124]
    })
    .run()
    .assert_same();
}

#[test]
fn free_takes_the_sequence_out_of_the_manager() {
    Diff::new(entry!(
        0x0049_8670,
        special::anim_idle_free(Ptr<Animation>, Ptr)
    ))
    .runtime()
    .family(&PATHING)
    .goes_by_address(&[0x00a2_e7d0])
    .translation_calls_plainly(&[0x00a2_e7d0])
    .local_at(0x00a2_e7d0, 2, 4)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        map_vtables(e);
        let animation = animation_at(e);
        e.mem.set_u8(animation + 0xcd, 0);
        let group = group_at(e, 3);
        let kf = kf_model_at(e, group);
        let idle = idle_at(e, 1, 0, 0, 0);
        e.mem.set_u32(idle + 0x10, kf);
        e.mem.set_u32(idle + 0x14, 2);
        e.mem.set_u32(animation + 0x124, idle);
        let sequence = sequence_at(e, 4);
        let vt = vtable(e, 0x20);
        let entry = block(e, 0x14, &[vt]);
        let map = map_at(e, &[(3, entry)]);
        e.mem.set_u32(animation + 0xdc, map);
        e.mem.set_u32(ENTRY_SEQUENCE_CELL, sequence);
        e.mem.set_u32(IDLE_SEQUENCE_ANSWER, sequence);
        e.mem.set_u32(animation + 0x100, sequence);
        let manager = manager_at(e, &[sequence]);
        e.mem.set_u32(animation + 0xd8, manager);
        vec![animation, animation + 0x124]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_free_moves_the_queued_idle_to_current() {
    Diff::new(entry!(
        0x0049_8910,
        special::special_idle_free(Ptr<Animation>, u8, u8)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0]), Input::Of(&[0])])
    .setup(|e, case| {
        world_for(e);
        let animation = animation_at(e);
        vec![animation, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_free_parks_the_current_idle_without_a_sequence() {
    Diff::new(entry!(
        0x0049_8910,
        special::special_idle_free(Ptr<Animation>, u8, u8)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0]), Input::Of(&[0])])
    .setup(|e, case| {
        world_for(e);
        let animation = animation_at(e);
        let current = idle_at(e, 1, 0, 0, 0);
        e.mem.set_u32(current + 0x14, 3);
        e.mem.set_u32(animation + 0x124, current);
        e.mem.set_u32(IDLE_SEQUENCE_ANSWER, 0);
        vec![animation, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_free_gives_up_on_a_just_started_idle() {
    Diff::new(entry!(
        0x0049_8910,
        special::special_idle_free(Ptr<Animation>, u8, u8)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0]), Input::Of(&[0])])
    .setup(|e, case| {
        world_for(e);
        let animation = animation_at(e);
        let current = idle_at(e, 1, 0, 0, 0);
        e.mem.set_u32(current + 0x14, 0x14);
        e.mem.set_u32(animation + 0x124, current);
        let sequence = block(e, 0x48, &[]);
        e.mem.set_u32(sequence + 0x44, 2);
        let name = text(e, "just started");
        let holder = block(e, 4, &[name]);
        e.mem.set_u32(sequence + 8, holder);
        e.mem.set_u32(IDLE_SEQUENCE_ANSWER, sequence);
        e.mem.set_u32(animation + 0xe4, sequence);
        vec![animation, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_free_blends_the_current_idle_out() {
    Diff::new(entry!(
        0x0049_8910,
        special::special_idle_free(Ptr<Animation>, u8, u8)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0]), Input::Of(&[0])])
    .setup(|e, case| {
        world_for(e);
        e.mem.set_f32(SETTING_BLEND_TIME, 2.0);
        e.mem.set_f32(SETTING_MOVEMENT_SCALE, 2.0);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        e.mem.set_u32(animation + 4, actor);
        let current = idle_at(e, 1, 0, 0, 0);
        e.mem.set_u32(current + 0x14, 0x14);
        e.mem.set_u32(animation + 0x124, current);
        let sequence = block(e, 0x48, &[]);
        e.mem.set_u32(sequence + 0x44, 1);
        e.mem.set_u32(IDLE_SEQUENCE_ANSWER, sequence);
        e.mem.set_u32(animation + 0xe4, sequence);
        vec![animation, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_free_frees_the_current_idle_at_once() {
    Diff::new(entry!(
        0x0049_8910,
        special::special_idle_free(Ptr<Animation>, u8, u8)
    ))
    .runtime()
    .family(&PATHING)
    .inputs(&[Input::Of(&[0]), Input::Of(&[1])])
    .setup(|e, case| {
        world_for(e);
        map_vtables(e);
        let animation = animation_at(e);
        e.mem.set_u8(animation + 0xcd, 1);
        let map = map_at(e, &[]);
        e.mem.set_u32(animation + 0xdc, map);
        let idle = idle_at(e, 1, 0, 0, 0);
            e.mem.set_u32(animation + 0x124, idle);
        e.mem.set_u32(IDLE_SEQUENCE_ANSWER, 0);
        vec![animation, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_free_blends_the_queued_idle_out_by_its_slot() {
    Diff::new(entry!(
        0x0049_8910,
        special::special_idle_free(Ptr<Animation>, u8, u8)
    ))
    .runtime()
    .inputs(&[Input::Of(&[1]), Input::Of(&[0])])
    .setup(|e, case| {
        world_for(e);
        e.mem.set_f32(SETTING_BLEND_TIME, 2.0);
        e.mem.set_f32(SETTING_MOVEMENT_SCALE, 2.0);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        e.mem.set_u32(animation + 4, actor);
        let queued = idle_at(e, 1, 0, 0, 0);
        e.mem.set_u32(queued + 0x14, 0x15);
        e.mem.set_u32(animation + 0x128, queued);
        let sequence = block(e, 0x48, &[]);
        e.mem.set_u32(sequence + 0x44, 1);
        e.mem.set_u32(IDLE_SEQUENCE_ANSWER, sequence);
        e.mem.set_u32(animation + 0xf0, sequence);
        vec![animation, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn sequence_of_answers_the_current_idles_sequence() {
    Diff::new(entry!(
        0x0049_8cf0,
        special::idle_sequence_of(Ptr<Animation>) -> Ptr
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world_for(e);
        let animation = animation_at(e);
        if case.word(0) != 0 {
            let idle = idle_at(e, 1, 0, 0, 0);
            e.mem.set_u32(animation + 0x124, idle);
            let seq = block(e, 0x48, &[]);
            e.mem.set_u32(IDLE_SEQUENCE_ANSWER, seq);
        }
        vec![animation]
    })
    .run()
    .assert_same();
}

#[test]
fn working_answers_whether_an_idle_uses_the_form() {
    Diff::new(entry!(
        0x0049_8d30,
        special::special_idle_working(Ptr<Animation>, Ptr) -> bool
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        world_for(e);
        e.mem.set_u32(VATS_OBJECT + 8, u32::from(case.word(0) == 4) * 4);
        let animation = animation_at(e);
        let form = block(e, 4, &[]);
        let other = block(e, 4, &[]);
        match case.word(0) {
            0 => {
                let idle = idle_at(e, 2, 0, 0, 0);
                e.mem.set_u32(idle + 0x2c, form);
                e.mem.set_u32(animation + 0x124, idle);
            }
            1 => {
                let idle = idle_at(e, 2, 0, 0, 0);
                e.mem.set_u32(idle + 0x2c, other);
                e.mem.set_u32(animation + 0x124, idle);
            }
            2 => {
                let idle = idle_at(e, 1, 0, 0, 0);
                e.mem.set_u32(idle + 0x2c, form);
                e.mem.set_u32(animation + 0x128, idle);
            }
            3 | 4 => {
                let idle = idle_at(e, 1, 0, 0, 0);
                e.mem.set_u32(idle + 0x2c, if case.word(0) == 3 { form } else { other });
                let seq = block(e, 0x48, &[]);
            e.mem.set_u32(IDLE_SEQUENCE_ANSWER, seq);
                e.mem.set_u32(animation + 0x12c, idle);
            }
            _ => {}
        }
        vec![animation, form]
    })
    .run()
    .assert_same();
}

#[test]
fn working_ov2_answers_which_idle_holds_the_sequence() {
    Diff::new(entry!(
        0x0049_8ea0,
        special::special_idle_working_ov2(Ptr<Animation>, Ptr) -> bool
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world_for(e);
        let animation = animation_at(e);
        let sequence = block(e, 0x48, &[]);
        e.mem.set_u32(IDLE_SEQUENCE_ANSWER, sequence);
        match case.word(0) {
            0 => {
                let idle = idle_at(e, 1, 0, 0, 0);
            e.mem.set_u32(animation + 0x124, idle);
            }
            1 => {
                let idle = idle_at(e, 1, 0, 0, 0);
            e.mem.set_u32(animation + 0x12c, idle);
            }
            _ => {}
        }
        vec![animation, sequence]
    })
    .run()
    .assert_same();
}

#[test]
fn working_ov3_answers_whether_an_idle_is_free() {
    Diff::new(entry!(
        0x0049_8f80,
        special::special_idle_working_ov3(Ptr<Animation>) -> bool
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        world_for(e);
        let animation = animation_at(e);
        let sequence = if case.word(0) == 2 || case.word(0) == 3 {
            block(e, 0x48, &[])
        } else {
            0
        };
        e.mem.set_u32(IDLE_SEQUENCE_ANSWER, sequence);
        if sequence != 0 && case.word(0) == 2 {
            e.mem.set_u32(sequence + 0x44, 2);
        }
        match case.word(0) {
            0 => {}
            4 => {
                let idle = idle_at(e, 1, 0, 0, 0);
            e.mem.set_u32(animation + 0x128, idle);
            }
            _ => {
                let idle = idle_at(e, case.word(0), 0, 0, 0);
                e.mem.set_u32(animation + 0x124, idle);
            }
        }
        vec![animation]
    })
    .run()
    .assert_same();
}
