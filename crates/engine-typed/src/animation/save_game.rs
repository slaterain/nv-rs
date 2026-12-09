//! The animation's save game: its size in the save, the write into the save game's block (the
//! group slots with their selector bytes and sequences, the current or queued idle, the
//! controller sequence the owner holds and the fade of its light), the read back of all of that
//! (each used slot started again, unknown blocks and lengths logged), the reset of the whole
//! animation, the two functions `SaveAnimation` wraps it all in and the reader of an arbitrary
//! block of bytes. These run while a save or load runs, on the thread that runs it, and call the
//! leaf, dispatch, scene, game update, forms, extra data, multibound and draw families directly
//! where those are native.

use super::helpers::{
    action_at, current_sequence_at, double_constant, dynamic_cast, finish_save_block,
    first_controller, form_by_id, group_at, held_at_8, idle_in, idle_state, log_written_since,
    loop_count_at, manager_of, manager_set_active, next_group_at, next_loops_at, node_child_at,
    pointer_get, sequence_map_get, setting_byte, to_float, word_at_14, Animation, SAVE_GAME_OBJECT,
    SLOT_FORM_TYPE_NAME, SLOT_NODE_AS_NODE, SOURCE_FILE,
};
use super::FAMILY;
use crate::multibound;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The save game's position (`00825c00`, the word at +0x14), writes (`008579b0`,
/// `008579e0`), skip (`00857bd0`), the save's byte 80 (the version, `008df040`), the block tag
/// (`424c4f4b`, `"KOLB"`) and the arbitrary-byte consumer (`0085f010`).
const SAVE_USES_BLOCKS: u32 = 0x0086_2110;
const SAVE_WRITE: u32 = 0x0085_79b0;
const SAVE_READ: u32 = 0x0085_79e0;
const SAVE_SKIP: u32 = 0x0085_7bd0;
const SAVE_BYTE_80: u32 = 0x008d_f040;
const SAVE_BLOCK_TAG: u32 = 0x424c_4f4b;
const SAVE_GAME_CONSUME: u32 = 0x0085_f010;
/// The record the save game is writing (`004fd3e0`) and reading (`004fd3c0`): the word at
/// +0x88 and +0x84 of the save game object.
const SAVE_RECORD_READ: u32 = 0x004f_d3c0;
/// The diagnostics setting (`011de4e8`), the log (`005b5e40`) and its formats.
const SAVE_DIAGNOSTICS_OBJECT: u32 = 0x011d_e4e8;
const LOG: u32 = 0x005b_5e40;
const LOG_SAVE_SIZE_FORM: u32 = 0x0101_2cb0;
const LOG_SAVE_SIZE: u32 = 0x0101_2c78;
const LOG_SAVE_GAME_FORM: u32 = 0x0101_53a0;
const LOG_SAVE_GAME: u32 = 0x0101_536c;
const LOG_SAVE_NULL_SEQUENCE: u32 = 0x0101_ddc8;
const LOG_LOAD_NO_BLOCK_FORM: u32 = 0x0101_5718;
const LOG_LOAD_NO_BLOCK: u32 = 0x0101_56a8;
const LOG_LOAD_LONG_FORM: u32 = 0x0101_5588;
const LOG_LOAD_SHORT_FORM: u32 = 0x0101_5500;
const LOG_LOAD_LONG: u32 = 0x0101_54a0;
const LOG_LOAD_SHORT: u32 = 0x0101_5440;
/// The controller manager's palette (`00537bd0`), its activate (`0047aab0`) and deactivate-all
/// (`0048fef0`).
const MANAGER_PALETTE: u32 = 0x0053_7bd0;
const MANAGER_ACTIVATE: u32 = 0x0047_aab0;
const MANAGER_DEACTIVATE_ALL: u32 = 0x0048_fef0;
/// The sequence lookup (`0047a520`), save size (`004efb10`), save (`004efb20`), load
/// (`004efbc0`), base save size (`004efaa0`), save into a load buffer's length
/// (`004efc90`), load from one (`004efd10`), destruct (`004eeb00`), begin time
/// (`00759450`), end time (`00508100`) and the animation group's sequence (`0048f7f0`).
const SEQUENCE_LOOKUP: u32 = 0x0047_a520;
const SEQUENCE_SAVE_SIZE: u32 = 0x004e_fb10;
const SEQUENCE_SAVE: u32 = 0x004e_fb20;
const SEQUENCE_LOAD: u32 = 0x004e_fbc0;
const SEQUENCE_SAVE_BASE_SIZE: u32 = 0x004e_faa0;
const SEQUENCE_END_TIME: u32 = 0x0050_8100;
/// The light fade of an object (`0081c470`), the float at +0x10 of an object (`00621b00`) and
/// its setter (`00621b20`), and the double constant 0.75 (`0101de30`).
const LIGHT_FADE: u32 = 0x0081_c470;
const FLOAT_AT_10: u32 = 0x0062_1b00;
const SET_FLOAT_AT_10: u32 = 0x0062_1b20;
const DOUBLE_THREE_QUARTERS: u32 = 0x0101_de30;
/// The actor's sub object (+0x88) and its check (slot 0x34), the process test (slot 0x100),
/// the actor flag slot 0x22c and the form type name (slot 0x130).
const ACTOR_SUB_OBJECT: u32 = 0x88;
const SLOT_SUB_OBJECT_CHECK: u32 = 0x34;
const SLOT_HAS_PROCESS: u32 = 0x100;
const SLOT_ACTOR_FLAG_22C: u32 = 0x22c;
/// The saved controller run-time type (`011f36ac`), the node as node (slot 0xc) and the
/// group slot fields.
const RTTI_SAVED_CONTROLLER: u32 = 0x011f_36ac;
/// The keys the saved sequence is looked up by (`011c61bc`, `011c61c0`).
const SAVED_SEQUENCE_KEY_GLOBAL: u32 = 0x011c_61bc;
const SAVED_SEQUENCE_LOOKUP_GLOBAL: u32 = 0x011c_61c0;
/// The group clear (`00496080`), the group kill (`00496280`), the section force (`004955c0`),
/// the group free (`00498670`, this family's) and the interpolation clear helpers.
const ANIMATION_CLEAR_GROUP: u32 = 0x0049_6080;
const ANIMATION_KILL_GROUPS: u32 = 0x0049_6280;
const ANIMATION_FORCE_SECTION: u32 = 0x0049_55c0;

