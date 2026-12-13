//! Tests of `model_updates`' commands, called through their records on references, lands and world
//! spaces built in the test's memory, with the game functions they call stood in by functions that
//! log their calls; the queued work run as the main loop runs it. Expectations from 5.28's
//! `fn_form.cpp` (`Cmd_Update3DAlt_Execute`, `RequestModelUpdate`, `RefreshReferenceModel`,
//! `Cmd_RemapLand_Execute`) and `LandRemapping.cpp`.

use super::*;
use crate::systems::land_remapping::LandData;
use crate::systems::task_queue::{execute_tasks, pending};
use crate::systems::test_forms::*;
use crate::test_support::{int, line, RESULT};
use std::cell::RefCell;
use std::rc::Rc;

/// What the call's result holds when a command writes none.
const UNTOUCHED: f64 = 7.5;

/// Where the stand-ins are: the `Update3D` command's execute, a root node's `IsFadeNode` (this),
/// a process's `Set3DUpdateFlag` and `Update3DModel`.
const UPDATE_3D_STAND_IN: u32 = 0x0fff_0100;
const FADE_NODE_THIS: u32 = 0x0f10_0300;
const SET_FLAG_STAND_IN: u32 = 0x0f10_0310;
const UPDATE_MODEL_STAND_IN: u32 = 0x0f10_0320;
/// The words at the `IOManager` and the world's shadow scene node pointers.
const IO: u32 = 0x0f40_0000;
const SSN: u32 = 0x0f40_0010;
/// Every flag, and a reference's scale.
const ALL: u32 = 0x7f;
const SCALE: f32 = 1.5;

/// A call to `opcode` as the reference `this` (0: none), the result as the harness left it
/// ([`UNTOUCHED`]).
fn call_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> (u32, f64) {
    let mut words = line(e, opcode, args);
    words[2] = this;
    e.mem.set_f64(RESULT, UNTOUCHED);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    (ok, e.mem.f64(RESULT))
}

/// An engine with JohnnyGuitar installed, the game's answer to "queue 3D work?" `queue`, and the
/// functions a refresh calls stood in, each call logged (the `Update3D` command's with its
/// reference only).
fn setup(queue: bool) -> (Engine, Calls) {
    let (mut e, _) = engine(true);
    for page in [0x011f_9000u32, 0x0120_2000] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    e.mem.set_u32(0x0120_2d98, IO);
    e.mem.set_u32(0x011f_91c8, SSN);
    let answer = u32::from(queue);
    e.register_double(0x008c_7aa0, move |_, _| answer.into_ret());
    e.register(FADE_NODE_THIS, |_, a| a[0].into_ret());
    let record = nvse::table::record_of(&e, 0x152d);
    e.mem.set_u32(record + 0x18, UPDATE_3D_STAND_IN);
    let calls = Calls::default();
    for at in [
        UPDATE_3D_STAND_IN,
        IO_LOAD_QUEUED_PRIORITY,
        TURN_FADE_NODE_ON,
        REFR_SET_SCALE,
        UPDATE_OBJECT_LIGHTING,
        REFR_UPDATE_3D_POSITION,
        SET_FLAG_STAND_IN,
        UPDATE_MODEL_STAND_IN,
    ] {
        let log = calls.clone();
        e.register_double(at, move |_, a| {
            let words = if at == UPDATE_3D_STAND_IN {
                vec![a[2]]
            } else {
                a.to_vec()
            };
            log.borrow_mut().push((at, words));
            Ret::default()
        });
    }
    (e, calls)
}

/// The references' form id.
const REF_ID: u32 = 0x0010_0001;

/// A reference of id [`REF_ID`], the form the game finds by that id (an actor when `actor`, a
/// creature when `creature`), with a 3D root that is a fade node, its scale [`SCALE`], and
/// `process` as its process; the reference and its root.
fn reference(e: &mut Engine, actor: bool, creature: bool, process: u32) -> (u32, u32) {
    let vtable = class(e, true, actor);
    e.mem
        .set_u32(vtable + 0x21c, if creature { TRUE_FN } else { FALSE_FN });
    let refr = form(e, vtable, 0x3b, REF_ID);
    forms_by_id(e, &[(REF_ID, refr)]);
    let root_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(root_vtable + 0x10, FADE_NODE_THIS);
    let root = e.mem.alloc(0x40);
    e.mem.set_u32(root, root_vtable);
    let state = e.mem.alloc(0x20);
    e.mem.set_u32(state + 0x14, root);
    e.mem.set_u32(refr + 0x64, state);
    e.mem.set_f32(refr + 0x3c, SCALE);
    e.mem.set_u32(refr + 0x68, process);
    (refr, root)
}

