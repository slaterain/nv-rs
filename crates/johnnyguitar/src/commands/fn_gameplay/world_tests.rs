//! Tests of `world`'s commands, called through their records.

use super::*;
use crate::systems::test_forms::{engine, form, r, refs};
use crate::test_support::{call, int, line, num, RESULT};
use std::cell::RefCell;
use std::rc::Rc;

/// The game functions the tests stand in for: the world space's map name, the child cell's saved
/// parent, the player's actor value and its change.
const MAP_NAME_FN: u32 = 0x0f20_0000;
const SAVE_PARENT_FN: u32 = 0x0f20_0010;
const GET_AV_FN: u32 = 0x0f20_0020;
const MOD_AV_FN: u32 = 0x0f20_0030;

type Log = Rc<RefCell<Vec<Vec<u32>>>>;

/// The opcodes are their slots' commands.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (TOGGLE_COMBAT_MUSIC, "ToggleCombatMusic"),
        (IS_COMBAT_MUSIC_ENABLED, "IsCombatMusicEnabled"),
        (
            GET_LOCATION_SPECIFIC_LOAD_SCREENS_ONLY,
            "GetLocationSpecificLoadScreensOnly",
        ),
        (GET_LOCATION_NAME, "GetLocationName"),
        (GET_MOON_PHASE, "GetMoonPhase"),
        (REWARD_KARMA_ALT, "RewardKarmaAlt"),
        (SET_CUSTOM_MAP_MARKER, "SetCustomMapMarker"),
        (CLEAR_CUSTOM_MAP_MARKER, "ClearCustomMapMarker"),
        (
            SET_MEDIA_LOCATION_CONTROLLER_OVERRIDE,
            "SetMediaLocationControllerOverride",
        ),
        (
            CLEAR_MEDIA_LOCATION_CONTROLLER_OVERRIDE,
            "ClearMediaLocationControllerOverride",
        ),
        (GET_YIELD_TIMER, "GetYieldTimer"),
        (SET_YIELD_TIMER, "SetYieldTimer"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

fn map_page(e: &mut Engine, addr: u32) {
    let page = addr & !0xfff;
    if !e.mem.is_mapped(page) {
        e.map(page, 0x1000);
    }
}

fn text(e: &mut Engine, bytes: &[u8]) -> u32 {
    let at = e.mem.alloc(bytes.len() as u32 + 1);
    e.mem.write(at, bytes);
    e.mem.set_u8(at + bytes.len() as u32, 0);
    at
}

/// The player, in `cell` (0 for none).
fn player_in(e: &mut Engine, cell: u32) -> u32 {
    map_page(e, PLAYER);
    let player = e.mem.alloc(0x1000);
    e.mem.set_u32(PLAYER, player);
    e.mem.set_u32(player + PARENT_CELL, cell);
    player
}

/// A cell: an interior or not, with its name (none: no text) and world space.
fn cell(e: &mut Engine, interior: bool, name: Option<&[u8]>, world_space: u32) -> u32 {
    let cell = e.mem.alloc(0x100);
    e.mem.set_u8(cell + CELL_FLAGS, u8::from(interior));
    if let Some(name) = name {
        let at = text(e, name);
        e.mem.set_u32(cell + CELL_NAME, at);
    }
    e.mem.set_u32(cell + CELL_WORLD_SPACE, world_space);
    cell
}

/// A world space whose map name for a location is `name` (none for an empty one), the BSStrings
/// and positions it was asked for in the log.
fn world_space(e: &mut Engine, name: &'static [u8]) -> (u32, Log) {
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + MAP_NAME_FOR_LOCATION, MAP_NAME_FN);
    let space = e.mem.alloc(0x100);
    e.mem.set_u32(space, vtable);
    let asked: Log = Rc::default();
    let log = asked.clone();
    e.register_double(MAP_NAME_FN, move |e, a| {
        log.borrow_mut().push(a[..5].to_vec());
        if !name.is_empty() {
            let at = text(e, name);
            e.mem.set_u32(a[1], at);
            e.mem.set_u16(a[1] + BS_STRING_LENGTH, name.len() as u16);
        }
        1u32.into_ret()
    });
    (space, asked)
}

