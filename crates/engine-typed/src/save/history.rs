//! `BGSSaveLoadHistory` (`fallout_misc/bgssaveloadhistory.rs`): the note list's construction and
//! destruction, adding a formatted note (with its variable-argument entry), saving and loading it,
//! rewinding it and merging another history.
//!
//! Each function keeps the translation's body and call structure. Integer and pointer work only:
//! every function is exact.

use super::misc_small;
use super::FAMILY;
use engine_core::abi::{AbiFn, Ret};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::types::BSSimpleArray;
use engine_core::{args, entry, typed_call, Engine};

/// The array's base constructor and destructor.
const ARRAY_BASE_CONSTRUCT: u32 = 0x0082_2600;
const ARRAY_BASE_DESTRUCT: u32 = 0x0082_2630;
/// Sets the array's reserved size.
const ARRAY_SET_RESERVED_SIZE: u32 = 0x0084_b5c0;
/// `SetSize(this, 0, 0)` empties the array.
const ARRAY_SET_SIZE: u32 = 0x006f_2290;
/// Appends the word at the pointer it is given, answers its index.
const ARRAY_ADD: u32 = 0x007c_b2e0;
/// `(this, index, count)` removes `count` items from `index`.
const ARRAY_MOVE_ITEMS: u32 = 0x009a_4320;
/// The array's size getter.
const ARRAY_SIZE_OV2: u32 = 0x0062_0b80;
/// The address of element `index`.
const ARRAY_ELEMENT: u32 = 0x006a_7ad0;
/// `operator new` / `operator delete`.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `vsprintf`-style `(buffer, format, argument list)`, cdecl.
const FORMAT_LIST: u32 = 0x0040_7000;
/// `strcpy_s`-style `(destination, size, source)`, cdecl.
const COPY_STRING: u32 = 0x0040_6d30;
/// The value byte of a setting object.
const SETTING_VALUE: u32 = 0x0040_8d60;
/// The setting `AddNoteVarArgs` consults.
const NOTES_ENABLED_SETTING: u32 = 0x011d_e0a4;
/// Size of the note buffer.
const NOTE_BUFFER_SIZE: u32 = 1024;

/// `BGSSaveGameBuffer` constructor, destructor, `Save`, `SaveData` and `SaveString`.
const SAVE_BUFFER_CONSTRUCT: u32 = 0x0086_5bd0;
const SAVE_BUFFER_DESTRUCT: u32 = 0x0086_5c10;
const SAVE_BUFFER_SAVE: u32 = 0x0086_5c40;
const SAVE_BUFFER_SAVE_DATA: u32 = 0x0086_5e50;
const SAVE_BUFFER_SAVE_STRING: u32 = 0x0086_5e70;
/// Size of the save buffer on the stack.
const SAVE_BUFFER_SIZE: u32 = 0x18;
/// `BGSLoadGameBuffer` constructor, destructor, `Load`, `LoadGameData` and `LoadString`.
const LOAD_BUFFER_CONSTRUCT: u32 = 0x0086_46b0;
const LOAD_BUFFER_DESTRUCT: u32 = 0x0086_46f0;
const LOAD_BUFFER_LOAD: u32 = 0x0086_4740;
const LOAD_BUFFER_LOAD_DATA: u32 = 0x0086_4980;
const LOAD_BUFFER_LOAD_STRING: u32 = 0x0086_49a0;
/// Size of the load buffer on the stack.
const LOAD_BUFFER_SIZE: u32 = 0x10;

/// Copies the variable-argument words into game memory as the `va_list`, runs `body` with its
/// address and frees it.
fn with_va_list<R>(e: &mut Engine, words: &[u32], body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    let list = e.mem.alloc(4 * words.len().max(1) as u32);
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(list + 4 * i as u32, *word);
    }
    let result = body(e, list);
    e.mem.free(list);
    result
}

// Typed from 0084ded0
/// `BGSSaveLoadHistory::BGSSaveLoadHistory` (Xbox PDB): constructs the array and reserves room
/// for 0x40 notes.
pub fn bgs_save_load_history_construct(
    e: &mut Engine,
    this: Ptr<BSSimpleArray>,
) -> Ptr<BSSimpleArray> {
    e.call(ARRAY_BASE_CONSTRUCT, &args![this]);
    e.call(ARRAY_SET_RESERVED_SIZE, &args![this, 0x40u32]);
    this
}

