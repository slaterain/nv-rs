//! The `DialogueItem` unit (the translation is engine-fallout-interface's
//! `units/fallout_dialogue/dialogueitem.rs`, which these functions replace at the same
//! addresses): the item's life (constructors, destructor, response walk), its response
//! queries, and the older and newer save formats' size, writer and reader of it.
//!
//! Native as the rest of the family is: the embedded `BSSimpleList`'s node helpers (the item,
//! the next node, emptiness), the list constructor and the plain fields of the save/load code
//! are read and written in place, the family's own functions are called with `typed_call!`,
//! and every other call the exe makes stays a call by address, in the exe's order. The
//! exception frames (`FS:[0]`) are not translated, as in the translation.

use engine_core::prelude::*;
use engine_core::typed_call;

layout! {
    /// `DialogueItem` (Xbox PDB), 0x1c bytes.
    pub struct DialogueItem: 0x1c {
        /// `lResponses` (Xbox PDB): `BSSimpleList<DialogueResponse *>`, inline.
        0x00 lResponses: u32,
        /// `pCurrentResponse` (Xbox PDB): `BSSimpleList<DialogueResponse *>*`.
        0x08 pCurrentResponse: u32,
        /// `pInfo` (Xbox PDB): `TESTopicInfo*`.
        0x0C pInfo: u32,
        /// `pTopic` (Xbox PDB): `TESTopic*`.
        0x10 pTopic: u32,
        /// `pQuest` (Xbox PDB): `TESQuest*`.
        0x14 pQuest: u32,
        /// `pSpeaker` (Xbox PDB): `TESObjectREFR*`.
        0x18 pSpeaker: u32,
    }
}

/// The list destructor `0046ffb0` and the add `00905820` (thiscall, one word: the address of
/// the item); the removal of the head `0063f7b0`.
const LIST_DESTRUCTOR: u32 = 0x0046_ffb0;
const LIST_ADD: u32 = 0x0090_5820;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
/// The response-list iterator constructor `0044dee0` and destructor `0061f440`
/// (thiscall).
const ITERATOR_CONSTRUCTOR: u32 = 0x0044_dee0;
const ITERATOR_DESTRUCTOR: u32 = 0x0061_f440;
/// `TESTopicInfo::CloneResponseList` (engine map, `0061e760`, `thiscall`, one word: the
/// iterator to fill).
const CLONE_RESPONSE_LIST: u32 = 0x0061_e760;
/// The allocator `00401000` and the free `00401030` (`cdecl`, one word).
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
/// The `BSStringT<char>` destructor `004037d0` (`thiscall`).
const STRING_DESTRUCTOR: u32 = 0x0040_37d0;
/// `00579200` (`thiscall`), `TESTopicInfo::AddTopicList` (`0061f150`, `thiscall`) and
/// `TESTopicInfo::RunResult` (`0061f170`, `thiscall`, two words).
const INFO_TEST: u32 = 0x0057_9200;
const ADD_TOPIC_LIST: u32 = 0x0061_f150;
const RUN_RESULT: u32 = 0x0061_f170;
/// `005b5e40` (`cdecl`, one word: a message) with the messages at `0107dba8` and
/// `0107dc20`.
const REPORT_MESSAGE: u32 = 0x005b_5e40;
const MISSING_RESPONSE_MESSAGE: u32 = 0x0107_dba8;
const INDEX_TOO_LARGE_MESSAGE: u32 = 0x0107_dc20;
/// `BGSSaveGameBuffer` writers (`thiscall`): `StartVariableSizedValue` (`00865f20`),
/// `SaveVariableSizedValue_ov2` (`00865ff0`, two words), the raw write `00865e50` (three
/// words: address, size, 0) and `SaveFormID_ov2` (`00865df0`, two words).
const START_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f20;
const SAVE_VARIABLE_SIZED_VALUE: u32 = 0x0086_5ff0;
const SAVE_DATA: u32 = 0x0086_5e50;
const SAVE_FORM_ID: u32 = 0x0086_5df0;
/// The save/load singleton holder (`011de45c`) and its `thiscall` helpers: `00825c00` (the
/// address the next byte goes to), `008579b0` (write: address, size), `00857a10`
/// (`TESSaveLoadGame::SaveNumericID`: address, size), `008579e0` (read: address, size) and
/// `00857aa0` (`TESSaveLoadGame::LoadNumericID`: address, size).
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const SAVE_WRITE: u32 = 0x0085_79b0;
const SAVE_NUMERIC_ID: u32 = 0x0085_7a10;
const LOAD_READ: u32 = 0x0085_79e0;
const LOAD_NUMERIC_ID: u32 = 0x0085_7aa0;
/// `BGSLoadGameBuffer` readers (`thiscall` on the buffer): `LoadVariableSizedValue`
/// (`00864a60`), the raw read `00864980` (address, size), `LoadFormID` (`008648a0`) and
/// `LoadFormID_ov2` (`008648e0`, one word: where the form goes).
const LOAD_VARIABLE_SIZED_VALUE: u32 = 0x0086_4a60;
const LOAD_DATA: u32 = 0x0086_4980;
const LOAD_FORM_ID: u32 = 0x0086_48a0;
const LOAD_FORM_ID_INTO: u32 = 0x0086_48e0;
/// `004839c0` (`cdecl`, one word: a form) and `__RTDynamicCast` (`00ec43fb`, `cdecl`: object,
/// 0, source type, target type, 0).
const FORM_CAST_SOURCE: u32 = 0x0048_39c0;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The type descriptors the casts use: the source `01183028` and the targets for `pInfo`
/// (`01184738`), `pTopic` (`01184720`), `pQuest` (`01186500`) and `pSpeaker` (`011841cc`).
const FORM_TYPE: u32 = 0x0118_3028;
const INFO_TYPE: u32 = 0x0118_4738;
const TOPIC_TYPE: u32 = 0x0118_4720;
const QUEST_TYPE: u32 = 0x0118_6500;
const SPEAKER_TYPE: u32 = 0x0118_41cc;

