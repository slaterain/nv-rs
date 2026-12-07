//! Tests of `holotape`'s commands, called through their records with every game call stood in and
//! logged in order.

use super::*;
use crate::systems::test_forms::{engine, form, r, refs};
use crate::test_support::{call, int};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const SOUND_ID: u32 = 0x1234;
const TOPIC: u32 = 0x0300_9000;
const SPEAKER: u32 = 0x0300_9100;
const INFO: u32 = 0x7777;
const DELETE_FN: u32 = 0x0f10_0100;
const GET_POS_FN: u32 = 0x0f10_0110;
const CURRENT_NODE: u32 = 0x0300_9200;
const VOICE_FILE: &[u8] = b"Data\\Sound\\Voice\\Note\\line.ogg";

type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

/// The engine with the singletons the commands read and every call they make stood in.
struct World {
    e: Engine,
    log: Log,
    menu: u32,
    audio: u32,
    hud: u32,
    player: u32,
    playing: Rc<Cell<u32>>,
    texts: Rc<RefCell<Vec<Vec<u8>>>>,
    handles: Rc<RefCell<Vec<[u32; 3]>>>,
    freed: Rc<RefCell<Vec<u32>>>,
}

fn stub(
    e: &mut Engine,
    log: &Log,
    addr: u32,
    answer: impl Fn(&mut Engine, &[u32]) -> Ret + 'static,
) {
    let log = log.clone();
    e.register_double(addr, move |e, a| {
        log.borrow_mut().push((addr, a.to_vec()));
        answer(e, a)
    });
}

fn world() -> World {
    let (mut e, freed) = engine(true);
    for singleton in [MAP_MENU, HUD, PLAYER, DIALOGUE_FLAG] {
        if !e.mem.is_mapped(singleton & !0xfff) {
            e.map(singleton & !0xfff, 0x1000);
        }
    }
    let log: Log = Rc::default();
    let menu = e.mem.alloc(0x100);
    let audio = e.mem.alloc(0x40);
    let hud = e.mem.alloc(0x40);
    let player = e.mem.alloc(0x700);
    let vtable = e.mem.alloc(0x400);
    let point = e.mem.alloc(0xc);
    for (i, v) in [1.0f32, 2.0, 3.0].into_iter().enumerate() {
        e.mem.set_f32(point + 4 * i as u32, v);
    }
    e.mem.set_u32(vtable + GET_POS_SLOT, GET_POS_FN);
    e.mem.set_u32(player, vtable);
    e.register_double(GET_POS_FN, move |_, _| point.into_ret());
    e.mem.set_u32(MAP_MENU, menu);
    e.mem.set_u32(HUD, hud);
    e.mem.set_u32(AUDIO, audio);
    e.mem.set_u32(PLAYER, player);
    for addr in [
        SOUND_STOP,
        SOUND_PLAY,
        SOUND_SET_POSITION,
        SOUND_SET_VOLUME,
        SOUND_LIST_APPEND,
        SOUND_LIST_FREE_ALL,
        SUBTITLES_ADD,
        SUBTITLES_CLEAR,
        CLEAR_SUBTITLES_STRING,
        FADE_IN_DIALOGUE,
        FADE_OUT_DIALOGUE,
        SOUND_BY_ID,
        CHARACTER_CONSTRUCT,
        FORM_SET_TEMPORARY,
        REFR_SET_OBJECT_REFERENCE,
        CONVERSATION_CONSTRUCT,
        CONVERSATION_CLEAR_LIST,
        CONVERSATION_FIRST_ITEM,
        TOPIC_INFO_RUN_RESULT,
    ] {
        stub(&mut e, &log, addr, |_, _| Ret::default());
    }
    let playing = Rc::new(Cell::new(0));
    let answer = playing.clone();
    stub(&mut e, &log, SOUND_IS_PLAYING, move |_, _| {
        answer.get().into_ret()
    });
    let texts: Rc<RefCell<Vec<Vec<u8>>>> = Rc::default();
    let handles: Rc<RefCell<Vec<[u32; 3]>>> = Rc::default();
    for (addr, text_arg) in [(SOUND_BY_EDITOR_NAME, 2), (SOUND_BY_FILE_PATH, 2)] {
        let (texts, handles) = (texts.clone(), handles.clone());
        stub(&mut e, &log, addr, move |e, a| {
            texts.borrow_mut().push(e.mem.cstr(a[text_arg]));
            handles
                .borrow_mut()
                .push([e.mem.u32(a[1]), e.mem.u32(a[1] + 4), e.mem.u32(a[1] + 8)]);
            Ret::default()
        });
    }
    World {
        e,
        log,
        menu,
        audio,
        hud,
        player,
        playing,
        texts,
        handles,
        freed,
    }
}

