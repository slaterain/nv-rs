//! Tests of `fn_mediaset::audio_markers`' commands, called through their records, on references,
//! extra data and controllers built in the test's memory; the extra data lookup, the form lookup
//! and the editor id getter are stand-ins.

use super::super::test_console::{capture, Printed};
use super::*;
use crate::test_support::*;
use nvse::commands::double_words;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const NAME_FN: u32 = 0x0f20_0000;
const CONTROLLER_ID: u32 = 0x0100_0abc;
const MARKER_ID: u32 = 0x0100_0def;

struct World {
    marker: u32,
    plain: u32,
    data: u32,
    controller: u32,
    name: u32,
    /// The extra data, by list address and type.
    extras: Rc<RefCell<HashMap<(u32, u32), u32>>>,
}

/// A marker reference (with an `ExtraAudioMarker`), a plain reference, a controller (script
/// reference 1), each form's editor id the same text.
fn world(e: &mut Engine) -> World {
    let name = e.mem.alloc(0x10);
    e.mem.write(name, b"SomeName");
    e.register_double(NAME_FN, move |_, _| name.into_ret());
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + 0x130, NAME_FN);
    let reference = |e: &mut Engine, id: u32| {
        let form = e.mem.alloc(0x100);
        e.mem.set_u32(form, vtable);
        e.mem.set_u32(form + 0xc, id);
        form
    };
    let marker = reference(e, MARKER_ID);
    let plain = reference(e, MARKER_ID + 1);
    if !e.mem.is_mapped(VTBL_MEDIA_LOCATION_CONTROLLER) {
        e.map(VTBL_MEDIA_LOCATION_CONTROLLER & !0xfff, 0x1000);
    }
    e.mem
        .set_u32(VTBL_MEDIA_LOCATION_CONTROLLER + 0x130, NAME_FN);
    let controller = e.mem.alloc(0xb8);
    e.mem.set_u32(controller, VTBL_MEDIA_LOCATION_CONTROLLER);
    e.mem.set_u32(controller + 0xc, CONTROLLER_ID);
    script_ref(e, 1, controller);
    e.register_double(FORM_BY_ID, move |_, a| {
        if a[0] == CONTROLLER_ID {
            controller.into_ret()
        } else {
            0u32.into_ret()
        }
    });

    let extras: Rc<RefCell<HashMap<(u32, u32), u32>>> = Rc::default();
    let kept = extras.clone();
    e.register_double(EXTRA_GET_BY_TYPE, move |_, a| {
        kept.borrow()
            .get(&(a[0], a[1]))
            .copied()
            .unwrap_or(0)
            .into_ret()
    });
    let data = e.mem.alloc(0x34);
    e.mem.set_u32(data + 0x24, CONTROLLER_ID);
    let extra = e.mem.alloc(0x10);
    e.mem.set_u32(extra + 0xc, data);
    extras.borrow_mut().insert((marker + 0x44, 0x90), extra);
    World {
        marker,
        plain,
        data,
        controller,
        name,
        extras,
    }
}

/// Calls `opcode` on the reference: the result.
fn call_on(e: &mut Engine, this: u32, opcode: u32, args: &[Vec<u8>]) -> f64 {
    let mut words = line(e, opcode, args);
    words[2] = this;
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// The condition's answer for the reference: the result's form id.
fn eval(e: &mut Engine, this: u32, opcode: u32) -> u32 {
    e.mem.set_f64(RESULT, 9.0);
    let eval = nvse::table::eval_address(opcode);
    assert_eq!(e.call(eval, &[this, 0, 0, RESULT]).eax & 0xff, 1);
    e.mem.u32(RESULT)
}

fn last(printed: &Printed) -> (String, Vec<u32>) {
    printed.borrow().last().cloned().unwrap()
}

/// Each opcode is its `fn_mediaset` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (AUDIO_MARKER_GET_CONTROLLER, "AudioMarkerGetController"),
        (AUDIO_MARKER_SET_CONTROLLER, "AudioMarkerSetController"),
        (AUDIO_MARKER_GET_PROPERTY, "AudioMarkerGetProperty"),
        (AUDIO_MARKER_SET_PROPERTY, "AudioMarkerSetProperty"),
        (AUDIO_MARKER_GET_CURRENT, "AudioMarkerGetCurrent"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_mediaset"));
    }
}

