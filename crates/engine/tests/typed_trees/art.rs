//! How a tree model makes its node.

use super::leaves::{
    collision_objects, leaves_world, log_words, LEAVES_LOCALS, ROUNDING_BY_THREAD,
};
use super::node::*;
use super::*;
use engine_core::typed::diff::Case;
use engine_typed::scene::tree_art;

/// `BSTreeModel`'s members.
const TYPE: u32 = 8;
const SPEED_TREE: u32 = 0xc;
const BRANCH_DATA: u32 = 0x14;
const LEAF_DATA: u32 = 0x18;
const BILLBOARD: u32 = 0x1c;
const BRANCH_PROPERTIES: u32 = 0x24;
const LEAF_PROPERTIES: u32 = 0x28;
const BRANCH_TEXTURES: u32 = 0x2c;
const TRUNK_HEIGHT: u32 = 0x48;
const TRUNK_WIDTH: u32 = 0x4c;

const TRI_STRIPS_CONSTRUCT: u32 = 0x00a7_1cc0;
const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4480;
const MODEL_DATA: u32 = 0x0054_95f0;
const FREE_RENDER_PASSES: u32 = 0x00ba_a000;
const LOAD_TEXTURE_SET: u32 = 0x00b6_6ad0;
const PREPARE_OBJECT: u32 = 0x00b5_7e30;
const SET_ADDITIONAL_DATA: u32 = 0x0053_9ef0;
const CREATE_TREE_BODY: u32 = 0x00c8_1380;
const UPDATE: u32 = 0x00a5_9c90;
const PRECACHE_GEOMETRY: u32 = 0x00ff_5200;
const PACK_GEOMETRY: u32 = 0x00ff_5210;

/// A part's levels by the case's word: whether each has geometry data and a shader property.
const LEVELS: &[&[(bool, bool)]] = &[
    &[(true, true), (true, true)],
    &[(true, false), (false, true), (true, true)],
    &[],
];
/// The words of a part without the array of the data and without that of the properties.
const NO_DATA: u32 = 3;
const NO_PROPERTIES: u32 = 4;

/// The model's type (3 without a SpeedTree), its branches and leaves, what is missing (1 the billboard,
/// 2 the model's body), which allocation fails ([`failing_size`]), whether the geometry's data has its
/// additional data and buffers (bits 0 and 1), whether the callees move the property arrays, and
/// whether the leaves collide; then the trunk's height and width and the tree's scale.
const ART: &[Input] = &[
    Input::Of(&[1, 2, 0, 3]),
    Input::Of(&[0, 1, 2, NO_DATA, NO_PROPERTIES]),
    Input::Of(&[1, 0, 2, NO_DATA, NO_PROPERTIES]),
    Input::Of(&[0, 1, 2]),
    Input::Of(&[0, 1, 2, 3]),
    Input::Of(&[0, 1, 2, 3]),
    Input::Flag,
    Input::Of(&[0, 1]),
    Input::Of(&[
        0x4282_0000, // 65
        0x4280_0000, // 64
        0x4280_0001,
        0x427f_ffff,
        0xc282_0000,
        0x7f80_0000,
        0x7fc0_0000,
        0x7f80_0001,
    ]),
    Input::F32,
    Input::F32,
];

/// The node, the second geometry or the second alpha property.
fn failing_size(word: u32) -> (u32, u32) {
    [(0, 0), (NODE_SIZE, 1), (0xc4, 2), (0x1c, 2)][word as usize]
}

fn levels(word: u32) -> &'static [(bool, bool)] {
    match word {
        NO_DATA | NO_PROPERTIES => LEVELS[0],
        _ => LEVELS[word as usize],
    }
}

/// Whether the exe goes on with a null pointer: without a node, where it sets the shader of a geometry
/// it could not allocate, and where a base model's branches have no shader property to pack them.
fn art_stops(case: &Case) -> bool {
    let with_data = |word: u32| {
        let made = !matches!(word, NO_DATA | NO_PROPERTIES);
        levels(word)
            .iter()
            .filter(|(data, _)| made && *data)
            .count()
    };
    let branches = with_data(case.word(1));
    let set_shader = if case.word(0) == 2 { branches } else { 0 };
    let geometries = branches + with_data(case.word(2));
    let without_shader = branches - set_shader;
    let unpacked = case.word(0) != 2 && case.word(1) == 1;
    case.word(0) != 3
        && match case.word(4) {
            1 => true,
            2 => unpacked || (without_shader + 1..=geometries).contains(&2),
            _ => unpacked,
        }
}

