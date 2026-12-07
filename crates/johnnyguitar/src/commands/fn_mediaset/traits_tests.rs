//! Tests of `fn_mediaset::traits`' commands, called through their records, on media sets built in
//! the test's memory (`MediaSet`'s vtable first, the form id at +0xC, then the layout the module
//! gives).

use super::super::test_console::capture;
use super::*;
use crate::commands::fn_form::sounds_music::VTBL_EXPLOSION;
use crate::test_support::*;
use nvse::commands::double_words;

/// A form of `size` bytes with the vtable and form id, script reference `index` set to it.
fn new_ref(e: &mut Engine, index: u16, size: u32, vtable: u32, id: u32) -> u32 {
    let form = e.mem.alloc(size);
    e.mem.set_u32(form, vtable);
    e.mem.set_u32(form + 0xc, id);
    script_ref(e, index, form);
    form
}

/// The numeric traits' ids and offsets; the type (0) and the flags (13) are unsigned integers,
/// the others floats.
const NUMERIC: [(i32, u32); 18] = [
    (0, 0x44),
    (1, 0x50),
    (2, 0x60),
    (3, 0x70),
    (4, 0x80),
    (5, 0x90),
    (6, 0xa0),
    (7, 0x54),
    (8, 0x64),
    (9, 0x74),
    (10, 0x84),
    (11, 0x94),
    (12, 0xa4),
    (13, 0xa8),
    (14, 0xac),
    (15, 0xb0),
    (16, 0xb4),
    (17, 0xb8),
];

/// Each opcode is its `fn_mediaset` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_MEDIA_SET_TRAIT_NUMERIC, "GetMediaSetTraitNumeric"),
        (SET_MEDIA_SET_TRAIT_NUMERIC, "SetMediaSetTraitNumeric"),
        (GET_MEDIA_SET_TRAIT_STRING, "GetMediaSetTraitString"),
        (SET_MEDIA_SET_TRAIT_STRING, "SetMediaSetTraitString"),
        (GET_MEDIA_SET_TRAIT_SOUND, "GetMediaSetTraitSound"),
        (SET_MEDIA_SET_TRAIT_SOUND, "SetMediaSetTraitSound"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_mediaset"));
    }
}

/// SetMediaSetTraitNumeric and GetMediaSetTraitNumeric: each of the 18 traits is written at its
/// offset (the type and flags truncated to an unsigned integer) with the result 1, and read back;
/// the get is echoed `GetMediaSetTraitNumeric %d >> %.2f`.
#[test]
fn numeric_traits_are_set_and_read() {
    let mut e = engine(true);
    let printed = capture(&mut e, true);
    let set = new_ref(&mut e, 1, 0xc4, VTBL_MEDIA_SET, 0x100);
    for (which, offset) in NUMERIC {
        let value = f64::from(which) + 2.75;
        let (_, r) = call(
            &mut e,
            SET_MEDIA_SET_TRAIT_NUMERIC,
            &[form_arg(1), int(which), num(value)],
        );
        assert_eq!(r, 1.0, "trait {which}");
        let expected = if which == 0 || which == 13 {
            assert_eq!(e.mem.u32(set + offset), which as u32 + 2, "trait {which}");
            f64::from(which + 2)
        } else {
            assert_eq!(f64::from(e.mem.f32(set + offset)), value, "trait {which}");
            value
        };
        let (_, r) = call(
            &mut e,
            GET_MEDIA_SET_TRAIT_NUMERIC,
            &[form_arg(1), int(which)],
        );
        assert_eq!(r, expected, "trait {which}");
        let [low, high] = double_words(expected);
        assert_eq!(
            printed.borrow().last().unwrap(),
            &(
                "GetMediaSetTraitNumeric %d >> %.2f".to_string(),
                vec![which as u32, low, high]
            )
        );
    }
}

/// The numeric traits' refusals: another trait is set to nothing with the result 0 and read as 0
/// (and echoed); a form that is not a media set is not touched, answers 0 and is not echoed.
#[test]
fn numeric_traits_refuse_other_ids_and_forms() {
    let mut e = engine(true);
    let printed = capture(&mut e, true);
    let set = new_ref(&mut e, 1, 0xc4, VTBL_MEDIA_SET, 0x100);
    let other = new_ref(&mut e, 2, 0xc4, VTBL_SOUND, 0x200);
    for which in [-1, 18] {
        let args = [form_arg(1), int(which), num(5.0)];
        assert_eq!(call(&mut e, SET_MEDIA_SET_TRAIT_NUMERIC, &args).1, 0.0);
        let args = [form_arg(1), int(which)];
        assert_eq!(call(&mut e, GET_MEDIA_SET_TRAIT_NUMERIC, &args).1, 0.0);
    }
    assert_eq!(printed.borrow().len(), 2);
    for (_, offset) in NUMERIC {
        assert_eq!(e.mem.u32(set + offset), 0);
    }
    let args = [form_arg(2), int(1), num(5.0)];
    assert_eq!(call(&mut e, SET_MEDIA_SET_TRAIT_NUMERIC, &args).1, 0.0);
    assert_eq!(e.mem.u32(other + 0x50), 0);
    let args = [form_arg(2), int(1)];
    assert_eq!(call(&mut e, GET_MEDIA_SET_TRAIT_NUMERIC, &args).1, 0.0);
    assert_eq!(printed.borrow().len(), 2, "no echo");
}