/// Whether group slot `index` of an animation holds a group (neither `0xff` nor `0xffff`).
pub(super) fn slot_in_use(e: &Engine, this: Ptr<Animation>, index: u32) -> bool {
    let group = e.mem.u16(group_at(this, index));
    group != 0xff && group != 0xffff
}

/// Whether `actor` (a `TESObjectREFR*`) answers its virtual slot 0x100 (the game keeps it as
/// the owner of the idles it saves, or null).
fn idle_owner(e: &mut Engine, actor: Ptr) -> Ptr {
    if !actor.is_null() && e.vcall(actor.addr(), SLOT_HAS_PROCESS, &args![]).bool() {
        actor
    } else {
        Ptr::NULL
    }
}

/// The sequence the save and load functions look for on the owner: when the owner's sub-object
/// (+0x88, virtual slot 0x34) answers, takes the controller manager's palette, asks it (virtual
/// slot 0x8c) for the object of `fn_00499b70`, walks to the first child of that node, casts its
/// controller to `RTTI_SAVED_CONTROLLER` and looks the sequence up there with `fn_00499b80`.
/// Returns the controller object cast and the sequence, each 0 when not found (the sequence is 0
/// whenever the controller is).
fn saved_sequence(e: &mut Engine, this: Ptr<Animation>, owner: Ptr) -> (u32, u32) {
    let sub = owner.addr() + ACTOR_SUB_OBJECT;
    if e.vcall(sub, SLOT_SUB_OBJECT_CHECK, &args![]).u32() == 0 {
        return (0, 0);
    }
    let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, this));
    let palette = e.call(MANAGER_PALETTE, &args![manager]).u32();
    let key = typed_call!(FAMILY, 0x0049_9b70, fn_00499b70(e));
    let object = e.vcall(palette, 0x8c, &args![key]).u32();
    if object == 0 {
        return (0, 0);
    }
    let node = e.vcall(object, SLOT_NODE_AS_NODE, &args![]).u32();
    if node == 0 {
        return (0, 0);
    }
    let child = node_child_at(e, node, 0);
    if child == 0 {
        return (0, 0);
    }
    let controller = first_controller(e, child);
    let cast = dynamic_cast(e, RTTI_SAVED_CONTROLLER, controller);
    if cast == 0 {
        return (0, 0);
    }
    let lookup = typed_call!(FAMILY, 0x0049_9b80, fn_00499b80(e));
    let sequence = e.call(SEQUENCE_LOOKUP, &args![cast, lookup]).u32();
    (cast, sequence)
}

