//! The lights family's light update and the light's lifetime (`engine_typed::lights::{update,
//! lifetime}`), the `draw_f` family's `NiShader::DynamicCast` and the shader family's shadow maps,
//! each against its translation.
//!
//! The world: the walk tests' (a scene node with its lighting offset, objects whose vtables answer
//! `IsNode`, `IsTriBasedGeom` and the RTTI, the walk's callees of other families standing in), a
//! shadow scene light with its `NiLight`, geometry list, fence, marker shape and arrays, and for the
//! update the node's children or its portal graph (rooms with their shapes' tests, portals and their
//! far objects, the graph's objects and always-rendered ones). What stands in, logging its words: the
//! scene node family's property light removal, list `RemoveAll`, item free and arrays' slot
//! reservation (their own Diffs are in `scene_node.rs`), the allocation, `NiTriShape`'s constructor,
//! the pooled string and the name setter, the renderer's shadow map release, the frees and the
//! deleting and free slots. The arrays' search and removal run their translations (the search's
//! word compare is this family's and runs typed on the typed side).

use super::{
    bits, block, data_and_slots, geometry, light, log, logged, ni_light, object, ret,
    set_logged_answer, stand_ins, tree, words, EXE_BODIES, HALF, ONE, OTHER_RTTI, TWO, VT_FN,
    VT_SLOTS,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::lights::{self, lifetime, update};
use engine_typed::{draw_f, shader};

/// The exe's data the update and the lifetime read: the dimmer limit (`double` 0.05 at `0103c7c8`),
/// the pooled empty string (`0109b220`), the arrays' free slots (`010b7eb0`, `0101a8f0`), the fade
/// time (`011ad834`) and its floor (`double` 0.0 at `01012060`), the live object count (`011f4400`).
const DIMMER_LIMIT: u32 = 0x0103_c7c8;
const EMPTY_STRING: u32 = 0x0109_b220;
const ARRAY_FREE_SLOT: u32 = 0x010b_7eb0;
const NODES_ARRAY_FREE_SLOT: u32 = 0x0101_a8f0;
const FADE_TIME: u32 = 0x011a_d834;
const FADE_FLOOR: u32 = 0x0101_2060;
/// Stand-in functions: the arrays' free (called through the slot words above), an array vtable's
/// allocate and free slots, the rooms' and their shapes' tests.
const ARRAY_FREE_FN: u32 = 0x00ff_3100;
const ARRAY_ALLOCATE_FN: u32 = 0x00ff_3104;
const ARRAY_SLOT_FREE_FN: u32 = 0x00ff_3108;
const ARRAY_VTABLE: u32 = 0x00ff_3200;

fn count_up(e: &mut Engine, a: &[u32]) -> Ret {
    let n = e.mem.u32(a[0]).wrapping_add(1);
    e.mem.set_u32(a[0], n);
    ret(n)
}

fn count_down(e: &mut Engine, a: &[u32]) -> Ret {
    let n = e.mem.u32(a[0]).wrapping_sub(1);
    e.mem.set_u32(a[0], n);
    ret(n)
}

/// Logs its words under `TAG` and answers its first (a constructor's `this`).
fn this_logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, TAG, *w);
    }
    ret(a.first().copied().unwrap_or(0))
}

/// An array's slot reserved (`00b5c360`, `00761540`, `fastcall(array)`): a full array's buffer
/// grown (4 elements, else twice), the count up; answers the slot's index. Logs the array.
fn reserve(e: &mut Engine, a: &[u32]) -> Ret {
    let array = a[0];
    log(e, 0x40, array);
    let (count, capacity) = (e.mem.u32(array + 8), e.mem.u32(array + 0xc));
    if count == capacity {
        let grown = if capacity == 0 { 4 } else { capacity * 2 };
        let buffer = e.mem.alloc(4 * grown);
        let old = e.mem.u32(array + 4);
        for i in 0..count {
            let w = e.mem.u32(old + 4 * i);
            e.mem.set_u32(buffer + 4 * i, w);
        }
        words(e, array + 4, &[buffer]);
        e.mem.set_u32(array + 0xc, grown);
    }
    e.mem.set_u32(array + 8, count + 1);
    ret(count)
}

/// An array vtable's allocate slot: a fresh buffer of the element count asked.
fn array_allocate(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x41, a[0]);
    let buffer = e.mem.alloc(4 * a.get(1).copied().unwrap_or(4).max(1));
    ret(buffer)
}

