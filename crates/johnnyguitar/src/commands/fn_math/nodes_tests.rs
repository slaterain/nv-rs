//! Tests of `fn_math`'s node commands and `JGLegacyWorldToScreen`, called through their records,
//! with the scene, the actors and the calling script's variables built here.

use super::*;
use crate::commands::fn_gamebryo::test_scene::*;
use crate::systems::test_forms::{r, refs};
use crate::test_support::{int, num, s, LIST, SCRIPT};
use crate::world_to_screen::{CameraData, CameraParams, REF_POSITION};

/// The opcodes are their 5.28 slots'.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (JG_LEGACY_WORLD_TO_SCREEN, "JGLegacyWorldToScreen"),
        (
            GET_3D_DISTANCE_BETWEEN_NI_NODES,
            "Get3DDistanceBetweenNiNodes",
        ),
        (
            GET_3D_DISTANCE_FROM_HIT_TO_NI_NODE,
            "Get3DDistanceFromHitToNiNode",
        ),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// An object at world position `at`.
fn node_at(w: &mut World, at: [f32; 3]) -> u32 {
    let class = w.class(0x0f00_0100, true);
    let node = w.object(class);
    for (i, v) in at.into_iter().enumerate() {
        w.e.mem.set_f32(node + WORLD_TRANSLATE + 4 * i as u32, v);
    }
    node
}

/// Two references, each a root holding a node: `Hand` at (1, 2, 3) under the first, `Foot` at
/// (4, 6, 3) under the second; script references 1 and 2.
fn two_references(w: &mut World) -> (u32, u32) {
    let (first_root, second_root) = (node_at(w, [0.0; 3]), node_at(w, [0.0; 3]));
    let hand = node_at(w, [1.0, 2.0, 3.0]);
    let foot = node_at(w, [4.0, 6.0, 3.0]);
    w.named(first_root, b"Hand", hand);
    w.named(second_root, b"Foot", foot);
    let first = w.reference(first_root);
    let second = w.reference(second_root);
    refs(&mut w.e, &[first, second]);
    (first, second)
}

/// The distance between the first reference's named node and the second's, echoed; 0 and no echo
/// when either is not found.
#[test]
fn the_distance_between_two_named_nodes() {
    let mut w = World::new();
    let printed = console(&mut w.e);
    two_references(&mut w);
    let args = [r(1), r(2), s(b"Hand"), s(b"Foot")];
    assert_eq!(
        w.call_on(GET_3D_DISTANCE_BETWEEN_NI_NODES, 0, &args),
        (1, 5.0)
    );
    assert_eq!(
        *printed.borrow(),
        ["Get3DDistanceBetweenNiNodes >> 5.000000"]
    );
    let args = [r(1), r(2), s(b"Hand"), s(b"Hand")];
    assert_eq!(
        w.call_on(GET_3D_DISTANCE_BETWEEN_NI_NODES, 0, &args),
        (1, 0.0)
    );
    let args = [r(2), r(1), s(b"Hand"), s(b"Foot")];
    assert_eq!(
        w.call_on(GET_3D_DISTANCE_BETWEEN_NI_NODES, 0, &args),
        (1, 0.0)
    );
    assert_eq!(printed.borrow().len(), 1);
    assert_eq!(
        w.searched(),
        [b"Hand", b"Foot", b"Hand", b"Hand", b"Hand", b"Foot"].map(|n| n.to_vec())
    );
    assert!(w.names_released());
}

/// An actor whose root holds `Head` at (3, 4, 12); its process's hit data's impact at
/// (0, 0, 0).
struct Hit {
    w: World,
    actor: u32,
    process: u32,
    hit: u32,
}

fn hit() -> Hit {
    let mut w = World::new();
    let root = node_at(&mut w, [0.0; 3]);
    let head = node_at(&mut w, [3.0, 4.0, 12.0]);
    w.named(root, b"Head", head);
    let actor = w.reference(root);
    let is_actor = w.function(1u32.into_ret());
    let vtable = w.e.mem.u32(actor);
    w.e.mem.set_u32(vtable + 0x100, is_actor);
    let hit = w.e.mem.alloc(0x68);
    let process_class = w.e.mem.alloc(0x800);
    let get_hit = w.function(hit.into_ret());
    w.e.mem.set_u32(process_class + GET_HIT_DATA, get_hit);
    let process = w.e.mem.alloc(0x40);
    w.e.mem.set_u32(process, process_class);
    w.e.mem.set_u32(actor + BASE_PROCESS, process);
    Hit {
        w,
        actor,
        process,
        hit,
    }
}

