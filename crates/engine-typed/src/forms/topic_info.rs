//! `TESTopicInfo`'s unit (`0061c190` to `0061f170`): the response list and the shared list
//! `GetResponseList` reads into, `TESConversationData`, the info's constructor, destructors,
//! `ClearData`, `InitItem`, `Load`, the shared result scripts, the owner topic's tests, the save
//! game hooks and the copy.
//!
//! **Native.** The exe's order of reads, stores and calls stays, and so do its stack buffers.
//! Natives are called with `typed_call!`. Called by address: what has no native body and the
//! overridable addresses (`0061a310`, `00619820`, `004f15a0`, `005ac1e0`, `005b5e40`); `sprintf`
//! (varargs). Virtual calls stay virtual. The seams stay where the translation has them:
//! `0061cd16`, `0061ceee`, `0061d041` and `0061e086` (JIP LN's fixes), `0061f184` (its
//! `RunResultScript` hook) and `0061da92` (JohnnyGuitar's editor id).
//!
//! **Which thread.** Main and the loaders' threads (`Load`, `InitItem`). No floats.

use super::{conditions, object, terminal, tesform, unplaced_members, FAMILY};
use crate::{ai, crt, dispatch, draw_f, extra_data, interface, magic, multibound, scene, scripts};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

/// The offset of the record in its file (+0x4c).
const INFO_FILE_OFFSET: u32 = 0x4c;
/// The shared response list (one word: the first response) and the info it holds.
const SHARED_RESPONSES: u32 = 0x011c_c07c;
const SHARED_RESPONSES_INFO: u32 = 0x011c_bf3c;
/// `TESResponse`: its size, `pNext` (+0x28) and text (+0x18); its constructor, destructor, copy,
/// `Load`, `InitItem` and `GetResponseText`.
const RESPONSE_SIZE: u32 = 0x2c;
const RESPONSE_NEXT: u32 = 0x28;
const RESPONSE_TEXT: u32 = 0x18;
const RESPONSE_CONSTRUCT: u32 = 0x0061_6ce0;
const RESPONSE_DESTRUCT: u32 = 0x0061_6dc0;
const RESPONSE_COPY: u32 = 0x0061_74d0;
const RESPONSE_LOAD: u32 = 0x0061_7530;
const RESPONSE_INIT_ITEM: u32 = 0x0061_7580;
const GET_RESPONSE_TEXT: u32 = 0x0061_6de0;
/// The string's append, set, constructor and destructor; `" | "`; the empty string.
const STRING_APPEND: u32 = 0x0040_4820;
const STRING_SET: u32 = 0x0040_37f0;
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const RESPONSE_SEPARATOR: u32 = 0x0104_d7c8;
const EMPTY_STRING: u32 = 0x0101_1584;
/// The file: `GetThreadSafeFile`, `SetOffset`, the record's form type, the chunk's tag, the next
/// chunk, the chunk's size, a chunk word, chunk data, `GetOptimizedFile`, the record's offset and
/// whether its data needs swapping.
const GET_THREAD_SAFE_FILE: u32 = 0x0047_39b0;
const SET_OFFSET: u32 = 0x0047_23a0;
const GET_TES_FORM: u32 = 0x0047_2660;
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const NEXT_CHUNK: u32 = 0x0047_26f0;
const CHUNK_SIZE: u32 = 0x0040_1660;
const GET_CHUNK_WORD: u32 = 0x0047_27f0;
const GET_CHUNK_DATA: u32 = 0x0047_2890;
const GET_OPTIMIZED_FILE: u32 = 0x0047_1ca0;
const RECORD_OFFSET: u32 = 0x0046_7bb0;
const FILE_NEEDS_SWAP: u32 = 0x0040_1680;
/// The form types: an info (0x46), a topic (0x45), an idle (0x48), and the two `0061e330` hands
/// to `0087ce80` (0x56, 0x59).
const INFO_FORM_TYPE: u8 = 0x46;
const INFO_FORM_TYPE_WORD: u32 = 0x46;
const TOPIC_FORM_TYPE: u32 = 0x45;
const IDLE_FORM_TYPE: u32 = 0x48;
const FORM_TYPE_56: u32 = 0x56;
const FORM_TYPE_59: u32 = 0x59;
/// The warning log (YUP and xNVSE may replace it) and its formats.
const LOG_WARNING: u32 = 0x005b_5e40;
const FORMAT_NO_IDLE: u32 = 0x0104_d7cc;
const FORMAT_NO_TOPIC: u32 = 0x0104_d6ec;
const FORMAT_NO_LINK_TO: u32 = 0x0104_d548;
const FORMAT_NO_LINK_FROM: u32 = 0x0104_d4f8;
const FORMAT_NO_FOLLOW_UP: u32 = 0x0104_d4a8;
const FORMAT_NOT_INSERTED: u32 = 0x0104_d770;
const FORMAT_INFO_IN_QUEST: u32 = 0x0104_cae0;
const FORMAT_INFO: u32 = 0x0104_d598;
const FORMAT_DETAILED: u32 = 0x0104_d71c;
const FORMAT_TOPIC: u32 = 0x0104_d75c;
const FORMAT_QUEST: u32 = 0x0104_d748;
const FORMAT_TEXT: u32 = 0x0104_d738;
const SPRINTF: u32 = 0x00ec_623a;
const STRING_PRINTF: u32 = 0x0040_6f60;
/// The description buffers: `InitItem`'s and the conversation data's.
const INFO_DESCRIPTION_SIZE: u32 = 0x108;
const CONVERSATION_DESCRIPTION_SIZE: u32 = 0x400;
/// The chunk tags.
const CHUNK_TRDT: u32 = 0x5444_5254;
const CHUNK_NAM1: u32 = 0x314d_414e;
const CHUNK_SNAM: u32 = 0x4d41_4e53;
const CHUNK_LNAM: u32 = 0x4d41_4e4c;
const CHUNK_CTDA: u32 = 0x4144_5443;
const CHUNK_PNAM: u32 = 0x4d41_4e50;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_NAME: u32 = 0x454d_414e;
const CHUNK_QSTI: u32 = 0x4954_5351;
const CHUNK_TCLT: u32 = 0x544c_4354;
const CHUNK_TCLF: u32 = 0x464c_4354;
const CHUNK_TCFU: u32 = 0x5546_4354;
const CHUNK_RNAM: u32 = 0x4d41_4e52;
const CHUNK_KNAM: u32 = 0x4d41_4e4b;
const CHUNK_ANAM: u32 = 0x4d41_4e41;
const CHUNK_DNAM: u32 = 0x4d41_4e44;
const CHUNK_SCHR: u32 = 0x5248_4353;
const CHUNK_SCDA: u32 = 0x4144_4353;
const CHUNK_SLSD: u32 = 0x4453_4c53;
const CHUNK_SCRO: u32 = 0x4f52_4353;
const CHUNK_SCVR: u32 = 0x5256_4353;
const CHUNK_SCRV: u32 = 0x5652_4353;
const CHUNK_NEXT: u32 = 0x5458_454e;
/// The info's fields: the index (+0x20, 16 bits), said once (+0x22), the data (+0x23, four
/// bytes), the flags byte at +0x25 and +0x26, the conditions (+0x18), the prompt (+0x28), the
/// topic list (+0x30), the conversation data (+0x38), the speaker (+0x3c), the word at +0x40, the
/// difficulty (+0x44) and the word at +0x48.
const INFO_INDEX_FIELD: u32 = 0x20;
const SAID_ONCE: u32 = 0x22;
const INFO_DATA: u32 = 0x23;
const INFO_FLAGS_25: u32 = 0x25;
const INFO_FLAGS_26: u32 = 0x26;
const INFO_CONDITIONS: u32 = 0x18;
const INFO_PROMPT: u32 = 0x28;
const INFO_TOPICS: u32 = 0x30;
const INFO_CONVERSATION: u32 = 0x38;
const INFO_SPEAKER: u32 = 0x3c;
const INFO_WORD_40: u32 = 0x40;
const INFO_DIFFICULTY: u32 = 0x44;
const INFO_WORD_48: u32 = 0x48;
const NO_INDEX: u16 = 0xffff;
/// `TESTopicInfo`'s vtable; the conversation data's size and its lists (+0, +8, +0x10).
const TOPIC_INFO_VTABLE: u32 = 0x0104_d5b4;
const CONVERSATION_SIZE: u32 = 0x18;
const CONVERSATION_LISTS: [u32; 3] = [0x10, 8, 0];
/// `0061c330` (the conversation data's empties), the form type setter (JIP LN may replace it) and
/// the info's setters `0087ce80` and `0061f340`.
const CONVERSATION_EMPTY: u32 = 0x0061_c330;
const SET_FORM_TYPE: u32 = 0x004f_15a0;
const SET_LINKED_FORM: u32 = 0x0087_ce80;
const SET_INFO_INDEX: u32 = 0x0061_f340;
/// `LowProcess::SetGenericLocation` (engine map name; sets the difficulty) and
/// `SetSecondGenericLocation`.
const SET_DIFFICULTY: u32 = 0x008d_8040;
const SET_SECOND_GENERIC_LOCATION: u32 = 0x0067_3400;
/// The info's index getter and the tests `00619b20`, `00619b40`; `TESTopic::GetOwnerTopic` and the
/// topic's quest, holder and their arrays.
const INFO_INDEX: u32 = 0x0061_9a70;
const INFO_FLAG_BIT_2: u32 = 0x0061_9b20;
const INFO_BYTE_TEST: u32 = 0x0061_9b40;
const GET_OWNER_TOPIC: u32 = 0x0061_a310;
const TOPIC_QUEST: u32 = 0x0061_9d00;
const TOPIC_INFO_HOLDER: u32 = 0x0061_9c50;
const HOLDER_INFOS: u32 = 0x0071_7e50;
const INFOS_AFTER_REMOVE: u32 = 0x0061_bdc0;
const INFOS_SETTLE: u32 = 0x0061_9fe0;
/// The list nodes' removal (`0063f7b0`), removal after a node (`00905330`) and append
/// (`00905820`).
const NODE_REMOVE: u32 = 0x0063_f7b0;
const NODE_REMOVE_AFTER: u32 = 0x0090_5330;
const LIST_APPEND: u32 = 0x0090_5820;
/// The conditions: `Load`, `InitItem`, `IsTrue_ov2`, a second object's conditions, the copy.
const CONDITION_LOAD: u32 = 0x0068_0960;
const CONDITION_INIT_ITEM: u32 = 0x0068_0a20;
const CONDITION_IS_TRUE: u32 = 0x0068_0c60;
const SECOND_CONDITIONS: u32 = 0x005f_5760;
const CONDITIONS_COPY: u32 = 0x0068_0a70;
/// The scripts: constructor, `CopyResultScript`, destructor, `SetCompileData`, `InitItem`, a
/// variable's constructor, a variable's `Load`, the variables (`this + 0x4c`), the referenced
/// objects (`this + 0x44`), `GetProcessScripts`, `Script::Run`.
const SCRIPT_CONSTRUCT: u32 = 0x005a_a0f0;
const SCRIPT_COPY: u32 = 0x005a_a420;
const SCRIPT_DESTRUCT: u32 = 0x005a_a1a0;
const SET_COMPILE_DATA: u32 = 0x005a_ae70;
const SCRIPT_INIT_ITEM: u32 = 0x005a_b400;
const VARIABLE_CONSTRUCT: u32 = 0x005e_28b0;
const VARIABLE_LOAD: u32 = 0x005e_2a20;
const AT_0X4C: u32 = 0x005d_43e0;
const AT_0X44: u32 = 0x005d_43c0;
const PROCESS_SCRIPTS: u32 = 0x005a_c740;
const SCRIPT_RUN: u32 = 0x005a_c1e0;
/// The stack script's size, the shared result scripts (0x54 bytes each), the info they hold, the
/// variable being loaded and the most of its name read.
const STACK_SCRIPT_SIZE: u32 = 0x5c;
const RESULT_SCRIPTS: u32 = 0x011c_bf60;
const RESULT_SCRIPT_SIZE: u32 = 0x54;
const RESULT_SCRIPTS_INFO: u32 = 0x011c_bf40;
const RESULT_VARIABLE: u32 = 0x011c_c0a0;
const NAME_MAXIMUM: u32 = 0x200;
/// `Load`'s topic (`011cbeb0`) and `TESTopic::InsertInfo`.
const CURRENT_TOPIC: u32 = 0x011c_beb0;
const INSERT_INFO: u32 = 0x0061_9820;
/// The actor value holder and its limit; the player and its topic list call.
const VALUE_HOLDER: u32 = 0x011d_0dc8;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_ADD_TOPICS: u32 = 0x0095_27b0;
/// `00508d70` (whether the info has result scripts), the speaker getter, the conversation data
/// getter, `0061f220`, `0061aef0` and the reference's `00935920`.
const HAS_RESULT_SCRIPTS: u32 = 0x0050_8d70;
const SPEAKER: u32 = 0x0063_9b40;
const CONVERSATION_DATA: u32 = 0x009e_32d0;
const RESULT_PREPARE: u32 = 0x0061_f220;
const RESULT_TEST: u32 = 0x0061_aef0;
const REFERENCE_RUN_INFO: u32 = 0x0093_5920;
/// The RTTI type descriptors: `TESForm`, `TESTopic`, `TESTopicInfo`, the speaker's and the two
/// classes the word at +0x40 may be.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_TOPIC: u32 = 0x0118_4720;
const TYPE_TES_TOPIC_INFO: u32 = 0x0118_4738;
const TYPE_TES_ACTOR_BASE: u32 = 0x0118_46e8;
const TYPE_BGS_PERK: u32 = 0x0118_61dc;
const TYPE_ACTOR_VALUE_INFO: u32 = 0x0119_a554;
/// The condition words `0061d820` and `0061d8c0` compare with.
const CONDITION_VTABLE_WORD: u32 = 0x0118_7020;
const CONDITION_FUNCTION_WORD: u32 = 0x0118_7344;
/// `GetFormDetailedString`'s getters: the type name (`00440e30`).
const FORM_TEXT_AT_440E30: u32 = 0x0044_0e30;
/// The save buffer flag that marks the info said (bit 31).
const SAID_FLAG: u32 = 0x8000_0000;
/// A form's temporary flag (bit 14 of the word at +8) and a save buffer's save kind (+0x17).
const FLAG_TEMPORARY: u32 = 0x4000;
const SAVE_KIND_AT: u32 = 0x17;
/// The topic's slots: the name (0x130), the quest's name (0x138), the topic's info test (0x3c),
/// its flag setter (0xc8) and condition answer (0x110); the reference's (0xfc), the speaker's
/// actor test (0x100), the info's `0xc4`.
const SLOT_NAME: u32 = 0x130;
const SLOT_QUEST_NAME: u32 = 0x138;
const SLOT_TOPIC_TEST: u32 = 0x3c;
const SLOT_TOPIC_FLAG: u32 = 0xc8;
const SLOT_TOPIC_CONDITION: u32 = 0x110;
const SLOT_REFERENCE_FC: u32 = 0xfc;
const SLOT_IS_ACTOR: u32 = 0x100;
const SLOT_INFO_C4: u32 = 0xc4;

