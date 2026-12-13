//! The differential test of every typed function of the multibound family (`engine_typed::multibound`)
//! against its translation. The world: the `TES` object with its loaded grid of cells (or an interior
//! cell), each cell's 3D root with its multibound nodes (child 7) and land (child 2); multibound nodes
//! with their bound and shape; the first shadow scene node with its child 6 and its portal graph
//! (occluders, held and queued objects, tracked items); the water system with its water groups; and a
//! camera. Objects have vtables whose slots log and answer the word after the slots.
//!
//! What stands in: the culling process's set-up, the world-space lookup, the occluder test, the scene
//! node's candidate, the portal graph's and the queued objects' calls, the list walk. Everything else
//! runs translated.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::distant_terrain::{layout::BGSTerrainManager, DISTANT_TERRAIN};
use engine_typed::multibound::{
    self, getters, node, obb, occlusion, pass, room, shape, sphere, GridCellArray, TES,
};
use engine_typed::shader::layout::ShadowSceneNode;
use engine_typed::{culling, dispatch, draw, pathing};

/// The scene family's functions this file's code calls typed (the scene lane's switched callers): by
/// address to their translations here (`typed_dispatch`'s `scene_helpers` and `scene_frame` Diffs run
/// them).
const SCENE_HELPERS: &[u32] = engine_typed::scene::SWITCHED_CALLEES;

const VT_FN: u32 = 0x00ff_2000;
const VT_SLOTS: u32 = 0x200;
const LOG: u32 = 0x0300_0000;
const MAX_CALLS: usize = 5_000;

const ONE: u32 = 0x3f80_0000;
const TWO: u32 = 0x4000_0000;
const HALF: u32 = 0x3f00_0000;
const MINUS_ONE: u32 = 0xbf80_0000;

/// The water entry `NiRTTI`, the shadow scene node table, the grid setting's value.
const WATER_ENTRY_RTTI: u32 = 0x0120_2e74;
const SCENE_TABLE: u32 = 0x011f_91c8;
const GRIDS_TO_LOAD: u32 = 0x011c_63cc;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= 0x7f0 {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

fn block(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.mem.alloc(size.max(4 * w.len() as u32));
    words(e, a, w);
    a
}

/// A stand-in that logs its words under `TAG` and answers the word at `LOG + 0x3f00 + 4 * (TAG &
/// 0x3f)`, so a test can set what it answers.
fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, TAG, a.first().copied().unwrap_or(0));
    for w in a.iter().skip(1) {
        log(e, TAG | 0x1_0000, *w);
    }
    ret(e.mem.u32(LOG + 0x3f00 + 4 * (TAG & 0x3f)))
}

fn set_logged_answer(e: &mut Engine, tag: u32, answer: u32) {
    e.mem.set_u32(LOG + 0x3f00 + 4 * (tag & 0x3f), answer);
}

/// The stand-in for any slot: logs `this` and its words, answers the vtable's answer word.
fn any_slot(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a.first().copied().unwrap_or(0);
    log(e, 0xffff, this);
    for w in a.iter().skip(1) {
        log(e, 0xfffe, *w);
    }
    let vt = e.mem.u32(this);
    ret(e.mem.u32(vt + VT_SLOTS))
}

/// An object of `size` bytes with its own vtable of stand-in slots answering `answer`.
fn object(e: &mut Engine, size: u32, answer: u32) -> u32 {
    let vt = e.mem.alloc(VT_SLOTS + 0x40);
    for slot in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    e.mem.set_u32(vt + VT_SLOTS, answer);
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn set_slot(e: &mut Engine, object: u32, slot: u32, target: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + slot, target);
}

/// The list walk `0057cbe0` (`thiscall(list, &position)`): the item's address (+8), the position moved
/// to the next (+0).
fn list_iterate(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xcbe0, a[0]);
    let position = e.mem.u32(a[1]);
    let next = e.mem.u32(position);
    e.mem.set_u32(a[1], next);
    ret(position + 8)
}

/// The exe's data and the stand-ins.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x4000);
    // The pages of the double 0.0 the frustum test compares with (01012060), the box corners' unit axes
    // (011a946c: x, y and z, nine floats, as in the exe), the marker, the grid setting, the scene node
    // table and the zero word.
    for page in [
        0x0101_2000,
        0x011a_9000,
        0x011c_3000,
        0x011c_6000,
        0x011d_8000,
        0x011f_9000,
        0x0120_2000,
    ] {
        e.map(page, 0x1000);
    }
    words(e, 0x011a_946c, &[ONE, 0, 0, 0, ONE, 0, 0, 0, ONE]);
    // The reference counts' interlocked imports.
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    // The culling process's constructor is the culling family's (named here): it runs, its planes
    // taking `NiPoint3::ZERO` (`011f426c`).
    e.map(0x011f_4000, 0x1000);
    e.register(0x0041_fd00, logged::<0x02>);
    e.register(0x005d_8a70, |e, a| {
        log(e, 0x05, a[0]);
        ret(a[0] + 0x2c)
    });
    e.register(0x00b5_f170, logged::<0x06>);
    e.register(0x0058_6170, logged::<0x07>);
    e.register(0x0045_bc60, logged::<0x0b>);
    e.register(0x0045_bc40, logged::<0x0c>);
    e.register(0x0056_c7f0, logged::<0x0d>);
    e.register(0x0041_3f40, logged::<0x0e>);
    e.register(0x0089_1170, logged::<0x0f>);
    e.register(0x0076_b610, |e, a| {
        log(e, 0x10, a[0]);
        ret(u32::from(e.mem.u32(a[0]) == 0))
    });
    e.register(0x0057_cbe0, list_iterate);
    e.register(0x0045_c4a0, logged::<0x11>);
    e.register(0x0045_c4c0, logged::<0x12>);
    e.register(0x0045_c570, logged::<0x13>);
    e.register(0x0045_c4e0, logged::<0x14>);
    e.register(0x0051_4f30, logged::<0x16>);
    e.register(0x004f_9bf0, logged::<0x17>);
    // The frustum planes' constructor and an occlusion plane's fill of them, which the
    // occluder test runs.
    e.register(0x0045_c620, logged::<0x18>);
    e.register(0x00c3_3870, logged::<0x19>);
    for s in (0..VT_SLOTS).step_by(4) {
        e.register(VT_FN + s, any_slot);
    }
}

/// A node (0xb0 bytes) whose children are `children` (count and size the same), its slots answering
/// `answer`.
fn node(e: &mut Engine, children: &[u32], answer: u32) -> u32 {
    let n = object(e, 0xb0, answer);
    let count = children.len() as u32;
    let base = block(e, 4 * count.max(1), children);
    e.mem.set_u32(n + 0xa0, base);
    e.mem.set_u16(n + 0xa4, count as u16);
    e.mem.set_u16(n + 0xa6, count as u16);
    e.mem.set_u16(n + 0xa8, count as u16);
    n
}

/// A multibound node: its slots answer `answer`, its word +0xa8 is `size`, its bound's shape has the
/// cull result `result` and its slots answer `inside`.
fn multibound_node(e: &mut Engine, answer: u32, size: u16, result: u32, inside: u32) -> u32 {
    let n = object(e, 0xb4, answer);
    e.mem.set_u16(n + 0xa8, size);
    let shape = object(e, 0x24, inside);
    e.mem.set_u32(shape + 8, result);
    let bound = object(e, 0x10, 0);
    e.mem.set_u32(bound + 0xc, shape);
    e.mem.set_u32(n + 0xac, bound);
    n
}

/// `count` multibound nodes from the case's pattern `k`: the answers of slot +0x104 (and the rest of
/// the node's slots), the cull results and the shapes' answers vary with the index.
fn objects(e: &mut Engine, count: u32, k: u32) -> Vec<u32> {
    (0..count)
        .map(|i| {
            let answer = (i + k) % 2;
            let result = if (i + k) % 3 == 2 { 1 } else { 0 };
            let inside = (i + 2 * k) % 2;
            let size = if (i + k) % 4 == 3 { 0 } else { 2 };
            multibound_node(e, answer, size, result, inside)
        })
        .collect()
}

/// A cell (0xd0 bytes) whose loaded data's 3D root has a multibound list (child 7) when `with_7` and
/// a land list (child 2) of `count` objects each; a cell without loaded data when `count` is 9.
fn cell(e: &mut Engine, count: u32, with_7: bool, k: u32) -> u32 {
    let c = block(e, 0xd0, &[]);
    if count == 9 {
        return c;
    }
    let list_7 = if with_7 {
        let o = objects(e, count, k);
        node(e, &o, 0)
    } else {
        0
    };
    let o = objects(e, count, k + 1);
    let list_2 = node(e, &o, 0);
    let root = node(e, &[0, 0, list_2, 0, 0, 0, 0, list_7], 0);
    let loaded = block(e, 0x64, &[root]);
    e.mem.set_u32(c + 0xc4, loaded);
    c
}

/// A list of `items` as the exe's lists hold them: a header word (the first position), positions of
/// (next, previous, item).
fn list(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for &item in items.iter().rev() {
        next = block(e, 0xc, &[next, 0, item]);
    }
    block(e, 0xc, &[next])
}

/// A water group (0xb0 bytes) whose list +0x24 holds `count` entries: each entry's slot +0x1d0 node has
/// a first child that is a water entry (slot 8 answers its `NiRTTI`) every other entry, a multibound
/// node either way.
fn water_group(e: &mut Engine, count: u32, k: u32) -> u32 {
    let g = block(e, 0xb0, &[]);
    let entries: Vec<u32> = (0..count)
        .map(|i| {
            let rtti = if (i + k) % 2 == 0 {
                WATER_ENTRY_RTTI
            } else {
                0x0120_2000
            };
            let first = multibound_node(e, rtti, 2, 0, (i + k) % 2);
            let holder = node(e, &[first], 0);
            let entry = object(e, 0x24, holder);
            e.mem.set_u32(entry + 0x20, 0x77 + i);
            entry
        })
        .collect();
    let mut next = 0;
    for &item in entries.iter().rev() {
        next = block(e, 0xc, &[next, 0, item]);
    }
    e.mem.set_u32(g + 0x24, next);
    g
}

/// The water system: none (0), one group (1), and a LOD group too (2).
fn water_system(e: &mut Engine, kind: u32, k: u32) -> u32 {
    if kind == 0 {
        return 0;
    }
    let s = block(e, 0xa0, &[]);
    let group = water_group(e, 2, k);
    let header = list(e, &[group]);
    let first = e.mem.u32(header);
    e.mem.set_u32(s + 0x3c, first);
    if kind == 2 {
        let lod = water_group(e, 1, k + 1);
        e.mem.set_u32(s + 0x48, lod);
    }
    s
}

/// The first shadow scene node (in the table): its child 6 as a node of `count` objects (none for 9),
/// its portal graph (none for 0) with an occluder list of an active plane, an inactive one, a null
/// entry and another active plane.
fn scene(e: &mut Engine, count: u32, graph: u32, k: u32) -> u32 {
    let s = object(e, 0x1e4, 0);
    let child = if count == 9 {
        0
    } else {
        let o = objects(e, count, k);
        let n = node(e, &o, 0);
        object(e, 0x10, n)
    };
    let array = block(e, 4 * 8, &[0, 0, 0, 0, 0, 0, child, 0]);
    e.mem.set_u32(s + 0xa0, array);
    e.mem.set_u16(s + 0xa6, 8);
    if graph != 0 {
        let g = block(e, 0x78, &[]);
        // Two active planes, so a test that answers 0 at the first ends the walk before the second.
        let active = block(e, 0x44, &[]);
        e.mem.set_u32(active + 0x40, 1);
        let second = block(e, 0x44, &[]);
        e.mem.set_u32(second + 0x40, 1);
        let inactive = block(e, 0x44, &[]);
        let header = list(e, &[active, inactive, 0, second]);
        let first = e.mem.u32(header);
        e.mem.set_u32(g + 8, first);
        e.mem.set_u32(s + 0x1e0, g);
    }
    e.mem.set_u32(SCENE_TABLE, s);
    s
}

