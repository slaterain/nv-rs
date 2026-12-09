//! The `run_0083d130` unit (the translation is engine-fallout-interface's
//! `units/fallout_dialogue/run_0083d130.rs`, which this function replaces at the same address):
//! the sound precache of a dialogue item's responses.
//!
//! Native as the rest of the family is: the `BSSimpleList` node helpers (the item, the next
//! node, emptiness) and the word at +0 are read in place, and every call the exe makes stays a
//! call by address, in the exe's order.

use engine_core::prelude::*;

/// cdecl (text): the string's length.
const STRING_LENGTH: u32 = 0x0044_a670;
/// The audio object the precache is given (`00453a70`: the word at `011f6d98`).
const AUDIO_OBJECT: u32 = 0x011f_6d98;
/// `BSAudio::Precache_ov3` (engine map), thiscall (audio, path, flags, 0).
const AUDIO_PRECACHE: u32 = 0x00ad_8100;
/// The flags the precache gets.
const PRECACHE_FLAGS: u32 = 0x2010_0001;

/// The item of a list node (`006815c0`: the node itself), then read: the node's first word.
fn item_of(e: &mut Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

/// The next node (`00726070`: the word at +4).
fn node_next(e: &mut Engine, node: u32) -> u32 {
    e.mem.u32(node.wrapping_add(4))
}

/// Whether a list node is empty (`008256d0`: both words zero, +4 read first).
fn node_is_empty(e: &mut Engine, node: u32) -> bool {
    e.mem.u32(node.wrapping_add(4)) == 0 && e.mem.u32(node) == 0
}

/// The word at +0 (`00559450`), with JIP LN NVSE's null check.
fn word_at_0(e: &mut Engine, at: u32) -> u32 {
    if at == 0 {
        return leaf::word_at_0_of_null(e);
    }
    e.mem.u32(at)
}

// Typed from 0083d130
/// Unnamed in the engine map (called by `Conversation::PrecacheSounds` on
/// each dialogue item): walks the `BSSimpleList` at `this` until an empty
/// node; for each item whose first string (the word at +0) is set and
/// longer than one character, precaches the sound named by the string at
/// +0x10 through `BSAudio` (flags `0x20100001`). The item's class is not
/// confirmed.
pub fn fn_0083d130(e: &mut Engine, this: Ptr) {
    let mut node = this.addr();
    while node != 0 && !node_is_empty(e, node) {
        let item = item_of(e, node);
        if word_at_0(e, item) != 0 {
            let item = item_of(e, node);
            let text = word_at_0(e, item);
            if e.call(STRING_LENGTH, &args![text]).u32() > 1 {
                let item = e.mem.u32(node);
                let member = item.wrapping_add(0x10);
                let path = word_at_0(e, member);
                let audio = e.mem.u32(AUDIO_OBJECT);
                e.call(AUDIO_PRECACHE, &args![audio, path, PRECACHE_FLAGS, 0u32]);
            }
        }
        node = node_next(e, node);
    }
}

/// This file's typed functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0083_d130, fn_0083d130(Ptr))]
}