/// A process whose vtable's `Set3DUpdateFlag` (+0x468) and `Update3DModel` (+0x464) are the
/// stand-ins.
fn process(e: &mut Engine) -> u32 {
    let vtable = e.mem.alloc(0x500);
    e.mem.set_u32(vtable + 0x464, UPDATE_MODEL_STAND_IN);
    e.mem.set_u32(vtable + 0x468, SET_FLAG_STAND_IN);
    let process = e.mem.alloc(0x40);
    e.mem.set_u32(process, vtable);
    process
}

/// The refresh of `refr` (root `root`) by `flags`, as the stand-ins log it.
fn refresh(refr: u32, root: u32, flags: u32) -> Vec<(u32, Vec<u32>)> {
    let mut calls = Vec::new();
    if flags & UPDATE_MODEL != 0 {
        calls.push((UPDATE_3D_STAND_IN, vec![refr]));
        calls.push((IO_LOAD_QUEUED_PRIORITY, vec![IO]));
        calls.push((TURN_FADE_NODE_ON, vec![root]));
    }
    if flags & UPDATE_SCALE != 0 {
        calls.push((REFR_SET_SCALE, vec![refr, SCALE.to_bits()]));
    }
    if flags & UPDATE_LIGHTS != 0 {
        calls.push((UPDATE_OBJECT_LIGHTING, vec![SSN, root, 0]));
    }
    if flags & UPDATE_POS != 0 {
        calls.push((REFR_UPDATE_3D_POSITION, vec![refr]));
    }
    calls
}

/// The console on, each line printed kept.
fn console(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u8>>>> {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        p.borrow_mut().push(e.mem.cstr(a[1]));
        Ret::default()
    });
    printed
}

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [(UPDATE_3D_ALT, "Update3DAlt"), (REMAP_LAND, "RemapLand")] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// Update3DAlt on a reference that is no actor, 3D work not queued: every flag's refresh at once
/// (the model through `Update3D` with the queued loads taken and the fade node turned on, the
/// scale set to its own, the lights, the position); the result 1.
#[test]
fn update_3d_alt_refreshes_a_reference_at_once() {
    let (mut e, calls) = setup(false);
    let (refr, root) = reference(&mut e, false, false, 0);
    assert_eq!(
        call_on(&mut e, UPDATE_3D_ALT, refr, &[int(ALL as i32)]),
        (1, 1.0)
    );
    assert_eq!(*calls.borrow(), refresh(refr, root, ALL));
    assert_eq!(pending(&e), 0);
    calls.borrow_mut().clear();
    assert_eq!(call_on(&mut e, UPDATE_3D_ALT, refr, &[int(0x30)]), (1, 1.0));
    assert_eq!(*calls.borrow(), refresh(refr, root, 0x30));
}

/// Queued: nothing at once, the result 1; the main loop's next frame refreshes the reference its
/// id names then, still there.
#[test]
fn update_3d_alt_queued_refreshes_the_reference_still_there_at_the_main_loop() {
    let (mut e, calls) = setup(true);
    let (refr, root) = reference(&mut e, false, false, 0);
    assert_eq!(call_on(&mut e, UPDATE_3D_ALT, refr, &[int(0x51)]), (1, 1.0));
    assert!(calls.borrow().is_empty());
    assert_eq!(pending(&e), 1);
    crate::systems::on_message(&mut e, nvse::plugins::msg::MAIN_GAME_LOOP);
    assert_eq!(*calls.borrow(), refresh(refr, root, 0x51));
    assert_eq!(pending(&e), 0);
}

/// Queued, then the reference gone before the main loop (no form of its id), or its id now a form
/// that is no reference: the task runs and touches nothing.
#[test]
fn update_3d_alt_queued_skips_a_reference_gone_before_the_main_loop() {
    let (mut e, calls) = setup(true);
    let (refr, _) = reference(&mut e, false, false, 0);
    let vtable = class(&mut e, false, false);
    let other = form(&mut e, vtable, 0x2a, REF_ID);
    for now in [vec![], vec![(REF_ID, other)]] {
        assert_eq!(
            call_on(&mut e, UPDATE_3D_ALT, refr, &[int(ALL as i32)]),
            (1, 1.0)
        );
        forms_by_id(&mut e, &now);
        execute_tasks(&mut e);
        assert_eq!(pending(&e), 0);
        assert!(calls.borrow().is_empty(), "{now:?}");
    }
}