// Typed from 004997f0
/// `Animation`'s save size for `actor` (the map has no name for it), `__thiscall`: 26 bytes (32
/// while the game saves in blocks), 17 more for each used group slot plus the save size of its
/// sequence (`004efb10`), the save size of the current idle (`004974c0`, the queued one when
/// there is one), 1 (2 from save version 0x40), and for an actor whose sub-object answers, the
/// save size of the sequence found by `saved_sequence` plus 4. Logs the size with `Error`
/// (source line 0x15b8) while the diagnostics setting is on.
pub fn fn_004997f0(e: &mut Engine, this: Ptr<Animation>, actor: Ptr) -> u16 {
    let mut size: u16 = 0;
    let save = e.global::<u32>(SAVE_GAME_OBJECT);
    if e.call(SAVE_USES_BLOCKS, &args![save]).bool() {
        size = size.wrapping_add(4).wrapping_add(2);
    }
    for step in [4u16, 4, 0xc, 4, 1, 1] {
        size = size.wrapping_add(step);
    }
    for index in 0..8u32 {
        if slot_in_use(e, this, index) {
            for step in [2u16, 4, 4, 2, 4, 1] {
                size = size.wrapping_add(step);
            }
            let sequence = e.mem.u32(current_sequence_at(this, index));
            if sequence != 0 {
                let own = e.call(SEQUENCE_SAVE_SIZE, &args![sequence]).u16();
                size = size.wrapping_add(own);
            }
        }
    }
    let owner = idle_owner(e, actor);
    let idle = if pointer_get(e, this.addr() + Animation::spAnimIdleQueued.off) != 0 {
        pointer_get(e, this.addr() + Animation::spAnimIdleQueued.off)
    } else {
        pointer_get(e, this.addr() + Animation::spAnimIdle.off)
    };
    let own = typed_call!(
        FAMILY,
        0x0049_74c0,
        super::idle_save::idle_save_size_of(e, owner.addr(), Ptr::new(idle))
    );
    size = size.wrapping_add(own);
    let save = e.global::<u32>(SAVE_GAME_OBJECT);
    size = size.wrapping_add(1);
    if e.call(SAVE_BYTE_80, &args![save]).u8() >= 0x40 {
        size = size.wrapping_add(1);
    }
    let (_, sequence) = saved_sequence(e, this, owner);
    if sequence != 0 {
        let own = e.call(SEQUENCE_SAVE_SIZE, &args![sequence]).u16();
        size = size.wrapping_add(own).wrapping_add(4);
    }
    let diagnostics = setting_byte(e, SAVE_DIAGNOSTICS_OBJECT);
    if e.mem.u8(diagnostics) != 0 {
        let save = e.global::<u32>(SAVE_GAME_OBJECT);
        let record = typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            multibound::getters::world_space(e, Ptr::new(save))
        );
        let written = size as u32;
        if record != 0 {
            let form_id = e.mem.u32(record);
            let kind = form_by_id(e, form_id);
            let name = e.vcall(kind, SLOT_FORM_TYPE_NAME, &args![]).u32();
            let flags = e.mem.u32(record + 5);
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words LOG_SAVE_SIZE_FORM, written, form_id, name, flags, 0x15b8u32, SOURCE_FILE);
        } else {
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words LOG_SAVE_SIZE, written, 0x15b8u32, SOURCE_FILE);
        }
    }
    size
}

// Typed from 00499b70
/// The global at `011c61bc` (the key `saved_sequence` asks the palette for); the map has no
/// name for it. `__cdecl`, `RET 0`.
pub fn fn_00499b70(e: &mut Engine) -> u32 {
    e.global(SAVED_SEQUENCE_KEY_GLOBAL)
}

// Typed from 00499b80
/// The global at `011c61c0` (the key `saved_sequence` looks the sequence up with); the map has
/// no name for it. `__cdecl`, `RET 0`.
pub fn fn_00499b80(e: &mut Engine) -> u32 {
    e.global(SAVED_SEQUENCE_LOOKUP_GLOBAL)
}

