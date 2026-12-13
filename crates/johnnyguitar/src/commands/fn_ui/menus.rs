//! `JG/functions/fn_ui.cpp` (JohnnyGuitar NVSE 5.28), the commands about the game's menus: the
//! barber menu with its hair and head part lists (`ShowBarberMenuEx`, [`crate::systems::barber`]),
//! the sleep/wait menu's state (`GetSleepWaitMenuState`), whether the game is paused in a menu
//! (`IsMenuPaused`, a condition too) and the repair menu's repaired conditions brought up to date
//! (`UpdateRepairMenu`).

use crate::commands::{console_echo, Handlers};
use crate::systems::barber;
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs, EvalArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (SHOW_BARBER_MENU_EX, show_barber_menu_ex, None),
    (GET_SLEEP_WAIT_MENU_STATE, get_sleep_wait_menu_state, None),
    (IS_MENU_PAUSED, is_menu_paused, Some(is_menu_paused_eval)),
    (UPDATE_REPAIR_MENU, update_repair_menu, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const SHOW_BARBER_MENU_EX: u32 = 0x31ed;
pub(crate) const GET_SLEEP_WAIT_MENU_STATE: u32 = 0x3236;
pub(crate) const IS_MENU_PAUSED: u32 = 0x3248;
pub(crate) const UPDATE_REPAIR_MENU: u32 = 0x324c;

/// The player (`PlayerCharacter::GetSingleton`), its `avOwner` (+0xA4) and the owner's
/// `GetActorValueI` (vtable +8) with the Repair skill's code (`kAVCode_Repair`, 0x27).
const PLAYER: u32 = 0x011d_ea3c;
const AV_OWNER: u32 = 0xa4;
const GET_ACTOR_VALUE_I: u32 = 0x8;
const AV_REPAIR: u32 = 0x27;
/// `SleepWaitMenu::Get` (`*011DA920`) and its `isRest` (+0x45).
const SLEEP_WAIT_MENU: u32 = 0x011d_a920;
const IS_REST: u32 = 0x45;
/// `InterfaceManager::GetSingleton` (`*011D8A80`), its `currentMode` (+0xC) and game mode (1).
const INTERFACE_MANAGER: u32 = 0x011d_8a80;
const CURRENT_MODE: u32 = 0xc;
const GAME_MODE: u32 = 1;
/// The repair menu (`*011DA75C`), the item it repairs (`*011DA760`, an `ItemChange`), the first
/// node of its `repairItems` (`ListBox<ItemChange>` at +0x5C: past the list box's vtable, +0x60)
/// and a node's next (+4); a `ListBoxItem`'s `tile` (+0) and `object` (+4).
const REPAIR_MENU: u32 = 0x011d_a75c;
const REPAIR_TARGET: u32 = 0x011d_a760;
const REPAIR_ITEMS: u32 = 0x5c + 4;
const NODE_NEXT: u32 = 4;
const LIST_ITEM_TILE: u32 = 0;
const LIST_ITEM_OBJECT: u32 = 4;
/// `ItemChange::GetItemHealth` (`004BCDB0`, `thiscall`: the item, as a percentage; `ST0`),
/// `GamePlayFormulas::GetRepairedCondition` (`00648090`, `cdecl`: the skill, two `float` healths,
/// the out word; `ST0`), `Tile::SetFloat` (`00A012D0`, `thiscall`: the tile, the value's id, the
/// `float`, propagate) and `kTileValue_user0` (0x1004).
const GET_ITEM_HEALTH: u32 = 0x004b_cdb0;
const GET_REPAIRED_CONDITION: u32 = 0x0064_8090;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_VALUE_USER0: u32 = 0x1004;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_ShowBarberMenuEx_Execute.
/// With a player and the flags read, the form list's hairs and head parts loaded into the barber
/// sets (when the form is a form list) and the barber menu shown with the flags (bit 0 the hair
/// set a white list, bit 1 the head part set). No player or a failed read does nothing; the result
/// is never written.
fn show_barber_menu_ex(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if e.mem.u32(PLAYER) == 0 {
        return handled(true);
    }
    let read = Read::of(e, &a);
    if read.ok {
        let flags = read.int(0, 0);
        let list = read.form(1);
        if list != 0 && crate::systems::vtable(e, list) == super::LIST_VTABLE {
            barber::load(e, list);
        }
        barber::show_menu(e, flags);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_GetSleepWaitMenuState_Execute.
/// The open sleep/wait menu's `isRest` byte plus 1 (1 waiting, 2 sleeping), echoed
/// `GetSleepWaitMenuState >> %.f`; 0 without the menu (not echoed).
fn get_sleep_wait_menu_state(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let menu = e.mem.u32(SLEEP_WAIT_MENU);
    if menu == 0 {
        return handled(true);
    }
    let state = f64::from(e.mem.u8(menu + IS_REST)) + 1.0;
    a.set_result(e, state);
    console_echo(e, "GetSleepWaitMenuState >> %.f", &args![state]);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_IsMenuPaused_Eval.
/// For menu id 0, 1 when the interface manager's mode is not game mode, else 0; for any other id,
/// 1. 5.28 reads the interface manager unchecked: without one the answer is 1 (no game mode).
fn menu_paused(e: &Engine, menu_id: u32) -> f64 {
    if menu_id != 0 {
        return 1.0;
    }
    let interface = e.mem.u32(INTERFACE_MANAGER);
    if interface == 0 {
        return 1.0;
    }
    f64::from(u8::from(e.mem.u32(interface + CURRENT_MODE) != GAME_MODE))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_IsMenuPaused_Execute.
/// The result 1, then with the menu id read (0 when not given) the condition's answer
/// ([`menu_paused`]).
fn is_menu_paused(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 1.0);
    let read = Read::of(e, &a);
    if read.ok {
        let paused = menu_paused(e, read.int(0, 0));
        a.set_result(e, paused);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_IsMenuPaused_Eval.
/// The condition's answer for the menu id its first parameter holds ([`menu_paused`]).
fn is_menu_paused_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let paused = menu_paused(e, a.arg1);
    e.mem.set_f64(a.result, paused);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// CalculateRepairedHealth.
/// The condition the target reaches repaired with the item: `GetRepairedCondition` (the player's
/// Repair skill, the two healths as percentages, an out word of -1) over 100, as a `float`. None
/// without a player (5.28 reads through it).
fn repaired_health(e: &mut Engine, target: u32, item: u32) -> Option<f32> {
    let target_health = e.call(GET_ITEM_HEALTH, &args![target, 1u32]).f64() as f32;
    let item_health = e.call(GET_ITEM_HEALTH, &args![item, 1u32]).f64() as f32;
    let player = e.mem.u32(PLAYER);
    if player == 0 {
        return None;
    }
    let skill = e
        .vcall(player + AV_OWNER, GET_ACTOR_VALUE_I, &args![AV_REPAIR])
        .i32();
    let condition = e.with_stack(4, |e, out| {
        e.mem.set_i32(out.addr(), -1);
        e.call(
            GET_REPAIRED_CONDITION,
            &args![skill, target_health, item_health, out.addr()],
        )
        .f64()
    });
    Some((condition / 100.0) as f32)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_UpdateRepairMenu_Execute.
/// With the repair menu open and an item to repair, each of its repair items with a tile and an
/// item has its tile's `user0` set to the condition the item would repair the target to
/// ([`repaired_health`]; left alone without a player), and the result is 1; else the result is 0.
fn update_repair_menu(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let menu = e.mem.u32(REPAIR_MENU);
    if menu == 0 {
        return handled(true);
    }
    let target = e.mem.u32(REPAIR_TARGET);
    if target == 0 {
        return handled(true);
    }
    let mut node = menu + REPAIR_ITEMS;
    while node != 0 {
        let item = e.mem.u32(node);
        if item != 0 {
            let tile = e.mem.u32(item + LIST_ITEM_TILE);
            let object = e.mem.u32(item + LIST_ITEM_OBJECT);
            if tile != 0 && object != 0 {
                if let Some(health) = repaired_health(e, target, object) {
                    e.call(TILE_SET_FLOAT, &args![tile, TILE_VALUE_USER0, health, 1u32]);
                }
            }
        }
        node = e.mem.u32(node + NODE_NEXT);
    }
    a.set_result(e, 1.0);
    handled(true)
}

#[cfg(test)]
#[path = "menus_tests.rs"]
mod tests;
