//! `Actor`'s older save and load of the save/load game (part 4 of the actor unit, `fallout/ai`,
//! the functions from `008a8f60` to `008aaee0`), each as its translation in `engine-fallout-ai`
//! does it.
//!
//! - The followers' running procedure reset (`008a8f60`), the save size (`008a9020`), the save
//!   (`008a9380`) and the load (`008a9940`) of the actor's block in the save/load game's buffer
//!   (the one `TESSaveLoadGame` writes and reads itself; `Actor::SaveGame` and its load to a
//!   `BGSSaveGameBuffer` are the next part's), the revert (`008aa210`), the init load and finish
//!   init load (`008aa4c0`, `008aa9a0`), the test of whether the actor keeps its state across the
//!   load (`008aad40`) and the change flag step after a load buffer (`008aaee0`).
//! - The fields read here (PC offsets, checked against the code): the extra data list (+0x44; its
//!   followers extra the list at +0xc), the process (+0x68), the forms at +0x70, +0xc0 and +0x148,
//!   the effect holder (+0x88), the object at +0x8c, the list +0x94 holds (its slot 8), the life
//!   state (+0x108, `004f8960`), the modifier list (+0xd0), the two saved lists (+0xf4: a spell
//!   and a word per entry; +0xfc: a word and an actor) and the bytes and words the format saves.
//! - The save/load game's version, buffer position, record being loaded and the save log
//!   setting's byte are read in place (`008df040`, `00825c00`, `004fd3c0`, `00408d60`; `00862110`
//!   is the version from 0x1f to 0x59), as are the extra data list's address (`005d43c0`) and the
//!   load buffer's change flags (`00428110`, `004280f0`); the size, save and load reports are
//!   [`base_process`]'s and [`middle_low_process`]'s, with this unit's source file and lines.
//!
//! **Native.** The leaves, the AI family's actor animation, face fade, face animation data and
//! refresh after a life-state change, and the other families' typed
//! functions (the followers extra, the package type and current package, the life state, the forms'
//! save and load words and lookup, the base form and its starts-dead test, the player's animation
//! and third-person test, the cell's loaded test, the parent cell, the 3D, the allocator and its
//! free) are typed calls; `__RTDynamicCast` and every other callee are called by address, as the
//! exe calls them, and every slot through the slot. The C++ exception frames of the init loads are
//! not kept: their only handler frees a block whose constructor throws, which no translation does.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! The only floats are moved, not computed: the process's slot 0x5b4 answer stored as a float
//! (`FSTP dword`) and compared with the exe's 0.0, and the position's two floats and that answer
//! passed on as `FLD dword` and `FSTP dword` leave them (a signalling NaN quieted).

use super::base_process::{
    self, buffer_position, current_version, low_half, runtime_cast, save_load_game,
    save_log_enabled, use_save_game_blocks,
};
use super::middle_low_process::{bad_header, check_block_end, report_part};
use super::{actor_alert, actor_frame, actor_life_state, actor_magic, mobile_object, FAMILY};
use crate::{ai_queries, crt, dispatch, draw, draw_f, extra_data, forms, game_update};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The player character, a global.
const PLAYER: u32 = 0x011d_ea3c;
/// The data handler, a global (the cell lookup's and the load lock's `this`).
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The exe's 0.0 (a double).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The actor unit's source file the reports name, and the lines of the save size, the save, the
/// load's block header and the load's block end.
const SOURCE_FILE: u32 = 0x0108_4918;
const SAVE_SIZE_LINE: u32 = 0x4c64;
const SAVE_GAME_LINE: u32 = 0x4d09;
const LOAD_HEADER_LINE: u32 = 0x4d48;
const LOAD_END_LINE: u32 = 0x4dff;

/// The actor's fields.
const EXTRA_LIST: u32 = 0x44;
const PROCESS: u32 = 0x68;
const EFFECT_HOLDER: u32 = 0x88;
const HELD_OBJECT: u32 = 0x8c;
const LIFE_STATE: u32 = 0x108;
const MODIFIERS: u32 = 0xd0;
const FORM_LIST: u32 = 0xf4;
const WORD_LIST: u32 = 0xfc;
const RESTORE_BYTE: u32 = 0x118;
/// The followers extra's list.
const FOLLOWER_LIST: u32 = 0xc;
/// The load buffer's change flags (unaligned) and the flag the change step clears.
const CHANGE_FLAGS: u32 = 0x17;
const ANIMATION_CHANGED: u32 = 0x1000_0000;

/// The save flags this format tests: the life state, the word list and the modifiers.
const SAVES_LIFE_STATE: u32 = 0x400;
const SAVES_WORD_LIST: u32 = 0x8_0000;
const SAVES_MODIFIERS: u32 = 0x80_0000;
/// The load flags the default worn items are set up for.
const WORN_ITEMS: u32 = 0x20;
/// Form types of an NPC and of a creature base form.
const NPC_TYPE: i32 = 0x2a;
const CREATURE_TYPE: i32 = 0x2b;

/// The fields saved and loaded first, in the format's order, and the one saved with them that a
/// load reads only from version 0x25.
const FIRST_FIELDS: [(u32, u32); 3] = [(0x114, 4), (0x124, 1), (0x125, 1)];
const VERSION_25_FIELD: (u32, u32) = (0xbc, 1);
/// The fields of versions 0x65, 0x71, 0x73 and 0x7b.
const VERSION_65_FIELDS: [(u32, u32); 1] = [(0xc8, 4)];
const VERSION_71_FIELDS: [(u32, u32); 4] = [(0x126, 1), (0x14c, 1), (0x158, 4), (0x74, 4)];
const VERSION_73_FIELDS: [(u32, u32); 1] = [(0x174, 1)];
const VERSION_7B_FIELDS: [(u32, u32); 1] = [(0x118, 1)];

