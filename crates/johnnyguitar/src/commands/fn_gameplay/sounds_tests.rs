//! Tests of `fn_gameplay::sounds`'s commands, called through their records, over the audio
//! manager's maps built in the test, with the sound handle's methods, the audio's handle maker and
//! the critical section stood in (each call logged).

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{line, num, RESULT};
use std::cell::RefCell;
use std::rc::Rc;

/// The calls the stand-ins logged: the callee and its words, a handle method's `this` given as
/// the handle's fields (id, `bAssumeSuccess`, state), and `GetSoundHandleByFormID`'s handle as
/// the fields it held when called.
pub(crate) type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

/// `IsFadeNode` on a fade node (`this`), and `GetPos` (the reference's +0x30).
const RETURN_THIS: u32 = 0x0f30_0000;
const POSITION_OF: u32 = 0x0f30_0010;
/// The audio object the singleton names (never read by the stand-in).
pub(crate) const AUDIO: u32 = 0x0f40_0000;
/// What `GetSoundHandleByFormID`'s stand-in fills the handle with: id, `bAssumeSuccess`, state.
pub(crate) const MADE: [u32; 3] = [0x77, 1, 2];
/// A handle as `BSSoundHandle`'s constructor leaves it with the id `id`.
pub(crate) fn fresh(id: u32) -> [u32; 3] {
    [id, 0, 0]
}

/// A handle's three fields.
pub(crate) fn fields(e: &Engine, handle: u32) -> Vec<u32> {
    vec![
        e.mem.u32(handle + HANDLE_SOUND_ID),
        u32::from(e.mem.u8(handle + HANDLE_ASSUME_SUCCESS)),
        e.mem.u32(handle + HANDLE_STATE),
    ]
}

/// An engine with the singletons' pages mapped, the stand-ins installed, and their log.
pub(crate) fn sounds_engine() -> (Engine, Log) {
    let (mut e, _) = engine(true);
    for page in [0x011d_e000u32, 0x011f_7000] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    e.register_double(RETURN_THIS, |_, w| w[0].into_ret());
    e.register_double(POSITION_OF, |_, w| (w[0] + 0x30).into_ret());
    e.mem.set_u32(WIN32_AUDIO, AUDIO);
    let log = Log::default();
    for at in [ENTER_CRITICAL_SECTION, LEAVE_CRITICAL_SECTION] {
        let log = log.clone();
        e.register_double(at, move |_, w| {
            log.borrow_mut().push((at, w.to_vec()));
            Ret::default()
        });
    }
    for at in [
        HANDLE_STOP,
        HANDLE_FADE_OUT_AND_RELEASE,
        HANDLE_SET_POSITION,
        HANDLE_SET_OBJECT_TO_FOLLOW,
        HANDLE_FADE_IN_PLAY,
    ] {
        let log = log.clone();
        e.register_double(at, move |e, w| {
            let mut words = fields(e, w[0]);
            words.extend_from_slice(&w[1..]);
            log.borrow_mut().push((at, words));
            1u32.into_ret()
        });
    }
    let made = log.clone();
    e.register_double(GET_SOUND_HANDLE_BY_FORM_ID, move |e, w| {
        let mut words = vec![w[0]];
        words.extend(fields(e, w[1]));
        words.extend_from_slice(&w[2..]);
        made.borrow_mut().push((GET_SOUND_HANDLE_BY_FORM_ID, words));
        e.mem.set_u32(w[1] + HANDLE_SOUND_ID, MADE[0]);
        e.mem.set_u8(w[1] + HANDLE_ASSUME_SUCCESS, MADE[1] as u8);
        e.mem.set_u32(w[1] + HANDLE_STATE, MADE[2]);
        w[1].into_ret()
    });
    (e, log)
}

/// The logged calls, the log emptied.
pub(crate) fn taken(log: &Log) -> Vec<(u32, Vec<u32>)> {
    std::mem::take(&mut *log.borrow_mut())
}

/// `ENTER`, then `calls`, then `LEAVE`, on the manager's critical section.
pub(crate) fn locked(calls: &[(u32, Vec<u32>)]) -> Vec<(u32, Vec<u32>)> {
    let mut all = vec![(ENTER_CRITICAL_SECTION, vec![MESSAGE_PROCESSING_CS])];
    all.extend_from_slice(calls);
    all.push((LEAVE_CRITICAL_SECTION, vec![MESSAGE_PROCESSING_CS]));
    all
}

