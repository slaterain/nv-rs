//! Tests of `fn_file::sounds`' commands, called through their records, over the audio manager's
//! maps and the stand-ins of `fn_gameplay::sounds`' tests, with the media player, the audio's
//! handle by path and `BSSoundHandle::Play` stood in too (each call logged).

use super::*;
use crate::commands::fn_gameplay::sounds::tests::{
    fields, fresh, game_sound, node, reference, run, set_map, sounds_engine, taken, Log, AUDIO,
    MADE,
};
use crate::commands::fn_gameplay::sounds::{HANDLE_FADE_OUT_AND_RELEASE, HANDLE_STOP};
use crate::systems::test_forms::refs;
use crate::test_support::{int, num, s};
use std::cell::RefCell;
use std::rc::Rc;

/// The paths the media player and the audio were given, in order.
type Paths = Rc<RefCell<Vec<Vec<u8>>>>;

/// The sounds' engine with the media player's open and close, the audio's
/// `GetSoundHandleByFilePath` (its handle as the fields it held, the path left out and kept in
/// the paths; it fills the handle with [`MADE`]) and `Play` stood in.
fn file_sounds_engine() -> (Engine, Log, Paths) {
    let (mut e, log) = sounds_engine();
    let paths = Paths::default();
    let (l, p) = (log.clone(), paths.clone());
    e.register_double(MEDIA_OPEN, move |e, w| {
        p.borrow_mut().push(e.mem.cstr(w[1]));
        let mut words = w[..7].to_vec();
        words[1] = 0;
        l.borrow_mut().push((MEDIA_OPEN, words));
        Ret::default()
    });
    let l = log.clone();
    e.register_double(MEDIA_CLOSE, move |_, _| {
        l.borrow_mut().push((MEDIA_CLOSE, Vec::new()));
        Ret::default()
    });
    let (l, p) = (log.clone(), paths.clone());
    e.register_double(GET_SOUND_HANDLE_BY_FILE_PATH, move |e, w| {
        p.borrow_mut().push(e.mem.cstr(w[2]));
        let mut words = vec![w[0]];
        words.extend(fields(e, w[1]));
        words.extend_from_slice(&w[3..5]);
        l.borrow_mut().push((GET_SOUND_HANDLE_BY_FILE_PATH, words));
        e.mem.set_u32(w[1], MADE[0]);
        e.mem.set_u8(w[1] + 4, MADE[1] as u8);
        e.mem.set_u32(w[1] + 8, MADE[2]);
        w[1].into_ret()
    });
    let l = log.clone();
    e.register_double(HANDLE_PLAY, move |e, w| {
        let mut words = fields(e, w[0]);
        words.push(w[1]);
        l.borrow_mut().push((HANDLE_PLAY, words));
        1u32.into_ret()
    });
    (e, log, paths)
}

/// The words of a call on the handle [`MADE`] with `rest` after its fields.
fn on_made(rest: &[u32]) -> Vec<u32> {
    let mut words = MADE.to_vec();
    words.extend_from_slice(rest);
    words
}

/// `GetSoundHandleByFilePath`'s logged words for `flags`: the audio, a fresh handle, the flags,
/// no sound form.
fn by_path(flags: u32) -> (u32, Vec<u32>) {
    let mut words = vec![AUDIO];
    words.extend(fresh(u32::MAX));
    words.extend([flags, 0]);
    (GET_SOUND_HANDLE_BY_FILE_PATH, words)
}

/// `calls` inside the manager's critical section.
fn in_lock(calls: &[(u32, Vec<u32>)]) -> Vec<(u32, Vec<u32>)> {
    crate::commands::fn_gameplay::sounds::tests::locked(calls)
}

/// Each opcode is its `fn_file` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (PLAY_SOUND_FILE, "PlaySoundFile"),
        (STOP_SOUND_FILE, "StopSoundFile"),
        (PLAY_SOUND_FROM_PATH, "PlaySoundFromPath"),
        (PLAY_SOUND_3D_FROM_PATH, "PlaySound3DFromPath"),
        (STOP_SOUND_FROM_PATH, "StopSoundFromPath"),
        (STOP_SOUND_3D_FROM_PATH, "StopSound3DFromPath"),
        (IS_SOUND_PLAYING_FROM_PATH, "IsSoundPlayingFromPath"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_file"));
    }
}

