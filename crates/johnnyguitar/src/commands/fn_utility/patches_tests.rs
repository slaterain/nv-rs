//! Tests of `patches`' commands, called through their records: what each sets in its system, the
//! result and the console echo. Expectations from 5.28's `fn_utility.cpp`, `ExtraUISounds.cpp`,
//! `JohnnyPatches.cpp` and `CameraOverride.cpp`.

use super::*;
use crate::systems::test_forms::{class, engine, form, r, refs};
use crate::test_support::{int, line, num, RESULT};
use std::cell::RefCell;
use std::rc::Rc;

type Prints = Rc<RefCell<Vec<(Vec<u8>, f64)>>>;

/// An argument the reader refuses: a global by script reference 0 (none), so the read fails.
fn unreadable() -> Vec<u8> {
    vec![b'G', 0, 0]
}

/// The console there in console mode `console`, each print's format and double kept.
fn console(e: &mut Engine, console: bool) -> Prints {
    e.register_double(0x005e_23f0, move |_, _| u32::from(console).into_ret());
    let manager = e.mem.alloc(0x10);
    e.register_double(0x0071_b160, move |_, _| manager.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        p.borrow_mut().push((e.mem.cstr(a[1]), e.mem.f64(a[2])));
        Ret::default()
    });
    printed
}