/// Calls `opcode` on `this` with `args` (the result 9 before); the result.
pub(crate) fn run(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> f64 {
    let mut words = line(e, opcode, args);
    words[2] = this;
    e.mem.set_f64(RESULT, 9.0);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// A NUL-ended text in guest memory.
fn text_at(e: &mut Engine, text: &[u8]) -> u32 {
    let at = e.mem.alloc(text.len() as u32 + 1);
    e.mem.write(at, text);
    e.mem.set_u8(at + text.len() as u32, 0);
    at
}

/// A `TESSound` (id 0x00100001) of `path`, its stored length `length`.
fn sound_form(e: &mut Engine, path: &[u8], length: u16) -> u32 {
    let sound = form(e, TES_SOUND_VTABLE, 0x0d, 0x0010_0001);
    let text = text_at(e, path);
    e.mem.set_u32(sound + SOUND_PATH, text);
    e.mem.set_u16(sound + SOUND_PATH_LENGTH, length);
    sound
}

/// A playing `BSGameSound` of `map_key`, file `path` and `sourceSound` `source`.
pub(crate) fn game_sound(e: &mut Engine, map_key: u32, path: &[u8], source: u32) -> u32 {
    let sound = e.mem.alloc(0x198);
    e.mem.set_u32(sound + GAME_SOUND_MAP_KEY, map_key);
    e.mem.write(sound + GAME_SOUND_FILE_PATH, path);
    e.mem
        .set_u8(sound + GAME_SOUND_FILE_PATH + path.len() as u32, 0);
    e.mem.set_u32(sound + GAME_SOUND_SOURCE, source);
    sound
}

/// A scene object linked to `linked`: a `BSFadeNode` (`fade`) or another object.
pub(crate) fn node(e: &mut Engine, fade: bool, linked: u32) -> u32 {
    let vtable = e.mem.alloc(0x20);
    let answer = if fade { RETURN_THIS } else { FALSE_FN };
    e.mem.set_u32(vtable + IS_FADE_NODE, answer);
    let object = e.mem.alloc(0xe4);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + FADE_NODE_LINKED_OBJ, linked);
    object
}

/// The manager's map at `map`: one bucket per `buckets` item, each its chain of (key, value) in
/// order (each key in its bucket, `key % size`).
pub(crate) fn set_map(e: &mut Engine, map: u32, buckets: &[&[(u32, u32)]]) {
    let size = buckets.len() as u32;
    let table = e.mem.alloc(4 * size);
    for (index, chain) in (0..).zip(buckets) {
        let mut next = 0;
        for &(key, value) in chain.iter().rev() {
            assert_eq!(key % size, index);
            let item = e.mem.alloc(0x0c);
            e.mem.set_u32(item + ITEM_NEXT, next);
            e.mem.set_u32(item + ITEM_KEY, key);
            e.mem.set_u32(item + ITEM_VALUE, value);
            next = item;
        }
        e.mem.set_u32(table + 4 * index, next);
    }
    e.mem.set_u32(map + MAP_HASH_SIZE, size);
    e.mem.set_u32(map + MAP_HASH_TABLE, table);
}

/// A reference (`refID` 0x00100002) whose `GetPos` answers its +0x30, there `(1.5, -2, 3.25)`,
/// with the root node `root` (no render state for 0).
pub(crate) fn reference(e: &mut Engine, root: u32) -> u32 {
    let vtable = class(e, true, false);
    e.mem.set_u32(vtable + GET_POS, POSITION_OF);
    let refr = form(e, vtable, 0x3a, 0x0010_0002);
    for (i, v) in [1.5f32, -2.0, 3.25].into_iter().enumerate() {
        e.mem.set_f32(refr + 0x30 + 4 * i as u32, v);
    }
    if root != 0 {
        let state = e.mem.alloc(0x20);
        e.mem.set_u32(state + RENDER_STATE_ROOT, root);
        e.mem.set_u32(refr + REF_RENDER_STATE, state);
    }
    refr
}

/// StopSoundAlt's world: the form `FX\Door\Open`, the reference, and the playing objects (three
/// buckets) in the walk's order: a null object, a plain node and a fade node of another
/// reference (each passed over), the reference's fade node whose sound has another path, its
/// fade node of a key not playing (the earlier sound kept), its fade node of a matching sound
/// (map key 0x505) and one of another matching sound (0x808, not reached).
fn alt_world(e: &mut Engine) -> (u32, u32) {
    let sound = sound_form(e, b"FX\\Door\\Open", 12);
    let refr = reference(e, 0);
    let other = reference(e, 0);
    let objects = [
        node(e, false, refr),
        node(e, true, other),
        node(e, true, refr),
        node(e, true, refr),
        node(e, true, refr),
        node(e, true, refr),
    ];
    let open = b"data\\sound\\fx\\door\\open.wav";
    let playing = [
        game_sound(e, 0x101, open, 0),
        game_sound(e, 0x303, open, 0),
        game_sound(e, 0x404, b"data\\sound\\fx\\door\\close.wav", 0),
        game_sound(e, 0x505, b"DATA\\SOUND\\fx\\DOOR\\OPEN.WAV", 0),
        game_sound(e, 0x808, open, 0),
    ];
    set_map(
        e,
        SOUND_PLAYING_OBJECTS,
        &[
            &[(0, 0), (3, objects[0])],
            &[(1, objects[1]), (4, objects[2])],
            &[(2, objects[3]), (5, objects[4]), (8, objects[5])],
        ],
    );
    set_map(
        e,
        PLAYING_SOUNDS,
        &[
            &[(4, playing[2]), (8, playing[4])],
            &[(1, playing[0]), (3, playing[1]), (5, playing[3])],
        ],
    );
    (sound, refr)
}

/// Each opcode is its slot's command.
#[test]
fn the_opcodes_are_their_slots() {
    let name = |op| crate::table::slot(op).unwrap().name;
    assert_eq!(name(STOP_SOUND_ALT), "StopSoundAlt");
    assert_eq!(name(STOP_SOUND_LOOPING), "StopSoundLooping");
    assert_eq!(name(PLAY_SOUND_FADE), "PlaySoundFade");
}

/// StrBeginsCI: equal texts 2, a longer left 1, letters matched without case; a longer right, a
/// non-letter differing by bit 5 (`[` and `{`), a byte above 0x7F so differing, or a null text 0.
#[test]
fn str_begins_ci_matches_letters_without_case() {
    let (mut e, _) = sounds_engine();
    let mut check = |left: &[u8], right: &[u8], want: u8| {
        let (l, r) = (text_at(&mut e, left), text_at(&mut e, right));
        assert_eq!(str_begins_ci(&e, l, r), want, "{left:?} {right:?}");
    };
    check(b"Data\\Sound", b"dATA\\sOUND", 2);
    check(b"", b"", 2);
    check(b"data\\sound\\fx", b"DATA\\SOUND", 1);
    check(b"data", b"data\\", 0);
    check(b"a[b", b"a{", 0);
    check(b"\xe9t\xe9", b"\xc9", 0);
    let text = text_at(&mut e, b"x");
    assert_eq!(str_begins_ci(&e, 0, text), 0);
    assert_eq!(str_begins_ci(&e, text, 0), 0);
}

/// StopSoundAlt: inside the critical section, the first fade node of the reference whose playing
/// sound's path (past `data\sound\`) begins with the form's, case aside, has a handle of that
/// sound's map key (not the map's key) stopped, and the walk ends; the result 1.
#[test]
fn stop_sound_alt_stops_the_first_matching_sound_of_the_reference() {
    let (mut e, log) = sounds_engine();
    let (sound, refr) = alt_world(&mut e);
    refs(&mut e, &[sound, refr]);
    assert_eq!(run(&mut e, STOP_SOUND_ALT, 0, &[r(1), r(2)]), 1.0);
    assert_eq!(taken(&log), locked(&[(HANDLE_STOP, fresh(0x505).to_vec())]));
    assert_eq!(
        run(&mut e, STOP_SOUND_ALT, 0, &[r(1), r(2), num(-1.0)]),
        1.0
    );
    assert_eq!(taken(&log), locked(&[(HANDLE_STOP, fresh(0x505).to_vec())]));
}

/// StopSoundAlt with a fade out time other than -1: the handle faded out and released over
/// `time * 1000.0` milliseconds as MSVC converts a double to `UInt32` (-2 s: 0xFFFFF830).
#[test]
fn stop_sound_alt_fades_out_over_the_time_given() {
    let (mut e, log) = sounds_engine();
    let (sound, refr) = alt_world(&mut e);
    refs(&mut e, &[sound, refr]);
    for (time, milliseconds) in [(1.5, 1500), (-2.0, 0xffff_f830)] {
        assert_eq!(
            run(&mut e, STOP_SOUND_ALT, 0, &[r(1), r(2), num(time)]),
            1.0
        );
        let fade = [0x505, 0, 0, milliseconds].to_vec();
        assert_eq!(taken(&log), locked(&[(HANDLE_FADE_OUT_AND_RELEASE, fade)]));
    }
}

/// StopSoundAlt: a form that is not a `TESSound` or a path of length 0 call nothing; a length of
/// 0xFFFF counts the text; nothing matching (another reference, or no playing objects) enters and
/// leaves the critical section only. The result 0 each time, over what was there.
#[test]
fn stop_sound_alt_answers_0_without_a_sound_a_path_or_a_match() {
    let (mut e, log) = sounds_engine();
    let (sound, refr) = alt_world(&mut e);
    let not_sound = form(&mut e, FALSE_FN, 0x0d, 0x0010_0009);
    let empty = sound_form(&mut e, b"FX\\Door\\Open", 0);
    let counted = sound_form(&mut e, b"FX\\Door\\Open", u16::MAX);
    let elsewhere = reference(&mut e, 0);
    refs(&mut e, &[not_sound, refr, empty, counted, elsewhere, sound]);
    for args in [[r(1), r(2)], [r(3), r(2)]] {
        assert_eq!(run(&mut e, STOP_SOUND_ALT, 0, &args), 0.0);
        assert!(taken(&log).is_empty());
    }
    assert_eq!(run(&mut e, STOP_SOUND_ALT, 0, &[r(4), r(2)]), 1.0);
    assert_eq!(taken(&log), locked(&[(HANDLE_STOP, fresh(0x505).to_vec())]));
    assert_eq!(run(&mut e, STOP_SOUND_ALT, 0, &[r(6), r(5)]), 0.0);
    assert_eq!(taken(&log), locked(&[]));
    set_map(&mut e, SOUND_PLAYING_OBJECTS, &[&[]]);
    assert_eq!(run(&mut e, STOP_SOUND_ALT, 0, &[r(6), r(2)]), 0.0);
    assert_eq!(taken(&log), locked(&[]));
}

/// StopSoundLooping: inside the critical section, every playing sound whose `sourceSound` is the
/// form has a handle of its map key stopped, bucket by bucket and down each chain; a null sound
/// or another form's is passed over. The result 1.
#[test]
fn stop_sound_looping_stops_every_sound_of_the_form() {
    let (mut e, log) = sounds_engine();
    let sound = sound_form(&mut e, b"FX\\Loop", 7);
    let other = sound_form(&mut e, b"FX\\Loop", 7);
    let playing = [
        game_sound(&mut e, 0x303, b"", sound),
        game_sound(&mut e, 0x404, b"", other),
        game_sound(&mut e, 0x707, b"", sound),
        game_sound(&mut e, 0x202, b"", sound),
    ];
    set_map(
        &mut e,
        PLAYING_SOUNDS,
        &[
            &[(3, playing[0])],
            &[(1, 0), (4, playing[1]), (7, playing[2])],
            &[(2, playing[3])],
        ],
    );
    refs(&mut e, &[sound]);
    assert_eq!(run(&mut e, STOP_SOUND_LOOPING, 0, &[r(1)]), 1.0);
    let stops: Vec<_> = [0x303, 0x707, 0x202]
        .map(|key| (HANDLE_STOP, fresh(key).to_vec()))
        .to_vec();
    assert_eq!(taken(&log), locked(&stops));
}

/// StopSoundLooping: a form that is not a `TESSound` calls nothing; a sound with nothing playing
/// enters and leaves the critical section only. The result 0, over what was there.
#[test]
fn stop_sound_looping_answers_0_without_a_sound_playing() {
    let (mut e, log) = sounds_engine();
    let not_sound = form(&mut e, FALSE_FN, 0x0d, 0x0010_0009);
    let sound = sound_form(&mut e, b"FX\\Loop", 7);
    let other = sound_form(&mut e, b"FX\\Loop", 7);
    let playing = game_sound(&mut e, 0x303, b"", other);
    set_map(&mut e, PLAYING_SOUNDS, &[&[(0, playing)]]);
    refs(&mut e, &[not_sound, sound]);
    assert_eq!(run(&mut e, STOP_SOUND_LOOPING, 0, &[r(1)]), 0.0);
    assert!(taken(&log).is_empty());
    assert_eq!(run(&mut e, STOP_SOUND_LOOPING, 0, &[r(2)]), 0.0);
    assert_eq!(taken(&log), locked(&[]));
}

/// PlaySoundFade on a reference with a root node: a constructed handle filled by the audio's
/// `GetSoundHandleByFormID` (the form's id, flags 3D | 0x100), then set to the reference's
/// position, made to follow its root node and faded in over `time * 1000.0` milliseconds (MSVC's
/// double to `UInt32`: -1 s is 0xFFFFFC18); the result 1.
#[test]
fn play_sound_fade_plays_at_the_calling_reference() {
    let (mut e, log) = sounds_engine();
    let sound = sound_form(&mut e, b"FX\\Door\\Open", 12);
    let refr = reference(&mut e, 0x00ab_c000);
    refs(&mut e, &[sound]);
    for (time, milliseconds) in [(2.5, 2500), (-1.0, 0xffff_fc18)] {
        assert_eq!(run(&mut e, PLAY_SOUND_FADE, refr, &[r(1), num(time)]), 1.0);
        let with = |rest: &[u32]| [&MADE[..], rest].concat();
        let position = [1.5f32, -2.0, 3.25].map(f32::to_bits);
        assert_eq!(
            taken(&log),
            [
                (
                    GET_SOUND_HANDLE_BY_FORM_ID,
                    vec![AUDIO, u32::MAX, 0, 0, 0x0010_0001, 0x102]
                ),
                (HANDLE_SET_POSITION, with(&position)),
                (HANDLE_SET_OBJECT_TO_FOLLOW, with(&[0x00ab_c000])),
                (HANDLE_FADE_IN_PLAY, with(&[milliseconds])),
            ]
        );
    }
}

/// PlaySoundFade without a calling reference plays at the player; a player without a root node or
/// a render state, no player (5.28 reads it unchecked), or a form that is not a `TESSound` call
/// nothing. The result 0 then, over what was there.
#[test]
fn play_sound_fade_falls_back_to_the_player() {
    let (mut e, log) = sounds_engine();
    let sound = sound_form(&mut e, b"FX\\Door\\Open", 12);
    let not_sound = form(&mut e, FALSE_FN, 0x0d, 0x0010_0009);
    refs(&mut e, &[sound, not_sound]);
    let player = reference(&mut e, 0x00de_f000);
    e.mem.set_u32(PLAYER, player);
    assert_eq!(run(&mut e, PLAY_SOUND_FADE, 0, &[r(1), num(1.0)]), 1.0);
    let calls = taken(&log);
    assert_eq!(calls.len(), 4);
    assert_eq!(
        calls[2],
        (HANDLE_SET_OBJECT_TO_FOLLOW, vec![0x77, 1, 2, 0x00de_f000])
    );
    assert_eq!(run(&mut e, PLAY_SOUND_FADE, player, &[r(2), num(1.0)]), 0.0);
    let rootless = reference(&mut e, 0x00de_f000);
    let state = e.mem.u32(rootless + REF_RENDER_STATE);
    e.mem.set_u32(state + RENDER_STATE_ROOT, 0);
    for player in [rootless, reference(&mut e, 0), 0] {
        e.mem.set_u32(PLAYER, player);
        assert_eq!(run(&mut e, PLAY_SOUND_FADE, 0, &[r(1), num(1.0)]), 0.0);
    }
    assert!(taken(&log).is_empty());
}