/// A destructor stand-in for the BSString, logging what it was given.
fn destructed(e: &mut Engine) -> Log {
    let log: Log = Rc::default();
    let l = log.clone();
    e.register_double(BS_STRING_DESTRUCTOR, move |_, a| {
        l.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    log
}

/// A reference at (10, 20, 30) in `cell`, calling.
fn reference(e: &mut Engine, cell: u32) -> u32 {
    let reference = e.mem.alloc(0x100);
    e.mem.set_u32(reference + PARENT_CELL, cell);
    for (i, v) in [10.0f32, 20.0, 30.0].into_iter().enumerate() {
        e.mem.set_f32(reference + POSITION + 4 * i as u32, v);
    }
    reference
}

/// `opcode` called on `this`: the result.
fn call_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> f64 {
    let mut words = line(e, opcode, args);
    words[2] = this;
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    e.call(execute, &words);
    e.mem.f64(RESULT)
}

fn string_result(e: &Engine, result: f64) -> Vec<u8> {
    nvse::vars::string(e, result as u32).unwrap()
}

/// The console's echoes, each its format and the double after it.
type Echoes = Rc<RefCell<Vec<(Vec<u8>, f64)>>>;

fn console(e: &mut Engine) -> Echoes {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        p.borrow_mut().push((e.mem.cstr(a[1]), e.mem.f64(a[2])));
        Ret::default()
    });
    printed
}

/// GetLocationName in an interior: the cell's name, its world space not asked.
#[test]
fn an_interior_gives_its_cells_name() {
    let (mut e, _) = engine(true);
    let (space, asked) = world_space(&mut e, b"Mojave");
    let interior = cell(&mut e, true, Some(b"Doc Mitchell's House"), space);
    let reference = reference(&mut e, interior);
    let result = call_on(&mut e, GET_LOCATION_NAME, reference, &[]);
    assert_eq!(string_result(&e, result), b"Doc Mitchell's House");
    assert!(asked.borrow().is_empty());
}

/// GetLocationName in an exterior: the world space's map name for the reference's position, the
/// temporary string destroyed after; an unnamed result is "".
#[test]
fn an_exterior_gives_the_map_name_of_its_position() {
    let (mut e, _) = engine(true);
    let freed = destructed(&mut e);
    let (space, asked) = world_space(&mut e, b"Goodsprings");
    let exterior = cell(&mut e, false, None, space);
    let reference = reference(&mut e, exterior);
    let result = call_on(&mut e, GET_LOCATION_NAME, reference, &[]);
    assert_eq!(string_result(&e, result), b"Goodsprings");
    let asked = asked.borrow();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0][0], space);
    assert_eq!(f32::from_bits(asked[0][2]), 10.0);
    assert_eq!(f32::from_bits(asked[0][3]), 20.0);
    assert_eq!(f32::from_bits(asked[0][4]), 30.0);
    assert_eq!(freed.borrow().as_slice(), &[vec![asked[0][1]]]);

    let (unnamed, _) = world_space(&mut e, b"");
    let exterior = cell(&mut e, false, None, unnamed);
    let reference = self::reference(&mut e, exterior);
    let result = call_on(&mut e, GET_LOCATION_NAME, reference, &[]);
    assert_eq!(string_result(&e, result), b"");
}

/// GetLocationName with no parent cell: the child cell's saved parent decides.
#[test]
fn without_a_parent_cell_the_saved_parent_decides() {
    let (mut e, _) = engine(true);
    destructed(&mut e);
    let (space, _) = world_space(&mut e, b"Primm");
    let exterior = cell(&mut e, false, None, space);
    let reference = reference(&mut e, 0);
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable, SAVE_PARENT_FN);
    e.mem.set_u32(reference + CHILD_CELL, vtable);
    e.register_double(SAVE_PARENT_FN, move |_, a| {
        assert_eq!(a[0], reference + CHILD_CELL);
        exterior.into_ret()
    });
    let result = call_on(&mut e, GET_LOCATION_NAME, reference, &[]);
    assert_eq!(string_result(&e, result), b"Primm");
}

