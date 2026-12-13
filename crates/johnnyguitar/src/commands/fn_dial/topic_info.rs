//! `JG/functions/fn_dial.cpp` (JohnnyGuitar NVSE 5.28): a topic info's related topics
//! (`DialogResponseRelatedGetAll`), said-once flag (`GetSaidOnce`, `SetSaidOnce`) and topic
//! (`GetParentTopic`), and the infos of a topic or quest (`GetTopicInfo`).

use super::TOPIC_INFO_VTABLE;
use crate::commands::{append_element, assign_array_result, create_array, Element, Handlers};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (DIALOG_RESPONSE_RELATED_GET_ALL, dialog_response_related_get_all, None),
    (GET_SAID_ONCE, get_said_once, None),
    (SET_SAID_ONCE, set_said_once, None),
    (GET_TOPIC_INFO, get_topic_info, None),
    (GET_PARENT_TOPIC, get_parent_topic, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const DIALOG_RESPONSE_RELATED_GET_ALL: u32 = 0x31eb;
pub(crate) const GET_SAID_ONCE: u32 = 0x3245;
pub(crate) const SET_SAID_ONCE: u32 = 0x3246;
pub(crate) const GET_TOPIC_INFO: u32 = 0x3247;
pub(crate) const GET_PARENT_TOPIC: u32 = 0x3250;

/// `kVtbl_TESTopic` and `kVtbl_TESQuest` (each named so by its RTTI in the exe).
pub(crate) const VTBL_TOPIC: u32 = 0x0104_d19c;
pub(crate) const VTBL_QUEST: u32 = 0x0104_ac44;

/// `TESTopicInfo::saidOnce` (+0x22) and `relatedTopics` (+0x38, null or a `RelatedTopics`: the
/// link-from, choice and follow-up `tList<TESTopic>`s, 8 bytes each).
const INFO_SAID_ONCE: u32 = 0x22;
const INFO_RELATED_TOPICS: u32 = 0x38;
const RELATED_LIST_SIZE: u32 = 8;
const RELATED_LISTS: u32 = 3;

/// `TESTopic::infos` (+0x2C, a `tList<TESTopic::Info>`), an `Info`'s `infoArray` (+4, a
/// `NiTLargeArray`) and the array's items (+4) and size (+0xC).
const TOPIC_INFOS: u32 = 0x2c;
const INFO_ARRAY: u32 = 4;
const ARRAY_ITEMS: u32 = 4;
const ARRAY_SIZE: u32 = 0xc;

/// `TESDataHandler::GetSingleton` (the pointer at `011C3F2C`) and its `kTopics` (+0x108, a
/// `BSSimpleList<TESTopic *>`).
const DATA_HANDLER: u32 = 0x011c_3f2c;
const HANDLER_TOPICS: u32 = 0x108;

/// `TESForm::iFormID` (+0xC).
const FORM_ID: u32 = 0xc;

/// `TESTopicInfo::SetSaidOnce` (`0061F220`) and `ResetSaidOnceFlags` (`0061F280`), `thiscall` on
/// the info.
const SET_SAID_ONCE_FLAGS: u32 = 0x0061_f220;
const RESET_SAID_ONCE_FLAGS: u32 = 0x0061_f280;
/// `TESTopic::GetTopicInfosForQuest` (`00619F70`, `thiscall`, the quest: the quest's info array,
/// or none).
const TOPIC_INFOS_FOR_QUEST: u32 = 0x0061_9f70;
/// `TESTopic::GetOwnerTopic` (`0061A310`, `cdecl`, the info). With JIP LN NVSE's patches it answers
/// the topic JIP keeps in the word it adds to each info (`pParentTopic`, +0x50), which is where
/// JohnnyGuitar reads it.
const GET_OWNER_TOPIC: u32 = 0x0061_a310;

fn is_type(e: &Engine, form: u32, vtable: u32) -> bool {
    form != 0 && e.mem.u32(form) == vtable
}

fn topic_info(e: &Engine, read: &Read) -> Option<u32> {
    let info = read.form(0);
    (read.ok && is_type(e, info, TOPIC_INFO_VTABLE)).then_some(info)
}

/// The items of the list headed at `head`, as `tList::Iterator` visits them: it ends at a node
/// with neither item nor next.
fn list_items(e: &Engine, head: u32) -> Vec<u32> {
    let mut items = Vec::new();
    let mut node = head;
    while node != 0 {
        let (item, next) = (e.mem.u32(node), e.mem.u32(node + 4));
        if item == 0 && next == 0 {
            break;
        }
        items.push(item);
        node = next;
    }
    items
}

/// The infos in the array (none for no array), appended to the array `id`.
fn append_infos(e: &mut Engine, id: u32, infos: u32) {
    if infos == 0 {
        return;
    }
    for i in 0..e.mem.u32(infos + ARRAY_SIZE) {
        let info = e.mem.u32(e.mem.u32(infos + ARRAY_ITEMS) + i * 4);
        if info != 0 {
            append_element(e, id, Element::Form(info));
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_dial.cpp:
// Cmd_DialogResponseRelatedGetAll_Execute.
/// An array of the topic info's related topics of the type (0 link from, 1 choice, 2 follow up),
/// in list order. The array is made, and is the result, even when there is nothing to list.
fn dialog_response_related_get_all(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let array = create_array(e, a.script);
    assign_array_result(e, &a, array);
    let read = Read::of(e, &a);
    let kind = read.int(1, u32::MAX);
    if let Some(info) = topic_info(e, &read) {
        let related = e.mem.u32(info + INFO_RELATED_TOPICS);
        if related != 0 && kind < RELATED_LISTS {
            for topic in list_items(e, related + kind * RELATED_LIST_SIZE) {
                append_element(e, array, Element::Form(topic));
            }
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_dial.cpp:
// Cmd_GetSaidOnce_Execute.
/// The topic info's said-once flag as the result; -1 for a form that is not a topic info.
fn get_said_once(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, -1.0);
    let read = Read::of(e, &a);
    if let Some(info) = topic_info(e, &read) {
        let said = f64::from(e.mem.u8(info + INFO_SAID_ONCE));
        a.set_result(e, said);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_dial.cpp:
// Cmd_SetSaidOnce_Execute.
/// The topic info marked said or not: with the second flag set (the default) through the game's
/// functions, which record the change, else by writing the flag. The result is 0 either way.
fn set_said_once(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (said, save) = (read.int(1, 0), read.int(2, 1));
    if let Some(info) = topic_info(e, &read) {
        if save == 0 {
            e.mem.set_u8(info + INFO_SAID_ONCE, u8::from(said != 0));
        } else if said != 0 {
            e.call(SET_SAID_ONCE_FLAGS, &args![info]);
        } else {
            e.call(RESET_SAID_ONCE_FLAGS, &args![info]);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_dial.cpp:
// Cmd_GetTopicInfo_Execute.
/// An array of topic infos: a topic's for a quest, a topic's for all its quests, or (given a form
/// that is not a topic, with a quest) every topic's for the quest. A form that is not a topic
/// without a quest, or a quest that is not one, leaves the result 0; a failed read answers the
/// empty array. A topic list entry without a topic is skipped (JohnnyGuitar reads through it).
fn get_topic_info(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let array = create_array(e, a.script);
    let read = Read::of(e, &a);
    if read.ok {
        let (mut topic, quest) = (read.form(0), read.form(1));
        if quest != 0 && !is_type(e, quest, VTBL_QUEST) {
            return handled(true);
        }
        if topic != 0 && !is_type(e, topic, VTBL_TOPIC) {
            if quest == 0 {
                return handled(true);
            }
            topic = 0;
        }
        if topic == 0 {
            let handler = e.mem.u32(DATA_HANDLER);
            for topic in list_items(e, handler + HANDLER_TOPICS) {
                if topic != 0 {
                    let infos = e.call(TOPIC_INFOS_FOR_QUEST, &args![topic, quest]).u32();
                    append_infos(e, array, infos);
                }
            }
        } else if quest != 0 {
            let infos = e.call(TOPIC_INFOS_FOR_QUEST, &args![topic, quest]).u32();
            append_infos(e, array, infos);
        } else {
            for entry in list_items(e, topic + TOPIC_INFOS) {
                if entry != 0 {
                    append_infos(e, array, entry + INFO_ARRAY);
                }
            }
        }
    }
    assign_array_result(e, &a, array);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_dial.cpp:
// Cmd_GetParentTopic_Execute.
/// The form id of the topic info's topic as the form result; 0 for none or a form that is not a
/// topic info.
fn get_parent_topic(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if let Some(info) = topic_info(e, &read) {
        let topic = e.call(GET_OWNER_TOPIC, &args![info]).u32();
        if topic != 0 {
            let id = e.mem.u32(topic + FORM_ID);
            a.set_form_result(e, id);
        }
    }
    handled(true)
}

#[cfg(test)]
#[path = "topic_info_tests.rs"]
mod tests;