/// `MobileObject`'s parts: the save size, save, load, revert, init load and finish init load.
/// `MobileObject`'s process level for a new process (a fix may override it).
const MOBILE_PROCESS_LEVEL: u32 = 0x0093_34b0;
/// `ModifierList`'s save size, save, load and revert.
const MODIFIER_SAVE_SIZE: u32 = 0x0093_7ab0;
const MODIFIER_SAVE_GAME: u32 = 0x0093_78d0;
const MODIFIER_LOAD_GAME: u32 = 0x0093_79c0;
const MODIFIER_REVERT: u32 = 0x0093_7b30;
/// The save/load game's form id writer and reader.
const SAVE_FORM_ID: u32 = 0x0085_7a10;
const LOAD_FORM_ID: u32 = 0x0085_7aa0;
/// The form list's count, its add, its head's removal and the removal after a node.
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const LIST_REMOVE_AFTER: u32 = 0x0090_5330;
/// A form's type (`thiscall`, an int).
const FORM_TYPE: u32 = 0x0040_1170;
/// The package flag test (0x200000) that clears the worn items' second flag, and the NPC's and
/// creature's default worn items (the NPC's an extender may patch).
const PACKAGE_FLAG_200000: u32 = 0x0044_1b00;
const NPC_WORN_ITEMS: u32 = 0x0060_47c0;
const CREATURE_WORN_ITEMS: u32 = 0x005f_9e00;
/// The life state's resets: the dead actor's and the ragdoll's.
const RESET_LIFE: u32 = 0x008a_1800;
const RESTORE_RAGDOLL: u32 = 0x0057_7330;
/// The data handler's load lock.
const LOAD_LOCK: u32 = 0x0055_0890;
/// The save/load game's test the revert's clean-ups run under: its revert state is 0.
const REVERT_STATE_CLEAR: u32 = 0x0055_f5b0;
/// The animation's node chain: the controller, its sink, the key and the node handed to the
/// clean-up.
const ANIMATION_CONTROLLER: u32 = 0x0049_6940;
const CONTROLLER_SINK: u32 = 0x0053_7bd0;
const NODE_KEY: u32 = 0x0049_9b70;
const NODE_RELEASE: u32 = 0x004d_ef90;
/// The held object's scalar deleting destructor.
const HELD_DESTRUCTOR: u32 = 0x0080_fcc0;
/// The init load's cell search: whether it is in a world, its world space, the float to int, the
/// cell at a grid point and the cell's reference add.
const IN_WORLD: u32 = 0x0056_53d0;
const WORLD_SPACE: u32 = 0x0057_5d70;
const FLOAT_TO_INT: u32 = 0x0040_6d90;
const CELL_AT: u32 = 0x0046_1c20;
const CELL_ADD_REFERENCE: u32 = 0x0054_8230;
/// The new process's constructor and its size.
const NEW_PROCESS: u32 = 0x0090_6dc0;
const NEW_PROCESS_SIZE: u32 = 0xb4;
/// The finish init load's effect: its item, its model path's length, the clone, the parent world
/// space (`TESWorldSpace::GetParentWorldSimple`), the byte at `011dea2a` that holds the light back
/// and the light.
const EFFECT_ITEM: u32 = 0x0040_a300;
const MODEL_PATH_LENGTH: u32 = 0x0048_cee0;
const CLONE_3D: u32 = 0x0081_e440;
const PARENT_WORLD: u32 = 0x004f_d380;
const NO_LIGHT: u32 = 0x0052_5420;
const NEW_LIGHT: u32 = 0x0081_bf80;
const NEW_LIGHT_SIZE: u32 = 0x1c;
const SET_LIGHT: u32 = 0x006e_cd40;
/// The finish init load's life state 3 test, animation group test and animation reset.
const LIFE_STATE_3: u32 = 0x0043_7bd0;
const GROUP_LOADED: u32 = 0x0049_4710;
const RESET_ANIMATION: u32 = 0x0056_59f0;
/// A reanimate effect's word +0x4c (`0068a810`), and the type descriptors of the cast to that
/// effect from an active effect.
const REANIMATE_WORD: u32 = 0x0068_a810;
const TYPE_ACTIVE_EFFECT: u32 = 0x011a_0d1c;
const TYPE_REANIMATE_EFFECT: u32 = 0x011a_146c;
/// The reference's change step after a load buffer, and the change flag clear.
const REFERENCE_BUFFER_STEP: u32 = 0x0056_2140;
const CLEAR_CHANGE_FLAGS: u32 = 0x0056_21f0;
/// The type descriptors the forms are cast from (`TESForm`) and to (`TESActorBase`, `SpellItem`,
/// `MobileObject`; `Actor` is [`base_process::TYPE_ACTOR`]).
const TYPE_FORM: u32 = 0x0118_3028;
const TYPE_ACTOR_BASE: u32 = 0x0118_46e8;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
const TYPE_MOBILE_OBJECT: u32 = 0x0118_4920;

/// The extra data list's followers extra (`00422700`), or 0.
fn followers(e: &mut Engine, this: Ptr) -> u32 {
    let list = this.addr().wrapping_add(EXTRA_LIST);
    typed_call!(
        dispatch::FAMILY,
        0x0042_2700,
        dispatch::extra::followers(e, Ptr::new(list))
    )
    .addr()
}

/// The actor's process through `008d8520`.
fn process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// The actor's life state (`004f8960`).
fn life_state(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x004f_8960,
        dispatch::refs::word_108(e, this)
    )
}