// Typed from 00499b90
/// `Animation::SaveGame` (Xbox PDB), `__thiscall(actor)`: writes the animation to the save game
/// for `actor`. Inside a save block when blocks are in use (the tag `"KOLB"` and a 16-bit length
/// patched in at the end), then the speeds (+0x10c, +0x110), `movementDelta` (12 bytes),
/// `m_fLooking`, `cSkipUpdate`, a mask byte of the used group slots and, for each used slot, its
/// group, action, loop count, next group and next loops, a selector byte (the sequence's index
/// in its map entry, 0xff without an entry, 0xfe with a null sequence, which is logged) and the
/// sequence (`004efb20`). Then the queued idle (or the current one, `004975e0`),
/// `cSkipNextBlend`, and for an actor whose sub-object answers a flag byte (from save version
/// 0x40), the controller sequence found by `saved_sequence` and a `float` of the actor's
/// sub-object. Logs the size written (source line 0x1628) while the diagnostics setting is on.
pub fn animation_save_game(e: &mut Engine, this: Ptr<Animation>, actor: Ptr) {
    let a = this.addr();
    let save = e.global::<u32>(SAVE_GAME_OBJECT);
    let mut start = word_at_14(e, save);
    let diagnostics = setting_byte(e, SAVE_DIAGNOSTICS_OBJECT);
    if e.mem.u8(diagnostics) != 0 {
        let save = e.global::<u32>(SAVE_GAME_OBJECT);
        start = word_at_14(e, save);
    }
    let mut block_start = 0u32;
    e.with_stack(0x10, |e, cells| {
        let tag = cells.addr();
        let length = cells.addr() + 4;
        let mask = cells.addr() + 8;
        let selector = cells.addr() + 9;
        let flag = cells.addr() + 10;
        let value = cells.addr() + 12;
        e.mem.set_u16(length, 0);
        let save = e.global::<u32>(SAVE_GAME_OBJECT);
        if e.call(SAVE_USES_BLOCKS, &args![save]).bool() {
            e.mem.set_u32(tag, SAVE_BLOCK_TAG);
            e.call(SAVE_WRITE, &args![save, tag, 4u32]);
            let save = e.global::<u32>(SAVE_GAME_OBJECT);
            block_start = word_at_14(e, save);
            e.call(SAVE_WRITE, &args![save, length, 2u32]);
        }
        for (offset, size) in [
            (0x10cu32, 4u32),
            (0x110, 4),
            (0x10, 0xc),
            (0x48, 4),
            (0xcc, 1),
        ] {
            let save = e.global::<u32>(SAVE_GAME_OBJECT);
            e.call(SAVE_WRITE, &args![save, a + offset, size]);
        }
        e.mem.set_u8(mask, 0);
        for index in 0..8u32 {
            if slot_in_use(e, this, index) {
                let bits = e.mem.u8(mask) | (1u8 << index);
                e.mem.set_u8(mask, bits);
            }
        }
        let save = e.global::<u32>(SAVE_GAME_OBJECT);
        e.call(SAVE_WRITE, &args![save, mask, 1u32]);
        for index in 0..8u32 {
            if !slot_in_use(e, this, index) {
                continue;
            }
            for (address, size) in [
                (group_at(this, index), 2u32),
                (action_at(this, index), 4),
                (loop_count_at(this, index), 4),
                (next_group_at(this, index), 2),
                (next_loops_at(this, index), 4),
            ] {
                let save = e.global::<u32>(SAVE_GAME_OBJECT);
                e.call(SAVE_WRITE, &args![save, address, size]);
            }
            e.mem.set_u8(selector, 0xff);
            let key = e.mem.u16(group_at(this, index));
            let found = sequence_map_get(e, this, key);
            if let Some(entry) = found {
                let sequence = e.mem.u32(current_sequence_at(this, index));
                let chosen = e.vcall(entry, 0x18, &args![sequence]).u8();
                e.mem.set_u8(selector, chosen);
            }
            if e.mem.u32(current_sequence_at(this, index)) == 0 {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
                let name = e.vcall(actor.addr(), SLOT_FORM_TYPE_NAME, &args![]).u32();
                let group = e.mem.u16(group_at(this, index)) as u32;
                let action = e.mem.u32(action_at(this, index));
                e.call(
                    LOG,
                    &args![LOG_SAVE_NULL_SEQUENCE, name, id, index, group, action],
                );
                e.mem.set_u8(selector, 0xfe);
            }
            let save = e.global::<u32>(SAVE_GAME_OBJECT);
            e.call(SAVE_WRITE, &args![save, selector, 1u32]);
            let sequence = e.mem.u32(current_sequence_at(this, index));
            if sequence != 0 {
                let time = e.get(this, Animation::time);
                e.call(SEQUENCE_SAVE, &args![sequence, time]);
            }
        }
        let owner = idle_owner(e, actor);
        let queued = pointer_get(e, this.addr() + Animation::spAnimIdleQueued.off);
        let idle = if queued != 0 {
            queued
        } else {
            pointer_get(e, this.addr() + Animation::spAnimIdle.off)
        };
        let time = e.get(this, Animation::time);
        typed_call!(
            FAMILY,
            0x0049_75e0,
            super::idle_save::idle_save(e, owner.addr(), Ptr::new(idle), this, time)
        );
        let save = e.global::<u32>(SAVE_GAME_OBJECT);
        e.call(
            SAVE_WRITE,
            &args![save, a + Animation::cSkipNextBlend.off, 1u32],
        );
        e.mem.set_u8(flag, 0);
        let (_, sequence) = saved_sequence(e, this, owner);
        if sequence != 0 {
            e.mem.set_u8(flag, 1);
            let save = e.global::<u32>(SAVE_GAME_OBJECT);
            if e.call(SAVE_BYTE_80, &args![save]).u8() >= 0x40 {
                e.call(SAVE_WRITE, &args![save, flag, 1u32]);
            }
            let time = e.get(this, Animation::time);
            e.call(SEQUENCE_SAVE, &args![sequence, time]);
            let sub = owner.addr() + ACTOR_SUB_OBJECT;
            let object = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, sub));
            e.mem.set_f32(value, 0.0);
            if object != 0 {
                let amount = e.call(FLOAT_AT_10, &args![object]).f32();
                e.mem.set_f32(value, amount);
            }
            let save = e.global::<u32>(SAVE_GAME_OBJECT);
            e.call(SAVE_WRITE, &args![save, value, 4u32]);
        }
        let save = e.global::<u32>(SAVE_GAME_OBJECT);
        if e.call(SAVE_BYTE_80, &args![save]).u8() >= 0x40 && e.mem.u8(flag) == 0 {
            e.call(SAVE_WRITE, &args![save, flag, 1u32]);
        }
    });
    log_written_since(e, start, 0x1628, LOG_SAVE_GAME_FORM, LOG_SAVE_GAME);
    finish_save_block(e, block_start, 0x1628);
}