/// Calls the command with `preset` in the result: the result after it.
fn run(e: &mut Engine, opcode: u32, args: &[Vec<u8>], preset: f64) -> f64 {
    let words = line(e, opcode, args);
    e.mem.set_f64(RESULT, preset);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// The opcodes of the commands built here are their 5.28 slots'.
#[test]
fn the_opcodes_are_the_slots() {
    for (opcode, name) in [
        (SET_UI_UPDATE_SOUND, "SetUIUpdateSound"),
        (SET_VIEWMODEL_CLIP_DISTANCE, "SetViewmodelClipDistance"),
        (GET_VIEWMODEL_CLIP_DISTANCE, "GetViewmodelClipDistance"),
        (SET_CAMERA_TRANSLATE, "SetCameraTranslate"),
        (SET_CAMERA_ROTATE, "SetCameraRotate"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// SetUIUpdateSound gives each kind from 1 to 4 its sound and answers 1; another kind, a form
/// that is not a sound and a failed read answer 0 and set nothing.
#[test]
fn a_sound_is_set_for_each_kind_from_1_to_4() {
    let (mut e, _) = engine(true);
    let other = class(&mut e, false, false);
    let sound = form(&mut e, TES_SOUND_VTABLE, 0x0d, 0x0001_0001);
    let not_sound = form(&mut e, other, 0x0d, 0x0001_0002);
    refs(&mut e, &[sound, not_sound]);
    for kind in 1..=4 {
        assert_eq!(
            run(&mut e, SET_UI_UPDATE_SOUND, &[r(1), int(kind)], 9.0),
            1.0
        );
        assert_eq!(ui_sounds::get(&e, kind as u32), sound, "{kind}");
    }
    let (mut e, _) = engine(true);
    refs(&mut e, &[sound, not_sound]);
    for args in [
        vec![r(1), int(0)],
        vec![r(1), int(5)],
        vec![r(2), int(1)],
        vec![unreadable(), int(1)],
    ] {
        assert_eq!(run(&mut e, SET_UI_UPDATE_SOUND, &args, 9.0), 0.0);
    }
    for kind in 1..=4 {
        assert_eq!(ui_sounds::get(&e, kind), 0, "{kind}");
    }
}

/// SetViewmodelClipDistance sets the distance and answers 1 (a failed read leaves the result and
/// the distance); GetViewmodelClipDistance reads it, 0 until set, echoed
/// `GetViewmodelClipDistance >> %.3f` in console mode.
#[test]
fn the_viewmodel_clip_distance_is_set_read_and_echoed() {
    let (mut e, _) = engine(true);
    let printed = console(&mut e, true);
    assert_eq!(run(&mut e, GET_VIEWMODEL_CLIP_DISTANCE, &[], 9.0), 0.0);
    assert_eq!(
        run(&mut e, SET_VIEWMODEL_CLIP_DISTANCE, &[num(2.5)], 9.0),
        1.0
    );
    assert_eq!(viewmodel::get(&e), 2.5);
    assert_eq!(
        run(&mut e, SET_VIEWMODEL_CLIP_DISTANCE, &[unreadable()], 9.0),
        9.0
    );
    assert_eq!(viewmodel::get(&e), 2.5);
    assert_eq!(run(&mut e, GET_VIEWMODEL_CLIP_DISTANCE, &[], 9.0), 2.5);
    let format = b"GetViewmodelClipDistance >> %.3f".to_vec();
    assert_eq!(
        printed.borrow().as_slice(),
        &[(format.clone(), 0.0), (format, 2.5)]
    );
}

/// Without console mode GetViewmodelClipDistance prints nothing.
#[test]
fn the_viewmodel_clip_distance_is_not_echoed_outside_the_console() {
    let (mut e, _) = engine(true);
    let printed = console(&mut e, false);
    run(&mut e, SET_VIEWMODEL_CLIP_DISTANCE, &[num(1.0)], 0.0);
    assert_eq!(run(&mut e, GET_VIEWMODEL_CLIP_DISTANCE, &[], 9.0), 1.0);
    assert!(printed.borrow().is_empty());
}

/// SetCameraTranslate turns the override on at the point for an enable above 0, off (the point
/// kept) for 0 or less; a failed read changes nothing; the result is never touched.
#[test]
fn the_camera_translation_is_overridden() {
    let (mut e, _) = engine(true);
    let on = [int(1), num(1.0), num(2.0), num(-3.0)];
    assert_eq!(run(&mut e, SET_CAMERA_TRANSLATE, &on, 9.0), 9.0);
    let c = camera_override::get(&e);
    assert!(c.translate);
    assert_eq!(c.point, [1.0, 2.0, -3.0]);
    let off = [int(-1), num(7.0), num(7.0), num(7.0)];
    assert_eq!(run(&mut e, SET_CAMERA_TRANSLATE, &off, 9.0), 9.0);
    let c = camera_override::get(&e);
    assert!(!c.translate);
    assert_eq!(c.point, [1.0, 2.0, -3.0]);
    let bad = [unreadable(), num(7.0), num(7.0), num(7.0)];
    run(
        &mut e,
        SET_CAMERA_TRANSLATE,
        &[int(1), num(4.0), num(5.0), num(6.0)],
        0.0,
    );
    run(&mut e, SET_CAMERA_TRANSLATE, &bad, 0.0);
    assert_eq!(camera_override::get(&e).point, [4.0, 5.0, 6.0]);
}

/// SetCameraRotate sets the override, the mode and the turn (degrees about Z here); the
/// reference, when given, becomes the one to keep the camera on; a failed read changes nothing;
/// the result is never touched.
#[test]
fn the_camera_rotation_is_overridden() {
    let (mut e, _) = engine(true);
    let reference_class = class(&mut e, true, false);
    let reference = form(&mut e, reference_class, 0x3a, 0x0001_2345);
    refs(&mut e, &[reference]);
    assert_eq!(
        run(&mut e, SET_CAMERA_ROTATE, &[int(1), int(3), num(90.0)], 9.0),
        9.0
    );
    let c = camera_override::get(&e);
    assert!(c.rotate);
    assert_eq!(c.axis, camera_override::AXIS_Z);
    assert_eq!(c.track, 0);
    let expected = (90.0f64 * 0.017_453_292_52) as f32;
    assert_eq!(c.rotation[0], expected.cos());
    assert_eq!(c.rotation[1], expected.sin());
    assert_eq!(c.rotation[3], -expected.sin());
    run(
        &mut e,
        SET_CAMERA_ROTATE,
        &[int(0), int(-2), num(0.0), r(1)],
        0.0,
    );
    let c = camera_override::get(&e);
    assert!(!c.rotate);
    assert_eq!(c.axis, camera_override::TRACK_TARGET);
    assert_eq!(c.track, 0x0001_2345);
    run(
        &mut e,
        SET_CAMERA_ROTATE,
        &[unreadable(), int(0), num(0.0)],
        0.0,
    );
    assert_eq!(camera_override::get(&e), c);
}
