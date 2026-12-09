//! Tests of `map`'s commands, called through their records on memory built in the test.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{line, s, RESULT};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// What the harness leaves in the result before a call, to show a command that leaves it alone.
const UNTOUCHED: f64 = 7.0;

/// What the console printed: the format and the text its `%s` took.
type Printed = Rc<RefCell<Vec<(Vec<u8>, Vec<u8>)>>>;

/// Calls `opcode` as the reference `this` (0: none) with `UNTOUCHED` in the result: the result
/// after it.
fn run(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> f64 {
    let mut words = line(e, opcode, args);
    words[2] = this;
    e.mem.set_f64(RESULT, UNTOUCHED);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// Console mode on, each print's format and the text of its first argument kept.
fn capture_console(e: &mut Engine) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let text = e.mem.u32(a[2]);
        p.borrow_mut().push((e.mem.cstr(a[1]), e.mem.cstr(text)));
        Ret::default()
    });
    printed
}

/// The string a string command answered.
fn text_of(e: &Engine, result: f64) -> Vec<u8> {
    nvse::vars::string(e, result as u32).expect("a string")
}

/// `text` and its 0 in game memory.
fn guest_text(e: &mut Engine, text: &[u8]) -> u32 {
    let at = e.mem.alloc(text.len() as u32 + 1);
    e.mem.write(at, text);
    e.mem.set_u8(at + text.len() as u32, 0);
    at
}

/// The opcodes of the commands built here are their 5.28 slots'.
#[test]
fn the_opcodes_are_their_slots() {
    let name = |op| crate::table::slot(op).unwrap().name;
    assert_eq!(name(GET_WORLD_SPACE_MAP_TEXTURE), "GetWorldSpaceMapTexture");
    assert_eq!(name(GET_CUSTOM_MAP_MARKER), "GetCustomMapMarker");
    assert_eq!(name(SET_WORLD_SPACE_MAP_TEXTURE), "SetWorldSpaceMapTexture");
    assert_eq!(name(GET_CUSTOM_MAP_MARKER_ICON), "GetCustomMapMarkerIcon");
}

/// GetCustomMapMarker: `0077A400` on the player (the singleton's word) answers the marker, whose
/// form id is the result's low word (the high word 0); no marker: the result 0.
#[test]
fn the_custom_map_marker_is_the_form_result() {
    let (mut e, _) = engine(true);
    if !e.mem.is_mapped(PLAYER & !0xfff) {
        e.map(PLAYER & !0xfff, 0x1000);
    }
    let player = e.mem.alloc(0x800);
    e.mem.set_u32(PLAYER, player);
    let other = class(&mut e, true, false);
    let marker = form(&mut e, other, 0x3a, 0x0010_0042);
    let answer = Rc::new(Cell::new(marker));
    let asked = Rc::new(RefCell::new(Vec::new()));
    let (an, log) = (answer.clone(), asked.clone());
    e.register_double(PLAYER_MARKER_REFERENCE, move |_, a| {
        log.borrow_mut().push(a[0]);
        an.get().into_ret()
    });
    let result = run(&mut e, GET_CUSTOM_MAP_MARKER, 0, &[]);
    assert_eq!(result.to_bits(), 0x0010_0042);
    answer.set(0);
    assert_eq!(run(&mut e, GET_CUSTOM_MAP_MARKER, 0, &[]), 0.0);
    assert_eq!(asked.borrow().as_slice(), &[player, player]);
}