// Typed from 0049a1c0
/// Reads the animation back from the save game for `actor` (the mirror of `animation_save_game`;
/// the map has no name for it), `__thiscall(actor)`. Checks the block tag and reads the block
/// length when blocks are in use, reads the fields and the groups (each used slot is started
/// again with `004955c0`, with `cSkipNextBlend` set; a slot that does not come back is cleared
/// and the bytes of its sequence skipped), then the current idle and, below save version 0x4c,
/// the queued one (`004977e0`). Clears the last slot's sequence when the current idle is loaded,
/// reads `cSkipNextBlend` and, from the flag byte on, the controller sequence of
/// `saved_sequence`: it is activated, loaded and a light fade set from it; without it the bytes
/// are skipped. Then runs `UpdateBipOnly` and logs a block that was not read exactly (source
/// lines 0x1630 and 0x16ac).
pub fn fn_0049a1c0(e: &mut Engine, this: Ptr<Animation>, actor: Ptr) {
    let a = this.addr();
    let save = e.global::<u32>(SAVE_GAME_OBJECT);
    let mut block_start = 0u32;
    let mut block_length = 0u16;
    e.with_stack(0x10, |e, cells| {
        let tag = cells.addr();
        let length = cells.addr() + 4;
        let mask = cells.addr() + 6;
        let selector = cells.addr() + 7;
        let flag = cells.addr() + 8;
        let value = cells.addr() + 12;
        e.mem.set_u16(length, 0);
        if e.call(SAVE_USES_BLOCKS, &args![save]).bool() {
            e.call(SAVE_READ, &args![save, tag, 4u32]);
            if e.mem.u32(tag) != SAVE_BLOCK_TAG {
                let record = e.call(SAVE_RECORD_READ, &args![save]).u32();
                if record != 0 {
                    let record_id = e.mem.u32(record);
                    let kind = form_by_id(e, record_id);
                    let name = e.vcall(kind, SLOT_FORM_TYPE_NAME, &args![]).u32();
                    let flags = e.mem.u32(record + 5);
                    let extra = e.mem.u8(record + 9) as u32;
                    e.call(
                        LOG,
                        &args![
                            LOG_LOAD_NO_BLOCK_FORM,
                            SOURCE_FILE,
                            0x1630u32,
                            record_id,
                            name,
                            extra,
                            flags
                        ],
                    );
                } else {
                    let version = e.call(SAVE_BYTE_80, &args![save]).u8() as u32;
                    e.call(
                        LOG,
                        &args![LOG_LOAD_NO_BLOCK, SOURCE_FILE, 0x1630u32, version],
                    );
                }
            }
            block_start = word_at_14(e, save);
            e.call(SAVE_READ, &args![save, length, 2u32]);
        }
        let owner = idle_owner(e, actor);
        for (offset, size) in [
            (0x10cu32, 4u32),
            (0x110, 4),
            (0x10, 0xc),
            (0x48, 4),
            (0xcc, 1),
        ] {
            e.call(SAVE_READ, &args![save, a + offset, size]);
        }
        e.call(SAVE_READ, &args![save, mask, 1u32]);
        for index in 0..8u32 {
            if (e.mem.u8(mask) as i8 as i32) & (1 << index) == 0 {
                continue;
            }
            for (address, size) in [
                (group_at(this, index), 2u32),
                (action_at(this, index), 4),
                (loop_count_at(this, index), 4),
                (next_group_at(this, index), 2),
                (next_loops_at(this, index), 4),
            ] {
                e.call(SAVE_READ, &args![save, address, size]);
            }
            e.call(SAVE_READ, &args![save, selector, 1u32]);
            e.mem.set_u32(current_sequence_at(this, index), 0);
            if e.mem.u8(selector) as i8 != -2 {
                typed_call!(
                    FAMILY,
                    0x0049_74a0,
                    super::idle_save::skip_next_blend(e, this)
                );
                let group = e.mem.u16(group_at(this, index));
                let action = e.mem.i32(action_at(this, index));
                let time = e.get(this, Animation::time);
                let chosen = e.mem.u8(selector);
                e.call(
                    ANIMATION_FORCE_SECTION,
                    &args![this, index as i32, group, action, time, chosen],
                );
                let sequence = e.mem.u32(current_sequence_at(this, index));
                if sequence == 0 {
                    let skip = e.call(SEQUENCE_SAVE_BASE_SIZE, &args![]).u16() as u32;
                    e.call(SAVE_SKIP, &args![save, skip]);
                    e.call(ANIMATION_CLEAR_GROUP, &args![this, index as i32, 0.0f32]);
                } else {
                    let time = e.get(this, Animation::time);
                    e.call(SEQUENCE_LOAD, &args![sequence, time]);
                }
            }
        }
        let time = e.get(this, Animation::time);
        let idle = typed_call!(
            FAMILY,
            0x0049_77e0,
            super::idle_save::idle_load(e, owner, this, time)
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                Ptr::new(this.addr() + Animation::spAnimIdle.off),
                Ptr::new(idle.addr())
            )
        );
        if e.call(SAVE_BYTE_80, &args![save]).u8() < 0x4c {
            let time = e.get(this, Animation::time);
            let idle = typed_call!(
                FAMILY,
                0x0049_77e0,
                super::idle_save::idle_load(e, owner, this, time)
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    Ptr::new(this.addr() + Animation::spAnimIdleQueued.off),
                    Ptr::new(idle.addr())
                )
            );
        }
        if pointer_get(e, this.addr() + Animation::spAnimIdle.off) != 0 {
            let idle = idle_in(e, this, Animation::spAnimIdle.off);
            if idle_state(e, idle) == 1 {
                e.mem.set_u32(current_sequence_at(this, 7), 0);
            }
        }
        e.call(
            SAVE_READ,
            &args![save, a + Animation::cSkipNextBlend.off, 1u32],
        );
        e.mem.set_u8(flag, 1);
        if e.call(SAVE_BYTE_80, &args![save]).u8() >= 0x40 {
            e.call(SAVE_READ, &args![save, flag, 1u32]);
        }
        if e.mem.u8(flag) != 0 {
            let mut found = false;
            let (controller, sequence) = saved_sequence(e, this, owner);
            if sequence != 0 {
                e.call(MANAGER_DEACTIVATE_ALL, &args![controller, 0.0f32]);
                e.call(
                    MANAGER_ACTIVATE,
                    &args![controller, sequence, 0u32, 0u32, 1.0f32, 0.0f32, 0u32],
                );
                manager_set_active(e, controller, 1);
                let time = e.get(this, Animation::time);
                e.call(SEQUENCE_LOAD, &args![sequence, time]);
                e.call(SAVE_READ, &args![save, value, 4u32]);
                let sub = owner.addr() + ACTOR_SUB_OBJECT;
                let object = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, sub));
                if object != 0 {
                    let end = e.call(SEQUENCE_END_TIME, &args![sequence]).f64();
                    let fade = to_float(end * double_constant(e, DOUBLE_THREE_QUARTERS));
                    e.call(LIGHT_FADE, &args![object, 1u32, fade]);
                    let amount = e.mem.f32(value);
                    e.call(SET_FLOAT_AT_10, &args![object, amount]);
                }
                found = true;
            }
            if e.call(SAVE_BYTE_80, &args![save]).u8() >= 0x40 && !found {
                let skip = e.call(SEQUENCE_SAVE_BASE_SIZE, &args![]).u16() as u32;
                e.call(SAVE_SKIP, &args![save, skip + 4]);
            }
        }
        let time = e.get(this, Animation::time);
        typed_call!(
            FAMILY,
            0x0049_bca0,
            super::bs_group::animation_update_bip_only(e, this, time, Ptr::new(a + 0x1c), 1)
        );
        block_length = e.mem.u16(length);
    });
    if e.call(SAVE_USES_BLOCKS, &args![save]).bool() {
        let end = word_at_14(e, save);
        let record = e.call(SAVE_RECORD_READ, &args![save]).u32();
        let expected = (block_length as u32).wrapping_add(block_start);
        if record != 0 {
            let record_id = e.mem.u32(record);
            let kind = form_by_id(e, record_id);
            let flags = e.mem.u32(record + 5);
            let extra = e.mem.u8(record + 9) as u32;
            if expected < end {
                let name = e.vcall(kind, SLOT_FORM_TYPE_NAME, &args![]).u32();
                e.call(
                    LOG,
                    &args![
                        LOG_LOAD_LONG_FORM,
                        end.wrapping_sub(expected),
                        SOURCE_FILE,
                        0x16acu32,
                        record_id,
                        name,
                        extra,
                        flags
                    ],
                );
            } else if end < expected {
                let name = e.vcall(kind, SLOT_FORM_TYPE_NAME, &args![]).u32();
                e.call(
                    LOG,
                    &args![
                        LOG_LOAD_SHORT_FORM,
                        expected.wrapping_sub(end),
                        SOURCE_FILE,
                        0x16acu32,
                        record_id,
                        name,
                        extra,
                        flags
                    ],
                );
            }
        } else if expected < end {
            let version = e.call(SAVE_BYTE_80, &args![save]).u8() as u32;
            e.call(
                LOG,
                &args![
                    LOG_LOAD_LONG,
                    end.wrapping_sub(expected),
                    SOURCE_FILE,
                    0x16acu32,
                    version
                ],
            );
        } else if end < expected {
            let version = e.call(SAVE_BYTE_80, &args![save]).u8() as u32;
            e.call(
                LOG,
                &args![
                    LOG_LOAD_SHORT,
                    expected.wrapping_sub(end),
                    SOURCE_FILE,
                    0x16acu32,
                    version
                ],
            );
        }
    }
}