/// A camera (0x200 bytes): its rotation, position (x from the case: modes 1 and 3 are the words 1
/// and 3) and port, the near distance at +0xdc +0x10.
fn camera(e: &mut Engine, x: u32) -> u32 {
    let c = block(e, 0x200, &[]);
    words(
        e,
        c + 0x68,
        &[ONE, 0, 0, 0, ONE, 0, 0, 0, ONE, x, TWO, HALF],
    );
    e.mem.set_u32(c + 0xdc + 0x10, HALF);
    c
}

/// The `TES` object: an interior cell, or the loaded grid of `side` cells a side, a world space or none,
/// the water system.
fn tes(e: &mut Engine, interior: u32, side: u32, world: u32, water: u32) -> u32 {
    let t = block(e, 0xc4, &[]);
    e.mem.set_u32(t + 0x34, interior);
    e.mem.set_u32(t + 0x88, world);
    e.mem.set_u32(t + 0x64, water);
    let cells = block(e, 4 * (side * side).max(1), &[]);
    let grid = block(e, 0x28, &[]);
    e.mem.set_u32(grid + 0xc, side);
    e.mem.set_u32(grid + 0x10, cells);
    e.mem.set_u32(t + 8, grid);
    e.mem.set_u32(GRIDS_TO_LOAD + 4, side);
    t
}

/// The portal graph's held and queued objects, and the remove pass's tracked items and queued objects'
/// item lists, from `kind`: the held object accepting the point or not, or none with a queue of
/// objects accepting it or not.
fn graph_objects(e: &mut Engine, kind: u32) {
    let accepting = object(e, 0x110, 1);
    let refusing = object(e, 0x110, 0);
    let held = match kind {
        1 => accepting,
        2 => refusing,
        _ => 0,
    };
    set_logged_answer(e, 0x0d, held);
    let queue = if kind == 3 {
        list(e, &[refusing, 0, accepting, accepting])
    } else {
        list(e, &[])
    };
    set_logged_answer(e, 0x0f, queue);
    let item = block(e, 0x110, &[]);
    let tracked = list(e, &[item, 0, item]);
    set_logged_answer(e, 0x0e, tracked);
    let items = list(e, &[item, 0]);
    // 006ab360 runs (it answers its object plus 0xb4): each queued object's first item list is there.
    let first = e.mem.u32(items);
    for o in [accepting, refusing] {
        e.mem.set_u32(o + 0xb4, first);
    }
    set_logged_answer(e, 0x16, items);
    set_logged_answer(e, 0x17, if kind % 2 == 0 { 0 } else { item });
}

trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family_with_doubles(&multibound::MULTIBOUND)
            .family_with_doubles(&DISTANT_TERRAIN)
            .goes_by_address(crate::SCENE_HELPERS)
            .family_with_doubles(&dispatch::DISPATCH)
            .family_with_doubles(&draw::DRAW)
            .family_with_doubles(&pathing::PATHING)
            .family_with_doubles(&culling::CULLING)
            .family(&leaf::LEAVES)
            .max_calls(MAX_CALLS)
    }
}

/// The world of a pass case from `w` = [the place (0 interior, 1 outdoors with a world space and its
/// terrain manager, 2 outdoors without one), the grid's side, a multibound list in the cells, the
/// objects' pattern, the camera's x, the scene node's child 6 (its object count, 9 none), the water
/// system, the portal graph (0 none) and its objects].
fn pass_world(e: &mut Engine, w: [u32; 9]) -> (u32, u32) {
    let [place, side, with_7, k, x, child_6, water, graph, held] = w;
    stand_ins(e);
    let interior = if place == 0 {
        cell(e, 3, with_7 != 0, k)
    } else {
        0
    };
    let world = if place == 1 { block(e, 0x40, &[]) } else { 0 };
    if world != 0 {
        let manager = Ptr::new(block(e, BGSTerrainManager::SIZE, &[]));
        let root = if k == 0 {
            Ptr::NULL
        } else {
            Ptr::new(block(e, 0x60, &[]))
        };
        e.set(manager, BGSTerrainManager::root, root);
        set_logged_answer(e, 0x07, manager.addr());
    }
    let system = water_system(e, water, k);
    let t = tes(e, interior, side, world, system);
    let grid = e.mem.u32(t + 8);
    let cells = e.mem.u32(grid + 0x10);
    for i in 0..side * side {
        // Every fourth slot empty (a loaded grid cell always has its 3D root: the exe walks its land
        // list without a null test).
        let c = if (i + k) % 4 == 0 {
            0
        } else {
            cell(e, 1 + i % 3, with_7 != 0, k + i)
        };
        e.mem.set_u32(cells + 4 * i, c);
    }
    scene(e, child_6, graph, k);
    graph_objects(e, held);
    set_logged_answer(e, 0x0a, k % 2);
    (t, camera(e, x))
}

/// The pass inputs: the place, the side, the multibound list, the pattern, the camera's x, the child
/// 6 count, the water system, the portal graph and its objects.
fn pass_inputs() -> Vec<Input> {
    vec![
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[ONE, 1, 3, 0]),
        Input::Of(&[9, 0, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
    ]
}

#[test]
fn multibound_add() {
    Diff::new(entry!(0x0045_b070, pass::add(Ptr<_>, u32)))
        .common()
        .inputs(&pass_inputs())
        .max_cases(320)
        .setup(|e, case| {
            let w = core::array::from_fn(|i| case.word(i));
            let (t, c) = pass_world(e, w);
            vec![t, c]
        })
        .run()
        .assert_same();
}

#[test]
fn multibound_remove() {
    // The pass inputs, then whether the land and the queue are taken too.
    let mut inputs = pass_inputs();
    inputs.extend([Input::Flag, Input::Flag]);
    Diff::new(entry!(0x0045_bc80, pass::remove(Ptr<_>, u8, u8)))
        .common()
        .inputs(&inputs)
        .max_cases(320)
        .setup(|e, case| {
            let w = core::array::from_fn(|i| case.word(i));
            let (t, _) = pass_world(e, w);
            vec![t, case.word(9), case.word(10)]
        })
        .run()
        .assert_same();
}

#[test]
fn multibound_add_object() {
    // The mode word (0, 1, 2, 3); the shape's cull result; the node's word +0xa8; the shape: a stand-in
    // answering 0 or 1, or a box with `BSMultiBoundAABB::WithinFrustum` in its slot; the planes active;
    // the portal graph: none, or its occluders; what the occluder test answers.
    Diff::new(entry!(
        0x00b5_bbe0,
        occlusion::add_object(Ptr<_>, u32, u32, u32, u32, u32)
    ))
    .common()
    // The culling family's box test, reached directly, makes its corners and plane distances in place.
    .ignore_calls(&[0x00c3_9270, 0x0049_da80])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x3f, 0x2]),
        Input::Flag,
        Input::Flag,
        Input::F32,
    ])
    .max_cases(256)
    .setup(|e, case| {
        stand_ins(e);
        let size = case.word(2) as u16;
        let n = multibound_node(e, 0, size, case.word(1), case.word(3) % 2);
        let shape = e.mem.u32(e.mem.u32(n + 0xac) + 0xc);
        if case.word(3) == 2 {
            set_slot(e, shape, 0x9c, 0x00c3_87f0);
            // The box: its centre x from the case, half extents (1, 2, 0.5).
            words(
                e,
                shape + 0xc,
                &[case.f32(7).to_bits(), 0, 0, ONE, TWO, HALF],
            );
        }
        let s = scene(e, 9, case.word(5), 0);
        // The process: its planes (a plane through the origin facing x, and its opposite) and active
        // mask, the mode word after it.
        let p = block(e, 0xa0, &[]);
        words(
            e,
            p + 0x2c,
            &[ONE, 0, 0, MINUS_ONE, MINUS_ONE, 0, 0, MINUS_ONE],
        );
        e.mem.set_u32(p + 0x2c + 0x60, case.word(4));
        e.mem.set_u32(p + 0x90, case.word(0));
        vec![s, n, ONE, TWO, HALF, p]
    })
    .run()
    .assert_same();
}