/// A response's next (`0045cd60`).
fn next_response(e: &mut Engine, response: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, response))
}

/// The word at +0 (`00559450`).
fn word_at_0(e: &mut Engine, at: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at))
}

/// A form's id (`0084e3a0`).
fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

/// A list node's item address (`006815c0`).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node))
}

/// A list node's next (`00726070`).
fn node_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// `operator new`.
fn operator_new(e: &mut Engine, size: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size)).addr()
}

/// The block freed (`00401030`).
fn operator_delete(e: &mut Engine, block: u32) {
    typed_call!(
        draw_f::FAMILY,
        0x0040_1030,
        draw_f::memory::operator_delete(e, Ptr::new(block))
    );
}

/// `__RTDynamicCast(form, 0, TESForm, target, 0)`.
fn cast(e: &mut Engine, form: u32, target: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, form, 0u32, TYPE_TES_FORM, target, 0u32)
    )
}

/// `GetFile(-1)`.
fn file_of(e: &mut Engine, form: u32) -> u32 {
    typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, form, -1))
}

/// The form with an id (`004839c0`).
fn form_by_id(e: &mut Engine, id: u32) -> u32 {
    typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id))
}

/// The form id at `slot` given `file`'s compile index (`TESForm::AddCompileIndex`).
fn add_compile_index(e: &mut Engine, slot: u32, file: u32) {
    typed_call!(
        FAMILY,
        0x0048_5d50,
        tesform::add_compile_index(e, slot, file)
    );
}

/// `00484ab0` with a word (its flag).
fn set_flag_8(e: &mut Engine, form: u32, flag: u32) {
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, form, flag != 0) ; words form, flag
    );
}

/// `004013e0` (`TESForm`'s flag test).
fn form_flag_test(e: &mut Engine, form: u32) -> u8 {
    e.call(0x0040_13e0, &args![form]).u8()
}

/// The temporary form test (`004077c0`, in place: flag 0x4000 of the word at +8).
fn form_temporary(e: &mut Engine, form: u32) -> bool {
    e.mem.u32(form.wrapping_add(8)) & FLAG_TEMPORARY != 0
}

/// The form type (`00401170`, in place: the byte at +4).
fn type_of(e: &mut Engine, form: u32) -> u32 {
    u32::from(e.mem.u8(form.wrapping_add(4)))
}

/// An empty list at `at` (`0096a2d0`, in place: its two words zeroed).
fn empty_list(e: &mut Engine, at: u32) {
    e.mem.set_u32(at, 0);
    e.mem.set_u32(at.wrapping_add(4), 0);
}

/// `00440d80` (the form flag 0x20 test).
fn form_flag_20(e: &mut Engine, form: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, form))
}

/// The info's topic list (`00436aa0`, `this + 0x30`).
fn topics(e: &mut Engine, info: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, Ptr::new(info))
    )
    .addr()
}

/// `this + 0x18` (`00500940`): an info's conditions, a script's data header.
fn at_0x18(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        scripts::FAMILY,
        0x0050_0940,
        scripts::run::plus_18(e, Ptr::new(object))
    )
}

/// The conversation data's 'Link To' list (`00413f40`, +8).
fn link_to(e: &mut Engine, data: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, data)
    )
}

/// The conversation data's 'Link From' list (`006815c0`, +0).
fn link_from(e: &mut Engine, data: u32) -> u32 {
    node_item(e, data)
}

/// The conversation data's 'Follow Up' list (`00460140`, in place: `this + 0x10`).
fn follow_up(_e: &mut Engine, data: u32) -> u32 {
    data.wrapping_add(0x10)
}

/// The info's speaker setter (`00409480`).
fn set_speaker(e: &mut Engine, info: u32, speaker: u32) {
    typed_call!(
        magic::FAMILY,
        0x0040_9480,
        magic::enchantment_item::set_cost_override(e, Ptr::new(info), speaker)
    );
}

/// The owner topic of an info (`TESTopic::GetOwnerTopic`, `cdecl`; a fix may replace it).
fn owner_topic(e: &mut Engine, info: u32) -> u32 {
    e.call(GET_OWNER_TOPIC, &args![info]).u32()
}

// Typed from 0061cad0
/// Clears a response list (`thiscall` on the word holding the first response): each response,
/// its next read first, deleted (`0061cb30` with 1); then the head zeroed.
pub fn clear_responses(e: &mut Engine, this: u32) {
    let mut response = e.mem.u32(this);
    while response != 0 {
        let next = next_response(e, response);
        if response != 0 {
            typed_call!(FAMILY, 0x0061_cb30, delete_response(e, response, 1u32));
        }
        response = next;
    }
    e.mem.set_u32(this, 0);
}

// Typed from 0061cb30
/// The response's scalar deleting destructor (`thiscall`, `RET 4`): its destructor, then the
/// block freed with flag bit 0. Answers the response.
pub fn delete_response(e: &mut Engine, this: u32, flags: u32) -> u32 {
    e.call(RESPONSE_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        operator_delete(e, this);
    }
    this
}