/// An array of pointers behind its count.
fn pointers(e: &mut Engine, objects: &[u32]) -> u32 {
    let count = objects.len() as u32;
    let block = dirty(e, 4 * count + 4);
    e.mem.set_u32(block, count);
    for (at, &object) in (block + 4..).step_by(4).zip(objects) {
        e.mem.set_u32(at, object);
    }
    block + 4
}

/// A shader property that packs geometry.
fn property(e: &mut Engine) -> u32 {
    let vtable = e.mem.alloc(0xd8);
    e.mem.set_u32(vtable + 0xd4, PACK_GEOMETRY);
    let property = dirty(e, 0x10);
    e.mem.set_u32(property, vtable);
    property
}

/// A part's arrays of data and properties in the model, and two more of properties the callees move
/// to.
fn part(e: &mut Engine, model: u32, word: u32, [data, properties]: [u32; 2]) -> [u32; 2] {
    let levels = levels(word);
    let made = |e: &mut Engine, there: bool, make: fn(&mut Engine) -> u32| {
        if there {
            make(e)
        } else {
            0
        }
    };
    let objects: Vec<u32> = levels
        .iter()
        .map(|&(there, _)| made(e, there, |e| dirty(e, 0x10)))
        .collect();
    let array = pointers(e, &objects);
    e.mem
        .set_u32(model + data, if word == NO_DATA { 0 } else { array });
    let mut arrays = [0; 3];
    for array in &mut arrays {
        let objects: Vec<u32> = levels
            .iter()
            .map(|&(_, there)| made(e, there, property))
            .collect();
        *array = pointers(e, &objects);
    }
    let [first, others @ ..] = arrays;
    let held = if word == NO_PROPERTIES { 0 } else { first };
    e.mem.set_u32(model + properties, held);
    others
}

/// The allocators, with room behind a block for a constructor that answers another address.
fn art_allocators(e: &mut Engine, failing: (u32, u32)) {
    let made = e.mem.alloc(4);
    for (allocator, size) in [(0x00aa_3e40, 1), (0x00aa_13e0, 0)] {
        stand_in(e, allocator, size + 1, move |e, a| {
            if a[size] == failing.0 {
                let n = e.mem.u32(made) + 1;
                e.mem.set_u32(made, n);
                if n == failing.1 {
                    return Ret::default();
                }
            }
            dirty(e, a[size] + 0x10).into_ret()
        });
    }
}

/// The node's real virtual functions, and a parent that logs its children.
fn node_slots(e: &mut Engine) {
    for (slot, body) in [
        (0x104, 0x0066_b5c0),
        (0x108, 0x0066_b5e0),
        (0x10c, 0x0066_b600),
        (0x110, 0x0066_b7d0),
        (0x11c, 0x0066_b8b0),
        (0x120, 0x0066_ba30),
        (0x124, 0x0066_bbb0),
    ] {
        e.mem.set_u32(NODE_VTABLE + slot, body);
    }
    slot(e, (NODE_VTABLE, 0xb0), 2, |_, _| Ret::default());
    slot(e, (NI_NODE_VTABLE, 0xdc), 3, |_, _| Ret::default());
    slot(e, (NI_NODE_VTABLE, 0xe8), 2, |_, _| Ret::default());
}