/// PlaySoundFile: the media player opens the path (type 6, or 8 for any non-zero third integer;
/// a fade of 1000; looping, then forced; zeros after), the result 1. StopSoundFile closes it,
/// the result 1. No path, or one that could leave the game's folder: 0, nothing opened.
#[test]
fn the_media_player_plays_and_stops_files() {
    let (mut e, log, paths) = file_sounds_engine();
    let path = b"Data\\Music\\Special\\MainTitle.mp3";
    assert_eq!(run(&mut e, PLAY_SOUND_FILE, 0, &[s(path)]), 1.0);
    assert_eq!(
        run(
            &mut e,
            PLAY_SOUND_FILE,
            0,
            &[s(path), int(1), int(2), int(-1)]
        ),
        1.0
    );
    assert_eq!(
        taken(&log),
        [
            (MEDIA_OPEN, vec![6, 0, 1000, 0, 0, 0, 0]),
            (MEDIA_OPEN, vec![8, 0, 1000, 2, 1, 0, 0]),
        ]
    );
    assert_eq!(*paths.borrow(), [path.to_vec(), path.to_vec()]);
    for path in [
        &b""[..],
        b"..\\..\\x.mp3",
        b"C:\\x.mp3",
        b"Data\\Music\\NUL",
    ] {
        assert_eq!(run(&mut e, PLAY_SOUND_FILE, 0, &[s(path)]), 0.0);
    }
    assert!(taken(&log).is_empty());
    assert_eq!(run(&mut e, STOP_SOUND_FILE, 0, &[]), 1.0);
    assert_eq!(taken(&log), [(MEDIA_CLOSE, vec![])]);
}

/// PlaySoundFromPath: a 2D handle for the path (2D and 0x100, with voice, system sound and
/// looping for integers above 0 and not cached for any non-zero), played, or faded in over the
/// time in milliseconds; the result 1. No path, or one that could leave the game's folder:
/// nothing, the result as it was.
#[test]
fn sounds_play_from_a_path() {
    let (mut e, log, paths) = file_sounds_engine();
    let path = b"fx\\ui\\menu\\ok.wav";
    assert_eq!(run(&mut e, PLAY_SOUND_FROM_PATH, 0, &[s(path)]), 1.0);
    let all = [s(path), num(1.5), int(1), int(1), int(1), int(1)];
    assert_eq!(run(&mut e, PLAY_SOUND_FROM_PATH, 0, &all), 1.0);
    let negative = [s(path), num(0.0), int(-1), int(-2), int(-3), int(-4)];
    assert_eq!(run(&mut e, PLAY_SOUND_FROM_PATH, 0, &negative), 1.0);
    assert_eq!(
        taken(&log),
        [
            by_path(0x101),
            (HANDLE_PLAY, on_made(&[0])),
            by_path(0x1_0135),
            (HANDLE_FADE_IN_PLAY, on_made(&[1500])),
            by_path(0x1_0101),
            (HANDLE_PLAY, on_made(&[0])),
        ]
    );
    assert_eq!(paths.borrow().len(), 3);
    assert!(paths.borrow().iter().all(|p| p == path));
    for path in [&b""[..], b"..\\x.wav", b"/x.wav", b"fx\\aux.wav"] {
        assert_eq!(run(&mut e, PLAY_SOUND_FROM_PATH, 0, &[s(path)]), 9.0);
    }
    assert!(taken(&log).is_empty());
}

