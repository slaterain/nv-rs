//! Tests of `idle_camera`'s commands, called through their records, on forms built in the test's
//! memory (their class's vtable first).

use super::*;
use crate::test_support::*;
use nvse::vars::{Container, Data, Key, Value};
use std::cell::RefCell;
use std::rc::Rc;

/// A form of `size` bytes with the class's vtable and the id.
fn new_form(e: &mut Engine, size: u32, vtable: u32, id: u32) -> u32 {
    let f = e.mem.alloc(size);
    e.mem.set_u32(f, vtable);
    e.mem.set_u32(f + FORM_ID, id);
    f
}

/// Console mode on, each print's format text and first three argument words recorded.
type Printed = Rc<RefCell<Vec<(Vec<u8>, [u32; 3])>>>;

fn console(e: &mut Engine) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let list = a[2];
        let words = [e.mem.u32(list), e.mem.u32(list + 4), e.mem.u32(list + 8)];
        p.borrow_mut().push((e.mem.cstr(a[1]), words));
        Ret::default()
    });
    printed
}

/// The elements of a result's array (`None` for no array).
fn elements(e: &Engine, result: f64) -> Option<Vec<Data>> {
    let a = nvse::vars::array(e, result as u32)?;
    let Container::Array(v) = &a.elements else {
        panic!("a packed array")
    };
    Some(v.iter().map(|el| el.data.clone()).collect())
}

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_IDLE_MARKER_TRAIT_NUMERIC, "GetIdleMarkerTraitNumeric"),
        (GET_IDLE_MARKER_ANIMATIONS, "GetIdleMarkerAnimations"),
        (SET_IDLE_MARKER_TRAIT_NUMERIC, "SetIdleMarkerTraitNumeric"),
        (SET_IDLE_MARKER_ANIMATION, "SetIdleMarkerAnimation"),
        (SET_IDLE_MARKER_ANIMATIONS, "SetIdleMarkerAnimations"),
        (GET_CAMERA_SHOT_FLAGS, "GetCameraShotFlags"),
        (SET_CAMERA_SHOT_FLAGS, "SetCameraShotFlags"),
        (GET_CAMERA_SHOT_PATH, "GetCameraShotPath"),
        (SET_CAMERA_SHOT_PATH, "SetCameraShotPath"),
        (
            GET_CAMERA_SHOT_IMAGE_SPACE_MODIFIER,
            "GetCameraShotImageSpaceModifier",
        ),
        (
            SET_CAMERA_SHOT_IMAGE_SPACE_MODIFIER,
            "SetCameraShotImageSpaceModifier",
        ),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// The idle marker's traits: 1 flags (a byte), 2 timer, 3 count (read only), echoed
/// `%d >> %.2f` in console mode; other traits and non-markers: 0, nothing written or echoed.
#[test]
fn idle_marker_traits_are_read_and_written() {
    let mut e = engine(true);
    let printed = console(&mut e);
    let marker = new_form(&mut e, 0x40, VTBL_IDLE_MARKER, 0x10);
    e.mem.set_u8(marker + 0x34, 5);
    e.mem.set_u8(marker + 0x35, 3);
    e.mem.set_f32(marker + 0x3c, 2.5);
    script_ref(&mut e, 1, marker);
    for (which, value) in [(1, 5.0), (2, 2.5), (3, 3.0), (4, 0.0)] {
        let (_, r) = call(
            &mut e,
            GET_IDLE_MARKER_TRAIT_NUMERIC,
            &[form_arg(1), int(which)],
        );
        assert_eq!(r, value, "trait {which}");
    }
    assert_eq!(printed.borrow().len(), 3);
    assert_eq!(
        printed.borrow()[1].0,
        b"GetIdleMarkerTraitNumeric %d >> %.2f"
    );
    assert_eq!(printed.borrow()[1].1[0], 2);

    let set = |e: &mut Engine, which: i32, v: f64| {
        call(
            e,
            SET_IDLE_MARKER_TRAIT_NUMERIC,
            &[form_arg(1), int(which), num(v)],
        )
        .1
    };
    assert_eq!(set(&mut e, 1, 7.9), 1.0);
    assert_eq!(e.mem.u8(marker + 0x34), 7);
    assert_eq!(set(&mut e, 2, 0.5), 1.0);
    assert_eq!(e.mem.f32(marker + 0x3c), 0.5);
    assert_eq!(set(&mut e, 3, 9.0), 0.0);
    assert_eq!(e.mem.u8(marker + 0x35), 3);

    let camera = new_form(&mut e, 0x78, VTBL_CAMERA_SHOT, 0x11);
    script_ref(&mut e, 2, camera);
    assert_eq!(
        call(
            &mut e,
            GET_IDLE_MARKER_TRAIT_NUMERIC,
            &[form_arg(2), int(1)]
        )
        .1,
        0.0
    );
    assert_eq!(printed.borrow().len(), 3);
}

