//! Batch 6 of the scene lane: the scene family's property passes, property state, children, flags,
//! names, classes and making and taking down (`engine_typed::scene::{properties, children, node}`),
//! and the culling family's `NiCullingProcess` and `NiCamera` constructor and destructors, each
//! against its translation. One world: [`stand_ins`] (the node, its children, controllers and
//! properties with logging slots) with the property lock's page, the default properties, the empty
//! name and the camera's constants mapped; standing in: the memory manager (a new block, or none when
//! [`NO_MEMORY`] says), the sized delete and the frees, `NiObjectNET`'s constructor and body, the
//! property list's `RemoveAll`, the child array's constructor, resize, store and remove (each doing
//! the array's work plainly), the renderer's camera hand-over.

use super::*;
use engine_typed::scene::{children, node, properties};

/// When this word is set the memory manager has no block to give.
const NO_MEMORY: u32 = LOG + 0x3fe8;
/// A property's type (its slot +0x8c answers this word of the property).
const KIND: u32 = 0x3c;
/// What a child's flags pass (slot +0xa0) writes into the two answer bytes, and what its search by
/// name (slot +0x9c) answers: words of the child (0xc4 bytes).
const CHILD_SELECTIVE: u32 = 0xb4;
const CHILD_RIGID: u32 = 0xb5;
const CHILD_FOUND: u32 = 0xb8;
/// The empty name's handle.
const EMPTY: u32 = 0x0e5e_0000;
/// Where the property type, a child's flags pass and its search by name are registered (each object
/// that needs one gets it in its own vtable).
const PROPERTY_KIND_FN: u32 = 0x00ff_1c00;
const CHILD_FLAGS_FN: u32 = 0x00ff_1c10;
const CHILD_BY_NAME_FN: u32 = 0x00ff_1c20;

/// A property's `Type`: its word, or 8 (no slot of the state) while the memory manager has no block: the
/// state is then null, and the exe would write through it.
fn property_kind(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x8c, a[0]);
    if e.mem.u32(NO_MEMORY) != 0 {
        ret(8)
    } else {
        ret(e.mem.u32(a[0] + KIND))
    }
}

fn child_flags(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, 0xa0, *w);
    }
    e.mem.set_u8(a[1], e.mem.u8(a[0] + CHILD_SELECTIVE));
    e.mem.set_u8(a[3], e.mem.u8(a[0] + CHILD_RIGID));
    ret(0)
}

fn child_by_name(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x9c, a[0]);
    log(e, 0x809c, a[1]);
    ret(e.mem.u32(a[0] + CHILD_FOUND))
}

/// A stand-in that logs its words and answers its first.
fn this_back<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, TAG, *w);
    }
    ret(a.first().copied().unwrap_or(0))
}

/// The child array's resize: a new block of the capacity, the used part copied.
fn array_set_size(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xbef0, a[1]);
    let size = u32::from(e.mem.u16(a[0] + 0xa));
    let old = e.mem.u32(a[0] + 4);
    let new = e.mem.alloc(4 * a[1].max(1));
    for i in 0..size.min(a[1]) {
        let w = e.mem.u32(old + 4 * i);
        e.mem.set_u32(new + 4 * i, w);
    }
    e.mem.set_u32(a[0] + 4, new);
    e.mem.set_u16(a[0] + 8, a[1] as u16);
    ret(0)
}

/// The child array's `SetAt` (the scene family's, which runs) stores through `NiPointer`'s assign
/// (`006e5cc0`, the AI family's): the pointer stored and counted. `SetAt` tests an element against
/// the empty pointer with `00631820`: whether the two pointers differ.
fn pointer_assign(e: &mut Engine, a: &[u32]) -> Ret {
    let value = e.mem.u32(a[1]);
    log(e, 0x8310, value);
    e.mem.set_u32(a[0], value);
    if value != 0 {
        let n = e.mem.u32(value + 4) + 1;
        e.mem.set_u32(value + 4, n);
    }
    ret(a[0])
}

fn pointers_differ(e: &mut Engine, a: &[u32]) -> Ret {
    ret(u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])))
}

/// The child array's remove: the pointer moved into the word, its slot cleared, the used size down
/// when it was the last.
fn array_remove_at(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x9260, a[2]);
    let size = u32::from(e.mem.u16(a[0] + 0xa));
    let base = e.mem.u32(a[0] + 4);
    let value = if a[2] < size {
        e.mem.u32(base + 4 * a[2])
    } else {
        0
    };
    e.mem.set_u32(a[1], value);
    if a[2] < size {
        e.mem.set_u32(base + 4 * a[2], 0);
        if a[2] + 1 == size {
            e.mem.set_u16(a[0] + 0xa, size as u16 - 1);
        }
    }
    ret(a[1])
}