/// Frees the special idles (current and queued) and empties the last slot, the way `fn_0049a920`
/// and `fn_0049bb70` begin: `ClearGroup(0x14, 0)`, `00496280`, frees and empties both idle
/// fields and clears slot 7.
pub(super) fn clear_idles_and_slot_7(e: &mut Engine, this: Ptr<Animation>) {
    e.call(ANIMATION_CLEAR_GROUP, &args![this, 0x14i32, 0.0f32]);
    e.call(ANIMATION_KILL_GROUPS, &args![this]);
    for offset in [Animation::spAnimIdle.off, Animation::spAnimIdleQueued.off] {
        if idle_in(e, this, offset).addr() != 0 {
            typed_call!(
                FAMILY,
                0x0049_8670,
                super::special::anim_idle_free(e, this, Ptr::new(this.addr() + offset))
            );
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, Ptr::new(this.addr() + offset), Ptr::new(0))
        );
    }
    e.mem.set_u32(current_sequence_at(this, 7), 0);
    e.call(ANIMATION_CLEAR_GROUP, &args![this, 7i32, 0.0f32]);
    if typed_call!(FAMILY, 0x0049_6940, manager_of(e, this)) != 0 {
        let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, this));
        e.call(MANAGER_DEACTIVATE_ALL, &args![manager, 0.0f32]);
    }
}

