//! An idle's save game and save buffer: how much an idle takes in a save, how its state, play
//! type and section, its held sequence (with a selector byte for the map entry) and the
//! sequence's own data are written and read, and how the whole idle travels in the save's block
//! form and in the `BGSSaveGameBuffer` and `BGSLoadGameBuffer` stream forms. The save game's
//! write, read and skip are the game code's (called by address); the sequence's save and load
//! are this family's.

use super::helpers::{
    finish_save_block, form_by_id, group_kind, held_at_8, log_written_since, low_16, ni_allocate,
    pointer_get, with_scope_guard, word_at_14, word_at_2c, AnimIdle, Animation, SAVE_GAME_OBJECT,
    SLOT_FORM_TYPE_NAME, SOURCE_FILE,
};
use super::FAMILY;
use crate::multibound;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The save game's writer, reader and skip (`008579b0`, `008579e0`, `00857bd0`), the form id
/// write and read (`00857a10`, `00857aa0`), the block test (`00862110`), the record being
/// written or read (`004fd3e0`, `004fd3c0`), the byte at +0x80 of the save (`008df040`), the
/// diagnostics setting's byte address (`00408d60` of `011de4e8`), the runtime cast (`00ec43fb`)
/// with the form and idle form type descriptors, and the log (`005b5e40`).
const SAVE_WRITE: u32 = 0x0085_79b0;
const SAVE_READ: u32 = 0x0085_79e0;
const SAVE_SKIP: u32 = 0x0085_7bd0;
const SAVE_FORM_ID: u32 = 0x0085_7a10;
const LOAD_FORM_ID: u32 = 0x0085_7aa0;
const SAVE_USES_BLOCKS: u32 = 0x0086_2110;
const SAVE_RECORD_READ: u32 = 0x004f_d3c0;
const SAVE_BYTE_80: u32 = 0x008d_f040;
const SAVE_DIAGNOSTICS_OBJECT: u32 = 0x011d_e4e8;
const TYPE_DESCRIPTOR_FORM: u32 = 0x0118_3028;
const TYPE_DESCRIPTOR_IDLE_FORM: u32 = 0x0118_6a18;
const LOG: u32 = 0x005b_5e40;
/// The save's block tag `"KOLB"` and the log strings of the idle saves.
const SAVE_BLOCK_TAG: u32 = 0x424c_4f4b;
const LOG_SAVE_SIZE_FORM: u32 = 0x0101_2cb0;
const LOG_SAVE_SIZE: u32 = 0x0101_2c78;
const LOG_SAVE_GAME_FORM: u32 = 0x0101_53a0;
const LOG_SAVE_GAME: u32 = 0x0101_536c;
const LOG_LOAD_NO_BLOCK_FORM: u32 = 0x0101_5718;
const LOG_LOAD_NO_BLOCK: u32 = 0x0101_56a8;
const LOG_LOAD_UNKNOWN_IDLE: u32 = 0x0101_dcec;
const LOG_LOAD_LONG_FORM: u32 = 0x0101_5588;
const LOG_LOAD_SHORT_FORM: u32 = 0x0101_5500;
const LOG_LOAD_LONG: u32 = 0x0101_54a0;
const LOG_LOAD_SHORT: u32 = 0x0101_5440;
/// The sequence's save size, save, load and base save size (`004efb10`, `004efb20`,
/// `004efbc0`, `004efaa0`), its state (`008041a0`) and the animation's `cSkipNextBlend` set.
const SEQUENCE_SAVE_SIZE: u32 = 0x004e_fb10;
const SEQUENCE_SAVE: u32 = 0x004e_fb20;
const SEQUENCE_LOAD: u32 = 0x004e_fbc0;
const SEQUENCE_SAVE_BASE_SIZE: u32 = 0x004e_faa0;
/// The map's get-at (`0049c390`, this family's) and `Animation::AddAnimation` (`00490500`)
/// and the group's start (`004949a0`), not native.
const ANIMATION_ADD_ANIMATION: u32 = 0x0049_0500;
const ANIMATION_START_GROUP_OV2: u32 = 0x0049_49a0;
/// The save buffer's field write (`00865e50`) and the load buffer's field read (`00864980`).
const SAVE_BUFFER_FIELD: u32 = 0x0086_5e50;
const LOAD_BUFFER_FIELD: u32 = 0x0086_4980;