/// The distance from the actor's last hit to its named node; with no actor, process, hit data or
/// node the result is left as it was. Nothing is echoed.
#[test]
fn the_distance_from_the_last_hit_to_a_node() {
    let mut h = hit();
    let printed = console(&mut h.w.e);
    let opcode = GET_3D_DISTANCE_FROM_HIT_TO_NI_NODE;
    assert_eq!(h.w.call_on(opcode, h.actor, &[s(b"Head")]), (1, 13.0));
    h.w.e.mem.set_f32(h.hit + IMPACT_POSITION + 8, 12.0);
    assert_eq!(h.w.call_on(opcode, h.actor, &[s(b"Head")]), (1, 5.0));
    assert_eq!(h.w.call_on(opcode, h.actor, &[s(b"Neck")]), (1, 9.0));
    let get_hit = h.w.function(0u32.into_ret());
    let process_class = h.w.e.mem.u32(h.process);
    h.w.e.mem.set_u32(process_class + GET_HIT_DATA, get_hit);
    assert_eq!(h.w.call_on(opcode, h.actor, &[s(b"Head")]), (1, 9.0));
    h.w.e.mem.set_u32(h.actor + BASE_PROCESS, 0);
    assert_eq!(h.w.call_on(opcode, h.actor, &[s(b"Head")]), (1, 9.0));
    let not_actor = h.w.function(0u32.into_ret());
    let vtable = h.w.e.mem.u32(h.actor);
    h.w.e.mem.set_u32(vtable + 0x100, not_actor);
    assert_eq!(h.w.call_on(opcode, h.actor, &[s(b"Head")]), (1, 9.0));
    assert_eq!(h.w.call_on(opcode, 0, &[s(b"Head")]), (1, 9.0));
    assert!(printed.borrow().is_empty());
}

/// The calling script's variables (`varList` from `Script +0x4C`): each a name and an id, each id
/// one of the event list's locals (`LIST +0xC`) set to -1 at first; an id of 0 has no local.
fn script_variables(e: &mut Engine, vars: &[(&[u8], u32)]) {
    let mut ids: Vec<u32> = vars.iter().map(|v| v.1).filter(|&id| id != 0).collect();
    ids.sort_unstable();
    ids.dedup();
    let mut node = 0;
    for &id in ids.iter().rev() {
        let local = e.mem.alloc(0x10);
        e.mem.set_u32(local, id);
        e.mem.set_f64(local + 8, -1.0);
        let item = e.mem.alloc(8);
        e.mem.set_u32(item, local);
        e.mem.set_u32(item + 4, node);
        node = item;
    }
    e.mem.set_u32(LIST + 0xc, node);
    let mut next = 0;
    for (i, &(name, id)) in vars.iter().enumerate().rev() {
        let info = e.mem.alloc(0x20);
        e.mem.set_u32(info, id);
        let text = e.mem.alloc(name.len() as u32 + 1);
        e.mem.write(text, name);
        e.mem.set_u32(info + 0x18, text);
        let length = if name == b"sz" {
            0xffff
        } else {
            name.len() as u16
        };
        e.mem.set_u16(info + 0x1c, length);
        let item = if i == 0 {
            SCRIPT + 0x4c
        } else {
            e.mem.alloc(8)
        };
        e.mem.set_u32(item, info);
        e.mem.set_u32(item + 4, next);
        next = item;
    }
}

/// Local `id`'s value.
fn local(e: &Engine, id: u32) -> f64 {
    let mut node = e.mem.u32(LIST + 0xc);
    while node != 0 {
        let local = e.mem.u32(node);
        if e.mem.u32(local) == id {
            return e.mem.f64(local + 8);
        }
        node = e.mem.u32(node + 4);
    }
    panic!("no local {id}");
}

/// JGLegacyWorldToScreen projects as WorldToScreen does (the camera copy, the point plus the
/// reference's position) and writes x, y and z into the script's variables named, case counting:
/// the first variable of a name that has a local takes it (a variable without one is passed over),
/// a name no variable has is written nowhere, and a name kept to be measured (length 0xFFFF)
/// matches its text.
#[test]
fn the_legacy_projection_writes_variables_by_name() {
    let mut w = World::new();
    *w.e.ext_free::<CameraData>().0.lock().unwrap() = CameraParams {
        world_to_cam: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
        ],
        port: [0.0, 1.0, 1.0, 0.0],
        ..CameraParams::default()
    };
    script_variables(
        &mut w.e,
        &[
            (b"sx", 0),
            (b"sx", 1),
            (b"SY", 2),
            (b"sz", 3),
            (b"other", 4),
        ],
    );
    let reference = w.e.mem.alloc(0x40);
    w.e.mem.set_u8(reference + 4, REFERENCE_TYPE);
    for (i, v) in [1.0f32, 2.0, 1.0].into_iter().enumerate() {
        w.e.mem.set_f32(reference + REF_POSITION + 4 * i as u32, v);
    }
    refs(&mut w.e, &[reference]);
    let opcode = JG_LEGACY_WORLD_TO_SCREEN;
    let point = [num(0.0), num(2.0), num(1.0), int(0)];
    let args = |names: [&[u8]; 3], with_reference: bool| {
        let mut a: Vec<Vec<u8>> = names.iter().map(|n| s(n)).collect();
        a.extend(point.iter().cloned());
        if with_reference {
            a.push(r(1));
        }
        a
    };
    assert_eq!(
        w.call_on(opcode, 0, &args([b"sx", b"SY", b"sz"], true)),
        (1, 1.0)
    );
    let values = |w: &World| [1, 2, 3, 4].map(|id| local(&w.e, id));
    assert_eq!(values(&w), [0.625, 0.25, 1.0, -1.0]);
    // Without the reference; "sy" is no variable's name (case counts).
    assert_eq!(
        w.call_on(opcode, 0, &args([b"sx", b"sy", b"sz"], false)),
        (1, 1.0)
    );
    assert_eq!(values(&w), [0.5, 0.25, 1.0, -1.0]);
    // A failed read writes nothing and answers 0.
    let mut failed = args([b"other", b"other", b"other"], false);
    failed[6] = unreadable();
    assert_eq!(w.call_on(opcode, 0, &failed), (1, 0.0));
    assert_eq!(local(&w.e, 4), -1.0);
}