/// PlaySound3DFromPath: at the calling reference (the player without one) with a root node, a 3D
/// handle (3D and 0x100, voice and looping above 0, not cached non-zero) set to its position,
/// following its root node, played or faded in; the result 1. Without a root node, without a
/// player, or a refused path: nothing, the result as it was.
#[test]
fn sounds_play_at_a_reference() {
    let (mut e, log, _) = file_sounds_engine();
    let root = e.mem.alloc(0x10);
    let refr = reference(&mut e, root);
    let path = b"fx\\npc\\x.wav";
    let args = [s(path), num(2.0), int(1), int(1), int(1)];
    assert_eq!(run(&mut e, PLAY_SOUND_3D_FROM_PATH, refr, &args), 1.0);
    let position = [1.5f32, -2.0, 3.25].map(f32::to_bits);
    assert_eq!(
        taken(&log),
        [
            by_path(0x1_0116),
            (HANDLE_SET_POSITION, on_made(&position)),
            (HANDLE_SET_OBJECT_TO_FOLLOW, on_made(&[root])),
            (HANDLE_FADE_IN_PLAY, on_made(&[2000])),
        ]
    );
    assert_eq!(run(&mut e, PLAY_SOUND_3D_FROM_PATH, 0, &[s(path)]), 9.0);
    e.mem.set_u32(PLAYER, refr);
    assert_eq!(run(&mut e, PLAY_SOUND_3D_FROM_PATH, 0, &[s(path)]), 1.0);
    assert_eq!(taken(&log)[0], by_path(0x102));
    let bare = reference(&mut e, 0);
    assert_eq!(run(&mut e, PLAY_SOUND_3D_FROM_PATH, bare, &[s(path)]), 9.0);
    assert_eq!(
        run(
            &mut e,
            PLAY_SOUND_3D_FROM_PATH,
            refr,
            &[s(b"..\\..\\x.wav")]
        ),
        9.0
    );
    assert!(taken(&log).is_empty());
}

/// The playing sounds (two buckets): a null entry and sounds of `a.wav` (keys 1, 3, 4, the last
/// in another case), `b.wav` (key 2) and `a.wav.bak` (key 5); the playing objects: key 1 a fade
/// node linked to `refr`, key 2 the same, key 3 a fade node of another reference, key 4 a node
/// that is not a fade node (key 5 none). The reference.
fn playing_world(e: &mut Engine) -> u32 {
    let refr = reference(e, 0);
    let other = reference(e, 0);
    let a = b"data\\sound\\fx\\a.wav";
    let sounds = [
        game_sound(e, 1, a, 0),
        game_sound(e, 2, b"data\\sound\\fx\\b.wav", 0),
        game_sound(e, 3, a, 0),
        game_sound(e, 4, b"DATA\\Sound\\FX\\A.WAV", 0),
        game_sound(e, 5, b"data\\sound\\fx\\a.wav.bak", 0),
    ];
    set_map(
        e,
        PLAYING_SOUNDS,
        &[
            &[(0, 0), (2, sounds[1]), (4, sounds[3])],
            &[(1, sounds[0]), (3, sounds[2]), (5, sounds[4])],
        ],
    );
    let objects = [
        node(e, true, refr),
        node(e, true, refr),
        node(e, true, other),
        node(e, false, refr),
    ];
    set_map(
        e,
        SOUND_PLAYING_OBJECTS,
        &[
            &[(2, objects[1]), (4, objects[3])],
            &[(1, objects[0]), (3, objects[2])],
        ],
    );
    refr
}

/// StopSoundFromPath: every playing sound of the path (whole, case aside), in the map's order,
/// stopped, or faded out and released over the time in milliseconds; the result 1. None of that
/// path: the result as it was, the section still entered and left.
#[test]
fn sounds_of_a_path_are_stopped() {
    let (mut e, log, _) = file_sounds_engine();
    playing_world(&mut e);
    let a = b"data\\sound\\fx\\A.wav";
    assert_eq!(run(&mut e, STOP_SOUND_FROM_PATH, 0, &[s(a)]), 1.0);
    assert_eq!(
        taken(&log),
        in_lock(&[
            (HANDLE_STOP, fresh(4).to_vec()),
            (HANDLE_STOP, fresh(1).to_vec()),
            (HANDLE_STOP, fresh(3).to_vec()),
        ])
    );
    assert_eq!(
        run(&mut e, STOP_SOUND_FROM_PATH, 0, &[s(a), num(0.25)]),
        1.0
    );
    let faded = |key: u32| (HANDLE_FADE_OUT_AND_RELEASE, vec![key, 0, 0, 250]);
    assert_eq!(taken(&log), in_lock(&[faded(4), faded(1), faded(3)]));
    assert_eq!(
        run(&mut e, STOP_SOUND_FROM_PATH, 0, &[s(b"fx\\a.wav")]),
        9.0
    );
    assert_eq!(taken(&log), in_lock(&[]));
    assert_eq!(run(&mut e, STOP_SOUND_FROM_PATH, 0, &[s(b"")]), 9.0);
    assert!(taken(&log).is_empty());
}

