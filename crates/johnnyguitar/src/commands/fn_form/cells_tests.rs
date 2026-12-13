//! Tests of `cells`' commands, called through their records, on cells and worldspaces built in the
//! test's memory (their class's vtable first, their type byte at +4), with stand-ins at the game
//! functions they call.

use super::*;
use crate::test_support::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const CELL: u8 = 0x39;
const WRLD: u8 = 0x41;
const ECZN: u8 = 0x61;
const STAT: u8 = 0x20;

type Printed = Rc<RefCell<Vec<(Vec<u8>, f64)>>>;
type Extras = Rc<RefCell<HashMap<(u32, u32), u32>>>;
type ZoneCalls = Rc<RefCell<Vec<(u32, u32)>>>;

/// A form of `size` bytes with the class's vtable and the type byte.
fn new_form(e: &mut Engine, size: u32, vtable: u32, kind: u8) -> u32 {
    let f = e.mem.alloc(size);
    e.mem.set_u32(f, vtable);
    e.mem.set_u8(f + 4, kind);
    f
}

fn new_cell(e: &mut Engine) -> u32 {
    new_form(e, 0x100, VTBL_CELL, CELL)
}

fn new_world(e: &mut Engine) -> u32 {
    new_form(e, 0x200, VTBL_WORLDSPACE, WRLD)
}

fn new_static(e: &mut Engine) -> u32 {
    new_form(e, 0x40, super::super::VTBL_STATIC, STAT)
}

fn new_zone(e: &mut Engine, id: u32) -> u32 {
    let zone = new_form(e, 0x40, VTBL_ENCOUNTER_ZONE, ECZN);
    e.mem.set_u32(zone + FORM_ID, id);
    zone
}

/// `BaseExtraList::GetByType`'s stand-in: the extra kept for the list and type, else 0.
fn extras(e: &mut Engine) -> Extras {
    let extras = Extras::default();
    let kept = extras.clone();
    e.register_double(EXTRA_GET_BY_TYPE, move |_, a| {
        kept.borrow()
            .get(&(a[0], a[1]))
            .copied()
            .unwrap_or(0)
            .into_ret()
    });
    extras
}

/// An extra of `kind` on the cell, its field (+0xC) `value`.
fn give_extra(e: &mut Engine, extras: &Extras, cell: u32, kind: u32, value: u32) {
    let extra = e.mem.alloc(0x10);
    e.mem.set_u32(extra + EXTRA_FIELD, value);
    extras
        .borrow_mut()
        .insert((cell + CELL_EXTRA_LIST, kind), extra);
}

/// `SetEncounterZone`'s stand-in: the calls (list, zone).
fn zone_calls(e: &mut Engine) -> ZoneCalls {
    let calls = ZoneCalls::default();
    let kept = calls.clone();
    e.register_double(SET_EXTRA_ENCOUNTER_ZONE, move |_, a| {
        kept.borrow_mut().push((a[0], a[1]));
        Ret::default()
    });
    calls
}

/// The console on (the running line's flag set): what it prints, as (format, the double).
fn console(e: &mut Engine) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Printed::default();
    let kept = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        kept.borrow_mut().push((e.mem.cstr(a[1]), e.mem.f64(a[2])));
        Ret::default()
    });
    printed
}

/// The game time globals and `iHoursToRespawnCell` in memory: the days-passed global's value
/// (none: no global) and the hours to respawn.
fn time(e: &mut Engine, days_passed: Option<f32>, respawn: u32) {
    for at in [GAME_TIME_GLOBALS, HOURS_TO_RESPAWN_CELL] {
        if !e.mem.is_mapped(at) {
            e.map(at & !0xfff, 0x1000);
        }
    }
    let global = days_passed.map_or(0, |days| {
        let global = e.mem.alloc(0x40);
        e.mem.set_f32(global + GLOBAL_VALUE, days);
        global
    });
    e.mem.set_u32(GAME_TIME_GLOBALS + DAYS_PASSED, global);
    e.mem.set_u32(HOURS_TO_RESPAWN_CELL, respawn);
}

