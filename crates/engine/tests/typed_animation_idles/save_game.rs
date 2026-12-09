//! Diff tests for the animation's save game (`engine_typed::animation::save_game`): the size
//! an animation takes in a save, its write into the save game's block (the used group slots
//! with their selector bytes and sequences, the current or queued idle and the flag byte), the
//! read back of all of that, the reset of the whole animation, the two functions `SaveAnimation`
//! wraps it all in and the reader of an arbitrary block of bytes.
//!
//! The save game's writer, reader, skip, block test, record read and byte 80 stand in as in
//! `idle_save`, and so do the sequence's save, load, size and base size. The actor's owner test
//! (slot 0x100) answers yes, its sub-object's check (slot 0x34) answers no, so the saved
//! sequence is never found, and its approval flag (slot 0x22c) answers a cell. The animation
//! under test is built with every group slot unused and a nil manager, so the reset's manager
//! steps return early; a test that needs a used slot or an idle fills them in by hand. The
//! force of a section, the group clear and kill, the manager's deactivate-all, the bip update
//! and the arbitrary-byte consumer stand in, logging their calls.

use super::idle_save;
use super::{
    actor_at, dirty, idle_at, log_call, ret, vtable, Runtime, BYTE_80_ANSWER, CTRL,
    SEQUENCE_SAVE_SIZE_ANSWER, USES_BLOCKS_ANSWER, VT_FN,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{helpers::Animation, save_game};

/// The group clear (`00496080`), the group kill (`00496280`), the force of a section
/// (`004955c0`), the manager's deactivate-all (`0048fef0`), the bip update (`004efe80`) and the
/// arbitrary-byte consumer (`0085f010`): none of them native here.
const ANIMATION_CLEAR_GROUP: u32 = 0x0049_6080;
const ANIMATION_KILL_GROUPS: u32 = 0x0049_6280;
const ANIMATION_FORCE_SECTION: u32 = 0x0049_55c0;
const MANAGER_DEACTIVATE_ALL: u32 = 0x0048_fef0;
const BIP_NODE_UPDATE_BIP_ONLY: u32 = 0x004e_fe80;
const SAVE_GAME_CONSUME: u32 = 0x0085_f010;

/// The cells past the idle save's: the actor's owner test's answer, the sequence the force of a
/// section stores in the slot, and the actor's approval flag.
const OWNER_HAS_PROCESS_ANSWER: u32 = CTRL + 0x80;
const FORCE_SECTION_ANSWER: u32 = CTRL + 0x84;
const FLAG_22C_ANSWER: u32 = CTRL + 0x88;

/// The world for the save game's tests: the idle save's world plus the actor's three answers,
/// the force of a section, the group clear and kill, the manager's deactivate-all, the bip
/// update and the arbitrary-byte consumer.
fn world_for(e: &mut Engine) {
    idle_save::world_for(e);
    e.register(VT_FN + 0x100, |e, a| {
        log_call(e, VT_FN + 0x100, &a);
        ret(e.mem.u32(OWNER_HAS_PROCESS_ANSWER))
    });
    e.register(VT_FN + 0x34, |e, a| {
        log_call(e, VT_FN + 0x34, &a);
        ret(0)
    });
    e.register(VT_FN + 0x22c, |e, a| {
        log_call(e, VT_FN + 0x22c, &a);
        ret(e.mem.u8(FLAG_22C_ANSWER) as u32)
    });
    e.register(ANIMATION_FORCE_SECTION, |e, a| {
        log_call(e, ANIMATION_FORCE_SECTION, &a);
        e.mem
            .set_u32(a[0] + 0xe0 + 4 * a[1], e.mem.u32(FORCE_SECTION_ANSWER));
        ret(0)
    });
    e.register(ANIMATION_CLEAR_GROUP, |e, a| {
        log_call(e, ANIMATION_CLEAR_GROUP, &a);
        ret(0)
    });
    e.register(ANIMATION_KILL_GROUPS, |e, a| {
        log_call(e, ANIMATION_KILL_GROUPS, &a);
        ret(0)
    });
    e.register(MANAGER_DEACTIVATE_ALL, |e, a| {
        log_call(e, MANAGER_DEACTIVATE_ALL, &a);
        ret(0)
    });
    e.register(BIP_NODE_UPDATE_BIP_ONLY, |e, a| {
        log_call(e, BIP_NODE_UPDATE_BIP_ONLY, &a);
        ret(0)
    });
    e.register(SAVE_GAME_CONSUME, |e, a| {
        log_call(e, SAVE_GAME_CONSUME, &a);
        ret(0)
    });
}

/// The animation the save functions work on: every group slot unused (`0xffff`), the idle
/// pointers nil and the manager nil, so the reset's manager steps return early.
fn animation_for(e: &mut Engine) -> u32 {
    let animation = dirty(e, 0x13c);
    for at in (0x4..0x13c).step_by(4) {
        e.mem.set_u32(animation + at, 0);
    }
    for slot in 0..8u32 {
        e.mem.set_u16(animation + 0x4c + 2 * slot, 0xffff);
    }
    animation
}

/// The actor the save functions save for: its owner test answers yes, its sub-object's check
/// answers no (so the saved sequence is never found) and its approval flag answers the cell.
fn actor_for(e: &mut Engine, animation: u32) -> u32 {
    let sub_vt = vtable(e, 0x38);
    let actor = actor_at(e, animation);
    e.mem.set_u32(actor + 0x88, sub_vt);
    e.mem.set_u32(OWNER_HAS_PROCESS_ANSWER, 1);
    actor
}

// ---- The save size ----

/// An animation with every group slot unused and no idle takes 32 bytes in a save at version
/// 0x40 without blocks: 26 base, 4 for the nil idle, then 1 and 1.
#[test]
fn save_size_of_an_empty_animation() {
    Diff::new(entry!(
        0x0049_97f0,
        save_game::fn_004997f0(Ptr<Animation>, Ptr) -> u16
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        idle_save::save_game_at(e);
        e.mem.set_u32(BYTE_80_ANSWER, 0x40);
        let animation = animation_for(e);
        vec![animation, actor_for(e, animation)]
    })
    .run()
    .assert_same();
}

/// A used slot with a sequence, blocks on and a queued idle with a form take 83 bytes at
/// version 0x40: 6 for the block, 26 base, 17 for the slot plus the sequence's 7, 25 for the
/// queued idle, then 1 and 1.
#[test]
fn save_size_of_an_animation_with_a_slot_and_a_queued_idle() {
    Diff::new(entry!(
        0x0049_97f0,
        save_game::fn_004997f0(Ptr<Animation>, Ptr) -> u16
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        idle_save::save_game_at(e);
        e.mem.set_u32(USES_BLOCKS_ANSWER, 1);
        e.mem.set_u32(BYTE_80_ANSWER, 0x40);
        e.mem.set_u32(SEQUENCE_SAVE_SIZE_ANSWER, 7);
        let animation = animation_for(e);
        e.mem.set_u16(animation + 0x4c, 5);
        e.mem.set_u32(animation + 0x5c, 0x1111);
        e.mem.set_u32(animation + 0x7c, 2);
        e.mem.set_u16(animation + 0x9c, 7);
        e.mem.set_u32(animation + 0xac, 3);
        let sequence = dirty(e, 0x78);
        e.mem.set_u32(animation + 0xe0, sequence);
        let form = dirty(e, 0x40);
        e.mem.set_u32(form + 0xc, 0x0002_0123);
        let queued = idle_at(e, 1, 1, 0, 0);
        e.mem.set_u32(queued + 0x2c, form);
        e.mem.set_u32(animation + 0x128, queued);
        vec![animation, actor_for(e, animation)]
    })
    .run()
    .assert_same();
}

// ---- The two globals ----

/// The key the saved sequence asks the palette for is the word at `011c61bc`.
#[test]
fn saved_sequence_key_is_the_word_at_011c61bc() {
    Diff::new(entry!(0x0049_9b70, save_game::fn_00499b70() -> u32))
        .runtime()
        .inputs(&[])
        .setup(|e, _case| {
            world_for(e);
            vec![]
        })
        .run()
        .assert_same();
}

/// The key the saved sequence looks the sequence up with is the word at `011c61c0`.
#[test]
fn saved_sequence_lookup_is_the_word_at_011c61c0() {
    Diff::new(entry!(0x0049_9b80, save_game::fn_00499b80() -> u32))
        .runtime()
        .inputs(&[])
        .setup(|e, _case| {
            world_for(e);
            vec![]
        })
        .run()
        .assert_same();
}

// ---- The save ----

/// An empty animation without blocks writes its fields, a zero mask, the nil idle's form id and
/// the zero flag byte, and nothing else.
#[test]
fn save_game_of_an_empty_animation() {
    Diff::new(entry!(
        0x0049_9b90,
        save_game::animation_save_game(Ptr<Animation>, Ptr)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        idle_save::save_game_at(e);
        e.mem.set_u32(BYTE_80_ANSWER, 0x40);
        let animation = animation_for(e);
        vec![animation, actor_for(e, animation)]
    })
    .run()
    .assert_same();
}

/// In a block with the diagnostics setting on, an animation with a used slot whose sequence the
/// map holds writes the tag, the length, the fields, the mask, the slot's fields and selector,
/// the sequence's save, the current idle's block and the flag byte.
#[test]
fn save_game_of_a_full_animation_in_a_block() {
    Diff::new(entry!(
        0x0049_9b90,
        save_game::animation_save_game(Ptr<Animation>, Ptr)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        idle_save::save_game_at(e);
        e.mem.set_u32(USES_BLOCKS_ANSWER, 1);
        e.mem.set_u32(BYTE_80_ANSWER, 0x40);
        e.mem.set_u32(SEQUENCE_SAVE_SIZE_ANSWER, 7);
        e.mem.set_u8(idle_save::DIAGNOSTICS_BYTE, 1);
        e.mem.set_u32(idle_save::ENTRY_INDEX_ANSWER, 3);
        let animation = animation_for(e);
        e.mem.set_u16(animation + 0x4c, 5);
        e.mem.set_u32(animation + 0x5c, 0x1111);
        e.mem.set_u32(animation + 0x7c, 2);
        e.mem.set_u16(animation + 0x9c, 7);
        e.mem.set_u32(animation + 0xac, 3);
        let sequence = dirty(e, 0x78);
        e.mem.set_u32(animation + 0xe0, sequence);
        let entry = idle_save::entry_at(e);
        let map = idle_save::map_at(e, 5, entry);
        e.mem.set_u32(animation + 0xdc, map);
        let form = dirty(e, 0x40);
        e.mem.set_u32(form + 0xc, 0x0002_0123);
        let idle = idle_at(e, 1, 1, 0, 0);
        e.mem.set_u32(idle + 0x2c, form);
        e.mem.set_u32(animation + 0x124, idle);
        vec![animation, actor_for(e, animation)]
    })
    .run()
    .assert_same();
}

// ---- The load ----

/// In a block at version 0x40, an animation whose mask is empty reads the tag and length, the
/// fields, the mask, two nil idles, `cSkipNextBlend` and the zero flag byte, and ends exactly
/// at the block's end.
#[test]
fn load_game_of_a_block() {
    Diff::new(entry!(
        0x0049_a1c0,
        save_game::fn_0049a1c0(Ptr<Animation>, Ptr)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        idle_save::save_game_at(e);
        e.mem.set_u32(USES_BLOCKS_ANSWER, 1);
        e.mem.set_u32(BYTE_80_ANSWER, 0x40);
        idle_save::reads(
            e,
            &[
                0x424c_4f4b,
                50,
                0x1111,
                0x2222,
                0x3333,
                0x4444,
                0x5555,
                0,
                0x424c_4f4b,
                6,
                0,
                0x424c_4f4b,
                6,
                0,
                0,
                0,
            ],
        );
        let animation = animation_for(e);
        vec![animation, actor_for(e, animation)]
    })
    .run()
    .assert_same();
}

/// Without blocks at version 0, a used slot whose selector is 0 comes back: the force of a
/// section stores the sequence the cell carries and it is loaded; both idles read unknown form
/// ids, the flag byte stays unread so the saved sequence is looked for and not found.
#[test]
fn load_game_of_a_slot_that_comes_back() {
    Diff::new(entry!(
        0x0049_a1c0,
        save_game::fn_0049a1c0(Ptr<Animation>, Ptr)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        idle_save::save_game_at(e);
        let sequence = dirty(e, 0x78);
        e.mem.set_u32(FORCE_SECTION_ANSWER, sequence);
        idle_save::reads(
            e,
            &[
                0x1111, 0x2222, 0x3333, 0x4444, 0x5555, 1, 5, 0x2222, 1, 9, 2, 0, 0, 0,
            ],
        );
        let animation = animation_for(e);
        vec![animation, actor_for(e, animation)]
    })
    .run()
    .assert_same();
}

// ---- The reset ----

/// The reset of an animation with no manager and no idles clears the groups, empties the two
/// idle fields and slot 7, and returns from the three cleanup steps at once (the manager is
/// nil and the animation root nil).
#[test]
fn reset_of_an_animation_clears_the_idles() {
    Diff::new(entry!(
        0x0049_a920,
        save_game::fn_0049a920(Ptr<Animation>, u32)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        idle_save::save_game_at(e);
        let animation = animation_for(e);
        vec![animation, 0]
    })
    .run()
    .assert_same();
}

// ---- The SaveAnimation pair ----

/// `SaveAnimation`'s size is 2 with a null animation and 2 plus the animation's save size with
/// one, when the actor's approval flag answers no.
#[test]
fn save_animation_size_for_an_actor() {
    Diff::new(entry!(
        0x0049_aa20,
        save_game::fn_0049aa20(Ptr, Ptr<Animation>) -> u16
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world_for(e);
        idle_save::save_game_at(e);
        e.mem.set_u32(BYTE_80_ANSWER, 0x40);
        let animation = match case.word(0) {
            0 => 0,
            _ => animation_for(e),
        };
        vec![actor_for(e, animation), animation]
    })
    .run()
    .assert_same();
}

/// `SaveAnimation` writes the 16-bit length and, when the actor's approval flag answers no, the
/// animation after it; with the flag answering yes only the zero length is written.
#[test]
fn save_animation_writes_the_length_then_the_animation() {
    Diff::new(entry!(
        0x0049_aa80,
        save_game::animation_save_animation(Ptr, Ptr<Animation>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world_for(e);
        idle_save::save_game_at(e);
        e.mem.set_u32(BYTE_80_ANSWER, 0x40);
        e.mem.set_u8(FLAG_22C_ANSWER, case.word(0) as u8);
        let animation = animation_for(e);
        vec![actor_for(e, animation), animation]
    })
    .run()
    .assert_same();
}

/// The reader of an arbitrary block reads a 16-bit length and, when it is not 0, has the save
/// game consume that many bytes into the destination.
#[test]
fn load_of_a_length_consumes_the_bytes() {
    Diff::new(entry!(0x0049_ab00, save_game::fn_0049ab00(Ptr, u32)))
        .runtime()
        .inputs(&[Input::Of(&[0, 0x20])])
        .setup(|e, case| {
            world_for(e);
            idle_save::save_game_at(e);
            idle_save::reads(e, &[case.word(0)]);
            let destination = dirty(e, 0x20);
            vec![destination, 0]
        })
        .run()
        .assert_same();
}