#[test]
fn multibound_getters() {
    // The multibound of a node, its shape's result cleared.
    Diff::new(entry!(0x0066_29f0, getters::multibound_of(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            let n = multibound_node(e, 0, 2, 1, 0);
            if case.word(0) == 0 {
                e.mem.set_u32(n + 0xac, 0);
            }
            vec![n]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_8820, getters::clear_cull_result(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            let shape = block(e, 0xc, &[0, 0, case.word(0)]);
            vec![shape]
        })
        .run()
        .assert_same();
    // A cell with loaded data or not; its lists 2 and 7, or another index.
    Diff::new(entry!(0x0054_5cb0, getters::cell_3d(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            vec![cell(e, if case.word(0) == 0 { 9 } else { 2 }, true, 0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_6fc0, getters::cell_child(Ptr<_>, u32) -> u32))
        .common()
        .inputs(&[Input::Flag, Input::Of(&[2, 7, 0, 8])])
        .setup(|e, case| {
            stand_ins(e);
            let c = cell(e, if case.word(0) == 0 { 9 } else { 2 }, true, 0);
            vec![c, case.word(1)]
        })
        .run()
        .assert_same();
    // The grid's slot: inside, or x or y at or past the dimension.
    Diff::new(entry!(
        0x004b_a490,
        getters::grid_cell(Ptr<GridCellArray>, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        let t = tes(e, 0, 3, 0, 0);
        vec![e.mem.u32(t + 8), case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_d4d0, getters::setting_value(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            e.mem.set_u32(0x0120_2800, 0x55);
            vec![if case.word(0) == 0 { 0 } else { GRIDS_TO_LOAD }]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0b80, getters::shadow_scene_node(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            words(e, SCENE_TABLE, &[0x1111, 0x2222, 0x3333]);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_4b30, getters::portal_graph(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            vec![scene(e, 9, case.word(0), 0)]
        })
        .run()
        .assert_same();
    // The scene node's child: below the count, at it, past it.
    Diff::new(entry!(0x0045_bc00, getters::node_child(Ptr<_>, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 6, 7, 8, 9])])
        .setup(|e, case| {
            stand_ins(e);
            vec![scene(e, 2, 0, 0), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_d3e0, getters::world_space(Ptr<TES>) -> u32))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            vec![tes(e, 0, 1, case.word(0) * 0x1234, 0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0070_ec90, getters::word_at_64(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            vec![tes(e, 0, 1, 0, case.word(0) * 0x4321)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_8080, getters::address_3c(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 0x1000])])
        .setup(|e, case| {
            stand_ins(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_33e0, getters::word_at_48(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e);
            vec![water_system(e, case.word(0).max(1), 0)]
        })
        .run()
        .assert_same();
    // A list position or none; the list is not read.
    Diff::new(entry!(
        0x007b_52d0,
        getters::next_position(Ptr<_>, Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let header = list(e, &[0x10, 0x20]);
        let position = if case.word(0) == 0 {
            0
        } else {
            e.mem.u32(header)
        };
        vec![0, position]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0063_17a0,
        getters::item_address(Ptr<_>, Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1000, 0xffff_fffc])])
    .setup(|e, case| {
        stand_ins(e);
        vec![0, case.word(0)]
    })
    .run()
    .assert_same();
    // An object or none; its `NiRTTI` the one asked for or another.
    Diff::new(entry!(
        0x0045_bad0,
        getters::is_exactly(u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let o = if case.word(0) == 0 {
            0
        } else {
            object(e, 0x10, WATER_ENTRY_RTTI + case.word(1))
        };
        vec![WATER_ENTRY_RTTI, o]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0045_baf0, getters::rtti_is(Ptr<_>, u32) -> bool))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            let o = object(e, 0x10, WATER_ENTRY_RTTI);
            vec![o, WATER_ENTRY_RTTI + case.word(0)]
        })
        .run()
        .assert_same();
}

/// A shape (0xc bytes): a vtable, a reference count and a cull result.
fn a_shape(e: &mut Engine) -> u32 {
    block(e, 0xc, &[0x010c_2324, 1, 3])
}

#[test]
fn multibound_shape() {
    // The constructor runs the NiObject constructor and stores the class vtable.
    Diff::new(entry!(0x00c4_f980, shape::constructor(Ptr<_>) -> Ptr<_>))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            e.register(0x00a5_d3a0, |_, _| Ret::default());
            vec![a_shape(e)]
        })
        .run()
        .assert_same();
    // The clone slot answers this, whatever its process word.
    Diff::new(entry!(
        0x00c4_f9a0,
        shape::create_clone_forward(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, case| {
        stand_ins(e);
        vec![a_shape(e), case.word(0)]
    })
    .run()
    .assert_same();
    // CopyMembers forwards to NiObject and copies the cull result.
    Diff::new(entry!(
        0x00c4_f9b0,
        shape::copy_members(Ptr<_>, Ptr<_>, u32)
    ))
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00a5_d450, |_, _| Ret::default());
        vec![a_shape(e), a_shape(e), case.word(0)]
    })
    .run()
    .assert_same();
    // The forwarding slots: each passes its stream to the callee.
    Diff::new(entry!(0x00c4_f9f0, shape::load_binary(Ptr<_>, Ptr<_>)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0]), Input::Of(&[0x1000, 0x2000])])
        .setup(|e, case| {
            stand_ins(e);
            for callee in [0x00a5_d610, 0x00a5_d6e0, 0x00a8_9af0] {
                e.register(callee, |_, _| Ret::default());
            }
            vec![a_shape(e), case.word(1)]
        })
        .goes_by_address(&[0x00a8_9af0])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c4_fa10,
        shape::link_object_forward(Ptr<_>, Ptr<_>)
    ))
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0x1000, 0x2000])])
    .setup(|e, case| {
        stand_ins(e);
        for callee in [0x00a5_d610, 0x00a5_d6e0, 0x00a8_9af0] {
            e.register(callee, |_, _| Ret::default());
        }
        vec![a_shape(e), case.word(1)]
    })
    .goes_by_address(&[0x00a8_9af0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c4_fa60,
        shape::save_binary_forward(Ptr<_>, Ptr<_>)
    ))
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0x1000, 0x2000])])
    .setup(|e, case| {
        stand_ins(e);
        for callee in [0x00a5_d610, 0x00a5_d6e0, 0x00a8_9af0] {
            e.register(callee, |_, _| Ret::default());
        }
        vec![a_shape(e), case.word(1)]
    })
    .goes_by_address(&[0x00a8_9af0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c4_fab0,
        shape::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0x1000, 0x2000])])
    .setup(|e, case| {
        stand_ins(e);
        for callee in [0x00a5_d610, 0x00a5_d6e0, 0x00a8_9af0] {
            e.register(callee, |_, _| Ret::default());
        }
        vec![a_shape(e), case.word(1)]
    })
    .goes_by_address(&[0x00a8_9af0])
    .run()
    .assert_same();
    // RegisterStreamables normalizes the base answer's byte: false only for a zero AL.
    Diff::new(entry!(
        0x00c4_fa30,
        shape::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        let answer = [0u32, 1, 0x100][case.word(0) as usize];
        e.register_double(0x00a5_d2f0, move |_, _| answer.into_ret());
        vec![a_shape(e), 0x2000]
    })
    .run()
    .assert_same();
    // IsEqual answers the base's result byte.
    Diff::new(entry!(0x00c4_fa80, shape::is_equal(Ptr<_>, Ptr<_>) -> u8))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 0x100])])
        .setup(|e, case| {
            stand_ins(e);
            let answer = case.word(0);
            e.register_double(0x00a5_d470, move |_, _| answer.into_ret());
            vec![a_shape(e), a_shape(e)]
        })
        .run()
        .assert_same();
    // The deleting destructor frees the 0xc bytes only with bit 0 of the flags.
    Diff::new(entry!(
        0x00c4_fad0,
        shape::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0x101])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00a5_d3d0, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        vec![a_shape(e), case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460, 0x0066_b0d0, 0x00c5_faa0])
    .run()
    .assert_same();
    // GetRTTI is the class's constant RTTI address.
    Diff::new(entry!(0x00c4_fb00, shape::get_rtti() -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[])
        .setup(|e, _| {
            stand_ins(e);
            vec![]
        })
        .run()
        .assert_same();
}

/// A sphere (0x1c bytes) at `center` with `radius`.
fn sphere_at(e: &mut Engine, center: [f32; 3], radius: f32) -> u32 {
    let s = block(e, 0x1c, &[]);
    e.mem.set_u32(s, 0x0101_ea8c);
    for (i, v) in center.iter().enumerate() {
        e.mem.set_f32(s + 0xc + 4 * i as u32, *v);
    }
    e.mem.set_f32(s + 0x18, radius);
    s
}

/// The sphere's real vtable (0101ea8c) with its `QType` (0x8c) and `SetCenter` (0xb8) slots.
fn sphere_vtable(e: &mut Engine, set_center: u32, q_type: u32) {
    let mut slots = vec![0u32; 0x40];
    slots[0xb8 / 4] = set_center;
    slots[0x8c / 4] = q_type;
    e.put_vtable(0x0101_ea8c, &slots);
}

/// The point arithmetic the sphere tests reach: subtraction writes the offset, length and squared
/// length answer from it, at the running thread's precision as the exe's x87 does.
fn point_stand_ins(e: &mut Engine) {
    e.map(0x0101_2000, 0x1000);
    e.register(0x0043_9e90, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) + e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        ret(a[1])
    });
    e.register(0x0043_9180, |e, a| {
        let scale = f32::from_bits(a[1]);
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) * scale;
            e.mem.set_f32(a[0] + 4 * i, v);
        }
        ret(a[0])
    });
    e.register(0x0043_9ef0, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) - e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        ret(a[1])
    });
    e.register(0x0045_7990, |e, a| {
        let sum: f64 = (0..3)
            .map(|i| f64::from(e.mem.f32(a[0] + 4 * i)).powi(2))
            .sum();
        Ret {
            st0: sum.sqrt(),
            ..Ret::default()
        }
    });
    e.register(0x004a_7290, |e, a| {
        let sum: f64 = (0..3)
            .map(|i| f64::from(e.mem.f32(a[0] + 4 * i)).powi(2))
            .sum();
        Ret {
            st0: sum,
            ..Ret::default()
        }
    });
}