// Typed from 0049a920
/// Resets the animation (the map has no name for it), `__thiscall` with one unread stack word
/// (`RET 0x4` at `0049aa16`): clears the groups and idles (`clear_idles_and_slot_7` steps), then
/// clears the controller interpolators of the animation root (`pAnimRoot`, read through
/// `005585e0`), the blend interpolators and reloads the targets with the flag set.
pub fn fn_0049a920(e: &mut Engine, this: Ptr<Animation>, _unused_argument: u32) {
    clear_idles_and_slot_7(e, this);
    let root = held_at_8(e, this.addr());
    typed_call!(
        FAMILY,
        0x0049_9160,
        super::clear::clear_controllers_interpolators(e, Ptr::new(root))
    );
    typed_call!(
        FAMILY,
        0x0049_9080,
        super::clear::clear_blend_interps(e, this)
    );
    typed_call!(
        FAMILY,
        0x0049_9240,
        super::clear::reload_targets(e, this, 1)
    );
}

// Typed from 0049aa20
/// The number of bytes `SaveAnimation` writes for `actor` and `animation` (`__cdecl`): 2, plus
/// `fn_004997f0` when there is an animation and the actor's virtual slot 0x22c (argument 0) says
/// no.
pub fn fn_0049aa20(e: &mut Engine, actor: Ptr, animation: Ptr<Animation>) -> u16 {
    let mut size: u16 = 2;
    if !animation.is_null()
        && !e
            .vcall(actor.addr(), SLOT_ACTOR_FLAG_22C, &args![0u32])
            .bool()
    {
        let own = typed_call!(FAMILY, 0x0049_97f0, fn_004997f0(e, animation, actor));
        size = size.wrapping_add(own);
    }
    size
}