/// SetWorldSpaceMapTexture: the game's `BSStringT::Set` on the world space's texture name
/// (+0x28) with the path and a capacity of 0, an empty path too; the result 1. Another form: the
/// result 0, nothing set.
#[test]
fn a_world_spaces_map_texture_is_set() {
    let (mut e, _) = engine(true);
    let set = Rc::new(RefCell::new(Vec::new()));
    let log = set.clone();
    e.register_double(STRING_SET, move |e, a| {
        log.borrow_mut().push((a[0], e.mem.cstr(a[1]), a[2]));
        Ret::default()
    });
    let space = form(&mut e, VTBL_WORLDSPACE, 0x41, 0x0010_0050);
    let other = class(&mut e, false, false);
    let cell = form(&mut e, other, 0x39, 0x0010_0051);
    refs(&mut e, &[space, cell]);
    let op = SET_WORLD_SPACE_MAP_TEXTURE;
    assert_eq!(run(&mut e, op, 0, &[r(1), s(b"Interface\\Map.dds")]), 1.0);
    assert_eq!(run(&mut e, op, 0, &[r(1), s(b"")]), 1.0);
    assert_eq!(run(&mut e, op, 0, &[r(2), s(b"x.dds")]), 0.0);
    assert_eq!(
        set.borrow().as_slice(),
        &[
            (space + 0x28, b"Interface\\Map.dds".to_vec(), 0),
            (space + 0x28, Vec::new(), 0)
        ]
    );
}

/// GetWorldSpaceMapTexture: the texture name's text as the string result, echoed in console mode;
/// a length of 0xFFFF counts the text itself; a length with no text answers "". A length of 0 or
/// another form: the result 0, no echo.
#[test]
fn a_world_spaces_map_texture_is_read() {
    let (mut e, _) = engine(true);
    let printed = capture_console(&mut e);
    let space = form(&mut e, VTBL_WORLDSPACE, 0x41, 0x0010_0050);
    let other = class(&mut e, false, false);
    let cell = form(&mut e, other, 0x39, 0x0010_0051);
    let name = space + 0x28;
    let path = guest_text(&mut e, b"Interface\\WorldMap.dds");
    e.mem.set_u32(name, path);
    e.mem.set_u16(name + 4, 22);
    e.mem.set_u32(cell + 0x28, path);
    e.mem.set_u16(cell + 0x2c, 22);
    refs(&mut e, &[space, cell]);
    let op = GET_WORLD_SPACE_MAP_TEXTURE;
    let result = run(&mut e, op, 0, &[r(1)]);
    assert_eq!(text_of(&e, result), b"Interface\\WorldMap.dds");
    e.mem.set_u16(name + 4, 0xffff);
    let result = run(&mut e, op, 0, &[r(1)]);
    assert_eq!(text_of(&e, result), b"Interface\\WorldMap.dds");
    e.mem.set_u32(name, 0);
    e.mem.set_u16(name + 4, 3);
    let result = run(&mut e, op, 0, &[r(1)]);
    assert_eq!(text_of(&e, result), b"");
    assert_eq!(
        printed.borrow().as_slice(),
        &[
            (
                b"GetWorldSpaceMapTexture >> %s".to_vec(),
                b"Interface\\WorldMap.dds".to_vec()
            ),
            (
                b"GetWorldSpaceMapTexture >> %s".to_vec(),
                b"Interface\\WorldMap.dds".to_vec()
            ),
            (b"GetWorldSpaceMapTexture >> %s".to_vec(), Vec::new()),
        ]
    );
    e.mem.set_u32(name, path);
    e.mem.set_u16(name + 4, 0);
    assert_eq!(run(&mut e, op, 0, &[r(1)]), 0.0);
    assert_eq!(run(&mut e, op, 0, &[r(2)]), 0.0);
    assert_eq!(printed.borrow().len(), 3, "no echo");
}

/// A map marker reference (the map marker static as its base) whose `ExtraMapMarker` (what
/// `GetExtraData` answers for its list and type 0x2C) holds marker data of kind `kind`: the
/// reference and its extra. No presence bit is set: the command does not check it.
fn marker(e: &mut Engine, id: u32, kind: u16) -> (u32, u32) {
    let refr_class = class(e, true, false);
    let other = class(e, false, false);
    let marker_static = form(e, other, 0x20, MAP_MARKER_ID);
    let reference = form(e, refr_class, 0x3a, id);
    e.mem.set_u32(reference + REFR_BASE, marker_static);
    let extra = e.mem.alloc(0x10);
    let data = e.mem.alloc(0x14);
    e.mem.set_u32(extra + MARKER_DATA, data);
    e.mem.set_u16(data + MARKER_KIND, kind);
    (reference, extra)
}

