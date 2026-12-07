//! Tests of the barber sets: loaded from a form list, set by the barber menu's flags with the
//! player's own hair and head parts, flushed by the race/sex menu's destructor (through its vtable
//! slot) and at a new game or a load, and asked at the race/sex menu's three playable tests'
//! seams. Expectations from 5.28's `RSMBarberHook.cpp` and `JGSetList.hpp`, read through `Allow`
//! as its `IsPlayable` hooks ask it.

use super::*;
use crate::systems::test_forms::{form, list};
use crate::test_support::DATA;
use std::cell::RefCell;
use std::rc::Rc;

const HAIR_ID: u32 = 0x0001_0001;
const OTHER_HAIR_ID: u32 = 0x0001_0002;
const PLAYER_HAIR_ID: u32 = 0x0001_0003;
const PART_ID: u32 = 0x0002_0001;
const PLAYER_PART_IDS: [u32; 2] = [0x0002_0002, 0x0002_0003];
const OTHER_FORM_ID: u32 = 0x0003_0001;
const UNLISTED_ID: u32 = 0x0009_0009;

/// A reference's base (+0x20) and extra data list (+0x44), `BaseExtraList::GetByType` (`00410220`)
/// with `ExtraLeveledCreature`'s type (0x2E), its original base (+0xC) and its template (+0x10):
/// what the player's base is read through.
const REFR_BASE: u32 = 0x20;
const REFR_EXTRA: u32 = 0x44;
const EXTRA_GET_BY_TYPE: u32 = 0x0041_0220;
const EXTRA_LEVELED_CREATURE: u32 = 0x2e;
const EXTRA_ORIGINAL_BASE: u32 = 0xc;
const EXTRA_TEMPLATE: u32 = 0x10;

type Log = Rc<RefCell<Vec<Vec<u32>>>>;