/// The room shapes' point test (+0xb4) and the rooms' bound test (+0x110): the vtable's word at
/// `VT_SLOTS + 0x10` answers; each logs `this` and the word it is given.
fn inside_answer(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x42, a[0]);
    log(e, 0x42, a.get(1).copied().unwrap_or(0));
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + 0x10))
}

/// What every test here adds to the walk tests' world (`with_walk`: the walk's callees of other
/// families standing in, for the tests that walk).
fn world(e: &mut Engine, with_walk: bool) {
    if with_walk {
        stand_ins(e);
    } else {
        data_and_slots(e);
    }
    for page in [
        0x0101_2000,
        0x0101_a000,
        0x0103_c000,
        0x0109_b000,
        0x010b_7000,
        0x011a_d000,
        0x00ff_3000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(DIMMER_LIMIT, 0.05f64);
    e.set_global(FADE_FLOOR, 0.0f64);
    e.set_global(EMPTY_STRING, 0x0e5e_0008u32);
    e.set_global(ARRAY_FREE_SLOT, ARRAY_FREE_FN);
    e.set_global(NODES_ARRAY_FREE_SLOT, ARRAY_FREE_FN);
    words(e, ARRAY_VTABLE, &[0, ARRAY_ALLOCATE_FN, ARRAY_SLOT_FREE_FN]);
    e.register(0x00fd_f1c0, count_up);
    e.register(0x00fd_f1c4, count_down);
    e.register(VT_FN + 4, logged::<0x17>);
    e.register(VT_FN + 0xb4, inside_answer);
    e.register(VT_FN + 0x110, inside_answer);
    e.register(ARRAY_FREE_FN, logged::<0x43>);
    e.register(ARRAY_ALLOCATE_FN, array_allocate);
    e.register(ARRAY_SLOT_FREE_FN, logged::<0x44>);
    e.register(0x00b5_c360, reserve);
    e.register(0x0076_1540, reserve);
    for (address, f) in [
        (0x00b7_17a0u32, logged::<0x18> as AbiFn),
        (0x00e7_4d40, logged::<0x19>),
        (0x00e6_e830, logged::<0x1a>),
        (0x00aa_13e0, logged::<0x1b>),
        (0x00a7_4480, this_logged::<0x1c>),
        (0x00a5_b690, logged::<0x1d>),
        (0x00a5_b950, logged::<0x1e>),
        (0x00aa_1460, logged::<0x20>),
        (0x00aa_4060, logged::<0x21>),
    ] {
        e.register(address, f);
    }
}

/// A counted object (its count at +4) of `size` bytes with its own vtable.
fn counted(e: &mut Engine, size: u32, count: u32) -> u32 {
    let o = object(e, size, 0, 0, OTHER_RTTI);
    e.mem.set_u32(o + 4, count);
    o
}

/// The list at `list` (head, tail, count) holding `elements` as linked items. Answers the items.
fn linked(e: &mut Engine, list: u32, elements: &[u32]) -> Vec<u32> {
    let items: Vec<u32> = elements.iter().map(|_| e.mem.alloc(0xc)).collect();
    for (i, (&item, &element)) in items.iter().zip(elements).enumerate() {
        let next = items.get(i + 1).copied().unwrap_or(0);
        let previous = if i == 0 { 0 } else { items[i - 1] };
        words(e, item, &[next, previous, element]);
    }
    let ends = [
        items.first().copied().unwrap_or(0),
        items.last().copied().unwrap_or(0),
    ];
    words(e, list, &[ends[0], ends[1], items.len() as u32]);
    items
}

/// A geometry of a counted 0x100 bytes with a lighting property of `kind` (0: none).
fn lit_geometry(e: &mut Engine, kind: u32) -> u32 {
    let g = counted(e, 0x100, 2);
    if kind != 0 {
        let p = block(e, 0x80, &[]);
        e.mem.set_u32(p + 0x1c, kind);
        e.mem.set_u32(g + 0xa8, p);
    }
    g
}

/// An array (vtable, buffer, count, capacity) at `array` holding `elements`.
fn array(e: &mut Engine, array: u32, elements: &[u32]) {
    let buffer = if elements.is_empty() {
        0
    } else {
        block(e, 4 * elements.len() as u32 + 4, elements)
    };
    let n = elements.len() as u32;
    words(e, array, &[ARRAY_VTABLE, buffer, n, n]);
}

/// The property types: none, the bounds of 1 to 12, outside them.
const KINDS: [u32; 6] = [0, 1, 12, 13, 0xffff_ffff, 4];

/// A plain shadow scene light (no planes) with `NiLight` `ni`.
fn plain_light(e: &mut Engine, ni: u32) -> u32 {
    light(e, &[[0; 4]; 6], 0, ni, 0, 0)
}

trait Own {
    fn own(self) -> Diff;
}

impl Own for Diff {
    fn own(self) -> Diff {
        self.family(&lights::LIGHTS)
            .goes_by_address(crate::SCENE_HELPERS)
            .family(&leaf::LEAVES)
            .goes_by_address(&crate::LIGHTS_CROSS)
            .ignore_calls(&EXE_BODIES)
            // The typed radius test takes its square root natively.
            .ignore_calls(&[0x00ec_6040])
            .max_calls(20_000)
    }
}

#[test]
fn lights_words_equal() {
    Diff::new(entry!(
        0x00b5_a980,
        update::words_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .own()
    .inputs(&[Input::Word, Input::Of(&[0, 1])])
    .setup(|e, case| {
        let a = block(e, 4, &[case.word(0)]);
        let b = block(e, 4, &[case.word(0) ^ case.word(1)]);
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn lights_cull_lit() {
    // The geometries' property kinds (a pattern), a null element among them or not.
    Diff::new(entry!(0x00b9_ef30, lifetime::cull_lit(Ptr<_>)))
        .own()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Flag,
            Input::Of(&[0, 1, 3]),
        ])
        .setup(|e, case| {
            world(e, false);
            let l = plain_light(e, 0);
            let mut elements: Vec<u32> = (0..case.word(2) as usize)
                .map(|i| lit_geometry(e, KINDS[(i + case.word(0) as usize) % 6]))
                .collect();
            if case.word(1) != 0 {
                elements.insert(0, 0);
            }
            linked(e, l + 0xe0, &elements);
            let root = counted(e, 0x40, 2);
            linked(e, l + 0x12c, &[root]);
            vec![l]
        })
        .run()
        .assert_same();
}

#[test]
fn lights_set_up_fence() {
    // A marker shape already or not; the allocation fails or not; the pooled name the empty one or
    // a counted one; the geometry list empty or not.
    Diff::new(entry!(0x00b9_fba0, lifetime::set_up_fence(Ptr<_>)))
        .own()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e, false);
            // The list's add at the head (the scene node family's) stands in, as in the walk tests.
            e.register(0x00c1_b4a0, logged::<0x05>);
            let l = plain_light(e, 0);
            if case.word(0) != 0 {
                let shape = counted(e, 0xc4, 3);
                e.mem.set_u32(l + 0x13c, shape);
            }
            let block_answer = if case.word(1) != 0 {
                0
            } else {
                counted(e, 0xc4, 0)
            };
            set_logged_answer(e, 0x1b, block_answer);
            let name = if case.word(2) != 0 {
                e.global::<u32>(EMPTY_STRING)
            } else {
                block(e, 0x10, &[5, 0, 0x6c61_6d70]) + 8
            };
            set_logged_answer(e, 0x1d, name);
            if case.word(3) != 0 {
                let g = lit_geometry(e, 1);
                linked(e, l + 0xe0, &[g]);
            }
            vec![l]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn lights_remove_behind_fence() {
    // The fence (none, the head, the second item, the last); the geometries' kinds; a null element.
    Diff::new(entry!(0x00ba_02b0, lifetime::remove_behind_fence(Ptr<_>)))
        .own()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
        ])
        .setup(|e, case| {
            world(e, false);
            let l = plain_light(e, 0);
            let mut elements: Vec<u32> = (0..4usize)
                .map(|i| lit_geometry(e, KINDS[(i + case.word(1) as usize) % 6]))
                .collect();
            if case.word(2) != 0 {
                elements[2] = 0;
            }
            let items = linked(e, l + 0xe0, &elements);
            let fence = match case.word(0) {
                0 => 0,
                1 => items[0],
                2 => items[1],
                _ => items[3],
            };
            e.mem.set_u32(l + 0x138, fence);
            vec![l]
        })
        .run()
        .assert_same();
}

/// A list of `n` counted elements (counts 1 or 4 by `counts`), one null where `null` says (past the
/// end: none), at a block. Answers the list and its items.
fn counted_list(e: &mut Engine, n: usize, counts: u32, null: usize) -> (u32, Vec<u32>) {
    let list = block(e, 0xc, &[]);
    let elements: Vec<u32> = (0..n)
        .map(|i| {
            if i == null {
                0
            } else {
                counted(e, 0x40, if (counts >> i) & 1 != 0 { 1 } else { 4 })
            }
        })
        .collect();
    let items = linked(e, list, &elements);
    (list, items)
}

#[test]
fn lights_remove_pos() {
    // The list's length; the position (the head, the second, the tail, a stray item); the
    // elements' counts (1: the removal deletes it); a null element at the second place.
    Diff::new(entry!(
        0x00b9_efa0,
        lifetime::remove_pos(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .own()
    .inputs(&[
        Input::Of(&[1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 0b101, 0b111]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e, false);
        let n = case.word(0) as usize;
        let null = if case.word(3) != 0 { 1 } else { 9 };
        let (list, items) = counted_list(e, n, case.word(2), null);
        let item = match case.word(1) {
            0 => items[0],
            1 => items[1.min(n - 1)],
            2 => items[n - 1],
            _ => {
                let stray = counted(e, 0x40, 2);
                block(e, 0xc, &[0, 0, stray])
            }
        };
        let position = block(e, 4, &[item]);
        let out = block(e, 4, &[0x0bad_0000]);
        vec![list, out, position]
    })
    .run()
    .assert_same();
}

#[test]
fn lights_remove() {
    // The list's length; the element wanted (the head's, the second's, the tail's, one not
    // listed, null); the counts; a null element at the second place.
    Diff::new(entry!(
        0x00b9_fcc0,
        lifetime::remove(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .own()
    .inputs(&[
        Input::Of(&[1, 3]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 0b111]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e, false);
        let n = case.word(0) as usize;
        let null = if case.word(3) != 0 { 1 } else { 9 };
        let (list, items) = counted_list(e, n, case.word(2), null);
        let element_of = |e: &Engine, item: u32| e.mem.u32(item + 8);
        let wanted = match case.word(1) {
            0 => element_of(e, items[0]),
            1 => element_of(e, items[1.min(n - 1)]),
            2 => element_of(e, items[n - 1]),
            3 => counted(e, 0x40, 2),
            _ => 0,
        };
        let element = block(e, 4, &[wanted]);
        let out = block(e, 4, &[0x0bad_0000]);
        vec![list, out, element]
    })
    .run()
    .assert_same();
}

#[test]
fn lights_first_light() {
    // The property's light list: empty, one light, two.
    Diff::new(entry!(
        0x00b7_0490,
        lifetime::first_light(Ptr<_>, Ptr<_>) -> u32
    ))
    .own()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e, false);
        let property = block(e, 0x80, &[]);
        let lights: Vec<u32> = (0..case.word(0)).map(|_| plain_light(e, 0)).collect();
        linked(e, property + 0x60, &lights);
        let iterator = block(e, 4, &[0x0bad_0000]);
        vec![property, iterator]
    })
    .run()
    .assert_same();
}

#[test]
fn lights_set_fade_target() {
    // The target the same as the current one or not; the restart flag; the fade time (1, 5, 0);
    // swept: the target, the current one and the elapsed time.
    Diff::new(entry!(
        0x00b9_bb10,
        lifetime::set_fade_target(Ptr<_>, u32, u8)
    ))
    .own()
    .control_words(&[MAIN_THREAD])
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[ONE, 0x40a0_0000, 0]),
        Input::F32Swept(HALF),
        Input::F32Swept(ONE),
        Input::F32Swept(TWO),
    ])
    .float_sweep(96)
    .setup(|e, case| {
        world(e, false);
        e.set_global(FADE_TIME, case.word(2));
        let l = plain_light(e, 0);
        let target = bits(case, 3);
        let current = if case.word(0) != 0 {
            target
        } else {
            bits(case, 4)
        };
        words(e, l + 0xd8, &[current, bits(case, 5)]);
        vec![l, target, case.word(1)]
    })
    .run()
    .assert_same();
}

/// A light for the destructors: geometries with properties in its list, its pointers (each a
/// counted object: count 1 deletes it, else kept; or none), its arrays (with buffers or not), a
/// root list.
fn dying_light(e: &mut Engine, case: &Case) -> u32 {
    let l = plain_light(e, 0);
    e.mem.set_u32(l, 0x010b_7eb8);
    let elements: Vec<u32> = (0..2usize).map(|i| lit_geometry(e, KINDS[i + 1])).collect();
    linked(e, l + 0xe0, &elements);
    let root = counted(e, 0x40, 2);
    linked(e, l + 0x12c, &[root]);
    let pattern = case.word(0);
    for (k, offset) in [0xf0u32, 0xf8, 0x10c, 0x114, 0x128, 0x13c, 0x140, 0x20c]
        .into_iter()
        .enumerate()
    {
        let object = match (pattern >> (2 * k)) & 3 {
            0 => 0,
            1 => counted(e, 0x40, 1),
            _ => counted(e, 0x40, 3),
        };
        e.mem.set_u32(l + offset, object);
    }
    e.mem.set_u16(l + 0x110, 0x22);
    e.mem.set_u32(l + 0x138, 0x77);
    for (k, offset) in [0x210u32, 0x220, 0x230].into_iter().enumerate() {
        let elements: Vec<u32> = if (case.word(1) >> k) & 1 != 0 {
            vec![0x10, 0x20]
        } else {
            vec![]
        };
        array(e, l + offset, &elements);
    }
    l
}

#[test]
fn lights_destruct() {
    // The pointers' pattern (two bits each: none, deleted, kept); which arrays hold buffers.
    Diff::new(entry!(0x00b9_f0c0, lifetime::destruct(Ptr<_>)))
        .own()
        .inputs(&[
            Input::Of(&[0, 0x5555, 0xaaaa, 0x9a5c, 0x3c69]),
            Input::Of(&[0, 1, 6, 7]),
        ])
        .setup(|e, case| {
            world(e, false);
            e.register(0x00b6_d4c0, logged::<0x1f>);
            e.set_global(0x011f_4400, 9u32);
            vec![dying_light(e, case)]
        })
        .run()
        .assert_same();
}

#[test]
fn lights_delete() {
    // The flags (bit 0 frees the block); the pointers' pattern; the arrays' buffers.
    Diff::new(entry!(0x00ba_00e0, lifetime::delete(Ptr<_>, u32) -> Ptr<_>))
        .own()
        .inputs(&[
            Input::Of(&[0x9a5c, 0x5555]),
            Input::Of(&[0, 7]),
            Input::Of(&[0, 1, 3]),
        ])
        .setup(|e, case| {
            world(e, false);
            e.register(0x00b6_d4c0, logged::<0x1f>);
            e.set_global(0x011f_4400, 9u32);
            let l = dying_light(e, case);
            vec![l, case.word(2)]
        })
        .goes_by_address(&[0x00aa_1460])
        .run()
        .assert_same();
}

#[test]
fn lights_array_destruct() {
    // A buffer or none.
    Diff::new(entry!(0x00b9_e8f0, lifetime::array_destruct(Ptr<_>)))
        .own()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e, false);
            let a = block(e, 0x10, &[]);
            let elements: Vec<u32> = if case.word(0) != 0 {
                vec![1, 2, 3]
            } else {
                vec![]
            };
            array(e, a, &elements);
            vec![a]
        })
        .run()
        .assert_same();
}