// Typed from 00497100
/// The bytes an idle's state takes in a save: 13 (state, play type, section, flag byte) plus
/// the sequence's own save size (`004efb10`) and 1 more when the idle holds a sequence.
pub fn idle_save_size(e: &mut Engine, this: Ptr<AnimIdle>) -> u16 {
    let a = this.addr();
    let mut size: u16 = 0;
    for step in [4u16, 4, 4, 1] {
        size = size.wrapping_add(step);
    }
    if pointer_get(e, a + AnimIdle::pSeq.off) != 0 {
        let sequence = pointer_get(e, a + AnimIdle::pSeq.off);
        let own = e.call(SEQUENCE_SAVE_SIZE, &args![sequence]).u16();
        size = size.wrapping_add(own).wrapping_add(1);
    }
    size
}

// Typed from 00497280
/// The `pAnimSequenceMap` (+0xdc) of an `Animation`; the map has no name for it.
pub fn sequence_map_of(e: &mut Engine, this: Ptr<Animation>) -> Ptr {
    e.get(this, Animation::pAnimSequenceMap)
}

// Typed from 004974a0
/// Sets `cSkipNextBlend` (+0x120) of an `Animation`; the map has no name for it.
pub fn skip_next_blend(e: &mut Engine, this: Ptr<Animation>) {
    e.set(this, Animation::cSkipNextBlend, 1u8);
}

/// The entry of the animation's sequence map for the group type of an idle's KF model
/// (`GetAt(type of the model's group)`), or `None`.
fn idle_map_entry(e: &mut Engine, this: Ptr<AnimIdle>, animation: Ptr<Animation>) -> Option<u32> {
    let kf = pointer_get(e, this.addr() + AnimIdle::spKFModel.off);
    let group = held_at_8(e, kf);
    let key = low_16(group_kind(e, group));
    let map = typed_call!(FAMILY, 0x0049_7280, sequence_map_of(e, animation)).addr();
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), 0);
        if typed_call!(
            FAMILY,
            0x0049_c390,
            super::sequence_map::get_at(e, Ptr::new(map), key, cell)
        ) {
            Some(e.mem.u32(cell.addr()))
        } else {
            None
        }
    })
}

// Typed from 00497180
/// Writes an idle's state to the save game: state, play type and section (4 bytes each), a flag
/// byte for "holds a sequence" and, when it does, a selector byte (the sequence's index within
/// its map entry, asked with virtual slot 0x18; 0xff without an entry) and the sequence itself
/// (`004efb20(sequence, time)`).
pub fn idle_save_state(e: &mut Engine, this: Ptr<AnimIdle>, time: f32, animation: Ptr<Animation>) {
    let a = this.addr();
    let save = e.global::<u32>(SAVE_GAME_OBJECT);
    for (offset, size) in [(0x8u32, 4u32), (0xc, 4), (0x14, 4)] {
        e.call(SAVE_WRITE, &args![save, a + offset, size]);
    }
    e.with_stack(4, |e, cells| {
        let flag = cells.addr();
        let selector = cells.addr() + 1;
        let held = pointer_get(e, a + AnimIdle::pSeq.off) != 0;
        e.mem.set_u8(flag, held as u8);
        e.call(SAVE_WRITE, &args![save, flag, 1u32]);
        if e.mem.u8(flag) != 0 {
            e.mem.set_u8(selector, 0xff);
            if let Some(entry) = idle_map_entry(e, this, animation) {
                let sequence = pointer_get(e, a + AnimIdle::pSeq.off);
                let index = e.vcall(entry, 0x18, &args![sequence]).u8();
                e.mem.set_u8(selector, index);
            }
            e.call(SAVE_WRITE, &args![save, selector, 1u32]);
            let sequence = pointer_get(e, a + AnimIdle::pSeq.off);
            e.call(SEQUENCE_SAVE, &args![sequence, time]);
        }
    });
}