/// Whether a list node is the end (`008256d0`: both its words zero).
fn list_end(e: &mut Engine, node: u32) -> bool {
    node == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

/// A list node's item (`006815c0` gives the node itself, its first word the item).
fn list_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

/// The node after a list node (`00726070`).
fn list_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// A form's id (`0084e3a0`).
fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

/// A form's id, or 0 without a form.
fn form_id_or_0(e: &mut Engine, form: u32) -> u32 {
    if form == 0 {
        0
    } else {
        form_id(e, form)
    }
}

/// `TESForm::SaveGameDataOLD` (`00484ce0`): `size` bytes at `at`.
fn save_data(e: &mut Engine, this: Ptr, at: u32, size: u32) {
    typed_call!(
        forms::FAMILY,
        0x0048_4ce0,
        forms::tesform::save_game_data_old(e, this.addr(), at, size)
    );
}

/// `TESForm::LoadGameDataOLD` (`00484d00`): `size` bytes to `at`.
fn load_data(e: &mut Engine, this: Ptr, at: u32, size: u32) {
    typed_call!(
        forms::FAMILY,
        0x0048_4d00,
        forms::tesform::load_game_data_old(e, this.addr(), at, size)
    );
}

/// `TESForm::SaveNumericID` (`00484d20`): the word at `at`.
fn save_numeric_id(e: &mut Engine, this: Ptr, at: u32) {
    typed_call!(
        forms::FAMILY,
        0x0048_4d20,
        forms::tesform::save_numeric_id(e, this.addr(), at, 4)
    );
}

/// `TESForm::LoadNumericID` (`00484d40`): the word to `at`.
fn load_numeric_id(e: &mut Engine, this: Ptr, at: u32) {
    typed_call!(
        forms::FAMILY,
        0x0048_4d40,
        forms::tesform::load_numeric_id(e, this.addr(), at, 4)
    );
}

/// The actor's fields `fields` saved, each at its offset.
fn save_fields(e: &mut Engine, this: Ptr, fields: &[(u32, u32)]) {
    for &(offset, size) in fields {
        save_data(e, this, this.addr().wrapping_add(offset), size);
    }
}

/// The actor's fields `fields` loaded, each to its offset.
fn load_fields(e: &mut Engine, this: Ptr, fields: &[(u32, u32)]) {
    for &(offset, size) in fields {
        load_data(e, this, this.addr().wrapping_add(offset), size);
    }
}

/// The form with the id (`004839c0`), cast from a form to `to`.
fn form_cast(e: &mut Engine, id: u32, to: u32) -> u32 {
    let form = typed_call!(
        forms::FAMILY,
        0x0048_39c0,
        forms::tesform::form_by_id(e, id)
    );
    runtime_cast(e, form, TYPE_FORM, to)
}

/// The player's animation (`00950a60`): its first-person one with `first_person`.
fn player_animation(e: &mut Engine, first_person: u8) -> u32 {
    let player = e.mem.u32(PLAYER);
    typed_call!(
        game_update::FAMILY,
        0x0095_0a60,
        game_update::player_steps::animation(e, player, first_person)
    )
}

/// The actor's animation (`008b70d0`).
fn actor_animation(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(FAMILY, 0x008b_70d0, actor_frame::actor_animation(e, this))
}

/// The animation's node: its controller's (`00496940`) sink (`00537bd0`) asked for the key
/// (`00499b70`) through its slot 0x8c, and that object's slot 0xc; the object and the node (0
/// without the object).
fn animation_node(e: &mut Engine, animation: u32) -> (u32, u32) {
    let controller = e.call(ANIMATION_CONTROLLER, &args![animation]).u32();
    let sink = e.call(CONTROLLER_SINK, &args![controller]).u32();
    let key = e.call(NODE_KEY, &[]).u32();
    let object = e.vcall(sink, 0x8c, &args![key]).u32();
    if object == 0 {
        (0, 0)
    } else {
        (object, e.vcall(object, 0xc, &[]).u32())
    }
}

/// The animation's node handed to the clean-up (`004def90`), when the animation has a controller
/// and the node is there.
fn release_animation_node(e: &mut Engine, animation: u32) {
    if animation == 0 || e.call(ANIMATION_CONTROLLER, &args![animation]).u32() == 0 {
        return;
    }
    let (_, node) = animation_node(e, animation);
    if node != 0 {
        e.call(NODE_RELEASE, &args![node]);
    }
}

/// Whether a life state is one a load keeps (1, 2 or 6).
fn kept_state(state: u32) -> bool {
    state == 2 || state == 1 || state == 6
}

// Typed from 008a8f60
/// The actor's followers (the list of its followers extra, `00422700`), up to the first node
/// without a follower: a follower with a process whose current package (the process's slot 0x27c)
/// has type 7 (`0041ca90`) has its process's slot 0x284 called with 0.
pub fn reset_followers_procedure(e: &mut Engine, this: Ptr) {
    let extra = followers(e, this);
    if extra == 0 {
        return;
    }
    let mut node = e.mem.u32(extra.wrapping_add(FOLLOWER_LIST));
    while node != 0 {
        if list_item(e, node) == 0 {
            return;
        }
        let follower = list_item(e, node);
        if process(e, follower) != 0 {
            let process_now = process(e, follower);
            let package = e.vcall(process_now, 0x27c, &[]).u32();
            if package != 0
                && typed_call!(
                    ai_queries::FAMILY,
                    0x0041_ca90,
                    ai_queries::queries::package_type(e, package)
                ) == 7
            {
                let process_now = process(e, follower);
                e.vcall(process_now, 0x284, &args![0u32]);
            }
        }
        node = list_next(e, node);
    }
}

// Typed from 008a9020
/// The bytes [`save_game_old`] writes for the actor (it reports itself as `GetSaveSize()`):
/// `MobileObject`'s (`00931ff0`), the block header with save game blocks, three bytes and a word,
/// the life state byte with its flag, the word list's count and 8 per entry with a form with its
/// flag, the form list's count and 8 per entry (`005ae380`), and by version the forms, the
/// modifiers with their flag (`00937ab0`), and the later bytes and words: a 16-bit size, wrapping.
/// With the save log setting on, this part's size is reported (line 0x4c64).
pub fn save_size_old(e: &mut Engine, this: Ptr, flags: u32) -> u16 {
    let base = typed_call!(
        FAMILY,
        0x0093_1ff0,
        mobile_object::save_size(e, this, Ptr::new(flags))
    );
    let mut size = base;
    if use_save_game_blocks(e) {
        size = size.wrapping_add(6);
    }
    size = size.wrapping_add(7);
    if flags & SAVES_LIFE_STATE != 0 {
        size = size.wrapping_add(1);
    }
    if flags & SAVES_WORD_LIST != 0 {
        size = size.wrapping_add(2);
        let mut node = this.addr().wrapping_add(WORD_LIST);
        while !list_end(e, node) {
            let item = list_item(e, node);
            if e.mem.u32(item.wrapping_add(4)) != 0 {
                size = size.wrapping_add(8);
            }
            node = list_next(e, node);
        }
    }
    size = size.wrapping_add(2);
    let count = e
        .call(LIST_COUNT, &args![this.addr().wrapping_add(FORM_LIST)])
        .u32();
    size = low_half(u32::from(size).wrapping_add(count.wrapping_mul(8)));
    if current_version(e) >= 0x32 {
        size = size.wrapping_add(4);
    }
    if current_version(e) >= 0x3c {
        size = size.wrapping_add(4);
    }
    if current_version(e) >= 0x44 && flags & SAVES_MODIFIERS != 0 {
        let modifiers = e
            .call(
                MODIFIER_SAVE_SIZE,
                &args![this.addr().wrapping_add(MODIFIERS)],
            )
            .u16();
        size = size.wrapping_add(modifiers);
    }
    for (version, bytes) in [
        (0x45, 5),
        (0x61, 4),
        (0x65, 4),
        (0x71, 10),
        (0x73, 1),
        (0x7b, 1),
    ] {
        if current_version(e) >= version {
            size = size.wrapping_add(bytes);
        }
    }
    if save_log_enabled(e) {
        let part = u32::from(size).wrapping_sub(u32::from(base));
        report_part(
            e,
            part,
            (
                base_process::SAVE_SIZE_FORM_FORMAT,
                base_process::SAVE_SIZE_FORMAT,
            ),
            SAVE_SIZE_LINE,
            SOURCE_FILE,
        );
    }
    size
}

// Typed from 008a9380
/// The actor's older save to the save/load game (its sibling `Actor::SaveGame` is `008aaf40`):
/// `MobileObject::SaveGame` (`00932070`); with save game blocks the block tag and a 16-bit zero
/// length placeholder; the first fields; the life state byte with its flag; the word list with its
/// flag (a 16-bit count placeholder, then each entry with a form: the form's id and the entry's
/// word) and the form list (a count placeholder, then each entry's form id, 0 without one, and its
/// word), each count stored at its placeholder; and by version the two forms' ids, the modifiers
/// with their flag (`009378d0`), a byte and a zero form id, the form at +0x70's id and the later
/// fields. With the save log setting on, the bytes written are reported (line 0x4d09); with
/// blocks, the block's length is stored at its placeholder, after a warning when it is past
/// 0xffff.
pub fn save_game_old(e: &mut Engine, this: Ptr, flags: u32) {
    typed_call!(
        FAMILY,
        0x0093_2070,
        mobile_object::save_game(e, this, Ptr::new(flags))
    );
    e.with_stack(0x40, |e, locals| {
        let tag_at = locals.addr();
        let length_at = tag_at.wrapping_add(4);
        let state_at = tag_at.wrapping_add(8);
        let first_count_at = tag_at.wrapping_add(0xc);
        let id_at = tag_at.wrapping_add(0x10);
        let second_count_at = tag_at.wrapping_add(0x14);
        let mut placeholder = 0u32;
        let start = buffer_position(e);
        if use_save_game_blocks(e) {
            e.mem.set_u32(tag_at, base_process::BLOCK_TAG);
            let save_load = save_load_game(e);
            e.call(base_process::WRITE_BYTES, &args![save_load, tag_at, 4u32]);
            placeholder = buffer_position(e);
            let save_load = save_load_game(e);
            e.call(
                base_process::WRITE_BYTES,
                &args![save_load, length_at, 2u32],
            );
        }
        save_fields(e, this, &FIRST_FIELDS);
        save_fields(e, this, &[VERSION_25_FIELD]);
        if flags & SAVES_LIFE_STATE != 0 {
            let state = life_state(e, this);
            e.mem.set_u8(state_at, crt::low_byte(state));
            save_data(e, this, state_at, 1);
        }
        if flags & SAVES_WORD_LIST != 0 {
            e.mem.set_u16(first_count_at, 0);
            let count_at = buffer_position(e);
            let save_load = save_load_game(e);
            e.call(
                base_process::WRITE_BYTES,
                &args![save_load, first_count_at, 2u32],
            );
            let mut node = this.addr().wrapping_add(WORD_LIST);
            while !list_end(e, node) {
                let item = list_item(e, node);
                let form = e.mem.u32(item.wrapping_add(4));
                if form != 0 {
                    let id = form_id(e, form);
                    e.mem.set_u32(id_at, id);
                    save_numeric_id(e, this, id_at);
                    save_data(e, this, item, 4);
                    let counted = e.mem.u16(first_count_at);
                    e.mem.set_u16(first_count_at, counted.wrapping_add(1));
                }
                node = list_next(e, node);
            }
            let counted = e.mem.u16(first_count_at);
            e.mem.set_u16(count_at, counted);
        }
        e.mem.set_u16(second_count_at, 0);
        let count_at = buffer_position(e);
        let save_load = save_load_game(e);
        e.call(
            base_process::WRITE_BYTES,
            &args![save_load, second_count_at, 2u32],
        );
        let mut node = this.addr().wrapping_add(FORM_LIST);
        while !list_end(e, node) {
            let entry = list_item(e, node);
            let form = e.mem.u32(entry);
            let id = form_id_or_0(e, form);
            e.mem.set_u32(id_at, id);
            save_numeric_id(e, this, id_at);
            save_data(e, this, entry.wrapping_add(4), 4);
            let counted = e.mem.u16(second_count_at);
            e.mem.set_u16(second_count_at, counted.wrapping_add(1));
            node = list_next(e, node);
        }
        let counted = e.mem.u16(second_count_at);
        e.mem.set_u16(count_at, counted);
        for (version, offset) in [(0x32, 0xc0), (0x3c, 0x148)] {
            if current_version(e) >= version {
                let form = e.mem.u32(this.addr().wrapping_add(offset));
                let id = form_id_or_0(e, form);
                e.mem.set_u32(id_at, id);
                save_numeric_id(e, this, id_at);
            }
        }
        if current_version(e) >= 0x44 && flags & SAVES_MODIFIERS != 0 {
            e.call(
                MODIFIER_SAVE_GAME,
                &args![this.addr().wrapping_add(MODIFIERS)],
            );
        }
        if current_version(e) >= 0x45 {
            let save_load = save_load_game(e);
            e.call(
                base_process::WRITE_BYTES,
                &args![save_load, this.addr().wrapping_add(0xc4), 1u32],
            );
            e.mem.set_u32(id_at, 0);
            let save_load = save_load_game(e);
            e.call(SAVE_FORM_ID, &args![save_load, id_at, 4u32]);
        }
        if current_version(e) >= 0x61 {
            let form = e.mem.u32(this.addr().wrapping_add(0x70));
            let id = form_id_or_0(e, form);
            e.mem.set_u32(id_at, id);
            let save_load = save_load_game(e);
            e.call(SAVE_FORM_ID, &args![save_load, id_at, 4u32]);
        }
        for (version, fields) in [
            (0x65, &VERSION_65_FIELDS[..]),
            (0x71, &VERSION_71_FIELDS[..]),
            (0x73, &VERSION_73_FIELDS[..]),
            (0x7b, &VERSION_7B_FIELDS[..]),
        ] {
            if current_version(e) >= version {
                save_fields(e, this, fields);
            }
        }
        if save_log_enabled(e) {
            let written = buffer_position(e).wrapping_sub(start);
            report_part(
                e,
                written,
                (
                    base_process::SAVE_GAME_FORM_FORMAT,
                    base_process::SAVE_GAME_FORMAT,
                ),
                SAVE_GAME_LINE,
                SOURCE_FILE,
            );
        }
        if use_save_game_blocks(e) {
            let end = buffer_position(e);
            if end > placeholder.wrapping_add(0xffff) {
                e.call(
                    base_process::SAVELOAD_WARNING,
                    &args![
                        base_process::BLOCK_TOO_LARGE_FORMAT,
                        SOURCE_FILE,
                        SAVE_GAME_LINE
                    ],
                );
            }
            e.mem
                .set_u16(placeholder, low_half(end.wrapping_sub(placeholder)));
        }
    });
}

// Typed from 008a9940
/// The actor's older load from the save/load game, `flags` the load's flags and `extra_flags` the
/// second word `MobileObject::LoadGame` (`009320e0`) is handed. When only `extra_flags` has 0x20,
/// an NPC's or a creature's default worn items are set up (`006047c0`, `005f9e00`; the second
/// flag cleared when the current package passes `00441b00`); when only it has 0x400, the life state
/// is reset (`008a1800`, `008acc80`), or the ragdoll restored (`00577330`) for a base that starts
/// dead. With the life state and its byte kept, `MobileObject`'s load runs under the data handler's
/// load lock (`00550890`). Then, as [`save_game_old`] wrote them: the block header (a warning at
/// line 0x4d48 when its tag is not `KOLB`), the life state and byte put back, the first fields, the
/// field of version 0x25, the life state byte with its flag (a changed state stored, and reset when
/// it leaves 1, 2 or 6 for another), the two lists rebuilt (8-byte entries added with `005ae3d0`;
/// the form list from version 0x14), the forms (the one at +0x148 looked up and cast), the
/// modifiers with their flag (`009379c0`), a byte and a form id, the form at +0x70's id and the
/// later fields. With blocks, a position past the block's end or short of it is warned of (line
/// 0x4dff).
pub fn load_game_old(e: &mut Engine, this: Ptr, flags: u32, extra_flags: u32) {
    if extra_flags & WORN_ITEMS != 0 && flags & WORN_ITEMS == 0 {
        set_up_worn_items(e, this);
    }
    if flags & SAVES_LIFE_STATE == 0 && extra_flags & SAVES_LIFE_STATE != 0 {
        let base = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, this.addr())
        );
        if typed_call!(
            forms::FAMILY,
            0x005f_0f50,
            forms::actor_base::starts_dead(e, base)
        ) {
            e.call(RESTORE_RAGDOLL, &args![this, 0u32]);
        } else {
            e.call(RESET_LIFE, &args![this, 0u32]);
            e.mem.set_u8(this.addr().wrapping_add(RESTORE_BYTE), 0);
            typed_call!(
                FAMILY,
                0x008a_cc80,
                actor_life_state::refresh_after_life_state(e, this)
            );
        }
    }
    let saved_state = life_state(e, this);
    let saved_byte = e.mem.u8(this.addr().wrapping_add(RESTORE_BYTE));
    let handler = e.mem.u32(DATA_HANDLER);
    e.call(LOAD_LOCK, &args![handler, 1u32]);
    typed_call!(
        FAMILY,
        0x0093_20e0,
        mobile_object::load_game(e, this, Ptr::new(flags), Ptr::new(extra_flags))
    );
    let handler = e.mem.u32(DATA_HANDLER);
    e.call(LOAD_LOCK, &args![handler, 0u32]);
    e.with_stack(0x40, |e, locals| {
        let tag_at = locals.addr();
        let length_at = tag_at.wrapping_add(4);
        let state_at = tag_at.wrapping_add(8);
        let count_at = tag_at.wrapping_add(0xc);
        let id_at = tag_at.wrapping_add(0x10);
        let entry_at = tag_at.wrapping_add(0x14);
        e.mem.set_u16(length_at, 0);
        let mut block_start = 0u32;
        if use_save_game_blocks(e) {
            let save_load = save_load_game(e);
            e.call(base_process::READ_BYTES, &args![save_load, tag_at, 4u32]);
            if e.mem.u32(tag_at) != base_process::BLOCK_TAG {
                bad_header(e, SOURCE_FILE, LOAD_HEADER_LINE);
            }
            block_start = buffer_position(e);
            let save_load = save_load_game(e);
            e.call(base_process::READ_BYTES, &args![save_load, length_at, 2u32]);
        }
        e.mem
            .set_u32(this.addr().wrapping_add(LIFE_STATE), saved_state);
        e.mem
            .set_u8(this.addr().wrapping_add(RESTORE_BYTE), saved_byte);
        load_fields(e, this, &FIRST_FIELDS);
        if current_version(e) >= 0x25 {
            load_fields(e, this, &[VERSION_25_FIELD]);
        }
        if flags & SAVES_LIFE_STATE != 0 {
            load_data(e, this, state_at, 1);
            let loaded = u32::from(e.mem.u8(state_at));
            if life_state(e, this) != loaded {
                e.mem.set_u32(this.addr().wrapping_add(LIFE_STATE), loaded);
                if !kept_state(loaded) && kept_state(saved_state) {
                    typed_call!(
                        FAMILY,
                        0x008a_cc80,
                        actor_life_state::refresh_after_life_state(e, this)
                    );
                    e.mem.set_u8(this.addr().wrapping_add(RESTORE_BYTE), 0);
                }
            }
        }
        if flags & SAVES_WORD_LIST != 0 {
            let save_load = save_load_game(e);
            e.call(base_process::READ_BYTES, &args![save_load, count_at, 2u32]);
            let mut index = 0u32;
            while index < u32::from(e.mem.u16(count_at)) {
                let entry = load_entry(e, this, entry_at, id_at);
                let id = e.mem.u32(id_at);
                e.mem.set_u32(entry.wrapping_add(4), id);
                load_data(e, this, entry, 4);
                e.call(
                    LIST_ADD,
                    &args![this.addr().wrapping_add(WORD_LIST), entry_at],
                );
                index += 1;
            }
        }
        if current_version(e) >= 0x14 {
            let save_load = save_load_game(e);
            e.call(base_process::READ_BYTES, &args![save_load, count_at, 2u32]);
            let mut index = 0u32;
            while index < u32::from(e.mem.u16(count_at)) {
                let entry = load_entry(e, this, entry_at, id_at);
                let id = e.mem.u32(id_at);
                e.mem.set_u32(entry, id);
                load_data(e, this, entry.wrapping_add(4), 4);
                e.call(
                    LIST_ADD,
                    &args![this.addr().wrapping_add(FORM_LIST), entry_at],
                );
                index += 1;
            }
        }
        if current_version(e) >= 0x32 {
            load_numeric_id(e, this, id_at);
            let id = e.mem.u32(id_at);
            e.mem.set_u32(this.addr().wrapping_add(0xc0), id);
        }
        if current_version(e) >= 0x3c {
            load_numeric_id(e, this, id_at);
            let id = e.mem.u32(id_at);
            let form = if id == 0 {
                0
            } else {
                form_cast(e, id, TYPE_ACTOR_BASE)
            };
            e.mem.set_u32(this.addr().wrapping_add(0x148), form);
        }
        if current_version(e) >= 0x44 && flags & SAVES_MODIFIERS != 0 {
            e.call(
                MODIFIER_LOAD_GAME,
                &args![this.addr().wrapping_add(MODIFIERS)],
            );
        }
        if current_version(e) >= 0x45 {
            let save_load = save_load_game(e);
            e.call(
                base_process::READ_BYTES,
                &args![save_load, this.addr().wrapping_add(0xc4), 1u32],
            );
            let save_load = save_load_game(e);
            e.call(LOAD_FORM_ID, &args![save_load, id_at, 4u32]);
        }
        if current_version(e) >= 0x61 {
            let save_load = save_load_game(e);
            e.call(LOAD_FORM_ID, &args![save_load, id_at, 4u32]);
            let id = e.mem.u32(id_at);
            e.mem.set_u32(this.addr().wrapping_add(0x70), id);
        }
        for (version, fields) in [
            (0x65, &VERSION_65_FIELDS[..]),
            (0x71, &VERSION_71_FIELDS[..]),
            (0x73, &VERSION_73_FIELDS[..]),
            (0x7b, &VERSION_7B_FIELDS[..]),
        ] {
            if current_version(e) >= version {
                load_fields(e, this, fields);
            }
        }
        if use_save_game_blocks(e) {
            let expected = u32::from(e.mem.u16(length_at)).wrapping_add(block_start);
            check_block_end(e, expected, SOURCE_FILE, LOAD_END_LINE);
        }
    });
}

