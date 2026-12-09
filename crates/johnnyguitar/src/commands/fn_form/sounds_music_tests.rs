//! Tests of `sounds_music`'s commands, called through their records, on forms built in the
//! test's memory (their class's vtable first, their type byte at +4).

use super::*;
use crate::test_support::*;
use std::cell::RefCell;
use std::rc::Rc;

/// A form argument: script reference `index` (`r`).
fn form(index: u16) -> Vec<u8> {
    let mut b = vec![b'r'];
    b.extend_from_slice(&index.to_le_bytes());
    b
}

/// A form of `size` bytes with the class's vtable, the type byte and the form id.
fn new_form(e: &mut Engine, size: u32, vtable: u32, id: u32) -> u32 {
    let f = e.mem.alloc(size);
    e.mem.set_u32(f, vtable);
    e.mem.set_u32(f + 0xc, id);
    f
}

type Printed = Rc<RefCell<Vec<(Vec<u8>, u32, u32)>>>;

/// The console's prints (the text word's string and the first argument word), with the console
/// flag on.
fn capture_console(e: &mut Engine) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let list = a[2];
        p.borrow_mut()
            .push((e.mem.cstr(a[1]), e.mem.u32(list), e.mem.u32(list + 4)));
        Ret::default()
    });
    printed
}

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_MUSIC_TYPE_PATH, "GetMusicTypePath"),
        (GET_MUSIC_TYPE_DB, "GetMusicTypeDB"),
        (SET_MUSIC_TYPE_DB, "SetMusicTypeDB"),
        (GET_CONTAINER_SOUND, "GetContainerSound"),
        (SET_CONTAINER_SOUND, "SetContainerSound"),
        (SET_EXPLOSION_SOUND, "SetExplosionSound"),
        (SET_PROJECTILE_SOUND, "SetProjectileSound"),
        (SET_MUSIC_TYPE_PATH, "SetMusicTypePath"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// SetContainerSound and GetContainerSound: kinds 0 to 2 are the open (+0x8C), close (+0x90) and
/// random looping (+0x94) sounds; set answers 1, get answers the sound's form id; another kind
/// answers 0 from both (set writes nothing); a non-container, a non-sound or a missing sound leave
/// set's result 0 and write nothing; an unset sound reads 0.
#[test]
fn container_sounds_are_set_and_read() {
    let mut e = engine(true);
    let container = new_form(&mut e, 0x9c, VTBL_CONTAINER, 0x100);
    let sound = new_form(&mut e, 0x40, VTBL_SOUND, 0x0123_4567);
    let other = new_form(&mut e, 0x40, VTBL_EXPLOSION, 0x200);
    script_ref(&mut e, 1, container);
    script_ref(&mut e, 2, sound);
    script_ref(&mut e, 3, other);

    for (kind, field) in [(0, 0x8c), (1, 0x90), (2, 0x94)] {
        let (_, r) = call(&mut e, GET_CONTAINER_SOUND, &[form(1), int(kind)]);
        assert_eq!(r, 0.0, "unset, kind {kind}");
        let (_, r) = call(&mut e, SET_CONTAINER_SOUND, &[form(1), int(kind), form(2)]);
        assert_eq!(r, 1.0, "kind {kind}");
        assert_eq!(e.mem.u32(container + field), sound, "kind {kind}");
        let (_, r) = call(&mut e, GET_CONTAINER_SOUND, &[form(1), int(kind)]);
        assert_eq!(r.to_bits() as u32, 0x0123_4567, "kind {kind}");
    }

    let before = e.mem.u32(container + 0x8c);
    let fresh = new_form(&mut e, 0x40, VTBL_SOUND, 0x300);
    script_ref(&mut e, 4, fresh);
    let (_, r) = call(&mut e, SET_CONTAINER_SOUND, &[form(1), int(3), form(4)]);
    assert_eq!(r, 0.0);
    let (_, r) = call(&mut e, SET_CONTAINER_SOUND, &[form(1), int(-1), form(4)]);
    assert_eq!(r, 0.0);
    let (_, r) = call(&mut e, GET_CONTAINER_SOUND, &[form(1), int(3)]);
    assert_eq!(r, 0.0);
    for args in [
        vec![form(2), int(0), form(4)],
        vec![form(1), int(0), form(3)],
        vec![form(1), int(0)],
    ] {
        let (_, r) = call(&mut e, SET_CONTAINER_SOUND, &args);
        assert_eq!(r, 0.0);
    }
    assert_eq!(e.mem.u32(container + 0x8c), before);
    let (_, r) = call(&mut e, GET_CONTAINER_SOUND, &[form(2), int(0)]);
    assert_eq!(r, 0.0);
}

/// SetExplosionSound: id 1 sets the first sound (+0x84), every other id up to 2 (0, negatives,
/// 2: the comparison is signed) the second (+0x94); the result 1. An id of 3 or more, a
/// non-explosion, a non-sound or a missing sound: the result 0, nothing written.
#[test]
fn explosion_sounds_follow_the_signed_comparison() {
    let mut e = engine(true);
    let explosion = new_form(&mut e, 0xa8, VTBL_EXPLOSION, 0x100);
    let sound = new_form(&mut e, 0x40, VTBL_SOUND, 0x200);
    let stat = new_form(&mut e, 0x40, VTBL_PROJECTILE, 0x300);
    script_ref(&mut e, 1, explosion);
    script_ref(&mut e, 2, sound);
    script_ref(&mut e, 3, stat);

    let (_, r) = call(&mut e, SET_EXPLOSION_SOUND, &[form(1), int(1), form(2)]);
    assert_eq!(r, 1.0);
    assert_eq!(e.mem.u32(explosion + 0x84), sound);
    assert_eq!(e.mem.u32(explosion + 0x94), 0);
    for id in [0, 2, -5] {
        e.mem.set_u32(explosion + 0x94, 0);
        let (_, r) = call(&mut e, SET_EXPLOSION_SOUND, &[form(1), int(id), form(2)]);
        assert_eq!(r, 1.0, "id {id}");
        assert_eq!(e.mem.u32(explosion + 0x94), sound, "id {id}");
    }

    e.mem.set_u32(explosion + 0x94, 0);
    e.mem.set_u32(explosion + 0x84, 0);
    for args in [
        vec![form(1), int(3), form(2)],
        vec![form(3), int(1), form(2)],
        vec![form(1), int(1), form(3)],
        vec![form(1), int(1)],
    ] {
        let (_, r) = call(&mut e, SET_EXPLOSION_SOUND, &args);
        assert_eq!(r, 0.0);
    }
    assert_eq!(e.mem.u32(explosion + 0x84), 0);
    assert_eq!(e.mem.u32(explosion + 0x94), 0);
}

/// SetProjectileSound: ids 1, 2 and 3 set the sound (+0x88), count down sound (+0x98) and disable
/// sound (+0x9C); the result 1. Id 0, a negative one or one above 3, a non-projectile, a
/// non-sound or a missing sound: the result 0, nothing written.
#[test]
fn projectile_sounds_map_the_ids() {
    let mut e = engine(true);
    let projectile = new_form(&mut e, 0xc0, VTBL_PROJECTILE, 0x100);
    let sound = new_form(&mut e, 0x40, VTBL_SOUND, 0x200);
    let explosion = new_form(&mut e, 0xa8, VTBL_EXPLOSION, 0x300);
    script_ref(&mut e, 1, projectile);
    script_ref(&mut e, 2, sound);
    script_ref(&mut e, 3, explosion);

    for (id, field) in [(1, 0x88), (2, 0x98), (3, 0x9c)] {
        let (_, r) = call(&mut e, SET_PROJECTILE_SOUND, &[form(1), int(id), form(2)]);
        assert_eq!(r, 1.0, "id {id}");
        assert_eq!(e.mem.u32(projectile + field), sound, "id {id}");
        e.mem.set_u32(projectile + field, 0);
    }
    for args in [
        vec![form(1), int(0), form(2)],
        vec![form(1), int(-1), form(2)],
        vec![form(1), int(4), form(2)],
        vec![form(3), int(1), form(2)],
        vec![form(1), int(1), form(3)],
        vec![form(1), int(1)],
    ] {
        let (_, r) = call(&mut e, SET_PROJECTILE_SOUND, &args);
        assert_eq!(r, 0.0);
    }
    for field in [0x88, 0x98, 0x9c] {
        assert_eq!(e.mem.u32(projectile + field), 0);
    }
}

/// GetMusicTypeDB and SetMusicTypeDB: the volume (+0x24) read as the result and echoed
/// `GetMusicTypeDB >> %f` (the double's two words); set writes it and answers 1. A non-music type:
/// both answer 0, no echo, nothing written.
#[test]
fn music_type_db_is_read_and_set() {
    let mut e = engine(true);
    let printed = capture_console(&mut e);
    let music = new_form(&mut e, 0x30, VTBL_MUSIC_TYPE, 0x100);
    let other = new_form(&mut e, 0x30, VTBL_SOUND, 0x200);
    script_ref(&mut e, 1, music);
    script_ref(&mut e, 2, other);

    let (_, r) = call(&mut e, SET_MUSIC_TYPE_DB, &[form(1), num(-6.5)]);
    assert_eq!(r, 1.0);
    assert_eq!(e.mem.f32(music + 0x24), -6.5);
    let (_, r) = call(&mut e, GET_MUSIC_TYPE_DB, &[form(1)]);
    assert_eq!(r, -6.5);
    {
        let printed = printed.borrow();
        assert_eq!(printed.len(), 1);
        let (text, lo, hi) = &printed[0];
        assert_eq!(text, b"GetMusicTypeDB >> %f");
        assert_eq!(
            f64::from_bits(u64::from(*lo) | (u64::from(*hi) << 32)),
            -6.5
        );
    }

    let (_, r) = call(&mut e, SET_MUSIC_TYPE_DB, &[form(2), num(3.0)]);
    assert_eq!(r, 0.0);
    let (_, r) = call(&mut e, GET_MUSIC_TYPE_DB, &[form(2)]);
    assert_eq!(r, 0.0);
    assert_eq!(printed.borrow().len(), 1, "no echo");
    assert_eq!(e.mem.f32(other + 0x24), 0.0);
}

/// SetMusicTypePath and GetMusicTypePath: the path goes through the game's `BSStringT::Set`
/// (`004037F0`, here a stand-in that keeps the text in the string at +0x1C); get answers it as the
/// string result and echoes `GetMusicTypePath >> %s`; a path without text reads "". A
/// non-music type: set answers 0 and calls nothing, get assigns nothing and does not echo.
#[test]
fn music_type_path_is_set_and_read() {
    let mut e = engine(true);
    let printed = capture_console(&mut e);
    const SET_LOG: u32 = 0x0300_3000;
    e.register(STRING_SET, |e, a| {
        let text = e.mem.cstr(a[1]);
        let buffer = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(buffer, &text);
        e.mem.set_u32(a[0], buffer);
        e.mem.set_u16(a[0] + 4, text.len() as u16);
        e.mem.set_u32(SET_LOG, a[0]);
        e.mem.set_u32(SET_LOG + 4, a[2]);
        Ret::default()
    });
    let music = new_form(&mut e, 0x30, VTBL_MUSIC_TYPE, 0x100);
    let other = new_form(&mut e, 0x30, VTBL_SOUND, 0x200);
    script_ref(&mut e, 1, music);
    script_ref(&mut e, 2, other);

    let (_, r) = call(&mut e, GET_MUSIC_TYPE_PATH, &[form(1)]);
    let id = r as u32;
    assert_eq!(nvse::vars::string(&e, id), Some(Vec::new()), "no text");
    assert_eq!(
        printed.borrow().last().unwrap().0,
        b"GetMusicTypePath >> %s"
    );

    let (_, r) = call(
        &mut e,
        SET_MUSIC_TYPE_PATH,
        &[form(1), s(b"Data\\Music\\Special\\ghost.mp3")],
    );
    assert_eq!(r, 1.0);
    assert_eq!(
        (e.mem.u32(SET_LOG), e.mem.u32(SET_LOG + 4)),
        (music + 0x1c, 0)
    );
    let (_, r) = call(&mut e, GET_MUSIC_TYPE_PATH, &[form(1)]);
    assert_eq!(
        nvse::vars::string(&e, r as u32),
        Some(b"Data\\Music\\Special\\ghost.mp3".to_vec())
    );
    assert_eq!(printed.borrow().len(), 2);

    let (_, r) = call(&mut e, SET_MUSIC_TYPE_PATH, &[form(2), s(b"x.mp3")]);
    assert_eq!(r, 0.0);
    assert_eq!(e.mem.u32(SET_LOG), music + 0x1c, "nothing was set");
    let (_, r) = call(&mut e, GET_MUSIC_TYPE_PATH, &[form(2)]);
    assert_eq!(r, 0.0);
    assert_eq!(printed.borrow().len(), 2, "no echo");
}