// Typed from 004972a0
/// Reads an idle's state back from the save game (the mirror of [`idle_save_state`]). Without a
/// sequence in the save a state 0 becomes 1. With one, adds the idle's animation to
/// `animation` (`00490500`) and then: state 2 starts the entry's sequence in the idle's section
/// (`cSkipNextBlend` set first) and keeps the sequence it returns; state 0 becomes 1; state 3
/// keeps the entry's sequence without starting it. Finally loads the sequence's own data
/// (`004efbc0(sequence, time)`) and skips the bytes the sequence's save size accounts for. The
/// map has no name for it.
pub fn idle_load_state(e: &mut Engine, this: Ptr<AnimIdle>, time: f32, animation: Ptr<Animation>) {
    let a = this.addr();
    let save = e.global::<u32>(SAVE_GAME_OBJECT);
    for (offset, size) in [(0x8u32, 4u32), (0xc, 4), (0x14, 4)] {
        e.call(SAVE_READ, &args![save, a + offset, size]);
    }
    e.with_stack(4, |e, cells| {
        let flag = cells.addr();
        let selector = cells.addr() + 1;
        e.call(SAVE_READ, &args![save, flag, 1u32]);
        if e.mem.u8(flag) == 0 {
            if e.get(this, AnimIdle::eFlags) == 0 {
                e.set(this, AnimIdle::eFlags, 1u32);
            }
            return;
        }
        e.call(SAVE_READ, &args![save, selector, 1u32]);
        let kf = pointer_get(e, a + AnimIdle::spKFModel.off);
        if e.call(ANIMATION_ADD_ANIMATION, &args![animation, kf, 0u32])
            .bool()
        {
            let state = e.get(this, AnimIdle::eFlags);
            if state == 2 {
                if let Some(entry) = idle_map_entry(e, this, animation) {
                    typed_call!(FAMILY, 0x0049_74a0, skip_next_blend(e, animation));
                    let slot = e.get(this, AnimIdle::eSection);
                    let kf = pointer_get(e, a + AnimIdle::spKFModel.off);
                    let group = held_at_8(e, kf);
                    let group_type = low_16(group_kind(e, group));
                    let wanted = e.mem.u8(selector) as u32;
                    let sequence = e.vcall(entry, 0x10, &args![wanted]).u32();
                    let started = e
                        .call(
                            ANIMATION_START_GROUP_OV2,
                            &args![animation, sequence, group_type, slot],
                        )
                        .u32();
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0066_b0d0,
                        crate::scene::helpers::pointer_assign(
                            e,
                            Ptr::new(a + AnimIdle::pSeq.off),
                            Ptr::new(started)
                        )
                    );
                }
            } else if state == 0 {
                e.set(this, AnimIdle::eFlags, 1u32);
            } else if state == 3 {
                // The entry cell starts empty here.
                if let Some(entry) = idle_map_entry(e, this, animation) {
                    let wanted = e.mem.u8(selector) as u32;
                    let sequence = e.vcall(entry, 0x10, &args![wanted]).u32();
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0066_b0d0,
                        crate::scene::helpers::pointer_assign(
                            e,
                            Ptr::new(a + AnimIdle::pSeq.off),
                            Ptr::new(sequence)
                        )
                    );
                }
            }
        }
        if pointer_get(e, a + AnimIdle::pSeq.off) != 0 {
            let sequence = pointer_get(e, a + AnimIdle::pSeq.off);
            e.call(SEQUENCE_LOAD, &args![sequence, time]);
        }
        let skip = e.call(SEQUENCE_SAVE_BASE_SIZE, &args![]).u16();
        e.call(SAVE_SKIP, &args![save, skip as u32]);
    });
}

// Typed from 004974c0
/// The number of bytes the idle `idle` takes in a save (`__cdecl`; the first word is never
/// read): 4, plus 6 while the game saves in blocks, plus 2 and [`idle_save_size`] when the idle
/// has an idle form. While the diagnostics setting (`SAVE_DIAGNOSTICS_OBJECT`) is on, logs the
/// size with `Error`, naming the record being written when there is one. The map has no name
/// for it.
pub fn idle_save_size_of(e: &mut Engine, _unused_0: u32, idle: Ptr<AnimIdle>) -> u16 {
    let mut size: u16 = 0;
    let save = e.global::<u32>(SAVE_GAME_OBJECT);
    if e.call(SAVE_USES_BLOCKS, &args![save]).bool() {
        size = size.wrapping_add(4).wrapping_add(2);
    }
    size = size.wrapping_add(4);
    if !idle.is_null() && word_at_2c(e, idle.addr()) != 0 {
        size = size.wrapping_add(2);
        let own = typed_call!(FAMILY, 0x0049_7100, idle_save_size(e, idle));
        size = size.wrapping_add(own);
    }
    let diagnostics = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, SAVE_DIAGNOSTICS_OBJECT)
    );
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
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words LOG_SAVE_SIZE_FORM, written, form_id, name, flags, 0x11f3u32, SOURCE_FILE);
        } else {
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words LOG_SAVE_SIZE, written, 0x11f3u32, SOURCE_FILE);
        }
    }
    size
}

/// Logs, when the diagnostics setting is on, how many bytes the save function wrote since
/// `start`: the part of [`idle_save`] after the payload.
fn log_saved_size(e: &mut Engine, start: u32) {
    log_written_since(e, start, 0x120e, LOG_SAVE_GAME_FORM, LOG_SAVE_GAME);
}

