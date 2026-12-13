//! Tests of the quest update sounds at their seam, as `HUDMainMenu::UpdateQuestText` asks it:
//! each queued notice plays the handle, replaced first by the sound set for its kind.
//! Expectations from 5.28's `ExtraUISounds.cpp`.

use super::*;
use crate::systems::test_forms::{engine, form};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<Vec<u32>>>>;

/// The sound id the audio stand-in gives a sound of `id`.
fn handle_id(id: u32) -> u32 {
    id + 0x100
}

/// JohnnyGuitar installed (or not) with the queue's page mapped, the audio at `0x11F6D98`, its
/// `GetSoundHandleByFormID` filling the handle (the id from the form id, assumed, state 7) and
/// `Play` stood in, each logged (the play with the handle's id at the time).
fn game(installed: bool) -> (Engine, Log, Log) {
    let (mut e, _) = engine(installed);
    e.map(QUEUE & !0xfff, 0x1000);
    let audio = e.mem.alloc(0x40);
    e.mem.set_u32(AUDIO, audio);
    let made = Rc::new(RefCell::new(Vec::new()));
    let log = made.clone();
    e.register_double(HANDLE_BY_FORM_ID, move |e, a| {
        log.borrow_mut().push(a.to_vec());
        e.mem.set_u32(a[1], handle_id(a[2]));
        e.mem.set_u8(a[1] + HANDLE_ASSUME_SUCCESS, 1);
        e.mem.set_u32(a[1] + HANDLE_STATE, 7);
        Ret::default()
    });
    let played = Rc::new(RefCell::new(Vec::new()));
    let log = played.clone();
    e.register_double(PLAY, move |e, a| {
        log.borrow_mut().push(vec![a[0], a[1], e.mem.u32(a[0])]);
        Ret::default()
    });
    (e, made, played)
}

/// The queue holding notices of `kinds` (its first node embedded at `0x11D970C`).
fn queue(e: &mut Engine, kinds: &[u32]) {
    let mut node = QUEUE;
    for (i, &kind) in kinds.iter().enumerate() {
        let notice = e.mem.alloc(0x230);
        e.mem.set_u32(notice + UPDATE_TYPE, kind);
        e.mem.set_u32(node, notice);
        let next = if i + 1 < kinds.len() {
            e.mem.alloc(8)
        } else {
            0
        };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
}

/// A handle as the game made it (id 0x55, not assumed, state 2).
fn handle(e: &mut Engine) -> u32 {
    let handle = e.mem.alloc(HANDLE_SIZE);
    e.mem.set_u32(handle, 0x55);
    e.mem.set_u32(handle + HANDLE_STATE, 2);
    handle
}

/// A sound of id `id`.
fn sound(e: &mut Engine, id: u32) -> u32 {
    form(e, 0x0104_4ffc, 0x0d, id)
}

/// Not installed: the seam has no handler (the game's own play runs), while the sounds can still
/// be set.
#[test]
fn not_installed_the_play_is_the_games() {
    let (mut e, made, played) = game(false);
    let s = sound(&mut e, 0x0001_0001);
    set(&mut e, s, QUEST_NEW);
    assert_eq!(get(&e, QUEST_NEW), s);
    queue(&mut e, &[0]);
    let h = handle(&mut e);
    assert!(e.site_owners(SITE.addr()).is_empty());
    assert_eq!(e.site(SITE.addr(), &[h, 0]), None);
    assert!(made.borrow().is_empty());
    assert!(played.borrow().is_empty());
}

/// Installed with no sound set: the handle plays as the game made it, once per queued notice, and
/// the game's own play is not made (an answer).
#[test]
fn with_no_sound_set_each_notice_plays_the_games_handle() {
    let (mut e, made, played) = game(true);
    assert_eq!(e.site_owners(SITE.addr()), vec![Owner::JohnnyGuitar]);
    queue(&mut e, &[0, 3]);
    let h = handle(&mut e);
    assert!(e.site(SITE.addr(), &[h, 0]).is_some());
    assert!(made.borrow().is_empty());
    assert_eq!(
        played.borrow().as_slice(),
        &[vec![h, 0, 0x55], vec![h, 0, 0x55]]
    );
    assert_eq!(e.mem.u32(h + HANDLE_STATE), 2);
}

/// Installed with sounds set: each notice's kind picks its sound (new quest for `QuestAdded`,
/// completed, failed, location discovered), whose new handle (flags 0x121) replaces the old one,
/// all three fields, before the play; a kind without a sound plays the handle as it stands.
#[test]
fn each_notice_plays_the_sound_set_for_its_kind() {
    let (mut e, made, played) = game(true);
    let new = sound(&mut e, 0x0001_0002);
    let completed = sound(&mut e, 0x0001_0003);
    let discovered = sound(&mut e, 0x0001_0004);
    set(&mut e, new, QUEST_NEW);
    set(&mut e, completed, QUEST_COMPLETED);
    set(&mut e, discovered, LOCATION_DISCOVERED);
    queue(&mut e, &[0, 2, 1, 3]);
    let h = handle(&mut e);
    assert!(e.site(SITE.addr(), &[h, 0]).is_some());
    let audio = e.mem.u32(AUDIO);
    let made = made.borrow();
    assert_eq!(made.len(), 3);
    for (call, id) in made.iter().zip([0x0001_0002, 0x0001_0003, 0x0001_0004]) {
        assert_eq!((call[0], call[2], call[3]), (audio, id, 0x121));
    }
    let ids: Vec<u32> = played.borrow().iter().map(|p| p[2]).collect();
    assert_eq!(
        ids,
        [
            handle_id(0x0001_0002),
            handle_id(0x0001_0002),
            handle_id(0x0001_0003),
            handle_id(0x0001_0004),
        ]
    );
    assert_eq!(e.mem.u8(h + HANDLE_ASSUME_SUCCESS), 1);
    assert_eq!(e.mem.u32(h + HANDLE_STATE), 7);
}

/// The failed-quest sound answers a `QuestFailed` notice; a kind outside 1 to 4 sets nothing.
#[test]
fn the_failed_sound_answers_a_failed_quest() {
    let (mut e, made, played) = game(true);
    let failed = sound(&mut e, 0x0001_0005);
    set(&mut e, failed, QUEST_FAILED);
    set(&mut e, failed, 0);
    set(&mut e, failed, 5);
    assert_eq!(get(&e, 0), 0);
    assert_eq!(get(&e, 5), 0);
    queue(&mut e, &[2]);
    let h = handle(&mut e);
    e.site(SITE.addr(), &[h, 0]);
    assert_eq!(made.borrow()[0][2], 0x0001_0005);
    assert_eq!(
        played.borrow().as_slice(),
        &[vec![h, 0, handle_id(0x0001_0005)]]
    );
}