/// [`load_game_old`]'s default worn items: an NPC base form's (`006047c0`) or a creature's
/// (`005f9e00`), the second flag cleared when the current package passes `00441b00`.
fn set_up_worn_items(e: &mut Engine, this: Ptr) {
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    let kind = e.call(FORM_TYPE, &args![form]).i32();
    let npc = if kind == NPC_TYPE { form } else { 0 };
    let creature = if kind == CREATURE_TYPE { form } else { 0 };
    let package = typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, this.addr())
    );
    let keeps = u32::from(!(package != 0 && e.call(PACKAGE_FLAG_200000, &args![package]).bool()));
    if npc != 0 {
        e.call(NPC_WORN_ITEMS, &args![npc, this, 1u32, keeps, 0u32, 1u32]);
    } else if creature != 0 {
        e.call(
            CREATURE_WORN_ITEMS,
            &args![creature, this, 1u32, keeps, 1u32],
        );
    }
}

/// A new 8-byte list entry (`00401000`) kept at `entry_at`, then the saved form id read to `id_at`:
/// the entry.
fn load_entry(e: &mut Engine, this: Ptr, entry_at: u32, id_at: u32) -> u32 {
    let entry = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 8)).addr();
    e.mem.set_u32(entry_at, entry);
    load_numeric_id(e, this, id_at);
    e.mem.u32(entry_at)
}