#[test]
fn lights_array_delete() {
    // A buffer or none; the flags.
    Diff::new(entry!(
        0x00b9_e920,
        lifetime::array_delete(Ptr<_>, u8) -> Ptr<_>
    ))
    .own()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 0x81])])
    .setup(|e, case| {
        world(e, false);
        let a = block(e, 0x10, &[]);
        let elements: Vec<u32> = if case.word(0) != 0 { vec![7] } else { vec![] };
        array(e, a, &elements);
        vec![a, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The portal graph of an update case: `rooms` rooms (each inside by its shape, by its bound, or
/// not: `inside` two bits each; holding the light already when `listed` says), each with one
/// portal whose far object lists the light when `linked_far` says, and a portal both rooms share
/// (listed after room 0's own and first in room 1's, which also holds a null: an inside room 0
/// links it before the outside room 1 meets it); the graph's own portal, its objects (a tree and a
/// null) and two always-rendered objects (one with a parent).
fn portal_graph(
    e: &mut Engine,
    case: &Case,
    light: u32,
    inside: u32,
    listed: bool,
    linked_far: bool,
) -> u32 {
    let graph = block(e, 0x80, &[]);
    e.mem.set_u32(graph + 0x28, 1);
    let mut rooms = Vec::new();
    let mut graph_portals = Vec::new();
    let shared_far = object(e, 0x100, 0, 0, OTHER_RTTI);
    let svt = e.mem.u32(shared_far);
    e.mem.set_u32(svt + VT_SLOTS, shared_far);
    array(
        e,
        shared_far + 0xb0,
        &if linked_far { vec![light] } else { vec![] },
    );
    let shared = block(e, 0x110, &[]);
    e.mem.set_u32(shared + 0x104, shared_far);
    for r in 0..2u32 {
        // A room is a node (its `IsNode` answers itself) with a bound and no children.
        let room = object(e, 0x100, 0, 0, OTHER_RTTI);
        let vt = e.mem.u32(room);
        e.mem.set_u32(vt + VT_SLOTS, room);
        let b = block(e, 0x10, &[bits(case, 9), ONE, TWO, 0x4120_0000]);
        e.mem.set_u32(room + 0x20, b);
        let answer = (inside >> (2 * r)) & 3;
        e.mem.set_u32(vt + VT_SLOTS + 0x10, u32::from(answer == 2));
        let shape = object(e, 0x40, 0, 0, OTHER_RTTI);
        let svt = e.mem.u32(shape);
        e.mem.set_u32(svt + VT_SLOTS + 0x10, u32::from(answer == 1));
        let holder = block(e, 0x10, &[0, 0, 0, shape]);
        e.mem.set_u32(room + 0xac, holder);
        array(e, room + 0xdc, &if listed { vec![light] } else { vec![] });
        let far = object(e, 0x100, 0, 0, OTHER_RTTI);
        let fvt = e.mem.u32(far);
        e.mem.set_u32(fvt + VT_SLOTS, far);
        array(
            e,
            far + 0xb0,
            &if linked_far { vec![light] } else { vec![] },
        );
        let portal = block(e, 0x110, &[]);
        e.mem.set_u32(portal + 0x104, far);
        let portals = block(e, 0xc, &[]);
        let own = if r == 0 {
            vec![portal, shared]
        } else {
            vec![shared, 0, portal]
        };
        linked(e, portals, &own);
        e.mem.set_u32(room + 0xb4, e.mem.u32(portals));
        rooms.push(room);
        if r == 0 {
            graph_portals.push(portal);
        }
    }
    let room_list = block(e, 0xc, &[]);
    rooms.insert(1, 0);
    linked(e, room_list, &rooms);
    e.mem.set_u32(graph + 0x20, e.mem.u32(room_list));
    let portal_list = block(e, 0xc, &[]);
    graph_portals.push(0);
    linked(e, portal_list, &graph_portals);
    e.mem.set_u32(graph + 0x14, e.mem.u32(portal_list));
    let t = tree(e, case, 1, 9);
    let objects = block(e, 8, &[t, 0]);
    words(e, graph + 0x6c, &[objects, 2]);
    let always = [geometry(e, true, 1, true), geometry(e, true, 1, true)];
    let parent = block(e, 0x10, &[]);
    e.mem.set_u32(always[1] + 0x18, parent);
    let base = block(e, 8, &always);
    e.mem.set_u32(graph + 0x40, base);
    e.mem.set_u16(graph + 0x48, 2);
    graph
}

#[test]
fn lights_update_light() {
    // The `NiLight` culled; its dimmer (1, below the limit, NaN); the node's graph (none, without
    // rooms, with rooms); the node the world's (its children 3 and 6 only) or another; its
    // children's pattern; the rooms' answers (two bits each: not, by the shape, by the bound); the
    // light already in each room and in each portal's far object; a marker shape already; floats
    // for the places; the node's child count (the world node's size guards at 3 and 6); the light's
    // portal array without a buffer.
    Diff::new(entry!(0x00b5_d300, update::update_light(Ptr<_>, Ptr<_>)))
        .own()
        .inputs(&[
            Input::Flag,
            Input::Of(&[ONE, 0x3d00_0000, 0x7fc0_0000]),
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[0, 1, 4, 5]),
            Input::Of(&[0, 1, 2, 9, 6]),
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::F32Swept(ONE),
            Input::F32Swept(HALF),
            Input::Of(&[7, 3, 4, 6]),
            Input::Flag,
        ])
        .max_cases(400)
        .float_sweep(16)
        .setup(|e, case| {
            world(e, true);
            e.register(0x00b6_d4c0, logged::<0x1f>);
            // The pooled name answers the empty one, which is never counted.
            set_logged_answer(e, 0x1d, 0x0e5e_0008);
            let ni = ni_light(e, case, 9, 0x4248_0000, OTHER_RTTI);
            e.mem.set_u32(ni + 0x30, case.word(0));
            e.mem.set_u32(ni + 0xc4, case.word(1));
            let l = plain_light(e, ni);
            if case.word(8) != 0 {
                let shape = counted(e, 0xc4, 2);
                e.mem.set_u32(l + 0x13c, shape);
            }
            set_logged_answer(e, 0x1b, 0);
            let kept = [geometry(e, true, 1, true), geometry(e, true, 4, true)];
            linked(e, l + 0xe0, &kept);
            for offset in [0x210u32, 0x220, 0x230] {
                array(e, l + offset, &[0x5a5a_0000]);
            }
            if case.word(12) != 0 {
                array(e, l + 0x220, &[]);
            }
            let world_node = e.mem.u32(0x011f_91c8);
            let node = if case.word(3) != 0 {
                world_node
            } else {
                let n = block(e, 0x200, &[]);
                words(e, n + 0x1e4, &[HALF, 0, 0]);
                n
            };
            // The children (seven, or 3, 4 or 6): trees, a geometry (no node), a null, by the pattern.
            let k = case.word(4);
            let count = case.word(11);
            let children: Vec<u32> = (0..count)
                .map(|i| match (i + k) % 4 {
                    0 => tree(e, case, k + i, 9),
                    1 => geometry(e, true, 1, true),
                    2 => 0,
                    _ => tree(e, case, k ^ 1, 9),
                })
                .collect();
            let base = block(e, 4 * 8, &children);
            e.mem.set_u32(node + 0xa0, base);
            e.mem.set_u16(node + 0xa6, count as u16);
            let graph = match case.word(2) {
                0 => 0,
                1 => {
                    let g = portal_graph(
                        e,
                        case,
                        l,
                        case.word(5),
                        case.word(6) != 0,
                        case.word(7) != 0,
                    );
                    e.mem.set_u32(g + 0x28, 0);
                    g
                }
                _ => portal_graph(
                    e,
                    case,
                    l,
                    case.word(5),
                    case.word(6) != 0,
                    case.word(7) != 0,
                ),
            };
            e.mem.set_u32(node + 0x1e0, graph);
            vec![node, l]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn draw_f_cast_to_record() {
    // The object's record: the one asked, a record whose base is it, an unrelated one, none.
    Diff::new(entry!(
        0x00b4_f580,
        draw_f::helpers::cast_to_record(Ptr<_>, u32) -> u32
    ))
    .family(&draw_f::DRAW_F)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        data_and_slots(e);
        let wanted = block(e, 8, &[0, 0]);
        let record = match case.word(0) {
            0 => wanted,
            1 => block(e, 8, &[0, wanted]),
            2 => block(e, 8, &[0, OTHER_RTTI]),
            _ => 0,
        };
        let o = object(e, 0x20, 0, 0, record);
        vec![o, wanted]
    })
    .run()
    .assert_same();
}

/// A shader manager with `free` maps in its free list and `used` in its used one (counted 1 or 3
/// by `counts`).
fn manager(e: &mut Engine, free: usize, used: usize, counts: u32) -> (u32, Vec<u32>) {
    let m = block(e, 0xb0, &[]);
    let maps: Vec<u32> = (0..free + used)
        .map(|i| counted(e, 0x40, if (counts >> i) & 1 != 0 { 1 } else { 3 }))
        .collect();
    linked(e, m + 0x90, &maps[..free]);
    linked(e, m + 0x9c, &maps[free..]);
    (m, maps)
}

trait Maps {
    fn maps(self) -> Diff;
}

impl Maps for Diff {
    fn maps(self) -> Diff {
        // The removals are the lights family's, the lists' add the cell references family's (its
        // translation answers by address here).
        self.family(&shader::SHADER)
            .family(&lights::LIGHTS)
            .goes_by_address(crate::SCENE_HELPERS)
            .family(&leaf::LEAVES)
            .goes_by_address(&crate::LIGHTS_CROSS)
            .goes_by_address(&[0x00a5_a310])
            .control_words(&[OTHER_THREADS, MAIN_THREAD])
            .max_calls(20_000)
    }
}

/// The lists' add at the tail (`00a5a310`): logs the list and the pointer's object, which the new
/// item holds (counted), and links an item at the tail.
fn add_tail(e: &mut Engine, a: &[u32]) -> Ret {
    let (list, held) = (a[0], e.mem.u32(a[1]));
    log(e, 0x45, list);
    log(e, 0x45, held);
    if held != 0 {
        let n = e.mem.u32(held + 4);
        e.mem.set_u32(held + 4, n + 1);
    }
    let item = e.mem.alloc(0xc);
    let tail = e.mem.u32(list + 4);
    words(e, item, &[0, tail, held]);
    if tail != 0 {
        e.mem.set_u32(tail, item);
    } else {
        e.mem.set_u32(list, item);
    }
    let count = e.mem.u32(list + 8);
    words(e, list + 4, &[item, count + 1]);
    ret(0)
}

#[test]
fn shader_take_map() {
    // Free maps (none, one, two); used ones; the counts.
    Diff::new(entry!(
        0x00b6_d3f0,
        shader::shadow_maps::take_map(Ptr<_>) -> u32
    ))
    .maps()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 3]),
    ])
    .setup(|e, case| {
        world(e, false);
        e.register(0x00a5_a310, add_tail);
        let (m, _) = manager(
            e,
            case.word(0) as usize,
            case.word(1) as usize,
            case.word(2),
        );
        vec![m]
    })
    .run()
    .assert_same();
}