fn art_world(e: &mut Engine, case: &Case) {
    node_world(e);
    construct_world(e);
    leaves_world(e);
    art_allocators(e, failing_size(case.word(4)));
    node_slots(e);
    logging(
        e,
        &[
            (0x0043_9410, 2),
            (0x0043_93c0, 2),
            (0x0049_ed90, 2),
            (0x0043_93e0, 2),
            (0x0094_db80, 2),
            (0x00aa_4060, 2),
            (SET_ADDITIONAL_DATA, 2),
            (PRECACHE_GEOMETRY, 5),
        ],
    );
    // `GetCurrentThreadId` and `InterlockedCompareExchange`, for the lock of the property update.
    stand_in(e, 0x00fd_f1d0, 0, |_, _| 0x1234u32.into_ret());
    stand_in(e, 0x00fd_f1bc, 3, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        old.into_ret()
    });
    e.map(0x011f_5000, 0x1000);
    stand_in(e, 0x0043_91c0, 1, |_, a| (a[0] + 8).into_ret());
    stand_in(e, 0x00c6_b910, 1, |_, a| a[0].into_ret());
    slot(e, (0x0103_046c, 0x8c), 2, |_, _| Ret::default());
    for construct in [TRI_STRIPS_CONSTRUCT, TRI_SHAPE_CONSTRUCT] {
        stand_in(e, construct, 2, |e, a| {
            let geometry = a[0] + 0x10;
            e.mem.set_u32(geometry + 4, 0);
            geometry.into_ret()
        });
    }
    stand_in(e, 0x00b5_5560, 1, |_, a| (a[0] + 0x1000).into_ret());
    stand_in(e, PACK_GEOMETRY, 2, |_, a| (a[0] ^ a[1]).into_ret());
    // A geometry's data: whether it has its additional data (+0x30) and its buffers (+0x34).
    let data = dirty(e, 0x40);
    for (bit, at) in [(1, 0x30), (2, 0x34)] {
        let word = if case.word(5) & bit == 0 {
            0
        } else {
            0x1234_5678
        };
        e.mem.set_u32(data + at, word);
    }
    stand_in(e, MODEL_DATA, 1, move |_, _| data.into_ret());
    stand_in(e, CREATE_TREE_BODY, 2, |e, _| counted(e, 1).into_ret());
    stand_in(e, UPDATE, 1, |e, a| {
        log_words(e, UPDATE, a[1], 2);
        let last = u32::from(e.mem.u8(a[1] + 8));
        log(e, UPDATE, last);
        Ret::default()
    });
    let renderer = dirty(e, 0x10);
    let vtable = e.mem.alloc(0xf0);
    e.mem.set_u32(vtable + 0xec, PRECACHE_GEOMETRY);
    e.mem.set_u32(renderer, vtable);
    stand_in(e, 0x0043_c4b0, 0, move |_, _| renderer.into_ret());
}

fn art_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    art_world(e, case);
    let missing = case.word(3);
    let body = if missing == 2 { 0 } else { counted(e, 2) };
    let counts = [1, 2].map(|i| levels(case.word(i)).len() as u16);
    let model = model(e, 2, counts, body);
    e.mem.set_u32(model + TYPE, case.word(0));
    let tree = e.mem.u32(model + SPEED_TREE);
    collision_objects(
        e,
        tree,
        &[0],
        &[0x4000_0000, 0x4040_0000, 0x4080_0000, 0x40a0_0000],
    );
    e.mem.set_u8(0x011d_5e88, case.word(7) as u8);
    e.mem.set_f32(0x011c_582c, 0.125);
    e.mem.set_f32(0x011d_5d34, 10.0);
    if case.word(0) == 3 {
        e.mem.set_u32(model + SPEED_TREE, 0);
    }
    let billboard = if missing == 1 { 0 } else { counted(e, 2) };
    e.mem.set_u32(model + BILLBOARD, billboard);
    e.mem.set_u32(model + BRANCH_TEXTURES, 0x1234_5678);
    e.mem.set_u32(model + TRUNK_HEIGHT, case.word(8));
    e.mem.set_f32(model + TRUNK_WIDTH, case.f32(9));

    let branches = part(e, model, case.word(1), [BRANCH_DATA, BRANCH_PROPERTIES]);
    let leaves = part(e, model, case.word(2), [LEAF_DATA, LEAF_PROPERTIES]);
    let moves = case.word(6) != 0;
    let calls = e.mem.alloc(4);
    for (callee, words) in [
        (FREE_RENDER_PASSES, 1),
        (LOAD_TEXTURE_SET, 3),
        (PREPARE_OBJECT, 3),
    ] {
        stand_in(e, callee, words, move |e, _| {
            let n = e.mem.u32(calls);
            e.mem.set_u32(calls, n + 1);
            if moves {
                e.mem
                    .set_u32(model + BRANCH_PROPERTIES, branches[n as usize % 2]);
                e.mem
                    .set_u32(model + LEAF_PROPERTIES, leaves[n as usize % 2]);
            }
            Ret::default()
        });
    }
    vec![model, case.f32(10).to_bits()]
}

