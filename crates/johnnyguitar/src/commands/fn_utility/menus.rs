//! `JG/functions/fn_utility.cpp` (JohnnyGuitar NVSE 5.28), the commands that read the level-up
//! menu's switch (`IsLevelUpMenuEnabled`) and call the game's menus: the credits
//! (`RollCredits`), the HUD's crosshair prompt (`UpdateCrosshairPrompt`) and the way back to the
//! main menu (`ExitGameAlt`).

use crate::commands::{console_echo, Handlers};
use crate::systems::gameplay::level_up;
use engine_core::prelude::*;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (IS_LEVEL_UP_MENU_ENABLED, is_level_up_menu_enabled, None),
    (EXIT_GAME_ALT, exit_game_alt, None),
    (UPDATE_CROSSHAIR_PROMPT, update_crosshair_prompt, None),
    (ROLL_CREDITS, roll_credits, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const IS_LEVEL_UP_MENU_ENABLED: u32 = 0x3102;
pub(crate) const EXIT_GAME_ALT: u32 = 0x318a;
pub(crate) const UPDATE_CROSSHAIR_PROMPT: u32 = 0x31cb;
pub(crate) const ROLL_CREDITS: u32 = 0x31df;

/// `CreditsMenu::Create` (`0075F2A0`, no arguments; 5.28 calls it as `thiscall` with a null
/// `this`, which it does not read).
const CREDITS_MENU_CREATE: u32 = 0x0075_f2a0;
/// `HUDMainMenu::RefreshInfoForRef` (`00778B10`, no arguments, as above).
const REFRESH_INFO_FOR_REF: u32 = 0x0077_8b10;
/// `Interface::CloseConsole` (`00703DA0`) and `StartMenu::ChooseMainMenu` (`007D0A70`), no
/// arguments, as above.
const CLOSE_CONSOLE: u32 = 0x0070_3da0;
const CHOOSE_MAIN_MENU: u32 = 0x007d_0a70;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_IsLevelUpMenuEnabled_Execute.
/// Whether the level-up menu shows (`ToggleLevelUpMenu`'s switch): 1 or 0, echoed
/// `IsLevelUpMenuEnabled >> %.f`.
fn is_level_up_menu_enabled(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let shown = f64::from(u8::from(level_up::shown(e)));
    a.set_result(e, shown);
    console_echo(e, "IsLevelUpMenuEnabled >> %.f", &args![shown]);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_RollCredits_Execute.
/// The result 0; the credits menu made (`CreditsMenu::Create`).
fn roll_credits(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    e.call(CREDITS_MENU_CREATE, &args![]);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_UpdateCrosshairPrompt_Execute.
/// The result 0; the HUD's information for the reference under the crosshair rebuilt
/// (`HUDMainMenu::RefreshInfoForRef`).
fn update_crosshair_prompt(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    e.call(REFRESH_INFO_FOR_REF, &args![]);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_ExitGameAlt_Execute.
/// The console closed (`Interface::CloseConsole`), then the main menu chosen
/// (`StartMenu::ChooseMainMenu`). The result is left alone.
fn exit_game_alt(e: &mut Engine, _: &[u32]) -> Ret {
    e.call(CLOSE_CONSOLE, &args![]);
    e.call(CHOOSE_MAIN_MENU, &args![]);
    handled(true)
}

#[cfg(test)]
#[path = "menus_tests.rs"]
mod tests;