// Typed from 008aa210
/// The actor's revert. When the save/load game's `0055f5b0` holds, the player's first-person and
/// then third-person animation's node (or the actor's animation's) goes to the clean-up and the
/// object at +0x8c is destroyed (`0080fcc0`) and cleared. Then `MobileObject`'s revert
/// (`00932750`), the word list emptied with its flag (each item freed, the head removed with
/// `0063f7b0`), the modifiers reverted with their flag (`00937b30`), and, when `0055f5b0` holds,
/// the alert, face animation and magic resets (`008a5530`, the face data's slot 0xd8, `008c5090`)
/// and the bytes and word the load restores cleared.
pub fn revert_game(e: &mut Engine, this: Ptr, flags: u32) {
    let save_load = save_load_game(e);
    if e.call(REVERT_STATE_CLEAR, &args![save_load]).bool() {
        let animation = if this.addr() == e.mem.u32(PLAYER) {
            let first_person = player_animation(e, 1);
            release_animation_node(e, first_person);
            player_animation(e, 0)
        } else {
            actor_animation(e, this)
        };
        release_animation_node(e, animation);
        let held = e.mem.u32(this.addr().wrapping_add(HELD_OBJECT));
        if held != 0 {
            e.call(HELD_DESTRUCTOR, &args![held, 1u32]);
        }
        e.mem.set_u32(this.addr().wrapping_add(HELD_OBJECT), 0);
    }
    typed_call!(
        FAMILY,
        0x0093_2750,
        mobile_object::reset_from_flags(e, this, flags)
    );
    if flags & SAVES_WORD_LIST != 0 {
        let head = this.addr().wrapping_add(WORD_LIST);
        while !list_end(e, head) {
            let item = list_item(e, head);
            typed_call!(
                draw_f::FAMILY,
                0x0040_1030,
                draw_f::memory::operator_delete(e, Ptr::new(item))
            );
            e.call(LIST_REMOVE_HEAD, &args![head]);
        }
    }
    if flags & SAVES_MODIFIERS != 0 {
        e.call(MODIFIER_REVERT, &args![this.addr().wrapping_add(MODIFIERS)]);
    }
    let save_load = save_load_game(e);
    if e.call(REVERT_STATE_CLEAR, &args![save_load]).bool() {
        typed_call!(FAMILY, 0x008a_5530, actor_alert::face_fade(e, this));
        let face = typed_call!(
            FAMILY,
            0x008a_dcb0,
            actor_life_state::face_animation_data(e, this)
        );
        if face != 0 {
            e.vcall(face, 0xd8, &args![0u32, 1u32]);
        }
        typed_call!(
            FAMILY,
            0x008c_5090,
            actor_magic::delete_cast_powers(e, this)
        );
        let at = this.addr();
        e.mem.set_u8(at.wrapping_add(0xc4), 0);
        e.mem.set_u32(at.wrapping_add(0x11c), 0);
        e.mem.set_u8(at.wrapping_add(0x15c), 1);
        e.mem.set_u8(at.wrapping_add(0x174), 0);
        e.mem.set_u8(at.wrapping_add(0x14c), 0);
        e.mem.set_u8(at.wrapping_add(RESTORE_BYTE), 0);
    }
}