/// SetMediaSetTraitSound and GetMediaSetTraitSound: 0 and 1 are the sounds at +0xBC and +0xC0.
/// A form that is not a sound, another trait or a non-media-set set nothing (result 0); an unset
/// sound or another trait reads 0.
#[test]
fn sound_traits_are_set_and_read() {
    let mut e = engine(true);
    let set = new_ref(&mut e, 1, 0xc4, VTBL_MEDIA_SET, 0x100);
    let sound = new_ref(&mut e, 2, 0x40, VTBL_SOUND, 0x0123_4567);
    let other = new_ref(&mut e, 3, 0xc4, VTBL_EXPLOSION, 0x200);

    call(&mut e, GET_MEDIA_SET_TRAIT_SOUND, &[form_arg(1), int(0)]);
    assert_eq!(e.mem.u32(RESULT), 0, "unset");
    for (which, offset) in [(0, 0xbc), (1, 0xc0)] {
        let args = [form_arg(1), int(which), form_arg(2)];
        assert_eq!(call(&mut e, SET_MEDIA_SET_TRAIT_SOUND, &args).1, 1.0);
        assert_eq!(e.mem.u32(set + offset), sound);
        call(
            &mut e,
            GET_MEDIA_SET_TRAIT_SOUND,
            &[form_arg(1), int(which)],
        );
        assert_eq!(e.mem.u32(RESULT), 0x0123_4567);
    }
    let args = [form_arg(1), int(0), form_arg(3)];
    assert_eq!(call(&mut e, SET_MEDIA_SET_TRAIT_SOUND, &args).1, 0.0);
    assert_eq!(e.mem.u32(set + 0xbc), sound);
    for which in [-1, 2] {
        let args = [form_arg(1), int(which), form_arg(2)];
        assert_eq!(call(&mut e, SET_MEDIA_SET_TRAIT_SOUND, &args).1, 0.0);
        call(
            &mut e,
            GET_MEDIA_SET_TRAIT_SOUND,
            &[form_arg(1), int(which)],
        );
        assert_eq!(e.mem.u32(RESULT), 0);
    }
    let args = [form_arg(3), int(0), form_arg(2)];
    assert_eq!(call(&mut e, SET_MEDIA_SET_TRAIT_SOUND, &args).1, 0.0);
    assert_eq!(e.mem.u32(other + 0xbc), 0);
}

/// SetMediaSetTraitString and GetMediaSetTraitString: tracks 0 to 5 have their paths at +0x48,
/// 0x10 apart, set through the game's `BSStringT::Set` (a stand-in that keeps the text); get
/// answers it as the string result, echoed; a path without text reads "". Another track or a
/// non-media-set: set answers 0 and calls nothing, get assigns nothing and does not echo.
#[test]
fn string_traits_are_set_and_read() {
    let mut e = engine(true);
    let printed = capture(&mut e, true);
    e.register(STRING_SET, |e, a| {
        let text = e.mem.cstr(a[1]);
        let buffer = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(buffer, &text);
        e.mem.set_u32(a[0], buffer);
        e.mem.set_u16(a[0] + 4, text.len() as u16);
        Ret::default()
    });
    let set = new_ref(&mut e, 1, 0xc4, VTBL_MEDIA_SET, 0x100);
    new_ref(&mut e, 2, 0xc4, VTBL_SOUND, 0x200);

    let (_, r) = call(&mut e, GET_MEDIA_SET_TRAIT_STRING, &[form_arg(1), int(0)]);
    assert_eq!(nvse::vars::string(&e, r as u32), Some(Vec::new()));
    assert_eq!(
        printed.borrow().last().unwrap().0,
        "GetMediaSetTraitString %d >> %s"
    );
    for which in 0..6 {
        let path = format!("Data\\Music\\track{which}.mp3").into_bytes();
        let args = [form_arg(1), int(which), s(&path)];
        assert_eq!(call(&mut e, SET_MEDIA_SET_TRAIT_STRING, &args).1, 1.0);
        let text = e.mem.u32(set + 0x48 + 0x10 * which as u32);
        assert_eq!(e.mem.cstr(text), path);
        let args = [form_arg(1), int(which)];
        let (_, r) = call(&mut e, GET_MEDIA_SET_TRAIT_STRING, &args);
        assert_eq!(nvse::vars::string(&e, r as u32), Some(path));
        assert_eq!(printed.borrow().last().unwrap().1, vec![which as u32, text]);
    }
    let echoes = printed.borrow().len();
    for (reference, which) in [(1, -1), (1, 6), (2, 0)] {
        let args = [form_arg(reference), int(which), s(b"x.mp3")];
        assert_eq!(call(&mut e, SET_MEDIA_SET_TRAIT_STRING, &args).1, 0.0);
        let args = [form_arg(reference), int(which)];
        assert_eq!(call(&mut e, GET_MEDIA_SET_TRAIT_STRING, &args).1, 0.0);
    }
    assert_eq!(printed.borrow().len(), echoes, "no echo");
}