/// The world of these tests.
fn world(e: &mut Engine) {
    pass_stand_ins(e);
    for page in [
        0x011f_5000,
        0x0109_b000,
        0x0109_c000,
        0x0101_6000,
        0x0101_e000,
        0x0102_2000,
        0x0101_1000,
        0x0101_2000,
    ] {
        e.map(page, 0x1000);
    }
    // `SetAt`'s empty pointer (`011c5f38`), already made: its guard's bit 0 set.
    e.map(0x011c_5000, 0x1000);
    e.mem.set_u32(0x011c_5f38, 0);
    e.mem.set_u32(0x011c_5f3c, 1);
    // The camera's doubles 0.5 and 2.0, the planes' 1.0.
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u32(0x0109_b220, EMPTY);
    // The camera's constants: far, the half extent and its negative, the nearest near plane, the ratio.
    e.mem.set_u32(0x0101_62c0, 0x4479_8000);
    e.mem.set_u32(0x0101_6248, HALF);
    e.mem.set_u32(0x0102_295c, 0xbf00_0000);
    e.mem.set_u32(0x0101_e2bc, 0x3dcc_cccd);
    e.mem.set_u32(0x0102_2958, 0x461c_4000);
    // The camera's vtable: its bound setter (+0x78) `NiAVObject::SetBound`, the rest stand-ins.
    for s in (0..0x120).step_by(4) {
        e.mem.set_u32(0x0109_cb9c + s, VT_FN + s);
    }
    e.mem.set_u32(0x0109_cb9c + 0x78, 0x00a5_9dc0);
    // `NiNode`'s vtable (its destructor body stores it, then detaches through +0xec: `00a5e690`).
    for s in (0..0x120).step_by(4) {
        e.mem.set_u32(0x0109_b5ac + s, VT_FN + s);
    }
    e.mem.set_u32(0x0109_b5ac + 0xec, 0x00a5_e690);
    e.register(0x00aa_3e40, |e, a| {
        log(e, 0x3e40, a[1]);
        if e.mem.u32(NO_MEMORY) != 0 {
            ret(0)
        } else {
            ret(e.mem.alloc(a[1].max(4)))
        }
    });
    e.register(0x00aa_4060, logged_free::<0x4060>);
    e.register(0x00aa_1460, logged_free::<0x1460>);
    e.register(0x004b_0220, logged_free::<0x0220>);
    e.register(0x004a_4650, logged_free::<0x4650>);
    e.register(0x00a5_c240, logged_free::<0xc240>);
    e.register(0x00a5_c200, this_back::<0xc200>);
    e.register(0x004a_ff00, this_back::<0xff00>);
    e.register(0x004e_9bb0, this_back::<0x9bb0>);
    e.register(0x0060_bef0, array_set_size);
    e.register(0x006e_5cc0, pointer_assign);
    e.register(0x0063_1820, pointers_differ);
    e.register(0x0086_9260, array_remove_at);
    e.register(PROPERTY_KIND_FN, property_kind);
    e.register(CHILD_BY_NAME_FN, child_by_name);
    e.register(CHILD_FLAGS_FN, child_flags);
}

trait Nodes {
    fn nodes(self, function: u32) -> Diff;
}

impl Nodes for Diff {
    fn nodes(self, function: u32) -> Diff {
        // The renderer's camera hand-over (the draw family's) stands in.
        // So does `NiPointer`'s assign (the AI family's), which the child array's `SetAt` calls.
        self.common(function)
            .goes_by_address(&[0x004e_9bb0, 0x006e_5cc0])
    }
}

/// A counted object of `size` bytes holding `count` references.
fn counted(e: &mut Engine, size: u32, count: u32) -> u32 {
    let o = object(e, size);
    e.mem.set_u32(o + 4, count);
    o
}

/// A property of type `kind` holding `count` references, with controllers when `controlled`.
fn property(e: &mut Engine, kind: u32, count: u32, controlled: bool) -> u32 {
    let p = counted(e, 0x40, count);
    e.mem.set_u32(p + KIND, kind);
    set_slot(e, p, 0x8c, PROPERTY_KIND_FN);
    if controlled {
        let c = object(e, 0x40);
        e.mem.set_u32(p + 0xc, c);
    }
    p
}

/// `node`'s property list replaced by `items` (head +0x24, tail +0x28, count +0x2c).
fn properties_of(e: &mut Engine, node: u32, items: &[u32]) {
    // The pointer list's nodes: next at +0, previous at +4, the item at +8.
    let nodes: Vec<u32> = items
        .iter()
        .map(|&item| block(e, 0xc, &[0, 0, item]))
        .collect();
    for i in 0..nodes.len() {
        let next = nodes.get(i + 1).copied().unwrap_or(0);
        e.mem.set_u32(nodes[i], next);
        if i > 0 {
            e.mem.set_u32(nodes[i] + 4, nodes[i - 1]);
        }
    }
    let first = nodes.first().copied().unwrap_or(0);
    let last = nodes.last().copied().unwrap_or(0);
    words(e, node + 0x24, &[first, last, nodes.len() as u32]);
}

/// The property sets the cases choose from: none; kinds 0, 3 and 6; one with controllers and a null
/// item; kinds 7, 8 and -1 (only below 8 counts); the same property twice; the property classes'
/// own kind bodies, which the typed passes answer in place ([`KIND_BODIES`]).
fn property_set(e: &mut Engine, which: u32) -> Vec<u32> {
    match which {
        0 => vec![],
        1 => vec![
            property(e, 0, 1, false),
            property(e, 3, 2, false),
            property(e, 6, 1, false),
        ],
        2 => vec![property(e, 2, 1, true), 0, property(e, 5, 1, false)],
        3 => vec![
            property(e, 7, 1, false),
            property(e, 8, 1, false),
            property(e, 0xffff_ffff, 1, false),
        ],
        4 => {
            let p = property(e, 4, 1, false);
            vec![p, p]
        }
        _ => KIND_BODIES
            .iter()
            .map(|&body| {
                let p = property(e, 0x7f, 1, false);
                set_slot(e, p, 0x8c, body);
                p
            })
            .collect(),
    }
}

/// The property classes' kind bodies (slot +0x8c): kinds 0 to 5, 8, 9, 0xa, 0xb and 0xd.
const KIND_BODIES: &[u32] = &[
    0x00ac_bb70,
    0x00b6_f470,
    0x00c1_ba40,
    0x00a6_a000,
    0x0081_b6c0,
    0x00e9_e670,
    0x00dc_9bc0,
    0x00a9_50e0,
    0x00dc_9e60,
    0x00a5_f500,
    0x00e0_9620,
];

/// A property state: seven counted pointers, the first `held` of them set (counts 1 and 2 by turns).
fn state(e: &mut Engine, held: u32) -> u32 {
    let s = e.mem.alloc(0x1c);
    for i in 0..held.min(7) {
        let p = property(e, i, 1 + (i & 1), false);
        e.mem.set_u32(s + 4 * i, p);
    }
    s
}

