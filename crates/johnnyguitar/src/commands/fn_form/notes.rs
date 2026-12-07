//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28): a note's (`BGSNote`) getters and setters:
//! its read flag (`SetNoteRead`), type (`GetNoteType`, `SetNoteType`), speaker, sound, topic and
//! image (`GetNoteSpeaker`, `SetNoteSpeaker`, `GetNoteSound`, `SetNoteSound`, `GetNoteTopic`,
//! `SetNoteTopic`, `GetNoteImage`, `SetNoteImage`) and quests (`GetNoteQuestList`,
//! `AddNoteQuest`, `RemoveNoteQuest`).

use super::{is_type, remove};
use crate::commands::Handlers;
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::vars::{self, Key, Value};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SET_NOTE_READ, set_note_read, None),
    (GET_NOTE_SPEAKER, get_note_speaker, None),
    (SET_NOTE_SPEAKER, set_note_speaker, None),
    (GET_NOTE_TYPE, get_note_type, None),
    (SET_NOTE_TYPE, set_note_type, None),
    (GET_NOTE_SOUND, get_note_sound, None),
    (SET_NOTE_SOUND, set_note_sound, None),
    (GET_NOTE_TOPIC, get_note_topic, None),
    (SET_NOTE_TOPIC, set_note_topic, None),
    (GET_NOTE_IMAGE, get_note_image, None),
    (SET_NOTE_IMAGE, set_note_image, None),
    (GET_NOTE_QUEST_LIST, get_note_quest_list, None),
    (ADD_NOTE_QUEST, add_note_quest, None),
    (REMOVE_NOTE_QUEST, remove_note_quest, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SET_NOTE_READ: u32 = 0x3184;
pub(crate) const GET_NOTE_SPEAKER: u32 = 0x3216;
pub(crate) const SET_NOTE_SPEAKER: u32 = 0x3217;
pub(crate) const GET_NOTE_TYPE: u32 = 0x3218;
pub(crate) const SET_NOTE_TYPE: u32 = 0x3219;
pub(crate) const GET_NOTE_SOUND: u32 = 0x321a;
pub(crate) const SET_NOTE_SOUND: u32 = 0x321b;
pub(crate) const GET_NOTE_TOPIC: u32 = 0x321c;
pub(crate) const SET_NOTE_TOPIC: u32 = 0x321d;
pub(crate) const GET_NOTE_IMAGE: u32 = 0x321e;
pub(crate) const SET_NOTE_IMAGE: u32 = 0x321f;
pub(crate) const GET_NOTE_QUEST_LIST: u32 = 0x3220;
pub(crate) const ADD_NOTE_QUEST: u32 = 0x3221;
pub(crate) const REMOVE_NOTE_QUEST: u32 = 0x3222;

/// The classes' vtables JohnnyGuitar's `IS_TYPE` compares with (`kVtbl_BGSNote`, `kVtbl_TESQuest`,
/// `kVtbl_TESTopic`; `nvse/GameForms.h` (JohnnyGuitar NVSE), each named so by its RTTI in the exe).
pub(crate) const VTBL_NOTE: u32 = 0x0104_6874;
pub(crate) const VTBL_QUEST: u32 = 0x0104_ac44;
pub(crate) const VTBL_TOPIC: u32 = 0x0104_d19c;

/// `BGSNote` (`nvse/GameForms.h`, 0x80 bytes; the engine's `bgsnote.rs` has the same offsets): the
/// union of the note's picture (`TESTexture *`), topic and sound (+0x6C, the one its type names),
/// the speaker (+0x70), the quests (+0x74, a `tList<TESQuest>`: its head node in place, each node
/// the item, then the next node), the type (+0x7C) and the read flag (+0x7D).
const NOTE_DATA: u32 = 0x6c;
const NOTE_SPEAKER: u32 = 0x70;
const NOTE_QUESTS: u32 = 0x74;
const NOTE_TYPE: u32 = 0x7c;
const NOTE_READ: u32 = 0x7d;

/// `BGSNote::Type`: the sound, image and voice (topic) kinds; the types run from 0 to 3.
const NOTE_SOUND: u8 = 0;
const NOTE_IMAGE: u8 = 2;
const NOTE_VOICE: u8 = 3;
const NOTE_TYPES: i32 = 3;

/// `TESForm::iFormID` (+0xC).
const FORM_ID: u32 = 0xc;

/// The game's setter of a note's read flag (`005E9300`, `thiscall`, the flag), which JohnnyGuitar
/// calls to have the game record the change.
const NOTE_SET_READ: u32 = 0x005e_9300;

/// `TESTexture::SetTextureName` (`00489100`, `thiscall`, the path) and `GetTextureName`
/// (`00408DA0`, `thiscall`: the path, or the empty text).
const SET_TEXTURE_NAME: u32 = 0x0048_9100;
const GET_TEXTURE_NAME: u32 = 0x0040_8da0;

/// `MemoryManager::Allocate` (`00AA3E40`, `thiscall` on the manager: the size), `BSMemory::malloc`,
/// and a `ListNode`'s size (the item, then the next node).
const ALLOCATE: u32 = 0x00aa_3e40;
const NODE_SIZE: u32 = 8;

/// Whether the form is a note (`IS_TYPE`; no form is none).
fn is_note(e: &Engine, form: u32) -> bool {
    form != 0 && is_type(e, form, VTBL_NOTE)
}

/// Whether the note is of the type.
fn note_is(e: &Engine, note: u32, kind: u8) -> bool {
    e.mem.u8(note + NOTE_TYPE) == kind
}

/// The form's id as the command's form result; none for no form.
fn form_id_result(e: &mut Engine, a: &CommandArgs, form: u32) {
    if form != 0 {
        let id = e.mem.u32(form + FORM_ID);
        a.set_form_result(e, id);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetNoteRead_Execute.
/// The note (any form, as JohnnyGuitar takes it) marked read (a flag above 0) or unread; with the
/// third argument set, through the game's setter of the flag, else by writing the flag; the
/// result 1. No form: the result 0.
fn set_note_read(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (note, is_read, serialize) = (read.form(0), read.int(1, 0), read.int(2, 0));
    if read.ok && note != 0 {
        let flag = u32::from(is_read > 0);
        if serialize != 0 {
            e.call(NOTE_SET_READ, &args![note, flag]);
        } else {
            e.mem.set_u8(note + NOTE_READ, flag as u8);
        }
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetNoteSpeaker_Execute.
/// The form id of a voice note's speaker as the form result; 0 for no speaker, another type of
/// note or a form that is not a note.
fn get_note_speaker(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let note = read.form(0);
    if read.ok && is_note(e, note) && note_is(e, note, NOTE_VOICE) {
        let speaker = e.mem.u32(note + NOTE_SPEAKER);
        form_id_result(e, &a, speaker);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetNoteSpeaker_Execute.
/// A voice note's speaker set to the form (JohnnyGuitar checks its class not at all); the result
/// 1. Another type of note or a form that is not a note: the result 0.
fn set_note_speaker(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (note, speaker) = (read.form(0), read.form(1));
    if read.ok && is_note(e, note) && note_is(e, note, NOTE_VOICE) {
        e.mem.set_u32(note + NOTE_SPEAKER, speaker);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetNoteType_Execute.
/// The note's type (0 sound, 1 text, 2 image, 3 voice); the result 0 for a form that is not a
/// note.
fn get_note_type(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let note = read.form(0);
    if read.ok && is_note(e, note) {
        let kind = e.mem.u8(note + NOTE_TYPE);
        a.set_result(e, f64::from(kind));
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetNoteType_Execute.
/// The note's type set (0 to 3), its data left as it was; the result 1. Not a note or a type out
/// of range: the result 0.
fn set_note_type(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (note, kind) = (read.form(0), read.int(1, u32::MAX) as i32);
    if read.ok && is_note(e, note) && (0..=NOTE_TYPES).contains(&kind) {
        e.mem.set_u8(note + NOTE_TYPE, kind as u8);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetNoteSound_Execute.
/// The form id of a sound note's sound as the form result; 0 for no sound, another type of note
/// or a form that is not a note.
fn get_note_sound(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let note = read.form(0);
    if read.ok && is_note(e, note) && note_is(e, note, NOTE_SOUND) {
        let sound = e.mem.u32(note + NOTE_DATA);
        form_id_result(e, &a, sound);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetNoteSound_Execute.
/// A sound note's sound set to the form (its class is not checked); the result 1. Another type
/// of note or a form that is not a note: the result 0.
fn set_note_sound(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (note, sound) = (read.form(0), read.form(1));
    if read.ok && is_note(e, note) && note_is(e, note, NOTE_SOUND) {
        e.mem.set_u32(note + NOTE_DATA, sound);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetNoteTopic_Execute.
/// The form id of a voice note's topic as the form result; 0 for no topic, another type of note
/// or a form that is not a note.
fn get_note_topic(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let note = read.form(0);
    if read.ok && is_note(e, note) && note_is(e, note, NOTE_VOICE) {
        let topic = e.mem.u32(note + NOTE_DATA);
        form_id_result(e, &a, topic);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetNoteTopic_Execute.
/// A voice note's topic set to the topic form; the result 1. Another type of note, a form that
/// is not a note or not a topic: the result 0.
fn set_note_topic(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (note, topic) = (read.form(0), read.form(1));
    if read.ok
        && is_note(e, note)
        && topic != 0
        && is_type(e, topic, VTBL_TOPIC)
        && note_is(e, note, NOTE_VOICE)
    {
        e.mem.set_u32(note + NOTE_DATA, topic);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetNoteImage_Execute.
/// The path of an image note's picture (`TESTexture::GetTextureName`) as the string result;
/// nothing assigned for another type of note or a form that is not a note, and the empty text
/// for an image note without a picture (JohnnyGuitar reads through the null there).
fn get_note_image(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let note = read.form(0);
    if read.ok && is_note(e, note) && note_is(e, note, NOTE_IMAGE) {
        let picture = e.mem.u32(note + NOTE_DATA);
        let text = if picture == 0 {
            Vec::new()
        } else {
            let at = e.call(GET_TEXTURE_NAME, &args![picture]).u32();
            e.mem.cstr(at)
        };
        nvse::commands::string::assign_to_string_var(e, &a, &text);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetNoteImage_Execute.
/// An image note's picture set to the path (`TESTexture::SetTextureName`); the result 1. Another
/// type of note, a form that is not a note or an image note without a picture (JohnnyGuitar
/// writes through the null there): the result 0. JohnnyGuitar reads the path into a `MAX_PATH`
/// buffer, which a longer one runs past; read whole (`NV_NVSE_LIST_GUARD`), it is handed on
/// whole, in a buffer of its own size.
fn set_note_image(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let note = read.form(0);
    let path = nvse::commands::arg_in_buffer(e, &read, 1, 260, "SetNoteImage");
    if read.ok && is_note(e, note) && note_is(e, note, NOTE_IMAGE) {
        let picture = e.mem.u32(note + NOTE_DATA);
        if picture != 0 {
            let size = (path.len() as u32 + 1).next_multiple_of(4);
            e.with_stack(size, |e, at| {
                e.mem.write(at.addr(), &path);
                e.mem.set_u8(at.addr() + path.len() as u32, 0);
                e.call(SET_TEXTURE_NAME, &args![picture, at]);
            });
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetNoteQuestList_Execute.
/// An array of the form ids of the note's quests, in list order (a node without a quest
/// skipped); an empty one for a note without quests, a form that is not a note or a failed read
/// (JohnnyGuitar makes the array before reading). The result is the array's id.
fn get_note_quest_list(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let modi = vars::script_mod_index(e, a.script);
    let array = vars::create_array(e, vars::KEY_NUMBER, true, modi);
    a.set_result(e, f64::from(array));
    let read = Read::of(e, &a);
    let note = read.form(0);
    if read.ok && is_note(e, note) && e.mem.u32(note + NOTE_QUESTS) != 0 {
        let mut node = note + NOTE_QUESTS;
        let mut index = 0.0;
        while node != 0 {
            let quest = e.mem.u32(node);
            if quest != 0 {
                let id = e.mem.u32(quest + FORM_ID);
                vars::set_element(e, array, &Key::Number(index), Value::Form(id));
                index += 1.0;
            }
            node = e.mem.u32(node + 4);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameTypes.h: tList::Append.
/// The item put at the list's end: into the head node when the list is empty, else into a new
/// node (the game's heap) after the last one.
fn append(e: &mut Engine, head: u32, item: u32) {
    let mut last = head;
    while e.mem.u32(last + 4) != 0 {
        last = e.mem.u32(last + 4);
    }
    if e.mem.u32(last) == 0 {
        e.mem.set_u32(last, item);
        return;
    }
    let manager = engine_core::units::platform::MEMORY_MANAGER;
    let node = e.call(ALLOCATE, &args![manager, NODE_SIZE]).u32();
    e.mem.set_u32(node, item);
    e.mem.set_u32(node + 4, 0);
    e.mem.set_u32(last + 4, node);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_AddNoteQuest_Execute.
/// The quest appended to the note's quests (also when it is in them already); the result 1. A
/// form that is not a note or a quest: the result 0.
fn add_note_quest(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (note, quest) = (read.form(0), read.form(1));
    if read.ok && is_note(e, note) && quest != 0 && is_type(e, quest, VTBL_QUEST) {
        append(e, note + NOTE_QUESTS, quest);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_RemoveNoteQuest_Execute.
/// The quest taken out of the note's quests (every node holding it; nothing happens when it is
/// not there); the result 1. A form that is not a note or a quest: the result 0.
fn remove_note_quest(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (note, quest) = (read.form(0), read.form(1));
    if read.ok && is_note(e, note) && quest != 0 && is_type(e, quest, VTBL_QUEST) {
        remove(e, note + NOTE_QUESTS, quest);
        a.set_result(e, 1.0);
    }
    handled(true)
}

#[cfg(test)]
#[path = "notes_tests.rs"]
mod tests;