/// A new response (0x2c bytes, constructed; 0 when the allocation fails).
fn new_response(e: &mut Engine) -> u32 {
    let memory = operator_new(e, RESPONSE_SIZE);
    if memory != 0 {
        e.call(RESPONSE_CONSTRUCT, &args![memory]).u32()
    } else {
        0
    }
}

// Typed from 0061cb60
/// Makes the response list (`thiscall`, `RET 4`) a copy of the chain from `first`: the list
/// cleared, then each response copied into a new one linked after the previous copy (the first
/// appended to the list).
pub fn copy_responses(e: &mut Engine, this: u32, first: u32) {
    typed_call!(FAMILY, 0x0061_cad0, clear_responses(e, this));
    let mut previous = 0u32;
    let mut source = first;
    while source != 0 {
        let copy = new_response(e);
        e.call(RESPONSE_COPY, &args![copy, source]);
        if previous != 0 {
            typed_call!(FAMILY, 0x0061_cc40, set_next(e, previous, copy));
        } else {
            typed_call!(FAMILY, 0x0061_cc60, append_response(e, this, copy));
        }
        previous = copy;
        source = next_response(e, source);
    }
}

// Typed from 0061cc40
/// Stores the response's next (`pNext`, +0x28; `thiscall`, `RET 4`).
pub fn set_next(e: &mut Engine, this: u32, next: u32) {
    e.mem.set_u32(this.wrapping_add(RESPONSE_NEXT), next);
}

// Typed from 0061cc60
/// Appends a response to the list (`thiscall`, `RET 4`): the first of an empty list, else linked
/// after the chain's last (`0061cc90`).
pub fn append_response(e: &mut Engine, this: u32, response: u32) {
    let first = e.mem.u32(this);
    if first == 0 {
        e.mem.set_u32(this, response);
    } else {
        typed_call!(FAMILY, 0x0061_cc90, link_last(e, first, response));
    }
}

// Typed from 0061cc90
/// Links a response after the last of the chain from `this` (`thiscall`, `RET 4`).
pub fn link_last(e: &mut Engine, this: u32, response: u32) {
    let mut last = this;
    while next_response(e, last) != 0 {
        last = next_response(e, last);
    }
    e.mem.set_u32(last.wrapping_add(RESPONSE_NEXT), response);
}

// Typed from 0061d230
/// Clears the shared response list; the info (`ECX`) is not read.
pub fn clear_shared_responses(e: &mut Engine, _this: u32) {
    typed_call!(FAMILY, 0x0061_cad0, clear_responses(e, SHARED_RESPONSES));
}

// Typed from 0061e2b0
/// `TESTopicInfo::GetInfoDisplayText` (`thiscall`, `RET 8`: the string, a byte): the string
/// emptied, then the text of each response of the info's list with `" | "` after each that has a
/// next; only the first with a nonzero byte.
pub fn display_text(e: &mut Engine, this: u32, string: u32, first_only: u8) {
    e.call(STRING_SET, &args![string, 0u32, 0u32]);
    let list = typed_call!(FAMILY, 0x0061_e780, response_list(e, this, 0u32));
    let mut response = word_at_0(e, list);
    while response != 0 {
        let text = e.call(GET_RESPONSE_TEXT, &args![response]).u32();
        e.call(STRING_APPEND, &args![string, text]);
        if next_response(e, response) != 0 {
            e.call(STRING_APPEND, &args![string, RESPONSE_SEPARATOR]);
        }
        if first_only != 0 {
            break;
        }
        response = next_response(e, response);
    }
}

// Typed from 0061e780
/// `TESTopicInfo::GetResponseList` (`thiscall`, `RET 4`: a list or 0): answers the list given, or
/// the shared list for 0. For the info the shared list holds, a given list becomes its copy.
/// Otherwise (the shared list cleared and taken for the info when none is given) the record is
/// read again from its file at its offset: `TRDT` starts a response (loaded, initialised,
/// appended), `NAM1` sets its text, `SNAM` and `LNAM` its idles.
pub fn response_list(e: &mut Engine, this: u32, list: u32) -> u32 {
    let target = if list == 0 { SHARED_RESPONSES } else { list };
    if this == e.mem.u32(SHARED_RESPONSES_INFO) {
        if list == 0 {
            return target;
        }
        let first = word_at_0(e, SHARED_RESPONSES);
        typed_call!(FAMILY, 0x0061_cb60, copy_responses(e, list, first));
        return list;
    }
    if list == 0 {
        e.mem.set_u32(SHARED_RESPONSES_INFO, this);
        typed_call!(FAMILY, 0x0061_d230, clear_shared_responses(e, this));
    }
    let file = file_of(e, this);
    if file == 0 || e.mem.u32(this.wrapping_add(INFO_FILE_OFFSET)) == 0 {
        return target;
    }
    let file = e.call(GET_THREAD_SAFE_FILE, &args![file]).u32();
    let offset = e.mem.u32(this.wrapping_add(INFO_FILE_OFFSET));
    if e.call(SET_OFFSET, &args![file, offset]).u8() == 0 {
        return target;
    }
    if e.call(GET_TES_FORM, &args![file]).u8() != INFO_FORM_TYPE {
        return target;
    }
    let mut response = 0u32;
    loop {
        let tag = e.call(GET_TES_CHUNK, &args![file]).u32();
        if tag == 0 {
            break;
        }
        match tag {
            CHUNK_TRDT => {
                response = new_response(e);
                e.call(RESPONSE_LOAD, &args![response, file]);
                e.call(RESPONSE_INIT_ITEM, &args![response, this]);
                typed_call!(FAMILY, 0x0061_cc60, append_response(e, target, response));
            }
            CHUNK_NAM1 if response != 0 => {
                let size = e.call(CHUNK_SIZE, &args![file]).u32();
                e.with_stack(size, |e, buffer| {
                    e.call(GET_CHUNK_DATA, &args![file, buffer, size]);
                    let buffer = buffer.addr();
                    typed_call!(FAMILY, 0x0061_eb40, set_response_text(e, response, buffer));
                });
            }
            CHUNK_SNAM if response != 0 => {
                let idle = read_idle(e, this, file);
                typed_call!(FAMILY, 0x0050_f9c0, object::set_word_20(e, response, idle));
            }
            CHUNK_LNAM if response != 0 => {
                let idle = read_idle(e, this, file);
                typed_call!(
                    dispatch::FAMILY,
                    0x0070_37c0,
                    dispatch::refs::set_date(e, Ptr::new(response), idle)
                );
            }
            _ => {}
        }
        if e.call(NEXT_CHUNK, &args![file]).u8() == 0 {
            break;
        }
    }
    target
}

/// `GetResponseList`'s `SNAM`/`LNAM` read: the chunk's form id (a stack word, 0 first) given the
/// file's compile index and looked up; the idle when of type 0x48. A nonzero id without an idle
/// warns with the id and the info's id.
fn read_idle(e: &mut Engine, info: u32, file: u32) -> u32 {
    e.with_stack(4, |e, id_slot| {
        let slot = id_slot.addr();
        e.mem.set_u32(slot, 0);
        e.call(GET_CHUNK_WORD, &args![file, slot]);
        add_compile_index(e, slot, file);
        let mut idle = 0u32;
        let id = e.mem.u32(slot);
        let form = form_by_id(e, id);
        if form != 0 && type_of(e, form) == IDLE_FORM_TYPE {
            idle = form;
        }
        let id = e.mem.u32(slot);
        if id != 0 && idle == 0 {
            let info_id = form_id(e, info);
            e.call(LOG_WARNING, &args![FORMAT_NO_IDLE, id, info_id]);
        }
        idle
    })
}

// Typed from 0061eb40
/// Sets the response's text (+0x18) to the characters given (`thiscall`, `RET 4`).
pub fn set_response_text(e: &mut Engine, this: u32, text: u32) {
    e.call(
        STRING_SET,
        &args![this.wrapping_add(RESPONSE_TEXT), text, 0u32],
    );
}

// Typed from 0061c190
/// `TESConversationData`'s destructor body: `0061c330`, then its lists at +0x10, +8 and +0
/// destroyed.
pub fn conversation_destructor(e: &mut Engine, this: u32) {
    e.call(CONVERSATION_EMPTY, &args![this]);
    for list in CONVERSATION_LISTS {
        typed_call!(
            scene::FAMILY,
            0x0046_ffb0,
            scene::containers::list_destruct(e, Ptr::new(this.wrapping_add(list)))
        );
    }
}

/// The warning both `InitItem`s write for a form id not found, with the info's description
/// (`size` bytes on the stack) built from its topic, quest and display text.
fn warn_with_description(e: &mut Engine, info: u32, id: u32, format: u32, size: u32) {
    let topic = owner_topic(e, info);
    let quest = if topic != 0 {
        e.call(TOPIC_QUEST, &args![topic, info]).u32()
    } else {
        0
    };
    e.with_stack(size, |e, buffer| {
        e.with_stack(8, |e, text| {
            let text = text.addr();
            e.call(STRING_CONSTRUCT, &args![text]);
            typed_call!(
                FAMILY,
                0x0061_e2b0,
                display_text(e, info, text, 1u8);
                words info, text, 1u32
            );
            if topic != 0 && quest != 0 {
                let topic_id = form_id(e, topic);
                let topic_name = e.vcall(topic, SLOT_NAME, &[]).u32();
                let quest_id = form_id(e, quest);
                let quest_name = e.vcall(quest, SLOT_QUEST_NAME, &[]).u32();
                let characters = word_at_0(e, text);
                let info_id = form_id(e, info);
                e.call(
                    SPRINTF,
                    &args![
                        buffer,
                        FORMAT_INFO_IN_QUEST,
                        info_id,
                        characters,
                        quest_name,
                        quest_id,
                        topic_name,
                        topic_id
                    ],
                );
            } else {
                let characters = word_at_0(e, text);
                let info_id = form_id(e, info);
                e.call(SPRINTF, &args![buffer, FORMAT_INFO, info_id, characters]);
            }
            e.call(LOG_WARNING, &args![format, id, buffer]);
            e.call(STRING_DESTRUCT, &args![text]);
        });
    });
}