/// The default properties' globals: each a counted property, or none when `defaults` is 0; the third
/// one already in a state made with `state(.., 3)`'s first three when 2.
fn defaults(e: &mut Engine, on: u32) {
    for (i, g) in (0u32..).zip([
        0x011f_4410u32,
        0x011f_5d28,
        0x011f_4a64,
        0x011f_5ae8,
        0x011f_4a14,
        0x011f_49ac,
    ]) {
        let p = if on == 0 { 0 } else { property(e, i, 1, false) };
        e.mem.set_u32(g, p);
    }
}

/// A node with `children` children and the properties of `set`; its slot +0xb0 the stand-in (0),
/// `NiNode`'s or `NiAVObject`'s; its children's +0xb0 by `child_slots` (two bits each).
fn property_node(e: &mut Engine, children: u32, set: u32, own: u32, child_slots: u32) -> u32 {
    let n = node(e, 0x0004_0002, children, ONE);
    let items = property_set(e, set);
    properties_of(e, n, &items);
    let slot = [0, 0x00a5_db60, 0x00a5_a140, 0][(own & 3) as usize];
    if slot != 0 {
        set_slot(e, n, 0xb0, slot);
    }
    let base = e.mem.u32(n + 0xa0);
    for i in 0..children {
        let child = e.mem.u32(base + 4 * i);
        let slot = [0, 0x00a5_db60, 0x00a5_a140, 0][((child_slots >> (2 * i)) & 3) as usize];
        if child != 0 && slot != 0 {
            set_slot(e, child, 0xb0, slot);
            if slot == 0x00a5_db60 {
                // A child node: no children of its own.
                e.mem.set_u16(child + 0xa6, 0);
            }
        }
    }
    n
}

// ---- The property passes ----

