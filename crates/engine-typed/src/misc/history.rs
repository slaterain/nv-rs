//! `BGSSaveLoadHistory` (Xbox PDB, 0x10 bytes): one member, `Notes`, a `BSSimpleArray<char *>`
//! at offset 0. Each note is a heap string the history owns.

use super::runs::fn_0084e320;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ret};

/// `00822600` / `00822630`: the array's base constructor and destructor.
const ARRAY_BASE_CONSTRUCT: u32 = 0x0082_2600;
const ARRAY_BASE_DESTRUCT: u32 = 0x0082_2630;
/// `0084b5c0`: the array's reserved-size setter.
const ARRAY_SET_RESERVED_SIZE: u32 = 0x0084_b5c0;
/// `006f2290`: the array's `SetSize`: `SetSize(this, 0, 0)` empties it.
const ARRAY_SET_SIZE: u32 = 0x006f_2290;
/// `007cb2e0`: appends the word at the pointer it is given, answering its index.
const ARRAY_ADD: u32 = 0x007c_b2e0;
/// `009a4320`: removes `count` items from `index`.
const ARRAY_MOVE_ITEMS: u32 = 0x009a_4320;
/// `00620b80`: the array's size at +8.
const ARRAY_SIZE: u32 = 0x0062_0b80;
/// `006a7ad0`: the address of element `index` (buffer at +4, 4 bytes each).
const ARRAY_ELEMENT: u32 = 0x006a_7ad0;
/// `0044ddc0`: the array's size at +8, as a word.
const ARRAY_SIZE_WORD: u32 = 0x0044_ddc0;
/// `00401000` / `00401030`: operator new / operator delete.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `00407000`: `vsprintf`-style `(buffer, format, argument list)`, answering the length.
const FORMAT_LIST: u32 = 0x0040_7000;
/// `00406d30`: `strcpy_s`-style `(destination, size, source)`.
const COPY_STRING: u32 = 0x0040_6d30;
/// `00408d60`: the address of the setting's value byte.
const SETTING_VALUE: u32 = 0x0040_8d60;
/// The setting `AddNoteVarArgs` consults (`011de0a4`): notes are recorded while its byte is set.
const NOTES_ENABLED_SETTING: u32 = 0x011d_e0a4;
/// Size of the stack buffer the note is formatted into.
const NOTE_BUFFER_SIZE: u32 = 1024;

/// `BGSSaveGameBuffer`'s constructor, destructor, `Save`, `SaveGameData` and `SaveString`.
const SAVE_BUFFER_CONSTRUCT: u32 = 0x0086_5bd0;
const SAVE_BUFFER_DESTRUCT: u32 = 0x0086_5c10;
const SAVE_BUFFER_SAVE: u32 = 0x0086_5c40;
const SAVE_BUFFER_SAVE_DATA: u32 = 0x0086_5e50;
const SAVE_BUFFER_SAVE_STRING: u32 = 0x0086_5e70;
/// Size of the `BGSSaveGameBuffer` the exe keeps on its stack.
const SAVE_BUFFER_SIZE: u32 = 0x18;
/// `BGSLoadGameBuffer`'s constructor, destructor, `Load`, `LoadGameData` and `LoadString`.
const LOAD_BUFFER_CONSTRUCT: u32 = 0x0086_46b0;
const LOAD_BUFFER_DESTRUCT: u32 = 0x0086_46f0;
const LOAD_BUFFER_LOAD: u32 = 0x0086_4740;
const LOAD_BUFFER_LOAD_DATA: u32 = 0x0086_4980;
const LOAD_BUFFER_LOAD_STRING: u32 = 0x0086_49a0;
/// Size of the `BGSLoadGameBuffer` the exe keeps on its stack.
const LOAD_BUFFER_SIZE: u32 = 0x10;

// Typed from 0084ded0
/// `BGSSaveLoadHistory::BGSSaveLoadHistory` (Xbox PDB): constructs the array and reserves room
/// for 0x40 notes.
pub fn bgs_save_load_history_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(ARRAY_BASE_CONSTRUCT, &args![this]);
    e.call(ARRAY_SET_RESERVED_SIZE, &args![this, 0x40u32]);
    this
}