#[test]
fn shader_give_back_map() {
    // Used maps (one to three); the map given back (each of them, one not used, none); the counts.
    Diff::new(entry!(
        0x00b6_d4c0,
        shader::shadow_maps::give_back_map(Ptr<_>, u32)
    ))
    .maps()
    .inputs(&[
        Input::Of(&[1, 2, 3]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 0b101, 0b111]),
    ])
    .setup(|e, case| {
        world(e, false);
        e.register(0x00a5_a310, add_tail);
        let used = case.word(0) as usize;
        let (m, maps) = manager(e, 1, used, case.word(2));
        let map = match case.word(1) {
            k @ 0..=2 => maps[1 + (k as usize).min(used - 1)],
            3 => counted(e, 0x40, 2),
            _ => 0,
        };
        vec![m, map]
    })
    .run()
    .assert_same();
}

/// The bodies the lights and scene node families answer in place or call directly because a slot or
/// a function pointer holds them, each with its last byte in the exe: the objects' `IsNode` and
/// `IsTriBasedGeom` (the object itself, 0), the lights' `GetRTTI` (point, directional, ambient), the
/// arrays' word compare a search is given (`00b5a980`, Ghidra made no function there; the next
/// starts at `00b5a9a0`) and the arrays' element move (`00cb9930`, done in place).
const ANSWERED_IN_PLACE: [(u32, u32); 8] = [
    (0x0068_15c0, 0x0068_15cd),
    (0x00e6_8810, 0x00e6_8812),
    (0x00ac_bb70, 0x00ac_bb7c),
    (0x00a7_d790, 0x00a7_d795),
    (0x00a7_5c70, 0x00a7_5c75),
    (0x00a9_b390, 0x00a9_b395),
    (0x00b5_a980, 0x00b5_a99f),
    (0x00cb_9930, 0x00cb_999c),
];