#[test]
fn scene_update_properties() {
    // A parent chain (none, one node, two); the memory manager out of blocks; the object's own pass
    // (a stand-in, `NiNode`'s, `NiAVObject`'s); its properties; the defaults.
    Diff::new(entry!(0x00a5_a040, properties::update_properties(Ptr<_>)))
        .nodes(0x00a5_a040)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Flag,
        ])
        .setup(|e, case| {
            world(e);
            defaults(e, case.word(4));
            let n = property_node(e, 3, case.word(3), case.word(2), 0b10_01);
            let mut at = n;
            for d in 0..case.word(0) {
                let parent = property_node(e, 2, d + 1, 0, 0);
                e.mem.set_u32(at + 0x18, parent);
                at = parent;
            }
            e.mem.set_u32(NO_MEMORY, case.word(1));
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_pre_attach_update_properties() {
    // The parent (none or a node), the object's own pass.
    Diff::new(entry!(
        0x00a5_a430,
        properties::pre_attach_update_properties(Ptr<_>, Ptr<_>)
    ))
    .nodes(0x00a5_a430)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        defaults(e, 1);
        let n = property_node(e, 2, 1, case.word(1), 0);
        let parent = if case.word(0) != 0 {
            property_node(e, 0, 2, 0, 0)
        } else {
            0
        };
        vec![n, parent]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_object_properties_downward() {
    // The property sets (one with controllers behind a null item); the flags with bit 18 or not.
    Diff::new(entry!(
        0x00a5_a140,
        properties::object_properties_downward(Ptr<_>, u32)
    ))
    .nodes(0x00a5_a140)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 0x0004_0000, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        let n = node(e, case.word(1), 0, ONE);
        let items = property_set(e, case.word(0));
        properties_of(e, n, &items);
        vec![n, 0x1234]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_push_local_properties() {
    // The property sets; a copy or not; the memory manager out of blocks; the parent state's held
    // pointers (none, three, all seven); the answer word's old value.
    Diff::new(entry!(
        0x00a5_a170,
        properties::push_local_properties(Ptr<_>, Ptr<_>, bool, Ptr<_>) -> Ptr<_>
    ))
    .nodes(0x00a5_a170)
    // The kind bodies of set 5 are answered in place.
    .ignore_calls(KIND_BODIES)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1, 0x100]),
        Input::Flag,
        Input::Of(&[0, 3, 7]),
    ])
    .setup(|e, case| {
        world(e);
        let n = node(e, 0, 0, ONE);
        let items = property_set(e, case.word(0));
        properties_of(e, n, &items);
        let parent = state(e, case.word(3));
        if case.word(0) == 1 && case.word(3) != 0 {
            // The parent already holds the kind-0 property.
            e.mem.set_u32(parent, items[0]);
        }
        // The kind bodies answer their kinds whatever the memory manager does, so set 5 keeps its
        // block (out of blocks, the exe would write through a null state).
        let no_memory = if case.word(0) == 5 { 0 } else { case.word(2) };
        e.mem.set_u32(NO_MEMORY, no_memory);
        let out = block(e, 4, &[0x0bad_0000]);
        vec![n, parent, case.word(1), out]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_node_properties_downward() {
    // The node's children (none, two, three with a null), their passes (stand-ins, `NiNode`'s,
    // `NiAVObject`'s); the property sets; the parent state; the memory manager out of blocks.
    Diff::new(entry!(
        0x00a5_db60,
        properties::node_properties_downward(Ptr<_>, u32)
    ))
    .nodes(0x00a5_db60)
    .inputs(&[
        Input::Of(&[0, 2, 3]),
        Input::Of(&[0, 0b01_10_01, 0b10_10_10]),
        Input::Of(&[0, 1, 2, 4]),
        Input::Of(&[0, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        let n = property_node(e, case.word(0), case.word(2), 0, case.word(1));
        let parent = state(e, case.word(3));
        e.mem.set_u32(NO_MEMORY, case.word(4));
        vec![n, parent]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_node_properties_upward() {
    // A parent chain (none, one, two); its properties; the memory manager out of blocks; the node's
    // property controllers.
    Diff::new(entry!(
        0x00a5_e3a0,
        properties::node_properties_upward(Ptr<_>, u32)
    ))
    .nodes(0x00a5_e3a0)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 4]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        defaults(e, 1);
        let n = property_node(e, 1, case.word(1), 0, 0);
        if case.word(3) != 0 {
            let items = property_set(e, 2);
            properties_of(e, n, &items);
        }
        let mut at = n;
        for d in 0..case.word(0) {
            let parent = property_node(e, 1, [1, 4][d as usize & 1], 0, 0);
            e.mem.set_u32(at + 0x18, parent);
            at = parent;
        }
        e.mem.set_u32(NO_MEMORY, case.word(2));
        let out = block(e, 4, &[0]);
        vec![n, out]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_state_new() {
    // The defaults present or not.
    Diff::new(entry!(0x00a8_9ab0, properties::state_new(Ptr<_>) -> Ptr<_>))
        .nodes(0x00a8_9ab0)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            defaults(e, case.word(0));
            vec![block(e, 0x1c, &[0x0bad_0000; 7])]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_state_reset() {
    // The state's held pointers (none, three, all seven, the defaults already); the defaults.
    Diff::new(entry!(0x00a8_9960, properties::state_reset(Ptr<_>)))
        .nodes(0x00a8_9960)
        .inputs(&[Input::Of(&[0, 3, 7, 8]), Input::Flag])
        .setup(|e, case| {
            world(e);
            defaults(e, case.word(1));
            let s = state(e, case.word(0));
            if case.word(0) == 8 {
                for (i, g) in (0u32..).zip([0x011f_4410u32, 0x011f_5d28, 0x011f_4a64]) {
                    let d = e.mem.u32(g);
                    e.mem.set_u32(s + 4 * i, d);
                }
            }
            vec![s]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_state_assign() {
    // Both states' held pointers; the same state; shared pointers.
    Diff::new(entry!(
        0x00a8_9900,
        properties::state_assign(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .nodes(0x00a8_9900)
    .inputs(&[
        Input::Of(&[0, 3, 7]),
        Input::Of(&[0, 2, 7]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        let a = state(e, case.word(0));
        let b = state(e, case.word(1));
        match case.word(2) {
            1 => vec![a, a],
            2 => {
                let shared = e.mem.u32(b + 4);
                e.mem.set_u32(a + 4, shared);
                vec![a, b]
            }
            _ => vec![a, b],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn scene_state_copy() {
    // The source's held pointers; the new block's old words.
    Diff::new(entry!(
        0x00a8_9810,
        properties::state_copy(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .nodes(0x00a8_9810)
    .inputs(&[Input::Of(&[0, 3, 7]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let source = state(e, case.word(0));
        let fill = if case.word(1) != 0 { 0x0bad_0000 } else { 0 };
        vec![block(e, 0x1c, &[fill; 7]), source]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_state_drop() {
    // The held pointers (counts 1 and 2: some deleted, some kept).
    Diff::new(entry!(0x00a8_9890, properties::state_drop(Ptr<_>)))
        .nodes(0x00a8_9890)
        .inputs(&[Input::Of(&[0, 1, 4, 7])])
        .setup(|e, case| {
            vec![{
                world(e);
                state(e, case.word(0))
            }]
        })
        .run()
        .assert_same();
}

// ---- The children ----

/// A node of `children` children (one of them null), capacity `capacity`, grow-by 2.
fn parent_node(e: &mut Engine, children: u32, capacity: u32) -> u32 {
    let n = node(e, 0, children, ONE);
    let base = e.mem.u32(n + 0xa0);
    let block = e.mem.alloc(4 * capacity.max(children).max(1));
    for i in 0..children {
        let child = e.mem.u32(base + 4 * i);
        e.mem.set_u32(block + 4 * i, child);
        if child != 0 {
            e.mem.set_u32(child + 4, 1 + (i & 1));
            e.mem.set_u32(child + 0x18, n);
        }
    }
    e.mem.set_u32(n + 0xa0, block);
    e.mem.set_u16(n + 0xa4, capacity.max(children) as u16);
    e.mem.set_u16(n + 0xaa, 2);
    n
}

#[test]
fn scene_attach_child() {
    // No child; the first-free flag (low byte set, clear, only a higher byte); the children (none,
    // three with a null slot, three full) and the capacity (room or full); the child's count and
    // parent (none or another node).
    Diff::new(entry!(
        0x00a5_ed10,
        children::attach_child(Ptr<_>, u32, u32)
    ))
    .nodes(0x00a5_ed10)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 0x100]),
        Input::Of(&[0, 3]),
        Input::Of(&[0, 4]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        let n = parent_node(e, case.word(2), case.word(3));
        let child = if case.word(0) != 0 {
            let c = node(e, 0, 0, ONE);
            e.mem.set_u32(c + 4, 0);
            if case.word(4) != 0 {
                let other = node(e, 0, 0, ONE);
                e.mem.set_u32(c + 0x18, other);
            }
            c
        } else {
            0
        };
        vec![n, child, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_add_first_empty() {
    // The array (empty, a null at the second slot, full at capacity, full with room); a null pointer.
    Diff::new(entry!(
        0x00a5_eb20,
        children::add_first_empty(Ptr<_>, Ptr<_>) -> u32
    ))
    .nodes(0x00a5_eb20)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let (children, capacity) = [(0, 0), (3, 3), (3, 3), (3, 6)][case.word(0) as usize];
        let n = parent_node(e, children, capacity);
        if case.word(0) >= 2 {
            // No null slot: the second child filled.
            let base = e.mem.u32(n + 0xa0);
            let c = counted(e, 0xc4, 1);
            e.mem.set_u32(base + 4, c);
        }
        let value = if case.word(1) != 0 {
            counted(e, 0xc4, 2)
        } else {
            0
        };
        vec![n + 0x9c, block(e, 4, &[value])]
    })
    .run()
    .assert_same();
}

/// The three detaches through a slot: the node's slot a stand-in or `NiNode`'s.
fn through_slot_world(e: &mut Engine, case: &Case, slot: u32, body: u32) -> u32 {
    world(e);
    let n = parent_node(e, 3, 3);
    if case.word(0) != 0 {
        set_slot(e, n, slot, body);
    }
    n
}

#[test]
fn scene_detach_child() {
    // The slot (a stand-in or `NiNode`'s); the child (the first, the third, a stranger, null).
    Diff::new(entry!(0x00a5_d8f0, children::detach_child(Ptr<_>, u32)))
        .nodes(0x00a5_d8f0)
        .inputs(&[Input::Flag, Input::Of(&[0, 2, 5, 6])])
        .setup(|e, case| {
            let n = through_slot_world(e, case, 0xe4, 0x00a5_e780);
            let base = e.mem.u32(n + 0xa0);
            let child = match case.word(1) {
                5 => counted(e, 0xc4, 1),
                6 => 0,
                i => e.mem.u32(base + 4 * i),
            };
            vec![n, child]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_detach_child_at() {
    // The slot; the index (each, past the end).
    Diff::new(entry!(0x00a5_d8a0, children::detach_child_at(Ptr<_>, u32)))
        .nodes(0x00a5_d8a0)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 0x10000])])
        .setup(|e, case| {
            let n = through_slot_world(e, case, 0xec, 0x00a5_e690);
            vec![n, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_set_at_dropping() {
    // The slot; the index (inside, the used size, past the capacity); the child (new, null, the one
    // already there).
    Diff::new(entry!(
        0x00a9_3ea0,
        children::set_at_dropping(Ptr<_>, u32, u32)
    ))
    .nodes(0x00a9_3ea0)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 3, 5]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let n = through_slot_world(e, case, 0xf4, 0x00a5_ee30);
        let base = e.mem.u32(n + 0xa0);
        let child = match case.word(2) {
            0 => counted(e, 0xc4, 0),
            1 => 0,
            _ => e.mem.u32(base),
        };
        vec![n, case.word(1), child]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_detach_child_at_out() {
    // The index (each, the used size, past); the out word (empty, holding a stranger, holding the
    // child); the children's counts.
    Diff::new(entry!(
        0x00a5_e690,
        children::detach_child_at_out(Ptr<_>, u32, u32)
    ))
    .nodes(0x00a5_e690)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0x10002]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let n = parent_node(e, 3, 4);
        let base = e.mem.u32(n + 0xa0);
        let held = match case.word(1) {
            0 => 0,
            1 => counted(e, 0xc4, 1),
            _ => e.mem.u32(base),
        };
        vec![n, case.word(0), block(e, 4, &[held])]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_detach_child_out() {
    // The child (the first, the last, a stranger, null); the out word (empty, a stranger, the child).
    Diff::new(entry!(
        0x00a5_e780,
        children::detach_child_out(Ptr<_>, u32, u32)
    ))
    .nodes(0x00a5_e780)
    .inputs(&[Input::Of(&[0, 2, 5, 6]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let n = parent_node(e, 3, 3);
        let base = e.mem.u32(n + 0xa0);
        let child = match case.word(0) {
            5 => counted(e, 0xc4, 1),
            6 => 0,
            i => e.mem.u32(base + 4 * i),
        };
        let held = match case.word(1) {
            0 => 0,
            1 => counted(e, 0xc4, 1),
            _ => child,
        };
        vec![n, child, block(e, 4, &[held])]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_set_at() {
    // The index (inside, a null slot, the used size, past the capacity); the child (new, null, the
    // one there); the out word (empty or a stranger).
    Diff::new(entry!(0x00a5_ee30, children::set_at(Ptr<_>, u32, u32, u32)))
        .nodes(0x00a5_ee30)
        .inputs(&[Input::Of(&[0, 1, 3, 6]), Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case| {
            world(e);
            let n = parent_node(e, 3, 4);
            let base = e.mem.u32(n + 0xa0);
            let child = match case.word(1) {
                0 => counted(e, 0xc4, 0),
                1 => 0,
                _ => e.mem.u32(base),
            };
            let held = if case.word(2) != 0 {
                counted(e, 0xc4, 1)
            } else {
                0
            };
            vec![n, case.word(0), child, block(e, 4, &[held])]
        })
        .run()
        .assert_same();
}

// ---- Flags, bounds, names, classes ----

#[test]
fn scene_pre_attach_update_effects() {
    Diff::new(entry!(
        0x00a5_9db0,
        node::pre_attach_update_effects(Ptr<_>, u32)
    ))
    .nodes(0x00a5_9db0)
    .inputs(&[Input::Of(&[0, 0x55])])
    .setup(|e, case| {
        world(e);
        let n = node(e, 0, 0, ONE);
        let parent = node(e, 0, 0, ONE);
        e.mem.set_u32(n + 0x18, parent);
        vec![n, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_set_bound() {
    // An old bound or none; a new one or null; the flags.
    Diff::new(entry!(0x00a5_9dc0, node::set_bound(Ptr<_>, Ptr<_>)))
        .nodes(0x00a5_9dc0)
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 0x0008_0000, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            world(e);
            let n = node(e, case.word(2), 0, ONE);
            if case.word(0) == 0 {
                e.mem.set_u32(n + 0x20, 0);
            }
            let bound = if case.word(1) != 0 {
                block(e, 0x10, &[ONE, TWO, HALF, ONE])
            } else {
                0
            };
            vec![n, bound]
        })
        .run()
        .assert_same();
}

/// An object for the flags passes: controllers (none, one plain, a transform one behind a plain
/// one), flag bit 7, the property set.
fn flags_object(e: &mut Engine, controllers: u32, flags: u32, set: u32) -> u32 {
    let n = node(e, flags, 0, ONE);
    match controllers {
        0 => e.mem.set_u32(n + 0xc, 0),
        1 => {}
        _ => {
            let first = e.mem.u32(n + 0xc);
            let second = e.mem.u32(first + 0x30);
            set_slot(e, second, 0x9c, YES_FN);
        }
    }
    let items = property_set(e, set);
    properties_of(e, n, &items);
    n
}

#[test]
fn scene_object_selective_flags() {
    // The controllers; flag bit 7 (and the rest set or clear); the property sets; the transforms
    // flag (low byte set, clear, only a higher byte).
    Diff::new(entry!(
        0x00a5_a450,
        node::object_selective_flags(Ptr<_>, Ptr<_>, bool, Ptr<_>)
    ))
    .nodes(0x00a5_a450)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x80, 0xffff_ff7f, 0xffff_ffff]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 0x100]),
    ])
    .setup(|e, case| {
        world(e);
        let n = flags_object(e, case.word(0), case.word(1), case.word(2));
        let answers = block(e, 8, &[0x5555_5555, 0x5555_5555]);
        vec![n, answers, case.word(3), answers + 4]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_node_selective_flags() {
    // The controllers; flag bit 7; the property sets; the transforms word; the children (none, three)
    // and their flags passes (stand-ins answering by their bytes, `NiNode`'s, `NiAVObject`'s, the
    // particle system's 00c1b020 for a 3 in a child's slot bits).
    Diff::new(entry!(
        0x00a5_e440,
        node::node_selective_flags(Ptr<_>, u32, u32, u32)
    ))
    .nodes(0x00a5_e440)
    .inputs(&[
        Input::Of(&[0, 2]),
        Input::Of(&[0, 0x80]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 1, 0x100, 0x101]),
        Input::Of(&[0, 3]),
        Input::Of(&[0, 0x0101, 0x0100, 0x1_0001, 0x10_1001, 0x30_3001]),
    ])
    .setup(|e, case| {
        world(e);
        let n = flags_object(e, case.word(0), case.word(1), case.word(2));
        let shape = case.word(5);
        let parent = parent_node(e, case.word(4), case.word(4));
        words(e, n + 0x9c, &[0, 0, 0]);
        let base = e.mem.u32(parent + 0xa0);
        e.mem.set_u32(n + 0xa0, base);
        e.mem.set_u16(n + 0xa4, case.word(4) as u16);
        e.mem.set_u16(n + 0xa6, case.word(4) as u16);
        for i in 0..case.word(4) {
            let child = e.mem.u32(base + 4 * i);
            if child == 0 {
                continue;
            }
            e.mem
                .set_u8(child + CHILD_SELECTIVE, (shape >> (8 * i)) as u8 & 1);
            e.mem
                .set_u8(child + CHILD_RIGID, (shape >> (8 * i + 4)) as u8 & 1);
            match (shape >> (12 + 4 * i)) & 3 {
                1 => {
                    set_slot(e, child, 0xa0, 0x00a5_e440);
                    e.mem.set_u16(child + 0xa6, 0);
                }
                2 => set_slot(e, child, 0xa0, 0x00a5_a450),
                3 => set_slot(e, child, 0xa0, 0x00c1_b020),
                _ => set_slot(e, child, 0xa0, CHILD_FLAGS_FN),
            }
        }
        let answers = block(e, 8, &[0x5555_5555, 0x5555_5555]);
        vec![n, answers, case.word(3), answers + 4]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_object_by_name() {
    // The name (the empty one, the object's, another).
    Diff::new(entry!(
        0x00a5_9e20,
        node::object_by_name(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .nodes(0x00a5_9e20)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let n = node(e, 0, 0, ONE);
        e.mem.set_u32(n + 8, 0x0e5e_1000);
        let handle = [EMPTY, 0x0e5e_1000, 0x0e5e_2000][case.word(0) as usize];
        vec![n, block(e, 4, &[handle])]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_node_by_name() {
    // The node's own name (the one sought or not); the children (three with a null) and their
    // searches (stand-ins answering by their word, `NiNode`'s, `NiAVObject`'s); the one that finds.
    Diff::new(entry!(0x00a5_e560, node::node_by_name(Ptr<_>, u32) -> u32))
        .nodes(0x00a5_e560)
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 0b01_10, 0b10_01, 0b10_10]),
            Input::Of(&[0, 1, 3, 4]),
            Input::Flag,
        ])
        .setup(|e, case| {
            world(e);
            let n = parent_node(e, 3, 3);
            let name = block(e, 4, &[0x0e5e_1000]);
            if case.word(0) != 0 {
                e.mem.set_u32(n + 8, 0x0e5e_1000);
            }
            if case.word(3) != 0 {
                e.mem.set_u32(name, EMPTY);
            }
            let base = e.mem.u32(n + 0xa0);
            for i in 0..3u32 {
                let child = e.mem.u32(base + 4 * i);
                if child == 0 {
                    continue;
                }
                e.mem.set_u16(child + 0xa6, 0);
                let found = case.word(2);
                if found & 1 << i != 0 && found != 0 {
                    e.mem.set_u32(child + 8, 0x0e5e_1000);
                    e.mem.set_u32(child + CHILD_FOUND, child);
                }
                match (case.word(1) >> (2 * (i / 2))) & 3 {
                    1 => set_slot(e, child, 0x9c, 0x00a5_e560),
                    2 => set_slot(e, child, 0x9c, 0x00a5_9e20),
                    _ => set_slot(e, child, 0x9c, CHILD_BY_NAME_FN),
                }
            }
            vec![n, name]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_object_rtti() {
    Diff::new(entry!(0x00a5_a420, node::object_rtti(Ptr<_>) -> Ptr<_>))
        .nodes(0x00a5_a420)
        .setup(|e, _| {
            world(e);
            vec![node(e, 0, 0, ONE)]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_node_rtti() {
    Diff::new(entry!(0x00a5_e9c0, node::node_rtti() -> Ptr<_>))
        .nodes(0x00a5_e9c0)
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

// ---- Making and taking down ----

#[test]
fn scene_object_new() {
    // The block's old words (cleared or not).
    Diff::new(entry!(0x00a5_aa20, node::object_new(Ptr<_>) -> Ptr<_>))
        .nodes(0x00a5_aa20)
        .inputs(&[Input::Of(&[0, 0x5a5a_5a5a])])
        .setup(|e, case| {
            world(e);
            let b = e.mem.alloc(0xac);
            for i in 0..0x2b {
                e.mem.set_u32(b + 4 * i, case.word(0));
            }
            vec![b]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_object_drop() {
    // A bound or none; a collision object (deleted or kept) or none; the flags.
    Diff::new(entry!(0x00a5_a390, node::object_drop(Ptr<_>)))
        .nodes(0x00a5_a390)
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            world(e);
            let n = node(e, case.word(2), 2, ONE);
            if case.word(0) == 0 {
                e.mem.set_u32(n + 0x20, 0);
            }
            if case.word(1) != 0 {
                let c = counted(e, 0x40, case.word(1));
                e.mem.set_u32(n + 0x1c, c);
            }
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_node_new() {
    // The initial size.
    Diff::new(entry!(0x00a5_ecb0, node::node_new(Ptr<_>, u32) -> Ptr<_>))
        .nodes(0x00a5_ecb0)
        .inputs(&[Input::Of(&[0, 1, 0x10000])])
        .setup(|e, case| {
            world(e);
            vec![e.mem.alloc(0xac), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_node_drop() {
    // The children (none, three with a null); the detach slot of `NiNode`'s vtable, which the body
    // stores before it detaches (`NiNode`'s own, or a stand-in); a bound.
    Diff::new(entry!(0x00a5_e930, node::node_drop(Ptr<_>)))
        .nodes(0x00a5_e930)
        .inputs(&[Input::Of(&[0, 3]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            let n = parent_node(e, case.word(0), case.word(0));
            if case.word(1) != 0 {
                e.mem.set_u32(0x0109_b5ac + 0xec, VT_FN + 0xec);
            }
            if case.word(2) == 0 {
                e.mem.set_u32(n + 0x20, 0);
            }
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_node_delete() {
    // The flags (bit 0 or not, higher bits).
    Diff::new(entry!(
        0x00a5_ece0,
        node::node_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .nodes(0x00a5_ece0)
    .inputs(&[Input::Of(&[0, 1, 2, 0x101])])
    .setup(|e, case| {
        world(e);
        let n = parent_node(e, 3, 3);
        vec![n, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

// ---- The culling process and the camera ----

#[test]
fn culling_process_rtti() {
    Diff::new(entry!(0x00a6_93f0, culling::process::rtti() -> Ptr<_>))
        .nodes(0x00a6_93f0)
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn culling_process_new() {
    // The visible set; the block's old words.
    Diff::new(entry!(
        0x00a6_9400,
        culling::process::process_new(Ptr<_>, u32) -> Ptr<_>
    ))
    .nodes(0x00a6_9400)
    .inputs(&[Input::Of(&[0, 0x0bad_0000]), Input::Of(&[0, 0x7fa0_0001])])
    .setup(|e, case| {
        world(e);
        let b = e.mem.alloc(0x90);
        for i in 0..0x24 {
            e.mem.set_u32(b + 4 * i, case.word(1));
        }
        vec![b, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn culling_process_delete() {
    // The flags.
    Diff::new(entry!(
        0x00a6_9470,
        culling::process::process_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .nodes(0x00a6_9470)
    .inputs(&[Input::Of(&[0, 1, 2, 0x101])])
    .setup(|e, case| {
        world(e);
        vec![object(e, 0x90), case.word(0)]
    })
    .run()
    .assert_same();
}

/// A camera for the process: identity world rotation at +0x68, a translation, its frustum at +0xdc.
fn process_camera(e: &mut Engine) -> u32 {
    let c = object(e, 0x114);
    words(
        e,
        c + 0x68,
        &[ONE, 0, 0, 0, ONE, 0, 0, 0, ONE, TWO, HALF, ONE, ONE],
    );
    words(
        e,
        c + 0xdc,
        &[0xbf00_0000, HALF, HALF, 0xbf00_0000, ONE, 0x42c8_0000, 0],
    );
    c
}

/// The process scene cases: a camera or none; a scene or none (app-culled or not); a visible set
/// given or not, the process's own one or none; the renderer's holder (none, deleted at the end,
/// kept).
const PROCESS_SCENE_INPUTS: [Input; 5] = [
    Input::Flag,
    Input::Of(&[0, 1, 2]),
    Input::Flag,
    Input::Flag,
    Input::Of(&[0, 1, 2]),
];

fn process_scene_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let process = object(e, 0x90);
    let camera = if case.word(0) != 0 {
        process_camera(e)
    } else {
        0
    };
    let scene = match case.word(1) {
        0 => 0,
        1 => node(e, 0, 2, ONE),
        _ => node(e, 1, 2, ONE),
    };
    if case.word(3) != 0 {
        e.mem.set_u32(process + 8, 0x0bad_0000);
    }
    let given = if case.word(2) != 0 { 0x0bad_1000 } else { 0 };
    let renderer = block(e, 0x10, &[]);
    e.mem.set_u32(0x011f_4748, renderer);
    if case.word(4) != 0 {
        let holder = counted(e, 0x40, case.word(4) - 1);
        e.mem.set_u32(renderer + 8, holder);
    }
    vec![process, camera, scene, given]
}

#[test]
fn culling_process_scene() {
    // With the culling family on, its own direct calls (the frustum set from the camera, the scene's
    // cull) run: bit for bit under the other threads' word, where the planes' native maths is the
    // exe's.
    Diff::new(entry!(
        0x00a6_9570,
        culling::process::process_scene(Ptr<_>, Ptr<_>, Ptr<_>, u32)
    ))
    .nodes(0x00a6_9570)
    // `NiPlane::NiPlane(normal, point)`, which the native planes do in place.
    .ignore_calls(&[0x00a6_9990])
    .other_threads()
    .inputs(&PROCESS_SCENE_INPUTS)
    .setup(process_scene_words)
    .run()
    .assert_same();
    // Under the main thread's word the culling family's calls go by address to their translations on
    // both sides: the planes' set-up from the camera rounds each step as the exe's 24-bit code does,
    // but the bounds' native maths still rounds some sums of products once (the culling tests compare
    // it within their tolerance); the scene's own work here bit for bit. The scene's cull and the
    // renderer's camera hand-over too.
    Diff::new(entry!(
        0x00a6_9570,
        culling::process::process_scene(Ptr<_>, Ptr<_>, Ptr<_>, u32)
    ))
    .culling_translated(0x00a6_9570)
    .goes_by_address(&[0x00a5_9e00, 0x004e_9bb0])
    .main_thread(0)
    .inputs(&PROCESS_SCENE_INPUTS)
    .setup(process_scene_words)
    .run()
    .assert_same();
}

#[test]
fn culling_process_object() {
    // The object's flags (bits 11, 12 and 20 in turn); the active planes; its slot +0xd4 a stand-in
    // or `NiNode`'s `OnVisible`; its bound's radius.
    Diff::new(entry!(
        0x00a6_9640,
        culling::process::process_object(Ptr<_>, Ptr<_>)
    ))
    .nodes(0x00a6_9640)
    .inputs(&[
        Input::Of(&[0, 0x800, 0x1000, 0x0010_1000, 0x0010_0000, 0xffff_ffff]),
        Input::Of(&[0, 0x3f, 0x5]),
        Input::Flag,
        Input::Of(&[ONE, 0]),
    ])
    .setup(|e, case| {
        world(e);
        let process = object(e, 0x90);
        // Six planes, each far on the negative side of a bound at the origin's neighbourhood.
        for i in 0..6u32 {
            words(e, process + 0x2c + 16 * i, &[ONE, 0, 0, 0xc2c8_0000]);
        }
        e.mem.set_u32(process + 0x8c, case.word(1));
        let n = node(e, case.word(0), 2, case.word(3));
        if case.word(2) != 0 {
            set_slot(e, n, 0xd4, 0x00a5_dbe0);
        }
        vec![process, n]
    })
    .run()
    .assert_same();
}

#[test]
fn camera_new() {
    // The block's old words (cleared, a pattern, a signalling NaN).
    Diff::new(entry!(
        0x00a7_12f0,
        culling::camera::camera_new(Ptr<_>) -> Ptr<_>
    ))
    .nodes(0x00a7_12f0)
    .inputs(&[Input::Of(&[0, 0x5a5a_5a5a, 0x7fa0_0001])])
    .setup(|e, case| {
        world(e);
        let b = e.mem.alloc(0x114);
        for i in 0..0x45 {
            e.mem.set_u32(b + 4 * i, case.word(0));
        }
        vec![b]
    })
    .run()
    .assert_same();
}

#[test]
fn camera_delete() {
    // The flags; a bound or none.
    Diff::new(entry!(
        0x00a7_0050,
        culling::camera::camera_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .nodes(0x00a7_0050)
    .inputs(&[Input::Of(&[0, 1, 0x101]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let c = process_camera(e);
        if case.word(1) != 0 {
            let b = block(e, 0x10, &[ONE, TWO, HALF, ONE]);
            e.mem.set_u32(c + 0x20, b);
        }
        vec![c, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

/// The slot bodies the scene lane calls directly when a slot holds them: batch 6's property passes,
/// detaches and stores, flags passes, searches and `NiCullingProcess::Process`; batch 7's particle
/// system, light, multi-bound node and temporary node manager slots (REVIEW-1298 N5); each with its
/// size in bytes (the engine map's, Ghidra's for batch 7).
const DIRECT_BODIES: [(u32, u32); 23] = [
    (0x00a5_db60, 127),
    (0x00a5_a140, 48),
    (0x00a5_e780, 254),
    (0x00a5_e690, 233),
    (0x00a5_ee30, 367),
    (0x00a5_e440, 274),
    (0x00a5_a450, 185),
    (0x00a5_e560, 80),
    (0x00a5_9e20, 35),
    (0x00a6_9640, 70),
    (0x00c1_add0, 98),
    (0x00c1_af60, 183),
    (0x00c1_af20, 62),
    (0x00c1_b020, 59),
    (0x00a7_d7a0, 23),
    (0x00a7_5cb0, 53),
    (0x00a9_4d90, 53),
    (0x00c3_a5b0, 45),
    (0x00c3_a5e0, 35),
    (0x00c4_7250, 577),
    (0x00c4_4e40, 46),
    (0x00c4_4e70, 46),
    (0x00c4_4ea0, 46),
];

/// None of those bodies, nor any function this batch made native, is one an extender wraps or
/// patches (`all_wraps`, `all_sites`) or one a fix or plugin registers over (`overridable.tsv`):
/// a direct call would skip what the game expects to run.
#[test]
fn scene_nodes_direct_bodies_are_not_wrapped() {
    use engine_core::extend::{all_sites, all_wraps};
    let wrapped: Vec<u32> = all_wraps().map(|w| w.addr).collect();
    let sites: Vec<u32> = all_sites().map(|s| s.addr).collect();
    let overridable: Vec<u32> = include_str!("../../../engine-core/data/overridable.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter_map(|l| u32::from_str_radix(l.split('\t').next().unwrap_or_default(), 16).ok())
        .collect();
    let members: Vec<u32> = (engine_typed::scene::SCENE.funcs)()
        .into_iter()
        .chain((culling::CULLING.funcs)())
        .map(|(a, _)| a)
        .collect();
    for a in &members {
        assert!(!wrapped.contains(a), "{a:08x} is wrapped");
        assert!(!overridable.contains(a), "{a:08x} is overridable");
    }
    for (body, size) in DIRECT_BODIES {
        assert!(members.contains(&body), "{body:08x} is no member");
        let inside = |x: u32| (body..body + size).contains(&x);
        assert!(!wrapped.iter().any(|&w| inside(w)), "{body:08x} is wrapped");
        assert!(!sites.iter().any(|&s| inside(s)), "{body:08x} holds a site");
    }
}