// Typed from 0084df90
/// Frees every note string (the array size is re-read each time round) and empties the array
/// with `SetSize(0, 0)`.
pub fn fn_0084df90(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < e.call(ARRAY_SIZE_WORD, &args![this]).u32() {
        let slot = e.call(ARRAY_ELEMENT, &args![this, index]).u32();
        let note = e.mem.u32(slot);
        e.call(OPERATOR_DELETE, &args![note]);
        index += 1;
    }
    e.call(ARRAY_SET_SIZE, &args![this, 0u32, 0u32]);
}

// Typed from 0084df30
/// `BGSSaveLoadHistory::~BGSSaveLoadHistory`: frees the notes, then runs the array's base
/// destructor.
pub fn bgs_save_load_history_destruct(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0084_df90, fn_0084df90(e, this));
    e.call(ARRAY_BASE_DESTRUCT, &args![this]);
}

// Typed from 0084e020
/// `BGSSaveLoadHistory::AddNoteVarArgs` (`__thiscall`, two stack words): when the setting at
/// `011de0a4` is on, formats `format` with the argument list `list` into a 1024-byte buffer and,
/// if that produced text, appends a heap copy of it to the notes.
pub fn bgs_save_load_history_add_note_var_args(e: &mut Engine, this: Ptr, format: u32, list: u32) {
    let enabled = e.call(SETTING_VALUE, &args![NOTES_ENABLED_SETTING]).u32();
    if e.mem.u8(enabled) == 0 {
        return;
    }
    e.with_stack(NOTE_BUFFER_SIZE, |e, buffer| {
        let length = e.call(FORMAT_LIST, &args![buffer, format, list]).i32();
        if length > 0 {
            let size = (length + 1) as u32;
            let note = e.call(OPERATOR_NEW, &args![size]).u32();
            e.call(COPY_STRING, &args![note, size, buffer]);
            e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), note);
                e.call(ARRAY_ADD, &args![this, local]);
            });
        }
    });
}

// Typed from 0084dff0
/// `BGSSaveLoadHistory::AddNote` (cdecl with variable arguments): hands `format` and the
/// address of the argument words to `0084e020`.
fn add_note(e: &mut Engine, this: Ptr, format: u32, arguments: &[u32]) {
    let count = u32::try_from(arguments.len().max(1)).unwrap_or(u32::MAX);
    let list = e.mem.alloc(4 * count);
    for (i, word) in arguments.iter().enumerate() {
        e.mem
            .set_u32(list + 4 * u32::try_from(i).unwrap_or(u32::MAX), *word);
    }
    typed_call!(
        FAMILY,
        0x0084_e020,
        bgs_save_load_history_add_note_var_args(e, this, format, list)
    );
    e.mem.free(list);
}

/// Registered form of [`add_note`]: `this`, the format, then any number of argument words.
pub fn add_note_entry(e: &mut Engine, words: &[u32]) -> Ret {
    assert!(
        words.len() >= 2,
        "AddNote needs this and the format, got {} words",
        words.len()
    );
    add_note(e, Ptr::new(words[0]), words[1], &words[2..]);
    Ret::default()
}

// Typed from 0084e0d0
/// `BGSSaveLoadHistory::Save` (`__thiscall`, one stack word): writes the note count (4 bytes)
/// and each note string through a `BGSSaveGameBuffer` local, then saves the buffer into `file`.
pub fn bgs_save_load_history_save(e: &mut Engine, this: Ptr, file: Ptr) {
    e.with_stack(SAVE_BUFFER_SIZE, |e, buffer| {
        e.call(SAVE_BUFFER_CONSTRUCT, &args![buffer]);
        e.with_stack(4, |e, count| {
            let size = e.call(ARRAY_SIZE_WORD, &args![this]).u32();
            e.mem.set_u32(count.addr(), size);
            e.call(SAVE_BUFFER_SAVE_DATA, &args![buffer, count, 4u32, 0u32]);
            let mut index = 0u32;
            while index < e.mem.u32(count.addr()) {
                let slot = e.call(ARRAY_ELEMENT, &args![this, index]).u32();
                let note = e.mem.u32(slot);
                e.call(SAVE_BUFFER_SAVE_STRING, &args![buffer, note, 0u32]);
                index += 1;
            }
        });
        e.call(SAVE_BUFFER_SAVE, &args![buffer, file]);
        e.call(SAVE_BUFFER_DESTRUCT, &args![buffer]);
    });
}

