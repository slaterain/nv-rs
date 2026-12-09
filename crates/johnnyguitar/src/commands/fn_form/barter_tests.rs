//! Tests of the barter filter's commands, called through their records, read back through
//! [`barter_filter::is_hidden`]. Expectations from 5.28's `Cmd_HideItemBarterEx_Execute`,
//! `Cmd_IsItemBarterHiddenEx_Execute` and `BarterFilter.cpp`.

use super::*;
use crate::test_support::*;

/// A form with id `id`.
fn form(e: &mut Engine, id: u32) -> u32 {
    let f = e.mem.alloc(0x40);
    e.mem.set_u32(f + 0xc, id);
    f
}

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (HIDE_ITEM_BARTER_EX, "HideItemBarterEx"),
        (IS_ITEM_BARTER_HIDDEN_EX, "IsItemBarterHiddenEx"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// HideItemBarterEx: hide adds the vendor's id to the sides the flags leave in, show takes it
/// out (vendor none: drops the item's sets); the result is not written.
#[test]
fn hide_and_show_by_the_flags() {
    let mut e = engine(true);
    let item = form(&mut e, 0x0001_5169);
    let vendor = form(&mut e, 0x0010_4c0c);
    script_ref(&mut e, 1, item);
    script_ref(&mut e, 2, vendor);

    let words = line(&mut e, HIDE_ITEM_BARTER_EX, &[form_arg(1), int(1)]);
    e.mem.set_f64(RESULT, 7.0);
    let execute = e
        .mem
        .u32(nvse::table::record_of(&e, HIDE_ITEM_BARTER_EX) + 0x18);
    e.call(execute, &words);
    assert_eq!(e.mem.f64(RESULT), 7.0, "the result left alone");
    assert_eq!(barter_filter::is_hidden(&e, 0x0001_5169), 3);

    call(&mut e, HIDE_ITEM_BARTER_EX, &[form_arg(1), int(0), int(1)]);
    assert_eq!(barter_filter::is_hidden(&e, 0x0001_5169), 1);
    call(&mut e, HIDE_ITEM_BARTER_EX, &[form_arg(1), int(0)]);
    assert_eq!(barter_filter::is_hidden(&e, 0x0001_5169), 0);

    call(
        &mut e,
        HIDE_ITEM_BARTER_EX,
        &[form_arg(1), int(1), int(2), form_arg(2)],
    );
    assert_eq!(barter_filter::is_hidden(&e, 0x0001_5169), 1);
    // Showing it for the vendor leaves the (now empty) set: still listed.
    call(
        &mut e,
        HIDE_ITEM_BARTER_EX,
        &[form_arg(1), int(0), int(0), form_arg(2)],
    );
    assert_eq!(barter_filter::is_hidden(&e, 0x0001_5169), 1);
}

/// IsItemBarterHiddenEx answers the sides of the second form's id (none: 0), as 5.28 does, not
/// the item's.
#[test]
fn hidden_asks_for_the_second_forms_id() {
    let mut e = engine(true);
    let item = form(&mut e, 0x0001_5169);
    let other = form(&mut e, 0x0000_0abc);
    script_ref(&mut e, 1, item);
    script_ref(&mut e, 2, other);
    barter_filter::add(&mut e, 0x0001_5169, 0, 0);
    barter_filter::add(&mut e, 0x0000_0abc, 1, 0);
    assert_eq!(
        call(
            &mut e,
            IS_ITEM_BARTER_HIDDEN_EX,
            &[form_arg(1), form_arg(2)]
        )
        .1,
        2.0
    );
    assert_eq!(
        call(&mut e, IS_ITEM_BARTER_HIDDEN_EX, &[form_arg(1)]).1,
        0.0
    );
    barter_filter::add(&mut e, 0, 0, 0);
    assert_eq!(
        call(&mut e, IS_ITEM_BARTER_HIDDEN_EX, &[form_arg(1)]).1,
        3.0
    );
}
