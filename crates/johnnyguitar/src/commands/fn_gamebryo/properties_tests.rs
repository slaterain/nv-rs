//! Tests of `properties`'s commands, called through their records, with the scene, its objects
//! and their properties built here ([`super::super::test_scene`]).

use super::*;
use crate::commands::fn_gamebryo::test_scene::*;
use crate::test_support::{int, s};
use nvse::plugins::{msg, Message};

/// The shade property type, a shade property's last render pass state.
const SHADE: u32 = 3;
const LAST_RENDER_PASS_STATE: u32 = 0x38;

/// A caller whose root holds `Glass` (with an alpha and a stencil property, their flags 0) and the
/// node `Body` (with an alpha property) over a shaded `Arm`, an empty slot and the node `Leg`
/// over a shaded `Foot`.
struct Props {
    w: World,
    caller: u32,
    glass: u32,
    alpha: u32,
    stencil: u32,
    body: u32,
    body_alpha: u32,
    arm_shade: u32,
    foot_shade: u32,
}

fn props() -> Props {
    let mut w = World::new();
    let node_class = w.class(0x0f00_0100, true);
    let leaf_class = w.class(0x0f00_0200, false);
    let root = w.object(node_class);
    let caller = w.reference(root);
    let glass = w.object(leaf_class);
    let alpha = w.e.mem.alloc(0x40);
    let stencil = w.e.mem.alloc(0x40);
    w.named(root, b"Glass", glass);
    w.properties.borrow_mut().insert((glass, ALPHA), alpha);
    w.properties.borrow_mut().insert((glass, STENCIL), stencil);
    let body = w.object(node_class);
    let arm = w.object(leaf_class);
    let leg = w.object(node_class);
    let foot = w.object(leaf_class);
    let body_alpha = w.e.mem.alloc(0x40);
    let arm_shade = w.e.mem.alloc(0x60);
    let foot_shade = w.e.mem.alloc(0x60);
    w.named(root, b"Body", body);
    w.properties.borrow_mut().insert((body, ALPHA), body_alpha);
    w.properties.borrow_mut().insert((arm, SHADE), arm_shade);
    w.properties.borrow_mut().insert((foot, SHADE), foot_shade);
    children(&mut w, body, &[arm, 0, leg]);
    children(&mut w, leg, &[foot]);
    Props {
        w,
        caller,
        glass,
        alpha,
        stencil,
        body,
        body_alpha,
        arm_shade,
        foot_shade,
    }
}

/// The node's children array (`m_pBase` +0xA0, `m_usSize` +0xA6).
fn children(w: &mut World, node: u32, kids: &[u32]) {
    let base = w.e.mem.alloc(4 * kids.len() as u32);
    for (i, &kid) in kids.iter().enumerate() {
        w.e.mem.set_u32(base + 4 * i as u32, kid);
    }
    w.e.mem.set_u32(node + 0xa0, base);
    w.e.mem.set_u16(node + 0xa6, kids.len() as u16);
}

fn set(p: &mut Props, opcode: u32, name: &[u8], item: i32, value: i32) -> f64 {
    let (ok, r) =
        p.w.call_on(opcode, p.caller, &[s(name), int(item), int(value)]);
    assert_eq!(ok, 1);
    r
}

fn get(p: &mut Props, opcode: u32, name: &[u8], item: i32) -> f64 {
    let (ok, r) = p.w.call_on(opcode, p.caller, &[s(name), int(item)]);
    assert_eq!(ok, 1);
    r
}

