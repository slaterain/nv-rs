//! `JG/functions/fn_gameplay.cpp` (JohnnyGuitar NVSE 5.28), the casino commands: the player's
//! winnings at a casino (`GetCasinoWinnings`, `SetCasinoWinnings`), the texture of a blackjack
//! deck (`GetCasinoDeckTexture`, `SetCasinoDeckTexture`) and a casino's chip (`GetCasinoChip`,
//! `SetCasinoChip`).

use crate::commands::{console_echo, Handlers};
use crate::systems::{form_id, vtable};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_CASINO_WINNINGS, get_casino_winnings, None),
    (SET_CASINO_WINNINGS, set_casino_winnings, None),
    (GET_CASINO_DECK_TEXTURE, get_casino_deck_texture, None),
    (SET_CASINO_DECK_TEXTURE, set_casino_deck_texture, None),
    (GET_CASINO_CHIP, get_casino_chip, None),
    (SET_CASINO_CHIP, set_casino_chip, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_CASINO_WINNINGS: u32 = 0x3228;
pub(crate) const SET_CASINO_WINNINGS: u32 = 0x3229;
pub(crate) const GET_CASINO_DECK_TEXTURE: u32 = 0x3231;
pub(crate) const SET_CASINO_DECK_TEXTURE: u32 = 0x3232;
pub(crate) const GET_CASINO_CHIP: u32 = 0x3233;
pub(crate) const SET_CASINO_CHIP: u32 = 0x3234;

/// The vtables `IS_TYPE` compares: `TESCasino`, `TESCasinoChips`.
pub(crate) const VTBL_CASINO: u32 = 0x0102_6574;
pub(crate) const VTBL_CASINO_CHIPS: u32 = 0x0102_63dc;

/// The player singleton (`011DEA3C`) and its casino data list, a `tList<CasinoStats>` pointer
/// (`PlayerCharacter::pListofCasinoData`, +0x610).
pub(crate) const PLAYER: u32 = 0x011d_ea3c;
pub(crate) const PLAYER_CASINO_LIST: u32 = 0x610;

/// A list node's next (its data is the first word), and `CasinoStats`: the casino's form id, the
/// earnings, the earning stage (a word), 0xC bytes.
const NODE_NEXT: u32 = 4;
const NODE_SIZE: u32 = 8;
const STATS_EARNINGS: u32 = 4;
const STATS_STAGE: u32 = 8;
const STATS_SIZE: u32 = 0xc;

/// `TESCasino`: `blackjackDeck[4]` (+0x1B8: the casino loader's `ICO2` textures run from +0x164
/// from the eighth, 0xC bytes each), the currency's form id (+0x214).
const CASINO_DECKS: u32 = 0x1b8;
const DECK_SIZE: u32 = 0xc;
const CASINO_CURRENCY: u32 = 0x214;

/// `TESTexture::GetTextureName` (`00408DA0`, `thiscall`: the text of the string at +4, the game's
/// empty text for none) and `TESTexture::SetTextureName` (`00489100`, `thiscall`, a text).
pub(crate) const GET_TEXTURE_NAME: u32 = 0x0040_8da0;
pub(crate) const SET_TEXTURE_NAME: u32 = 0x0048_9100;
/// `TESForm::GetFormByNumericID` (`004839C0`, `cdecl`, the id).
pub(crate) const FORM_BY_ID: u32 = 0x0048_39c0;
/// The game's `MemoryManager` (`0x11F6238`) and its allocate (`00AA3E40`, `thiscall`): what
/// `BSMemory::malloc` calls.
const GAME_HEAP: u32 = 0x011f_6238;
const HEAP_ALLOCATE: u32 = 0x00aa_3e40;
const MAX_PATH: usize = 260;

/// `IS_TYPE(form, class)`: the form's vtable is the class's.
fn is_type(e: &Engine, form: u32, class: u32) -> bool {
    vtable(e, form) == class
}

/// The player's casino data list, none without a player or a list (5.28 reads both unchecked).
fn casino_list(e: &Engine) -> Option<u32> {
    let player = e.mem.u32(PLAYER);
    if player == 0 {
        return None;
    }
    let list = e.mem.u32(player + PLAYER_CASINO_LIST);
    (list != 0).then_some(list)
}

/// The list's first `CasinoStats` of the casino's form id; 0 for none.
fn stats_of(e: &Engine, list: u32, casino_id: u32) -> u32 {
    let mut node = list;
    while node != 0 {
        let stats = e.mem.u32(node);
        if stats != 0 && e.mem.u32(stats) == casino_id {
            return stats;
        }
        node = e.mem.u32(node + NODE_NEXT);
    }
    0
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetCasinoWinnings_Execute.
/// The player's earnings at the casino (a `TESCasino`) as the result; 0 for any other form, a
/// failed read or a casino without data. Without a player or a list of casino data (5.28 reads
/// them unchecked) the result is 0.
fn get_casino_winnings(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let casino = read.form(0);
    if read.ok && casino != 0 && is_type(e, casino, VTBL_CASINO) {
        if let Some(list) = casino_list(e) {
            let stats = stats_of(e, list, form_id(e, casino));
            if stats != 0 {
                let earnings = e.mem.u32(stats + STATS_EARNINGS) as i32;
                a.set_result(e, f64::from(earnings));
            }
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetCasinoWinnings_Execute.
/// The player's earnings at the casino (a `TESCasino`) set: those of its first data, else a new
/// one (earning stage 0) put in front of the list (`tList::Insert`: an empty head takes it; else
/// a new node takes the head's data and next, the head the new data and the new node). The result
/// is left as it was. Without
/// a player or a list of casino data (5.28 reads them unchecked) nothing is set.
fn set_casino_winnings(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let casino = read.form(0);
    if read.ok && casino != 0 && is_type(e, casino, VTBL_CASINO) {
        if let Some(list) = casino_list(e) {
            let earnings = read.int(1, 0);
            let id = form_id(e, casino);
            let stats = stats_of(e, list, id);
            if stats != 0 {
                e.mem.set_u32(stats + STATS_EARNINGS, earnings);
                return handled(true);
            }
            let stats = e.call(HEAP_ALLOCATE, &args![GAME_HEAP, STATS_SIZE]).u32();
            e.mem.set_u16(stats + STATS_STAGE, 0);
            e.mem.set_u32(stats + STATS_EARNINGS, earnings);
            e.mem.set_u32(stats, id);
            if e.mem.u32(list) == 0 {
                e.mem.set_u32(list, stats);
                return handled(true);
            }
            let node = e.call(HEAP_ALLOCATE, &args![GAME_HEAP, NODE_SIZE]).u32();
            let (head_data, head_next) = (e.mem.u32(list), e.mem.u32(list + NODE_NEXT));
            e.mem.set_u32(node, head_data);
            e.mem.set_u32(node + NODE_NEXT, head_next);
            e.mem.set_u32(list, stats);
            e.mem.set_u32(list + NODE_NEXT, node);
        }
    }
    handled(true)
}

/// The texture of the casino's blackjack deck, none for a deck above 3.
fn deck_texture(casino: u32, deck: u32) -> Option<u32> {
    (deck <= 3).then(|| casino + CASINO_DECKS + deck * DECK_SIZE)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetCasinoDeckTexture_Execute.
/// The path of the casino's blackjack deck 0 to 3 as the string result, echoed
/// `GetCasinoDeckTexture >> %s` in the console. Any other form or deck, or a failed read, assigns
/// nothing.
fn get_casino_deck_texture(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let casino = read.form(0);
    if read.ok && casino != 0 && is_type(e, casino, VTBL_CASINO) {
        if let Some(texture) = deck_texture(casino, read.int(1, 0)) {
            let at = e.call(GET_TEXTURE_NAME, &args![texture]).u32();
            let path = e.mem.cstr(at);
            console_echo(e, "GetCasinoDeckTexture >> %s", &[at]);
            nvse::commands::string::assign_to_string_var(e, &a, &path);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetCasinoDeckTexture_Execute.
/// The path of the casino's blackjack deck 0 to 3 set; the result 1. Any other form or deck, an
/// empty path or a failed read sets nothing: the result 0.
fn set_casino_deck_texture(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let casino = read.form(0);
    let path = nvse::commands::arg_in_buffer(e, &read, 2, MAX_PATH, "SetCasinoDeckTexture");
    if read.ok && casino != 0 && is_type(e, casino, VTBL_CASINO) && !path.is_empty() {
        if let Some(texture) = deck_texture(casino, read.int(1, 0)) {
            let size = (path.len() as u32 + 1).next_multiple_of(4);
            e.with_stack(size, |e, at| {
                e.mem.write(at.addr(), &path);
                e.mem.set_u8(at.addr() + path.len() as u32, 0);
                e.call(SET_TEXTURE_NAME, &args![texture, at]);
            });
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetCasinoChip_Execute.
/// The form id of the casino's chip (`GetFormByNumericID` of its currency id) in the result's low
/// word, whatever kind of form that is (5.28 checks no type; the reader checks the casino's). A
/// currency id that names no form leaves the result 0 (5.28 reads the null form's id unchecked).
fn get_casino_chip(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let casino = read.form(0);
    if read.ok && casino != 0 {
        let currency = e.mem.u32(casino + CASINO_CURRENCY);
        let chip = e.call(FORM_BY_ID, &args![currency]).u32();
        if chip != 0 {
            let id = form_id(e, chip);
            e.mem.set_u32(a.result, id);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetCasinoChip_Execute.
/// The casino's (a `TESCasino`) currency set to the form id of the chip (a `TESCasinoChips`); the
/// result 1. Any other form or a failed read sets nothing: the result 0.
fn set_casino_chip(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (casino, chip) = (read.form(0), read.form(1));
    if read.ok
        && casino != 0
        && is_type(e, casino, VTBL_CASINO)
        && chip != 0
        && is_type(e, chip, VTBL_CASINO_CHIPS)
    {
        e.mem.set_u32(casino + CASINO_CURRENCY, form_id(e, chip));
        a.set_result(e, 1.0);
    }
    handled(true)
}

#[cfg(test)]
#[path = "casino_tests.rs"]
mod tests;
