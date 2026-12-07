//! Tests of `fn_gameplay::compass`'s commands, called through their records, over a player, a
//! compass list and actors built in the test, with `GetPos`, `GetZRotation`, `GetActorValueI` and
//! the game functions the commands call stood in.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{int, line, RESULT};
use nvse::vars::{Container, Data};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// The stand-ins of the vtable slots: `GetPos` (the reference's +0x30), `GetZRotation` (the
/// float at the reference's +0x2C) and `GetActorValueI` (the actor's +0xB0 for invisibility,
/// +0xB4 for chameleon, each read logged).
const POS_FN: u32 = 0x0f30_0000;
const ROTATION_FN: u32 = 0x0f30_0010;
const ACTOR_VALUE_FN: u32 = 0x0f30_0020;

/// The actor value reads the stand-in logged: its `this` and the code.
type Reads = Rc<RefCell<Vec<(u32, u32)>>>;

/// The player and what the test's actors share.
struct World {
    player: u32,
    cell: u32,
    vtable: u32,
    av_vtable: u32,
    reads: Reads,
}

/// An engine with the player (at the origin, rotation 0) in an interior cell, `fSneakMaxDistance`
/// 100 and `fSneakExteriorDistanceMult` 2, and the slot stand-ins.
fn world() -> (Engine, World) {
    let (mut e, _) = engine(true);
    for page in [0x011d_e000u32, 0x011c_d000] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    e.register(POS_FN, |_, a| (a[0] + 0x30).into_ret());
    e.register(ROTATION_FN, |e, a| {
        assert_eq!(a[1], 0);
        Ret {
            st0: f64::from(e.mem.f32(a[0] + 0x2c)),
            ..Ret::default()
        }
    });
    let reads: Reads = Rc::default();
    let log = reads.clone();
    e.register_double(ACTOR_VALUE_FN, move |e, a| {
        log.borrow_mut().push((a[0], a[1]));
        assert!(a[1] == AV_INVISIBILITY || a[1] == AV_CHAMELEON);
        e.mem
            .u32(a[0] - AV_OWNER + 0xb0 + (a[1] - AV_INVISIBILITY) * 4)
            .into_ret()
    });
    let vtable = e.mem.alloc(0x400);
    e.mem.set_u32(vtable + GET_POS_SLOT, POS_FN);
    e.mem.set_u32(vtable + GET_Z_ROTATION_SLOT, ROTATION_FN);
    let av_vtable = e.mem.alloc(0x10);
    e.mem
        .set_u32(av_vtable + GET_ACTOR_VALUE_I_SLOT, ACTOR_VALUE_FN);
    let player = e.mem.alloc(0xe00);
    e.mem.set_u32(player, vtable);
    e.mem.set_u32(PLAYER, player);
    let cell = e.mem.alloc(0x40);
    e.mem.set_u8(cell + CELL_FLAGS, 1);
    e.mem.set_u32(player + PARENT_CELL, cell);
    e.mem.set_f32(SNEAK_MAX_DISTANCE + 4, 100.0);
    e.mem.set_f32(SNEAK_EXTERIOR_DISTANCE_MULT + 4, 2.0);
    let world = World {
        player,
        cell,
        vtable,
        av_vtable,
        reads,
    };
    (e, world)
}

/// An actor with id `id` at `pos`, its invisibility and chameleon `unseen`.
fn actor(e: &mut Engine, w: &World, id: u32, pos: [f32; 2], unseen: [u32; 2]) -> u32 {
    let actor = form(e, w.vtable, 0x3b, id);
    e.mem.set_f32(actor + 0x30, pos[0]);
    e.mem.set_f32(actor + 0x34, pos[1]);
    e.mem.set_u32(actor + AV_OWNER, w.av_vtable);
    e.mem.set_u32(actor + 0xb0, unseen[0]);
    e.mem.set_u32(actor + 0xb4, unseen[1]);
    actor
}