/// GetLocationName with no calling reference, or one in no cell and without a saved parent: "".
#[test]
fn without_a_place_the_name_is_empty() {
    let (mut e, _) = engine(true);
    let result = call_on(&mut e, GET_LOCATION_NAME, 0, &[]);
    assert_eq!(string_result(&e, result), b"");
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable, SAVE_PARENT_FN);
    e.register(SAVE_PARENT_FN, |_, _| 0u32.into_ret());
    let reference = reference(&mut e, 0);
    e.mem.set_u32(reference + CHILD_CELL, vtable);
    let result = call_on(&mut e, GET_LOCATION_NAME, reference, &[]);
    assert_eq!(string_result(&e, result), b"");
}

/// GetLocationName with a name of 256 bytes: 5.28's buffer overruns, the port stops.
#[test]
#[should_panic(expected = "runs past")]
fn a_name_past_the_buffer_stops_the_port() {
    let (mut e, _) = engine(true);
    let interior = cell(&mut e, true, Some(&[b'x'; 256]), 0);
    let reference = reference(&mut e, interior);
    call_on(&mut e, GET_LOCATION_NAME, reference, &[]);
}

/// GetLocationSpecificLoadScreensOnly: the mode byte, as a command and as a condition.
#[test]
fn the_load_screens_mode_is_its_byte() {
    let (mut e, _) = engine(true);
    e.mem.set_u8(LOCATION_SPECIFIC_LOAD_SCREENS_ONLY, 2);
    assert_eq!(
        call(&mut e, GET_LOCATION_SPECIFIC_LOAD_SCREENS_ONLY, &[]).1,
        2.0
    );
    e.mem.set_f64(RESULT, 9.0);
    get_location_specific_load_screens_only_eval(&mut e, &[0, 0, 0, RESULT]);
    assert_eq!(e.mem.f64(RESULT), 2.0);
}

/// GetMoonPhase: the moon phase index.
#[test]
fn the_moon_phase_is_its_index() {
    let (mut e, _) = engine(true);
    map_page(&mut e, MOON_PHASE);
    e.mem.set_u32(MOON_PHASE, 5);
    assert_eq!(call(&mut e, GET_MOON_PHASE, &[]).1, 5.0);
}

/// The player with a karma of `karma`, the limits `min` and `max`, and the change logged.
fn karma_player(e: &mut Engine, karma: i32, min: i32, max: i32) -> Log {
    let player = player_in(e, 0);
    let owner_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(owner_vtable + GET_ACTOR_VALUE_I, GET_AV_FN);
    e.mem.set_u32(player + ACTOR_VALUE_OWNER, owner_vtable);
    let vtable = e.mem.alloc(0x400);
    e.mem.set_u32(vtable + MOD_ACTOR_VALUE, MOD_AV_FN);
    e.mem.set_u32(player, vtable);
    e.register_double(GET_AV_FN, move |_, a| {
        assert_eq!((a[0], a[1]), (player + ACTOR_VALUE_OWNER, KARMA));
        (karma as u32).into_ret()
    });
    for (setting, value) in [(KARMA_MAX, max), (KARMA_MIN, min)] {
        map_page(e, setting);
        e.mem.set_u32(setting, value as u32);
    }
    e.register(SETTING_VALUE, |_, a| a[0].into_ret());
    let changes: Log = Rc::default();
    let log = changes.clone();
    e.register_double(MOD_AV_FN, move |_, a| {
        assert_eq!(a[0], player);
        log.borrow_mut().push(a[1..].to_vec());
        Ret::default()
    });
    changes
}