// Typed from 0049aa80
/// Recorded as `Animation::SaveAnimation` in the Xbox symbols, called `__cdecl(actor,
/// animation)`: first stores the 16-bit length from `fn_004997f0` — but only when there is no
/// animation or the actor's virtual slot 0x22c approves — then stores the animation through
/// [`animation_save_game`].
pub fn animation_save_animation(e: &mut Engine, actor: Ptr, animation: Ptr<Animation>) {
    let mut size: u16 = 0;
    if !animation.is_null()
        && !e
            .vcall(actor.addr(), SLOT_ACTOR_FLAG_22C, &args![0u32])
            .bool()
    {
        size = typed_call!(FAMILY, 0x0049_97f0, fn_004997f0(e, animation, actor));
    }
    e.with_stack(4, |e, cell| {
        e.mem.set_u16(cell.addr(), size);
        let save = e.global::<u32>(SAVE_GAME_OBJECT);
        e.call(SAVE_WRITE, &args![save, cell, 2u32]);
    });
    if !animation.is_null()
        && !e
            .vcall(actor.addr(), SLOT_ACTOR_FLAG_22C, &args![0u32])
            .bool()
    {
        typed_call!(
            FAMILY,
            0x0049_9b90,
            animation_save_game(e, animation, actor)
        );
    }
}

// Typed from 0049ab00
/// Reads a 16-bit length from the save game (`__cdecl`) and, when it is not 0, has the save game
/// object consume that many bytes into `destination` (`0085f010`). The exe's callers push two
/// words (the object, then a word from it); the body reads only the first (`[EBP+8]`) and
/// returns with a plain `RET`, so `_unused` is the second.
pub fn fn_0049ab00(e: &mut Engine, destination: Ptr, _unused: u32) {
    e.with_stack(4, |e, cell| {
        let save = e.global::<u32>(SAVE_GAME_OBJECT);
        e.call(SAVE_READ, &args![save, cell, 2u32]);
        let length = e.mem.u16(cell.addr());
        if length != 0 {
            let save = e.global::<u32>(SAVE_GAME_OBJECT);
            e.call(SAVE_GAME_CONSUME, &args![save, destination, length as u32]);
        }
    });
}