/// An actor that is no creature: its process's update flags set (their byte) and its model
/// updated through the process at once (only the flags when queued); the lights and position
/// refreshed as for any reference, at once or queued. A creature: refreshed as any reference.
#[test]
fn update_3d_alt_updates_an_actor_through_its_process() {
    for queue in [false, true] {
        let (mut e, calls) = setup(queue);
        let p = process(&mut e);
        let (actor, root) = reference(&mut e, true, false, p);
        let flags = 0x161;
        assert_eq!(
            call_on(&mut e, UPDATE_3D_ALT, actor, &[int(flags)]),
            (1, 1.0)
        );
        let mut expected = vec![(SET_FLAG_STAND_IN, vec![p, 0x61])];
        if !queue {
            expected.push((UPDATE_MODEL_STAND_IN, vec![p, actor]));
            expected.extend(refresh(actor, root, 0x60));
        }
        assert_eq!(*calls.borrow(), expected, "queued: {queue}");
        execute_tasks(&mut e);
        if queue {
            expected.extend(refresh(actor, root, 0x60));
        }
        assert_eq!(*calls.borrow(), expected, "queued: {queue}");
        // Flags with neither the lights nor the position: the process alone.
        calls.borrow_mut().clear();
        assert_eq!(call_on(&mut e, UPDATE_3D_ALT, actor, &[int(0x2)]), (1, 1.0));
        assert_eq!(pending(&e), 0);
        assert_eq!(calls.borrow()[0], (SET_FLAG_STAND_IN, vec![p, 2]));
    }
    let (mut e, calls) = setup(false);
    let p = process(&mut e);
    let (creature, root) = reference(&mut e, true, true, p);
    assert_eq!(
        call_on(&mut e, UPDATE_3D_ALT, creature, &[int(ALL as i32)]),
        (1, 1.0)
    );
    assert_eq!(*calls.borrow(), refresh(creature, root, ALL));
}

/// Nothing done: no flags, no 3D, a reference still loading, no calling reference (the result
/// 0); an actor without a process (the result 1).
#[test]
fn update_3d_alt_does_nothing_without_flags_3d_or_a_process() {
    let (mut e, calls) = setup(false);
    let (refr, _) = reference(&mut e, false, false, 0);
    assert_eq!(call_on(&mut e, UPDATE_3D_ALT, refr, &[int(0)]), (1, 0.0));
    assert_eq!(call_on(&mut e, UPDATE_3D_ALT, 0, &[int(1)]), (1, 0.0));
    e.mem.set_u32(refr + 8, 1 << 21);
    assert_eq!(call_on(&mut e, UPDATE_3D_ALT, refr, &[int(1)]), (1, 0.0));
    e.mem.set_u32(refr + 8, 0);
    let state = e.mem.u32(refr + 0x64);
    e.mem.set_u32(state + 0x14, 0);
    assert_eq!(call_on(&mut e, UPDATE_3D_ALT, refr, &[int(1)]), (1, 0.0));
    e.mem.set_u32(refr + 0x64, 0);
    assert_eq!(call_on(&mut e, UPDATE_3D_ALT, refr, &[int(1)]), (1, 0.0));
    let (actor, _) = reference(&mut e, true, false, 0);
    assert_eq!(
        call_on(&mut e, UPDATE_3D_ALT, actor, &[int(ALL as i32)]),
        (1, 1.0)
    );
    assert!(calls.borrow().is_empty());
    assert_eq!(pending(&e), 0);
}

// ---- RemapLand ----

const LAND_ID: u32 = 0x0001_2345;
const WORLD_ID: u32 = 0x0000_003c;

/// A world space (type 0x41) whose bounds are `cells` cells each way from 0 (4096 units a cell).
fn world(e: &mut Engine, cells: f32) -> u32 {
    let vtable = class(e, false, false);
    let w = form(e, vtable, 0x41, WORLD_ID);
    let at = cells * 4096.0;
    e.mem.set_f32(w + 0xa0, -at);
    e.mem.set_f32(w + 0xa4, -at);
    e.mem.set_f32(w + 0xa8, at);
    e.mem.set_f32(w + 0xac, at);
    w
}

/// An engine with JohnnyGuitar installed, a land's reload stood in, a loaded land of [`LAND_ID`]
/// in a cell, and a world space 10 cells each way as the script's first reference; the land, its
/// node, its cell and the world space.
fn land_setup() -> (Engine, Calls, [u32; 4]) {
    let (mut e, _) = engine(true);
    let calls = land_game(&mut e);
    let cell = e.mem.alloc(0x40);
    let (land, node) = new_land(&mut e, LAND_ID, cell, true);
    let w = world(&mut e, 10.0);
    refs(&mut e, &[w]);
    forms_by_id(&mut e, &[(LAND_ID, land), (WORLD_ID, w)]);
    (e, calls, [land, node, cell, w])
}