#[test]
fn multibound_sphere_forwarders_and_members() {
    const SLOT_SET_CENTER: u32 = 0x7200_0000;
    // The two LinkObject forwarders reach the shape's shared body, which reaches the scene's empty.
    Diff::new(entry!(0x00c3_8000, sphere::link_object_a(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x1000])])
        .setup(|e, case| {
            e.register(0x00a8_9af0, |_, _| Ret::default());
            vec![block(e, 0x1c, &[]), case.word(0)]
        })
        .goes_by_address(&[0x00a8_9af0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_fc50, sphere::link_object_b(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x1000])])
        .setup(|e, case| {
            e.register(0x00a8_9af0, |_, _| Ret::default());
            vec![block(e, 0x1c, &[]), case.word(0)]
        })
        .goes_by_address(&[0x00a8_9af0])
        .run()
        .assert_same();
    // The constructor runs the shape's and sets the sphere's vtable.
    Diff::new(entry!(0x00c4_fb10, sphere::construct(Ptr) -> Ptr))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register(0x00a5_d3a0, |_, _| Ret::default());
            vec![block(e, 0x1c, &[])]
        })
        .run()
        .assert_same();
    // The two register-streamables slots normalize the shape's byte.
    Diff::new(entry!(0x00c3_8020, sphere::register_streamables_a(Ptr, Ptr) -> bool))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let answer = [0u32, 1, 0x100][case.word(0) as usize];
            e.register_double(0x00a5_d2f0, move |_, _| answer.into_ret());
            vec![block(e, 0x1c, &[]), 0x2000]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_fc70, sphere::register_streamables_b(Ptr, Ptr) -> bool))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let answer = [0u32, 1, 0x100][case.word(0) as usize];
            e.register_double(0x00a5_d2f0, move |_, _| answer.into_ret());
            vec![block(e, 0x1c, &[]), 0x2000]
        })
        .run()
        .assert_same();
    // CreateClone allocates, constructs, copies the members and calls the clone's slot 0xbc.
    Diff::new(entry!(0x00c4_fb30, sphere::create_clone(Ptr, Ptr) -> Ptr))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x55])])
        .setup(|e, case| {
            sphere_vtable(e, SLOT_SET_CENTER, 0);
            e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
            e.register(0x00a5_d3a0, |_, _| Ret::default());
            e.register(0x00a5_d450, |_, _| Ret::default());
            e.register(SLOT_SET_CENTER, |_, _| Ret::default());
            let this = sphere_at(e, [1.0, 2.0, 3.0], f32::from_bits(0x7f80_0001));
            vec![this, case.word(0)]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
    // CopyMembers: the shape's copy, the clone's SetCenter with this centre, the radius copy.
    Diff::new(entry!(0x00c4_fbc0, sphere::copy_members(Ptr, Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            sphere_vtable(e, SLOT_SET_CENTER, 0);
            e.register(0x00a5_d450, |_, _| Ret::default());
            e.register(SLOT_SET_CENTER, |_, _| Ret::default());
            let this = sphere_at(e, [1.0, 2.0, 3.0], f32::from_bits(0x7fc0_1234));
            let clone = sphere_at(e, [9.0; 3], 0.5);
            e.mem.set_u32(this + 8, case.word(0));
            vec![this, clone, 0x4000]
        })
        .run()
        .assert_same();
    // The streaming slots.
    Diff::new(entry!(0x00c4_fc10, sphere::load_binary(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x100])])
        .setup(|e, case| {
            for callee in [
                0x00a5_d610,
                0x00a5_d2f0,
                0x00a89af0,
                0x00a59be0,
                0x00a69780,
                0x00a26df0,
                0x00a3da50,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            vec![block(e, 0x1c, &[]), case.word(0)]
        })
        .goes_by_address(&[0x00a89af0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_fca0, sphere::save_binary(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x100])])
        .setup(|e, case| {
            for callee in [
                0x00a5_d610,
                0x00a5_d2f0,
                0x00a89af0,
                0x00a59be0,
                0x00a69780,
                0x00a26df0,
                0x00a3da50,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            vec![block(e, 0x1c, &[]), case.word(0)]
        })
        .goes_by_address(&[0x00a89af0])
        .run()
        .assert_same();
    // IsEqual: the shape's answer, then the centres and the radius (a NaN is never equal).
    Diff::new(entry!(0x00c4_fce0, sphere::is_equal(Ptr, Ptr) -> bool))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let shape = case.word(0) != 0;
            e.register_double(0x00a5_d470, move |_, _| u32::from(shape).into_ret());
            let a = sphere_at(e, [1.0, 2.0, 3.0], 4.0);
            let b = sphere_at(e, [1.0, 2.0, 3.0], 4.0);
            match case.word(0) {
                2 => e.mem.set_f32(b + 0x10, 2.5),
                3 => e.mem.set_f32(b + 0x18, f32::NAN),
                4 => e.mem.set_f32(b + 0x18, 5.0),
                _ => {}
            }
            vec![a, b]
        })
        .run()
        .assert_same();
    // The stream creator: allocation fails or not.
    Diff::new(entry!(0x00c4_fdb0, sphere::create() -> Ptr))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x00a5_d3a0, |_, _| Ret::default());
            let fails = case.word(0) == 0;
            e.register_double(0x00aa_13e0, move |e, a| {
                if fails {
                    0u32.into_ret()
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
    // GetViewerStrings: each string added through a local word.
    Diff::new(entry!(0x00c4_fe30, sphere::get_viewer_strings(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.map(0x0120_3000, 0x1000);
            e.mem.set_u32(0x0120_3108, 0x77);
            e.register(0x00a5_d6e0, |_, _| Ret::default());
            e.register(0x00a7_d330, |_, _| ret(0x11));
            e.register(0x00a5_9af0, |_, _| ret(0x22));
            e.register(0x00a7_d550, |_, _| ret(0x33));
            e.register(0x0096_a610, |_, _| Ret::default());
            vec![sphere_at(e, [0.0; 3], 2.5), 0x9000]
        })
        .local_at(0x0096_a610, 1, 4)
        .run()
        .assert_same();
    // QType is 3.
    Diff::new(entry!(0x00c4_fec0, sphere::q_type(Ptr) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| vec![block(e, 0x20, &[])])
        .run()
        .assert_same();
    // GetNiBound copies the centre and the radius.
    Diff::new(entry!(0x00c5_0330, sphere::get_ni_bound(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            vec![
                sphere_at(e, [1.0, 2.0, 3.0], f32::from_bits(0x7f80_0001)),
                block(e, 0x10, &[]),
            ]
        })
        .run()
        .assert_same();
    // MakeDebugGeom does nothing.
    Diff::new(entry!(
        0x00c5_0370,
        sphere::make_debug_geom(Ptr, Ptr, Ptr, u32, u32, u32, u32)
    ))
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Flag])
    .setup(|_e, _| vec![0x1000, 0x2000, 0x3000, 1, 2, 3, 4])
    .run()
    .assert_same();
}

#[test]
fn multibound_sphere_bound_tests() {
    // CheckBound against a bound sphere: the centres' distance against this radius minus or plus
    // the other's.
    Diff::new(entry!(0x00c4_fed0, sphere::check_bound(Ptr, Ptr) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            point_stand_ins(e);
            let this = sphere_at(
                e,
                [1.0, 0.0, 0.0],
                [4.0, 2.0, 0.5, f32::NAN][case.word(0) as usize],
            );
            let other = block(e, 0x10, &[]);
            e.mem.set_f32(other, 0.0);
            e.mem.set_f32(other + 4, 0.0);
            e.mem.set_f32(other + 8, 0.0);
            e.mem.set_f32(
                other + 0xc,
                [1.0, 1.5, 9.0, f32::NAN][case.word(0) as usize],
            );
            vec![this, other]
        })
        .local_at(0x0043_9ef0, 1, 12)
        .local_at(0x0045_7990, 0, 12)
        .goes_by_address(&[0x0043_9ef0, 0x0045_7990, 0x0043_9e90, 0x0043_9180])
        .run()
        .assert_same();
    // CheckBound against the other shapes: QType 1 and 2 (boxes' vertices), 3 (a sphere), and an
    // unknown type.
    Diff::new(entry!(0x00c4_ff60, sphere::check_bound_other(Ptr, Ptr) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[1, 2, 3, 5])])
        .setup(|e, case| {
            point_stand_ins(e);
            e.map(0x011f_4000, 0x1000);
            sphere_vtable(e, 0, 0x7300_0003);
            let kind = case.word(0);
            let this = sphere_at(e, [0.0; 3], 2.0);
            let shape = if kind == 3 {
                sphere_at(e, [1.0, 0.0, 0.0], 1.0)
            } else {
                let s = block(e, 0x48, &[]);
                let vt = block(e, 0x90, &[]);
                e.mem.set_u32(s, vt);
                e.mem.set_u32(vt + 0x8c, 0x7300_0000 + kind);
                if kind == 2 {
                    // A real OBB: unit half extents, identity axis, at the origin.
                    for i in 0..3 {
                        e.mem.set_f32(s + 0x18 + 4 * i, 1.0);
                    }
                    for i in 0..9 {
                        e.mem
                            .set_f32(s + 0x24 + 4 * i, if i % 4 == 0 { 1.0 } else { 0.0 });
                    }
                }
                s
            };
            e.register_double(0x7300_0001, move |_, _| ret(1));
            e.register_double(0x7300_0002, move |_, _| ret(2));
            e.register_double(0x7300_0003, move |_, _| ret(3));
            e.register_double(0x7300_0005, move |_, _| ret(5));
            // Both box vertex makers write eight vertices: near (within radius 2) or far.
            let far = kind == 2;
            e.register_double(0x00c3_9270, move |e, a| {
                for v in 0..8 {
                    let base = a[1] + 12 * v;
                    let x = if far { 3.0 } else { 0.5 };
                    e.mem.set_f32(base, x);
                    e.mem.set_f32(base + 4, 0.0);
                    e.mem.set_f32(base + 8, 0.0);
                }
                Ret::default()
            });
            let other = block(e, 0x10, &[]);
            e.mem.set_u32(other + 0xc, shape);
            vec![this, other]
        })
        .local_at(0x0043_9ef0, 1, 12)
        .local_at(0x0045_7990, 0, 12)
        .goes_by_address(&[
            0x00c3_9270,
            0x0043_9ef0,
            0x0045_7990,
            0x004a_7290,
            0x0043_9e90,
            0x0043_9180,
        ])
        .run()
        .assert_same();
    // The frustum tests: the mask picks the planes, WhichSide answers per plane.
    Diff::new(entry!(0x00c5_0210, sphere::within_frustum(Ptr, Ptr) -> bool))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2, 0b101, 0b111111])])
        .setup(|e, case| {
            let frustum = block(e, 0x64, &[]);
            e.mem.set_u32(frustum + 0x60, case.word(0));
            e.register_double(0x004b_6100, move |_, a| {
                // Side 1 on the first plane, 2 on the second, 0 elsewhere.
                let side = if a[1] == frustum {
                    1
                } else if a[1] == frustum + 0x10 {
                    2
                } else {
                    0
                };
                ret(side)
            });
            vec![sphere_at(e, [1.0, 2.0, 3.0], 4.0), frustum]
        })
        .local_at(0x004b_6100, 0, 16)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_02a0, sphere::completely_within_frustum(Ptr, Ptr) -> bool))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2, 0b101, 0b111111])])
        .setup(|e, case| {
            let frustum = block(e, 0x64, &[]);
            e.mem.set_u32(frustum + 0x60, case.word(0));
            e.register_double(0x004b_6100, move |_, a| {
                // Side 1 on the first plane, 2 on the second, 0 elsewhere.
                let side = if a[1] == frustum {
                    1
                } else if a[1] == frustum + 0x10 {
                    2
                } else {
                    0
                };
                ret(side)
            });
            vec![sphere_at(e, [1.0, 2.0, 3.0], 4.0), frustum]
        })
        .local_at(0x004b_6100, 0, 16)
        .run()
        .assert_same();
    // QPointWithin: the radius against the distance to the point.
    Diff::new(entry!(0x00c5_0380, sphere::q_point_within(Ptr, Ptr) -> bool))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            point_stand_ins(e);
            let this = sphere_at(e, [0.0; 3], [1.0, 1.5, f32::NAN][case.word(0) as usize]);
            let point = block(e, 12, &[]);
            e.mem.set_f32(point, 1.0);
            vec![this, point]
        })
        .local_at(0x0043_9ef0, 1, 12)
        .local_at(0x0045_7990, 0, 12)
        .goes_by_address(&[0x0043_9ef0, 0x0045_7990, 0x0043_9e90, 0x0043_9180])
        .run()
        .assert_same();
}

/// An OBB (0x48 bytes) with `center`, `half` extents and the nine `axis` floats.
fn obb_at(e: &mut Engine, center: [f32; 3], half: [f32; 3], axis: [f32; 9]) -> u32 {
    let this = block(e, 0x48, &[]);
    e.mem.set_u32(this, 0x0101_e9a4);
    for (i, v) in center.iter().enumerate() {
        e.mem.set_f32(this + 0xc + 4 * i as u32, *v);
    }
    for (i, v) in half.iter().enumerate() {
        e.mem.set_f32(this + 0x18 + 4 * i as u32, *v);
    }
    for (i, v) in axis.iter().enumerate() {
        e.mem.set_f32(this + 0x24 + 4 * i as u32, *v);
    }
    this
}

const IDENTITY_AXIS: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// The OBB's real vtable with its `QType` (0x8c), sphere `CheckBound` (0x98) and `GetNiBound`
/// (0xa4) slots.
fn obb_vtable(e: &mut Engine, q_type: u32, check_bound: u32, get_ni_bound: u32) {
    let mut slots = vec![0u32; 0x2c];
    slots[0x8c / 4] = q_type;
    slots[0x98 / 4] = check_bound;
    slots[0xa4 / 4] = get_ni_bound;
    e.put_vtable(0x0101_e9a4, &slots);
}