/// [`init_load_game`]'s pass over a list (`list` the head): each entry (kept at `entry_at`) is
/// resolved by `resolves`, and one that does not resolve is removed (the head by `0063f7b0`, any
/// other by `00905330` after the last kept node, which then goes on from that node's next) and
/// freed.
fn drop_unresolved(
    e: &mut Engine,
    list: u32,
    entry_at: u32,
    resolves: fn(&mut Engine, u32) -> bool,
) {
    let mut node = list;
    let mut kept = 0u32;
    while !list_end(e, node) {
        let entry = list_item(e, node);
        e.mem.set_u32(entry_at, entry);
        if resolves(e, entry) {
            kept = node;
            node = list_next(e, node);
            continue;
        }
        if kept == 0 {
            e.call(LIST_REMOVE_HEAD, &args![node]);
        } else {
            e.call(LIST_REMOVE_AFTER, &args![kept, entry_at]);
            node = list_next(e, kept);
        }
        let entry = e.mem.u32(entry_at);
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(entry))
        );
    }
}

/// A word list entry's form (its word +4) looked up as an actor's form, stored back: whether there
/// is one.
fn resolve_word_entry(e: &mut Engine, entry: u32) -> bool {
    let id = e.mem.u32(entry.wrapping_add(4));
    let form = form_cast(e, id, base_process::TYPE_ACTOR);
    e.mem.set_u32(entry.wrapping_add(4), form);
    e.mem.u32(entry.wrapping_add(4)) != 0
}