/// AudioMarkerGetCurrent: the reference of the player's current marker (+0x7DC), for the command
/// and the condition; 0 with no player, no marker or no reference.
#[test]
fn the_current_marker_is_the_players() {
    let mut e = engine(true);
    let w = world(&mut e);
    if !e.mem.is_mapped(PLAYER) {
        e.map(PLAYER & !0xfff, 0x1000);
    }
    let player = e.mem.alloc(0x800);
    let info = e.mem.alloc(8);
    let answers = |e: &mut Engine| {
        call_on(e, 0, AUDIO_MARKER_GET_CURRENT, &[]);
        let command = e.mem.u32(RESULT);
        assert_eq!(command, eval(e, 0, AUDIO_MARKER_GET_CURRENT));
        command
    };
    assert_eq!(answers(&mut e), 0, "no player");
    e.mem.set_u32(PLAYER, player);
    assert_eq!(answers(&mut e), 0, "no marker");
    e.mem.set_u32(player + 0x7dc, info);
    assert_eq!(answers(&mut e), 0, "no reference");
    e.mem.set_u32(info, w.marker);
    assert_eq!(answers(&mut e), MARKER_ID);
}

/// AudioMarkerGetController: the controller the marker data names, for the command and the
/// condition, echoed `AudioMarkerGetController >> 0x%lx`; a reference without a marker, or an id
/// naming no form, answers 0 and echoes `Calling reference is not an AudioMarker`; no reference:
/// 0, no echo.
#[test]
fn the_controller_is_read() {
    let mut e = engine(true);
    let w = world(&mut e);
    let printed = capture(&mut e, true);
    call_on(&mut e, w.marker, AUDIO_MARKER_GET_CONTROLLER, &[]);
    assert_eq!(e.mem.u32(RESULT), CONTROLLER_ID);
    assert_eq!(
        last(&printed),
        (
            "AudioMarkerGetController >> 0x%lx".to_string(),
            vec![CONTROLLER_ID]
        )
    );
    assert_eq!(
        eval(&mut e, w.marker, AUDIO_MARKER_GET_CONTROLLER),
        CONTROLLER_ID
    );
    assert_eq!(printed.borrow().len(), 1, "the condition echoes nothing");

    let r = call_on(&mut e, w.plain, AUDIO_MARKER_GET_CONTROLLER, &[]);
    assert_eq!(r, 0.0);
    assert_eq!(last(&printed).0, "Calling reference is not an AudioMarker");
    e.mem.set_u32(w.data + 0x24, 0x555);
    let r = call_on(&mut e, w.marker, AUDIO_MARKER_GET_CONTROLLER, &[]);
    assert_eq!(r, 0.0);
    assert_eq!(printed.borrow().len(), 3);
    let r = call_on(&mut e, 0, AUDIO_MARKER_GET_CONTROLLER, &[]);
    assert_eq!(r, 0.0);
    assert_eq!(eval(&mut e, 0, AUDIO_MARKER_GET_CONTROLLER), 0);
    assert_eq!(printed.borrow().len(), 3, "no echo");
}

/// AudioMarkerSetController: the marker data's controller id (+0x24) set and printed even off the
/// console; a form that is not a controller, or no reference, writes nothing; a reference
/// without a marker is told so only in the console.
#[test]
fn the_controller_is_set() {
    let mut e = engine(true);
    let w = world(&mut e);
    let printed = capture(&mut e, false);
    e.mem.set_u32(w.data + 0x24, 0);
    let args = [form_arg(1)];
    call_on(&mut e, 0, AUDIO_MARKER_SET_CONTROLLER, &args);
    call_on(&mut e, w.plain, AUDIO_MARKER_SET_CONTROLLER, &args);
    assert!(printed.borrow().is_empty());
    script_ref(&mut e, 2, w.plain);
    call_on(
        &mut e,
        w.marker,
        AUDIO_MARKER_SET_CONTROLLER,
        &[form_arg(2)],
    );
    assert_eq!(e.mem.u32(w.data + 0x24), 0);

    call_on(&mut e, w.marker, AUDIO_MARKER_SET_CONTROLLER, &args);
    assert_eq!(e.mem.u32(w.data + 0x24), e.mem.u32(w.controller + 0xc));
    assert_eq!(
        printed.borrow().as_slice(),
        &[(
            "AudioMarkerSetController >> 0x%lx, %s".to_string(),
            vec![CONTROLLER_ID, w.name]
        )]
    );

    let printed = capture(&mut e, true);
    call_on(&mut e, w.plain, AUDIO_MARKER_SET_CONTROLLER, &args);
    assert_eq!(last(&printed).0, "Calling reference is not an AudioMarker");
}

