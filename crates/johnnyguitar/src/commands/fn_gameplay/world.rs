//! `JG/functions/fn_gameplay.cpp` (JohnnyGuitar NVSE 5.28), the commands on the world and the
//! player's state: the location's name (`GetLocationName`), the load screens' mode
//! (`GetLocationSpecificLoadScreensOnly`), the moon phase (`GetMoonPhase`), the karma reward
//! (`RewardKarmaAlt`), the player's map marker (`SetCustomMapMarker`, `ClearCustomMapMarker`),
//! the yield timer (`GetYieldTimer`, `SetYieldTimer`), the combat music switch
//! (`ToggleCombatMusic`, `IsCombatMusicEnabled`) and the media location controller override
//! (`SetMediaLocationControllerOverride`, `ClearMediaLocationControllerOverride`).

use crate::commands::{console_echo, Handlers};
use crate::systems::gameplay::{combat_music, media_location};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs, EvalArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (TOGGLE_COMBAT_MUSIC, toggle_combat_music, None),
    (IS_COMBAT_MUSIC_ENABLED, is_combat_music_enabled, None),
    (GET_LOCATION_SPECIFIC_LOAD_SCREENS_ONLY, get_location_specific_load_screens_only, Some(get_location_specific_load_screens_only_eval)),
    (GET_LOCATION_NAME, get_location_name, None),
    (GET_MOON_PHASE, get_moon_phase, None),
    (REWARD_KARMA_ALT, reward_karma_alt, None),
    (SET_CUSTOM_MAP_MARKER, set_custom_map_marker, None),
    (CLEAR_CUSTOM_MAP_MARKER, clear_custom_map_marker, None),
    (SET_MEDIA_LOCATION_CONTROLLER_OVERRIDE, set_media_location_controller_override, None),
    (CLEAR_MEDIA_LOCATION_CONTROLLER_OVERRIDE, clear_media_location_controller_override, None),
    (GET_YIELD_TIMER, get_yield_timer, None),
    (SET_YIELD_TIMER, set_yield_timer, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const TOGGLE_COMBAT_MUSIC: u32 = 0x318b;
pub(crate) const IS_COMBAT_MUSIC_ENABLED: u32 = 0x318c;
pub(crate) const GET_LOCATION_SPECIFIC_LOAD_SCREENS_ONLY: u32 = 0x31af;
pub(crate) const GET_LOCATION_NAME: u32 = 0x31bb;
pub(crate) const GET_MOON_PHASE: u32 = 0x31e6;
pub(crate) const REWARD_KARMA_ALT: u32 = 0x31e8;
pub(crate) const SET_CUSTOM_MAP_MARKER: u32 = 0x3213;
pub(crate) const CLEAR_CUSTOM_MAP_MARKER: u32 = 0x3214;
pub(crate) const SET_MEDIA_LOCATION_CONTROLLER_OVERRIDE: u32 = 0x3226;
pub(crate) const CLEAR_MEDIA_LOCATION_CONTROLLER_OVERRIDE: u32 = 0x3227;
pub(crate) const GET_YIELD_TIMER: u32 = 0x325e;
pub(crate) const SET_YIELD_TIMER: u32 = 0x325f;

/// The player (`PlayerCharacter::GetSingleton`).
const PLAYER: u32 = 0x011d_ea3c;
/// A reference's `parentCell` (+0x40), its `TESChildCell` base (+0x18, whose slot 0 is
/// `GetSaveParentCell`) and its position (+0x30, which `GetPos` answers).
const PARENT_CELL: u32 = 0x40;
const CHILD_CELL: u32 = 0x18;
const POSITION: u32 = 0x30;
/// A cell's `cellFlags` (+0x24, bit 0 the interior's), its name (`TESFullName` +0x18, its
/// `BSString`'s text at +0x1C) and `worldSpace` (+0xC0).
const CELL_FLAGS: u32 = 0x24;
const CELL_INTERIOR: u8 = 1;
const CELL_NAME: u32 = 0x1c;
const CELL_WORLD_SPACE: u32 = 0xc0;
/// `TESWorldSpace::GetMapNameForLocation` (vtable +0x138: the `BSString` to fill, x, y, z).
const MAP_NAME_FOR_LOCATION: u32 = 0x138;
/// `BSString`'s size (the text, its length and its capacity, two shorts) and its destructor
/// (`004037d0`).
const BS_STRING_SIZE: u32 = 8;
const BS_STRING_LENGTH: u32 = 4;
const BS_STRING_DESTRUCTOR: u32 = 0x0040_37d0;
/// The size of `GetLocationName`'s buffer.
const LOCATION_NAME_BUFFER: usize = 256;
/// The load screens' mode byte and the moon phase (an int).
const LOCATION_SPECIFIC_LOAD_SCREENS_ONLY: u32 = 0x011c_abb8;
const MOON_PHASE: u32 = 0x011c_ca80;
/// The player's `ActorValueOwner` (+0xA4) and its `GetActorValueI` (vtable +0x8); the player's
/// `ModActorValue` (vtable +0x3A8: the actor value, the change, 0).
const ACTOR_VALUE_OWNER: u32 = 0xa4;
const GET_ACTOR_VALUE_I: u32 = 0x8;
const MOD_ACTOR_VALUE: u32 = 0x3a8;
/// The actor value `kAVCode_Karma`.
const KARMA: u32 = 0x17;
/// The game settings `iKarmaMax` and `iKarmaMin`, read as `Setting::Int` does (`0043d4d0` answers
/// the address of a setting's value).
const KARMA_MAX: u32 = 0x011c_d644;
const KARMA_MIN: u32 = 0x011c_dd6c;
const SETTING_VALUE: u32 = 0x0043_d4d0;
/// `PlayerCharacter::SetPlayerMapMarker` (`00952e60`, `thiscall`: x, y, z, the cell or world
/// space) and `RemovePlayerMapMarker` (`00952f90`, `thiscall`).
const SET_PLAYER_MAP_MARKER: u32 = 0x0095_2e60;
const REMOVE_PLAYER_MAP_MARKER: u32 = 0x0095_2f90;
/// `PlayerCharacter::fYieldTimer`.
const YIELD_TIMER: u32 = 0xd70;
/// `kVtbl_MediaLocationController`, which `IS_TYPE` compares a form's vtable with.
const MEDIA_LOCATION_CONTROLLER_VTABLE: u32 = 0x0103_40c4;

fn player(e: &Engine) -> u32 {
    e.mem.u32(PLAYER)
}

fn is_interior(e: &Engine, cell: u32) -> bool {
    e.mem.u8(cell + CELL_FLAGS) & CELL_INTERIOR != 0
}

fn setting_int(e: &mut Engine, setting: u32) -> i32 {
    let at = e.call(SETTING_VALUE, &args![setting]).u32();
    e.mem.i32(at)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp: GetWorldspace.
/// The world space of the reference's exterior cell (its parent cell, else its child cell's saved
/// parent), 0 for an interior or no cell.
fn world_space(e: &mut Engine, reference: u32) -> u32 {
    let mut cell = e.mem.u32(reference + PARENT_CELL);
    if cell == 0 {
        cell = e.vcall(reference + CHILD_CELL, 0, &args![]).u32();
    }
    if cell != 0 && !is_interior(e, cell) {
        e.mem.u32(cell + CELL_WORLD_SPACE)
    } else {
        0
    }
}

/// `GetMapNameForLocation`'s answer for the reference's position (into a local `BSString`,
/// destroyed after): its text, empty for none.
fn map_name(e: &mut Engine, world_space: u32, reference: u32) -> Vec<u8> {
    let position = [
        e.mem.u32(reference + POSITION),
        e.mem.u32(reference + POSITION + 4),
        e.mem.u32(reference + POSITION + 8),
    ];
    e.with_stack(BS_STRING_SIZE, |e, string| {
        let at = string.addr();
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at + BS_STRING_LENGTH, 0);
        e.vcall(
            world_space,
            MAP_NAME_FOR_LOCATION,
            &args![at, position[0], position[1], position[2]],
        );
        let (text, length) = (e.mem.u32(at), e.mem.u16(at + BS_STRING_LENGTH));
        let name = if text != 0 && length != 0 {
            e.mem.cstr(text)
        } else {
            Vec::new()
        };
        e.call(BS_STRING_DESTRUCTOR, &args![at]);
        name
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetLocationName_Execute.
/// The calling reference's location as the string result: its parent cell's name when that is an
/// interior, else its exterior world space's map name for its position; "" for neither. 5.28 copies
/// the name into a 256-byte buffer with `strcpy_s`, which a name of 256 bytes or more overruns
/// (its invalid-parameter handler): the port stops there, as it does for a text read into such a
/// buffer ([`nvse::commands::arg_in_buffer`]). Without a calling reference (5.28 reads it
/// unchecked) the answer is "".
fn get_location_name(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let mut name = Vec::new();
    if a.this_obj != 0 {
        let cell = e.mem.u32(a.this_obj + PARENT_CELL);
        if cell != 0 && is_interior(e, cell) {
            let text = e.mem.u32(cell + CELL_NAME);
            if text != 0 {
                name = e.mem.cstr(text);
            }
        } else {
            let space = world_space(e, a.this_obj);
            if space != 0 {
                name = map_name(e, space, a.this_obj);
            }
        }
    }
    assert!(
        name.len() < LOCATION_NAME_BUFFER,
        "GetLocationName: a name of {} bytes runs past JohnnyGuitar's {LOCATION_NAME_BUFFER}-byte \
         buffer: the port stops here",
        name.len()
    );
    nvse::commands::string::assign_to_string_var(e, &a, &name);
    handled(true)
}

fn load_screens_mode(e: &Engine) -> f64 {
    f64::from(e.mem.u8(LOCATION_SPECIFIC_LOAD_SCREENS_ONLY))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetLocationSpecificLoadScreensOnly_Execute.
/// The load screens' mode byte as the result.
fn get_location_specific_load_screens_only(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let mode = load_screens_mode(e);
    a.set_result(e, mode);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetLocationSpecificLoadScreensOnly_Eval.
/// The same byte as a condition's result.
fn get_location_specific_load_screens_only_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let mode = load_screens_mode(e);
    e.mem.set_f64(a.result, mode);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetMoonPhase_Execute.
/// The moon phase index as the result.
fn get_moon_phase(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let phase = f64::from(e.mem.i32(MOON_PHASE));
    a.set_result(e, phase);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_RewardKarmaAlt_Execute.
/// The player's karma changed by the amount read (0 when not read), the change cut so that the
/// karma stays within `iKarmaMin` and `iKarmaMax` (a karma already outside them is brought to the
/// limit); the result 1 when the change is not 0, else 0. No message, no sound.
fn reward_karma_alt(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let mut delta = read.int(0, 0) as i32;
    let player = player(e);
    let karma = e
        .vcall(player + ACTOR_VALUE_OWNER, GET_ACTOR_VALUE_I, &args![KARMA])
        .i32();
    let max = setting_int(e, KARMA_MAX);
    let min = setting_int(e, KARMA_MIN);
    if delta >= 0 && delta.wrapping_add(karma) > max {
        delta = max.wrapping_sub(karma);
    } else if delta < 0 && delta.wrapping_add(karma) < min {
        delta = min.wrapping_sub(karma);
    }
    if delta != 0 {
        e.vcall(player, MOD_ACTOR_VALUE, &args![KARMA, delta as u32, 0u32]);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetCustomMapMarker_Execute.
/// With the three coordinates read and the player in a cell: the player's map marker put at them
/// in that cell when it is an interior, else in its world space; the result 1. Otherwise 0.
fn set_custom_map_marker(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        let (x, y, z) = (read.float(0, 0.0), read.float(1, 0.0), read.float(2, 0.0));
        let player = player(e);
        let cell = e.mem.u32(player + PARENT_CELL);
        let space = if cell == 0 {
            0
        } else if is_interior(e, cell) {
            cell
        } else {
            e.mem.u32(cell + CELL_WORLD_SPACE)
        };
        if space != 0 {
            e.call(SET_PLAYER_MAP_MARKER, &args![player, x, y, z, space]);
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_ClearCustomMapMarker_Execute.
/// The player's map marker removed; the result 1.
fn clear_custom_map_marker(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let player = player(e);
    e.call(REMOVE_PLAYER_MAP_MARKER, &args![player]);
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetYieldTimer_Execute.
/// With the time read: the player's yield timer is it; the result 1. Otherwise 0.
fn set_yield_timer(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        let player = player(e);
        e.mem.set_f32(player + YIELD_TIMER, read.float(0, 0.0));
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_GetYieldTimer_Execute.
/// The player's yield timer as the result.
fn get_yield_timer(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let player = player(e);
    let timer = f64::from(e.mem.f32(player + YIELD_TIMER));
    a.set_result(e, timer);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_ToggleCombatMusic_Execute.
/// The combat music off when the argument read is 0, on for any other (1 when not read). The
/// result is left as the call found it.
fn toggle_combat_music(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    combat_music::set_disabled(e, read.int(0, 1) == 0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_IsCombatMusicEnabled_Execute.
/// 1 when the combat music is on, else 0; echoed `IsCombatMusicEnabled >> %.f`.
fn is_combat_music_enabled(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let enabled = if combat_music::disabled(e) { 0.0 } else { 1.0 };
    a.set_result(e, enabled);
    console_echo(e, "IsCombatMusicEnabled >> %.f", &args![enabled]);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_SetMediaLocationControllerOverride_Execute.
/// With a form read that is exactly a media location controller (its vtable, as `IS_TYPE`
/// compares): it is the override; the result 1. Otherwise 0.
fn set_media_location_controller_override(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let controller = read.form(0);
    if read.ok && controller != 0 && e.mem.u32(controller) == MEDIA_LOCATION_CONTROLLER_VTABLE {
        media_location::set(e, controller);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// Cmd_ClearMediaLocationControllerOverride_Execute.
/// No override; the result 1.
fn clear_media_location_controller_override(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    media_location::reset(e);
    a.set_result(e, 1.0);
    handled(true)
}

#[cfg(test)]
#[path = "world_tests.rs"]
mod tests;