fn expired(e: &mut Engine, cell: u32) -> f64 {
    script_ref(e, 1, cell);
    call(e, IS_CELL_EXPIRED, &[form_arg(1)]).1
}

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (IS_CELL_VISITED, "IsCellVisited"),
        (IS_CELL_EXPIRED, "IsCellExpired"),
        (GET_BUFFERED_CELLS_ALT, "GetBufferedCellsAlt"),
        (SET_CELL_ENCOUNTER_ZONE, "SetCellEncounterZone"),
        (SET_WORLDSPACE_ENCOUNTER_ZONE, "SetWorldspaceEncounterZone"),
        (GET_WORLDSPACE_ENCOUNTER_ZONE, "GetWorldspaceEncounterZone"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// IsCellVisited: 1 only with an `ExtraSeenData` that has its data; none, empty or a form that is
/// not a cell: 0.
#[test]
fn cell_visited_needs_seen_data() {
    let mut e = engine(true);
    let kept = extras(&mut e);
    let cell = new_cell(&mut e);
    script_ref(&mut e, 1, cell);
    assert_eq!(call(&mut e, IS_CELL_VISITED, &[form_arg(1)]), (1, 0.0));
    give_extra(&mut e, &kept, cell, EXTRA_SEEN_DATA, 0);
    assert_eq!(call(&mut e, IS_CELL_VISITED, &[form_arg(1)]).1, 0.0);
    give_extra(&mut e, &kept, cell, EXTRA_SEEN_DATA, 0x1234);
    assert_eq!(call(&mut e, IS_CELL_VISITED, &[form_arg(1)]), (1, 1.0));
    let stat = new_static(&mut e);
    script_ref(&mut e, 1, stat);
    assert_eq!(call(&mut e, IS_CELL_VISITED, &[form_arg(1)]).1, 0.0);
}

/// IsCellVisited in console mode echoes `IsCellVisited >> %.0f` with the result; a form that is
/// not a cell echoes nothing.
#[test]
fn cell_visited_echoes_the_result() {
    let mut e = engine(true);
    let kept = extras(&mut e);
    let printed = console(&mut e);
    let cell = new_cell(&mut e);
    script_ref(&mut e, 1, cell);
    call(&mut e, IS_CELL_VISITED, &[form_arg(1)]);
    give_extra(&mut e, &kept, cell, EXTRA_SEEN_DATA, 0x1234);
    call(&mut e, IS_CELL_VISITED, &[form_arg(1)]);
    let stat = new_static(&mut e);
    script_ref(&mut e, 1, stat);
    call(&mut e, IS_CELL_VISITED, &[form_arg(1)]);
    assert_eq!(
        printed.borrow().as_slice(),
        &[
            (b"IsCellVisited >> %.0f".to_vec(), 0.0),
            (b"IsCellVisited >> %.0f".to_vec(), 1.0)
        ]
    );
}

/// IsCellExpired: no detach time extra or a time of 0 is -1; -1 and -2 are 1 whatever the clock.
#[test]
fn cell_expired_without_a_detach_time_or_after_a_reset() {
    let mut e = engine(true);
    let kept = extras(&mut e);
    time(&mut e, Some(0.0), 72);
    let cell = new_cell(&mut e);
    assert_eq!(expired(&mut e, cell), -1.0);
    give_extra(&mut e, &kept, cell, EXTRA_DETACH_TIME, 0);
    assert_eq!(expired(&mut e, cell), -1.0);
    give_extra(&mut e, &kept, cell, EXTRA_DETACH_TIME, -1i32 as u32);
    assert_eq!(expired(&mut e, cell), 1.0);
    give_extra(&mut e, &kept, cell, EXTRA_DETACH_TIME, -2i32 as u32);
    assert_eq!(expired(&mut e, cell), 1.0);
}

/// IsCellExpired: the hours passed (`floor(days * 24)`, 263 for 10.99 days) less the detach time
/// reach the hours to respawn exactly at the boundary (>=), and not an hour before.
#[test]
fn cell_expired_at_the_respawn_boundary() {
    let mut e = engine(true);
    let kept = extras(&mut e);
    time(&mut e, Some(10.99), 72);
    let cell = new_cell(&mut e);
    give_extra(&mut e, &kept, cell, EXTRA_DETACH_TIME, 191);
    assert_eq!(expired(&mut e, cell), 1.0);
    give_extra(&mut e, &kept, cell, EXTRA_DETACH_TIME, 192);
    assert_eq!(expired(&mut e, cell), 0.0);
    give_extra(&mut e, &kept, cell, EXTRA_DETACH_TIME, 1);
    assert_eq!(expired(&mut e, cell), 1.0);
    give_extra(&mut e, &kept, cell, EXTRA_DETACH_TIME, 300);
    assert_eq!(expired(&mut e, cell), 0.0);
}

/// IsCellExpired: without the days-passed global the days passed are 1 (24 hours).
#[test]
fn cell_expired_without_the_days_passed_global() {
    let mut e = engine(true);
    let kept = extras(&mut e);
    time(&mut e, None, 0);
    let cell = new_cell(&mut e);
    give_extra(&mut e, &kept, cell, EXTRA_DETACH_TIME, 24);
    assert_eq!(expired(&mut e, cell), 1.0);
    give_extra(&mut e, &kept, cell, EXTRA_DETACH_TIME, 25);
    assert_eq!(expired(&mut e, cell), 0.0);
}

/// IsCellExpired in console mode echoes `IsCellExpired >> %.0f` with the result (-1 too); a form
/// that is not a cell echoes nothing and gives 0.
#[test]
fn cell_expired_echoes_the_result() {
    let mut e = engine(true);
    let kept = extras(&mut e);
    let printed = console(&mut e);
    time(&mut e, Some(10.0), 72);
    let cell = new_cell(&mut e);
    expired(&mut e, cell);
    give_extra(&mut e, &kept, cell, EXTRA_DETACH_TIME, 168);
    expired(&mut e, cell);
    let world = new_world(&mut e);
    assert_eq!(expired(&mut e, world), 0.0);
    assert_eq!(
        printed.borrow().as_slice(),
        &[
            (b"IsCellExpired >> %.0f".to_vec(), -1.0),
            (b"IsCellExpired >> %.0f".to_vec(), 1.0)
        ]
    );
}

/// GetBufferedCellsAlt is deprecated: the result 0, the argument unused.
#[test]
fn buffered_cells_alt_is_a_stub() {
    let mut e = engine(true);
    assert_eq!(call(&mut e, GET_BUFFERED_CELLS_ALT, &[int(3)]), (1, 0.0));
}

/// SetCellEncounterZone: `SetEncounterZone` is called on the cell's extra list (+0x28) with the
/// zone, the result 1; without a zone it is called with none (the zone cleared).
#[test]
fn cell_encounter_zone_is_set_or_cleared() {
    let mut e = engine(true);
    let calls = zone_calls(&mut e);
    let cell = new_cell(&mut e);
    let zone = new_zone(&mut e, 0x1234);
    script_ref(&mut e, 1, cell);
    script_ref(&mut e, 2, zone);
    assert_eq!(
        call(&mut e, SET_CELL_ENCOUNTER_ZONE, &[form_arg(1), form_arg(2)]),
        (1, 1.0)
    );
    assert_eq!(
        call(&mut e, SET_CELL_ENCOUNTER_ZONE, &[form_arg(1)]),
        (1, 1.0)
    );
    assert_eq!(
        calls.borrow().as_slice(),
        &[(cell + 0x28, zone), (cell + 0x28, 0)]
    );
}

/// SetCellEncounterZone: a form that is not a cell, or a zone that is not an encounter zone, calls
/// nothing and gives 0.
#[test]
fn cell_encounter_zone_refuses_other_forms() {
    let mut e = engine(true);
    let calls = zone_calls(&mut e);
    let cell = new_cell(&mut e);
    let world = new_world(&mut e);
    let zone = new_zone(&mut e, 0x1234);
    script_ref(&mut e, 1, world);
    script_ref(&mut e, 2, zone);
    assert_eq!(
        call(&mut e, SET_CELL_ENCOUNTER_ZONE, &[form_arg(1), form_arg(2)]).1,
        0.0
    );
    script_ref(&mut e, 1, cell);
    script_ref(&mut e, 2, world);
    assert_eq!(
        call(&mut e, SET_CELL_ENCOUNTER_ZONE, &[form_arg(1), form_arg(2)]).1,
        0.0
    );
    assert!(calls.borrow().is_empty());
}

/// SetWorldspaceEncounterZone: the zone (+0xD0) set, the result 1; without a zone it is cleared.
#[test]
fn worldspace_encounter_zone_is_set_or_cleared() {
    let mut e = engine(true);
    let world = new_world(&mut e);
    let zone = new_zone(&mut e, 0x1234);
    script_ref(&mut e, 1, world);
    script_ref(&mut e, 2, zone);
    assert_eq!(
        call(
            &mut e,
            SET_WORLDSPACE_ENCOUNTER_ZONE,
            &[form_arg(1), form_arg(2)]
        ),
        (1, 1.0)
    );
    assert_eq!(e.mem.u32(world + 0xd0), zone);
    assert_eq!(
        call(&mut e, SET_WORLDSPACE_ENCOUNTER_ZONE, &[form_arg(1)]),
        (1, 1.0)
    );
    assert_eq!(e.mem.u32(world + 0xd0), 0);
}

/// SetWorldspaceEncounterZone: a form that is not a worldspace, or a zone that is not an
/// encounter zone, sets nothing and gives 0.
#[test]
fn worldspace_encounter_zone_refuses_other_forms() {
    let mut e = engine(true);
    let world = new_world(&mut e);
    let cell = new_cell(&mut e);
    let zone = new_zone(&mut e, 0x1234);
    e.mem.set_u32(world + 0xd0, zone);
    script_ref(&mut e, 1, cell);
    script_ref(&mut e, 2, zone);
    assert_eq!(
        call(
            &mut e,
            SET_WORLDSPACE_ENCOUNTER_ZONE,
            &[form_arg(1), form_arg(2)]
        )
        .1,
        0.0
    );
    assert_eq!(e.mem.u32(cell + 0xd0), 0);
    script_ref(&mut e, 1, world);
    script_ref(&mut e, 2, cell);
    assert_eq!(
        call(
            &mut e,
            SET_WORLDSPACE_ENCOUNTER_ZONE,
            &[form_arg(1), form_arg(2)]
        )
        .1,
        0.0
    );
    assert_eq!(e.mem.u32(world + 0xd0), zone);
}

/// GetWorldspaceEncounterZone: the zone's form id in the result's low word; no zone or a form
/// that is not a worldspace: 0.
#[test]
fn worldspace_encounter_zone_is_read_as_a_form_id() {
    let mut e = engine(true);
    let world = new_world(&mut e);
    script_ref(&mut e, 1, world);
    assert_eq!(
        call(&mut e, GET_WORLDSPACE_ENCOUNTER_ZONE, &[form_arg(1)]),
        (1, 0.0)
    );
    let zone = new_zone(&mut e, 0x0001_5a3b);
    e.mem.set_u32(world + 0xd0, zone);
    let (_, r) = call(&mut e, GET_WORLDSPACE_ENCOUNTER_ZONE, &[form_arg(1)]);
    assert_eq!(r.to_bits(), 0x0001_5a3b);
    let cell = new_cell(&mut e);
    e.mem.set_u32(cell + 0xd0, zone);
    script_ref(&mut e, 1, cell);
    let (_, r) = call(&mut e, GET_WORLDSPACE_ENCOUNTER_ZONE, &[form_arg(1)]);
    assert_eq!(r, 0.0);
}