/// RewardKarmaAlt: the change within the limits goes through whole; one past a limit is cut to
/// reach it; a karma already past one is brought back to it; no change leaves the result 0.
#[test]
fn karma_changes_within_its_limits() {
    let (mut e, _) = engine(true);
    let changes = karma_player(&mut e, 0, -1000, 1000);
    assert_eq!(call(&mut e, REWARD_KARMA_ALT, &[int(10)]).1, 1.0);
    assert_eq!(changes.borrow().as_slice(), &[vec![KARMA, 10, 0]]);

    let (mut e, _) = engine(true);
    let changes = karma_player(&mut e, 990, -1000, 1000);
    assert_eq!(call(&mut e, REWARD_KARMA_ALT, &[int(50)]).1, 1.0);
    assert_eq!(changes.borrow().as_slice(), &[vec![KARMA, 10, 0]]);

    let (mut e, _) = engine(true);
    let changes = karma_player(&mut e, -990, -1000, 1000);
    assert_eq!(call(&mut e, REWARD_KARMA_ALT, &[int(-50)]).1, 1.0);
    assert_eq!(
        changes.borrow().as_slice(),
        &[vec![KARMA, (-10i32) as u32, 0]]
    );

    let (mut e, _) = engine(true);
    let changes = karma_player(&mut e, 1100, -1000, 1000);
    assert_eq!(call(&mut e, REWARD_KARMA_ALT, &[int(5)]).1, 1.0);
    assert_eq!(
        changes.borrow().as_slice(),
        &[vec![KARMA, (-100i32) as u32, 0]]
    );
}

/// RewardKarmaAlt with nothing to change (at the limit, 0, or no argument): no change, result 0.
#[test]
fn no_karma_change_is_not_made() {
    let (mut e, _) = engine(true);
    let changes = karma_player(&mut e, 1000, -1000, 1000);
    assert_eq!(call(&mut e, REWARD_KARMA_ALT, &[int(5)]).1, 0.0);
    assert_eq!(call(&mut e, REWARD_KARMA_ALT, &[int(0)]).1, 0.0);
    assert_eq!(call(&mut e, REWARD_KARMA_ALT, &[]).1, 0.0);
    assert!(changes.borrow().is_empty());
}