#[test]
fn multibound_obb_members() {
    // LinkObject reaches the sphere file's shared body and the scene's empty.
    Diff::new(entry!(0x00c3_6430, obb::link_object(Ptr, Ptr)))
        .family_with_doubles(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x1000])])
        .setup(|e, case| {
            e.register(0x00a8_9af0, |_, _| Ret::default());
            vec![block(e, 0x48, &[]), case.word(0)]
        })
        .goes_by_address(&[0x00a8_9af0])
        .run()
        .assert_same();
    // The constructor runs the AABB constructor and sets the OBB vtable.
    Diff::new(entry!(0x00c3_6310, obb::construct(Ptr) -> Ptr))
        .family_with_doubles(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register(0x00c3_7ec0, |_, _| Ret::default());
            vec![block(e, 0x48, &[])]
        })
        .run()
        .assert_same();
    // CreateClone allocates, constructs and copies.
    Diff::new(entry!(0x00c3_6330, obb::create_clone(Ptr, Ptr) -> Ptr))
        .family_with_doubles(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x77])])
        .setup(|e, case| {
            e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
            e.register(0x00c3_7ec0, |_, _| Ret::default());
            e.register(0x00c3_7f70, |_, _| Ret::default());
            let this = obb_at(e, [1.0; 3], [2.0; 3], IDENTITY_AXIS);
            vec![this, case.word(0)]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
    // CopyMembers moves the nine axis words after the AABB part.
    Diff::new(entry!(0x00c3_63c0, obb::copy_members(Ptr, Ptr, Ptr)))
        .family_with_doubles(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.register(0x00c3_7f70, |_, _| Ret::default());
            let this = obb_at(
                e,
                [1.0; 3],
                [2.0; 3],
                [
                    f32::from_bits(0x7f80_0001),
                    0.0,
                    0.0,
                    0.0,
                    1.0,
                    0.0,
                    0.0,
                    0.0,
                    1.0,
                ],
            );
            let clone = obb_at(e, [9.0; 3], [9.0; 3], [0.0; 9]);
            vec![this, clone, case.word(0)]
        })
        .run()
        .assert_same();
    // The streaming slots.
    Diff::new(entry!(0x00c3_6400, obb::load_binary(Ptr, Ptr)))
        .family_with_doubles(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x100])])
        .setup(|e, case| {
            for callee in [0x00c3_7fc0, 0x00c3_8050, 0x00a5_9a30, 0x00a5_9a90] {
                e.register(callee, |_, _| Ret::default());
            }
            vec![block(e, 0x48, &[]), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_6480, obb::save_binary(Ptr, Ptr)))
        .family_with_doubles(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x100])])
        .setup(|e, case| {
            for callee in [0x00c3_7fc0, 0x00c3_8050, 0x00a5_9a30, 0x00a5_9a90] {
                e.register(callee, |_, _| Ret::default());
            }
            vec![block(e, 0x48, &[]), case.word(0)]
        })
        .run()
        .assert_same();
    // RegisterStreamables normalizes the shape's byte.
    Diff::new(entry!(0x00c3_6450, obb::register_streamables(Ptr, Ptr) -> bool))
        .family_with_doubles(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let answer = [0u32, 1, 0x100][case.word(0) as usize];
            e.register_double(0x00a5_d2f0, move |_, _| answer.into_ret());
            vec![block(e, 0x48, &[]), 0x2000]
        })
        .run()
        .assert_same();
    // IsEqual tests the matrix only after the box.
    Diff::new(entry!(0x00c3_64b0, obb::is_equal(Ptr, Ptr) -> bool))
        .family_with_doubles(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let box_equal = case.word(0) != 0;
            e.register_double(0x00c3_8090, move |_, _| u32::from(box_equal).into_ret());
            e.register_double(0x004d_9ae0, |_, a| u32::from(a[1] == 0x224).into_ret());
            let a = obb_at(e, [0.0; 3], [0.0; 3], IDENTITY_AXIS);
            let _b = obb_at(e, [0.0; 3], [0.0; 3], IDENTITY_AXIS);
            vec![
                a,
                if case.word(0) == 2 {
                    0x200
                } else {
                    0x200 + 0x24
                },
            ]
        })
        .run()
        .assert_same();
    // The factory.
    Diff::new(entry!(0x00c3_6500, obb::create() -> Ptr))
        .family_with_doubles(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x00c3_7ec0, |_, _| Ret::default());
            let fails = case.word(0) == 0;
            e.register_double(0x00aa_13e0, move |e, a| {
                if fails {
                    0u32.into_ret()
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
    // GetViewerStrings adds the type and the axis strings.
    Diff::new(entry!(0x00c3_6580, obb::get_viewer_strings(Ptr, Ptr)))
        .family_with_doubles(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.map(0x0120_2000, 0x1000);
            e.mem.set_u32(0x0120_2818, 0x4440);
            for callee in [0x00c3_8220, 0x00a7_d330, 0x00a5_98f0, 0x0096_a610] {
                e.register(callee, |_, _| Ret::default());
            }
            vec![block(e, 0x48, &[]), 0x9000]
        })
        .local_at(0x0096_a610, 1, 4)
        .run()
        .assert_same();
    // QType is 2.
    Diff::new(entry!(0x00c3_65e0, obb::q_type(Ptr) -> u32))
        .family_with_doubles(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| vec![block(e, 0x48, &[])])
        .run()
        .assert_same();
}

/// The point and leaf helpers the OBB geometry runs, doubled: their own Diffs are elsewhere.
const GEOMETRY_CALLEES: &[u32] = &[
    0x00c3_9270,
    0x004b_6190,
    0x0049_da80,
    0x0043_9e90,
    0x0043_9ef0,
    0x0043_9180,
    0x0045_7990,
    0x00ec_6cde,
];

fn geometry_stand_ins(e: &mut Engine) {
    e.register(0x004b_6190, |e, a| {
        let mut sum = 0.0f64;
        for i in 0..3 {
            sum += f64::from(e.mem.f32(a[0] + 4 * i)) * f64::from(e.mem.f32(a[1] + 4 * i));
        }
        Ret {
            st0: sum,
            ..Ret::default()
        }
    });
    e.register(0x0049_da80, |e, a| {
        let mut d = 0.0f64;
        for i in 0..3 {
            d += f64::from(e.mem.f32(a[0] + 4 * i)) * f64::from(e.mem.f32(a[1] + 4 * i));
        }
        d -= f64::from(e.mem.f32(a[0] + 0xc));
        ret(if d > 0.0 {
            2
        } else if d < 0.0 {
            1
        } else {
            0
        })
    });
    e.register(0x0043_9e90, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) + e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        ret(a[1])
    });
    e.register(0x0043_9ef0, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) - e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        ret(a[1])
    });
    e.register(0x0043_9180, |e, a| {
        let scale = f32::from_bits(a[1]);
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) * scale;
            e.mem.set_f32(a[0] + 4 * i, v);
        }
        ret(a[0])
    });
    e.register(0x0045_7990, |e, a| {
        let sum: f64 = (0..3)
            .map(|i| f64::from(e.mem.f32(a[0] + 4 * i)).powi(2))
            .sum();
        Ret {
            st0: sum.sqrt(),
            ..Ret::default()
        }
    });
    e.register(0x00ec_6cde, |_, a| {
        let mut at = 0;
        Ret {
            st0: f64::take(a, &mut at).abs(),
            ..Ret::default()
        }
    });
}

#[test]
fn multibound_obb_geometry() {
    // GetVertices: the axes from the box, scaled by the half extents, added or subtracted.
    Diff::new(entry!(0x00c3_7a00, obb::get_vertices(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.map(0x011f_4000, 0x1000);
            e.map(0x0101_2000, 0x1000);
            geometry_stand_ins(e);
            let this = obb_at(
                e,
                [10.0, 20.0, 30.0],
                [1.0, 2.0, 3.0],
                [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
            );
            vec![this, block(e, 96, &[])]
        })
        .goes_by_address(GEOMETRY_CALLEES)
        .run()
        .assert_same();
    // GetPlanes fills the normals and constants from the axis columns and the centre.
    Diff::new(entry!(0x00c3_7e00, obb::get_planes(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.map(0x011f_4000, 0x1000);
            e.map(0x0101_2000, 0x1000);
            geometry_stand_ins(e);
            e.mem.set_f32(0x011f_426c, 7.0);
            e.mem.set_f32(0x011f_4270, 8.0);
            e.mem.set_f32(0x011f_4274, 9.0);
            let this = obb_at(e, [1.0, 2.0, 3.0], [0.0; 3], IDENTITY_AXIS);
            vec![this, block(e, 48, &[])]
        })
        .goes_by_address(GEOMETRY_CALLEES)
        .run()
        .assert_same();
    // GetNiBound: the centre and the half extents' length.
    Diff::new(entry!(0x00c3_7110, obb::get_ni_bound(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            geometry_stand_ins(e);
            let this = obb_at(e, [1.0, 2.0, 3.0], [3.0, 4.0, 0.0], IDENTITY_AXIS);
            vec![this, block(e, 16, &[])]
        })
        .goes_by_address(GEOMETRY_CALLEES)
        .run()
        .assert_same();
    // CheckBound against a bound sphere: inside, touching and apart, plus a NaN.
    Diff::new(entry!(0x00c3_65f0, obb::check_bound(Ptr, Ptr) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x011f_4000, 0x1000);
            e.map(0x0101_2000, 0x1000);
            geometry_stand_ins(e);
            let this = obb_at(e, [0.0; 3], [1.0, 1.0, 1.0], IDENTITY_AXIS);
            let sphere = block(e, 16, &[]);
            let (x, r) =
                [(0.5f32, 0.25f32), (1.5, 1.0), (5.0, 1.0), (f32::NAN, 1.0)][case.word(0) as usize];
            e.mem.set_f32(sphere, x);
            e.mem.set_f32(sphere + 4, 0.0);
            e.mem.set_f32(sphere + 8, 0.0);
            e.mem.set_f32(sphere + 0xc, r);
            vec![this, sphere]
        })
        .goes_by_address(GEOMETRY_CALLEES)
        .run()
        .assert_same();
    // CheckBound against another shape: QType 1 (AABB vertices), 2 (OBB vertices), 3 (a bound) and
    // an unknown type.
    Diff::new(entry!(0x00c3_69b0, obb::check_bound_other(Ptr, Ptr) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[1, 2, 3, 5])])
        .setup(|e, case| {
            e.map(0x011f_4000, 0x1000);
            e.map(0x0101_2000, 0x1000);
            geometry_stand_ins(e);
            let kind = case.word(0);
            obb_vtable(e, 0x7400_0000 + kind, 0x7400_0100, 0x7400_0200);
            for k in 1..=5 {
                e.register_double(0x7400_0000 + k, move |_, _| ret(k));
            }
            e.register_double(0x7400_0100, |_, _| ret(7));
            e.register_double(0x7400_0200, |_, _| Ret::default());
            let this = obb_at(e, [0.0; 3], [1.0, 1.0, 1.0], IDENTITY_AXIS);
            let shape = block(e, 0x30, &[]);
            let shape_vtable = block(e, 0xb0, &[]);
            e.mem.set_u32(shape, shape_vtable);
            if kind == 3 {
                e.mem.set_u32(shape_vtable + 0x8c, 0x7400_0003);
                e.mem.set_u32(shape_vtable + 0xa4, 0x7400_0200);
            } else {
                e.mem.set_u32(shape_vtable + 0x8c, 0x7400_0000 + kind);
            }
            e.register_double(0x00c3_9270, |e, a| {
                for v in 0..8 {
                    let at = a[1] + 12 * v;
                    e.mem.set_f32(at, 0.5);
                    e.mem.set_f32(at + 4, -0.5);
                    e.mem.set_f32(at + 8, 0.25);
                }
                Ret::default()
            });
            let other = block(e, 0x10, &[]);
            e.mem.set_u32(other + 0xc, shape);
            vec![this, other]
        })
        .goes_by_address(GEOMETRY_CALLEES)
        .run()
        .assert_same();
    // The frustum tests: the mask picks the planes, the planes decide the sides, the third half
    // extent whether only odd vertices are tested.
    Diff::new(entry!(0x00c3_6f20, obb::within_frustum(Ptr, Ptr) -> bool))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 0b11, 0b111111]), Input::Flag])
        .setup(|e, case| {
            e.map(0x011f_4000, 0x1000);
            e.map(0x0101_2000, 0x1000);
            geometry_stand_ins(e);
            let third = if case.word(1) == 0 { 1.0 } else { 0.0 };
            let this = obb_at(e, [0.0; 3], [1.0, 1.0, third], IDENTITY_AXIS);
            let frustum = block(e, 0x64, &[]);
            e.mem.set_u32(frustum + 0x60, case.word(0));
            // Plane 0 far outside (all vertices outside), plane 1 through the origin.
            e.mem.set_f32(frustum, 1.0);
            e.mem.set_f32(frustum + 0xc, -100.0);
            e.mem.set_f32(frustum + 0x10, 1.0);
            e.mem.set_f32(frustum + 0x1c, 0.0);
            vec![this, frustum]
        })
        .goes_by_address(GEOMETRY_CALLEES)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_7050, obb::completely_within_frustum(Ptr, Ptr) -> bool))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 0b11, 0b111111]), Input::Flag])
        .setup(|e, case| {
            e.map(0x011f_4000, 0x1000);
            e.map(0x0101_2000, 0x1000);
            geometry_stand_ins(e);
            let third = if case.word(1) == 0 { 1.0 } else { 0.0 };
            let this = obb_at(e, [0.0; 3], [1.0, 1.0, third], IDENTITY_AXIS);
            let frustum = block(e, 0x64, &[]);
            e.mem.set_u32(frustum + 0x60, case.word(0));
            // Plane 0 far outside (all vertices outside), plane 1 through the origin.
            e.mem.set_f32(frustum, 1.0);
            e.mem.set_f32(frustum + 0xc, -100.0);
            e.mem.set_f32(frustum + 0x10, 1.0);
            e.mem.set_f32(frustum + 0x1c, 0.0);
            vec![this, frustum]
        })
        .goes_by_address(GEOMETRY_CALLEES)
        .run()
        .assert_same();
    // QPointWithin uses the tolerance.
    Diff::new(entry!(0x00c3_78c0, obb::q_point_within(Ptr, Ptr) -> bool))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x011f_4000, 0x1000);
            e.map(0x0101_6000, 0x1000);
            e.set_global(0x0101_6408, 0.01f64);
            geometry_stand_ins(e);
            e.register(0x00a6_9940, |_, _| Ret::default());
            let this = obb_at(e, [0.0; 3], [1.0, 1.0, 1.0], IDENTITY_AXIS);
            let p = block(e, 12, &[]);
            e.mem
                .set_f32(p, [0.0, 0.0, f32::NAN][case.word(0) as usize]);
            e.mem
                .set_f32(p + 4, [1.005, 0.0, 0.0][case.word(0) as usize]);
            e.mem.set_f32(p + 8, [0.0, 1.5, 0.0][case.word(0) as usize]);
            vec![this, p]
        })
        .goes_by_address(GEOMETRY_CALLEES)
        .run()
        .assert_same();
    // MakeDebugGeom fills the two geometries.
    Diff::new(entry!(
        0x00c3_7150,
        obb::make_debug_geom(Ptr, Ptr, Ptr, u32, u32, u32, u32)
    ))
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.map(0x011f_4000, 0x1000);
        e.map(0x0101_2000, 0x1000);
        e.map(0x011a_9000, 0x1000);
        geometry_stand_ins(e);
        for i in 0..4u32 {
            e.mem.set_u32(0x011a_9be0 + 4 * i, 0xc0 + i);
        }
        let geometry = |e: &mut Engine| {
            let object = block(e, 0xc0, &[]);
            let data = block(e, 0x44, &[]);
            e.mem.set_u32(object + 0xb8, data);
            for (field, size) in [(0x20u32, 36 * 12), (0x28, 36 * 16), (0x40, 24)] {
                let block = block(e, size, &[]);
                e.mem.set_u32(data + field, block);
            }
            object
        };
        let lines = geometry(e);
        let triangles = geometry(e);
        let list = block(e, 72, &[]);
        e.register_double(0x00a7_b850, move |_, _| list.into_ret());
        let this = obb_at(e, [10.0, 0.0, 0.0], [1.0, 1.0, 1.0], IDENTITY_AXIS);
        let colors = if case.word(0) == 0 {
            [0u32, 1, 2, 3]
        } else {
            [0xffff_ffff, 0, 0x8000_0000, 7]
        };
        vec![
            this, lines, triangles, colors[0], colors[1], colors[2], colors[3],
        ]
    })
    .local_at(0x0043_9ef0, 1, 12)
    .goes_by_address(GEOMETRY_CALLEES)
    .run()
    .assert_same();
}

