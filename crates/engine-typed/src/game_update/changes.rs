//! The change flags: a form's change recorded in the save game's changes map, which every
//! reference's change mark (`TESObjectREFR::MarkAsModified`) reaches, many times a frame from the
//! animation step, the scripts and the player. See the family's documentation ([`super`]) for what
//! is done in place and what stays by address.
//!
//! - `BGSSaveLoadGame::AddChange` (`0084a690`): when the change is recorded (`0084a620`: the game
//!   recording, `00570f00` / `00462480` / `00570f40`, or the change forced; the form not temporary,
//!   `004077c0`; a deleted form's id not a dynamic one), its flags are added to the form's entry of
//!   the changes map (`008457b0`, the bits or-ed in by `00841100`).

use super::FAMILY;
use engine_core::{args, typed_call, Engine};

/// The save and load game's changes map (its first word).
const CHANGES_MAP: u32 = 0;
/// A form's flags (+8: temporary 0x4000, read as `004077c0` does; deleted 0x20, `00440d80` in place)
/// and its id (+0xc, `0084e3a0` in place).
const FORM_FLAGS: u32 = 8;
const FORM_TEMPORARY: u32 = 0x4000;
const FORM_DELETED: u32 = 0x20;
const FORM_ID: u32 = 0xc;
/// The data handler and its dynamic form id test (`00469860`, by address).
const DATA_HANDLER: u32 = 0x011c_3f2c;
const IS_DYNAMIC_FORM_ID: u32 = 0x0046_9860;
/// The changes map's lookup (`009a4250`), a new entry (`operator new(8)` and `00845880`) and its
/// insertion (`00844700`): by address.
const MAP_LOOKUP: u32 = 0x009a_4250;
const OPERATOR_NEW: u32 = 0x0040_1000;
const RECORD_SIZE: u32 = 8;
const RECORD_NEW: u32 = 0x0084_5880;
const MAP_INSERT: u32 = 0x0084_4700;
/// An entry's word +4: when set, the entry takes no more flags.
const RECORD_CLOSED: u32 = 4;
/// The thread block's flag word (+0x294; bit 0 while the thread loads) and the object's word +0x244
/// (bit 0 stops the recording).
const TLS_FLAG_WORD: u32 = 0x294;
const OBJECT_FLAGS_244: u32 = 0x244;

// Typed from 0084a690
/// `BGSSaveLoadGame::AddChange` (`thiscall(save_load, form, flags, force)`): when the change is
/// recorded, `flags` are added to the form's entry of the changes map.
pub fn add_change(e: &mut Engine, save_load: u32, form: u32, flags: u32, force: bool) {
    if typed_call!(
        FAMILY,
        0x0084_a620,
        change_recorded(e, save_load, form, force)
    ) {
        let id = e.mem.u32(form.wrapping_add(FORM_ID));
        let map = e.mem.u32(save_load.wrapping_add(CHANGES_MAP));
        typed_call!(FAMILY, 0x0084_57b0, add_change_flags(e, map, id, flags));
    }
}

// Typed from 0084a620
/// Whether a change of `form` is recorded (`thiscall(save_load, form, force)`): the game recording
/// (`00570f00`) or `force`, the form not temporary, and a deleted form's id not a dynamic one.
pub fn change_recorded(e: &mut Engine, save_load: u32, form: u32, force: bool) -> bool {
    if !typed_call!(FAMILY, 0x0057_0f00, game_recording(e, save_load)) && !force {
        return false;
    }
    if typed_call!(FAMILY, 0x0040_77c0, form_temporary(e, form)) {
        return false;
    }
    let id = e.mem.u32(form.wrapping_add(FORM_ID));
    if e.mem.u32(form.wrapping_add(FORM_FLAGS)) & FORM_DELETED != 0 {
        let handler = e.mem.u32(DATA_HANDLER);
        if e.call(IS_DYNAMIC_FORM_ID, &args![handler, id]).bool() {
            return false;
        }
    }
    true
}

// Typed from 008457b0
/// `BGSSaveLoadChangesMap::AddChangeFlags` (`thiscall(map, key, flags)`): the key's entry (made and
/// inserted when there is none) takes the flags, unless it is closed (its word +4 set).
pub fn add_change_flags(e: &mut Engine, map: u32, key: u32, flags: u32) {
    let mut record = e.call(MAP_LOOKUP, &args![map, key]).u32();
    if record == 0 {
        let memory = e.call(OPERATOR_NEW, &args![RECORD_SIZE]).u32();
        record = if memory == 0 {
            0
        } else {
            e.call(RECORD_NEW, &args![memory]).u32()
        };
        e.call(MAP_INSERT, &args![map, key, record]);
    } else if e.mem.u32(record.wrapping_add(RECORD_CLOSED)) != 0 {
        return;
    }
    typed_call!(FAMILY, 0x0084_1100, or_bits(e, record, flags));
}

// Typed from 00841100
/// `bits` or-ed into the first word at `this`.
pub fn or_bits(e: &mut Engine, this: u32, bits: u32) {
    let value = e.mem.u32(this) | bits;
    e.mem.set_u32(this, value);
}

// Typed from 00570f00
/// Whether the game records changes: the thread not loading (`00462480`) and the object's bit 0 of
/// +0x244 clear (`00570f40`).
pub fn game_recording(e: &mut Engine, this: u32) -> bool {
    typed_call!(FAMILY, 0x0046_2480, thread_not_loading(e, this))
        && typed_call!(FAMILY, 0x0057_0f40, flag_244_clear(e, this))
}

// Typed from 00570f40
/// Whether bit 0 of the word +0x244 is clear.
pub fn flag_244_clear(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(this.wrapping_add(OBJECT_FLAGS_244)) & 1 == 0
}

// Typed from 00462480
/// Whether the thread is not loading: bit 0 of its thread block's word +0x294 clear (the object
/// unread).
pub fn thread_not_loading(e: &mut Engine, _this: u32) -> bool {
    let word = e.tls().wrapping_add(TLS_FLAG_WORD);
    e.mem.u32(word) & 1 == 0
}

// Typed from 004077c0
/// Whether the form is temporary: bit 0x4000 of its flags.
pub fn form_temporary(e: &mut Engine, form: u32) -> bool {
    e.mem.u32(form.wrapping_add(FORM_FLAGS)) & FORM_TEMPORARY != 0
}