/// The `BSSimpleList` constructor (`0096a2d0`, thiscall: clears item and next).
fn list_construct(e: &mut Engine, at: u32) {
    e.mem.set_u32(at, 0);
    e.mem.set_u32(at.wrapping_add(4), 0);
}

/// The item of a list node (`006815c0`: the node itself).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

/// The next node (`00726070`: the word at +4).
fn node_next(e: &mut Engine, node: u32) -> u32 {
    e.mem.u32(node.wrapping_add(4))
}

/// Whether a list node is empty (`008256d0`: both words zero, +4 read first).
fn list_is_empty(e: &mut Engine, node: u32) -> bool {
    e.mem.u32(node.wrapping_add(4)) == 0 && e.mem.u32(node) == 0
}

/// The word at +0 (`00559450`), with JIP LN NVSE's null check.
fn word_at_0(e: &mut Engine, at: u32) -> u32 {
    if at == 0 {
        return leaf::word_at_0_of_null(e);
    }
    e.mem.u32(at)
}

/// The word at +0x28 (`0045cd60`).
fn word_at_28(e: &mut Engine, at: u32) -> u32 {
    e.mem.u32(at.wrapping_add(0x28))
}

/// The word at +0xc (`0084e3a0`).
fn word_at_c(e: &mut Engine, at: u32) -> u32 {
    e.mem.u32(at.wrapping_add(0xc))
}

/// The save/load singleton.
fn save_load(e: &Engine) -> u32 {
    e.global::<u32>(SAVE_LOAD_GAME)
}

/// The save/load game object's buffer position (`00825c00`: the word at +0x14).
fn save_position(e: &mut Engine) -> u32 {
    let saver = save_load(e);
    e.mem.u32(saver.wrapping_add(0x14))
}

/// `__RTDynamicCast(004839c0(form), 0, 01183028, target, 0)`.
fn cast_form(e: &mut Engine, form: u32, target: u32) -> u32 {
    let object = e.call(FORM_CAST_SOURCE, &args![form]).u32();
    e.call(DYNAMIC_CAST, &args![object, 0u32, FORM_TYPE, target, 0u32])
        .u32()
}