/// GetIdleMarkerAnimations: a new array of the list's idle forms (by id); empty without
/// animations or for a form that is not an idle marker. SetIdleMarkerAnimation: an index below
/// the count takes the form (or none); at the count, 0.
#[test]
fn idle_marker_animations_are_listed_and_replaced() {
    let mut e = engine(true);
    let marker = new_form(&mut e, 0x40, VTBL_IDLE_MARKER, 0x10);
    let (idle1, idle2) = (
        new_form(&mut e, 0x20, 0x0102_0000, 0x0001_0a01),
        new_form(&mut e, 0x20, 0x0102_0000, 0x0001_0a02),
    );
    let list = e.mem.alloc(8);
    e.mem.set_u32(list, idle1);
    e.mem.set_u32(list + 4, idle2);
    e.mem.set_u32(marker + 0x38, list);
    e.mem.set_u8(marker + 0x35, 2);
    script_ref(&mut e, 1, marker);
    script_ref(&mut e, 2, idle2);
    let (_, r) = call(&mut e, GET_IDLE_MARKER_ANIMATIONS, &[form_arg(1)]);
    assert_eq!(
        elements(&e, r),
        Some(vec![Data::Form(0x0001_0a01), Data::Form(0x0001_0a02)])
    );

    let set = |e: &mut Engine, index: i32, args: &[Vec<u8>]| {
        let mut all = vec![form_arg(1), int(index)];
        all.extend_from_slice(args);
        call(e, SET_IDLE_MARKER_ANIMATION, &all).1
    };
    assert_eq!(set(&mut e, 0, &[form_arg(2)]), 1.0);
    assert_eq!(e.mem.u32(list), idle2);
    assert_eq!(set(&mut e, 2, &[form_arg(2)]), 0.0);
    assert_eq!(e.mem.u32(list + 8), 0);

    e.mem.set_u8(marker + 0x35, 0);
    let (_, r) = call(&mut e, GET_IDLE_MARKER_ANIMATIONS, &[form_arg(1)]);
    assert_eq!(elements(&e, r), Some(vec![]));
    let (_, r) = call(&mut e, GET_IDLE_MARKER_ANIMATIONS, &[form_arg(2)]);
    assert_eq!(elements(&e, r), Some(vec![]));
}