/// None of those bodies is one an extender wraps (`WRAPS`, the game patches' `PATCH_WRAPS`: JIP LN
/// models its vtable hooks as wraps, so the slot still holds the plain body), holds an extender's
/// patch site (`all_sites`: the main table and the game patches' `PATCH_SITES`), or is one a
/// fix or plugin registers over (`overridable.tsv`).
#[test]
fn lights_slot_answers_are_not_wrapped() {
    use engine_core::extend::{all_sites, all_wraps};
    let wrapped: Vec<u32> = all_wraps().map(|w| w.addr).collect();
    let overridable: Vec<u32> = include_str!("../../../engine-core/data/overridable.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter_map(|l| u32::from_str_radix(l.split('\t').next().unwrap_or_default(), 16).ok())
        .collect();
    for (start, last) in ANSWERED_IN_PLACE {
        let inside = |a: u32| (start..=last).contains(&a);
        assert!(
            !wrapped.iter().any(|&a| inside(a)),
            "{start:08x} is wrapped"
        );
        assert!(
            !overridable.iter().any(|&a| inside(a)),
            "{start:08x} is overridable"
        );
        let site = all_sites().find(|s| inside(s.addr));
        assert!(site.is_none(), "{start:08x} holds a site: {site:x?}");
    }
}