/// The player's compass: each actor with its hostile flag (an actor of 0: a null entry).
fn compass(e: &mut Engine, w: &World, targets: &[(u32, bool)]) {
    let entries: Vec<u32> = targets
        .iter()
        .map(|&(actor, hostile)| {
            if actor == 0 {
                return 0;
            }
            let entry = e.mem.alloc(8);
            e.mem.set_u32(entry, actor);
            e.mem.set_u8(entry + TARGET_IS_HOSTILE, u8::from(hostile));
            entry
        })
        .collect();
    let head = list(e, &entries);
    e.mem.set_u32(w.player + COMPASS_TARGETS, head);
}

/// Calls `opcode` on `this` with `args` over a result of 9; the result.
fn run(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> f64 {
    let mut words = line(e, opcode, args);
    words[2] = this;
    e.mem.set_f64(RESULT, 9.0);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// A form id over the low word of -1.0.
fn low_word(id: u32) -> u64 {
    (0xbff0_0000u64 << 32) | u64::from(id)
}

/// The elements of the array a result names.
fn items(e: &Engine, id: f64) -> Vec<Data> {
    let array = nvse::vars::array(e, id as u32).expect("an array");
    match &array.elements {
        Container::Array(v) => v.iter().map(|x| x.data.clone()).collect(),
        _ => panic!("a packed array"),
    }
}

/// Each opcode is its slot's command.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (
            GET_NEAREST_COMPASS_HOSTILE_DIRECTION,
            "GetNearestCompassHostileDirection",
        ),
        (GET_NEAREST_COMPASS_HOSTILE, "GetNearestCompassHostile"),
        (IS_HOSTILES_NEARBY, "IsHostilesNearby"),
        (GET_COMPASS_HOSTILES, "GetCompassHostiles"),
        (SEND_TRESPASS_ALARM_ALT, "SendTrespassAlarmAlt"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// `IsHostileCompassTarget`: an actor on the compass marked hostile, past a non-hostile entry
/// and a null one; not one marked otherwise or absent, nor anyone on an empty list (its head
/// node without an item) or with no list.
#[test]
fn a_hostile_compass_target_is_marked_hostile_on_the_compass() {
    let (mut e, w) = world();
    let hostile = actor(&mut e, &w, 0x0010_0001, [0.0; 2], [0; 2]);
    let calm = actor(&mut e, &w, 0x0010_0002, [0.0; 2], [0; 2]);
    let absent = actor(&mut e, &w, 0x0010_0003, [0.0; 2], [0; 2]);
    compass(&mut e, &w, &[(calm, false), (0, false), (hostile, true)]);
    assert!(hostile_compass_target(&mut e, hostile));
    assert!(!hostile_compass_target(&mut e, calm));
    assert!(!hostile_compass_target(&mut e, absent));
    compass(&mut e, &w, &[]);
    assert!(!hostile_compass_target(&mut e, hostile));
    e.mem.set_u32(w.player + COMPASS_TARGETS, 0);
    assert!(!hostile_compass_target(&mut e, hostile));
}

/// The d_atan approximation, `GetVectorAngle2D`'s axes and `GetAngleBetweenPoints`'s fold, bit
/// for bit with 5.28's double arithmetic.
#[test]
fn the_angles_are_johnnyguitars() {
    assert_eq!(d_atan(1.0).to_bits(), 0x3fe9_21fb_75d5_5089);
    assert_eq!(d_atan(-3.0).to_bits(), 0xbff3_fc17_64ba_7702);
    assert_eq!(d_atan(0.1).to_bits(), 0x3fb9_83e2_c91f_3fcf);
    assert_eq!(vector_angle_2d([0.0, 0.0, 5.0]), PI_X3_D2);
    assert_eq!(vector_angle_2d([1.0, 0.0, 0.0]), FRAC_PI_2);
    assert_eq!(vector_angle_2d([0.0, -1.0, 0.0]), PI);
    let left = angle_between_points([-50.0, 0.0, 0.0], [0.0; 3], 0.0);
    let right = angle_between_points([50.0, 0.0, 0.0], [0.0; 3], 0.0);
    assert_eq!(left, right);
}

/// GetCompassHostiles: an array of the hostiles in the compass's order; with the first int, the
/// unseen (invisibility, else chameleon, above 0: a negative value is not) left out, each value
/// read as 5.28 reads it; the result the array's id.
#[test]
fn the_compass_hostiles_are_listed() {
    let (mut e, w) = world();
    let seen = actor(&mut e, &w, 0x0010_0001, [0.0; 2], [u32::MAX, 0]);
    let calm = actor(&mut e, &w, 0x0010_0002, [0.0; 2], [0; 2]);
    let chameleon = actor(&mut e, &w, 0x0010_0003, [0.0; 2], [0, 1]);
    let invisible = actor(&mut e, &w, 0x0010_0004, [0.0; 2], [1, 0]);
    compass(
        &mut e,
        &w,
        &[
            (seen, true),
            (calm, false),
            (chameleon, true),
            (invisible, true),
        ],
    );
    let all = [0x0010_0001, 0x0010_0003, 0x0010_0004]
        .map(Data::Form)
        .to_vec();
    let result = run(&mut e, GET_COMPASS_HOSTILES, 0, &[]);
    assert_eq!(items(&e, result), all);
    assert!(w.reads.borrow().is_empty());
    let result = run(&mut e, GET_COMPASS_HOSTILES, 0, &[int(1)]);
    assert_eq!(items(&e, result), vec![Data::Form(0x0010_0001)]);
    let owner = |actor: u32| actor + AV_OWNER;
    assert_eq!(
        w.reads.borrow().as_slice(),
        &[
            (owner(seen), AV_INVISIBILITY),
            (owner(seen), AV_CHAMELEON),
            (owner(chameleon), AV_INVISIBILITY),
            (owner(chameleon), AV_CHAMELEON),
            (owner(invisible), AV_INVISIBILITY),
        ]
    );
}

/// GetCompassHostiles with the second int: the player's `HasImprovedDetection` entry point on a
/// float from 0; above 0 the unseen are listed (no value read), else they are left out; the entry
/// point is not run without the second int.
#[test]
fn improved_detection_lists_the_unseen() {
    let (mut e, w) = world();
    let seen = actor(&mut e, &w, 0x0010_0001, [0.0; 2], [0; 2]);
    let invisible = actor(&mut e, &w, 0x0010_0002, [0.0; 2], [1, 0]);
    compass(&mut e, &w, &[(seen, true), (invisible, true)]);
    let perk = Rc::new(Cell::new(1.0f32));
    let calls = Rc::new(RefCell::new(Vec::new()));
    let (value, log) = (perk.clone(), calls.clone());
    e.register_double(APPLY_PERK_MODIFIERS, move |e, a| {
        assert_eq!(e.mem.f32(a[2]), 0.0);
        log.borrow_mut().push((a[0], a[1]));
        if value.get() != 0.0 {
            e.mem.set_f32(a[2], value.get());
        }
        Ret::default()
    });
    let both = vec![Data::Form(0x0010_0001), Data::Form(0x0010_0002)];
    let result = run(&mut e, GET_COMPASS_HOSTILES, 0, &[int(1), int(1)]);
    assert_eq!(items(&e, result), both);
    assert!(w.reads.borrow().is_empty());
    assert_eq!(calls.borrow().as_slice(), &[(0x45, w.player)]);
    perk.set(0.0);
    let result = run(&mut e, GET_COMPASS_HOSTILES, 0, &[int(1), int(1)]);
    assert_eq!(items(&e, result), vec![Data::Form(0x0010_0001)]);
    perk.set(-1.0);
    let result = run(&mut e, GET_COMPASS_HOSTILES, 0, &[int(1), int(1)]);
    assert_eq!(items(&e, result), vec![Data::Form(0x0010_0001)]);
    assert_eq!(calls.borrow().len(), 3);
    run(&mut e, GET_COMPASS_HOSTILES, 0, &[int(1), int(0)]);
    assert_eq!(calls.borrow().len(), 3);
}

/// GetNearestCompassHostile in an interior (within 100): the nearest hostile's id over the low
/// word of -1 (a calm nearer actor and one past the range passed over, the first of two at the
/// same distance kept), the unseen one skipped with the int; no hostile in range: -1.
#[test]
fn the_nearest_compass_hostile_is_found() {
    let (mut e, w) = world();
    let calm = actor(&mut e, &w, 0x0010_0001, [1.0, 0.0], [0; 2]);
    let far = actor(&mut e, &w, 0x0010_0002, [0.0, 101.0], [0; 2]);
    let near = actor(&mut e, &w, 0x0010_0003, [30.0, 40.0], [0; 2]);
    let tie = actor(&mut e, &w, 0x0010_0004, [-30.0, -40.0], [0; 2]);
    let unseen = actor(&mut e, &w, 0x0010_0005, [10.0, 0.0], [0, 1]);
    compass(
        &mut e,
        &w,
        &[
            (calm, false),
            (far, true),
            (near, true),
            (tie, true),
            (unseen, true),
        ],
    );
    let result = run(&mut e, GET_NEAREST_COMPASS_HOSTILE, 0, &[]);
    assert_eq!(result.to_bits(), low_word(0x0010_0005));
    let result = run(&mut e, GET_NEAREST_COMPASS_HOSTILE, 0, &[int(1)]);
    assert_eq!(result.to_bits(), low_word(0x0010_0003));
    compass(&mut e, &w, &[(calm, false), (far, true)]);
    assert_eq!(run(&mut e, GET_NEAREST_COMPASS_HOSTILE, 0, &[]), -1.0);
}

/// GetNearestCompassHostile outside (the cell not an interior): within 100 times 2; a
/// persistent cell stands in for no parent cell (`GetExtraData` on the player's list, type 12);
/// with neither, the result stays -1 and no hostile is looked at.
#[test]
fn the_range_follows_the_players_cell() {
    let (mut e, w) = world();
    let far = actor(&mut e, &w, 0x0010_0001, [0.0, 150.0], [0; 2]);
    compass(&mut e, &w, &[(far, true)]);
    assert_eq!(run(&mut e, GET_NEAREST_COMPASS_HOSTILE, 0, &[]), -1.0);
    e.mem.set_u8(w.cell + CELL_FLAGS, 0);
    let result = run(&mut e, GET_NEAREST_COMPASS_HOSTILE, 0, &[]);
    assert_eq!(result.to_bits(), low_word(0x0010_0001));
    e.mem.set_u32(w.player + PARENT_CELL, 0);
    let extra = e.mem.alloc(0x10);
    e.mem.set_u32(extra + PERSISTENT_CELL, w.cell);
    let answer = Rc::new(Cell::new(extra));
    let calls = Rc::new(RefCell::new(Vec::new()));
    let (given, log) = (answer.clone(), calls.clone());
    e.register_double(GET_EXTRA_DATA, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        given.get().into_ret()
    });
    let result = run(&mut e, GET_NEAREST_COMPASS_HOSTILE, 0, &[]);
    assert_eq!(result.to_bits(), low_word(0x0010_0001));
    assert_eq!(calls.borrow()[0], vec![w.player + REFR_EXTRA, 12]);
    answer.set(0);
    e.mem.set_u32(far + 0xb0, 1);
    for opcode in [
        GET_NEAREST_COMPASS_HOSTILE,
        GET_NEAREST_COMPASS_HOSTILE_DIRECTION,
    ] {
        assert_eq!(run(&mut e, opcode, 0, &[int(1)]), -1.0);
    }
    assert!(w.reads.borrow().is_empty());
}

/// GetNearestCompassHostileDirection: the eighth of the compass the nearest hostile is in (0
/// ahead, 1 front right, 2 right, ...), the player's heading taken off; 5.28 folds the left side
/// over the right (left gives 2, back left 3); a NaN heading truncates to the integer indefinite
/// (-6); no hostile in range: -1.
#[test]
fn the_nearest_hostiles_direction_is_an_eighth() {
    let (mut e, w) = world();
    for (pos, eighth) in [
        ([0.0, 50.0], 0.0),
        ([50.0, 50.0], 1.0),
        ([50.0, 0.0], 2.0),
        ([50.0, -50.0], 3.0),
        ([0.0, -50.0], 4.0),
        ([-50.0, -50.0], 3.0),
        ([-50.0, 0.0], 2.0),
        ([-50.0, 50.0], 7.0),
    ] {
        let hostile = actor(&mut e, &w, 0x0010_0001, pos, [0; 2]);
        compass(&mut e, &w, &[(hostile, true)]);
        let result = run(&mut e, GET_NEAREST_COMPASS_HOSTILE_DIRECTION, 0, &[]);
        assert_eq!(result, eighth, "{pos:?}");
    }
    e.mem.set_f32(w.player + 0x2c, std::f32::consts::FRAC_PI_2);
    assert_eq!(
        run(&mut e, GET_NEAREST_COMPASS_HOSTILE_DIRECTION, 0, &[]),
        5.0
    );
    let right = actor(&mut e, &w, 0x0010_0002, [50.0, 0.0], [0; 2]);
    compass(&mut e, &w, &[(right, true)]);
    assert_eq!(
        run(&mut e, GET_NEAREST_COMPASS_HOSTILE_DIRECTION, 0, &[]),
        0.0
    );
    e.mem.set_f32(w.player + 0x2c, f32::NAN);
    assert_eq!(
        run(&mut e, GET_NEAREST_COMPASS_HOSTILE_DIRECTION, 0, &[]),
        -6.0
    );
    let far = actor(&mut e, &w, 0x0010_0003, [0.0, 100.0], [0; 2]);
    compass(&mut e, &w, &[(far, true)]);
    assert_eq!(
        run(&mut e, GET_NEAREST_COMPASS_HOSTILE_DIRECTION, 0, &[]),
        -1.0
    );
}

/// IsHostilesNearby: `009764A0` on the process lists with the player's cell's interior flag, its
/// low byte the result; no parent cell: 0 without a call.
#[test]
fn hostiles_nearby_asks_the_process_lists() {
    let (mut e, w) = world();
    let answer = Rc::new(Cell::new(1u32));
    let calls = Rc::new(RefCell::new(Vec::new()));
    let (given, log) = (answer.clone(), calls.clone());
    e.register_double(HOSTILES_NEARBY, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        given.get().into_ret()
    });
    assert_eq!(run(&mut e, IS_HOSTILES_NEARBY, 0, &[]), 1.0);
    e.mem.set_u8(w.cell + CELL_FLAGS, 0);
    answer.set(0x100);
    assert_eq!(run(&mut e, IS_HOSTILES_NEARBY, 0, &[]), 0.0);
    assert_eq!(
        calls.borrow().as_slice(),
        &[vec![0x011e_0e80, 1], vec![0x011e_0e80, 0]]
    );
    e.mem.set_u32(w.player + PARENT_CELL, 0);
    assert_eq!(run(&mut e, IS_HOSTILES_NEARBY, 0, &[]), 0.0);
    assert_eq!(calls.borrow().len(), 2);
}