/// SetIdleMarkerAnimations: a list of the array's forms from the game's heap replaces the
/// marker's (the old one freed) and the count is the array's size; an element that is not a form
/// is null; a missing or empty array: 0, nothing changed.
#[test]
fn idle_marker_animations_take_an_arrays_forms() {
    let mut e = engine(true);
    let idle = new_form(&mut e, 0x20, 0x0102_0000, 0x0001_0a01);
    e.register_double(0x0048_39c0, move |_, a| {
        (if a[0] == 0x0001_0a01 { idle } else { 0 }).into_ret()
    });
    e.register_double(0x00aa_3e40, |e, a| {
        assert_eq!(a[0], engine_core::units::platform::MEMORY_MANAGER);
        e.mem.alloc(a[1]).into_ret()
    });
    let freed = Rc::new(RefCell::new(Vec::new()));
    let f = freed.clone();
    e.register_double(0x00aa_4060, move |_, a| {
        f.borrow_mut().push(a[1]);
        Ret::default()
    });
    let marker = new_form(&mut e, 0x40, VTBL_IDLE_MARKER, 0x10);
    let old = e.mem.alloc(4);
    e.mem.set_u32(marker + 0x38, old);
    e.mem.set_u8(marker + 0x35, 1);
    script_ref(&mut e, 1, marker);

    let array = nvse::vars::create_array(&mut e, nvse::vars::KEY_NUMBER, true, 0);
    let empty = nvse::vars::create_array(&mut e, nvse::vars::KEY_NUMBER, true, 0);
    for (i, v) in [Value::Form(0x0001_0a01), Value::Number(3.0)]
        .into_iter()
        .enumerate()
    {
        nvse::vars::set_element(&mut e, array, &Key::Number(i as f64), v);
    }
    let set = |e: &mut Engine, id: u32| {
        call(
            e,
            SET_IDLE_MARKER_ANIMATIONS,
            &[form_arg(1), int(id as i32)],
        )
        .1
    };
    assert_eq!(set(&mut e, empty), 0.0);
    assert_eq!(set(&mut e, 0x7777), 0.0);
    assert_eq!(
        (e.mem.u32(marker + 0x38), e.mem.u8(marker + 0x35)),
        (old, 1)
    );
    assert!(freed.borrow().is_empty());

    assert_eq!(set(&mut e, array), 1.0);
    let list = e.mem.u32(marker + 0x38);
    assert_ne!(list, old);
    assert_eq!((e.mem.u32(list), e.mem.u32(list + 4)), (idle, 0));
    assert_eq!(e.mem.u8(marker + 0x35), 2);
    assert_eq!(freed.borrow().as_slice(), &[old]);
}

/// GetCameraShotFlags / SetCameraShotFlags: the flags word at +0x44, echoed `%08X`; not a camera
/// shot: 0, nothing written.
#[test]
fn camera_shot_flags_are_read_and_written() {
    let mut e = engine(true);
    let printed = console(&mut e);
    let shot = new_form(&mut e, 0x78, VTBL_CAMERA_SHOT, 0x20);
    script_ref(&mut e, 1, shot);
    assert_eq!(
        call(&mut e, SET_CAMERA_SHOT_FLAGS, &[form_arg(1), int(0x2b)]).1,
        1.0
    );
    assert_eq!(e.mem.u32(shot + 0x44), 0x2b);
    assert_eq!(call(&mut e, GET_CAMERA_SHOT_FLAGS, &[form_arg(1)]).1, 43.0);
    assert_eq!(
        printed.borrow().as_slice(),
        &[(b"GetCameraShotFlags >> %08X".to_vec(), [0x2b, 0, 0])]
    );

    let marker = new_form(&mut e, 0x40, VTBL_IDLE_MARKER, 0x10);
    script_ref(&mut e, 2, marker);
    assert_eq!(
        call(&mut e, SET_CAMERA_SHOT_FLAGS, &[form_arg(2), int(1)]).1,
        0.0
    );
    assert_eq!(call(&mut e, GET_CAMERA_SHOT_FLAGS, &[form_arg(2)]).1, 0.0);
    assert_eq!(printed.borrow().len(), 1);
}