impl World {
    fn addrs(&self) -> Vec<u32> {
        self.log.borrow().iter().map(|(addr, _)| *addr).collect()
    }

    fn calls(&self, addr: u32) -> Vec<Vec<u32>> {
        self.log
            .borrow()
            .iter()
            .filter(|(a, _)| *a == addr)
            .map(|(_, args)| args.clone())
            .collect()
    }

    fn note(&mut self, kind: u8, voice: u32, speaker: u32) -> u32 {
        let note = form(&mut self.e, VTBL_NOTE, 0x31, 0x55);
        self.e.mem.set_u32(note + NOTE_VOICE, voice);
        self.e.mem.set_u32(note + NOTE_SPEAKER, speaker);
        self.e.mem.set_u8(note + NOTE_TYPE, kind);
        refs(&mut self.e, &[note]);
        note
    }

    fn play(&mut self, args: &[Vec<u8>]) -> (u32, f64) {
        call(&mut self.e, PLAY_HOLOTAPE, args)
    }

    fn sound_form(&mut self) -> u32 {
        form(&mut self.e, 0x0102_0000, 0x3b, SOUND_ID)
    }
}

/// The opcodes of the commands built here are their 5.28 slots'.
#[test]
fn the_opcodes_are_the_slots() {
    for (opcode, name) in [
        (PLAY_HOLOTAPE, "PlayHolotape"),
        (STOP_HOLOTAPE, "StopHolotape"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// StopHolotape 0: the sound stopped, the lists freed, the menu's fields cleared, no stop sound,
/// the flag cleared after, the result 1.
#[test]
fn stop_holotape_0_clears_the_menu_and_plays_no_stop_sound() {
    let mut w = world();
    let (menu, audio, hud) = (w.menu, w.audio, w.hud);
    w.playing.set(1);
    w.e.mem.set_u32(menu + CURRENT_SOUND, CURRENT_NODE);
    w.e.mem.set_u32(menu + TOTAL_TIME, 3.0f32.to_bits());
    w.e.mem.set_u32(menu + PLAY_START_TIME, 5);
    w.e.mem.set_u8(menu + PLAYING, 1);
    w.e.mem.set_u8(DIALOGUE_FLAG, 1);
    assert_eq!(call(&mut w.e, STOP_HOLOTAPE, &[int(0)]), (1, 1.0));
    assert_eq!(
        w.addrs(),
        [
            SOUND_IS_PLAYING,
            SOUND_STOP,
            SOUND_LIST_FREE_ALL,
            SUBTITLES_CLEAR,
            FADE_OUT_DIALOGUE,
            CLEAR_SUBTITLES_STRING
        ]
    );
    assert_eq!(w.calls(SOUND_STOP), [[CURRENT_NODE]]);
    assert_eq!(w.calls(SOUND_LIST_FREE_ALL), [[menu + DIALOGUES]]);
    assert_eq!(w.calls(SUBTITLES_CLEAR), [[menu + SUBTITLES, 1]]);
    assert_eq!(w.calls(FADE_OUT_DIALOGUE), [[audio]]);
    assert_eq!(w.calls(CLEAR_SUBTITLES_STRING), [[hud]]);
    for field in [CURRENT_SOUND, TOTAL_TIME, PLAY_START_TIME] {
        assert_eq!(w.e.mem.u32(menu + field), 0);
    }
    assert_eq!(w.e.mem.u8(menu + PLAYING), 0);
    assert_eq!(w.e.mem.u8(DIALOGUE_FLAG), 0);
    assert!(!no_stop_sound(&w.e));
}

/// StopHolotape 1: the stop sound made at the player's position and played, in order.
#[test]
fn stop_holotape_1_plays_the_stop_sound_at_the_player() {
    let mut w = world();
    assert_eq!(call(&mut w.e, STOP_HOLOTAPE, &[int(1)]), (1, 1.0));
    assert_eq!(
        w.addrs(),
        [
            SOUND_LIST_FREE_ALL,
            SUBTITLES_CLEAR,
            SOUND_BY_EDITOR_NAME,
            SOUND_SET_POSITION,
            SOUND_PLAY,
            FADE_OUT_DIALOGUE,
            CLEAR_SUBTITLES_STRING
        ]
    );
    assert_eq!(*w.texts.borrow(), [b"UIPipBoyHolotapeStop".to_vec()]);
    assert_eq!(*w.handles.borrow(), [[u32::MAX, 0, 0]]);
    let by_name = &w.calls(SOUND_BY_EDITOR_NAME)[0];
    assert_eq!((by_name[0], by_name[3]), (w.audio, 0x121));
    let handle = by_name[1];
    assert_eq!(
        w.calls(SOUND_SET_POSITION),
        [[handle, 1.0f32.to_bits(), 2.0f32.to_bits(), 3.0f32.to_bits()]]
    );
    assert_eq!(w.calls(SOUND_PLAY), [[handle, 0]]);
    assert!(!no_stop_sound(&w.e));
}

/// With no map menu the flag is still set from the integer and the result stays 0.
#[test]
fn stop_holotape_without_a_map_menu_answers_0() {
    let mut w = world();
    w.e.mem.set_u32(MAP_MENU, 0);
    assert_eq!(call(&mut w.e, STOP_HOLOTAPE, &[int(0)]), (1, 0.0));
    assert!(w.addrs().is_empty());
    assert!(no_stop_sound(&w.e));
}

/// A form that is not a note, and notes of a type other than sound and voice: the result 0 and
/// nothing called or changed.
#[test]
fn play_holotape_refuses_other_forms_and_note_types() {
    let mut w = world();
    let other = form(&mut w.e, 0x0102_0000, 0x31, 0x55);
    refs(&mut w.e, &[other]);
    assert_eq!(w.play(&[r(1)]), (1, 0.0));
    for kind in [1u8, 2] {
        w.note(kind, TOPIC, SPEAKER);
        assert_eq!(w.play(&[r(1)]), (1, 0.0));
    }
    assert!(w.addrs().is_empty());
    assert_eq!(w.e.mem.u8(w.menu + PLAYING), 0);
}

/// A sound note: its sound made by form id and appended, then the start sound played and the
/// dialogue audio faded in.
#[test]
fn a_sound_note_is_appended_and_the_start_sound_played() {
    let mut w = world();
    let sound = w.sound_form();
    w.note(NOTE_SOUND, sound, 0);
    assert_eq!(w.play(&[r(1)]), (1, 1.0));
    let by_id = w.calls(SOUND_BY_ID);
    assert_eq!(by_id.len(), 1);
    let handle = by_id[0][1];
    assert_eq!(by_id[0], [w.audio, handle, SOUND_ID, 0x101]);
    assert_eq!(w.calls(SOUND_LIST_APPEND), [[w.menu + DIALOGUES, handle]]);
    assert_eq!(w.e.mem.u8(w.menu + PLAYING), 1);
    assert_eq!(
        w.addrs(),
        [
            SOUND_BY_ID,
            SOUND_LIST_APPEND,
            SOUND_BY_EDITOR_NAME,
            SOUND_SET_POSITION,
            SOUND_PLAY,
            FADE_IN_DIALOGUE
        ]
    );
    assert_eq!(*w.texts.borrow(), [b"UIPipBoyHolotapeStart".to_vec()]);
    assert_eq!(w.calls(FADE_IN_DIALOGUE), [[w.audio]]);
    assert_eq!(w.e.mem.u8(DIALOGUE_FLAG), 1);
    assert!(!no_stop_sound(&w.e));
}

/// Without the start and stop sounds (the integer 0) the flag is set instead and no sound plays.
#[test]
fn a_sound_note_without_sounds_sets_the_flag() {
    let mut w = world();
    let sound = w.sound_form();
    w.note(NOTE_SOUND, sound, 0);
    assert_eq!(w.play(&[r(1), int(0)]), (1, 1.0));
    assert!(w.calls(SOUND_BY_EDITOR_NAME).is_empty());
    assert!(w.calls(SOUND_PLAY).is_empty());
    assert!(no_stop_sound(&w.e));
    assert_eq!(w.e.mem.u8(DIALOGUE_FLAG), 1);
    assert_eq!(w.calls(FADE_IN_DIALOGUE).len(), 1);
}

/// A holotape already playing is stopped before the new one is queued.
#[test]
fn a_playing_holotape_is_stopped_first() {
    let mut w = world();
    let sound = w.sound_form();
    w.note(NOTE_SOUND, sound, 0);
    w.e.mem.set_u8(w.menu + PLAYING, 1);
    set_no_stop_sound(&mut w.e, false);
    assert_eq!(w.play(&[r(1), int(0)]), (1, 1.0));
    let addrs = w.addrs();
    let freed = addrs
        .iter()
        .position(|a| *a == SOUND_LIST_FREE_ALL)
        .unwrap();
    let made = addrs.iter().position(|a| *a == SOUND_BY_ID).unwrap();
    assert!(freed < made);
    assert_eq!(w.texts.borrow()[0], b"UIPipBoyHolotapeStop".to_vec());
    assert_eq!(w.e.mem.u8(w.menu + PLAYING), 1);
}

/// A voice note with one response: the temporary speaker and the conversation made, the subtitle
/// added, the result script run before and after the line's sound (volume 0.9, the exe's flags),
/// both objects deleted, then the start sound.
#[test]
fn a_voice_note_with_one_response_queues_its_line() {
    let mut w = world();
    let log = w.log.clone();
    let conversation = Rc::new(Cell::new(0u32));
    let item = w.e.mem.alloc(0x20);
    w.e.mem.set_u32(item + ITEM_TOPIC_INFO, INFO);
    let response = w.e.mem.alloc(0x30);
    let path = w.e.mem.alloc(VOICE_FILE.len() as u32 + 1);
    w.e.mem.write(path, VOICE_FILE);
    w.e.mem.set_u32(response + RESPONSE_VOICE_PATH, path);
    w.e.mem.set_u16(
        response + RESPONSE_VOICE_PATH + STRING_LENGTH,
        VOICE_FILE.len() as u16,
    );
    let delete_vtable = w.e.mem.alloc(0x40);
    w.e.mem.set_u32(delete_vtable + 0x10, DELETE_FN);
    stub(&mut w.e, &log, DELETE_FN, |_, _| Ret::default());
    stub(&mut w.e, &log, CHARACTER_CONSTRUCT, move |e, a| {
        e.mem.set_u32(a[0], delete_vtable);
        Ret::default()
    });
    let made = conversation.clone();
    stub(&mut w.e, &log, CONVERSATION_CONSTRUCT, move |_, a| {
        made.set(a[0]);
        Ret::default()
    });
    let which = conversation.clone();
    stub(&mut w.e, &log, GET_CURRENT, move |_, a| {
        (if a[0] == which.get() { item } else { response }).into_ret()
    });
    stub(&mut w.e, &log, FIRST_RESPONSE, |_, _| 1u32.into_ret());
    stub(&mut w.e, &log, NEXT_RESPONSE, |_, _| 0u32.into_ret());
    w.note(NOTE_VOICE_TYPE, TOPIC, SPEAKER);
    assert_eq!(w.play(&[r(1)]), (1, 1.0));
    let conversation = conversation.get();
    let character = w.calls(CHARACTER_CONSTRUCT)[0][0];
    assert_eq!(w.calls(CHARACTER_CONSTRUCT), [[character, 0]]);
    assert_eq!(w.calls(FORM_SET_TEMPORARY), [[character]]);
    assert_eq!(w.calls(REFR_SET_OBJECT_REFERENCE), [[character, SPEAKER]]);
    assert_eq!(
        w.calls(CONVERSATION_CONSTRUCT),
        [[conversation, character, w.player, TOPIC]]
    );
    assert_eq!(w.calls(SUBTITLES_ADD), [[w.menu + SUBTITLES, response]]);
    assert_eq!(
        w.calls(TOPIC_INFO_RUN_RESULT),
        [[INFO, 0, character], [INFO, 1, character]]
    );
    assert_eq!(
        *w.texts.borrow(),
        [VOICE_FILE.to_vec(), b"UIPipBoyHolotapeStart".to_vec()]
    );
    let by_path = &w.calls(SOUND_BY_FILE_PATH)[0];
    let handle = by_path[1];
    assert_eq!((by_path[0], by_path[3], by_path[4]), (w.audio, 0x105, 0));
    assert_eq!(w.calls(SOUND_SET_VOLUME), [[handle, 0.9f32.to_bits()]]);
    assert_eq!(w.calls(SOUND_LIST_APPEND), [[w.menu + DIALOGUES, handle]]);
    assert_eq!(w.calls(CONVERSATION_CLEAR_LIST), [[conversation]]);
    assert_eq!(*w.freed.borrow(), [conversation]);
    assert_eq!(w.calls(DELETE_FN), [[character, 1]]);
    assert_eq!(
        w.addrs(),
        [
            CHARACTER_CONSTRUCT,
            FORM_SET_TEMPORARY,
            REFR_SET_OBJECT_REFERENCE,
            CONVERSATION_CONSTRUCT,
            CONVERSATION_FIRST_ITEM,
            GET_CURRENT,
            FIRST_RESPONSE,
            GET_CURRENT,
            GET_CURRENT,
            SUBTITLES_ADD,
            TOPIC_INFO_RUN_RESULT,
            SOUND_BY_FILE_PATH,
            SOUND_SET_VOLUME,
            SOUND_LIST_APPEND,
            TOPIC_INFO_RUN_RESULT,
            NEXT_RESPONSE,
            CONVERSATION_CLEAR_LIST,
            DELETE_FN,
            SOUND_BY_EDITOR_NAME,
            SOUND_SET_POSITION,
            SOUND_PLAY,
            FADE_IN_DIALOGUE
        ]
    );
    assert_eq!(w.e.mem.u8(w.menu + PLAYING), 1);
    assert_eq!(w.e.mem.u8(DIALOGUE_FLAG), 1);
}