/// The walk over a list of form ids both `InitItem`s make: each id given the file's compile index
/// and resolved; a found form replaces the id in its node, a missing one is taken out (the node
/// removed, or at the end after a found node the one after it) and warned about.
fn resolve_list(
    e: &mut Engine,
    first: u32,
    file: u32,
    mut form_for_id: impl FnMut(&mut Engine, u32) -> u32,
    mut warn: impl FnMut(&mut Engine, u32),
) {
    let mut previous = 0u32;
    let mut node = first;
    loop {
        if node == 0 {
            break;
        }
        let item = node_item(e, node);
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = node_item(e, node);
        let raw = e.mem.u32(item);
        let (id, found) = e.with_stack(8, |e, slots| {
            let slots = slots.addr();
            e.mem.set_u32(slots, raw);
            add_compile_index(e, slots, file);
            let id = e.mem.u32(slots);
            let found = form_for_id(e, id);
            e.mem.set_u32(slots.wrapping_add(4), found);
            if found != 0 {
                typed_call!(
                    interface::FAMILY,
                    0x0072_6c60,
                    interface::small_units::fn_00726c60(e, Ptr::new(node), slots.wrapping_add(4))
                );
            }
            (id, found)
        });
        if found == 0 {
            if node_next(e, node) != 0 || previous == 0 {
                e.call(NODE_REMOVE, &args![node]);
            } else {
                e.with_stack(4, |e, copy| {
                    e.mem.set_u32(copy.addr(), id);
                    e.call(NODE_REMOVE_AFTER, &args![previous, copy]);
                });
                node = node_next(e, previous);
            }
            warn(e, id);
        } else {
            previous = node;
            node = node_next(e, node);
        }
    }
}

/// Which of the conversation data's lists.
#[derive(Clone, Copy)]
enum Link {
    To,
    From,
    FollowUp,
}

/// The conversation data's list `link`.
fn conversation_list(e: &mut Engine, link: Link, data: u32) -> u32 {
    match link {
        Link::To => link_to(e, data),
        Link::From => link_from(e, data),
        Link::FollowUp => follow_up(e, data),
    }
}

// Typed from 0061c360
/// `TESConversationData::InitItem` (`thiscall`, `RET 4`: the info): the 'Link To' and 'Link From'
/// lists' ids resolved to topics and the 'Follow Up' list's to infos, with the info's file (none
/// for a null info); each id not found taken out and warned about with the info's description
/// (when the info is of form type 0x46).
pub fn conversation_init_item(e: &mut Engine, this: u32, info: u32) {
    let file = if info == 0 { 0 } else { file_of(e, info) };
    let lists = [
        (Link::To, TOPIC_FORM_TYPE, FORMAT_NO_LINK_TO),
        (Link::From, TOPIC_FORM_TYPE, FORMAT_NO_LINK_FROM),
        (Link::FollowUp, INFO_FORM_TYPE_WORD, FORMAT_NO_FOLLOW_UP),
    ];
    for (link, form_type, format) in lists {
        let first = conversation_list(e, link, this);
        resolve_list(
            e,
            first,
            file,
            |e, id| {
                let form = form_by_id(e, id);
                if form != 0 && type_of(e, form) == form_type {
                    form
                } else {
                    0
                }
            },
            |e, id| {
                let owner = if info != 0 && type_of(e, info) == INFO_FORM_TYPE_WORD {
                    info
                } else {
                    0
                };
                warn_with_description(e, owner, id, format, CONVERSATION_DESCRIPTION_SIZE);
            },
        );
    }
}

/// A new conversation data (0x18 bytes, constructed; 0 when the allocation fails).
fn new_conversation(e: &mut Engine) -> u32 {
    let block = operator_new(e, CONVERSATION_SIZE);
    if block != 0 {
        typed_call!(FAMILY, 0x0061_ce40, conversation_construct(e, block))
    } else {
        0
    }
}

/// The low byte of a word (the exe's byte store of the constructor's word).
#[allow(clippy::cast_possible_truncation)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

// Typed from 0061ccd0
/// `TESTopicInfo`'s constructor (`thiscall`, `RET 4`: a word): `TESForm`'s, the vtable, the
/// conditions, prompt and topic list constructed, the start values, the first data byte the
/// word's low byte, and for a word of 1 a new conversation data and `0061cdc0` with 1. Answers
/// `this`.
pub fn construct(e: &mut Engine, this: u32, kind: u32) -> u32 {
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, this));
    e.mem.set_u32(this, TOPIC_INFO_VTABLE);
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0061_cd16, &[this]);
    }
    let conditions = this.wrapping_add(INFO_CONDITIONS);
    typed_call!(FAMILY, 0x0068_0890, conditions::construct(e, conditions));
    e.call(STRING_CONSTRUCT, &args![this.wrapping_add(INFO_PROMPT)]);
    empty_list(e, this.wrapping_add(INFO_TOPICS));
    typed_call!(FAMILY, 0x0061_cf40, reset(e, this));
    e.mem.set_u8(this.wrapping_add(INFO_DATA), low_byte(kind));
    if kind == 1 {
        let data = new_conversation(e);
        e.mem.set_u32(this.wrapping_add(INFO_CONVERSATION), data);
        typed_call!(FAMILY, 0x0061_cdc0, set_flag_2(e, this, 1u8) ; words this, 1u32);
    }
    this
}

// Typed from 0061ce10
/// `TESTopicInfo`'s scalar deleting destructor (`thiscall`, `RET 4`): the destructor body, then
/// `this` freed with flag bit 0. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0061_ceb0, destructor(e, this));
    if flags & 1 != 0 {
        operator_delete(e, this);
    }
    this
}

// Typed from 0061ce40
/// `TESConversationData`'s constructor: its three lists. Answers `this`.
pub fn conversation_construct(e: &mut Engine, this: u32) -> u32 {
    for list in [0, 8, 0x10] {
        empty_list(e, this.wrapping_add(list));
    }
    this
}

// Typed from 0061ceb0
/// `TESTopicInfo`'s destructor body: the vtable, `ClearData`, then the topic list, the prompt, the
/// conditions and the `TESForm` base destroyed.
pub fn destructor(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, TOPIC_INFO_VTABLE);
    typed_call!(FAMILY, 0x0061_cff0, clear_data(e, this));
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0061_ceee, &[this]);
    }
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(this.wrapping_add(INFO_TOPICS)))
    );
    e.call(STRING_DESTRUCT, &args![this.wrapping_add(INFO_PROMPT)]);
    let conditions = this.wrapping_add(INFO_CONDITIONS);
    typed_call!(FAMILY, 0x0068_08b0, conditions::destruct(e, conditions));
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, this));
}

/// `0087ce80` with a word.
fn set_linked_form(e: &mut Engine, info: u32, value: u32) {
    e.call(SET_LINKED_FORM, &args![info, value]);
}

/// `n` bytes from `at` zeroed (`00403d30`).
fn fill_zero(e: &mut Engine, at: u32, n: u32) {
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(at), 0, n)
    );
}

// Typed from 0061cf40
/// The info's start values: the data bytes cleared, the file offset, said-once, the index 0xffff,
/// form type 0x46, the conversation data and +0x48 0, the prompt empty, the speaker 0,
/// `0087ce80` with 0 twice and the difficulty 1.
pub fn reset(e: &mut Engine, this: u32) {
    fill_zero(e, this.wrapping_add(INFO_DATA), 4);
    e.mem.set_u32(this.wrapping_add(INFO_FILE_OFFSET), 0);
    e.mem.set_u8(this.wrapping_add(SAID_ONCE), 0);
    e.mem.set_u16(this.wrapping_add(INFO_INDEX_FIELD), NO_INDEX);
    e.call(SET_FORM_TYPE, &args![this, INFO_FORM_TYPE_WORD]);
    e.mem.set_u32(this.wrapping_add(INFO_CONVERSATION), 0);
    e.mem.set_u32(this.wrapping_add(INFO_WORD_48), 0);
    typed_call!(FAMILY, 0x0061_cfd0, set_prompt(e, this, EMPTY_STRING));
    set_speaker(e, this, 0);
    set_linked_form(e, this, 0);
    set_linked_form(e, this, 0);
    e.call(SET_DIFFICULTY, &args![this, 1u32]);
}

// Typed from 0061cfd0
/// Sets the prompt (+0x28) to the characters given (`thiscall`, `RET 4`).
pub fn set_prompt(e: &mut Engine, this: u32, text: u32) {
    e.call(
        STRING_SET,
        &args![this.wrapping_add(INFO_PROMPT), text, 0u32],
    );
}

/// The info's index (`00619a70`, in `AX`).
fn info_index(e: &mut Engine, info: u32) -> u16 {
    e.call(INFO_INDEX, &args![info]).u16()
}

// Typed from 0061cff0
/// `TESTopicInfo::ClearData`. Unless the form is temporary: an indexed info leaves its topic, the
/// conditions are cleared, the shared responses and the topic list emptied, and both shared
/// result scripts copied from a new stack script. Then the result scripts' and shared responses'
/// infos are cleared, and the conversation data deleted when there is one.
pub fn clear_data(e: &mut Engine, this: u32) {
    if !form_temporary(e, this) {
        if info_index(e, this) != NO_INDEX {
            let recorded = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                e.site(0x0061_d041, &[this])
            } else {
                None
            };
            let topic = match recorded {
                Some(topic) => topic,
                None => owner_topic(e, this),
            };
            if topic != 0 {
                typed_call!(FAMILY, 0x0061_d140, leave_topic(e, this, topic));
            }
        }
        let conditions = at_0x18(e, this);
        typed_call!(FAMILY, 0x0068_0fe0, conditions::clear(e, conditions));
        typed_call!(FAMILY, 0x0061_d230, clear_shared_responses(e, this));
        typed_call!(FAMILY, 0x0061_d250, clear_topics(e, this));
        e.with_stack(STACK_SCRIPT_SIZE, |e, script| {
            e.call(SCRIPT_CONSTRUCT, &args![script]);
            e.call(SCRIPT_COPY, &args![RESULT_SCRIPTS, script]);
            e.call(
                SCRIPT_COPY,
                &args![RESULT_SCRIPTS + RESULT_SCRIPT_SIZE, script],
            );
            e.call(SCRIPT_DESTRUCT, &args![script]);
        });
    }
    e.mem.set_u32(SHARED_RESPONSES_INFO, 0);
    e.mem.set_u32(RESULT_SCRIPTS_INFO, 0);
    let data = e.mem.u32(this.wrapping_add(INFO_CONVERSATION));
    if data != 0 {
        typed_call!(FAMILY, 0x0061_d110, conversation_delete(e, data, 1u32));
    }
}