/// StopSound3DFromPath: the playing sounds of the path whose playing object is a fade node linked
/// to the calling reference (the player without one) are stopped; one without a playing object,
/// with a plain node or a fade node of another reference is passed over. None: the result as it
/// was.
#[test]
fn sounds_of_a_path_at_a_reference_are_stopped() {
    let (mut e, log, _) = file_sounds_engine();
    let refr = playing_world(&mut e);
    let a = b"data\\sound\\fx\\a.wav";
    assert_eq!(run(&mut e, STOP_SOUND_3D_FROM_PATH, refr, &[s(a)]), 1.0);
    assert_eq!(taken(&log), in_lock(&[(HANDLE_STOP, fresh(1).to_vec())]));
    e.mem.set_u32(PLAYER, refr);
    assert_eq!(
        run(&mut e, STOP_SOUND_3D_FROM_PATH, 0, &[s(a), num(1.0)]),
        1.0
    );
    assert_eq!(
        taken(&log),
        in_lock(&[(HANDLE_FADE_OUT_AND_RELEASE, vec![1, 0, 0, 1000])])
    );
    let stranger = reference(&mut e, 0);
    assert_eq!(run(&mut e, STOP_SOUND_3D_FROM_PATH, stranger, &[s(a)]), 9.0);
    assert_eq!(taken(&log), in_lock(&[]));
}

/// IsSoundPlayingFromPath: without a reference, 1 when any playing sound plays the path; with
/// one, 1 only when a fade node linked to it plays it. Otherwise the result as it was.
#[test]
fn a_playing_path_is_found() {
    let (mut e, log, _) = file_sounds_engine();
    let refr = playing_world(&mut e);
    let other = reference(&mut e, 0);
    refs(&mut e, &[refr, other]);
    let check = |e: &mut Engine, path: &[u8], with: Option<u16>| {
        let mut args = vec![s(path)];
        args.extend(with.map(crate::systems::test_forms::r));
        run(e, IS_SOUND_PLAYING_FROM_PATH, 0, &args)
    };
    assert_eq!(check(&mut e, b"DATA\\SOUND\\FX\\A.WAV", None), 1.0);
    assert_eq!(check(&mut e, b"data\\sound\\fx\\a.wav.bak", None), 1.0);
    assert_eq!(check(&mut e, b"data\\sound\\fx\\c.wav", None), 9.0);
    assert_eq!(check(&mut e, b"data\\sound\\fx\\a.wav", Some(1)), 1.0);
    assert_eq!(check(&mut e, b"data\\sound\\fx\\b.wav", Some(1)), 1.0);
    assert_eq!(check(&mut e, b"data\\sound\\fx\\a.wav.bak", Some(1)), 9.0);
    assert_eq!(check(&mut e, b"data\\sound\\fx\\b.wav", Some(2)), 9.0);
    let entered = taken(&log)
        .iter()
        .filter(|(at, _)| *at == crate::commands::fn_gameplay::sounds::ENTER_CRITICAL_SECTION)
        .count();
    assert_eq!(entered, 7);
}

/// PlaySoundFile and PlaySoundFromPath with a path past JohnnyGuitar's `MAX_PATH` buffer, read
/// whole (`NV_NVSE_LIST_GUARD`): handed on whole, in a buffer of its own size, and the caller's
/// frame above the command's own is left as it was.
#[test]
fn a_long_path_read_whole_stays_in_its_buffer() {
    let (mut e, _, paths) = file_sounds_engine();
    nvse::commands::array::set_fix(&mut e, nvse::commands::array::LIST_GUARD, true);
    let mut path = b"data\\sound\\fx\\".to_vec();
    path.resize(512, b'a');
    for opcode in [PLAY_SOUND_FILE, PLAY_SOUND_FROM_PATH] {
        e.with_stack(0x800, |e, caller| {
            for i in 0..0x800 {
                e.mem.set_u8(caller.addr() + i, 0xcc);
            }
            assert_eq!(run(e, opcode, 0, &[s(&path)]), 1.0);
            assert!((0..0x800).all(|i| e.mem.u8(caller.addr() + i) == 0xcc));
        });
    }
    assert_eq!(*paths.borrow(), [path.clone(), path]);
}
