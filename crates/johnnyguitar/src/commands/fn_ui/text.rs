//! `JG/functions/fn_ui.cpp` (JohnnyGuitar NVSE 5.28), the HUD's text and the interface's colours:
//! a quest objective's line queued on the HUD (`QueueObjectiveText`), a title and subtitle queued
//! as the HUD's quest text (`QueueCinematicText`), a quest's objectives moved to the top of the
//! player's list and the Pip-Boy's quest list rebuilt (`PushUIQuestToTop`), and one of the five
//! interface colours, packed (`GetSystemColor`) or as red, green and blue (`GetSystemColorAlt`).

use super::MAX_PATH;
use crate::commands::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::commands::{arg_in_buffer, double_words, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (QUEUE_OBJECTIVE_TEXT, queue_objective_text, None),
    (QUEUE_CINEMATIC_TEXT, queue_cinematic_text, None),
    (GET_SYSTEM_COLOR, get_system_color, None),
    (GET_SYSTEM_COLOR_ALT, get_system_color_alt, None),
    (PUSH_UI_QUEST_TO_TOP, push_ui_quest_to_top, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const QUEUE_OBJECTIVE_TEXT: u32 = 0x3170;
pub(crate) const QUEUE_CINEMATIC_TEXT: u32 = 0x3171;
pub(crate) const GET_SYSTEM_COLOR: u32 = 0x31ac;
pub(crate) const GET_SYSTEM_COLOR_ALT: u32 = 0x31d7;
pub(crate) const PUSH_UI_QUEST_TO_TOP: u32 = 0x320e;

/// `HUDMainMenu::ShowQuestObjective` (`0077A5B0`, `cdecl`: the text, then two flags it keeps as
/// bytes, each pushed as a word).
const SHOW_QUEST_OBJECTIVE: u32 = 0x0077_a5b0;
/// `HUDMainMenu::KillQuestName` (`0077F500`, `thiscall`, no stack words; it saves `this` and never
/// reads it, works on the HUD singleton, and JohnnyGuitar calls it as a `cdecl` function with no
/// `this`: 0 here).
const KILL_QUEST_NAME: u32 = 0x0077_f500;
const NO_THIS: u32 = 0;
/// The game's custom quest text (`0076B960`, `cdecl`: the title, the subtitle, a priority word
/// (0 queues it last, any other first), a display word, the title's and the subtitle's fonts, the
/// extra text), JohnnyGuitar's `QuestUpdateManager::SetCustomQuestText`.
const SET_CUSTOM_QUEST_TEXT: u32 = 0x0076_b960;
/// `QueueCinematicText`'s queue priorities (`kPriorityAppend`, `kPriorityClearQueueShowNow`), its
/// last justification (`kJustifyRight`) and its fonts' default (-1).
const PRIORITY_APPEND: u32 = 0;
const PRIORITY_CLEAR_QUEUE_SHOW_NOW: u32 = 2;
const JUSTIFY_RIGHT: u32 = 2;
const DEFAULT_FONT: u32 = u32::MAX;

/// `SystemColorManager::GetSingleton` (`00718B60`, no words; it makes the manager when there is
/// none) and `SystemColorManager::GetColor` (`007190A0`, `thiscall`: the colour's type, 0 for a
/// type it does not hold); the types the commands take (1 to 5).
const SYSTEM_COLOR_MANAGER: u32 = 0x0071_8b60;
const GET_COLOR: u32 = 0x0071_90a0;
const COLOR_TYPES: std::ops::RangeInclusive<u32> = 1..=5;

/// The player (`PlayerCharacter::GetSingleton`, `0x11DEA3C`) and its `questObjectiveList` (+0x6BC,
/// a `tList<BGSQuestObjective>`: its head node in place, each node the item, then the next node);
/// a `BGSQuestObjective`'s `quest` (+0x10).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_OBJECTIVES: u32 = 0x6bc;
const NODE_NEXT: u32 = 4;
const NODE_SIZE: u32 = 8;
const OBJECTIVE_QUEST: u32 = 0x10;
/// `MapMenu::GetSingleton` (`*0x11DA368`), its `questList` (+0x130, a `ListBox<TESQuest>`), the
/// list box's `FreeAllTiles` (vtable +0x1C, `007A2070` for the quest list) and its `itemCount`
/// (+0x1C, 16 bits).
const MAP_MENU: u32 = 0x011d_a368;
const MAP_QUEST_LIST: u32 = 0x130;
const FREE_ALL_TILES: u32 = 0x1c;
const LIST_BOX_ITEM_COUNT: u32 = 0x1c;
/// The game's `MemoryManager` (`0x11F6238`) and its allocate and free (`00AA3E40`, `00AA4060`,
/// `thiscall`): what `BSMemory::malloc` and `BSMemory::free` call.
const GAME_HEAP: u32 = 0x011f_6238;
const HEAP_ALLOCATE: u32 = 0x00aa_3e40;
const HEAP_FREE: u32 = 0x00aa_4060;

/// `texts`, each with its 0, in one block on the stack (JohnnyGuitar's `char[MAX_PATH]` buffers),
/// their addresses handed to `f`.
fn with_texts<R>(e: &mut Engine, texts: &[&[u8]], f: impl FnOnce(&mut Engine, &[u32]) -> R) -> R {
    let sizes: Vec<u32> = texts
        .iter()
        .map(|text| (text.len() as u32 + 1).next_multiple_of(4))
        .collect();
    e.with_stack(sizes.iter().sum(), |e, block| {
        let mut at = block.addr();
        let mut addrs = Vec::with_capacity(texts.len());
        for (text, size) in texts.iter().zip(&sizes) {
            e.mem.write(at, text);
            e.mem.set_u8(at + text.len() as u32, 0);
            addrs.push(at);
            at += size;
        }
        f(e, &addrs)
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_QueueObjectiveText_Execute.
/// The text queued as a quest objective's line on the HUD (`0077A5B0` with the text, the first
/// integer as it is, and 1 when the second integer is 0, else 0); the result 1, or 0 for a failed
/// read. JohnnyGuitar leaves both integers uninitialised and they are optional: without them it
/// passes whatever its stack held. The port reads 0 for each then (the first flag 0, the second 1).
fn queue_objective_text(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let text = arg_in_buffer(e, &read, 0, MAX_PATH, "QueueObjectiveText");
    if read.ok {
        let is_completed = read.int(1, 0);
        let display_once = u32::from(read.int(2, 0) == 0);
        with_texts(e, &[&text[..]], |e, at| {
            e.call(
                SHOW_QUEST_OBJECTIVE,
                &args![at[0], is_completed, display_once],
            );
        });
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_QueueCinematicText_Execute.
/// The title and subtitle queued as the HUD's quest text (`0076B960`), with the sound's editor id
/// (empty when not given) as its extra text: the priority word 1 for queue priority 0 (append,
/// the default) and 0 for any other, the justification (0 by default, above 2 taken as 2) as the
/// display word, the two fonts (-1 by default). With queue priority 2 the HUD's quest name is
/// first hidden (`0077F500`). The result 1, or 0 for a failed read.
fn queue_cinematic_text(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let title = arg_in_buffer(e, &read, 0, MAX_PATH, "QueueCinematicText");
    let subtitle = arg_in_buffer(e, &read, 1, MAX_PATH, "QueueCinematicText");
    let sound = arg_in_buffer(e, &read, 2, MAX_PATH, "QueueCinematicText");
    if !read.ok {
        return handled(true);
    }
    let priority = read.int(3, PRIORITY_APPEND);
    let justification = read.int(4, 0).min(JUSTIFY_RIGHT);
    let title_font = read.int(5, DEFAULT_FONT);
    let subtitle_font = read.int(6, DEFAULT_FONT);
    if priority == PRIORITY_CLEAR_QUEUE_SHOW_NOW {
        e.call(KILL_QUEST_NAME, &args![NO_THIS]);
    }
    let append = u32::from(priority == PRIORITY_APPEND);
    with_texts(e, &[&title[..], &subtitle[..], &sound[..]], |e, at| {
        e.call(
            SET_CUSTOM_QUEST_TEXT,
            &args![
                at[0],
                at[1],
                append,
                justification,
                title_font,
                subtitle_font,
                at[2]
            ],
        );
    });
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/decoding.h:
// SystemColorManager::GetSingleton, SystemColorManager::GetColor.
/// The interface colour of `kind` without its low byte (`0xRRGGBB`).
fn system_color(e: &mut Engine, kind: u32) -> u32 {
    let manager = e.call(SYSTEM_COLOR_MANAGER, &args![]).u32();
    e.call(GET_COLOR, &args![manager, kind]).u32() >> 8
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_GetSystemColor_Execute.
/// The interface colour of type 1 to 5 as `0xRRGGBB`, echoed `GetSystemColor %d >> 0x%X` (the type
/// and the colour) in console mode. Another type, or a failed read, leaves the result alone.
fn get_system_color(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let kind = read.int(0, 0);
    if read.ok && COLOR_TYPES.contains(&kind) {
        let color = system_color(e, kind);
        a.set_result(e, f64::from(color));
        console_echo(e, "GetSystemColor %d >> 0x%X", &[kind, color]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_GetSystemColorAlt_Execute.
/// The interface colour of type 1 to 5 as red, green and blue (0 to 255) into the three variables,
/// echoed `GetSystemColor %d >> %d %d %d` in console mode. JohnnyGuitar passes the variables'
/// doubles to the three `%d`s, so the words after the type are red's two words, then green's two,
/// then blue's two (the console prints red's low word, red's high word and green's low word). The
/// result is 0 always; another type, or a failed read, writes nothing.
fn get_system_color_alt(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let kind = read.int(0, 0);
    if read.ok && COLOR_TYPES.contains(&kind) {
        let color = system_color(e, kind);
        let (red, green, blue) = (read.local(1), read.local(2), read.local(3));
        let [b, g, r] = [color, color >> 8, color >> 16].map(|c| f64::from(c & 0xff));
        e.mem.set_f64(blue + 8, b);
        e.mem.set_f64(green + 8, g);
        e.mem.set_f64(red + 8, r);
        let mut words = vec![kind];
        for v in [r, g, b] {
            words.extend(double_words(v));
        }
        console_echo(e, "GetSystemColor %d >> %d %d %d", &words);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameTypes.h: tList::Append, with
// ListNode::Append.
/// `item` (never null here) at the end of the list whose head node is `head`: into the last node
/// when that holds none, else into a new node from the game's heap linked after it.
fn append(e: &mut Engine, head: u32, item: u32) {
    let mut node = head;
    while e.mem.u32(node + NODE_NEXT) != 0 {
        node = e.mem.u32(node + NODE_NEXT);
    }
    if e.mem.u32(node) == 0 {
        e.mem.set_u32(node, item);
        return;
    }
    let added = e.call(HEAP_ALLOCATE, &args![GAME_HEAP, NODE_SIZE]).u32();
    e.mem.set_u32(added, item);
    e.mem
        .set_u32(added + NODE_NEXT, e.mem.u32(node + NODE_NEXT));
    e.mem.set_u32(node + NODE_NEXT, added);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_PushUIQuestToTop_Execute.
/// The player's quest objectives with the quest's first, each group in its order: every node past
/// the head node is freed, the head node takes the quest's first objective and the rest are
/// appended in new nodes, the quest's then the others'; nodes holding no objective are dropped.
/// The map menu's quest list then frees its tiles and its item count is 0 (with no map menu,
/// nothing). The result 1; 0 and nothing changed for a failed read, no player, a list whose head
/// node holds no objective (`tList::Empty`) or no objective of the quest.
fn push_ui_quest_to_top(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let quest = read.form(0);
    let player = e.mem.u32(PLAYER);
    if !read.ok || player == 0 {
        return handled(true);
    }
    let head = player + PLAYER_OBJECTIVES;
    if e.mem.u32(head) == 0 {
        return handled(true);
    }
    let (mut matching, mut others) = (Vec::new(), Vec::new());
    let mut node = head;
    while node != 0 {
        let objective = e.mem.u32(node);
        if objective != 0 {
            if e.mem.u32(objective + OBJECTIVE_QUEST) == quest {
                matching.push(objective);
            } else {
                others.push(objective);
            }
        }
        node = e.mem.u32(node + NODE_NEXT);
    }
    let Some((&first, rest)) = matching.split_first() else {
        return handled(true);
    };
    loop {
        let next = e.mem.u32(head + NODE_NEXT);
        if next == 0 {
            break;
        }
        e.mem.set_u32(head + NODE_NEXT, e.mem.u32(next + NODE_NEXT));
        e.call(HEAP_FREE, &args![GAME_HEAP, next]);
    }
    e.mem.set_u32(head, first);
    for &objective in rest.iter().chain(&others) {
        append(e, head, objective);
    }
    let map = e.mem.u32(MAP_MENU);
    if map != 0 {
        let quests = map + MAP_QUEST_LIST;
        e.vcall(quests, FREE_ALL_TILES, &args![]);
        e.mem.set_u16(quests + LIST_BOX_ITEM_COUNT, 0);
    }
    a.set_result(e, 1.0);
    handled(true)
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