/// A form list entry's form (its word +0), when it has an id, looked up and stored back: whether
/// there is one.
fn resolve_form_entry(e: &mut Engine, entry: u32) -> bool {
    let id = e.mem.u32(entry);
    if id != 0 {
        let form = form_cast(e, id, TYPE_SPELL_ITEM);
        e.mem.set_u32(entry, form);
    }
    e.mem.u32(entry) != 0
}

/// The form id at `offset` of the actor looked up and cast to `to`, stored back (0 for none).
fn resolve_field(e: &mut Engine, this: Ptr, offset: u32, to: u32) {
    let at = this.addr().wrapping_add(offset);
    let id = e.mem.u32(at);
    let form = if id == 0 { 0 } else { form_cast(e, id, to) };
    e.mem.set_u32(at, form);
}

// Typed from 008aa4c0
/// The actor's init load (`MobileObject::InitLoadGame`, `00932490`, first): the saved form ids
/// become forms again. The word list with its flag and, from version 0x14, the form list lose the
/// entries whose form no longer resolves; the forms at +0xc0 (from 0x32) and +0x70 (from 0x61) are
/// looked up and cast. With a process of a level other than 0, the actor goes back into its parent
/// cell when that is loaded (its slot 0x240), or, without one, in a world space, into the loaded
/// cell of its position's grid (slot 0x240, then the cell's `00548230`). Without a process, and
/// with neither form flag 0x20 nor 0x800, it is given a new one (`00906dc0`) and the slot the
/// process level `009334b0` names (0x240, 0x24c or 0x248).
pub fn init_load_game(e: &mut Engine, this: Ptr, flags: u32, argument: u32) {
    typed_call!(
        FAMILY,
        0x0093_2490,
        mobile_object::init_load_game(e, this, Ptr::new(flags), Ptr::new(argument))
    );
    e.with_stack(0x10, |e, locals| {
        let entry_at = locals.addr();
        if flags & SAVES_WORD_LIST != 0 {
            let list = this.addr().wrapping_add(WORD_LIST);
            drop_unresolved(e, list, entry_at, resolve_word_entry);
        }
        if current_version(e) >= 0x14 {
            let list = this.addr().wrapping_add(FORM_LIST);
            drop_unresolved(e, list, entry_at, resolve_form_entry);
        }
    });
    if current_version(e) >= 0x32 {
        resolve_field(e, this, 0xc0, base_process::TYPE_ACTOR);
    }
    if current_version(e) >= 0x61 {
        resolve_field(e, this, 0x70, TYPE_MOBILE_OBJECT);
    }
    let actor_process = e.mem.u32(this.addr().wrapping_add(PROCESS));
    if actor_process != 0
        && typed_call!(
            leaf::FAMILY,
            0x0045_cd60,
            leaf::word_at_28(e, actor_process)
        ) != 0
    {
        return_to_cell(e, this);
    }
    if process(e, this.addr()) == 0
        && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this))
        && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, this))
    {
        let block = typed_call!(
            crt::FAMILY,
            0x0040_1000,
            crt::crt_a::operator_new(e, NEW_PROCESS_SIZE)
        )
        .addr();
        let new_process = if block == 0 {
            0
        } else {
            e.call(NEW_PROCESS, &args![block]).u32()
        };
        e.mem
            .set_u32(this.addr().wrapping_add(PROCESS), new_process);
        match e.call(MOBILE_PROCESS_LEVEL, &args![this]).u32() {
            0 => {
                e.vcall(this.addr(), 0x240, &[]);
            }
            1 => {
                e.vcall(this.addr(), 0x24c, &[]);
            }
            2 => {
                e.vcall(this.addr(), 0x248, &[]);
            }
            _ => {}
        }
    }
}

/// The parent cell (`008d6f30`).
fn parent_cell(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, this.addr())
    )
}

/// Whether a cell is loaded (`00450ff0`).
fn cell_loaded(e: &mut Engine, cell: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0045_0ff0,
        game_update::cells::cell_is_loaded(e, cell)
    )
}

/// A float of the position as the int `00406d90` gives, shifted to a cell grid coordinate.
fn grid_coordinate(e: &mut Engine, float_at: u32) -> u32 {
    let bits = x87_quiet_bits(e.mem.u32(float_at));
    let whole = e.call(FLOAT_TO_INT, &args![bits]).i32();
    u32::from_ne_bytes((whole >> 12).to_ne_bytes())
}

/// [`init_load_game`]'s return of an actor with a process to its cell.
fn return_to_cell(e: &mut Engine, this: Ptr) {
    if parent_cell(e, this) != 0 {
        let cell = parent_cell(e, this);
        if cell_loaded(e, cell) {
            e.vcall(this.addr(), 0x240, &[]);
        }
        return;
    }
    if !e.call(IN_WORLD, &args![this]).bool() {
        return;
    }
    let world = e.call(WORLD_SPACE, &args![this]).u32();
    if world == 0 {
        return;
    }
    let position = e.vcall(this.addr(), 0x1f4, &[]).u32();
    let x = grid_coordinate(e, position);
    let y = grid_coordinate(e, position.wrapping_add(4));
    let handler = e.mem.u32(DATA_HANDLER);
    let cell = e.call(CELL_AT, &args![handler, x, y, world, 0u32]).u32();
    if cell == 0 || !cell_loaded(e, cell) {
        return;
    }
    e.vcall(this.addr(), 0x240, &[]);
    let save_load = save_load_game(e);
    let previous = typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, save_load)
    );
    let save_load = save_load_game(e);
    typed_call!(
        dispatch::FAMILY,
        0x0045_34f0,
        dispatch::refs::nothing_2(e, save_load, 0)
    );
    e.call(CELL_ADD_REFERENCE, &args![cell, this, 0u32]);
    let save_load = save_load_game(e);
    typed_call!(
        dispatch::FAMILY,
        0x0045_34f0,
        dispatch::refs::nothing_2(e, save_load, u32::from(previous))
    );
}