/// SendTrespassAlarmAlt: with an owner of the reference, the player's `TrespassAlarm` on the
/// reference, the owner and -1, and 1; without one, nothing and 0.
#[test]
fn a_trespass_alarm_needs_an_owner() {
    let (mut e, w) = world();
    let other = class(&mut e, true, false);
    let door = form(&mut e, other, 0x3a, 0x0010_0001);
    let owner = Rc::new(Cell::new(0x0bad_0000u32));
    let asked = Rc::new(RefCell::new(Vec::new()));
    let (given, log) = (owner.clone(), asked.clone());
    e.register_double(GET_OWNER, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        given.get().into_ret()
    });
    let alarms = Rc::new(RefCell::new(Vec::new()));
    let log = alarms.clone();
    e.register_double(TRESPASS_ALARM, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    assert_eq!(run(&mut e, SEND_TRESPASS_ALARM_ALT, door, &[]), 1.0);
    assert_eq!(
        alarms.borrow().as_slice(),
        &[vec![w.player, door, 0x0bad_0000, 0xffff_ffff]]
    );
    owner.set(0);
    assert_eq!(run(&mut e, SEND_TRESPASS_ALARM_ALT, door, &[]), 0.0);
    assert_eq!(alarms.borrow().len(), 1);
    assert_eq!(asked.borrow().as_slice(), &[vec![door], vec![door]]);
}