/// The camera shot's model (+0x18) path through `GetModel` (vtable +0x14) and `SetModel` (+0x18),
/// here stand-ins over a string at the model's +4: the string result and its echo; an empty path
/// or another form: 0, nothing set.
#[test]
fn camera_shot_path_goes_through_the_model() {
    let mut e = engine(true);
    let printed = console(&mut e);
    const GET_MODEL_STAND_IN: u32 = 0x0fff_0020;
    const SET_MODEL_STAND_IN: u32 = 0x0fff_0030;
    let shot = new_form(&mut e, 0x78, VTBL_CAMERA_SHOT, 0x20);
    let model_vtable = e.mem.alloc(0x20);
    e.mem.set_u32(model_vtable + 0x14, GET_MODEL_STAND_IN);
    e.mem.set_u32(model_vtable + 0x18, SET_MODEL_STAND_IN);
    e.mem.set_u32(shot + 0x18, model_vtable);
    e.register(GET_MODEL_STAND_IN, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register(SET_MODEL_STAND_IN, |e, a| {
        let text = e.mem.cstr(a[1]);
        let buffer = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(buffer, &text);
        e.mem.set_u32(a[0] + 4, buffer);
        Ret::default()
    });
    script_ref(&mut e, 1, shot);
    assert_eq!(
        call(
            &mut e,
            SET_CAMERA_SHOT_PATH,
            &[form_arg(1), s(b"Effects\\Shot.nif")]
        )
        .1,
        1.0
    );
    let at = e.mem.u32(shot + 0x1c);
    assert_eq!(e.mem.cstr(at), b"Effects\\Shot.nif");
    assert_eq!(
        call(&mut e, SET_CAMERA_SHOT_PATH, &[form_arg(1), s(b"")]).1,
        0.0
    );
    assert_eq!(e.mem.u32(shot + 0x1c), at);

    let (_, r) = call(&mut e, GET_CAMERA_SHOT_PATH, &[form_arg(1)]);
    assert_eq!(
        nvse::vars::string(&e, r as u32).as_deref(),
        Some(&b"Effects\\Shot.nif"[..])
    );
    assert_eq!(
        printed.borrow().as_slice(),
        &[(b"GetCameraShotPath >> %s".to_vec(), [at, 0, 0])]
    );

    let marker = new_form(&mut e, 0x40, VTBL_IDLE_MARKER, 0x10);
    script_ref(&mut e, 2, marker);
    assert_eq!(
        call(&mut e, SET_CAMERA_SHOT_PATH, &[form_arg(2), s(b"x.nif")]).1,
        0.0
    );
}

/// The camera shot's image space modifier (+0x34): the form id as the result and its editor id
/// echoed (`None` without one); set to an image space modifier or to none (the optional form
/// left out); another kind of form: 0, nothing set.
#[test]
fn camera_shot_image_space_modifier_is_set_and_read() {
    let mut e = engine(true);
    let printed = console(&mut e);
    let name = 0x0300_8000;
    e.mem.write(name, b"FlashIMOD\0");
    let page = VTBL_IMAGE_SPACE_MODIFIER & !0xfff;
    if !e.mem.is_mapped(page) {
        e.map(page, 0x1000);
    }
    e.mem
        .set_u32(VTBL_IMAGE_SPACE_MODIFIER + 0x130, 0x0fff_0040);
    e.register(0x0fff_0040, |_, _| 0x0300_8000u32.into_ret());
    let imod = new_form(&mut e, 0x40, VTBL_IMAGE_SPACE_MODIFIER, 0x0001_3c00);
    let shot = new_form(&mut e, 0x78, VTBL_CAMERA_SHOT, 0x20);
    script_ref(&mut e, 1, shot);
    script_ref(&mut e, 2, imod);

    let other = new_form(&mut e, 0x40, VTBL_IDLE_MARKER, 0x10);
    script_ref(&mut e, 3, other);
    assert_eq!(
        call(
            &mut e,
            SET_CAMERA_SHOT_IMAGE_SPACE_MODIFIER,
            &[form_arg(1), form_arg(3)]
        )
        .1,
        0.0
    );
    assert_eq!(e.mem.u32(shot + 0x34), 0);

    assert_eq!(
        call(
            &mut e,
            SET_CAMERA_SHOT_IMAGE_SPACE_MODIFIER,
            &[form_arg(1), form_arg(2)]
        )
        .1,
        1.0
    );
    assert_eq!(e.mem.u32(shot + 0x34), imod);
    let (_, r) = call(&mut e, GET_CAMERA_SHOT_IMAGE_SPACE_MODIFIER, &[form_arg(1)]);
    assert_eq!(r.to_bits() as u32, 0x0001_3c00);
    assert_eq!(printed.borrow()[0].1[0], name);

    assert_eq!(
        call(&mut e, SET_CAMERA_SHOT_IMAGE_SPACE_MODIFIER, &[form_arg(1)]).1,
        1.0
    );
    assert_eq!(e.mem.u32(shot + 0x34), 0);
    let (_, r) = call(&mut e, GET_CAMERA_SHOT_IMAGE_SPACE_MODIFIER, &[form_arg(1)]);
    assert_eq!(r.to_bits() as u32, 0);
    let none = printed.borrow()[1].1[0];
    assert_eq!(e.mem.cstr(none), b"None");
}