/// An engine with the race/sex menu's vtable slot holding the exe's destructor before the
/// install, xNVSE's table, JohnnyGuitar installed (or not) and the player's global mapped; the
/// extra data lookup (none) and `CreateRaceSexMenu` (logged) stood in.
fn game(installed: bool) -> (Engine, Log) {
    let mut e = Engine::new();
    e.map(DESTRUCTOR_SLOT & !0xfff, 0x1000);
    e.mem.set_u32(DESTRUCTOR_SLOT, RACE_SEX_MENU_DESTRUCTOR);
    e.map(0x0118_e000, 0x9000);
    e.map(DATA, 0x1_0000);
    e.map(PLAYER & !0xfff, 0x1000);
    for at in [0x0047_4cb0u32, 0x0048_3a00, 0x005e_23f0] {
        if !e.is_registered(at) {
            e.register(at, |_, _| Ret::default());
        }
    }
    nvse::table::install(&mut e);
    crate::set_answers_installed(&mut e, installed);
    crate::install(&mut e);
    e.register(EXTRA_GET_BY_TYPE, |_, _| Ret::default());
    let menus = Rc::new(RefCell::new(Vec::new()));
    let log = menus.clone();
    e.register_double(CREATE_RACE_SEX_MENU, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    (e, menus)
}

/// `items` as a `BSSimpleList` whose first node is at `at` (embedded, as a form list's and an
/// NPC's head parts are).
fn embed(e: &mut Engine, at: u32, items: &[u32]) {
    let first = list(e, items);
    e.mem.set_u32(at, e.mem.u32(first));
    e.mem.set_u32(at + 4, e.mem.u32(first + 4));
}

/// A form list of `items`.
fn form_list(e: &mut Engine, items: &[u32]) -> u32 {
    let list = form(e, crate::commands::fn_ui::LIST_VTABLE, 0x55, 0x0004_0001);
    embed(e, list + LIST_ITEMS, items);
    list
}

/// A hair, a head part and another form with the given ids.
fn hair(e: &mut Engine, id: u32) -> u32 {
    form(e, HAIR_VTABLE, 0x0b, id)
}
fn head_part(e: &mut Engine, id: u32) -> u32 {
    form(e, HEAD_PART_VTABLE, 0x56, id)
}

/// The player, its base the given hair (none for 0) and head parts (a null one among them).
fn player(e: &mut Engine, hair_id: u32) -> u32 {
    let player = e.mem.alloc(0x100);
    let base = e.mem.alloc(0x200);
    e.mem.set_u32(player + REFR_BASE, base);
    if hair_id != 0 {
        let h = hair(e, hair_id);
        e.mem.set_u32(base + NPC_HAIR, h);
    }
    let first = head_part(e, PLAYER_PART_IDS[0]);
    let second = head_part(e, PLAYER_PART_IDS[1]);
    embed(e, base + NPC_HEAD_PARTS, &[first, 0, second]);
    e.mem.set_u32(PLAYER, player);
    base
}

/// Installed, the destructor slot answers JohnnyGuitar's routine; not installed, the exe's own
/// stays and the routine is not there.
#[test]
fn the_destructor_slot_needs_the_row() {
    let (e, _) = game(false);
    assert_eq!(e.mem.u32(DESTRUCTOR_SLOT), RACE_SEX_MENU_DESTRUCTOR);
    assert!(!e.is_registered(DESTRUCTOR));
    let (e, _) = game(true);
    assert_eq!(e.mem.u32(DESTRUCTOR_SLOT), DESTRUCTOR);
    assert!(e.is_registered(DESTRUCTOR));
}

/// `Load`: each hair of the list goes to the hair set and each head part to the head part set
/// (black lists: what they hold is not allowed); null items and other forms are passed.
#[test]
fn a_list_loads_its_hairs_and_head_parts() {
    let (mut e, _) = game(true);
    let h = hair(&mut e, HAIR_ID);
    let p = head_part(&mut e, PART_ID);
    let other = form(&mut e, 0x0103_34b4, 0x55, OTHER_FORM_ID);
    let h2 = hair(&mut e, OTHER_HAIR_ID);
    let list = form_list(&mut e, &[h, 0, p, other, h2]);
    load(&mut e, list);
    assert!(!allows(&e, HAIR, HAIR_ID));
    assert!(!allows(&e, HAIR, OTHER_HAIR_ID));
    assert!(allows(&e, HAIR, PART_ID));
    assert!(allows(&e, HAIR, OTHER_FORM_ID));
    assert!(!allows(&e, HEAD_PART, PART_ID));
    assert!(allows(&e, HEAD_PART, HAIR_ID));
    assert!(allows(&e, HEAD_PART, OTHER_FORM_ID));
}

/// `ShowMenu` with no flags: both sets black lists, the player's hair and head parts taken out of
/// them (allowed), the loaded others kept out; the menu opened in mode 2.
#[test]
fn black_lists_let_the_players_own_through() {
    let (mut e, menus) = game(true);
    player(&mut e, PLAYER_HAIR_ID);
    let h = hair(&mut e, HAIR_ID);
    let ph = hair(&mut e, PLAYER_HAIR_ID);
    let pp = head_part(&mut e, PLAYER_PART_IDS[1]);
    let p = head_part(&mut e, PART_ID);
    let list = form_list(&mut e, &[h, ph, pp, p]);
    load(&mut e, list);
    show_menu(&mut e, 0);
    assert!(!allows(&e, HAIR, HAIR_ID));
    assert!(allows(&e, HAIR, PLAYER_HAIR_ID));
    assert!(!allows(&e, HEAD_PART, PART_ID));
    assert!(allows(&e, HEAD_PART, PLAYER_PART_IDS[1]));
    assert!(allows(&e, HEAD_PART, UNLISTED_ID));
    assert_eq!(menus.borrow().as_slice(), &[vec![BARBER_MODE]]);
}

/// `ShowMenu` with a set's flag: that set a white list holding the loaded ids and the player's
/// own (nothing else allowed); the other set a black list.
#[test]
fn white_lists_hold_the_players_own() {
    let (mut e, menus) = game(true);
    player(&mut e, PLAYER_HAIR_ID);
    let h = hair(&mut e, HAIR_ID);
    let list = form_list(&mut e, &[h]);
    load(&mut e, list);
    show_menu(&mut e, WHITE_LIST_HAIR);
    assert!(allows(&e, HAIR, HAIR_ID));
    assert!(allows(&e, HAIR, PLAYER_HAIR_ID));
    assert!(!allows(&e, HAIR, UNLISTED_ID));
    assert!(allows(&e, HEAD_PART, UNLISTED_ID));

    reset(&mut e);
    let p = head_part(&mut e, PART_ID);
    let list = form_list(&mut e, &[p]);
    load(&mut e, list);
    show_menu(&mut e, WHITE_LIST_HEAD_PART);
    assert!(allows(&e, HEAD_PART, PART_ID));
    assert!(allows(&e, HEAD_PART, PLAYER_PART_IDS[0]));
    assert!(allows(&e, HEAD_PART, PLAYER_PART_IDS[1]));
    assert!(!allows(&e, HEAD_PART, UNLISTED_ID));
    assert!(allows(&e, HAIR, UNLISTED_ID));
    assert_eq!(menus.borrow().len(), 2);
}

/// A leveled creature's template (its `ExtraLeveledCreature`'s `pTemplate`, as `GetActorBase`
/// reads it) is the base whose hair counts, not its original base.
#[test]
fn a_leveled_template_is_the_base() {
    let (mut e, _) = game(true);
    player(&mut e, PLAYER_HAIR_ID);
    let template = e.mem.alloc(0x200);
    let own = hair(&mut e, OTHER_HAIR_ID);
    e.mem.set_u32(template + NPC_HAIR, own);
    embed(&mut e, template + NPC_HEAD_PARTS, &[]);
    let player = e.mem.u32(PLAYER);
    let extra = e.mem.alloc(0x14);
    e.mem
        .set_u32(extra + EXTRA_ORIGINAL_BASE, e.mem.u32(player + REFR_BASE));
    e.mem.set_u32(extra + EXTRA_TEMPLATE, template);
    e.register_double(EXTRA_GET_BY_TYPE, move |_, a| {
        assert_eq!(
            a.to_vec(),
            vec![player + REFR_EXTRA, EXTRA_LEVELED_CREATURE]
        );
        extra.into_ret()
    });
    show_menu(&mut e, WHITE_LIST_HAIR);
    assert!(allows(&e, HAIR, OTHER_HAIR_ID));
    assert!(!allows(&e, HAIR, PLAYER_HAIR_ID));
}

/// Without a player, or a base without hair, the flags are still set and the menu opens; no id
/// of the missing hair is added.
#[test]
fn no_player_or_hair_still_sets_the_flags() {
    let (mut e, menus) = game(true);
    show_menu(&mut e, WHITE_LIST_HAIR | WHITE_LIST_HEAD_PART);
    assert!(!allows(&e, HAIR, PLAYER_HAIR_ID));
    assert!(!allows(&e, HEAD_PART, PLAYER_PART_IDS[0]));
    reset(&mut e);
    player(&mut e, 0);
    show_menu(&mut e, WHITE_LIST_HAIR | WHITE_LIST_HEAD_PART);
    assert!(!allows(&e, HAIR, 0));
    assert!(allows(&e, HEAD_PART, PLAYER_PART_IDS[0]));
    assert_eq!(menus.borrow().len(), 2);
}

/// The menu's destructor through its slot: the exe's own (the menu and the free flag; its answer
/// passed back) runs first, with the sets still as they were, then both sets are flushed.
#[test]
fn the_destructor_runs_the_games_then_flushes() {
    let (mut e, _) = game(true);
    player(&mut e, PLAYER_HAIR_ID);
    show_menu(&mut e, WHITE_LIST_HAIR | WHITE_LIST_HEAD_PART);
    let calls = Rc::new(RefCell::new(Vec::new()));
    let log = calls.clone();
    e.register_double(RACE_SEX_MENU_DESTRUCTOR, move |e, a| {
        log.borrow_mut()
            .push((a.to_vec(), allows(e, HAIR, UNLISTED_ID)));
        a[0].into_ret()
    });
    let menu = e.mem.alloc(0x100);
    let slot = e.mem.u32(DESTRUCTOR_SLOT);
    assert_eq!(e.call(slot, &[menu, 1]).u32(), menu);
    assert_eq!(calls.borrow().as_slice(), &[(vec![menu, 1], false)]);
    assert!(allows(&e, HAIR, UNLISTED_ID));
    assert!(allows(&e, HAIR, PLAYER_HAIR_ID));
    assert!(allows(&e, HEAD_PART, PLAYER_PART_IDS[0]));
}

/// A new game and a load about to start flush both sets.
#[test]
fn a_new_game_or_a_load_flushes_the_sets() {
    let (mut e, _) = game(true);
    player(&mut e, PLAYER_HAIR_ID);
    for kind in [
        nvse::plugins::msg::NEW_GAME,
        nvse::plugins::msg::PRE_LOAD_GAME,
    ] {
        show_menu(&mut e, WHITE_LIST_HAIR | WHITE_LIST_HEAD_PART);
        assert!(!allows(&e, HAIR, UNLISTED_ID));
        crate::systems::on_message(&mut e, kind);
        assert!(allows(&e, HAIR, UNLISTED_ID));
        assert!(allows(&e, HEAD_PART, UNLISTED_ID));
    }
}

/// The race/sex menu's three seams: the head part test's, then the two hair tests'.
fn every_site() -> [u32; 3] {
    [
        HEAD_PART_SITE.addr(),
        HAIR_SITES[0].addr(),
        HAIR_SITES[1].addr(),
    ]
}

/// Not installed, no seam has a handler (the menu's own tests run); installed, each is
/// JohnnyGuitar's.
#[test]
fn the_menu_seams_need_the_row() {
    let (mut e, _) = game(false);
    let h = hair(&mut e, HAIR_ID);
    for at in every_site() {
        assert!(e.site_owners(at).is_empty(), "{at:08x}");
        assert_eq!(e.site(at, &[h]), None, "{at:08x}");
    }
    let (e, _) = game(true);
    for at in every_site() {
        assert_eq!(e.site_owners(at), vec![Owner::JohnnyGuitar], "{at:08x}");
    }
}

/// Both sets empty black lists (as they start, and as a flush leaves them): every hair and head
/// part is left to the game's own test at every seam.
#[test]
fn empty_sets_leave_the_games_test() {
    let (mut e, _) = game(true);
    let h = hair(&mut e, HAIR_ID);
    let p = head_part(&mut e, PART_ID);
    for at in every_site() {
        for form in [h, p] {
            assert_eq!(e.site(at, &[form]), None, "{at:08x}");
        }
    }
}

/// Black lists: a loaded hair is not playable at either hair seam and a loaded head part not at
/// the head part seam; the player's own and the unlisted are left to the game's test, and a set
/// is asked only at its own seams.
#[test]
fn black_lists_hide_their_forms_at_the_seams() {
    let (mut e, _) = game(true);
    player(&mut e, PLAYER_HAIR_ID);
    let h = hair(&mut e, HAIR_ID);
    let ph = hair(&mut e, PLAYER_HAIR_ID);
    let other = hair(&mut e, OTHER_HAIR_ID);
    let p = head_part(&mut e, PART_ID);
    let pp = head_part(&mut e, PLAYER_PART_IDS[0]);
    let list = form_list(&mut e, &[h, ph, p, pp]);
    load(&mut e, list);
    show_menu(&mut e, 0);
    for slot in HAIR_SITES {
        let at = slot.addr();
        assert_eq!(e.site(at, &[h]), Some(0), "{at:08x}");
        assert_eq!(e.site(at, &[ph]), None, "{at:08x}");
        assert_eq!(e.site(at, &[other]), None, "{at:08x}");
        assert_eq!(e.site(at, &[p]), None, "{at:08x}");
    }
    let at = HEAD_PART_SITE.addr();
    assert_eq!(e.site(at, &[p]), Some(0));
    assert_eq!(e.site(at, &[pp]), None);
    assert_eq!(e.site(at, &[h]), None);
}

/// White lists: only the loaded forms and the player's own are left to the game's test, every
/// other is not playable (a null form, which the exe never tests, is left alone); after the
/// menu's flush every form is the game's again.
#[test]
fn white_lists_hide_every_other_form_at_the_seams() {
    let (mut e, _) = game(true);
    player(&mut e, PLAYER_HAIR_ID);
    let h = hair(&mut e, HAIR_ID);
    let ph = hair(&mut e, PLAYER_HAIR_ID);
    let other = hair(&mut e, OTHER_HAIR_ID);
    let p = head_part(&mut e, PART_ID);
    let pp = head_part(&mut e, PLAYER_PART_IDS[1]);
    let unlisted = head_part(&mut e, UNLISTED_ID);
    let list = form_list(&mut e, &[h, p]);
    load(&mut e, list);
    show_menu(&mut e, WHITE_LIST_HAIR | WHITE_LIST_HEAD_PART);
    for slot in HAIR_SITES {
        let at = slot.addr();
        assert_eq!(e.site(at, &[h]), None, "{at:08x}");
        assert_eq!(e.site(at, &[ph]), None, "{at:08x}");
        assert_eq!(e.site(at, &[other]), Some(0), "{at:08x}");
        assert_eq!(e.site(at, &[0]), None, "{at:08x}");
    }
    let at = HEAD_PART_SITE.addr();
    assert_eq!(e.site(at, &[p]), None);
    assert_eq!(e.site(at, &[pp]), None);
    assert_eq!(e.site(at, &[unlisted]), Some(0));
    reset(&mut e);
    assert_eq!(e.site(HAIR_SITES[0].addr(), &[other]), None);
    assert_eq!(e.site(at, &[unlisted]), None);
}