/// The opcodes are their 5.28 slots'.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (SET_ALPHA_PROPERTY_VALUE, "SetAlphaPropertyValue"),
        (GET_ALPHA_PROPERTY_VALUE, "GetAlphaPropertyValue"),
        (SET_STENCIL_PROPERTY_VALUE, "SetStencilPropertyValue"),
        (GET_STENCIL_PROPERTY_VALUE, "GetStencilPropertyValue"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// Each alpha item set and read back through `NiAlphaProperty`'s bit fields: the blending (any
/// value not 0 is on), the source blend mode's low 4 bits, the destination mode, the testing, the
/// test function's low 3 bits, the test reference's low byte; the bit above them (no sorter) kept.
/// Each change answers 1.
#[test]
fn alpha_items_are_set_and_read_back() {
    let mut p = props();
    p.w.e.mem.set_u16(p.alpha + ALPHA_FLAGS, 0x2000);
    let set_alpha = SET_ALPHA_PROPERTY_VALUE;
    for (item, value) in [(0, 5), (1, 0x17), (2, 9), (3, 1), (4, 0xe), (5, 0x1ff)] {
        assert_eq!(set(&mut p, set_alpha, b"Glass", item, value), 1.0);
    }
    assert_eq!(p.w.e.mem.u16(p.alpha + ALPHA_FLAGS), 0x3b2f);
    assert_eq!(p.w.e.mem.u8(p.alpha + ALPHA_TEST_REF), 0xff);
    let read: Vec<f64> = (0..6)
        .map(|item| get(&mut p, GET_ALPHA_PROPERTY_VALUE, b"Glass", item))
        .collect();
    assert_eq!(read, [1.0, 7.0, 9.0, 1.0, 6.0, 255.0]);
    // Off again.
    assert_eq!(set(&mut p, set_alpha, b"Glass", 0, 0), 1.0);
    assert_eq!(get(&mut p, GET_ALPHA_PROPERTY_VALUE, b"Glass", 0), 0.0);
    assert!(p.w.names_released());
}

/// The destination blend mode goes in as JG's `Bitfield::Set` puts it, unmasked: a mode wider than
/// its 4 bits turns the testing bit on.
#[test]
fn a_wide_destination_mode_reaches_the_testing_bit() {
    let mut p = props();
    assert_eq!(
        set(&mut p, SET_ALPHA_PROPERTY_VALUE, b"Glass", 2, 0x1f),
        1.0
    );
    assert_eq!(p.w.e.mem.u16(p.alpha + ALPHA_FLAGS), 0x3e0);
    assert_eq!(get(&mut p, GET_ALPHA_PROPERTY_VALUE, b"Glass", 2), 15.0);
    assert_eq!(get(&mut p, GET_ALPHA_PROPERTY_VALUE, b"Glass", 3), 1.0);
}

/// Each stencil item set and read back: on, the draw mode's low 2 bits, the reference's and the
/// mask's low bytes (as whole words), the fail, depth-fail and pass actions, the test function's
/// low 4 bits. The pass action goes in unmasked: 15 reaches the draw mode's low bit.
#[test]
fn stencil_items_are_set_and_read_back() {
    let mut p = props();
    p.w.e.mem.set_u32(p.stencil + STENCIL_REF, 0xffff_ffff);
    let set_stencil = SET_STENCIL_PROPERTY_VALUE;
    for (item, value) in [
        (0, 2),
        (1, 7),
        (2, 0x1ab),
        (3, 0x1cd),
        (4, 0xd),
        (5, 4),
        (6, 3),
        (7, 0x1f),
    ] {
        assert_eq!(set(&mut p, set_stencil, b"Glass", item, value), 1.0);
    }
    assert_eq!(p.w.e.mem.u16(p.stencil + STENCIL_FLAGS), 0xfdcb);
    assert_eq!(p.w.e.mem.u32(p.stencil + STENCIL_REF), 0xab);
    assert_eq!(p.w.e.mem.u32(p.stencil + STENCIL_MASK), 0xcd);
    let read: Vec<f64> = (0..8)
        .map(|item| get(&mut p, GET_STENCIL_PROPERTY_VALUE, b"Glass", item))
        .collect();
    assert_eq!(read, [1.0, 3.0, 171.0, 205.0, 5.0, 4.0, 3.0, 15.0]);
    p.w.e.mem.set_u16(p.stencil + STENCIL_FLAGS, 0);
    assert_eq!(set(&mut p, set_stencil, b"Glass", 6, 0xf), 1.0);
    assert_eq!(p.w.e.mem.u16(p.stencil + STENCIL_FLAGS), 0x780);
    assert_eq!(get(&mut p, GET_STENCIL_PROPERTY_VALUE, b"Glass", 1), 1.0);
    assert_eq!(get(&mut p, GET_STENCIL_PROPERTY_VALUE, b"Glass", 6), 7.0);
}

/// An item out of range or an empty name answers 0 without a search; a name not found, an object
/// without the property or a failed read answers 0; nothing is changed.
#[test]
fn what_is_not_there_answers_0() {
    let mut p = props();
    p.w.e.mem.set_u16(p.alpha + ALPHA_FLAGS, 0x55);
    let set_alpha = SET_ALPHA_PROPERTY_VALUE;
    assert_eq!(set(&mut p, set_alpha, b"Glass", -1, 1), 0.0);
    assert_eq!(set(&mut p, set_alpha, b"Glass", 6, 1), 0.0);
    assert_eq!(get(&mut p, GET_ALPHA_PROPERTY_VALUE, b"Glass", 6), 0.0);
    assert_eq!(get(&mut p, GET_STENCIL_PROPERTY_VALUE, b"Glass", 8), 0.0);
    assert_eq!(set(&mut p, set_alpha, b"", 0, 1), 0.0);
    assert!(p.w.searched().is_empty());
    assert_eq!(set(&mut p, set_alpha, b"Nothing", 0, 1), 0.0);
    // Body has no stencil property.
    assert_eq!(set(&mut p, SET_STENCIL_PROPERTY_VALUE, b"Body", 0, 1), 0.0);
    assert_eq!(get(&mut p, GET_STENCIL_PROPERTY_VALUE, b"Body", 0), 0.0);
    let (ok, r) =
        p.w.call_on(set_alpha, p.caller, &[s(b"Glass"), int(0), unreadable()]);
    assert_eq!((ok, r), (1, 0.0));
    assert_eq!(p.w.e.mem.u16(p.alpha + ALPHA_FLAGS), 0x55);
    assert_eq!(
        p.w.searched(),
        [b"Nothing".to_vec(), b"Body".to_vec(), b"Body".to_vec()]
    );
    // Nothing was invalidated.
    assert!(p.w.calls(GET_PROPERTY).iter().all(|a| a[1] != SHADE));
}

/// A change invalidates the render passes of the object and everything below it, depth first in
/// the children's order (an empty slot passed over): each shade property's last render pass
/// state -1.
#[test]
fn a_change_invalidates_the_render_passes_below_the_object() {
    let mut p = props();
    assert_eq!(set(&mut p, SET_ALPHA_PROPERTY_VALUE, b"Body", 0, 1), 1.0);
    assert_eq!(p.w.e.mem.u16(p.body_alpha + ALPHA_FLAGS), 1);
    assert_eq!(p.w.e.mem.i32(p.arm_shade + LAST_RENDER_PASS_STATE), -1);
    assert_eq!(p.w.e.mem.i32(p.foot_shade + LAST_RENDER_PASS_STATE), -1);
    let shaded: Vec<u32> =
        p.w.calls(GET_PROPERTY)
            .iter()
            .filter(|a| a[1] == SHADE)
            .map(|a| a[0])
            .collect();
    assert_eq!(shaded.len(), 4);
    assert_eq!(shaded[0], p.body);
    // Body, Arm, Leg, Foot: Leg's child comes after Leg.
    assert_eq!(p.w.e.mem.u32(p.w.e.mem.u32(p.body + 0xa0)), shaded[1]);
    assert_eq!(p.w.e.mem.u32(p.w.e.mem.u32(p.body + 0xa0) + 8), shaded[2]);
    let leg = shaded[2];
    assert_eq!(p.w.e.mem.u32(p.w.e.mem.u32(leg + 0xa0)), shaded[3]);
}

/// When the game asks for 3D work to be queued, the invalidation waits for the main loop with the
/// object held (its count up); the main loop runs it and lets the object go. An object the game
/// let go of meanwhile is deleted then (`DeleteThis`).
#[test]
fn a_queued_invalidation_runs_at_the_main_loop() {
    let mut p = props();
    p.w.queue.set(true);
    assert_eq!(set(&mut p, SET_ALPHA_PROPERTY_VALUE, b"Body", 0, 1), 1.0);
    assert_eq!(p.w.e.mem.u16(p.body_alpha + ALPHA_FLAGS), 1);
    assert_eq!(p.w.e.mem.i32(p.arm_shade + LAST_RENDER_PASS_STATE), 0);
    assert_eq!(p.w.e.mem.u32(p.body + 4), 2);
    main_loop(&mut p.w.e);
    assert_eq!(p.w.e.mem.i32(p.arm_shade + LAST_RENDER_PASS_STATE), -1);
    assert_eq!(p.w.e.mem.i32(p.foot_shade + LAST_RENDER_PASS_STATE), -1);
    assert_eq!(p.w.e.mem.u32(p.body + 4), 1);
    // Queued again, then let go of by the game before the main loop.
    let delete = p.w.function(Ret::default());
    let vtable = p.w.e.mem.u32(p.glass);
    p.w.e.mem.set_u32(vtable + DELETE_THIS, delete);
    assert_eq!(set(&mut p, SET_ALPHA_PROPERTY_VALUE, b"Glass", 0, 1), 1.0);
    assert_eq!(p.w.e.mem.u32(p.glass + 4), 2);
    p.w.e.mem.set_u32(p.glass + 4, 1);
    main_loop(&mut p.w.e);
    assert_eq!(p.w.e.mem.u32(p.glass + 4), 0);
    assert_eq!(p.w.calls(delete), [vec![p.glass]]);
    // The queue is empty: another frame does nothing more.
    main_loop(&mut p.w.e);
    assert_eq!(p.w.calls(delete).len(), 1);
}

/// The main loop's message to JohnnyGuitar's listener.
fn main_loop(e: &mut Engine) {
    crate::installed_listener(
        e,
        &Message {
            kind: msg::MAIN_GAME_LOOP,
            data: 0,
            len: 0,
        },
    );
}