// Typed from 0084e190
/// `BGSSaveLoadHistory::Load` (`__thiscall`, one stack word): loads `file` into a
/// `BGSLoadGameBuffer` local, reads the note count (4 bytes) and appends each loaded string.
pub fn bgs_save_load_history_load(e: &mut Engine, this: Ptr, file: Ptr) {
    e.with_stack(LOAD_BUFFER_SIZE, |e, buffer| {
        e.call(LOAD_BUFFER_CONSTRUCT, &args![buffer]);
        e.call(LOAD_BUFFER_LOAD, &args![buffer, file]);
        e.with_stack(4, |e, count| {
            e.call(LOAD_BUFFER_LOAD_DATA, &args![buffer, count, 4u32]);
            let mut index = 0u32;
            while index < e.mem.u32(count.addr()) {
                let note = e.call(LOAD_BUFFER_LOAD_STRING, &args![buffer, 0u32]).u32();
                e.with_stack(4, |e, local| {
                    e.mem.set_u32(local.addr(), note);
                    e.call(ARRAY_ADD, &args![this, local]);
                });
                index += 1;
            }
        });
        e.call(LOAD_BUFFER_DESTRUCT, &args![buffer]);
    });
}

// Typed from 0084e250
/// `BGSSaveLoadHistory::Rewind` (`__thiscall`, one stack word): when `index` is below the note
/// count, frees the notes from `index` on and removes them from the array.
pub fn bgs_save_load_history_rewind(e: &mut Engine, this: Ptr, index: u32) {
    let count = e.call(ARRAY_SIZE, &args![this]).u32();
    if index >= count {
        return;
    }
    for note_index in index..count {
        let slot = e.call(ARRAY_ELEMENT, &args![this, note_index]).u32();
        let note = e.mem.u32(slot);
        e.call(OPERATOR_DELETE, &args![note]);
    }
    e.call(ARRAY_MOVE_ITEMS, &args![this, index, count - index]);
}

// Typed from 0084e2c0
/// `BGSSaveLoadHistory::AddHistory` (`__thiscall`, one stack word): adds each note of the
/// history `other` to this one through `AddNote`, as the format string with no arguments.
pub fn bgs_save_load_history_add_history(e: &mut Engine, this: Ptr, other: Ptr) {
    let count = e.call(ARRAY_SIZE, &args![other]).u32();
    for index in 0..count {
        let note = typed_call!(FAMILY, 0x0084_e320, fn_0084e320(e, other, index));
        add_note(e, this, note, &[]);
    }
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0084_ded0,
            bgs_save_load_history_construct(Ptr) -> Ptr
        ),
        entry!(0x0084_df30, bgs_save_load_history_destruct(Ptr)),
        entry!(0x0084_df90, fn_0084df90(Ptr)),
        (0x0084_dff0, add_note_entry as AbiFn),
        entry!(
            0x0084_e020,
            bgs_save_load_history_add_note_var_args(Ptr, u32, u32)
        ),
        entry!(0x0084_e0d0, bgs_save_load_history_save(Ptr, Ptr)),
        entry!(0x0084_e190, bgs_save_load_history_load(Ptr, Ptr)),
        entry!(0x0084_e250, bgs_save_load_history_rewind(Ptr, u32)),
        entry!(0x0084_e2c0, bgs_save_load_history_add_history(Ptr, Ptr)),
    ]
}
