//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28): the cell and worldspace commands built so
//! far: whether a cell was visited (`IsCellVisited`) or has expired (`IsCellExpired`), the
//! deprecated `GetBufferedCellsAlt`, and the encounter zones of a cell (`SetCellEncounterZone`)
//! and a worldspace (`SetWorldspaceEncounterZone`, `GetWorldspaceEncounterZone`).

use super::super::{console_echo, Handlers};
use super::{is_type, VTBL_CELL};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (IS_CELL_VISITED, is_cell_visited, None),
    (IS_CELL_EXPIRED, is_cell_expired, None),
    (GET_BUFFERED_CELLS_ALT, get_buffered_cells_alt, None),
    (SET_CELL_ENCOUNTER_ZONE, set_cell_encounter_zone, None),
    (SET_WORLDSPACE_ENCOUNTER_ZONE, set_worldspace_encounter_zone, None),
    (GET_WORLDSPACE_ENCOUNTER_ZONE, get_worldspace_encounter_zone, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const IS_CELL_VISITED: u32 = 0x3105;
pub(crate) const IS_CELL_EXPIRED: u32 = 0x3106;
pub(crate) const GET_BUFFERED_CELLS_ALT: u32 = 0x3120;
pub(crate) const SET_CELL_ENCOUNTER_ZONE: u32 = 0x31c8;
pub(crate) const SET_WORLDSPACE_ENCOUNTER_ZONE: u32 = 0x31c9;
pub(crate) const GET_WORLDSPACE_ENCOUNTER_ZONE: u32 = 0x31ca;

/// The classes' vtables JohnnyGuitar's `IS_TYPE` compares the form's first word with
/// (`kVtbl_TESWorldSpace`, `kVtbl_BGSEncounterZone`, `nvse/GameForms.h` (JohnnyGuitar NVSE)).
pub(crate) const VTBL_WORLDSPACE: u32 = 0x0103_195c;
pub(crate) const VTBL_ENCOUNTER_ZONE: u32 = 0x0102_cbbc;

/// A form's id (`TESForm::GetFormID`, +0xC).
const FORM_ID: u32 = 0xc;

/// `TESObjectCELL::extraDataList` (+0x28, a `BaseExtraList` in place), `BaseExtraList::GetByType`
/// (`00410220`, `thiscall`: the list, the type) and the field of `ExtraSeenData` (`pSeenData`),
/// `ExtraDetachTime` (`uiTime`) and `ExtraEncounterZone` (`pZone`) after the extra's header
/// (+0xC); their types (`BSExtraData::Type`).
const CELL_EXTRA_LIST: u32 = 0x28;
const EXTRA_GET_BY_TYPE: u32 = 0x0041_0220;
const EXTRA_FIELD: u32 = 0xc;
const EXTRA_SEEN_DATA: u32 = 5;
const EXTRA_DETACH_TIME: u32 = 11;

/// `SetEncounterZone`'s call (`00421C60`, `thiscall`: the `BaseExtraList`, the zone): the list's
/// `ExtraEncounterZone` set to the zone, or removed for none.
const SET_EXTRA_ENCOUNTER_ZONE: u32 = 0x0042_1c60;

/// `TESWorldSpace::pEncounterZone` (+0xD0).
const WORLDSPACE_ENCOUNTER_ZONE: u32 = 0xd0;

/// `g_gameTimeGlobals` (`GameTimeGlobals`, `011DE7B8`): its days-passed global (+0x10), whose
/// value is at +0x24 (a `float`); `iHoursToRespawnCell` (`011CA164`, a `uint32_t`).
const GAME_TIME_GLOBALS: u32 = 0x011d_e7b8;
const DAYS_PASSED: u32 = 0x10;
const GLOBAL_VALUE: u32 = 0x24;
const HOURS_TO_RESPAWN_CELL: u32 = 0x011c_a164;

/// A cell's extra of `kind` (0 for none).
fn cell_extra(e: &mut Engine, cell: u32, kind: u32) -> u32 {
    e.call(EXTRA_GET_BY_TYPE, &args![cell + CELL_EXTRA_LIST, kind])
        .u32()
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_IsCellVisited_Execute.
/// 1 when the cell has seen data (an `ExtraSeenData` with its data), else 0; in console mode
/// echoes the result. Not a cell: the result 0, nothing echoed.
fn is_cell_visited(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let cell = read.form(0);
    if read.ok && cell != 0 && is_type(e, cell, VTBL_CELL) {
        let seen = cell_extra(e, cell, EXTRA_SEEN_DATA);
        let visited = seen != 0 && e.mem.u32(seen + EXTRA_FIELD) != 0;
        let result = if visited { 1.0 } else { 0.0 };
        a.set_result(e, result);
        console_echo(e, "IsCellVisited >> %.0f", &args![result]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_IsCellExpired_Execute.
/// Whether the cell is due to respawn: -1 without a detach time (an `ExtraDetachTime` of 0 or
/// none), 1 for -1 (`ResetInterior`) or -2 (`ResetInteriorAlt`), else 1 when the whole hours
/// passed (`floor(days passed * 24)`, the days passed 1 without its global) less the detach time
/// reach `iHoursToRespawnCell`, each step in 5.28's types (a `float` less the `int32_t`, compared
/// with the `uint32_t` as `float`s); in console mode echoes the result. Not a cell: the result 0,
/// nothing echoed.
fn is_cell_expired(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let cell = read.form(0);
    if read.ok && cell != 0 && is_type(e, cell, VTBL_CELL) {
        let detach = cell_extra(e, cell, EXTRA_DETACH_TIME);
        let detach_time = if detach == 0 {
            0
        } else {
            e.mem.u32(detach + EXTRA_FIELD) as i32
        };
        let result = match detach_time {
            0 => -1.0,
            -1 | -2 => 1.0,
            _ => {
                let global = e.mem.u32(GAME_TIME_GLOBALS + DAYS_PASSED);
                let days_passed = if global == 0 {
                    1.0
                } else {
                    e.mem.f32(global + GLOBAL_VALUE)
                };
                let hours_passed = (f64::from(days_passed) * 24.0).floor() as f32;
                let respawn = e.mem.u32(HOURS_TO_RESPAWN_CELL);
                if hours_passed - detach_time as f32 >= respawn as f32 {
                    1.0
                } else {
                    0.0
                }
            }
        };
        a.set_result(e, result);
        console_echo(e, "IsCellExpired >> %.0f", &args![result]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetBufferedCellsAlt_Execute.
/// The deprecated JIP function: the result 0.
fn get_buffered_cells_alt(e: &mut Engine, w: &[u32]) -> Ret {
    CommandArgs::new(w).set_result(e, 0.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetCellEncounterZone_Execute.
/// The cell's encounter zone set (`SetEncounterZone` on its extra list), or removed without a
/// zone; the result 1. Not a cell, or a zone that is not an encounter zone: nothing set, the
/// result 0. Whether the arguments were read is not asked, as in 5.28, which reads the cell
/// unchecked when none was (an uninitialised pointer): here that is no cell.
fn set_cell_encounter_zone(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (cell, zone) = (read.form(0), read.form(1));
    if cell != 0
        && is_type(e, cell, VTBL_CELL)
        && (zone == 0 || is_type(e, zone, VTBL_ENCOUNTER_ZONE))
    {
        e.call(
            SET_EXTRA_ENCOUNTER_ZONE,
            &args![cell + CELL_EXTRA_LIST, zone],
        );
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetWorldspaceEncounterZone_Execute.
/// The worldspace's encounter zone set, or cleared without a zone; the result 1. Not a
/// worldspace, or a zone that is not an encounter zone: nothing set, the result 0. Whether the
/// arguments were read is not asked, as in 5.28, which reads the worldspace unchecked when none
/// was (an uninitialised pointer): here that is no worldspace.
fn set_worldspace_encounter_zone(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (world, zone) = (read.form(0), read.form(1));
    if world != 0
        && is_type(e, world, VTBL_WORLDSPACE)
        && (zone == 0 || is_type(e, zone, VTBL_ENCOUNTER_ZONE))
    {
        e.mem.set_u32(world + WORLDSPACE_ENCOUNTER_ZONE, zone);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetWorldspaceEncounterZone_Execute.
/// The worldspace's encounter zone, as a form id in the result's low word. Not a worldspace or
/// without a zone: the result 0.
fn get_worldspace_encounter_zone(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let world = read.form(0);
    if read.ok && world != 0 && is_type(e, world, VTBL_WORLDSPACE) {
        let zone = e.mem.u32(world + WORLDSPACE_ENCOUNTER_ZONE);
        if zone != 0 {
            let id = e.mem.u32(zone + FORM_ID);
            a.set_form_result(e, id);
        }
    }
    handled(true)
}

#[cfg(test)]
#[path = "cells_tests.rs"]
mod tests;