// Typed from 0061d110
/// The conversation data's scalar deleting destructor (`thiscall`, `RET 4`): its destructor body,
/// then `this` freed with flag bit 0. Answers `this`.
pub fn conversation_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0061_c190, conversation_destructor(e, this));
    if flags & 1 != 0 {
        operator_delete(e, this);
    }
    this
}

/// An array's element address (`00877a30`).
fn array_element(e: &mut Engine, array: u32, index: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    )
}

/// The array's element removed (`00486b80`).
fn array_remove(e: &mut Engine, array: u32, index: u32) {
    typed_call!(
        scene::FAMILY,
        0x0048_6b80,
        scene::containers::words_remove_at(e, Ptr::new(array), index)
    );
}

// Typed from 0061d140
/// Takes the info out of its topic (`thiscall`, `RET 4`): with a topic, an index and the topic's
/// holder for the info, the holder's array loses the info (at its index when the element there is
/// the info, else at the first index, counted signed, whose element is); then `0061bdc0` and
/// `00619fe0` on the array.
pub fn leave_topic(e: &mut Engine, this: u32, topic: u32) {
    if topic == 0 {
        return;
    }
    if info_index(e, this) == NO_INDEX {
        return;
    }
    let holder = e.call(TOPIC_INFO_HOLDER, &args![topic, this]).u32();
    if holder == 0 {
        return;
    }
    let array = e.call(HOLDER_INFOS, &args![holder]).u32();
    let index = u32::from(info_index(e, this));
    let element = array_element(e, array, index);
    if e.mem.u32(element) == this {
        let index = u32::from(info_index(e, this));
        array_remove(e, array, index);
    } else {
        let count = form_id(e, array) as i32;
        let mut index = 0i32;
        while index < count {
            let element = array_element(e, array, index as u32);
            if e.mem.u32(element) == this {
                array_remove(e, array, index as u32);
                break;
            }
            index += 1;
        }
    }
    e.call(INFOS_AFTER_REMOVE, &args![array]);
    e.call(INFOS_SETTLE, &args![array]);
}

// Typed from 0061d250
/// Empties the topic list: its first node removed until the list is empty (nothing for a null
/// list).
pub fn clear_topics(e: &mut Engine, this: u32) {
    let list = topics(e, this);
    if list == 0 {
        return;
    }
    loop {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            break;
        }
        e.call(NODE_REMOVE, &args![list]);
    }
}

/// The form id `raw` given the info's file's compile index (a stack word) and looked up.
fn resolve_with_file(e: &mut Engine, info: u32, raw: u32) -> u32 {
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, raw);
        let file = file_of(e, info);
        add_compile_index(e, slot, file);
        let id = e.mem.u32(slot);
        form_by_id(e, id)
    })
}

// Typed from 0061d290
/// `TESTopicInfo::InitItem`: skipped when `004013e0` reports true. The topic list's ids resolved
/// to topics (each missing one taken out with a warning), the speaker resolved and cast, the
/// conditions initialised, the conversation data's links, each shared response initialised, the
/// word at +0x40 resolved and cast to one of two classes; then `00484ab0` with 1.
pub fn init_item(e: &mut Engine, this: u32) {
    if form_flag_test(e, this) != 0 {
        return;
    }
    let file = file_of(e, this);
    let first = topics(e, this);
    resolve_list(
        e,
        first,
        file,
        |e, id| {
            let form = form_by_id(e, id);
            cast(e, form, TYPE_TES_TOPIC)
        },
        |e, id| warn_with_description(e, this, id, FORMAT_NO_TOPIC, INFO_DESCRIPTION_SIZE),
    );
    let speaker = e.call(SPEAKER, &args![this]).u32();
    if speaker != 0 {
        let cast_speaker = e.with_stack(4, |e, slot| {
            let slot = slot.addr();
            e.mem.set_u32(slot, speaker);
            let file = file_of(e, this);
            add_compile_index(e, slot, file);
            let id = e.mem.u32(slot);
            let form = form_by_id(e, id);
            cast(e, form, TYPE_TES_ACTOR_BASE)
        });
        set_speaker(e, this, cast_speaker);
    }
    if at_0x18(e, this) != 0 {
        let conditions = at_0x18(e, this);
        e.call(CONDITION_INIT_ITEM, &args![conditions, this]);
    }
    if e.call(CONVERSATION_DATA, &args![this]).u32() != 0 {
        let data = e.call(CONVERSATION_DATA, &args![this]).u32();
        typed_call!(FAMILY, 0x0061_c360, conversation_init_item(e, data, this));
    }
    let mut response = word_at_0(e, SHARED_RESPONSES);
    while response != 0 {
        e.call(RESPONSE_INIT_ITEM, &args![response, this]);
        response = next_response(e, response);
    }
    if e.mem.u32(this.wrapping_add(INFO_WORD_40)) != 0 {
        let raw = e.mem.u32(this.wrapping_add(INFO_WORD_40));
        let form = resolve_with_file(e, this, raw);
        let first = cast(e, form, TYPE_BGS_PERK);
        let value = if first != 0 {
            first
        } else {
            cast(e, form, TYPE_ACTOR_VALUE_INFO)
        };
        e.mem.set_u32(this.wrapping_add(INFO_WORD_40), value);
    }
    set_flag_8(e, this, 1);
}

/// One chunk word read into a fresh stack word zeroed first.
fn chunk_word(e: &mut Engine, file: u32) -> u32 {
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), 0);
        e.call(GET_CHUNK_WORD, &args![file, word]);
        e.mem.u32(word.addr())
    })
}

/// `Load`'s conversation chunks: the conversation data made when missing, then the chunk's word
/// appended (through a stack copy) to the data's list `link`.
fn load_conversation_link(e: &mut Engine, this: u32, file: u32, link: Link) {
    if e.call(CONVERSATION_DATA, &args![this]).u32() == 0 {
        typed_call!(FAMILY, 0x0061_e180, set_conversation(e, this, 0u32));
    }
    let value = chunk_word(e, file);
    e.with_stack(4, |e, copy| {
        e.mem.set_u32(copy.addr(), value);
        let data = e.call(CONVERSATION_DATA, &args![this]).u32();
        let target = conversation_list(e, link, data);
        e.call(LIST_APPEND, &args![target, copy]);
    });
}

// Typed from 0061dbd0
/// `TESTopicInfo::Load` (`thiscall`, `RET 4`: the file): false for a record not of form type
/// 0x46. Outside an optimized file the record's offset is kept; `LoadForm`, then the chunks until
/// a zero tag or no next one (`CTDA`, `PNAM`, `DATA`, `NAME`, `QSTI`, `TCLT`, `TCLF`, `TCFU`,
/// `RNAM`, `KNAM`, `ANAM`, `DNAM`). A data byte of 3 becomes 0, and unless the form's flag 0x20 is
/// set the info goes into the current topic, with a warning when that fails. Answers true.
pub fn load(e: &mut Engine, this: u32, file: u32) -> bool {
    if e.call(GET_TES_FORM, &args![file]).u8() != INFO_FORM_TYPE {
        return false;
    }
    if !e.call(GET_OPTIMIZED_FILE, &args![file]).bool() {
        let offset = e.call(RECORD_OFFSET, &args![file]).u32();
        e.mem.set_u32(this.wrapping_add(INFO_FILE_OFFSET), offset);
    }
    let data = this.wrapping_add(INFO_DATA);
    e.with_stack(8, |e, ids| {
        let previous = ids.addr();
        let topic = previous.wrapping_add(4);
        e.mem.set_u32(previous, 0xffff_ffff);
        e.mem.set_u32(topic, 0);
        typed_call!(FAMILY, 0x0048_5110, tesform::load_form(e, this, file));
        loop {
            let chunk = e.call(GET_TES_CHUNK, &args![file]).u32();
            if chunk == 0 {
                break;
            }
            match chunk {
                CHUNK_CTDA => {
                    let conditions = at_0x18(e, this);
                    e.call(CONDITION_LOAD, &args![conditions, file]);
                }
                CHUNK_PNAM => {
                    e.call(GET_CHUNK_WORD, &args![file, previous]);
                    if e.mem.u32(previous) != 0 {
                        add_compile_index(e, previous, file);
                    }
                }
                CHUNK_DATA => {
                    e.call(GET_CHUNK_DATA, &args![file, data, 4u32]);
                    if i32::from(e.mem.u8(data) as i8) >= 8 {
                        e.vcall(this, SLOT_INFO_C4, &args![1u32]);
                    }
                    if e.mem.u8(data) as i8 == 1 {
                        typed_call!(FAMILY, 0x0061_e180, set_conversation(e, this, 0u32));
                    }
                }
                CHUNK_NAME => {
                    let value = chunk_word(e, file);
                    e.with_stack(4, |e, copy| {
                        e.mem.set_u32(copy.addr(), value);
                        let list = topics(e, this);
                        e.call(LIST_APPEND, &args![list, copy]);
                    });
                }
                CHUNK_QSTI => {
                    e.call(GET_CHUNK_WORD, &args![file, topic]);
                    add_compile_index(e, topic, file);
                }
                CHUNK_TCLT => load_conversation_link(e, this, file, Link::To),
                CHUNK_TCLF => load_conversation_link(e, this, file, Link::From),
                CHUNK_TCFU => load_conversation_link(e, this, file, Link::FollowUp),
                CHUNK_RNAM => {
                    e.with_stack(0x100, |e, buffer| {
                        e.call(GET_CHUNK_DATA, &args![file, buffer, 0x100u32]);
                        let buffer = buffer.addr();
                        typed_call!(FAMILY, 0x0061_cfd0, set_prompt(e, this, buffer));
                    });
                }
                CHUNK_KNAM => {
                    let value = chunk_word(e, file);
                    e.mem.set_u32(this.wrapping_add(INFO_WORD_40), value);
                }
                CHUNK_ANAM => {
                    let value = chunk_word(e, file);
                    e.mem.set_u32(this.wrapping_add(INFO_SPEAKER), value);
                }
                CHUNK_DNAM => {
                    let difficulty = e.with_stack(4, |e, word| {
                        e.call(GET_CHUNK_WORD, &args![file, word]);
                        e.mem.u32(word.addr())
                    });
                    if difficulty < 6 {
                        e.call(SET_DIFFICULTY, &args![this, difficulty]);
                    }
                    if e.mem.u32(this.wrapping_add(INFO_DIFFICULTY)) == 0 {
                        e.mem.set_u32(this.wrapping_add(INFO_DIFFICULTY), 1);
                    }
                }
                _ => {}
            }
            if !e.call(NEXT_CHUNK, &args![file]).bool() {
                break;
            }
        }
        if e.mem.u8(data) as i8 == 3 {
            e.mem.set_u8(data, 0);
        }
        if !form_flag_20(e, this) {
            let current = e.mem.u32(CURRENT_TOPIC);
            let topic_id = e.mem.u32(topic);
            let previous_id = e.mem.u32(previous);
            if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                e.site(0x0061_e086, &[current, this]);
            }
            if !e
                .call(INSERT_INFO, &args![current, topic_id, this, previous_id])
                .bool()
            {
                let current = e.mem.u32(CURRENT_TOPIC);
                let current_id = form_id(e, current);
                let current = e.mem.u32(CURRENT_TOPIC);
                let name = e.vcall(current, SLOT_NAME, &[]).u32();
                let info_id = form_id(e, this);
                e.call(
                    LOG_WARNING,
                    &args![FORMAT_NOT_INSERTED, info_id, name, current_id, topic_id],
                );
            }
        }
    });
    true
}

