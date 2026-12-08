//! `SHOWOFF-NVSE/functions/SO_fn_Topics.h` (ShowOff NVSE 1.84 at 3df48c8), the commands built so
//! far: a dialogue response's text replaced (`TopicInfoSetNthResponseString`).
//!
//! The game keeps the responses of one dialogue info at a time, read again from its file when
//! another info's are asked for (`TESTopicInfo::GetResponseList`, 0061e780): a text set here
//! lasts while that info's responses are the ones kept, as with ShowOff.

use super::Handlers;
use crate::game;
use engine_core::prelude::*;
use nvse::commands::{arg_in_buffer, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (TOPIC_INFO_SET_NTH_RESPONSE_STRING, Some(topic_info_set_nth_response_string), None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const TOPIC_INFO_SET_NTH_RESPONSE_STRING: u32 = 0x3d03;

/// `TESTopicInfo::GetResponseList` (`0x61E780`, `thiscall`, one word: a list or 0 for the
/// game's shared one), which answers the list: its first response in place.
const GET_RESPONSE_LIST: u32 = 0x0061_e780;
/// `TESTopicInfoResponse::responseText` (+0x18, a `String`) and `next` (+0x28).
const RESPONSE_TEXT: u32 = 0x18;
const RESPONSE_NEXT: u32 = 0x28;
/// The text argument's buffer (`char newResponseStr[0x10000]`).
const TEXT_BUFFER: usize = 0x10000;

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Topics.h:
// Cmd_TopicInfoSetNthResponseString_Execute.
/// The dialogue info's response at the index given (from 0, in the list the game reads,
/// `TESTopicInfo::GetResponseList`) gets the text (up to its first zero byte, `String::Set`,
/// which ShowOff shares with JIP LN): the result 1. A failed read, a form that is no dialogue
/// info, an empty text, or an index past the last response: nothing written, the result 0.
fn topic_info_set_nth_response_string(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let (info, index) = (read.form(0), read.int(1, 0));
    let text = arg_in_buffer(
        e,
        &read,
        2,
        TEXT_BUFFER,
        "TopicInfoSetNthResponseString",
    );
    if info == 0 || e.mem.u8(info + game::FORM_TYPE) != game::TYPE_TOPIC_INFO || text.is_empty() {
        return handled(true);
    }
    let list = e.call(GET_RESPONSE_LIST, &args![info, 0u32]).u32();
    let mut response = e.mem.u32(list);
    let mut at = 0u32;
    while response != 0 {
        if at == index {
            jip::commands::string_set(e, response + RESPONSE_TEXT, &text);
            a.set_result(e, 1.0);
            break;
        }
        at = at.wrapping_add(1);
        response = e.mem.u32(response + RESPONSE_NEXT);
    }
    handled(true)
}

#[cfg(test)]
#[path = "fn_topics_tests.rs"]
mod tests;