/// `GetExtraData` answering each reference's list for type 0x2C with its extra, else none.
fn extras(e: &mut Engine, held: Vec<(u32, u32)>) {
    e.register_double(GET_EXTRA_DATA, move |_, a| {
        let found = held
            .iter()
            .find(|&&(reference, _)| a[0] == reference + 0x44 && a[1] == 0x2c);
        found.map_or(0, |&(_, extra)| extra).into_ret()
    });
}

/// GetCustomMapMarkerIcon on a map marker: the game's icon for its kind (`0x11A0404`, kind 2),
/// then the path `SetCustomMapMarkerIcon` gave it, as the string result, each echoed in console
/// mode.
#[test]
fn a_map_markers_icon_is_its_own_else_its_kinds() {
    let (mut e, _) = engine(true);
    let printed = capture_console(&mut e);
    let (reference, extra) = marker(&mut e, 0x0010_0060, 2);
    extras(&mut e, vec![(reference, extra)]);
    let default = guest_text(&mut e, b"interface\\icons\\settlement.dds");
    e.mem.set_u32(0x011a_0404 + 8, default);
    let result = run(&mut e, GET_CUSTOM_MAP_MARKER_ICON, reference, &[]);
    assert_eq!(text_of(&e, result), b"interface\\icons\\settlement.dds");
    marker_icons::set(&mut e, reference, b"interface\\icons\\mine.dds");
    let result = run(&mut e, GET_CUSTOM_MAP_MARKER_ICON, reference, &[]);
    assert_eq!(text_of(&e, result), b"interface\\icons\\mine.dds");
    assert_eq!(
        printed.borrow().as_slice(),
        &[
            (
                b"GetCustomMapMarkerIcon >> %s".to_vec(),
                b"interface\\icons\\settlement.dds".to_vec()
            ),
            (
                b"GetCustomMapMarkerIcon >> %s".to_vec(),
                b"interface\\icons\\mine.dds".to_vec()
            ),
        ]
    );
}

/// GetCustomMapMarkerIcon leaves the result alone and echoes nothing with no calling reference, a
/// caller that is not a reference, a base other than the map marker static, no base, no
/// `ExtraMapMarker`, or one without marker data.
#[test]
fn a_map_marker_icon_needs_a_map_marker_with_marker_data() {
    let (mut e, _) = engine(true);
    let printed = capture_console(&mut e);
    let default = guest_text(&mut e, b"none.dds");
    e.mem.set_u32(0x011a_0404, default);
    let (not_reference, a) = marker(&mut e, 0x0010_0061, 0);
    let plain = class(&mut e, false, false);
    e.mem.set_u32(not_reference, plain);
    let (other_base, b) = marker(&mut e, 0x0010_0062, 0);
    let base = e.mem.u32(other_base + REFR_BASE);
    e.mem.set_u32(base + 0xc, 0x11);
    let (no_base, c) = marker(&mut e, 0x0010_0063, 0);
    e.mem.set_u32(no_base + REFR_BASE, 0);
    let (no_extra, _) = marker(&mut e, 0x0010_0064, 0);
    let (no_data, d) = marker(&mut e, 0x0010_0065, 0);
    e.mem.set_u32(d + MARKER_DATA, 0);
    extras(
        &mut e,
        vec![
            (not_reference, a),
            (other_base, b),
            (no_base, c),
            (no_data, d),
        ],
    );
    for this in [0, not_reference, other_base, no_base, no_extra, no_data] {
        let result = run(&mut e, GET_CUSTOM_MAP_MARKER_ICON, this, &[]);
        assert_eq!(result, UNTOUCHED, "{this:#x}");
    }
    assert!(printed.borrow().is_empty());
}