/// The multi-bound vtable's `CreateClone` slot (0x48) the member copy calls.
fn multi_bound_vtable(e: &mut Engine) {
    let mut slots = vec![0u32; 0x50];
    slots[0x48 / 4] = 0x8600;
    e.put_vtable(0x7100_0000, &slots);
    e.register(0x8600, |_, _| Ret::default());
}

/// The `NiPointer` assignment (native in the scene family): its words stored, with the empty
/// name's page the scene's code reads.
fn pointer_assign_stand_in(e: &mut Engine) {
    e.map(0x0109_b000, 0x1000);
    e.register(0x0066_b0d0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
}

#[test]
fn multibound_node_members() {
    // The constructors: every callee is a stand-in; the pointer assignment stores.
    Diff::new(entry!(0x00c4_6970, node::construct(Ptr) -> Ptr))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag, Input::Of(&[0, 0x1000])])
        .setup(|e, case| {
            e.map(0x0109_b000, 0x1000);
            e.map(0x011f_4000, 0x1000);
            e.register(0x00c5_f570, |_, a| ret(a[0]));
            e.register(0x00c5_f680, |_, a| ret(a[0]));
            e.register(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register(0x00fd_f1c0, |_, _| Ret::default());
            let this = block(e, 0xb4, &[]);
            e.mem.set_u32(this + 0xac, case.word(0));
            e.mem.set_u32(this + 0x30, 0x55);
            vec![this, case.word(1)]
        })
        .goes_by_address(&[0x00c5_f570, 0x00c5_f680, 0x0066_b0d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_6a40, node::construct_with_word(Ptr, u32) -> Ptr))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag, Input::Of(&[0, 0x1000])])
        .setup(|e, case| {
            e.map(0x0109_b000, 0x1000);
            e.map(0x011f_4000, 0x1000);
            e.register(0x00c5_f570, |_, a| ret(a[0]));
            e.register(0x00c5_f680, |_, a| ret(a[0]));
            e.register(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register(0x00fd_f1c0, |_, _| Ret::default());
            let this = block(e, 0xb4, &[]);
            e.mem.set_u32(this + 0xac, case.word(0));
            e.mem.set_u32(this + 0x30, 0x55);
            vec![this, case.word(1)]
        })
        .goes_by_address(&[0x00c5_f570, 0x00c5_f680, 0x0066_b0d0])
        .run()
        .assert_same();
    // The destructor drops the multi-bound and runs the BSNiNode destructor.
    Diff::new(entry!(0x00c4_6af0, node::destruct(Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            pointer_assign_stand_in(e);
            e.register(0x00fd_f1c4, |e, a| {
                let n = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], n);
                ret(n)
            });
            e.register(0x00c5_faa0, |_, _| Ret::default());
            let this = block(e, 0xb4, &[]);
            let held = block(e, 0x10, &[]);
            e.mem.set_u32(held, 0x7000);
            e.mem.set_u32(held + 4, case.word(0));
            e.mem.set_u32(this + 0xac, held);
            vec![this]
        })
        .goes_by_address(&[0x00c5_faa0, 0x0066_b0d0])
        .run()
        .assert_same();
    // CreateClone: allocation, construction, copy.
    Diff::new(entry!(0x00c4_6ba0, node::create_clone(Ptr, Ptr) -> Ptr))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x4000])])
        .setup(|e, case| {
            e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
            e.register(0x00fd_f1c0, |_, _| Ret::default());
            e.register(0x00c5_f570, |_, a| ret(a[0]));
            e.register(0x00c5_fb60, |_, _| Ret::default());
            pointer_assign_stand_in(e);
            let this = block(e, 0xb4, &[]);
            multi_bound_vtable(e);
            let bound = block(e, 0x10, &[]);
            e.mem.set_u32(bound, 0x7100_0000);
            e.mem.set_u32(this + 0xac, bound);
            e.mem.set_u32(this + 0xb0, 2);
            vec![this, case.word(0)]
        })
        .goes_by_address(&[0x0066_b0d0, 0x00c5_f570, 0x00c5_fb60, 0x00aa_13e0])
        .run()
        .assert_same();
    // CopyMembers.
    Diff::new(entry!(0x00c4_6c30, node::copy_members(Ptr, Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x4000])])
        .setup(|e, case| {
            e.register(0x00c5_fb60, |_, _| Ret::default());
            pointer_assign_stand_in(e);
            multi_bound_vtable(e);
            let this = block(e, 0xb4, &[]);
            let clone = block(e, 0xb4, &[]);
            let bound = block(e, 0x60, &[]);
            e.mem.set_u32(bound, 0x7100_0000);
            e.mem.set_u32(this + 0xac, bound);
            e.mem.set_u32(this + 0xb0, 2);
            vec![this, clone, case.word(0)]
        })
        .goes_by_address(&[0x0066_b0d0, 0x00c5_fb60])
        .run()
        .assert_same();
    // The streaming slots.
    Diff::new(entry!(0x00c4_6ca0, node::load_binary(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x5000])])
        .setup(|e, _case| {
            for callee in [0x00a5_dd40, 0x00a5_e880, 0x00a6_45b0] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = block(e, 0xb4, &[]);
            let bound = block(e, 0x10, &[]);
            e.mem.set_u32(this + 0xac, bound);
            let stream = block(e, 0x40, &[]);
            let vt = block(e, 0x40, &[]);
            e.mem.set_u32(stream, vt);
            e.mem.set_u32(vt + 0x30, 0x8700);
            e.register(0x8700, |_, _| Ret::default());
            vec![this, stream]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_6d60, node::save_binary(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x5000])])
        .setup(|e, _case| {
            for callee in [0x00a5_dd40, 0x00a5_e880, 0x00a6_45b0] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = block(e, 0xb4, &[]);
            let bound = block(e, 0x10, &[]);
            e.mem.set_u32(this + 0xac, bound);
            let stream = block(e, 0x40, &[]);
            let vt = block(e, 0x40, &[]);
            e.mem.set_u32(stream, vt);
            e.mem.set_u32(vt + 0x30, 0x8700);
            e.register(0x8700, |_, _| Ret::default());
            vec![this, stream]
        })
        .run()
        .assert_same();
    // LinkObject assigns the stream's object to the multi-bound.
    Diff::new(entry!(0x00c4_6cd0, node::link_object(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 0x5000])])
        .setup(|e, case| {
            e.register(0x00a5_e9d0, |_, _| Ret::default());
            e.register(0x00a6_3430, |_, _| ret(0x7777));
            pointer_assign_stand_in(e);
            vec![block(e, 0xb4, &[]), case.word(0)]
        })
        .goes_by_address(&[0x0066_b0d0, 0x00c5_fb60])
        .run()
        .assert_same();
    // RegisterStreamables normalizes the base's byte and passes the multi-bound on.
    Diff::new(entry!(0x00c4_6d10, node::register_streamables(Ptr, Ptr) -> bool))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let answer = [0u32, 1, 0x100][case.word(0) as usize];
            e.register_double(0x00a5_e5b0, move |_, _| answer.into_ret());
            let this = block(e, 0xb4, &[]);
            let bound = block(e, 0x10, &[]);
            let vt = block(e, 0x60, &[]);
            e.mem.set_u32(bound, vt);
            e.mem.set_u32(vt + 0x54, 0x8800);
            e.register(0x8800, |_, _| Ret::default());
            e.mem.set_u32(this + 0xac, bound);
            vec![this, 0x5000]
        })
        .run()
        .assert_same();
    // IsEqual replaces the base's answer by the multi-bounds' comparison.
    Diff::new(entry!(0x00c4_6da0, node::is_equal(Ptr, Ptr) -> bool))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.register(0x00a5_e600, |_, _| 1u32.into_ret());
            let a = block(e, 0xb4, &[]);
            let b = block(e, 0xb4, &[]);
            e.mem.set_u32(a + 0xac, case.word(0));
            e.mem.set_u32(b + 0xac, 5);
            vec![a, b]
        })
        .run()
        .assert_same();
    // The factory.
    Diff::new(entry!(0x00c4_6df0, node::create() -> Ptr))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x00fd_f1c0, |_, _| Ret::default());
            e.register(0x0066_b0d0, |_, _| Ret::default());
            e.register(0x00c5_f570, |_, a| ret(a[0]));
            let fails = case.word(0) == 0;
            e.register_double(0x00aa_13e0, move |e, a| {
                if fails {
                    0u32.into_ret()
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            vec![]
        })
        .goes_by_address(&[0x00c5_f570, 0x0066_b0d0, 0x00aa_13e0])
        .run()
        .assert_same();
    // GetViewerStrings: the class name and the mode name.
    Diff::new(entry!(0x00c4_6e70, node::get_viewer_strings(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0120_2000, 0x1000);
            e.mem.set_u32(0x0120_2e74, 0x0102_0300);
            e.register(0x00a5_ea70, |_, _| Ret::default());
            e.register(0x00a7_d330, |_, a| ret(a[0] + 1));
            e.register(0x00a7_d5e0, |_, a| ret(a[1] + 2));
            e.register(0x0096_a610, |_, _| Ret::default());
            let this = block(e, 0xb4, &[]);
            let bound = block(e, 0x10, &[]);
            let shape = block(e, 0x10, &[]);
            let vt = block(e, 0x70, &[]);
            e.mem.set_u32(shape, vt);
            e.mem.set_u32(vt + 0x60, 0x8900);
            e.register(0x8900, |_, _| Ret::default());
            e.mem.set_u32(this + 0xac, bound);
            e.mem
                .set_u32(bound + 0xc, if case.word(0) == 2 { 0 } else { shape });
            e.mem.set_u32(this + 0xb0, case.word(0));
            vec![this, 0x9000]
        })
        .local_at(0x0096_a610, 1, 4)
        .run()
        .assert_same();
    // The nearest multi-bound node up the parents: the found node is asked twice.
    Diff::new(entry!(0x00c4_74a0, node::nearest_multi_bound_node(Ptr) -> Ptr))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let vt = block(e, 0x20, &[]);
            e.mem.set_u32(vt + 8, 0x8200);
            e.register_double(0x8200, |e, a| {
                if e.mem.u32(a[0] + 0x10) != 0 {
                    ret(0x0120_2e74)
                } else {
                    ret(0)
                }
            });
            let child = block(e, 0x20, &[]);
            let parent = block(e, 0x20, &[]);
            let root = block(e, 0x20, &[]);
            for o in [child, parent, root] {
                e.mem.set_u32(o, vt);
                e.mem.set_u32(o + 0x18, 0);
                e.mem.set_u32(o + 0x10, 0);
            }
            e.mem.set_u32(child + 0x18, parent);
            e.mem.set_u32(parent + 0x18, root);
            if case.word(0) != 2 {
                e.mem.set_u32(root + 0x10, 1);
            }
            if case.word(0) == 0 {
                e.mem.set_u32(parent + 0x10, 1);
            }
            vec![child]
        })
        .run()
        .assert_same();
    // The shape checks answer the callee's word.
    Diff::new(entry!(0x00c4_7530, node::q_point_within(Ptr, Ptr) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let shape = block(e, 0x40, &[]);
            let vt = block(e, 0x120, &[]);
            e.mem.set_u32(shape, vt);
            for slot in [0x8c, 0x98, 0x94] {
                e.mem.set_u32(vt + slot, 0x8400 + slot);
            }
            e.register_double(0x848c, |_, _| ret(0x1234_5601));
            e.register_double(0x8498, |_, a| ret(a[1] + 1));
            e.register_double(0x8494, |_, a| ret(a[1] + 2));
            let this = block(e, 0xb4, &[]);
            let bound = block(e, 0x10, &[]);
            let bound_vt = block(e, 0x90, &[]);
            e.mem.set_u32(bound, bound_vt);
            e.mem.set_u32(bound_vt + 0x8c, 0x848c);
            e.mem.set_u32(bound + 0xc, shape);
            e.mem.set_u32(this + 0xac, bound);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_7570, node::check_bound(Ptr, Ptr) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let shape = block(e, 0x40, &[]);
            let vt = block(e, 0x120, &[]);
            e.mem.set_u32(shape, vt);
            for slot in [0x8c, 0x98, 0x94] {
                e.mem.set_u32(vt + slot, 0x8400 + slot);
            }
            e.register_double(0x848c, |_, _| ret(0x1234_5601));
            e.register_double(0x8498, |_, a| ret(a[1] + 1));
            e.register_double(0x8494, |_, a| ret(a[1] + 2));
            let this = block(e, 0xb4, &[]);
            let bound = block(e, 0x10, &[]);
            let bound_vt = block(e, 0x90, &[]);
            e.mem.set_u32(bound, bound_vt);
            e.mem.set_u32(bound_vt + 0x8c, 0x848c);
            e.mem.set_u32(bound + 0xc, shape);
            e.mem.set_u32(this + 0xac, bound);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_75c0, node::check_bound_ov2(Ptr, Ptr) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let shape = block(e, 0x40, &[]);
            let vt = block(e, 0x120, &[]);
            e.mem.set_u32(shape, vt);
            for slot in [0x8c, 0x98, 0x94] {
                e.mem.set_u32(vt + slot, 0x8400 + slot);
            }
            e.register_double(0x848c, |_, _| ret(0x1234_5601));
            e.register_double(0x8498, |_, a| ret(a[1] + 1));
            e.register_double(0x8494, |_, a| ret(a[1] + 2));
            let this = block(e, 0xb4, &[]);
            let bound = block(e, 0x10, &[]);
            let bound_vt = block(e, 0x90, &[]);
            e.mem.set_u32(bound, bound_vt);
            e.mem.set_u32(bound_vt + 0x8c, 0x848c);
            e.mem.set_u32(bound + 0xc, shape);
            e.mem.set_u32(this + 0xac, bound);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    // The deleting destructor frees 0xb4 bytes only with bit 0.
    Diff::new(entry!(
        0x00c4_7610,
        node::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.register(0x0066_b0d0, |_, _| Ret::default());
        e.register(0x00c5_faa0, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        vec![block(e, 0xb4, &[]), case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460, 0x0066_b0d0, 0x00c5_faa0])
    .run()
    .assert_same();
    // The occluder test: the mode words, the shape's answer and the planes.
    Diff::new(entry!(
        0x00c4_7150,
        node::visible_against_active_occluders(Ptr, u32, u32, u32, Ptr, Ptr) -> bool
    ))
    .family(&multibound::MULTIBOUND)
    .inputs(&[
        Input::Of(&[0, 1, 3, 4]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        e.register(0x0045_c620, |_, _| Ret::default());
        e.register(0x00c3_3870, |_, _| Ret::default());
        let shape = block(e, 0x24, &[]);
        let vt = block(e, 0xb0, &[]);
        e.mem.set_u32(shape, vt);
        let answer = case.word(1);
        e.register_double(0x8500, move |_, _| answer.into_ret());
        e.mem.set_u32(vt + 0xa0, 0x8500);
        let this = block(e, 0xb4, &[]);
        let bound = block(e, 0x10, &[]);
        e.mem.set_u32(bound + 0xc, shape);
        e.mem.set_u32(this + 0xac, bound);
        let culler = block(e, 0xa0, &[]);
        e.mem.set_u32(culler + 0x90, case.word(0));
        let occluder = if case.word(2) == 0 {
            0
        } else {
            block(e, 0x44, &[])
        };
        vec![this, 1, 2, 3, culler, occluder]
    })
    .local_at(0x0045_c620, 0, 0x6c)
    .run()
    .assert_same();
}

/// A room (0xec bytes) with `children` and a multi-bound whose shape is at `shape`.
fn room_at(e: &mut Engine, children: &[u32], shape: u32) -> u32 {
    let r = block(e, 0xec, &[]);
    let base = block(e, 4 * (children.len() as u32).max(1), children);
    e.mem.set_u32(r + 0xa0, base);
    e.mem.set_u16(r + 0xa6, children.len() as u16);
    e.mem.set_u16(r + 0xa8, children.len() as u16);
    if shape != 0 {
        let bound = block(e, 0x10, &[]);
        e.mem.set_u32(bound + 0xc, shape);
        e.mem.set_u32(r + 0xac, bound);
    }
    r
}

#[test]
fn multibound_room_members() {
    // The constructor: the node base, the vtable, the lists, the light array and the flag.
    Diff::new(entry!(0x00c3_9640, room::construct(Ptr) -> Ptr))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.map(0x0109_b000, 0x1000);
            e.map(0x011f_4000, 0x1000);
            e.register(0x00c3_a220, |_, _| Ret::default());
            e.register(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register(0x00fd_f1c0, |_, _| Ret::default());
            let r = block(e, 0xec, &[]);
            for offset in (0xb4u32..0xe8).step_by(4) {
                e.mem.set_u32(r + offset, 0xdddd_dddd);
            }
            vec![r]
        })
        .goes_by_address(&[0x00c5_f570, 0x0066_b0d0])
        .run()
        .assert_same();
    // The destructor: every member emptied in the exe's order.
    Diff::new(entry!(0x00c3_9770, room::destruct(Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.map(0x0109_b000, 0x1000);
            e.map(0x011f_4000, 0x1000);
            for callee in [
                0x00b7_1300,
                0x004e_d900,
                0x00c3_a2e0,
                0x00b5_af80,
                0x0045_c520,
                0x0066_b0d0,
                0x00fd_f1c4,
                0x00c5_faa0,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            let r = block(e, 0xec, &[]);
            e.mem.set_u32(r + 0xcc, case.word(0) * 0x9000);
            vec![r]
        })
        .goes_by_address(&[0x00b5_af80, 0x0066_b0d0, 0x00c5_faa0, 0x00fd_f1c4])
        .run()
        .assert_same();
    // OnVisible: the shape state decides whether the children are culled, in the room's mode.
    Diff::new(entry!(0x00c3_9890, room::on_visible(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            e.register(0x00a5_9e00, |_, _| Ret::default());
            e.register(0x00c4_9850, |_, _| Ret::default());
            let shape = block(e, 0x10, &[]);
            e.mem.set_u32(shape + 8, case.word(0));
            let (a, b) = (block(e, 0x40, &[]), block(e, 0x40, &[]));
            let r = room_at(e, &[a, 0, b], shape);
            e.mem.set_u32(r + 0xb0, case.word(1));
            e.mem
                .set_u16(r + 0xbc, u16::try_from(case.word(2)).unwrap());
            e.mem.set_u32(r + 0xcc, case.word(3) * 0x9000);
            let culler = block(e, 0x100, &[]);
            e.mem.set_u32(culler + 0x90, case.word(1));
            e.mem.set_u32(culler + 0xc0, 0x5555);
            vec![r, culler]
        })
        .local_at(0x00a5_9e00, 1, 0x100)
        .run()
        .assert_same();
    // The occluder list's add and remove.
    Diff::new(entry!(0x00c3_9a80, room::add_occluder(Ptr, u32)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x0043_a010, |e, a| ret(e.mem.alloc(a[0])));
            e.register(0x0055_9a70, |_, _| Ret::default());
            e.register(0x00c3_a250, |_, _| Ret::default());
            vec![block(e, 0xec, &[]), case.word(0) * 0x6000]
        })
        .local_at(0x00c3_a250, 1, 4)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_9ad0, room::remove_occluder(Ptr, u32)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x0043_a010, |e, a| ret(e.mem.alloc(a[0])));
            e.register(0x0055_9a70, |_, _| Ret::default());
            e.register(0x00c3_a250, |_, _| Ret::default());
            vec![block(e, 0xec, &[]), case.word(0) * 0x6000]
        })
        .local_at(0x00c3_a250, 1, 4)
        .run()
        .assert_same();
    // The small slots.
    Diff::new(entry!(0x00c3_a080, room::slot_48(Ptr, u32) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register(0x00a5_d470, |_, a| ret(a[0].wrapping_add(0x1001)));
            vec![0x4000, 0x5000]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_a090, room::slot_5c(Ptr, Ptr) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register(0x00a5_d470, |_, a| ret(a[0].wrapping_add(0x1001)));
            vec![0x4000, 0x5000]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_a100, room::slot_50(Ptr, u32)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register(0x00a5_d470, |_, a| ret(a[0].wrapping_add(0x1001)));
            vec![0x4000, 0x5000]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_a110, room::slot_4c(Ptr, u32)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register(0x00a5_d470, |_, a| ret(a[0].wrapping_add(0x1001)));
            vec![0x4000, 0x5000]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_a120, room::slot_58(Ptr, u32)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register(0x00a5_d470, |_, a| ret(a[0].wrapping_add(0x1001)));
            vec![0x4000, 0x5000]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_a130, room::slot_54(Ptr, u32) -> bool))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register(0x00a5_d470, |_, a| ret(a[0].wrapping_add(0x1001)));
            vec![0x4000, 0x5000]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_a610, room::get_rtti(Ptr) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register(0x00a5_d470, |_, a| ret(a[0].wrapping_add(0x1001)));
            vec![0x4000, 0x5000]
        })
        .run()
        .assert_same();
    // Viewer strings: the node's, then the class name through a local word.
    Diff::new(entry!(0x00c3_a0c0, room::get_viewer_strings(Ptr, Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.map(0x0120_2000, 0x1000);
            e.mem.set_u32(0x0120_2828, 0x0102_0300);
            e.register(0x00a5_ea70, |_, _| Ret::default());
            e.register(0x00a7_d330, |_, a| ret(a[0] + 1));
            e.register(0x00a7_d5e0, |_, a| ret(a[1] + 2));
            e.register(0x0096_a610, |_, _| Ret::default());
            vec![block(e, 0xec, &[]), 0x9000]
        })
        .local_at(0x0096_a610, 1, 4)
        .run()
        .assert_same();
    // The light array's destructor and deleting destructor.
    Diff::new(entry!(0x00c3_a620, room::light_array_destruct(Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register(0x00b5_af80, |_, _| Ret::default());
            vec![block(e, 0x10, &[])]
        })
        .goes_by_address(&[0x00b5_af80])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c3_a6a0,
        room::light_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.register(0x00b5_af80, |_, _| Ret::default());
        e.register(0x00aa_4060, |_, _| Ret::default());
        vec![block(e, 0x10, &[]), case.word(0)]
    })
    .goes_by_address(&[0x00b5_af80])
    .run()
    .assert_same();
    // The room's deleting destructor.
    Diff::new(entry!(
        0x00c3_a140,
        room::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.map(0x0109_b000, 0x1000);
        e.map(0x011f_4000, 0x1000);
        for callee in [
            0x00b7_1300,
            0x004e_d900,
            0x00c3_a2e0,
            0x00b5_af80,
            0x0045_c520,
            0x0066_b0d0,
            0x00fd_f1c4,
            0x00c5_faa0,
            0x00aa_1460,
        ] {
            e.register(callee, |_, _| Ret::default());
        }
        vec![block(e, 0xec, &[]), case.word(0)]
    })
    .goes_by_address(&[
        0x00b5_af80,
        0x0066_b0d0,
        0x00c5_faa0,
        0x00fd_f1c4,
        0x00aa_1460,
    ])
    .run()
    .assert_same();
    // The allocator bits scale the count by four.
    Diff::new(entry!(0x00c3_a640, room::allocate(Ptr, u32) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 3, 0x10])])
        .setup(|e, case| {
            e.register(0x00aa_3e40, |_, a| ret(a[1] + 0x1000));
            e.register(0x00aa_4150, |_, a| ret(a[1] + a[2]));
            vec![0, case.word(0), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_a670, room::reallocate(Ptr, u32, u32) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 3, 0x10])])
        .setup(|e, case| {
            e.register(0x00aa_3e40, |_, a| ret(a[1] + 0x1000));
            e.register(0x00aa_4150, |_, a| ret(a[1] + a[2]));
            vec![0, case.word(0), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn multibound_room_bounds() {
    // QPointWithin: the room's own bound, then the joined ones until one holds the point.
    Diff::new(entry!(0x00c3_9b00, room::q_point_within(Ptr, Ptr) -> bool))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let shape = block(e, 0x10, &[]);
            let vt = block(e, 0x90, &[]);
            e.mem.set_u32(shape, vt);
            e.mem.set_u32(vt + 0x8c, 0x8800);
            let own_answer = case.word(0);
            e.register_double(0x8800, move |_, _| own_answer.into_ret());
            let r = room_at(e, &[], shape);
            // The room's own multi-bound is the first asked, through its own vtable.
            let bound = e.mem.u32(r + 0xac);
            let bound_vt = block(e, 0x90, &[]);
            e.mem.set_u32(bound, bound_vt);
            e.mem.set_u32(bound_vt + 0x8c, 0x8800);
            let joined: Vec<u32> = (0..2)
                .map(|_| {
                    let j = block(e, 0x10, &[]);
                    let jvt = block(e, 0x90, &[]);
                    e.mem.set_u32(j, jvt);
                    e.mem.set_u32(jvt + 0x8c, 0x8800);
                    j
                })
                .collect();
            let mut head = 0;
            for j in joined.iter().rev() {
                head = block(e, 0xc, &[head, 0, *j]);
            }
            e.mem.set_u32(r + 0xd0, head);
            e.mem.set_u32(r + 0xd8, 2);
            vec![r, 0x50]
        })
        .run()
        .assert_same();
    // CheckBound and its other overload merge the joined answers.
    Diff::new(entry!(0x00c3_9bb0, room::check_bound(Ptr, Ptr) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let shape = block(e, 0x10, &[]);
            let vt = block(e, 0xb0, &[]);
            e.mem.set_u32(shape, vt);
            for slot in [0x98, 0x94] {
                e.mem.set_u32(vt + slot, 0x8900 + slot);
            }
            let own_answer = case.word(0);
            e.register_double(0x8998, move |_, _| own_answer.into_ret());
            e.register_double(0x8994, move |_, _| own_answer.into_ret());
            let r = room_at(e, &[], shape);
            let joined: Vec<u32> = (0..2)
                .map(|_| {
                    let j = block(e, 0x10, &[]);
                    let jshape = block(e, 0x10, &[]);
                    let jvt = block(e, 0xb0, &[]);
                    e.mem.set_u32(jshape, jvt);
                    for slot in [0x98, 0x94] {
                        e.mem.set_u32(jvt + slot, 0x8900 + slot);
                    }
                    e.mem.set_u32(j + 0xc, jshape);
                    j
                })
                .collect();
            let mut head = 0;
            for j in joined.iter().rev() {
                head = block(e, 0xc, &[head, 0, *j]);
            }
            e.mem.set_u32(r + 0xd0, head);
            e.mem.set_u32(r + 0xd8, 2);
            vec![r, 0x60]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_9c80, room::check_bound_ov2(Ptr, Ptr) -> u32))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let shape = block(e, 0x10, &[]);
            let vt = block(e, 0xb0, &[]);
            e.mem.set_u32(shape, vt);
            for slot in [0x98, 0x94] {
                e.mem.set_u32(vt + slot, 0x8900 + slot);
            }
            let own_answer = case.word(0);
            e.register_double(0x8998, move |_, _| own_answer.into_ret());
            e.register_double(0x8994, move |_, _| own_answer.into_ret());
            let r = room_at(e, &[], shape);
            let joined: Vec<u32> = (0..2)
                .map(|_| {
                    let j = block(e, 0x10, &[]);
                    let jshape = block(e, 0x10, &[]);
                    let jvt = block(e, 0xb0, &[]);
                    e.mem.set_u32(jshape, jvt);
                    for slot in [0x98, 0x94] {
                        e.mem.set_u32(jvt + slot, 0x8900 + slot);
                    }
                    e.mem.set_u32(j + 0xc, jshape);
                    j
                })
                .collect();
            let mut head = 0;
            for j in joined.iter().rev() {
                head = block(e, 0xc, &[head, 0, *j]);
            }
            e.mem.set_u32(r + 0xd0, head);
            e.mem.set_u32(r + 0xd8, 2);
            vec![r, 0x60]
        })
        .run()
        .assert_same();
    // UpdateWorldBound: with a shape, or from the children (the first with a radius copied in,
    // the rest merged).
    Diff::new(entry!(0x00c3_9d50, room::update_world_bound(Ptr)))
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0101_2000, 0x1000);
            e.register(0x0054_67e0, |_, _| Ret::default());
            e.register(0x00a7_f3f0, |_, _| Ret::default());
            let shape = if case.word(0) == 0 {
                0
            } else {
                let s = block(e, 0x10, &[]);
                let vt = block(e, 0xb0, &[]);
                e.mem.set_u32(s, vt);
                e.mem.set_u32(vt + 0xa4, 0x8a00);
                e.register_double(0x8a00, |_, _| Ret::default());
                s
            };
            let child = |e: &mut Engine, radius: f32| {
                let bound = block(e, 0x10, &[]);
                for i in 0..3 {
                    e.mem.set_f32(bound + 4 * i, 1.0 + i as f32);
                }
                e.mem.set_f32(bound + 0xc, radius);
                let c = block(e, 0x40, &[]);
                e.mem.set_u32(c + 0x20, bound);
                c
            };
            let flat = child(e, 0.0);
            let first = child(e, 4.0);
            let second = child(e, 2.0);
            let r = room_at(e, &[flat, 0, first, second], shape);
            let world = block(e, 0x10, &[]);
            e.mem.set_u32(r + 0x20, world);
            e.mem.set_u32(r + 0x30, 0x8_0000);
            if case.word(0) != 0 {
                let joined = block(e, 0x10, &[]);
                let joined_shape = block(e, 0x10, &[]);
                let joined_vt = block(e, 0xb0, &[]);
                e.mem.set_u32(joined_shape, joined_vt);
                e.mem.set_u32(joined_vt + 0xa4, 0x8a00);
                e.mem.set_u32(joined + 0xc, joined_shape);
                let head = block(e, 0xc, &[0, 0, joined]);
                e.mem.set_u32(r + 0xd0, head);
                e.mem.set_u32(r + 0xd8, 1);
            }
            vec![r]
        })
        .run()
        .assert_same();
}

/// The world types the tests name, so a layout change shows here.
#[test]
fn multibound_layouts() {
    assert_eq!(<TES as engine_core::ptr::Layout>::SIZE, 0x8c);
    assert_eq!(TES::pWorldSpace.off, 0x88);
    assert_eq!(<GridCellArray as engine_core::ptr::Layout>::SIZE, 0x14);
    assert_eq!(ShadowSceneNode::pBSPortalGraph.off, 0x1e0);
}