// Typed from 0061e180
/// Sets up the conversation data (`thiscall`, `RET 4`: a word). With a nonzero word: the data
/// made when missing and `0061c210` run on it with the info and the word. With 0: an existing
/// data deleted and a new one made.
pub fn set_conversation(e: &mut Engine, this: u32, value: u32) {
    let field = this.wrapping_add(INFO_CONVERSATION);
    if value != 0 {
        if e.mem.u32(field) == 0 {
            let data = new_conversation(e);
            e.mem.set_u32(field, data);
        }
        let data = e.mem.u32(field);
        typed_call!(FAMILY, 0x0061_c210, conversation_copy(e, data, this, value));
        return;
    }
    if e.mem.u32(field) != 0 {
        let data = e.mem.u32(field);
        if data != 0 {
            typed_call!(FAMILY, 0x0061_d110, conversation_delete(e, data, 1u32));
        }
        e.mem.set_u32(field, 0);
    }
    let data = new_conversation(e);
    e.mem.set_u32(field, data);
}

// Typed from 0061e600
/// Whether the info may be said (`thiscall`, `RET 0x10`: a word, a second object, a word, the
/// speaker): false with the form flag 0x20, or with both `00619b20` and `00619b40`; with a speaker
/// that is an actor whose value 9 is at most the limit (signed) kind 3 is false, otherwise kind 1;
/// then the second object's conditions, when there is one, and the info's own must hold.
pub fn may_say(e: &mut Engine, this: u32, first: u32, second: u32, third: u32, speaker: u32) -> u8 {
    if form_flag_20(e, this) {
        return 0;
    }
    if e.call(INFO_FLAG_BIT_2, &args![this]).bool() && e.call(INFO_BYTE_TEST, &args![this]).bool() {
        return 0;
    }
    let kind = typed_call!(FAMILY, 0x0061_e720, kind(e, this));
    let mut actor = 0u32;
    if speaker != 0 && e.vcall(speaker, SLOT_IS_ACTOR, &[]).bool() {
        actor = speaker;
    }
    let mut low_value = false;
    if actor != 0 {
        let value = e.vcall(actor.wrapping_add(0xa4), 0x8, &args![9u32]).u32() as i32;
        let limit = typed_call!(
            multibound::FAMILY,
            0x0043_d4d0,
            multibound::getters::setting_value(e, Ptr::new(VALUE_HOLDER))
        );
        if value <= e.mem.u32(limit) as i32 {
            low_value = true;
        }
    }
    if low_value {
        if kind == 3 {
            return 0;
        }
    } else if kind == 1 {
        return 0;
    }
    let mut passes = 1u8;
    if second != 0 {
        let conditions = e.call(SECOND_CONDITIONS, &args![second]).u32();
        passes = e
            .call(
                CONDITION_IS_TRUE,
                &args![conditions, third, speaker, first, 0u32],
            )
            .u8();
    }
    if passes == 0 {
        return 0;
    }
    let conditions = at_0x18(e, this);
    e.call(
        CONDITION_IS_TRUE,
        &args![conditions, third, speaker, first, 0u32],
    )
    .u8()
}

// Typed from 0061e720
/// The info's kind from the byte at +0x26: 1 with bit 4, else 3 with bit 5, else 2.
pub fn kind(e: &mut Engine, this: u32) -> u32 {
    let flags = e.mem.u8(this.wrapping_add(INFO_FLAGS_26));
    if flags & 0x10 != 0 {
        return 1;
    }
    if flags & 0x20 != 0 {
        3
    } else {
        2
    }
}

/// `GetResultScript`'s referenced-object entry (`SCRO` stores the word at +8, `SCRV` at +0xc)
/// appended to `script`'s referenced objects.
fn result_referenced_object(e: &mut Engine, script: u32, file: u32, offset: u32) {
    let block = operator_new(e, 0x10);
    let entry = if block != 0 {
        typed_call!(
            FAMILY,
            0x0050_0910,
            terminal::referenced_object_construct(e, block)
        )
    } else {
        0
    };
    e.with_stack(8, |e, slots| {
        let slots = slots.addr();
        e.mem.set_u32(slots, entry);
        e.call(GET_CHUNK_WORD, &args![file, slots.wrapping_add(4)]);
        let value = e.mem.u32(slots.wrapping_add(4));
        e.mem.set_u32(entry.wrapping_add(offset), value);
        let list = e.call(AT_0X44, &args![script]).u32();
        e.call(LIST_APPEND, &args![list, slots]);
    });
}

// Typed from 0061eb60
/// `TESTopicInfo::GetResultScript` (`thiscall`, `RET 4`: an index): the shared result script at
/// the index, read again for an info other than the one they hold: both emptied (copied from a
/// new stack script, made temporary, their header's byte at +0x10 cleared), then, when the info
/// has result scripts, the record's script chunks loaded and both initialised.
pub fn result_script(e: &mut Engine, this: u32, index: u32) -> u32 {
    let result = index
        .wrapping_mul(RESULT_SCRIPT_SIZE)
        .wrapping_add(RESULT_SCRIPTS);
    if this == e.mem.u32(RESULT_SCRIPTS_INFO) {
        return result;
    }
    e.mem.set_u32(RESULT_SCRIPTS_INFO, this);
    e.with_stack(STACK_SCRIPT_SIZE, |e, empty| {
        e.call(SCRIPT_CONSTRUCT, &args![empty]);
        for script in [RESULT_SCRIPTS, RESULT_SCRIPTS + RESULT_SCRIPT_SIZE] {
            e.call(SCRIPT_COPY, &args![script, empty]);
            typed_call!(FAMILY, 0x0048_4490, tesform::set_temporary(e, script));
            let header = at_0x18(e, script);
            e.mem.set_u8(header.wrapping_add(0x10), 0);
        }
        read_result_scripts(e, this);
        e.call(SCRIPT_DESTRUCT, &args![empty]);
    });
    result
}