/// AudioMarkerSetProperty and AudioMarkerGetProperty: 0 the `ExtraRadius`'s radius, 1 and 2 the
/// layers (+0xC, +0x10), 3 the use of the controller (+0x28, any number but 0 is 1); both print
/// off the console, also for another kind, which changes nothing and reads 0.
#[test]
fn properties_are_set_and_read() {
    let mut e = engine(true);
    let w = world(&mut e);
    let printed = capture(&mut e, false);
    let set = |e: &mut Engine, kind: i32, value: f64| {
        call_on(
            e,
            w.marker,
            AUDIO_MARKER_SET_PROPERTY,
            &[int(kind), num(value)],
        );
    };
    let get =
        |e: &mut Engine, kind: i32| call_on(e, w.marker, AUDIO_MARKER_GET_PROPERTY, &[int(kind)]);

    set(&mut e, 0, 300.0);
    assert_eq!(get(&mut e, 0), 0.0, "no ExtraRadius");
    let radius = e.mem.alloc(0x10);
    w.extras
        .borrow_mut()
        .insert((w.marker + 0x44, 0x5c), radius);
    set(&mut e, 0, 300.0);
    assert_eq!(e.mem.f32(radius + 0xc), 300.0);
    assert_eq!(get(&mut e, 0), 300.0);
    set(&mut e, 1, 0.25);
    set(&mut e, 2, 0.5);
    assert_eq!(e.mem.f32(w.data + 0xc), 0.25);
    assert_eq!(e.mem.f32(w.data + 0x10), 0.5);
    assert_eq!((get(&mut e, 1), get(&mut e, 2)), (0.25, 0.5));
    set(&mut e, 3, 2.5);
    assert_eq!(e.mem.u8(w.data + 0x28), 1);
    assert_eq!(get(&mut e, 3), 1.0);
    set(&mut e, 3, 0.0);
    assert_eq!(get(&mut e, 3), 0.0);

    let [low, high] = double_words(0.5);
    get(&mut e, 2);
    assert_eq!(
        last(&printed),
        (
            "AudioMarkerGetProperty >> %s, %d, %.2f".to_string(),
            vec![w.name, 2, low, high]
        )
    );
    let before = printed.borrow().len();
    set(&mut e, 7, 0.5);
    assert_eq!(
        last(&printed),
        (
            "AudioMarkerSetProperty >> %s, %d, %.2f".to_string(),
            vec![w.name, 7, low, high]
        )
    );
    assert_eq!(get(&mut e, 7), 0.0);
    assert_eq!(printed.borrow().len(), before + 2);
    assert_eq!(e.mem.f32(w.data + 0x10), 0.5);
}

/// The property commands without a marker: nothing for no reference; for a reference without one,
/// `Calling reference is not an AudioMarker` in the console only.
#[test]
fn properties_need_a_marker() {
    let mut e = engine(true);
    let w = world(&mut e);
    let printed = capture(&mut e, false);
    for this in [0, w.plain] {
        call_on(&mut e, this, AUDIO_MARKER_SET_PROPERTY, &[int(1), num(1.0)]);
        call_on(&mut e, this, AUDIO_MARKER_GET_PROPERTY, &[int(1)]);
    }
    assert!(printed.borrow().is_empty());
    let printed = capture(&mut e, true);
    call_on(
        &mut e,
        w.plain,
        AUDIO_MARKER_SET_PROPERTY,
        &[int(1), num(1.0)],
    );
    call_on(&mut e, w.plain, AUDIO_MARKER_GET_PROPERTY, &[int(1)]);
    let not_a_marker = (
        "Calling reference is not an AudioMarker".to_string(),
        vec![],
    );
    assert_eq!(
        printed.borrow().as_slice(),
        &[not_a_marker.clone(), not_a_marker]
    );
}