// Typed from 004975e0
/// Writes an idle to the save game (`__cdecl`; the first word is never read): inside a save
/// block when blocks are in use (the tag `"KOLB"`, then a 16-bit length that is patched in at
/// the end, with a log message when the block is longer than 0xffff), the form ID of the idle
/// form (0 without one), and, for a non-zero ID, the idle's save size and state
/// ([`idle_save_state`]). Logs the written size when the diagnostics setting is on. The map has
/// no name for it.
pub fn idle_save(
    e: &mut Engine,
    _unused_0: u32,
    idle: Ptr<AnimIdle>,
    animation: Ptr<Animation>,
    time: f32,
) {
    let save = e.global::<u32>(SAVE_GAME_OBJECT);
    let mut block_start = 0u32;
    let start = word_at_14(e, save);
    let diagnostics = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, SAVE_DIAGNOSTICS_OBJECT)
    );
    let mut start = start;
    if e.mem.u8(diagnostics) != 0 {
        let save = e.global::<u32>(SAVE_GAME_OBJECT);
        start = word_at_14(e, save);
    }
    e.with_stack(0x10, |e, cells| {
        let tag = cells.addr();
        let length = cells.addr() + 4;
        let form_id = cells.addr() + 8;
        let own_size = cells.addr() + 12;
        let save = e.global::<u32>(SAVE_GAME_OBJECT);
        let uses_blocks = e.call(SAVE_USES_BLOCKS, &args![save]).bool();
        if uses_blocks {
            e.mem.set_u32(tag, SAVE_BLOCK_TAG);
            e.call(SAVE_WRITE, &args![save, tag, 4u32]);
            let save = e.global::<u32>(SAVE_GAME_OBJECT);
            block_start = word_at_14(e, save);
            e.mem.set_u16(length, 0);
            e.call(SAVE_WRITE, &args![save, length, 2u32]);
        }
        e.mem.set_u32(form_id, 0);
        if !idle.is_null() && word_at_2c(e, idle.addr()) != 0 {
            let form = word_at_2c(e, idle.addr());
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            e.mem.set_u32(form_id, id);
        }
        let save = e.global::<u32>(SAVE_GAME_OBJECT);
        e.call(SAVE_FORM_ID, &args![save, form_id, 4u32]);
        if e.mem.u32(form_id) != 0 {
            let size = typed_call!(FAMILY, 0x0049_7100, idle_save_size(e, idle));
            e.mem.set_u16(own_size, size);
            let save = e.global::<u32>(SAVE_GAME_OBJECT);
            e.call(SAVE_WRITE, &args![save, own_size, 2u32]);
            typed_call!(
                FAMILY,
                0x0049_7180,
                idle_save_state(e, idle, time, animation)
            );
        }
    });
    log_saved_size(e, start);
    finish_save_block(e, block_start, 0x120e);
}