/// A loaded land remapped to a cell within the world space's bounds: the remap kept, the result
/// 1, and the land reloaded at the main loop's next frame (the queued task finds it by id).
#[test]
fn remap_land_remaps_and_reloads_a_loaded_land() {
    let (mut e, calls, [land, node, cell, _]) = land_setup();
    let args = [int(LAND_ID as i32), r(1), int(10), int(-10)];
    assert_eq!(call_on(&mut e, REMAP_LAND, 0, &args), (1, 1.0));
    assert_eq!(
        land_remapping::get(&e, LAND_ID),
        Some(LandData::new(WORLD_ID, 10, -10))
    );
    assert!(calls.borrow().is_empty());
    assert_eq!(pending(&e), 1);
    execute_tasks(&mut e);
    assert_eq!(*calls.borrow(), reload_calls(&e, land, node, cell));
}

/// No world space: the land's remap taken away (the coordinates not looked at), the loaded land
/// reloaded at its own place; the result 1.
#[test]
fn remap_land_without_a_world_space_takes_the_remap_away() {
    let (mut e, calls, [land, node, cell, _]) = land_setup();
    let args = [int(LAND_ID as i32), r(1), int(1), int(1)];
    assert_eq!(call_on(&mut e, REMAP_LAND, 0, &args), (1, 1.0));
    execute_tasks(&mut e);
    calls.borrow_mut().clear();
    assert_eq!(
        call_on(&mut e, REMAP_LAND, 0, &[int(LAND_ID as i32)]),
        (1, 1.0)
    );
    assert_eq!(land_remapping::get(&e, LAND_ID), None);
    execute_tasks(&mut e);
    assert_eq!(*calls.borrow(), reload_calls(&e, land, node, cell));
}

/// Coordinates outside the world space's bounds (or left out, `INT32_MAX`): a console line,
/// nothing remapped or queued, the result 0.
#[test]
fn remap_land_refuses_a_cell_outside_the_world_space() {
    let (mut e, _, _) = land_setup();
    let printed = console(&mut e);
    for (x, y) in [(11, 0), (0, -11), (-11, 0), (0, 11)] {
        let args = [int(LAND_ID as i32), r(1), int(x), int(y)];
        assert_eq!(call_on(&mut e, REMAP_LAND, 0, &args), (1, 0.0), "{x} {y}");
    }
    let args = [int(LAND_ID as i32), r(1)];
    assert_eq!(call_on(&mut e, REMAP_LAND, 0, &args), (1, 0.0));
    assert_eq!(land_remapping::get(&e, LAND_ID), None);
    assert_eq!(pending(&e), 0);
    let line = b"RemapLand >> You must provide valid cell coordinates".to_vec();
    assert_eq!(*printed.borrow(), vec![line; 5]);
}

/// A form of that id that is no land: a console line, nothing remapped, the result 0. No form of
/// that id: remapped (for when the land loads), nothing queued, the result 1.
#[test]
fn remap_land_takes_a_land_id_or_none() {
    let (mut e, _, [_, _, _, w]) = land_setup();
    let printed = console(&mut e);
    let vtable = class(&mut e, false, false);
    let other = form(&mut e, vtable, 0x2a, 0x0000_0777);
    forms_by_id(&mut e, &[(0x0000_0777, other), (WORLD_ID, w)]);
    let args = [int(0x777), r(1), int(1), int(2)];
    assert_eq!(call_on(&mut e, REMAP_LAND, 0, &args), (1, 0.0));
    assert_eq!(land_remapping::get(&e, 0x777), None);
    assert_eq!(
        *printed.borrow(),
        vec![b"RemapLand >> Found form is not to a TESObjectLAND!".to_vec()]
    );
    let args = [int(LAND_ID as i32), r(1), int(1), int(2)];
    assert_eq!(call_on(&mut e, REMAP_LAND, 0, &args), (1, 1.0));
    assert_eq!(
        land_remapping::get(&e, LAND_ID),
        Some(LandData::new(WORLD_ID, 1, 2))
    );
    assert_eq!(pending(&e), 0);
}

/// A land that is not loaded is remapped without a reload; coordinates past 16 bits (a world space
/// that large) are kept as their low 16 bits.
#[test]
fn remap_land_keeps_16_bit_coordinates_and_skips_an_unloaded_land() {
    let (mut e, _, [land, _, _, _]) = land_setup();
    e.mem.set_u32(land + 0x1c, 0);
    let big = world(&mut e, 200_000.0);
    refs(&mut e, &[big]);
    let args = [int(LAND_ID as i32), r(1), int(40_000), int(-40_000)];
    assert_eq!(call_on(&mut e, REMAP_LAND, 0, &args), (1, 1.0));
    let d = land_remapping::get(&e, LAND_ID).unwrap();
    assert_eq!((d.x(), d.y()), (40_000u32 as i16, -40_000i32 as i16));
    assert_eq!(pending(&e), 0);
}