/// The map marker functions' stand-ins, logging their words.
fn marker_stand_ins(e: &mut Engine) -> (Log, Log) {
    let set: Log = Rc::default();
    let cleared: Log = Rc::default();
    for (at, log) in [
        (SET_PLAYER_MAP_MARKER, &set),
        (REMOVE_PLAYER_MAP_MARKER, &cleared),
    ] {
        let log = log.clone();
        e.register_double(at, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
    }
    (set, cleared)
}

/// SetCustomMapMarker: the marker goes in the player's cell when it is an interior, else its world
/// space; with no cell it is not set and the result is 0.
#[test]
fn the_marker_goes_in_the_players_place() {
    let (mut e, _) = engine(true);
    let (set, _) = marker_stand_ins(&mut e);
    let args = [num(1.5), num(-2.0), num(3.0)];
    let bits = |v: f32| v.to_bits();

    let player = player_in(&mut e, 0);
    assert_eq!(call(&mut e, SET_CUSTOM_MAP_MARKER, &args).1, 0.0);
    assert!(set.borrow().is_empty());

    let interior = cell(&mut e, true, None, 0x0abc_0000);
    e.mem.set_u32(player + PARENT_CELL, interior);
    assert_eq!(call(&mut e, SET_CUSTOM_MAP_MARKER, &args).1, 1.0);
    let exterior = cell(&mut e, false, None, 0x0abc_0000);
    e.mem.set_u32(player + PARENT_CELL, exterior);
    assert_eq!(call(&mut e, SET_CUSTOM_MAP_MARKER, &args).1, 1.0);
    let words = |place| vec![player, bits(1.5), bits(-2.0), bits(3.0), place];
    assert_eq!(
        set.borrow().as_slice(),
        &[words(interior), words(0x0abc_0000)]
    );

    let nowhere = cell(&mut e, false, None, 0);
    e.mem.set_u32(player + PARENT_CELL, nowhere);
    assert_eq!(call(&mut e, SET_CUSTOM_MAP_MARKER, &args).1, 0.0);
    assert_eq!(set.borrow().len(), 2);
}

/// ClearCustomMapMarker: the player's marker removed, the result 1.
#[test]
fn the_marker_is_cleared() {
    let (mut e, _) = engine(true);
    let (_, cleared) = marker_stand_ins(&mut e);
    let player = player_in(&mut e, 0);
    assert_eq!(call(&mut e, CLEAR_CUSTOM_MAP_MARKER, &[]).1, 1.0);
    assert_eq!(cleared.borrow().as_slice(), &[vec![player]]);
}

/// SetYieldTimer and GetYieldTimer: the player's `fYieldTimer`; the set's result 1.
#[test]
fn the_yield_timer_is_the_players() {
    let (mut e, _) = engine(true);
    let player = player_in(&mut e, 0);
    assert_eq!(call(&mut e, SET_YIELD_TIMER, &[num(2.5)]).1, 1.0);
    assert_eq!(e.mem.f32(player + YIELD_TIMER), 2.5);
    e.mem.set_f32(player + YIELD_TIMER, 0.75);
    assert_eq!(call(&mut e, GET_YIELD_TIMER, &[]).1, 0.75);
}

/// ToggleCombatMusic: 0 turns the music off, any other number or no argument on; the result is not
/// written. IsCombatMusicEnabled: 1 or 0, echoed `IsCombatMusicEnabled >> %.f`.
#[test]
fn combat_music_is_switched_and_read() {
    let (mut e, _) = engine(true);
    let printed = console(&mut e);
    let toggle = |e: &mut Engine, args: &[Vec<u8>]| {
        let words = line(e, TOGGLE_COMBAT_MUSIC, args);
        e.mem.set_f64(RESULT, 7.5);
        let execute = e
            .mem
            .u32(nvse::table::record_of(e, TOGGLE_COMBAT_MUSIC) + 0x18);
        e.call(execute, &words);
        assert_eq!(e.mem.f64(RESULT), 7.5);
    };
    toggle(&mut e, &[int(0)]);
    assert!(combat_music::disabled(&e));
    assert_eq!(call(&mut e, IS_COMBAT_MUSIC_ENABLED, &[]).1, 0.0);
    toggle(&mut e, &[int(1)]);
    assert!(!combat_music::disabled(&e));
    assert_eq!(call(&mut e, IS_COMBAT_MUSIC_ENABLED, &[]).1, 1.0);
    toggle(&mut e, &[int(0)]);
    toggle(&mut e, &[]);
    assert!(!combat_music::disabled(&e));
    let format = b"IsCombatMusicEnabled >> %.f".to_vec();
    assert_eq!(
        printed.borrow().as_slice(),
        &[(format.clone(), 0.0), (format, 1.0)]
    );
}

/// SetMediaLocationControllerOverride: a media location controller (by its vtable) becomes the
/// override and the result is 1; another form, or none, leaves the override as it was and the
/// result 0. ClearMediaLocationControllerOverride: none; the result 1.
#[test]
fn a_media_location_controller_is_the_override() {
    let (mut e, _) = engine(true);
    let controller = form(&mut e, MEDIA_LOCATION_CONTROLLER_VTABLE, 0x4f, 0x0010_0001);
    let other = form(&mut e, 0x0101_0000, 0x4f, 0x0010_0002);
    refs(&mut e, &[controller, other]);
    assert_eq!(
        call(&mut e, SET_MEDIA_LOCATION_CONTROLLER_OVERRIDE, &[r(2)]).1,
        0.0
    );
    assert_eq!(media_location::get(&e), None);
    assert_eq!(
        call(&mut e, SET_MEDIA_LOCATION_CONTROLLER_OVERRIDE, &[r(1)]).1,
        1.0
    );
    assert_eq!(media_location::get(&e), Some(controller));
    assert_eq!(
        call(&mut e, SET_MEDIA_LOCATION_CONTROLLER_OVERRIDE, &[r(2)]).1,
        0.0
    );
    assert_eq!(media_location::get(&e), Some(controller));
    assert_eq!(
        call(&mut e, CLEAR_MEDIA_LOCATION_CONTROLLER_OVERRIDE, &[]).1,
        1.0
    );
    assert_eq!(media_location::get(&e), None);
}
