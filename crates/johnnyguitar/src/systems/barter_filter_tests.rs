//! Tests of the barter filter at its seams and through its filters, as the barter menu's
//! translation pushes and calls them; the game's own filter (`007304B0`) a stand-in that hides the
//! items whose `ItemChange` word +0xC is set. Expectations from 5.28's `BarterFilter.cpp`.

use super::*;
use crate::test_support::engine;

const ITEM_ID: u32 = 0x0001_5169;
const MERCHANT_ID: u32 = 0x0010_4c0c;
const MERCHANT_BASE_ID: u32 = 0x0010_4c0b;
const PLAYER_ID: u32 = 0x14;

/// An engine with JohnnyGuitar installed (or not), the barter menu's and the player's globals
/// mapped, the game's filter stood in.
fn game(installed: bool) -> Engine {
    let mut e = engine(installed);
    e.map(0x011d_8000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.register(FILTER_MODE_FUNC, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e
}

/// A form with id `id` (and `base` at +0x20).
fn form(e: &mut Engine, id: u32, base: u32) -> u32 {
    let f = e.mem.alloc(0x40);
    e.mem.set_u32(f + FORM_ID, id);
    e.mem.set_u32(f + REFR_BASE, base);
    f
}

/// An open barter menu with a merchant, the player, and an `ItemChange` of the item: answered.
fn barter(e: &mut Engine) -> u32 {
    let base = form(e, MERCHANT_BASE_ID, 0);
    let merchant = form(e, MERCHANT_ID, base);
    let menu = e.mem.alloc(0x120);
    e.mem.set_u32(menu + MERCHANT_REF, merchant);
    e.mem.set_u32(BARTER_MENU, menu);
    let player = form(e, PLAYER_ID, 0);
    e.mem.set_u32(PLAYER, player);
    let object = form(e, ITEM_ID, 0);
    let item = e.mem.alloc(0x10);
    e.mem.set_u32(item + ITEM_OBJECT, object);
    item
}

fn hides(e: &mut Engine, filter: u32, item: u32) -> bool {
    e.call(filter, &args![item]).bool()
}

/// Installed: each push answers JohnnyGuitar's filter for its side; not installed, none answers
/// (the game's filter is pushed).
#[test]
fn the_pushes_answer_the_sides_filters() {
    let mut e = game(true);
    for slot in LEFT_SITES {
        assert_eq!(e.site(slot.addr(), &[FILTER_MODE_FUNC]), Some(LEFT_FILTER));
    }
    for slot in RIGHT_SITES {
        assert_eq!(e.site(slot.addr(), &[FILTER_MODE_FUNC]), Some(RIGHT_FILTER));
    }
    let mut e = game(false);
    for slot in SITES {
        assert_eq!(e.site(slot.addr(), &[FILTER_MODE_FUNC]), None);
    }
}

/// An item with a set is hidden on its side when the set holds the merchant, the merchant's base,
/// 0 or the player; the flags leave a side alone; the game's own answer to hide stays.
#[test]
fn a_set_hides_the_item_for_its_vendors() {
    let mut e = game(true);
    let item = barter(&mut e);
    assert!(!hides(&mut e, LEFT_FILTER, item));
    for vendor in [MERCHANT_ID, MERCHANT_BASE_ID, 0, PLAYER_ID] {
        reset(&mut e);
        add(&mut e, ITEM_ID, 0, vendor);
        assert!(hides(&mut e, LEFT_FILTER, item), "{vendor:x}");
        assert!(hides(&mut e, RIGHT_FILTER, item), "{vendor:x}");
    }
    reset(&mut e);
    add(&mut e, ITEM_ID, 0, 0x99);
    assert!(!hides(&mut e, LEFT_FILTER, item), "another vendor");
    reset(&mut e);
    add(&mut e, ITEM_ID, NOT_LEFT, MERCHANT_ID);
    assert!(!hides(&mut e, LEFT_FILTER, item));
    assert!(hides(&mut e, RIGHT_FILTER, item));
    reset(&mut e);
    add(&mut e, ITEM_ID, NOT_RIGHT, MERCHANT_ID);
    assert!(hides(&mut e, LEFT_FILTER, item));
    assert!(!hides(&mut e, RIGHT_FILTER, item));
    // The game's own filter hides it: hidden whatever the sets.
    reset(&mut e);
    e.mem.set_u32(item + 0xc, 1);
    assert!(hides(&mut e, LEFT_FILTER, item));
    assert!(hides(&mut e, RIGHT_FILTER, item));
}

/// Without a barter menu, a merchant or (on the left) the player, the game's answer stands.
#[test]
fn no_menu_no_merchant_the_games_answer() {
    let mut e = game(true);
    let item = barter(&mut e);
    add(&mut e, ITEM_ID, 0, 0);
    let menu = e.mem.u32(BARTER_MENU);
    e.mem.set_u32(PLAYER, 0);
    assert!(!hides(&mut e, LEFT_FILTER, item));
    assert!(
        hides(&mut e, RIGHT_FILTER, item),
        "the right side does not need the player"
    );
    e.mem.set_u32(menu + MERCHANT_REF, 0);
    assert!(!hides(&mut e, RIGHT_FILTER, item));
    e.mem.set_u32(BARTER_MENU, 0);
    assert!(!hides(&mut e, RIGHT_FILTER, item));
}

/// A removal takes the vendor out (the set stays, a white list: nothing allowed); a removal of
/// vendor 0 drops the item's set. `is_hidden` answers which sides have a set (bit 0 left, bit 1
/// right).
#[test]
fn removal_and_the_sides_asked() {
    let mut e = game(true);
    let item = barter(&mut e);
    add(&mut e, ITEM_ID, 0, MERCHANT_ID);
    assert_eq!(is_hidden(&e, ITEM_ID), 3);
    remove(&mut e, ITEM_ID, 0, MERCHANT_ID);
    assert!(!hides(&mut e, LEFT_FILTER, item));
    assert_eq!(is_hidden(&e, ITEM_ID), 3, "the empty sets stay");
    remove(&mut e, ITEM_ID, NOT_RIGHT, 0);
    assert_eq!(is_hidden(&e, ITEM_ID), 2);
    remove(&mut e, ITEM_ID, 0, 0);
    assert_eq!(is_hidden(&e, ITEM_ID), 0);
    add(&mut e, ITEM_ID, NOT_LEFT, 0);
    assert_eq!(is_hidden(&e, ITEM_ID), 2);
}

/// A new game and a load about to start clear both sides.
#[test]
fn a_new_game_or_a_load_clears_the_sets() {
    let mut e = game(true);
    for kind in [
        nvse::plugins::msg::NEW_GAME,
        nvse::plugins::msg::PRE_LOAD_GAME,
    ] {
        add(&mut e, ITEM_ID, 0, 0);
        crate::systems::on_message(&mut e, kind);
        assert_eq!(is_hidden(&e, ITEM_ID), 0);
    }
}