// Typed from 008aa9a0
/// The actor's finish init load: the process told first (its slot 0x464), then
/// `MobileObject::FinishInitLoadGame` (`00932520`). When the effect holder (+0x88, its slot 0x34)
/// holds something and the actor has its 3D, the held item's effect (`0040a300`) with a model
/// (`0048cee0`: its model's path at +0x18 is not empty) is cloned (`0081e440`) onto the animation's
/// node (the player's third-person or first-person one, or the actor's; the node's slot 0xdc), and,
/// when the effect has a parent world space (`004fd380`) and the byte `00525420` reads is 0, a
/// light made for it (`0081bf80`) is set on the holder (`006ecd40`). Then the alpha (`008c4640`);
/// the actor's slot 0x384 with 1 and the process's slot 0x5b4 float when that is above 0.0; the
/// face animation data's slot 0xd8 when the actor's slot 0x214 answers 9, its life state is 3
/// (`00437bd0`) or its slot 0x22c holds; slot 0x3f4; the animation reset (`005659f0`) of an actor
/// that is not the player, not in state 1 or 2 and whose animation lacks group 3 (`00494710`); and
/// the process's slot 0x7a8.
pub fn finish_init_load_game(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    if process(e, this.addr()) != 0 {
        let process_now = process(e, this.addr());
        e.vcall(process_now, 0x464, &args![this]);
    }
    typed_call!(
        FAMILY,
        0x0093_2520,
        mobile_object::finish_init_load_game(e, this, first, Ptr::new(second))
    );
    let holder = this.addr().wrapping_add(EFFECT_HOLDER);
    if e.vcall(holder, 0x34, &[]).u32() != 0
        && typed_call!(
            dispatch::FAMILY,
            0x0043_fcd0,
            dispatch::scene::reference_3d(e, this)
        )
        .addr()
            != 0
    {
        attach_effect(e, this, holder);
    }
    typed_call!(FAMILY, 0x008c_4640, actor_magic::update_alpha(e, this));
    if e.mem.u32(this.addr().wrapping_add(PROCESS)) != 0 {
        let process_now = e.mem.u32(this.addr().wrapping_add(PROCESS));
        let strength = e.vcall(process_now, 0x5b4, &[]).f32();
        if f64::from(strength) > e.mem.f64(ZERO_DOUBLE) {
            let bits = x87_quiet_bits(strength.to_bits());
            e.vcall(this.addr(), 0x384, &args![1u32, bits]);
        }
    }
    if e.vcall(this.addr(), 0x214, &[]).u32() == 9
        || e.call(LIFE_STATE_3, &args![this]).bool()
        || e.vcall(this.addr(), 0x22c, &args![0u32]).bool()
    {
        let face = typed_call!(
            FAMILY,
            0x008a_dcb0,
            actor_life_state::face_animation_data(e, this)
        );
        if face != 0 {
            e.vcall(face, 0xd8, &args![1u32, 1u32]);
        }
    }
    e.vcall(this.addr(), 0x3f4, &[]);
    if this.addr() != e.mem.u32(PLAYER) && life_state(e, this) != 2 && life_state(e, this) != 1 {
        let animation = actor_animation(e, this);
        if animation != 0 && !e.call(GROUP_LOADED, &args![animation, 3u32]).bool() {
            e.call(RESET_ANIMATION, &args![this]);
        }
    }
    if e.mem.u32(this.addr().wrapping_add(PROCESS)) != 0 {
        let process_now = e.mem.u32(this.addr().wrapping_add(PROCESS));
        e.vcall(process_now, 0x7a8, &args![this]);
    }
}

/// [`finish_init_load_game`]'s effect clone and light.
fn attach_effect(e: &mut Engine, this: Ptr, holder: u32) {
    let held = e.vcall(holder, 0x34, &[]).u32();
    let effect = e.call(EFFECT_ITEM, &args![held, 0u32]).u32();
    if effect == 0
        || e.call(MODEL_PATH_LENGTH, &args![effect.wrapping_add(0x18)])
            .u32()
            == 0
    {
        return;
    }
    let clone = e.call(CLONE_3D, &args![effect]).u32();
    let animation = if this.addr() == e.mem.u32(PLAYER) {
        let player = e.mem.u32(PLAYER);
        let third_person = typed_call!(
            game_update::FAMILY,
            0x004e_af60,
            game_update::readers::third_person(e, player)
        );
        player_animation(e, u8::from(third_person == 0))
    } else {
        actor_animation(e, this)
    };
    if animation == 0 || e.call(ANIMATION_CONTROLLER, &args![animation]).u32() == 0 {
        return;
    }
    let (object, node) = animation_node(e, animation);
    if clone == 0 || node == 0 {
        return;
    }
    e.vcall(node, 0xdc, &args![clone, 1u32]);
    if e.call(PARENT_WORLD, &args![effect]).u32() == 0 || e.call(NO_LIGHT, &[]).bool() {
        return;
    }
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, NEW_LIGHT_SIZE)
    )
    .addr();
    let light = if block == 0 {
        0
    } else {
        let world = e.call(PARENT_WORLD, &args![effect]).u32();
        let id = form_id(e, world);
        e.call(NEW_LIGHT, &args![block, id, object]).u32()
    };
    e.call(SET_LIGHT, &args![holder, light]);
}

// Typed from 008aad40
/// Whether the actor keeps its state across the load: false without its 3D (`0043fcd0`). With the
/// life state flag, true in state 1, 2 or 6, and in state 4 when an active effect of the list the
/// magic target at +0x94 gives (its slot 8) is a reanimate effect (`__RTDynamicCast`) whose word
/// +0x4c (`0068a810`) is below 0x1e. Otherwise true when the process's slot 0x40c answers 1, 3, 2,
/// 4 or 5.
pub fn keeps_state_on_load(e: &mut Engine, this: Ptr, flags: u32) -> bool {
    if typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, this)
    )
    .addr()
        == 0
    {
        return false;
    }
    if flags & SAVES_LIFE_STATE != 0 {
        if life_state(e, this) == 1 || life_state(e, this) == 2 || life_state(e, this) == 6 {
            return true;
        }
        if life_state(e, this) == 4 {
            let mut node = e.vcall(this.addr().wrapping_add(0x94), 8, &[]).u32();
            while !list_end(e, node) {
                let item = list_item(e, node);
                let reanimate = runtime_cast(e, item, TYPE_ACTIVE_EFFECT, TYPE_REANIMATE_EFFECT);
                if reanimate != 0 && e.call(REANIMATE_WORD, &args![reanimate]).i32() < 0x1e {
                    return true;
                }
                node = list_next(e, node);
            }
        }
    }
    if process(e, this.addr()) == 0 {
        return false;
    }
    for wanted in [1, 3, 2, 4, 5] {
        let process_now = process(e, this.addr());
        if e.vcall(process_now, 0x40c, &[]).u32() == wanted {
            return true;
        }
    }
    false
}

// Typed from 008aaee0
/// The reference's step after a load buffer (`00562140`), then, when the buffer's change flags
/// (its word at +0x17) still have 0x10000000 and the actor's slot 0x1e4 answers 0, that flag
/// cleared (`005621f0`).
pub fn clear_change_flag_without_animation(e: &mut Engine, this: Ptr, buffer: u32) {
    e.call(REFERENCE_BUFFER_STEP, &args![this, buffer]);
    if e.mem.u32(buffer.wrapping_add(CHANGE_FLAGS)) & ANIMATION_CHANGED != 0
        && e.vcall(this.addr(), 0x1e4, &[]).u32() == 0
    {
        e.call(CLEAR_CHANGE_FLAGS, &args![buffer, ANIMATION_CHANGED]);
    }
}
