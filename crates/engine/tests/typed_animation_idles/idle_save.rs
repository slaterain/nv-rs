//! Diff tests for the idle's save game and save buffer (`engine_typed::animation::idle_save`):
//! the bytes an idle takes in a save, its state's write and read with the held sequence's
//! selector, the whole idle's block-form save and load, and the buffer forms' field writes and
//! reads.
//!
//! The save game's writer, reader, skip, form id write and read, block test and record read are
//! the game's own code, stood in here: the writer copies its bytes to the save's stream position
//! (the word at +0x14, kept inside the `SAVE_STREAM` page) and moves it, the reader writes the
//! next word of the test's list and moves the position the same way, so the positions, the
//! patched block lengths and the end-versus-length checks see the same stream on both sides. The
//! sequence's own save, load, size and base size stand in, logging their calls. The map entry's
//! two slots (the sequence it holds at 0x10, the index of a sequence in it at 0x18) and the
//! actor's type name slot answer from cells, and the form id lookup finds nothing (the forms'
//! map stays empty), so a load that reads a form id takes the unknown-form path.

use super::{
    actor_at, animation_at, block, dirty, idle_at, log_call, ret, vtable, words, Runtime,
    ADD_ANIMATION_ANSWER, BYTE_80_ANSWER, CTRL, FORM_ID_FOUND, RECORD_ANSWER, SAVE_GAME_OBJECT,
    SAVE_STREAM, SEQUENCE_BASE_SIZE_ANSWER, SEQUENCE_SAVE_SIZE_ANSWER, START_GROUP_ANSWER,
    USES_BLOCKS_ANSWER, VT_FN,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{
    helpers::{AnimIdle, Animation},
    idle_save,
};

/// The save game's writer, reader and skip (`008579b0`, `008579e0`, `00857bd0`), the form id
/// write and read (`00857a10`, `00857aa0`), the block test (`00862110`), the record being
/// written or read (`004fd3c0`), the byte at +0x80 of the save (`008df040`), the buffer forms'
/// field write and read (`00865e50`, `00864980`) and the sequence's save size, save, load and
/// base size (`004efb10`, `004efb20`, `004efbc0`, `004efaa0`): none of them native.
const SAVE_WRITE: u32 = 0x0085_79b0;
const SAVE_READ: u32 = 0x0085_79e0;
const SAVE_SKIP: u32 = 0x0085_7bd0;
const SAVE_FORM_ID: u32 = 0x0085_7a10;
const LOAD_FORM_ID: u32 = 0x0085_7aa0;
const SAVE_USES_BLOCKS: u32 = 0x0086_2110;
const SAVE_RECORD_READ: u32 = 0x004f_d3c0;
const SAVE_BYTE_80: u32 = 0x008d_f040;
const SAVE_BUFFER_FIELD: u32 = 0x0086_5e50;
const LOAD_BUFFER_FIELD: u32 = 0x0086_4980;
const SEQUENCE_SAVE_SIZE: u32 = 0x004e_fb10;
const SEQUENCE_SAVE: u32 = 0x004e_fb20;
const SEQUENCE_LOAD: u32 = 0x004e_fbc0;
const SEQUENCE_SAVE_BASE_SIZE: u32 = 0x004e_faa0;

/// The cells past the runtime's: the reads the load stand-ins hand out, the map entry's two
/// answers and the actor's type name.
const READS_POINTER: u32 = CTRL + 0x60;
const READ_INDEX: u32 = CTRL + 0x64;
const ENTRY_SEQUENCE_ANSWER: u32 = CTRL + 0x68;
pub(super) const ENTRY_INDEX_ANSWER: u32 = CTRL + 0x6c;
const TYPE_NAME_ANSWER: u32 = CTRL + 0x70;
/// The diagnostics setting's byte, at the redirected setting object's +4.
pub(super) const DIAGNOSTICS_BYTE: u32 = 0x0123_4594;

/// Copies `size` bytes from `at` to the save's stream position, then moves the position.
pub(super) fn copy_to_stream(e: &mut Engine, save: u32, at: u32, size: u32) {
    let position = e.mem.u32(save + 0x14);
    for k in 0..size {
        e.mem.set_u8(position + k, e.mem.u8(at + k));
    }
    e.mem.set_u32(save + 0x14, position.wrapping_add(size));
}

/// Writes the low `size` bytes of the reads list's next words to `at` (a read of more than 4
/// bytes takes more than one word), then moves the save's position by `size`.
pub(super) fn take_from_stream(e: &mut Engine, save: u32, at: u32, size: u32) {
    let mut index = e.mem.u32(READ_INDEX);
    let base = e.mem.u32(READS_POINTER);
    let mut done = 0u32;
    while done < size {
        let word = e.mem.u32(base + 4 * index);
        index += 1;
        let take = (size - done).min(4);
        for k in 0..take {
            e.mem.set_u8(at + done + k, (word >> (8 * k)) as u8);
        }
        done += take;
    }
    e.mem.set_u32(READ_INDEX, index);
    let position = e.mem.u32(save + 0x14);
    e.mem.set_u32(save + 0x14, position.wrapping_add(size));
}

/// The world for the save tests: the base world, the save game's stream position, the reads list
/// and the save stand-ins.
pub(super) fn world_for(e: &mut Engine) {
    super::world_for(e);
    // The save game's object: its position word at +0x14 starts inside the stream's page.
    let save = e.mem.u32(SAVE_GAME_OBJECT);
    e.mem.set_u32(save + 0x14, SAVE_STREAM + 0x100);
    // The reads the load stand-ins hand out, empty until a test fills the list.
    let reads = e.mem.alloc(0x60);
    e.mem.set_u32(READS_POINTER, reads);
    e.mem.set_u32(READ_INDEX, 0);
    // The writer and the form id's write copy their bytes to the position and move it; the
    // reader and the form id's read take the next word the same way, the read answering whether
    // the id was found.
    e.register(SAVE_WRITE, |e, a| {
        log_call(e, SAVE_WRITE, &a);
        copy_to_stream(e, a[0], a[1], a[2]);
        ret(0)
    });
    e.register(SAVE_FORM_ID, |e, a| {
        log_call(e, SAVE_FORM_ID, &a);
        copy_to_stream(e, a[0], a[1], a[2]);
        ret(0)
    });
    e.register(SAVE_READ, |e, a| {
        log_call(e, SAVE_READ, &a);
        take_from_stream(e, a[0], a[1], a[2]);
        ret(0)
    });
    e.register(LOAD_FORM_ID, |e, a| {
        log_call(e, LOAD_FORM_ID, &a);
        take_from_stream(e, a[0], a[1], a[2]);
        ret(e.mem.u8(FORM_ID_FOUND) as u32)
    });
    // The skip moves the position; the block test, the record and the save's byte answer from
    // their cells.
    e.register(SAVE_SKIP, |e, a| {
        log_call(e, SAVE_SKIP, &a);
        let position = e.mem.u32(a[0] + 0x14);
        e.mem.set_u32(a[0] + 0x14, position.wrapping_add(a[1]));
        ret(0)
    });
    e.register(SAVE_USES_BLOCKS, |e, a| {
        log_call(e, SAVE_USES_BLOCKS, &a);
        ret(e.mem.u32(USES_BLOCKS_ANSWER))
    });
    e.register(SAVE_RECORD_READ, |e, a| {
        log_call(e, SAVE_RECORD_READ, &a);
        ret(e.mem.u32(RECORD_ANSWER))
    });
    e.register(SAVE_BYTE_80, |e, a| {
        log_call(e, SAVE_BYTE_80, &a);
        ret(e.mem.u32(BYTE_80_ANSWER))
    });
    // The buffer forms' field write only moves the buffer's position; the read takes the next
    // word as the fields' bytes.
    e.register(SAVE_BUFFER_FIELD, |e, a| {
        log_call(e, SAVE_BUFFER_FIELD, &a);
        let position = e.mem.u32(a[0] + 0x14);
        e.mem.set_u32(a[0] + 0x14, position.wrapping_add(a[2]));
        ret(0)
    });
    e.register(LOAD_BUFFER_FIELD, |e, a| {
        log_call(e, LOAD_BUFFER_FIELD, &a);
        take_from_stream(e, a[0], a[1], a[2]);
        ret(0)
    });
    // The sequence's own save, load, size and base size, logged.
    e.register(SEQUENCE_SAVE_SIZE, |e, a| {
        log_call(e, SEQUENCE_SAVE_SIZE, &a);
        ret(e.mem.u32(SEQUENCE_SAVE_SIZE_ANSWER))
    });
    e.register(SEQUENCE_SAVE, |e, a| {
        log_call(e, SEQUENCE_SAVE, &a);
        ret(0)
    });
    e.register(SEQUENCE_LOAD, |e, a| {
        log_call(e, SEQUENCE_LOAD, &a);
        ret(0)
    });
    e.register(SEQUENCE_SAVE_BASE_SIZE, |e, a| {
        log_call(e, SEQUENCE_SAVE_BASE_SIZE, &a);
        ret(e.mem.u32(SEQUENCE_BASE_SIZE_ANSWER))
    });
    // The map entry's two slots: the sequence it holds and the index of a sequence in it.
    e.register(VT_FN + 0x10, |e, a| {
        log_call(e, VT_FN + 0x10, &a);
        ret(e.mem.u32(ENTRY_SEQUENCE_ANSWER))
    });
    e.register(VT_FN + 0x18, |e, a| {
        log_call(e, VT_FN + 0x18, &a);
        ret(e.mem.u32(ENTRY_INDEX_ANSWER))
    });
    // The actor's type name slot.
    e.register(VT_FN + 0x130, |e, a| {
        log_call(e, VT_FN + 0x130, &a);
        ret(e.mem.u32(TYPE_NAME_ANSWER))
    });
}

/// The save game's object, its position started inside the stream's page.
pub(super) fn save_game_at(e: &mut Engine) -> u32 {
    let save = e.mem.u32(SAVE_GAME_OBJECT);
    e.mem.set_u32(save + 0x14, SAVE_STREAM + 0x100);
    save
}

/// Fills the reads list with `reads` and resets the index.
pub(super) fn reads(e: &mut Engine, list: &[u32]) {
    words(e, e.mem.u32(READS_POINTER), list);
    e.mem.set_u32(READ_INDEX, 0);
}

/// The map of 5 buckets (its vtable the executable's) holding one entry at `key`.
pub(super) fn map_at(e: &mut Engine, key: u32, entry: u32) -> u32 {
    const MAP_VTABLE: u32 = 0x0101_ded0;
    const SEQUENCE_MAP_SLOTS: [u32; 7] = [
        0x0049_c080,
        0x0049_c4c0,
        0x0069_1e50,
        0x0049_c4e0,
        0x0045_34f0,
        0x0048_6a90,
        0x0066_6050,
    ];
    words(e, MAP_VTABLE, &SEQUENCE_MAP_SLOTS);
    let buckets = 5u32;
    let map = dirty(e, 0x44);
    let table = e.mem.alloc(4 * buckets);
    words(e, map, &[MAP_VTABLE, buckets, table, 1]);
    let at = table + 4 * (key % buckets);
    let node = block(e, 0xc, &[0, key, entry]);
    e.mem.set_u32(at, node);
    map
}

/// The entry the map holds: a stand-in vtable, whose slots answer the two cells.
pub(super) fn entry_at(e: &mut Engine) -> u32 {
    let entry = dirty(e, 0x20);
    let vt = vtable(e, 0x20);
    e.mem.set_u32(entry, vt);
    entry
}

/// The KF model an idle holds: the group at +8, the two counts the releases move above their
/// destructor.
pub(super) fn kf_model_at(e: &mut Engine, group: u32) -> u32 {
    let kf = dirty(e, 0x20);
    e.mem.set_u32(kf + 8, group);
    e.mem.set_u32(kf + 0xc, 2);
    e.mem.set_u32(kf + 0x10, 2);
    kf
}

// ---- The buffer forms ----

/// Writes an idle's state, play type and section (the words at +0x8, +0xc and +0x14) to a
/// `BGSSaveGameBuffer`, each field its own call.
#[test]
fn save_buffer_writes_the_three_fields() {
    Diff::new(entry!(
        0x0049_7bc0,
        idle_save::idle_save_buffer(Ptr<AnimIdle>, Ptr, u32)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        let idle = idle_at(e, 2, 1, 0, 0);
        e.mem.set_u32(idle + 0x8, 0x1122_3344);
        e.mem.set_u32(idle + 0xc, 0x5566_7788);
        e.mem.set_u32(idle + 0x14, 0x99aa_bbcc);
        let buffer = dirty(e, 0x20);
        e.mem.set_u32(buffer + 0x14, SAVE_STREAM + 0x100);
        vec![idle, buffer, 0]
    })
    .run()
    .assert_same();
}

/// Reads an idle's state, play type and section from a `BGSLoadGameBuffer`: a state 0 becomes 1,
/// a state 2 with a KF model adds the idle's animation to the animation, a state 3 stays.
#[test]
fn load_buffer_reads_the_fields_and_starts_a_state_2_idle() {
    Diff::new(entry!(
        0x0049_7c10,
        idle_save::idle_load_buffer(Ptr<AnimIdle>, Ptr, Ptr<Animation>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world_for(e);
        save_game_at(e);
        let animation = animation_at(e);
        let idle = idle_at(e, 0, 0, 0, 0);
        let kf = match case.word(1) {
            0 => 0,
            _ => dirty(e, 0x20),
        };
        e.mem.set_u32(idle + 0x10, kf);
        reads(e, &[case.word(0), 0x5566_7788, 0x99aa_bbcc]);
        let buffer = dirty(e, 0x20);
        e.mem.set_u32(buffer + 0x14, SAVE_STREAM + 0x100);
        vec![idle, buffer, animation]
    })
    .run()
    .assert_same();
}

// ---- The size of an idle in a save ----

/// A null idle without blocks takes 4 bytes.
#[test]
fn size_of_a_null_idle_without_blocks() {
    Diff::new(entry!(
        0x0049_74c0,
        idle_save::idle_save_size_of(u32, Ptr<AnimIdle>) -> u16
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        vec![0, 0]
    })
    .run()
    .assert_same();
}

/// An idle with a form in a blocking save takes 4 bytes plus the block's 6, the form's 2 and the
/// state's 13.
#[test]
fn size_of_an_idle_with_a_form_and_blocks() {
    Diff::new(entry!(
        0x0049_74c0,
        idle_save::idle_save_size_of(u32, Ptr<AnimIdle>) -> u16
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        e.mem.set_u32(USES_BLOCKS_ANSWER, 1);
        let idle = idle_at(e, 1, 1, 0, 0);
        let form = dirty(e, 0x40);
        e.mem.set_u32(idle + 0x2c, form);
        vec![0, idle]
    })
    .run()
    .assert_same();
}

/// A held sequence adds its own size and the selector byte, and the diagnostics setting's log
/// with no record being written runs with the plain format.
#[test]
fn size_of_an_idle_with_a_sequence_logs_when_asked() {
    Diff::new(entry!(
        0x0049_74c0,
        idle_save::idle_save_size_of(u32, Ptr<AnimIdle>) -> u16
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        e.mem.set_u8(DIAGNOSTICS_BYTE, 1);
        e.mem.set_u32(SEQUENCE_SAVE_SIZE_ANSWER, 7);
        let sequence = dirty(e, 0x78);
        let idle = idle_at(e, 2, 1, sequence, 0);
        vec![0, idle]
    })
    .run()
    .assert_same();
}

// ---- The state's write and read ----

/// The bytes an idle's state takes: 13 without a sequence, its own size plus 1 more with one.
#[test]
fn save_size_counts_the_state_and_the_sequence() {
    Diff::new(entry!(
        0x0049_7100,
        idle_save::idle_save_size(Ptr<AnimIdle>) -> u16
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world_for(e);
        save_game_at(e);
        e.mem.set_u32(SEQUENCE_SAVE_SIZE_ANSWER, 7);
        let sequence = match case.word(0) {
            0 => 0,
            _ => dirty(e, 0x78),
        };
        vec![idle_at(e, 2, 1, sequence, 0)]
    })
    .run()
    .assert_same();
}

/// The animation's sequence map is the pointer at +0xdc.
#[test]
fn sequence_map_of_reads_the_map_pointer() {
    Diff::new(entry!(
        0x0049_7280,
        idle_save::sequence_map_of(Ptr<Animation>) -> Ptr
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world_for(e);
        let entry = entry_at(e);
        let map = match case.word(0) {
            0 => 0,
            _ => map_at(e, 5, entry),
        };
        let animation = dirty(e, 0x13c);
        e.mem.set_u32(animation + 0xdc, map);
        vec![animation]
    })
    .run()
    .assert_same();
}

/// A started blend's skip flag set on the animation, at +0x120.
#[test]
fn skip_next_blend_sets_the_flag() {
    Diff::new(entry!(
        0x0049_74a0,
        idle_save::skip_next_blend(Ptr<Animation>)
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

/// Writes an idle without a sequence: its state, play type and section, then the flag byte that
/// says it holds none. No map is asked.
#[test]
fn save_state_of_an_idle_without_a_sequence() {
    Diff::new(entry!(
        0x0049_7180,
        idle_save::idle_save_state(Ptr<AnimIdle>, f32, Ptr<Animation>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        vec![idle_at(e, 1, 1, 0, 0), 1.0f32.to_bits(), animation_at(e)]
    })
    .run()
    .assert_same();
}

/// Writes an idle with a sequence whose map entry is found: the selector byte is the index the
/// entry's slot 0x18 answers, then the sequence's own save runs.
#[test]
fn save_state_of_an_idle_with_a_sequence_and_an_entry() {
    Diff::new(entry!(
        0x0049_7180,
        idle_save::idle_save_state(Ptr<AnimIdle>, f32, Ptr<Animation>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        let group = block(e, 0x40, &[]);
        e.mem.set_u16(group + 0x10, 5);
        let sequence = dirty(e, 0x78);
        e.mem.set_u32(ENTRY_INDEX_ANSWER, 3);
        let animation = animation_at(e);
        let entry = entry_at(e);
        let map = map_at(e, 5, entry);
        e.mem.set_u32(animation + 0xdc, map);
        let idle = idle_at(e, 2, 1, sequence, 0);
        let kf = kf_model_at(e, group);
        e.mem.set_u32(idle + 0x10, kf);
        vec![idle, 1.0f32.to_bits(), animation]
    })
    .run()
    .assert_same();
}

/// Writes an idle with a sequence whose map has no entry for its group: the selector byte stays
/// 0xff, the sequence's own save still runs.
#[test]
fn save_state_of_an_idle_without_an_entry() {
    Diff::new(entry!(
        0x0049_7180,
        idle_save::idle_save_state(Ptr<AnimIdle>, f32, Ptr<Animation>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        let group = block(e, 0x40, &[]);
        e.mem.set_u16(group + 0x10, 5);
        let animation = animation_at(e);
        let entry = entry_at(e);
        // The map only holds a different key, so the lookup for the group's 5 misses.
        let map = map_at(e, 7, entry);
        e.mem.set_u32(animation + 0xdc, map);
        let sequence = dirty(e, 0x78);
        let idle = idle_at(e, 2, 1, sequence, 0);
        let kf = kf_model_at(e, group);
        e.mem.set_u32(idle + 0x10, kf);
        vec![idle, 1.0f32.to_bits(), animation]
    })
    .run()
    .assert_same();
}

/// Reads an idle's state when the save holds no sequence: a state 0 becomes 1.
#[test]
fn load_state_without_a_sequence_leaves_a_state_0_idle_loaded() {
    Diff::new(entry!(
        0x0049_72a0,
        idle_save::idle_load_state(Ptr<AnimIdle>, f32, Ptr<Animation>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        reads(e, &[0, 0x5566_7788, 0x99aa_bbcc, 0]);
        vec![idle_at(e, 0, 0, 0, 0), 1.0f32.to_bits(), animation_at(e)]
    })
    .run()
    .assert_same();
}

/// Reads an idle with a sequence in the save while the animation's add fails: the state stays,
/// the sequence's bytes are skipped by the base size.
#[test]
fn load_state_skips_the_sequence_bytes_when_the_add_fails() {
    Diff::new(entry!(
        0x0049_72a0,
        idle_save::idle_load_state(Ptr<AnimIdle>, f32, Ptr<Animation>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        e.mem.set_u32(SEQUENCE_BASE_SIZE_ANSWER, 8);
        reads(e, &[1, 0x5566_7788, 0x99aa_bbcc, 1, 0]);
        vec![idle_at(e, 1, 0, 0, 0), 1.0f32.to_bits(), animation_at(e)]
    })
    .run()
    .assert_same();
}

/// Reads an idle in state 2 whose add succeeds: the animation skips its next blend, the entry's
/// sequence starts in the idle's section and the started one is kept.
#[test]
fn load_state_in_state_2_starts_the_entrys_sequence() {
    Diff::new(entry!(
        0x0049_72a0,
        idle_save::idle_load_state(Ptr<AnimIdle>, f32, Ptr<Animation>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        let group = block(e, 0x40, &[]);
        e.mem.set_u16(group + 0x10, 5);
        e.mem.set_u32(SEQUENCE_BASE_SIZE_ANSWER, 8);
        e.mem.set_u32(ADD_ANIMATION_ANSWER, 1);
        let started = dirty(e, 0x78);
        e.mem.set_u32(START_GROUP_ANSWER, started);
        let animation = animation_at(e);
        let entry = entry_at(e);
        let map = map_at(e, 5, entry);
        e.mem.set_u32(animation + 0xdc, map);
        let idle = idle_at(e, 2, 1, 0, 0);
        let kf = kf_model_at(e, group);
        e.mem.set_u32(idle + 0x10, kf);
        reads(e, &[2, 0x5566_7788, 0x99aa_bbcc, 1, 1]);
        vec![idle, 1.0f32.to_bits(), animation]
    })
    .run()
    .assert_same();
}

/// Reads an idle in state 3 whose add succeeds: the entry's sequence is kept without a start.
#[test]
fn load_state_in_state_3_keeps_the_entrys_sequence() {
    Diff::new(entry!(
        0x0049_72a0,
        idle_save::idle_load_state(Ptr<AnimIdle>, f32, Ptr<Animation>)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        let group = block(e, 0x40, &[]);
        e.mem.set_u16(group + 0x10, 5);
        e.mem.set_u32(SEQUENCE_BASE_SIZE_ANSWER, 8);
        e.mem.set_u32(ADD_ANIMATION_ANSWER, 1);
        let kept = dirty(e, 0x78);
        e.mem.set_u32(ENTRY_SEQUENCE_ANSWER, kept);
        let animation = animation_at(e);
        let entry = entry_at(e);
        let map = map_at(e, 5, entry);
        e.mem.set_u32(animation + 0xdc, map);
        let idle = idle_at(e, 3, 1, 0, 0);
        let kf = kf_model_at(e, group);
        e.mem.set_u32(idle + 0x10, kf);
        reads(e, &[3, 0x5566_7788, 0x99aa_bbcc, 1, 0]);
        vec![idle, 1.0f32.to_bits(), animation]
    })
    .run()
    .assert_same();
}

// ---- The whole idle's save ----

/// Without blocks and without a form, only the form id's zero travels.
#[test]
fn save_of_an_idle_without_a_form_or_blocks() {
    Diff::new(entry!(
        0x0049_75e0,
        idle_save::idle_save(u32, Ptr<AnimIdle>, Ptr<Animation>, f32)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        vec![0, idle_at(e, 1, 1, 0, 0), animation_at(e), 1.0f32.to_bits()]
    })
    .run()
    .assert_same();
}

/// In a block with the diagnostics setting on, an idle with a form writes the tag, the length
/// that the end patches, the form id, its size and its state, and logs the bytes written.
#[test]
fn save_of_an_idle_with_a_form_in_a_block_logs_the_size() {
    Diff::new(entry!(
        0x0049_75e0,
        idle_save::idle_save(u32, Ptr<AnimIdle>, Ptr<Animation>, f32)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        e.mem.set_u32(USES_BLOCKS_ANSWER, 1);
        e.mem.set_u8(DIAGNOSTICS_BYTE, 1);
        let form = dirty(e, 0x40);
        e.mem.set_u32(form + 0xc, 0x0002_0123);
        let idle = idle_at(e, 1, 1, 0, 0);
        e.mem.set_u32(idle + 0x2c, form);
        vec![0, idle, animation_at(e), 1.0f32.to_bits()]
    })
    .run()
    .assert_same();
}

/// A held sequence adds the selector byte and the sequence's own save to the block.
#[test]
fn save_of_an_idle_with_a_sequence_and_an_entry() {
    Diff::new(entry!(
        0x0049_75e0,
        idle_save::idle_save(u32, Ptr<AnimIdle>, Ptr<Animation>, f32)
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        e.mem.set_u32(USES_BLOCKS_ANSWER, 1);
        let group = block(e, 0x40, &[]);
        e.mem.set_u16(group + 0x10, 5);
        let sequence = dirty(e, 0x78);
        e.mem.set_u32(ENTRY_INDEX_ANSWER, 3);
        let animation = animation_at(e);
        let entry = entry_at(e);
        let map = map_at(e, 5, entry);
        e.mem.set_u32(animation + 0xdc, map);
        let idle = idle_at(e, 2, 1, sequence, 0);
        let kf = kf_model_at(e, group);
        e.mem.set_u32(idle + 0x10, kf);
        let form = dirty(e, 0x40);
        e.mem.set_u32(form + 0xc, 0x0002_0123);
        e.mem.set_u32(idle + 0x2c, form);
        vec![0, idle, animation, 1.0f32.to_bits()]
    })
    .run()
    .assert_same();
}

// ---- The whole idle's load ----

/// A save without an idle in it loads nothing and returns 0.
#[test]
fn load_of_a_save_without_an_idle() {
    Diff::new(entry!(
        0x0049_77e0,
        idle_save::idle_load(Ptr, Ptr<Animation>, f32) -> Ptr
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        reads(e, &[0]);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        vec![actor, animation, 1.0f32.to_bits()]
    })
    .run()
    .assert_same();
}

/// A form id that finds no form logs the actor's type name and skips the idle's bytes.
#[test]
fn load_of_an_unknown_form_logs_and_skips() {
    Diff::new(entry!(
        0x0049_77e0,
        idle_save::idle_load(Ptr, Ptr<Animation>, f32) -> Ptr
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        save_game_at(e);
        e.mem.set_u32(FORM_ID_FOUND, 1);
        reads(e, &[0x0002_0123, 0x20]);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        vec![actor, animation, 1.0f32.to_bits()]
    })
    .run()
    .assert_same();
}

/// A block's tag is checked when blocks are in use (a wrong one logs the save's version) and the
/// block's length is checked at the end (the same here, so nothing logs).
#[test]
fn load_of_a_block_checks_its_tag_and_length() {
    Diff::new(entry!(
        0x0049_77e0,
        idle_save::idle_load(Ptr, Ptr<Animation>, f32) -> Ptr
    ))
    .runtime()
    .inputs(&[Input::Of(&[0x424c_4f4b, 0xdead_beef])])
    .setup(|e, case| {
        world_for(e);
        save_game_at(e);
        e.mem.set_u32(USES_BLOCKS_ANSWER, 1);
        e.mem.set_u32(BYTE_80_ANSWER, 0x40);
        reads(e, &[case.word(0), 6, 0]);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        vec![actor, animation, 1.0f32.to_bits()]
    })
    .run()
    .assert_same();
}