// Typed from 0083c4d0
/// `DialogueItem::DialogueItem` (engine map; `thiscall`): constructs the response list
/// (`0096a2d0`) and clears `pInfo`, `pTopic`, `pQuest`, `pSpeaker` and `pCurrentResponse`.
/// Returns `this`.
pub fn dialogue_item_default_constructor(
    e: &mut Engine,
    this: Ptr<DialogueItem>,
) -> Ptr<DialogueItem> {
    list_construct(e, this.addr());
    e.set(this, DialogueItem::pInfo, 0);
    e.set(this, DialogueItem::pTopic, 0);
    e.set(this, DialogueItem::pQuest, 0);
    e.set(this, DialogueItem::pSpeaker, 0);
    e.set(this, DialogueItem::pCurrentResponse, 0);
    this
}

// Typed from 0083c520
/// `DialogueItem::DialogueItem_ov2` (engine map; `thiscall`, `RET 0x10`: quest, topic,
/// info, speaker): constructs the response list and clears `pCurrentResponse` and `pInfo`.
/// With a topic, an info and a quest it keeps all four and makes one `DialogueResponse`
/// (0x2c bytes, `0083d280` with the four and the info's response node; null when the
/// allocation fails) for each response of the info (an iterator on the stack filled by
/// `TESTopicInfo::CloneResponseList`), adding each to the list. Returns `this`.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn dialogue_item_constructor(
    e: &mut Engine,
    this: Ptr<DialogueItem>,
    quest: u32,
    topic: u32,
    info: u32,
    speaker: u32,
) -> Ptr<DialogueItem> {
    list_construct(e, this.addr());
    e.set(this, DialogueItem::pCurrentResponse, 0);
    e.set(this, DialogueItem::pInfo, 0);
    if topic == 0 || info == 0 || quest == 0 {
        return this;
    }
    e.set(this, DialogueItem::pInfo, info);
    e.set(this, DialogueItem::pTopic, topic);
    e.set(this, DialogueItem::pQuest, quest);
    e.set(this, DialogueItem::pSpeaker, speaker);
    e.with_stack(8, |e, locals| {
        let iterator = locals.addr();
        let item = iterator + 4;
        e.call(ITERATOR_CONSTRUCTOR, &args![iterator]);
        e.call(CLONE_RESPONSE_LIST, &args![info, iterator]);
        let mut node = word_at_0(e, iterator);
        while node != 0 {
            let block = e.call(ALLOCATE, &args![0x2cu32]).u32();
            let response = if block != 0 {
                typed_call!(
                    super::FAMILY,
                    0x0083_d280,
                    super::dialogue_response::dialogue_response_constructor(
                        e,
                        Ptr::new(block),
                        quest,
                        topic,
                        info,
                        speaker,
                        node
                    )
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(item, response);
            e.call(LIST_ADD, &args![this, item]);
            node = word_at_28(e, node);
        }
        e.call(ITERATOR_DESTRUCTOR, &args![iterator]);
    });
    this
}

// Typed from 0083c670
/// `DialogueItem::~DialogueItem` (engine map; `thiscall`): while the response list is not
/// empty, deletes its first response ([`fn_0083c720`] with 1, when not null) and removes
/// it (`0063f7b0`); then destroys the list (`0046ffb0`).
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn dialogue_item_destructor(e: &mut Engine, this: Ptr<DialogueItem>) {
    let list = this.addr();
    while list != 0 && !list_is_empty(e, list) {
        let response = node_item(e, list);
        if response != 0 {
            typed_call!(
                super::FAMILY,
                0x0083_c720,
                fn_0083c720(e, Ptr::new(response), 1)
            );
        }
        e.call(LIST_REMOVE_HEAD, &args![list]);
    }
    e.call(LIST_DESTRUCTOR, &args![this]);
}

// Typed from 0083c720
/// The `DialogueResponse` scalar deleting destructor (unnamed in the engine map;
/// `thiscall`, `RET 4`: the flags): runs [`fn_0083c750`] and frees the response
/// (`00401030`) when bit 0 of the flags is set. Returns `this`.
pub fn fn_0083c720(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0083_c750, fn_0083c750(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 0083c750
/// The `DialogueResponse` destructor body (unnamed in the engine map; `thiscall`):
/// destroys `cVoice` (+0x10) and then `cText` (+0) (`BSStringT<char>`, `004037d0`).
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn fn_0083c750(e: &mut Engine, this: Ptr) {
    e.call(STRING_DESTRUCTOR, &args![this.addr().wrapping_add(0x10)]);
    e.call(STRING_DESTRUCTOR, &args![this]);
}

// Typed from 0083c7b0
/// `DialogueItem::FirstResponse` (engine map; `thiscall`): points `pCurrentResponse` at
/// the list's first node and answers whether it holds a response.
pub fn dialogue_item_first_response(e: &mut Engine, this: Ptr<DialogueItem>) -> bool {
    e.set(this, DialogueItem::pCurrentResponse, this.addr());
    let current = e.get(this, DialogueItem::pCurrentResponse);
    node_item(e, current) != 0
}

// Typed from 0083c7e0
/// `DialogueItem::NextResponse` (engine map; `thiscall`): moves `pCurrentResponse` to the
/// next node (when it is set) and answers whether it is still set.
pub fn dialogue_item_next_response(e: &mut Engine, this: Ptr<DialogueItem>) -> bool {
    let current = e.get(this, DialogueItem::pCurrentResponse);
    if current != 0 {
        let next = node_next(e, current);
        e.set(this, DialogueItem::pCurrentResponse, next);
    }
    e.get(this, DialogueItem::pCurrentResponse) != 0
}

// Typed from 0083c820
/// `DialogueItem::GetCurrentResponse` (engine map; `thiscall`): the response of
/// `pCurrentResponse`, or null when it is not set.
pub fn dialogue_item_get_current_response(e: &mut Engine, this: Ptr<DialogueItem>) -> u32 {
    let current = e.get(this, DialogueItem::pCurrentResponse);
    if current == 0 {
        return 0;
    }
    node_item(e, current)
}

// Typed from 0083c850
/// `DialogueItem::RunResult` (engine map; `thiscall`, `RET 4`: a word passed on): when there
/// is an info and its `00579200` answers false, adds its topic list
/// (`TESTopicInfo::AddTopicList`) and runs its result script (`TESTopicInfo::RunResult`
/// with the word and `pSpeaker`).
pub fn dialogue_item_run_result(e: &mut Engine, this: Ptr<DialogueItem>, value: u32) {
    let info = e.get(this, DialogueItem::pInfo);
    if info == 0 || e.call(INFO_TEST, &args![info]).u8() != 0 {
        return;
    }
    e.call(ADD_TOPIC_LIST, &args![info]);
    let speaker = e.get(this, DialogueItem::pSpeaker);
    let info = e.get(this, DialogueItem::pInfo);
    e.call(RUN_RESULT, &args![info, value, speaker]);
}

// Typed from 0083c900
/// `DialogueItem::GetDialogueResponseIndex` (engine map; `thiscall`, `RET 4`: a response):
/// the 16-bit index of the response in the list, counting from 0 until the list ends or
/// an empty node is reached. A response not found reports the message at `0107dba8`
/// (`005b5e40`) and answers 0.
pub fn dialogue_item_get_dialogue_response_index(
    e: &mut Engine,
    this: Ptr<DialogueItem>,
    response: u32,
) -> u16 {
    let mut index = 0u16;
    let mut node = this.addr();
    while node != 0 && !list_is_empty(e, node) {
        if node_item(e, node) == response {
            return index;
        }
        index = index.wrapping_add(1);
        node = node_next(e, node);
    }
    e.call(REPORT_MESSAGE, &args![MISSING_RESPONSE_MESSAGE]);
    0
}

// Typed from 0083c8a0
/// `DialogueItem::SetCurrentResponse` (engine map; `thiscall`, `RET 4`: a response): points
/// `pCurrentResponse` at the first node holding the response, searching until the list ends or
/// an empty node is reached; unchanged when not found.
pub fn dialogue_item_set_current_response(e: &mut Engine, this: Ptr<DialogueItem>, response: u32) {
    let mut node = this.addr();
    while node != 0 && !list_is_empty(e, node) {
        if node_item(e, node) == response {
            e.set(this, DialogueItem::pCurrentResponse, node);
            return;
        }
        node = node_next(e, node);
    }
}

// Typed from 0083c970
/// `DialogueItem::GetDialogueResponseByIndex` (engine map; `thiscall`, `RET 4`: a 16-bit index,
/// compared sign-extended): the response at the index, counting from 0 until the list ends or
/// an empty node is reached; past the end it reports the message at `0107dc20` (`005b5e40`) and
/// answers 0.
pub fn dialogue_item_get_dialogue_response_by_index(
    e: &mut Engine,
    this: Ptr<DialogueItem>,
    index: u32,
) -> u32 {
    #[allow(clippy::cast_possible_truncation)]
    let wanted = index as u16 as i16;
    let mut count = 0i16;
    let mut node = this.addr();
    while node != 0 && !list_is_empty(e, node) {
        if count == wanted {
            return node_item(e, node);
        }
        count = count.wrapping_add(1);
        node = node_next(e, node);
    }
    e.call(REPORT_MESSAGE, &args![INDEX_TOO_LARGE_MESSAGE]);
    0
}

// Typed from 0083c9e0
/// Unnamed (`thiscall`): the item's save size as a 16-bit value: 1, plus each response's size
/// (`0083d420`, `AX`) until the list ends or an empty node is reached, plus 1 and four times 4,
/// all in 16 bits (`AX`).
pub fn fn_0083c9e0(e: &mut Engine, this: Ptr<DialogueItem>) -> u16 {
    let mut size = 1u16;
    let mut node = this.addr();
    while node != 0 && !list_is_empty(e, node) {
        let response = node_item(e, node);
        let part = typed_call!(
            super::FAMILY,
            0x0083_d420,
            super::dialogue_response::fn_0083d420(e, Ptr::new(response))
        );
        size = size.wrapping_add(part);
        node = node_next(e, node);
    }
    size.wrapping_add(1)
        .wrapping_add(4)
        .wrapping_add(4)
        .wrapping_add(4)
        .wrapping_add(4)
}

// Typed from 0083ca90
/// `DialogueItem::SaveGame` (engine map; named `_ov1` here because [`dialogue_item_save_game`]
/// is the translation of `SaveGame_ov2`; `thiscall`; the older save path through the
/// `TESSaveLoadGame` at `011de45c`): a count byte is written (`008579b0`) and its place kept
/// (`00825c00`); every response until the list ends or an empty node is reached saves itself
/// (`0083d490`) and is counted; the count goes into its place. Then the index byte of the
/// current response ([`dialogue_item_get_dialogue_response_index`], `0xff` without one) and the
/// save ids (`0084e3a0`, 0 for none) of `pInfo`, `pTopic`, `pQuest` and `pSpeaker`
/// (`SaveNumericID`, 4 bytes each).
pub fn dialogue_item_save_game_ov1(e: &mut Engine, this: Ptr<DialogueItem>) {
    e.with_stack(0x10, |e, locals| {
        let count_at = locals.addr();
        let index_at = locals.addr() + 4;
        let id_at = locals.addr() + 8;
        e.mem.set_u8(count_at, 0);
        let place = save_position(e);
        let saver = save_load(e);
        e.call(SAVE_WRITE, &args![saver, count_at, 1u32]);
        let mut node = this.addr();
        while node != 0 && !list_is_empty(e, node) {
            let response = node_item(e, node);
            typed_call!(
                super::FAMILY,
                0x0083_d490,
                super::dialogue_response::fn_0083d490(e, Ptr::new(response))
            );
            let count = e.mem.u8(count_at).wrapping_add(1);
            e.mem.set_u8(count_at, count);
            node = node_next(e, node);
        }
        let count = e.mem.u8(count_at);
        e.mem.set_u8(place, count);
        e.mem.set_u8(index_at, 0xff);
        let current = e.get(this, DialogueItem::pCurrentResponse);
        if current != 0 {
            let response = node_item(e, current);
            let index = typed_call!(
                super::FAMILY,
                0x0083_c900,
                dialogue_item_get_dialogue_response_index(e, this, response)
            );
            #[allow(clippy::cast_possible_truncation)]
            e.mem.set_u8(index_at, index as u8);
        }
        let saver = save_load(e);
        e.call(SAVE_WRITE, &args![saver, index_at, 1u32]);
        for field in [
            DialogueItem::pInfo,
            DialogueItem::pTopic,
            DialogueItem::pQuest,
            DialogueItem::pSpeaker,
        ] {
            e.mem.set_u32(id_at, 0);
            let form = e.get(this, field);
            if form != 0 {
                let id = word_at_c(e, form);
                e.mem.set_u32(id_at, id);
            }
            let saver = save_load(e);
            e.call(SAVE_NUMERIC_ID, &args![saver, id_at, 4u32]);
        }
    });
}

// Typed from 0083cc10
/// `DialogueItem::LoadGame` (engine map; `thiscall`; the older load path through the
/// `TESSaveLoadGame` at `011de45c`): reads a count byte and makes that many responses
/// (`operator new(0x2c)`, `0083d1e0`, null when the allocation fails), each loading itself
/// (`0083d550`) and added to the list (`00905820`); an index byte (-1: `pCurrentResponse`
/// cleared, otherwise sign-extended to [`dialogue_item_get_dialogue_response_by_index`] and
/// [`dialogue_item_set_current_response`]); then the numeric ids of `pInfo`, `pTopic` and
/// `pQuest`, each cast to its type when not 0 (a 0 leaves the field unchanged), and
/// `pSpeaker`'s word as it is read.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn dialogue_item_load_game(e: &mut Engine, this: Ptr<DialogueItem>) {
    e.with_stack(0x10, |e, locals| {
        let count_at = locals.addr();
        let index_at = locals.addr() + 1;
        let response_at = locals.addr() + 4;
        let id_at = locals.addr() + 8;
        let loader = save_load(e);
        e.call(LOAD_READ, &args![loader, count_at, 1u32]);
        let mut index = 0u32;
        while index < u32::from(e.mem.u8(count_at)) {
            let block = e.call(ALLOCATE, &args![0x2cu32]).u32();
            let response = if block != 0 {
                typed_call!(
                    super::FAMILY,
                    0x0083_d1e0,
                    super::dialogue_response::dialogue_response_default_constructor(
                        e,
                        Ptr::new(block)
                    )
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(response_at, response);
            typed_call!(
                super::FAMILY,
                0x0083_d550,
                super::dialogue_response::fn_0083d550(e, Ptr::new(response))
            );
            e.call(LIST_ADD, &args![this, response_at]);
            index = index.wrapping_add(1);
        }
        let loader = save_load(e);
        e.call(LOAD_READ, &args![loader, index_at, 1u32]);
        let current = e.mem.u8(index_at) as i8;
        if current == -1 {
            e.set(this, DialogueItem::pCurrentResponse, 0);
        } else {
            let wide = u32::from(i16::from(current) as u16);
            let response = typed_call!(
                super::FAMILY,
                0x0083_c970,
                dialogue_item_get_dialogue_response_by_index(e, this, wide)
            );
            typed_call!(
                super::FAMILY,
                0x0083_c8a0,
                dialogue_item_set_current_response(e, this, response)
            );
        }
        for (field, target) in [
            (DialogueItem::pInfo, INFO_TYPE),
            (DialogueItem::pTopic, TOPIC_TYPE),
            (DialogueItem::pQuest, QUEST_TYPE),
        ] {
            let loader = save_load(e);
            e.call(LOAD_NUMERIC_ID, &args![loader, id_at, 4u32]);
            let form = e.mem.u32(id_at);
            if form != 0 {
                let cast = cast_form(e, form, target);
                e.set(this, field, cast);
            }
        }
        let loader = save_load(e);
        e.call(LOAD_NUMERIC_ID, &args![loader, id_at, 4u32]);
        let speaker = e.mem.u32(id_at);
        e.set(this, DialogueItem::pSpeaker, speaker);
    });
}

// Typed from 0083cdf0
/// Unnamed (`thiscall`): with a speaker, casts it (`004839c0`, `__RTDynamicCast` to the type
/// `011841cc`) and keeps the result in `pSpeaker`.
pub fn fn_0083cdf0(e: &mut Engine, this: Ptr<DialogueItem>) {
    let speaker = e.get(this, DialogueItem::pSpeaker);
    if speaker != 0 {
        let cast = cast_form(e, speaker, SPEAKER_TYPE);
        e.set(this, DialogueItem::pSpeaker, cast);
    }
}

// Typed from 0083cf40
/// `DialogueItem::LoadGame_ov2` (engine map; `thiscall`, `RET 4`: the load buffer): a count
/// (`LoadVariableSizedValue`) of responses, each made (`operator new(0x2c)`, `0083d1e0`, null
/// when the allocation fails), loaded (`0083d740` with the buffer) and added to the list; a
/// 16-bit index (2 bytes into a local set to -1; when not -1,
/// [`dialogue_item_get_dialogue_response_by_index`] and [`dialogue_item_set_current_response`]);
/// `pInfo`, `pTopic` and `pQuest` from `LoadFormID`, each cast to its type; `pSpeaker` through
/// `LoadFormID_ov2`.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn dialogue_item_load_game_ov2(e: &mut Engine, this: Ptr<DialogueItem>, buffer: u32) {
    let count = e.call(LOAD_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    e.with_stack(8, |e, locals| {
        let response_at = locals.addr();
        let index_at = locals.addr() + 4;
        let mut index = 0u32;
        while index < count {
            let block = e.call(ALLOCATE, &args![0x2cu32]).u32();
            let response = if block != 0 {
                typed_call!(
                    super::FAMILY,
                    0x0083_d1e0,
                    super::dialogue_response::dialogue_response_default_constructor(
                        e,
                        Ptr::new(block)
                    )
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(response_at, response);
            typed_call!(
                super::FAMILY,
                0x0083_d740,
                super::dialogue_response::dialogue_response_load_game(
                    e,
                    Ptr::new(response),
                    buffer
                )
            );
            e.call(LIST_ADD, &args![this, response_at]);
            index = index.wrapping_add(1);
        }
        e.mem.set_u16(index_at, 0xffff);
        e.call(LOAD_DATA, &args![buffer, index_at, 2u32]);
        let current = e.mem.u16(index_at);
        if current as i16 != -1 {
            let response = typed_call!(
                super::FAMILY,
                0x0083_c970,
                dialogue_item_get_dialogue_response_by_index(e, this, u32::from(current))
            );
            typed_call!(
                super::FAMILY,
                0x0083_c8a0,
                dialogue_item_set_current_response(e, this, response)
            );
        }
    });
    for (field, target) in [
        (DialogueItem::pInfo, INFO_TYPE),
        (DialogueItem::pTopic, TOPIC_TYPE),
        (DialogueItem::pQuest, QUEST_TYPE),
    ] {
        let form = e.call(LOAD_FORM_ID, &args![buffer]).u32();
        let cast = cast_form(e, form, target);
        e.set(this, field, cast);
    }
    e.call(
        LOAD_FORM_ID_INTO,
        &args![buffer, this.addr() + DialogueItem::pSpeaker.off],
    );
}

// Typed from 0083d0d0
/// `DialogueItem::InitLoadGame` (engine map; `thiscall`, `RET 4`: one word it does not read):
/// `pSpeaker` becomes its cast (`004839c0`, `__RTDynamicCast` to the type `011841cc`), or 0.
pub fn dialogue_item_init_load_game(e: &mut Engine, this: Ptr<DialogueItem>, _unused_1: u32) {
    let speaker = e.get(this, DialogueItem::pSpeaker);
    let cast = if speaker != 0 {
        cast_form(e, speaker, SPEAKER_TYPE)
    } else {
        0
    };
    e.set(this, DialogueItem::pSpeaker, cast);
}

// Typed from 0083ce40
/// `DialogueItem::SaveGame_ov2` (engine map; `thiscall`, `RET 4`: the save buffer): saves
/// every non-null response (`DialogueResponse::SaveGame`) as one variable-sized value of
/// their count, then the 16-bit index of the current response (-1 without one; two bytes)
/// and the form ids of `pInfo`, `pTopic`, `pQuest` and `pSpeaker`.
pub fn dialogue_item_save_game(e: &mut Engine, this: Ptr<DialogueItem>, buffer: u32) {
    let mut count = 0u32;
    let mark = e.call(START_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    let mut node = this.addr();
    while node != 0 {
        let response = node_item(e, node);
        if response != 0 {
            typed_call!(
                super::FAMILY,
                0x0083_d690,
                super::dialogue_response::dialogue_response_save_game(
                    e,
                    Ptr::new(response),
                    buffer
                )
            );
            count = count.wrapping_add(1);
        }
        node = node_next(e, node);
    }
    e.call(SAVE_VARIABLE_SIZED_VALUE, &args![buffer, count, mark]);
    let current = e.get(this, DialogueItem::pCurrentResponse);
    let index = if current != 0 {
        let response = node_item(e, current);
        // CWDE: the index sign-extended.
        i32::from(typed_call!(
            super::FAMILY,
            0x0083_c900,
            dialogue_item_get_dialogue_response_index(e, this, response)
        ) as i16)
    } else {
        -1
    };
    e.with_stack(4, |e, word| {
        #[allow(clippy::cast_possible_truncation)]
        e.mem.set_u16(word.addr(), index as u16);
        e.call(SAVE_DATA, &args![buffer, word, 2u32, 0u32]);
    });
    for field in [
        DialogueItem::pInfo,
        DialogueItem::pTopic,
        DialogueItem::pQuest,
        DialogueItem::pSpeaker,
    ] {
        let form = e.get(this, field);
        e.call(SAVE_FORM_ID, &args![buffer, form, 0u32]);
    }
}

/// This file's typed functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0083_c4d0,
            dialogue_item_default_constructor(Ptr<DialogueItem>) -> Ptr<DialogueItem>
        ),
        entry!(
            0x0083_c520,
            dialogue_item_constructor(Ptr<DialogueItem>, u32, u32, u32, u32) -> Ptr<DialogueItem>
        ),
        entry!(0x0083_c670, dialogue_item_destructor(Ptr<DialogueItem>)),
        entry!(0x0083_c720, fn_0083c720(Ptr, u32) -> Ptr),
        entry!(0x0083_c750, fn_0083c750(Ptr)),
        entry!(
            0x0083_c7b0,
            dialogue_item_first_response(Ptr<DialogueItem>) -> bool
        ),
        entry!(
            0x0083_c7e0,
            dialogue_item_next_response(Ptr<DialogueItem>) -> bool
        ),
        entry!(
            0x0083_c820,
            dialogue_item_get_current_response(Ptr<DialogueItem>) -> u32
        ),
        entry!(
            0x0083_c850,
            dialogue_item_run_result(Ptr<DialogueItem>, u32)
        ),
        entry!(
            0x0083_c900,
            dialogue_item_get_dialogue_response_index(Ptr<DialogueItem>, u32) -> u16
        ),
        entry!(
            0x0083_c8a0,
            dialogue_item_set_current_response(Ptr<DialogueItem>, u32)
        ),
        entry!(
            0x0083_c970,
            dialogue_item_get_dialogue_response_by_index(Ptr<DialogueItem>, u32) -> u32
        ),
        entry!(0x0083_c9e0, fn_0083c9e0(Ptr<DialogueItem>) -> u16),
        entry!(0x0083_ca90, dialogue_item_save_game_ov1(Ptr<DialogueItem>)),
        entry!(0x0083_cc10, dialogue_item_load_game(Ptr<DialogueItem>)),
        entry!(0x0083_cdf0, fn_0083cdf0(Ptr<DialogueItem>)),
        entry!(
            0x0083_cf40,
            dialogue_item_load_game_ov2(Ptr<DialogueItem>, u32)
        ),
        entry!(
            0x0083_d0d0,
            dialogue_item_init_load_game(Ptr<DialogueItem>, u32)
        ),
        entry!(0x0083_ce40, dialogue_item_save_game(Ptr<DialogueItem>, u32)),
    ]
}