// Typed from 0084df90
/// Frees every note string and empties the array with `SetSize(0, 0)`.
pub fn fn_0084df90(e: &mut Engine, this: Ptr<BSSimpleArray>) {
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) {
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
pub fn bgs_save_load_history_destruct(e: &mut Engine, this: Ptr<BSSimpleArray>) {
    typed_call!(FAMILY, 0x0084_df90, fn_0084df90(e, this));
    e.call(ARRAY_BASE_DESTRUCT, &args![this]);
}

// Typed from 0084e020
/// `BGSSaveLoadHistory::AddNoteVarArgs` (Xbox PDB): when the notes setting is on, formats
/// `format` with the argument list `list` and appends a heap copy of the text.
pub fn bgs_save_load_history_add_note_var_args(
    e: &mut Engine,
    this: Ptr<BSSimpleArray>,
    format: u32,
    list: u32,
) {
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
/// `BGSSaveLoadHistory::AddNote` (Xbox PDB): hands `format` and the argument words' address to
/// the variable-argument note adder. Registered as `this`, the format, then any number of
/// argument words.
pub fn bgs_save_load_history_add_note(e: &mut Engine, words: &[u32]) -> Ret {
    assert!(
        words.len() >= 2,
        "AddNote needs this and the format, got {} words",
        words.len()
    );
    let this = Ptr::new(words[0]);
    let format = words[1];
    with_va_list(e, &words[2..], |e, list| {
        typed_call!(
            FAMILY,
            0x0084_e020,
            bgs_save_load_history_add_note_var_args(e, this, format, list)
        )
    });
    Ret::default()
}

// Typed from 0084e0d0
/// `BGSSaveLoadHistory::Save` (Xbox PDB): writes the note count and each note string through a
/// save buffer local, then saves the buffer into `file`.
pub fn bgs_save_load_history_save(e: &mut Engine, this: Ptr<BSSimpleArray>, file: Ptr) {
    e.with_stack(SAVE_BUFFER_SIZE, |e, buffer| {
        e.call(SAVE_BUFFER_CONSTRUCT, &args![buffer]);
        e.with_stack(4, |e, count| {
            let size = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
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
/// `BGSSaveLoadHistory::Load` (Xbox PDB): loads `file` into a load buffer local, reads the note
/// count and appends each loaded string to the notes.
pub fn bgs_save_load_history_load(e: &mut Engine, this: Ptr<BSSimpleArray>, file: Ptr) {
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
/// `BGSSaveLoadHistory::Rewind` (Xbox PDB): when `index` is below the note count, frees the
/// notes from `index` on and removes them from the array.
pub fn bgs_save_load_history_rewind(e: &mut Engine, this: Ptr<BSSimpleArray>, index: u32) {
    let count = e.call(ARRAY_SIZE_OV2, &args![this]).u32();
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
/// `BGSSaveLoadHistory::AddHistory` (Xbox PDB): adds each note of `other` to this history
/// through `AddNote` as the format string with no arguments.
pub fn bgs_save_load_history_add_history(
    e: &mut Engine,
    this: Ptr<BSSimpleArray>,
    other: Ptr<BSSimpleArray>,
) {
    let count = e.call(ARRAY_SIZE_OV2, &args![other]).u32();
    for index in 0..count {
        let note = typed_call!(
            FAMILY,
            0x0084_e320,
            misc_small::fn_0084e320(e, Ptr::new(other.addr()), index)
        );
        // As the translation's `AddNote` helper: an empty argument list, then the
        // variable-argument adder by address.
        with_va_list(e, &[], |e, list| {
            typed_call!(
                FAMILY,
                0x0084_e020,
                bgs_save_load_history_add_note_var_args(e, this, note, list)
            )
        });
    }
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0084_ded0,
            bgs_save_load_history_construct(Ptr<BSSimpleArray>) -> Ptr<BSSimpleArray>
        ),
        entry!(
            0x0084_df30,
            bgs_save_load_history_destruct(Ptr<BSSimpleArray>)
        ),
        entry!(0x0084_df90, fn_0084df90(Ptr<BSSimpleArray>)),
        (0x0084_dff0, bgs_save_load_history_add_note as AbiFn),
        entry!(
            0x0084_e020,
            bgs_save_load_history_add_note_var_args(Ptr<BSSimpleArray>, u32, u32)
        ),
        entry!(
            0x0084_e0d0,
            bgs_save_load_history_save(Ptr<BSSimpleArray>, Ptr)
        ),
        entry!(
            0x0084_e190,
            bgs_save_load_history_load(Ptr<BSSimpleArray>, Ptr)
        ),
        entry!(
            0x0084_e250,
            bgs_save_load_history_rewind(Ptr<BSSimpleArray>, u32)
        ),
        entry!(
            0x0084_e2c0,
            bgs_save_load_history_add_history(Ptr<BSSimpleArray>, Ptr<BSSimpleArray>)
        ),
    ]
}