/// The words of calls that point into `CreateArt`'s frame, with how much the callee finds there
/// (nothing in what it fills).
const ART_LOCALS: &[(u32, usize, u32)] = &[
    (0x0040_4eb0, 0, 0),
    (0x0040_4f00, 0, 0),
    (0x0040_4ee0, 0, 4),
    (0x0040_4f70, 0, 4),
    (0x0063_3c90, 0, 0),
    (0x0066_b0d0, 0, 4),
    (0x0045_cec0, 0, 4),
    (0x0043_d410, 0, 0),
    (UPDATE, 1, 9),
    (0x004b_0310, 2, 4),
];

#[test]
fn art_create() {
    Diff::new(entry!(
        0x0066_9fd0,
        tree_art::create_art(Ptr<_>, f32) -> Ptr
    ))
    .nodes()
    .locals(ART_LOCALS)
    .locals(LEAVES_LOCALS)
    .inputs(ART)
    .float_sweep(FLOAT_SWEEP)
    .setup(art_setup)
    .expect_stops(art_stops)
    .run()
    .assert_same();
}

#[test]
fn art_create_reaches_every_branch() {
    reaches(
        0x0066_9fd0,
        ART,
        art_setup,
        art_stops,
        &[
            ("no SpeedTree", |e| logged(e, UPDATE).is_empty()),
            ("the model's trunk or none", |e| {
                logged(e, CREATE_TREE_BODY).is_empty() && !logged(e, UPDATE).is_empty()
            }),
            ("a scaled trunk", |e| {
                !logged(e, CREATE_TREE_BODY).is_empty()
            }),
            ("no branches", |e| {
                logged(e, TRI_STRIPS_CONSTRUCT).is_empty()
            }),
            ("two branches", |e| {
                logged(e, TRI_STRIPS_CONSTRUCT).len() == 4
            }),
            ("no leaves", |e| logged(e, TRI_SHAPE_CONSTRUCT).is_empty()),
            ("two leaves", |e| logged(e, TRI_SHAPE_CONSTRUCT).len() == 4),
            ("two branches prepared", |e| {
                logged(e, PREPARE_OBJECT).len() == 6
            }),
            ("branches packed twice", |e| {
                logged(e, SET_ADDITIONAL_DATA).len() == 8
            }),
            ("branches of an instance", |e| {
                !logged(e, TRI_STRIPS_CONSTRUCT).is_empty() && logged(e, PREPARE_OBJECT).is_empty()
            }),
            ("branches precached", |e| {
                !logged(e, PRECACHE_GEOMETRY).is_empty()
                    && logged(e, TRI_SHAPE_CONSTRUCT).is_empty()
            }),
            ("a missing alpha property", |e| {
                logged(e, 0x0049_ed90).contains(&0)
            }),
        ],
    );
}

/// The trunk's radius, a product halved, is too small for a normal float: the exe rounds the product
/// first in the main thread's precision.
#[test]
fn art_create_rounding() {
    const ROUNDING: &[Input] = &[
        Input::Of(&[1]),
        Input::Of(&[2]),
        Input::Of(&[2]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[1]),
        Input::Of(&[0x4282_0001, 0x7149_f2ca]),
        Input::F32Swept(0x1f08_13e2),
        Input::F32Swept(0x2061_c35d),
    ];
    rounds_by_thread(0x0066_9fd0, ROUNDING, art_setup);
    Diff::new(entry!(
        0x0066_9fd0,
        tree_art::create_art(Ptr<_>, f32) -> Ptr
    ))
    .nodes()
    .locals(ART_LOCALS)
    .locals(LEAVES_LOCALS)
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(ROUNDING)
    .float_sweep(FLOAT_SWEEP)
    .setup(art_setup)
    .run()
    .assert_same();
}