// Typed from 004977e0
/// Reads an idle back from the save game (`__cdecl(actor, animation, time)`): the mirror of
/// [`idle_save`]. Checks the block tag when blocks are in use, reads the form ID; for a
/// non-zero ID or flag byte reads the idle's length, and when the ID casts to a `TESIdleForm`
/// builds the idle (section 7, play type 1, `load_kf` set, no animation) for `actor` and has
/// [`idle_load_state`] fill it in, otherwise logs the unknown form and skips the bytes. Logs
/// when the amount read differs from the block's length. Returns the new idle, or 0. The map
/// has no name for it.
pub fn idle_load(
    e: &mut Engine,
    actor: Ptr,
    animation: Ptr<Animation>,
    time: f32,
) -> Ptr<AnimIdle> {
    with_scope_guard(e, 0x1218, |e| {
        let mut idle = Ptr::<AnimIdle>::NULL;
        let mut length = 0u16;
        let mut block_start = 0u32;
        let save = e.global::<u32>(SAVE_GAME_OBJECT);
        e.with_stack(0x10, |e, cells| {
            let tag = cells.addr();
            let size = cells.addr() + 4;
            let form_id = cells.addr() + 8;
            let skip = cells.addr() + 12;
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
                                0x121cu32,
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
                            &args![LOG_LOAD_NO_BLOCK, SOURCE_FILE, 0x121cu32, version],
                        );
                    }
                }
                block_start = word_at_14(e, save);
                e.call(SAVE_READ, &args![save, size, 2u32]);
                length = e.mem.u16(size);
            }
            let found = e.call(LOAD_FORM_ID, &args![save, form_id, 4u32]).u8();
            if e.mem.u32(form_id) != 0 || found != 0 {
                e.call(SAVE_READ, &args![save, skip, 2u32]);
                let mut idle_form = 0u32;
                if e.mem.u32(form_id) != 0 {
                    let form = form_by_id(e, e.mem.u32(form_id));
                    idle_form = super::helpers::rt_dynamic_cast(
                        e,
                        form,
                        TYPE_DESCRIPTOR_FORM,
                        TYPE_DESCRIPTOR_IDLE_FORM,
                    );
                }
                if idle_form != 0 {
                    let block = ni_allocate(e, 0x38);
                    if block != 0 {
                        idle = typed_call!(
                            FAMILY,
                            0x0049_65d0,
                            super::idle::anim_idle_constructor(
                                e,
                                Ptr::new(block),
                                Ptr::new(idle_form),
                                7,
                                1,
                                actor,
                                1,
                                Ptr::NULL,
                            )
                        );
                    }
                    typed_call!(
                        FAMILY,
                        0x0049_72a0,
                        idle_load_state(e, idle, time, animation)
                    );
                } else {
                    let name = e.vcall(actor.addr(), SLOT_FORM_TYPE_NAME, &args![]).u32();
                    let id = e.mem.u32(form_id);
                    e.call(LOG, &args![LOG_LOAD_UNKNOWN_IDLE, id, name]);
                    let count = e.mem.u16(skip) as u32;
                    e.call(SAVE_SKIP, &args![save, count]);
                }
            }
        });
        if e.call(SAVE_USES_BLOCKS, &args![save]).bool() {
            let end = word_at_14(e, save);
            let record = e.call(SAVE_RECORD_READ, &args![save]).u32();
            let expected = (length as u32).wrapping_add(block_start);
            if record != 0 {
                let record_id = e.mem.u32(record);
                let kind = form_by_id(e, record_id);
                let flags = e.mem.u32(record + 5);
                let extra = e.mem.u8(record + 9) as u32;
                if end > expected {
                    let name = e.vcall(kind, SLOT_FORM_TYPE_NAME, &args![]).u32();
                    e.call(
                        LOG,
                        &args![
                            LOG_LOAD_LONG_FORM,
                            end.wrapping_sub(expected),
                            SOURCE_FILE,
                            0x1237u32,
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
                            0x1237u32,
                            record_id,
                            name,
                            extra,
                            flags
                        ],
                    );
                }
            } else if end > expected {
                let version = e.call(SAVE_BYTE_80, &args![save]).u8() as u32;
                e.call(
                    LOG,
                    &args![
                        LOG_LOAD_LONG,
                        end.wrapping_sub(expected),
                        SOURCE_FILE,
                        0x1237u32,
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
                        0x1237u32,
                        version
                    ],
                );
            }
        }
        idle
    })
}

// Typed from 00497bc0
/// Writes an idle's state, play type and section (4 bytes each, at +0x8, +0xc and +0x14) to the
/// `BGSSaveGameBuffer` `buffer`. The second word is never read.
pub fn idle_save_buffer(e: &mut Engine, this: Ptr<AnimIdle>, buffer: Ptr, _unused_1: u32) {
    for offset in [0x8u32, 0xc, 0x14] {
        e.call(
            SAVE_BUFFER_FIELD,
            &args![buffer, this.addr() + offset, 4u32, 0u32],
        );
    }
}

// Typed from 00497c10
/// Reads an idle's state, play type and section from the `BGSLoadGameBuffer` `buffer`; a state 0
/// becomes 1 and, in state 2 with a KF model, the idle's animation joins `animation`.
pub fn idle_load_buffer(
    e: &mut Engine,
    this: Ptr<AnimIdle>,
    buffer: Ptr,
    animation: Ptr<Animation>,
) {
    for offset in [0x8u32, 0xc, 0x14] {
        e.call(
            LOAD_BUFFER_FIELD,
            &args![buffer, this.addr() + offset, 4u32],
        );
    }
    if e.get(this, AnimIdle::eFlags) == 0 {
        e.set(this, AnimIdle::eFlags, 1u32);
    }
    if e.get(this, AnimIdle::eFlags) == 2 {
        let kf = pointer_get(e, this.addr() + AnimIdle::spKFModel.off);
        if kf != 0 {
            let kf = pointer_get(e, this.addr() + AnimIdle::spKFModel.off);
            e.call(ANIMATION_ADD_ANIMATION, &args![animation, kf, 0u32]);
        }
    }
}