/// `GetResultScript`'s read after the scripts are emptied.
fn read_result_scripts(e: &mut Engine, this: u32) {
    if !e.call(HAS_RESULT_SCRIPTS, &args![this]).bool() {
        return;
    }
    set_flag_8(e, RESULT_SCRIPTS, 0);
    set_flag_8(e, RESULT_SCRIPTS + RESULT_SCRIPT_SIZE, 0);
    let file = file_of(e, this);
    if file == 0 || e.mem.u32(this.wrapping_add(INFO_FILE_OFFSET)) == 0 {
        return;
    }
    let file = e.call(GET_THREAD_SAFE_FILE, &args![file]).u32();
    let offset = e.mem.u32(this.wrapping_add(INFO_FILE_OFFSET));
    if !e.call(SET_OFFSET, &args![file, offset]).bool() {
        return;
    }
    if e.call(GET_TES_FORM, &args![file]).u8() != INFO_FORM_TYPE {
        return;
    }
    let mut current = 0u32;
    loop {
        let chunk = e.call(GET_TES_CHUNK, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        let script = current
            .wrapping_mul(RESULT_SCRIPT_SIZE)
            .wrapping_add(RESULT_SCRIPTS);
        match chunk {
            CHUNK_NEXT => current = current.wrapping_add(1),
            CHUNK_SLSD | CHUNK_SCVR => {
                if e.call(GET_TES_CHUNK, &args![file]).u32() == CHUNK_SLSD {
                    let block = operator_new(e, 0x20);
                    let variable = if block != 0 {
                        e.call(VARIABLE_CONSTRUCT, &args![block]).u32()
                    } else {
                        0
                    };
                    e.mem.set_u32(RESULT_VARIABLE, variable);
                    let variable = e.mem.u32(RESULT_VARIABLE);
                    e.call(VARIABLE_LOAD, &args![variable, file]);
                    let list = e.call(AT_0X4C, &args![script]).u32();
                    e.call(LIST_APPEND, &args![list, RESULT_VARIABLE]);
                } else if e.mem.u32(RESULT_VARIABLE) != 0 {
                    let size = e.call(CHUNK_SIZE, &args![file]).u32();
                    e.with_stack(size.wrapping_add(15) & !15, |e, buffer| {
                        e.call(GET_CHUNK_DATA, &args![file, buffer, NAME_MAXIMUM]);
                        let variable = e.mem.u32(RESULT_VARIABLE);
                        e.call(
                            STRING_SET,
                            &args![variable.wrapping_add(0x18), buffer, 0u32],
                        );
                    });
                }
            }
            CHUNK_SCHR => {
                let header = at_0x18(e, script);
                e.call(GET_CHUNK_DATA, &args![file, header, 0u32]);
                if e.call(FILE_NEEDS_SWAP, &args![file]).bool() {
                    let header = at_0x18(e, script);
                    typed_call!(
                        extra_data::FAMILY,
                        0x0041_4220,
                        extra_data::records::swap_four_words(e, header)
                    );
                }
            }
            CHUNK_SCDA => {
                let size = e.call(CHUNK_SIZE, &args![file]).u32();
                e.with_stack(size.wrapping_add(15) & !15, |e, buffer| {
                    fill_zero(e, buffer.addr(), size);
                    e.call(GET_CHUNK_DATA, &args![file, buffer, 0u32]);
                    e.call(SET_COMPILE_DATA, &args![script, size, buffer]);
                });
            }
            CHUNK_SCRO => result_referenced_object(e, script, file, 0x8),
            CHUNK_SCRV => result_referenced_object(e, script, file, 0xc),
            _ => {}
        }
        if !e.call(NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    e.call(SCRIPT_INIT_ITEM, &args![RESULT_SCRIPTS, this]);
    e.call(
        SCRIPT_INIT_ITEM,
        &args![RESULT_SCRIPTS + RESULT_SCRIPT_SIZE, this],
    );
}

// Typed from 0061f150
/// `TESTopicInfo::AddTopicList`: the topic list handed to the player (`009527b0`).
pub fn add_topic_list(e: &mut Engine, this: u32) {
    let list = topics(e, this);
    let player = e.mem.u32(PLAYER);
    e.call(PLAYER_ADD_TOPICS, &args![player, list]);
}

// Typed from 0061f170
/// `TESTopicInfo::RunResult` (`thiscall`, `RET 8`: an index, a reference): nothing without a
/// reference. The result script runs on the reference when scripts are processed and its
/// header's word at +8 is set; then `0061f220`, and `00935920` on the reference with the info
/// when `0061aef0` and the reference's slot 0xfc report true.
pub fn run_result(e: &mut Engine, this: u32, index: u32, reference: u32) {
    if reference == 0 {
        return;
    }
    if e.hook_users(engine_core::extend::Hook::RunResultScript) != 0 {
        e.site(0x0061_f184, &[this, index, reference]);
    }
    let script = typed_call!(FAMILY, 0x0061_eb60, result_script(e, this, index));
    if e.call(PROCESS_SCRIPTS, &[]).bool() && script != 0 {
        let header = at_0x18(e, script);
        if e.mem.u32(header.wrapping_add(8)) != 0 {
            let list = e.call(AT_0X44, &args![reference]).u32();
            let locals = typed_call!(
                extra_data::FAMILY,
                0x0041_8830,
                extra_data::access::script_locals(e, list)
            );
            e.call(SCRIPT_RUN, &args![script, reference, locals, 0u32, 1u32]);
        }
    }
    e.call(RESULT_PREPARE, &args![this]);
    if e.call(RESULT_TEST, &args![this]).bool() && e.vcall(reference, SLOT_REFERENCE_FC, &[]).bool()
    {
        e.call(REFERENCE_RUN_INFO, &args![reference, this]);
    }
}

/// Appends each item of the list from `node` (until an empty item) to the list `list_of` gives,
/// through the stack word `slot`.
fn append_items(e: &mut Engine, mut node: u32, list_of: impl Fn(&mut Engine) -> u32, slot: u32) {
    e.mem.set_u32(slot, 0);
    while node != 0 {
        let at = node_item(e, node);
        if e.mem.u32(at) == 0 {
            break;
        }
        let at = node_item(e, node);
        let item = e.mem.u32(at);
        e.mem.set_u32(slot, item);
        node = node_next(e, node);
        let list = list_of(e);
        e.call(LIST_APPEND, &args![list, slot]);
    }
}

// Typed from 0061c210
/// The conversation data's copy (`thiscall`, `RET 8`: the info, not read, and other data): with
/// other data, this one emptied and the other's 'Link To', 'Link From' and 'Follow Up' items
/// appended, each list until an empty item (the follow-ups end the function there).
pub fn conversation_copy(e: &mut Engine, this: u32, _info: u32, other: u32) {
    if other == 0 {
        return;
    }
    e.call(CONVERSATION_EMPTY, &args![this]);
    e.with_stack(8, |e, locals| {
        let first = locals.addr();
        let second = first.wrapping_add(4);
        e.mem.set_u32(second, 0);
        let node = link_to(e, other);
        append_items(e, node, |e| link_to(e, this), first);
        let node = link_from(e, other);
        append_items(e, node, |e| link_from(e, this), first);
        let mut node = follow_up(e, other);
        while node != 0 {
            let at = node_item(e, node);
            let item = e.mem.u32(at);
            e.mem.set_u32(second, item);
            if item == 0 {
                return;
            }
            node = node_next(e, node);
            let list = follow_up(e, this);
            e.call(LIST_APPEND, &args![list, second]);
        }
    });
}

// Typed from 0061cdc0
/// Sets bit 1 of the byte at +0x25 for a nonzero byte, clears it otherwise (`thiscall`, `RET 4`).
pub fn set_flag_2(e: &mut Engine, this: u32, set: u8) {
    let at = this.wrapping_add(INFO_FLAGS_25);
    let flags = e.mem.u8(at);
    let flags = if set != 0 { flags | 2 } else { flags & 0xfd };
    e.mem.set_u8(at, flags);
}

// Typed from 0061d6a0
/// The info's listed flag (`thiscall`, `RET 4`: a byte): unless the form is temporary, a set byte
/// with `004013e0` true tells the owner topic (slot 0xc8 with 1); then `00484730` with the byte.
pub fn set_listed(e: &mut Engine, this: u32, flag: u8) {
    if !form_temporary(e, this) && flag != 0 && form_flag_test(e, this) != 0 {
        let topic = owner_topic(e, this);
        if topic != 0 {
            e.vcall(topic, SLOT_TOPIC_FLAG, &args![1u32]);
        }
    }
    typed_call!(
        FAMILY,
        0x0048_4730,
        tesform::set_listed_flag(e, this, flag != 0) ; words this, u32::from(flag)
    );
}

// Typed from 0061d710
/// The info's answer for another form (`thiscall`, `RET 4`): for a topic, the owner topic's slot
/// 0x3c for it (both present and different); for an info, the same between the two owner topics;
/// otherwise `00484020`. False when a cast or owner is missing.
pub fn ranks_before(e: &mut Engine, this: u32, form: u32) -> bool {
    let form_type = type_of(e, form);
    if form_type == TOPIC_FORM_TYPE {
        let topic = cast(e, form, TYPE_TES_TOPIC);
        if topic == 0 {
            return false;
        }
        let owner = owner_topic(e, this);
        if owner != 0 && owner != topic {
            return e.vcall(owner, SLOT_TOPIC_TEST, &args![topic]).bool();
        }
        false
    } else if form_type == INFO_FORM_TYPE_WORD {
        let info = cast(e, form, TYPE_TES_TOPIC_INFO);
        if info == 0 {
            return false;
        }
        let mine = owner_topic(e, this);
        let theirs = owner_topic(e, info);
        if theirs != 0 && mine != 0 && theirs != mine {
            return e.vcall(mine, SLOT_TOPIC_TEST, &args![theirs]).bool();
        }
        false
    } else {
        typed_call!(
            FAMILY,
            0x0048_4020,
            tesform::type_ranks_before(e, this, form)
        )
    }
}

// Typed from 0061d820
/// The owner topic's condition answer (`thiscall`, `RET 0xC`: a condition, two bytes): 0 unless
/// the condition's first word is the word at `01187020` and the info has an owner topic; with the
/// first byte set, the topic's slot 0x110; when that is 0 and the condition's word at +0xc is 7,
/// `00485be0` with its word at +8 can make it 1.
pub fn owner_condition_answer(
    e: &mut Engine,
    this: u32,
    condition: u32,
    check: u8,
    extra: u8,
) -> u8 {
    if condition == 0 || e.mem.u32(condition) != e.mem.u32(CONDITION_VTABLE_WORD) {
        return 0;
    }
    let topic = owner_topic(e, this);
    if topic == 0 {
        return 0;
    }
    let mut result = 0;
    if check != 0 {
        result = e
            .vcall(
                topic,
                SLOT_TOPIC_CONDITION,
                &args![condition, u32::from(check), u32::from(extra)],
            )
            .u8();
    }
    if result == 0 && e.mem.u32(condition.wrapping_add(0xc)) == 7 {
        let id = e.mem.u32(condition.wrapping_add(8));
        if typed_call!(FAMILY, 0x0048_5be0, tesform::same_low_id(e, topic, id)) {
            result = 1;
        }
    }
    result
}

// Typed from 0061d8c0
/// The owner topic's condition (`thiscall`, `RET 8`: an output, a condition): the output's first
/// word cleared; for a condition of kind 0 whose function word is the word at `01187344`, with an
/// owner topic, the output filled with the word at `01187020`, kind 7, the topic's form id and
/// zeros at +4 and +0x10.
pub fn owner_condition(e: &mut Engine, this: u32, out: u32, condition: u32) {
    if out == 0 {
        return;
    }
    e.mem.set_u32(out, 0);
    if condition == 0 || e.mem.u32(condition.wrapping_add(0xc)) != 0 {
        return;
    }
    if e.mem.u32(condition.wrapping_add(8)) != e.mem.u32(CONDITION_FUNCTION_WORD) {
        return;
    }
    let topic = owner_topic(e, this);
    if topic == 0 {
        return;
    }
    let first = e.mem.u32(CONDITION_VTABLE_WORD);
    e.mem.set_u32(out, first);
    e.mem.set_u32(out.wrapping_add(0xc), 7);
    let id = form_id(e, topic);
    e.mem.set_u32(out.wrapping_add(8), id);
    e.mem.set_u32(out.wrapping_add(4), 0);
    e.mem.set_u32(out.wrapping_add(0x10), 0);
}

// Typed from 0061d950
/// `TESTopicInfo::GetFormDetailedString` (`thiscall`, `RET 4`: a string): the type name, editor
/// id and form id, then the quest, topic and text parts, each built in a stack buffer that stays
/// empty without its object.
pub fn detailed_string(e: &mut Engine, this: u32, string: u32) {
    e.with_stack(0x318, |e, buffers| {
        let quest_part = buffers.addr();
        let topic_part = quest_part.wrapping_add(0x108);
        let text_part = quest_part.wrapping_add(0x210);
        e.mem.set_u8(topic_part, 0);
        let topic = owner_topic(e, this);
        if topic != 0 {
            let id = form_id(e, topic);
            let name = e.vcall(topic, SLOT_NAME, &[]).u32();
            e.call(SPRINTF, &args![topic_part, FORMAT_TOPIC, name, id]);
        }
        e.mem.set_u8(quest_part, 0);
        if topic != 0 && form_flag_test(e, this) != 0 {
            let quest = e.call(TOPIC_QUEST, &args![topic, this]).u32();
            if quest != 0 {
                let id = form_id(e, quest);
                let name = e.vcall(quest, SLOT_QUEST_NAME, &[]).u32();
                e.call(SPRINTF, &args![quest_part, FORMAT_QUEST, name, id]);
            }
        }
        e.mem.set_u8(text_part, 0);
        let list = typed_call!(FAMILY, 0x0061_e780, response_list(e, this, 0u32));
        let response = word_at_0(e, list);
        if response != 0 {
            let text = e.call(GET_RESPONSE_TEXT, &args![response]).u32();
            e.call(SPRINTF, &args![text_part, FORMAT_TEXT, text]);
        }
        let id = form_id(e, this);
        let editor = match e.site(0x0061_da92, &[this]) {
            Some(name) => name,
            None => typed_call!(
                ai::FAMILY,
                0x0040_1280,
                ai::base_process::empty_name(e, Ptr::new(this))
            ),
        };
        let kind = e.call(FORM_TEXT_AT_440E30, &args![this]).u32();
        e.call(
            STRING_PRINTF,
            &args![
                string,
                FORMAT_DETAILED,
                kind,
                editor,
                id,
                quest_part,
                topic_part,
                text_part
            ],
        );
    });
}

// Typed from 0061dad0
/// The info's save game load (`thiscall`, `RET 8`: flags, a word): `TESForm::LoadGame`, then
/// said-once set with flag bit 31.
pub fn load_game(e: &mut Engine, this: u32, flags: u32, word: u32) {
    typed_call!(
        FAMILY,
        0x0048_4c50,
        tesform::load_game(e, this, flags, word)
    );
    if flags & SAID_FLAG != 0 {
        e.mem.set_u8(this.wrapping_add(SAID_ONCE), 1);
    }
}

/// `004534f0` (the base hook, which does nothing).
fn base_hook(e: &mut Engine, this: u32, value: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0045_34f0,
        dispatch::refs::nothing_2(e, this, value)
    );
}

// Typed from 0061db00
/// The info's revert (`thiscall`, `RET 4`: flags): `004534f0`, then said-once cleared with flag
/// bit 31.
pub fn revert(e: &mut Engine, this: u32, flags: u32) {
    base_hook(e, this, flags);
    if flags & SAID_FLAG != 0 {
        e.mem.set_u8(this.wrapping_add(SAID_ONCE), 0);
    }
}

// Typed from 0061db30
/// The info's buffered load (`thiscall`, `RET 4`: a load buffer): `00484da0`, then said-once set
/// when the buffer's save kind (`00428110`, the unaligned word at +0x17, in place) has bit 31.
pub fn load_flags(e: &mut Engine, this: u32, buffer: u32) {
    typed_call!(FAMILY, 0x0048_4da0, tesform::read_flags(e, this, buffer));
    if e.mem.u32(buffer.wrapping_add(SAVE_KIND_AT)) & SAID_FLAG != 0 {
        e.mem.set_u8(this.wrapping_add(SAID_ONCE), 1);
    }
}

/// Whether the flag word at `flags` has bit 31 (`004280f0`, in place).
fn buffer_flag_test(e: &mut Engine, flags: u32) -> bool {
    e.mem.u32(flags) & SAID_FLAG != 0
}

// Typed from 0061db80
/// The info's buffered save (`thiscall`, `RET 4`: a save buffer): `004534f0`, then said-once
/// cleared when the buffer's flags (`0042ce30`) have bit 31.
pub fn save_flags(e: &mut Engine, this: u32, buffer: u32) {
    base_hook(e, this, buffer);
    let said = e.with_stack(4, |e, local| {
        let flags = typed_call!(
            extra_data::FAMILY,
            0x0042_ce30,
            extra_data::classes::buffer_flags_to(e, buffer, local.addr())
        );
        buffer_flag_test(e, flags)
    });
    if said {
        e.mem.set_u8(this.wrapping_add(SAID_ONCE), 0);
    }
}

// Typed from 0061e0f0
/// Copies conditions into the info's (`thiscall`, `RET 4`: conditions or null; `00680a70` with
/// the info as owner); without any, an empty stack conditions object is copied.
pub fn copy_conditions(e: &mut Engine, this: u32, source: u32) {
    let target = this.wrapping_add(INFO_CONDITIONS);
    if source != 0 {
        e.call(CONDITIONS_COPY, &args![target, source, this]);
        return;
    }
    e.with_stack(8, |e, empty| {
        let empty = empty.addr();
        typed_call!(FAMILY, 0x0068_0890, conditions::construct(e, empty));
        e.call(CONDITIONS_COPY, &args![target, empty, this]);
        typed_call!(FAMILY, 0x0068_08b0, conditions::destruct(e, empty));
    });
}

// Typed from 0061e330
/// The info's copy (`thiscall`, `RET 4`: a form): for a `TESTopicInfo`, its components, data
/// word, topics, responses, prompt, +0x40 form, locations, speaker, result scripts, index,
/// conditions, conversation data and `004013e0` flag.
pub fn copy(e: &mut Engine, this: u32, form: u32) {
    let source = cast(e, form, TYPE_TES_TOPIC_INFO);
    if source == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this, form)
    );
    let at = typed_call!(FAMILY, 0x0061_e5e0, data(e, source));
    let word = e.mem.u32(at);
    e.mem.set_u32(this.wrapping_add(INFO_DATA), word);
    typed_call!(FAMILY, 0x0061_d250, clear_topics(e, this));
    e.with_stack(4, |e, slot| {
        let node = topics(e, source);
        append_items(e, node, |e| topics(e, this), slot.addr());
    });
    typed_call!(FAMILY, 0x0061_d230, clear_shared_responses(e, this));
    let list = typed_call!(FAMILY, 0x0061_e780, response_list(e, source, 0u32));
    let mut response = word_at_0(e, list);
    while response != 0 {
        let copy = new_response(e);
        e.call(RESPONSE_COPY, &args![copy, response]);
        let list = typed_call!(FAMILY, 0x0061_e780, response_list(e, this, 0u32));
        typed_call!(FAMILY, 0x0061_cc60, append_response(e, list, copy));
        response = next_response(e, response);
    }
    let holder = typed_call!(FAMILY, 0x0046_10d0, unplaced_members::member_28(e, source));
    let text = word_at_0(e, holder);
    typed_call!(FAMILY, 0x0061_cfd0, set_prompt(e, this, text));
    let other = e.mem.u32(source.wrapping_add(INFO_WORD_40));
    if other == 0 {
        set_linked_form(e, this, 0);
    } else {
        let form_type = type_of(e, other);
        if form_type == FORM_TYPE_56 || form_type == FORM_TYPE_59 {
            let other = e.mem.u32(source.wrapping_add(INFO_WORD_40));
            set_linked_form(e, this, other);
        } else {
            let other = e.mem.u32(source.wrapping_add(INFO_WORD_40));
            e.mem.set_u32(this.wrapping_add(INFO_WORD_40), other);
        }
    }
    let location = typed_call!(
        ai::FAMILY,
        0x0080_41a0,
        ai::actor_frame::generic_location(e, Ptr::new(source))
    );
    e.call(SET_DIFFICULTY, &args![this, location]);
    let speaker = e.call(SPEAKER, &args![source]).u32();
    set_speaker(e, this, speaker);
    for index in 0..2u32 {
        let from = typed_call!(FAMILY, 0x0061_eb60, result_script(e, source, index));
        let to = typed_call!(FAMILY, 0x0061_eb60, result_script(e, this, index));
        e.call(SCRIPT_COPY, &args![to, from]);
    }
    let info_index = u32::from(info_index(e, source));
    e.call(SET_INFO_INDEX, &args![this, info_index]);
    let conditions = at_0x18(e, source);
    typed_call!(FAMILY, 0x0061_e0f0, copy_conditions(e, this, conditions));
    if e.call(CONVERSATION_DATA, &args![source]).u32() != 0 {
        let data = e.call(CONVERSATION_DATA, &args![source]).u32();
        typed_call!(FAMILY, 0x0061_e180, set_conversation(e, this, data));
    }
    let location = typed_call!(
        multibound::FAMILY,
        0x0067_33e0,
        multibound::getters::word_at_48(e, Ptr::new(source))
    );
    e.call(SET_SECOND_GENERIC_LOCATION, &args![this, location]);
    let flag = u32::from(form_flag_test(e, source));
    set_flag_8(e, this, flag);
}

// Typed from 0061e5e0
/// The info's data (`this + 0x23`).
pub fn data(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(INFO_DATA)
}
