//! Tests of `fn_ui`'s commands, called through their records.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{call, int, s};
use std::cell::RefCell;
use std::rc::Rc;

/// The opcodes are their slots' commands.
#[test]
fn the_opcodes_are_their_slots() {
    let name = |op| crate::table::slot(op).unwrap().name;
    assert_eq!(name(SET_CUSTOM_MAP_MARKER_ICON), "SetCustomMapMarkerIcon");
    assert_eq!(
        name(SET_CUSTOM_REPUTATION_CHANGE_ICON),
        "SetCustomReputationChangeIcon"
    );
}

/// A reference whose base is `base`, with `ExtraMapMarker` (its presence bit) or without.
fn reference(e: &mut Engine, id: u32, base: u32, has_marker_data: bool) -> u32 {
    let vtable = class(e, true, false);
    let reference = form(e, vtable, 0x3a, id);
    e.mem.set_u32(reference + REFR_BASE, base);
    if has_marker_data {
        e.mem.set_u8(reference + EXTRA_PRESENCE + 5, 0x10);
    }
    reference
}

/// An engine with the first marker kind's default icon, and a map marker static (form id 0x10).
fn marker_engine() -> (Engine, u32) {
    let (mut e, _) = engine(true);
    let other = class(&mut e, false, false);
    let marker_static = form(&mut e, other, 0x20, MAP_MARKER_ID);
    e.mem.set_u32(0x011a_0404, 0x0107_5100);
    (e, marker_static)
}

/// SetCustomMapMarkerIcon on a map marker: its icon is the path, echoed in console mode
/// (`ConsoleManager::Print` with the form id and the path); the result is left alone.
#[test]
fn a_map_marker_takes_its_icon() {
    let (mut e, marker_static) = marker_engine();
    let marker = reference(&mut e, 0x0010_0001, marker_static, true);
    refs(&mut e, &[marker]);
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let (id, text) = (e.mem.u32(a[2]), e.mem.u32(a[2] + 4));
        p.borrow_mut()
            .push((a[0], e.mem.cstr(a[1]), id, e.mem.cstr(text)));
        Ret::default()
    });
    let (ok, result) = call(
        &mut e,
        SET_CUSTOM_MAP_MARKER_ICON,
        &[r(1), s(b"interface\\icons\\x.dds")],
    );
    assert_eq!((ok, result), (1, 0.0));
    let icon = marker_icons::icon(&mut e, marker, 0);
    assert_eq!(text(&e, icon), b"interface\\icons\\x.dds");
    assert_eq!(
        printed.borrow().as_slice(),
        &[(
            console,
            b"SetCustomMapMarkerIcon >> %u, %s".to_vec(),
            0x0010_0001,
            b"interface\\icons\\x.dds".to_vec()
        )]
    );
}

/// SetCustomMapMarkerIcon on a form list: each map marker in it (past a null item) takes the
/// path; a reference without marker data, or whose base's form id is not 0x10, in the list or
/// named, keeps the game's icon.
#[test]
fn a_form_lists_map_markers_take_the_icon() {
    let (mut e, marker_static) = marker_engine();
    let other = class(&mut e, false, false);
    let not_marker = form(&mut e, other, 0x20, 0x0000_0011);
    let first = reference(&mut e, 0x0010_0001, marker_static, true);
    let plain = reference(&mut e, 0x0010_0002, marker_static, false);
    let last = reference(&mut e, 0x0010_0003, marker_static, true);
    let other_base = reference(&mut e, 0x0010_0005, not_marker, true);
    let items = list(&mut e, &[first, 0, plain, other_base, last]);
    let markers = form(&mut e, LIST_VTABLE, 0x55, 0x0010_0004);
    e.mem.set_u32(markers + LIST_ITEMS, e.mem.u32(items));
    e.mem
        .set_u32(markers + LIST_ITEMS + 4, e.mem.u32(items + 4));
    refs(&mut e, &[markers, plain, other_base]);
    call(&mut e, SET_CUSTOM_MAP_MARKER_ICON, &[r(1), s(b"a.dds")]);
    for marker in [first, last] {
        let icon = marker_icons::icon(&mut e, marker, 0);
        assert_eq!(text(&e, icon), b"a.dds");
    }
    for kept in [plain, other_base] {
        assert_eq!(marker_icons::icon(&mut e, kept, 0), 0x0107_5100);
    }
    call(&mut e, SET_CUSTOM_MAP_MARKER_ICON, &[r(2), s(b"b.dds")]);
    call(&mut e, SET_CUSTOM_MAP_MARKER_ICON, &[r(3), s(b"b.dds")]);
    for kept in [plain, other_base] {
        assert_eq!(marker_icons::icon(&mut e, kept, 0), 0x0107_5100);
    }
}

/// SetCustomReputationChangeIcon: tiers 1 to 4 set as given and answer 1, an empty path reads as
/// none; another tier or another form answers 0 and sets nothing. Read through the change
/// messages' seam: `sRepPositiveGainIcon` very happy, any other setting in pain.
#[test]
fn a_reputation_takes_its_tiers_icon() {
    let (mut e, _) = engine(true);
    let reputation = form(&mut e, REPUTATION_VTABLE, 0x68, 0x0010_0010);
    let other = class(&mut e, false, false);
    let faction = form(&mut e, other, 0x08, 0x0010_0011);
    refs(&mut e, &[reputation, faction]);
    let very_happy = |e: &mut Engine, form: u32| e.site(0x0061_5855, &[form, 0x011c_bd5c]);
    let in_pain = |e: &mut Engine, form: u32| e.site(0x0061_5855, &[form, 0x011c_0000]);
    let op = SET_CUSTOM_REPUTATION_CHANGE_ICON;
    let (_, result) = call(&mut e, op, &[r(1), int(4), s(b"Rep\\Happy.DDS")]);
    assert_eq!(result, 1.0);
    let path = very_happy(&mut e, reputation).unwrap();
    assert_eq!(text(&e, path), b"Rep\\Happy.DDS");
    assert_eq!(in_pain(&mut e, reputation), None);
    let (_, result) = call(&mut e, op, &[r(1), int(1), s(b"pain.dds")]);
    assert_eq!(result, 1.0);
    let path = in_pain(&mut e, reputation).unwrap();
    assert_eq!(text(&e, path), b"pain.dds");
    for tier in [0, 5, -1] {
        let (_, result) = call(&mut e, op, &[r(1), int(tier), s(b"x.dds")]);
        assert_eq!(result, 0.0, "{tier}");
    }
    let (_, result) = call(&mut e, op, &[r(2), int(1), s(b"x.dds")]);
    assert_eq!(result, 0.0);
    assert_eq!(in_pain(&mut e, faction), None);
    let (_, result) = call(&mut e, op, &[r(1), int(4), s(b"")]);
    assert_eq!(result, 1.0);
    assert_eq!(very_happy(&mut e, reputation), None);
}
