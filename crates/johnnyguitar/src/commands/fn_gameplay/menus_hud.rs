//! `JG/functions/fn_gameplay.cpp` (JohnnyGuitar NVSE 5.28), the commands that steer the menus and
//! the HUD: the level-up menu, the Pip-Boy lights, the menus' arrow keys, the HUD elements player
//! controls keep, the HUD shudder and the camera shake without it, and what the player holds of
//! the V.A.T.S. camera and a grenade. The state they set lives in [`crate::systems::gameplay`].

use crate::commands::{console_echo, Handlers};
use crate::systems::gameplay::{
    arrow_keys, camera_shake, hud_flags, hud_shake, level_up, muzzle_flash_lights,
};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, vars, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (TOGGLE_LEVEL_UP_MENU, toggle_level_up_menu, None),
    (STOP_VATS_CAM, stop_vats_cam, None),
    (TOGGLE_NTH_PIPBOY_LIGHT, toggle_nth_pipboy_light, None),
    (DISABLE_MUZZLE_FLASH_LIGHTS, disable_muzzle_flash_lights, None),
    (DISABLE_MENU_ARROW_KEYS, disable_menu_arrow_keys, None),
    (ENABLE_MENU_ARROW_KEYS, enable_menu_arrow_keys, None),
    (SET_DISABLE_PLAYER_CONTROLS_HUD_VISIBILITY_FLAGS, set_disable_player_controls_hud_visibility_flags, None),
    (SET_CAMERA_SHAKE_NO_HUD_SHUDDER, set_camera_shake_no_hud_shudder, None),
    (SET_HUD_SHUDDER_POWER, set_hud_shudder_power, None),
    (GET_HUD_SHUDDER_POWER, get_hud_shudder_power, None),
    (GET_GRENADE_HOLD_TIME, get_grenade_hold_time, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const TOGGLE_LEVEL_UP_MENU: u32 = 0x3101;
pub(crate) const STOP_VATS_CAM: u32 = 0x3111;
pub(crate) const TOGGLE_NTH_PIPBOY_LIGHT: u32 = 0x3139;
pub(crate) const DISABLE_MUZZLE_FLASH_LIGHTS: u32 = 0x314f;
pub(crate) const DISABLE_MENU_ARROW_KEYS: u32 = 0x3163;
pub(crate) const ENABLE_MENU_ARROW_KEYS: u32 = 0x3164;
pub(crate) const SET_DISABLE_PLAYER_CONTROLS_HUD_VISIBILITY_FLAGS: u32 = 0x3185;
pub(crate) const SET_CAMERA_SHAKE_NO_HUD_SHUDDER: u32 = 0x3201;
pub(crate) const SET_HUD_SHUDDER_POWER: u32 = 0x3223;
pub(crate) const GET_HUD_SHUDDER_POWER: u32 = 0x3224;
pub(crate) const GET_GRENADE_HOLD_TIME: u32 = 0x3243;

/// The player (`PlayerCharacter::GetSingleton`) and its `timeGrenadeHeld` (+0x730, the game's
/// `fProjectileReleaseTimer`).
const PLAYER: u32 = 0x011d_ea3c;
const TIME_GRENADE_HELD: u32 = 0x730;
/// The player's `0093e770` (`thiscall`: the mode, the flag); mode 2 ends the V.A.T.S. camera.
const STOP_VATS_CAMERA: u32 = 0x0093_e770;
const VATS_MODE_STOP: u32 = 2;
/// `InterfaceManager::GetSingleton` (`*011D8A80`) and its `pipboyManager` (+0x174); the
/// `FOPipboyManager`'s `byte028` (+0x28) and `pipboyLightGlow` (+0xF4, three nodes).
const INTERFACE_MANAGER: u32 = 0x011d_8a80;
const PIPBOY_MANAGER: u32 = 0x174;
const PIPBOY_BYTE_028: u32 = 0x28;
const PIPBOY_LIGHT_GLOW: u32 = 0xf4;
const PIPBOY_LIGHTS: u32 = 3;
/// `NiAVObject::m_uiFlags` (+0x30) and the bit `SetAppCulled` writes.
const NODE_FLAGS: u32 = 0x30;
const APP_CULLED: u32 = 1;
/// `HUDMainMenu::UpdateVisibilityState` (`00771700`, `cdecl`) and its recalculating state.
const UPDATE_HUD_STATE: u32 = 0x0077_1700;
const HUD_RECALCULATE: u32 = 1;
/// The mode `DisableMuzzleFlashLights` stores for one outside 0 to 3.
const NO_LIGHTS: u32 = u32::MAX;
const HIGHEST_MODE: u32 = 3;
/// The mod index no HUD shudder request is kept for.
const NO_MOD: u8 = 0xff;

/// `NUM_ARGS` (`*((uint8_t*)scriptData + *opcodeOffsetPtr)`): the argument count byte.
fn num_args(e: &Engine, a: &CommandArgs) -> u8 {
    e.mem.u8(a.data.wrapping_add(e.mem.u32(a.opcode_offset)))
}

/// `scriptObj->GetCompileIndex()`: the top byte of the script's id.
fn compile_index(e: &Engine, a: &CommandArgs) -> u8 {
    vars::script_mod_index(e, a.script)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_ToggleLevelUpMenu_Execute.
/// With the integer read, the level-up menu shown for any value but 0 and hidden for 0. The
/// result is left alone.
fn toggle_level_up_menu(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    if read.ok {
        level_up::set_shown(e, read.int(0, 0) != 0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_StopVATSCam_Execute.
/// `0093e770(player, 2, 0)`. With no player (5.28 calls through it), nothing. The result is left
/// alone.
fn stop_vats_cam(e: &mut Engine, _: &[u32]) -> Ret {
    let player = e.mem.u32(PLAYER);
    if player != 0 {
        e.call(STOP_VATS_CAMERA, &args![player, VATS_MODE_STOP, 0u32]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_ToggleNthPipboyLight_Execute.
/// With an index below 3 and the Pip-Boy manager's `byte028` set, the light's glow node (if it has
/// one) is culled when the second integer is 0 and shown otherwise; the result 1 then, else 0.
/// Without an interface manager or a Pip-Boy manager (5.28 reads through them) nothing is done.
fn toggle_nth_pipboy_light(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let index = read.int(0, 0);
    let visible = read.int(1, 0) != 0;
    if read.ok && index < PIPBOY_LIGHTS {
        let interface = e.mem.u32(INTERFACE_MANAGER);
        let manager = if interface == 0 {
            0
        } else {
            e.mem.u32(interface + PIPBOY_MANAGER)
        };
        if manager != 0 && e.mem.u8(manager + PIPBOY_BYTE_028) != 0 {
            let glow = e.mem.u32(manager + PIPBOY_LIGHT_GLOW + 4 * index);
            if glow != 0 {
                let flags = e.mem.u32(glow + NODE_FLAGS);
                let flags = if visible {
                    flags & !APP_CULLED
                } else {
                    flags | APP_CULLED
                };
                e.mem.set_u32(glow + NODE_FLAGS, flags);
                a.set_result(e, 1.0);
            }
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_DisableMuzzleFlashLights_Execute.
/// The muzzle flash lights' mode: the integer when it is 0 to 3, else -1 (also when it is not
/// read). The result is the mode as an unsigned integer (4294967295 for -1), echoed
/// `DisableMuzzleFlashLights >> %.f`.
fn disable_muzzle_flash_lights(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let mode = read.int(0, NO_LIGHTS);
    let mode = if mode > HIGHEST_MODE { NO_LIGHTS } else { mode };
    let result = f64::from(muzzle_flash_lights::set_mode(e, mode));
    a.set_result(e, result);
    console_echo(e, "DisableMuzzleFlashLights >> %.f", &args![result]);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_DisableMenuArrowKeys_Execute.
/// The menus' arrow keys off. The result is left alone.
fn disable_menu_arrow_keys(e: &mut Engine, _: &[u32]) -> Ret {
    arrow_keys::set_disabled(e, true);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_EnableMenuArrowKeys_Execute.
/// The menus' arrow keys on. The result is left alone.
fn enable_menu_arrow_keys(e: &mut Engine, _: &[u32]) -> Ret {
    arrow_keys::set_disabled(e, false);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetDisablePlayerControlsHUDVisibilityFlags_Execute.
/// With an argument (a count above 0) that is read, the HUD flags mode 0xC keeps are the integer
/// and the HUD's visibility is recalculated; without one, or when the read fails, the game's
/// flags are put back (and the visibility left as it is). The result is left alone.
fn set_disable_player_controls_hud_visibility_flags(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = if num_args(e, &a) != 0 {
        Some(Read::of(e, &a)).filter(|read| read.ok)
    } else {
        None
    };
    if let Some(read) = read {
        hud_flags::set(e, read.int(0, 0));
        e.call(UPDATE_HUD_STATE, &args![HUD_RECALCULATE]);
    } else {
        hud_flags::restore(e);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetCameraShakeNoHUDShudder_Execute.
/// With both floats read, the camera shake's strength and time are set and the result is 1;
/// else the result is 0 and nothing is set.
fn set_camera_shake_no_hud_shudder(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        camera_shake::set(e, read.float(0, 0.0), read.float(1, 0.0));
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetHUDShudderPower_Execute.
/// The calling script's mod (the top byte of the script's id, when not 0xFF) asks for the power
/// (-1 when not read, kept as is); the result 1. Another mod index, or a failed read: the result 0.
fn set_hud_shudder_power(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let mod_index = compile_index(e, &a);
    if mod_index < NO_MOD {
        let read = Read::of(e, &a);
        if read.ok {
            hud_shake::set(e, mod_index, read.float(0, -1.0));
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetHUDShudderPower_Execute.
/// The power the calling script's mod asked for, 0 for none (and for mod index 0xFF).
fn get_hud_shudder_power(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let power = hud_shake::get(e, compile_index(e, &a));
    a.set_result(e, f64::from(power));
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetGrenadeHoldTime_Execute.
/// How long the player has held a grenade (`timeGrenadeHeld`); 0 with no player (5.28 reads
/// through it).
fn get_grenade_hold_time(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let player = e.mem.u32(PLAYER);
    let held = if player == 0 {
        0.0
    } else {
        f64::from(e.mem.f32(player + TIME_GRENADE_HELD))
    };
    a.set_result(e, held);
    handled(true)
}

#[cfg(test)]
#[path = "menus_hud_tests.rs"]
mod tests;
