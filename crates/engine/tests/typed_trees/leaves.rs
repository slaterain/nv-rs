//! The collision of a tree's leaves.

use super::node::*;
use super::*;
use engine_core::typed::diff::{Case, MAIN_THREAD, OTHER_THREADS};
use engine_typed::scene::tree_collision;

pub(super) const ROUNDING_BY_THREAD: [u16; 2] = [MAIN_THREAD, OTHER_THREADS];

const MULTI_SPHERE_INIT: u32 = 0x00cb_7b80;
const TRANSFORM_INIT: u32 = 0x00c8_c5b0;
const CAPSULE_INIT: u32 = 0x00ca_b820;
const PHANTOM_CONSTRUCT: u32 = 0x0056_e2d0;
const SPHERE_SHAPE_CONSTRUCT: u32 = 0x0056_e950;
const BOX_SHAPE_CONSTRUCT: u32 = 0x0056_e610;
const SET_WORLD_OBJECT: u32 = 0x00c6_b980;
const WARN: u32 = 0x005b_5e40;

const DEFAULT_CONVEX_RADIUS: u32 = 0x010c_72bc;
const HAVOK_SCALE: u32 = 0x011c_582c;
const TREE_TOPS: u32 = 0x011d_5e84;
const TREE_SIZE_CONVERSION: u32 = 0x011d_5d30;

/// What the comparisons of the small functions have in common, by what the function does.
trait Wrappers {
    /// It answers an address or a size.
    fn answers(self) -> Diff;
    /// It constructs or destroys a wrapper, and these callees leave a vtable of theirs.
    fn of_a_wrapper(self, callees: &'static [(u32, usize)]) -> Diff;
    /// It constructs a shape: the base's constructor, the class's `Init`, which changes the count of the
    /// class's shapes too, and that count.
    fn constructs_a_shape(self, addresses: [u32; 3]) -> Diff;
    /// It constructs an info: only the capsule's takes the default convex radius.
    fn constructs_an_info(self) -> Diff;
}

impl Wrappers for Diff {
    fn answers(self) -> Diff {
        self.nodes().setup(|_, _| vec![0x1234_5678])
    }

    fn of_a_wrapper(self, callees: &'static [(u32, usize)]) -> Diff {
        self.nodes()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 0x100, 0x1234_5678])])
            .setup(move |e, case| {
                node_world(e);
                for &(callee, words) in callees {
                    stand_in(e, callee, words, |e, a| {
                        e.mem.set_u32(a[0], 0x5555_5555);
                        (a[0] + 4).into_ret()
                    });
                }
                vec![dirty(e, 0x20), case.word(0)]
            })
    }

    fn constructs_a_shape(self, [base, init, count]: [u32; 3]) -> Diff {
        self.nodes()
            .inputs(&[Input::Of(&[0, 7, 0x7fff_ffff, 0xffff_ffef, u32::MAX])])
            .setup(move |e, case| {
                node_world(e);
                stand_in(e, base, 1, |e, a| {
                    e.mem.set_u32(a[0], 0x5555_5555);
                    (a[0] + 4).into_ret()
                });
                e.mem.set_u32(count, case.word(0));
                stand_in(e, init, 2, move |e, _| {
                    let shapes = e.mem.u32(count).wrapping_add(0x10);
                    e.mem.set_u32(count, shapes);
                    Ret::default()
                });
                vec![dirty(e, 0x20), 0x1234_5678]
            })
    }

    fn constructs_an_info(self) -> Diff {
        self.nodes().inputs(&[Input::F32]).setup(|e, case| {
            node_world(e);
            e.mem.set_u32(DEFAULT_CONVEX_RADIUS, case.f32(0).to_bits());
            vec![dirty(e, 0x60)]
        })
    }
}

#[test]
fn leaves_class_constants() {
    Diff::new(entry!(0x0062_2430, tree_collision::transform_info_size(Ptr) -> u32))
        .answers()
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d400, tree_collision::p_collision_object_rtti(Ptr) -> u32))
        .answers()
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d430, tree_collision::sp_collision_object_rtti(Ptr) -> u32))
        .answers()
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d510, tree_collision::multi_sphere_rtti(Ptr) -> u32))
        .answers()
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d610, tree_collision::transform_shape_rtti(Ptr) -> u32))
        .answers()
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d720, tree_collision::capsule_rtti(Ptr) -> u32))
        .answers()
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d730, tree_collision::capsule_info_size(Ptr) -> u32))
        .answers()
        .run()
        .assert_same();
}

#[test]
fn leaves_collision_objects() {
    const CONSTRUCT_FOR: &[(u32, usize)] = &[(0x00c6_b950, 2)];
    const DESTRUCT: &[(u32, usize)] = &[(0x00c6_c290, 1)];
    Diff::new(entry!(0x0066_b640, tree_collision::construct_collision_object(Ptr) -> Ptr))
        .of_a_wrapper(&[(0x00c6_b910, 1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d3a0, tree_collision::construct_sp_collision_object(Ptr, u32) -> Ptr))
        .of_a_wrapper(CONSTRUCT_FOR)
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d3d0, tree_collision::construct_p_collision_object(Ptr, u32) -> Ptr))
        .of_a_wrapper(CONSTRUCT_FOR)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_d410,
        tree_collision::destruct_p_collision_object(Ptr)
    ))
    .of_a_wrapper(DESTRUCT)
    .run()
    .assert_same();
    Diff::new(entry!(0x0066_d440, tree_collision::delete_sp_collision_object(Ptr, u32) -> Ptr))
        .of_a_wrapper(DESTRUCT)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_d470,
        tree_collision::destruct_sp_collision_object(Ptr)
    ))
    .of_a_wrapper(DESTRUCT)
    .run()
    .assert_same();
}

#[test]
fn leaves_delete_shapes() {
    Diff::new(entry!(0x0066_d520, tree_collision::delete_multi_sphere(Ptr, u32) -> Ptr))
        .of_a_wrapper(&[(0x00cb_78b0, 1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d620, tree_collision::delete_transform_shape(Ptr, u32) -> Ptr))
        .of_a_wrapper(&[(0x00c8_bed0, 1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d740, tree_collision::delete_capsule(Ptr, u32) -> Ptr))
        .of_a_wrapper(&[(0x00ca_acf0, 1)])
        .run()
        .assert_same();
}

#[test]
fn leaves_construct_shapes() {
    Diff::new(entry!(0x0066_d490, tree_collision::construct_multi_sphere(Ptr, u32) -> Ptr))
        .constructs_a_shape([0x0056_e6c0, MULTI_SPHERE_INIT, 0x0126_83dc])
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d590, tree_collision::construct_transform_shape(Ptr, u32) -> Ptr))
        .constructs_a_shape([0x0056_e6f0, TRANSFORM_INIT, 0x0126_81b0])
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d6a0, tree_collision::construct_capsule(Ptr, u32) -> Ptr))
        .constructs_a_shape([0x0056_e690, CAPSULE_INIT, 0x0126_8324])
        .run()
        .assert_same();
}

#[test]
fn leaves_construct_infos() {
    Diff::new(entry!(0x0066_d550, tree_collision::construct_transform_info(Ptr) -> Ptr))
        .constructs_an_info()
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d650, tree_collision::construct_capsule_info(Ptr) -> Ptr))
        .constructs_an_info()
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_d770, tree_collision::construct_spheres_info(Ptr) -> Ptr))
        .constructs_an_info()
        .run()
        .assert_same();
}

/// The array's allocator: `blockAlloc` (+0xc) and `blockRealloc` (+0x14) grant more than is asked for,
/// and the release (+0x10) logs its words.
fn array_world(e: &mut Engine) {
    let vtable = e.mem.alloc(0x18);
    slot(e, (vtable, 0xc), 1, |e, a| {
        let bytes = e.mem.u32(a[1]);
        log(e, 0xc, bytes);
        e.mem.set_u32(a[1], bytes + 0x10);
        dirty(e, bytes + 0x10).into_ret()
    });
    slot(e, (vtable, 0x10), 3, |_, _| Ret::default());
    slot(e, (vtable, 0x14), 3, |e, a| {
        let bytes = e.mem.u32(a[3]);
        log(e, 0x14, bytes);
        e.mem.set_u32(a[3], bytes + 0x10);
        let block = dirty(e, bytes + 0x10);
        for at in (0..a[2]).step_by(4) {
            let word = e.mem.u32(a[1] + at);
            e.mem.set_u32(block + at, word);
        }
        block.into_ret()
    });
    let allocator = dirty(e, 8);
    e.mem.set_u32(allocator, vtable);
    stand_in(e, 0x004a_4840, 0, move |e, a| {
        let byte = u32::from(e.mem.u8(a[0]));
        log(e, 0x004a_4840, byte);
        allocator.into_ret()
    });
}

/// How many vectors the array holds, its room beyond them, and whether it owns its block.
const ARRAY: &[Input] = &[Input::Of(&[2, 0, 1]), Input::Of(&[0, 1, 3]), Input::Flag];

/// An `hkArray` of vectors `offset` bytes into a block.
fn array_setup(e: &mut Engine, case: &Case, offset: u32) -> u32 {
    node_world(e);
    array_world(e);
    let (size, room) = (case.word(0), case.word(1));
    let vectors = dirty(e, 0x100);
    for i in 0..4 * size {
        e.mem.set_u32(vectors + 4 * i, 0x4000_0000 + i);
    }
    let array = dirty(e, 0x20) + offset;
    e.mem.set_u32(array, vectors);
    e.mem.set_u32(array + 4, size);
    let not_owned = if case.word(2) == 0 { 0x8000_0000 } else { 0 };
    e.mem.set_u32(array + 8, (size + room) | not_owned);
    array - offset
}

#[test]
fn leaves_push_vector() {
    Diff::new(entry!(0x0066_d9b0, tree_collision::push_vector(Ptr, u32) -> Ptr))
        .nodes()
        .inputs(ARRAY)
        .setup(|e, case| {
            let array = array_setup(e, case, 0);
            let value = dirty(e, 0x10);
            for i in 0..4 {
                e.mem.set_u32(value + 4 * i, 0x7fa0_0000 + i);
            }
            vec![array, value]
        })
        .run()
        .assert_same();
}

#[test]
fn leaves_destruct_vectors() {
    Diff::new(entry!(0x0066_da50, tree_collision::destruct_vectors(Ptr)))
        .nodes()
        .inputs(ARRAY)
        .setup(|e, case| vec![array_setup(e, case, 0)])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_d7a0,
        tree_collision::destruct_spheres_info(Ptr)
    ))
    .nodes()
    .inputs(ARRAY)
    .setup(|e, case| vec![array_setup(e, case, 4)])
    .run()
    .assert_same();
}

const SPHERE: u32 = 0;
const CAPSULE: u32 = 1;
const BOX: u32 = 2;
/// The kinds of the SpeedTree's collision objects, by the case's word.
const KINDS: &[&[u32]] = &[
    &[SPHERE],
    &[CAPSULE],
    &[BOX],
    &[3],
    &[],
    &[SPHERE, SPHERE, SPHERE],
    &[SPHERE, BOX, 0x100, SPHERE],
    &[CAPSULE, BOX],
];
/// The word of a SpeedTree without collision objects.
const NO_OBJECTS: u32 = 8;

/// The setting, the collision objects, and which allocation fails; then Havok's scale, the setting's
/// scale, the tree's scale, and a collision object's position and size.
const LEAVES: &[Input] = &[
    Input::Of(&[1, 0, 2]),
    Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, NO_OBJECTS]),
    Input::Of(&[0, 1, 2, 3, 4]),
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
];

/// The tree's collision objects, each with the case's floats in another order.
pub(super) fn collision_objects(e: &mut Engine, tree: u32, kinds: &[u32], floats: &[u32]) {
    let shapes = dirty(e, 0x1c * kinds.len() as u32 + 4);
    for (i, (at, &kind)) in (shapes..).step_by(0x1c).zip(kinds).enumerate() {
        e.mem.set_u32(at, kind);
        for j in 0..6 {
            e.mem
                .set_u32(at + 4 + 4 * j as u32, floats[(i + j) % floats.len()]);
        }
    }
    let objects = dirty(e, 0x18);
    e.mem.set_u32(objects + 0xc, shapes);
    e.mem
        .set_u32(objects + 0x10, shapes + 0x1c * kinds.len() as u32);
    e.mem.set_u32(tree + 0x58, objects);
}

pub(super) fn log_words(e: &mut Engine, tag: u32, at: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(at + 4 * i);
        log(e, tag, word);
    }
}

/// What `MakeHavokLeaves` calls. The wrappers get a Havok object each, and the stand-ins log what
/// their infos hold.
pub(super) fn leaves_world(e: &mut Engine) {
    array_world(e);
    logging(
        e,
        &[
            (0x0056_e6c0, 1),
            (0x0056_e6f0, 1),
            (0x0056_e690, 1),
            (0x0056_ea90, 0),
            (SET_WORLD_OBJECT, 2),
            (WARN, 1),
        ],
    );
    // The phantom's info is not all zeros: without a shape it keeps the word it has.
    stand_in(e, 0x0056_e090, 0, |e, a| {
        e.mem.write(a[0], &[0x3c; 0x60]);
        a[0].into_ret()
    });
    stand_in(e, PHANTOM_CONSTRUCT, 1, |e, a| {
        log_words(e, PHANTOM_CONSTRUCT, a[1], 2);
        (a[0] + 4).into_ret()
    });
    stand_in(e, 0x00c6_b950, 2, |_, a| (a[0] + 4).into_ret());
    stand_in(e, SPHERE_SHAPE_CONSTRUCT, 3, |e, a| {
        e.mem.set_u32(a[0] + 0xc, a[0] + 0x1001);
        (a[0] + 4).into_ret()
    });
    stand_in(e, BOX_SHAPE_CONSTRUCT, 1, |e, a| {
        log_words(e, BOX_SHAPE_CONSTRUCT, a[1], 4);
        e.mem.set_u32(a[0] + 0xc, a[0] + 0x1002);
        (a[0] + 4).into_ret()
    });
    stand_in(e, MULTI_SPHERE_INIT, 1, |e, a| {
        let [vectors, size] = [4, 8].map(|at| e.mem.u32(a[1] + at));
        log(e, MULTI_SPHERE_INIT, size);
        log_words(e, MULTI_SPHERE_INIT, vectors, 4 * size);
        e.mem.set_u32(a[0] + 8, a[0] + 0x1003);
        Ret::default()
    });
    stand_in(e, TRANSFORM_INIT, 1, |e, a| {
        log_words(e, TRANSFORM_INIT, a[1], 2);
        log_words(e, TRANSFORM_INIT, a[1] + 0x10, 0x10);
        e.mem.set_u32(a[0] + 8, a[0] + 0x1004);
        Ret::default()
    });
    stand_in(e, CAPSULE_INIT, 1, |e, a| {
        log_words(e, CAPSULE_INIT, a[1], 2);
        log_words(e, CAPSULE_INIT, a[1] + 0x10, 8);
        e.mem.set_u32(a[0] + 8, a[0] + 0x1005);
        Ret::default()
    });
}

fn leaves_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    node_world(e);
    leaves_world(e);
    fail_allocation(e, case.word(2));
    e.mem.set_u8(TREE_TOPS + 4, case.word(0) as u8);
    e.mem.set_f32(DEFAULT_CONVEX_RADIUS, 0.05);
    let floats: Vec<u32> = (3..12).map(|i| case.f32(i).to_bits()).collect();
    e.mem.set_u32(HAVOK_SCALE, floats[0]);
    e.mem.set_u32(TREE_SIZE_CONVERSION + 4, floats[1]);
    let model = model(e, 2, [1, 1], 0);
    let tree = e.mem.u32(model + 0xc);
    if case.word(1) == NO_OBJECTS {
        e.mem.set_u32(tree + 0x58, 0);
    } else {
        collision_objects(e, tree, KINDS[case.word(1) as usize], &floats[3..]);
    }
    let node = node(e, model);
    slot(e, (NODE_VTABLE, 0x108), 1, |_, _| 0x1234_5670.into_ret());
    vec![node, tree, floats[2]]
}

/// The words of calls that point into the frame of `MakeHavokLeaves`, with how much the callee finds
/// there: nothing in what it fills, and no padding. The stand-ins log what the infos hold.
pub(super) const LEAVES_LOCALS: &[(u32, usize, u32)] = &[
    // The phantom's info and the filter word.
    (0x0056_e090, 0, 0),
    (0x0056_ea90, 0, 0x60),
    (PHANTOM_CONSTRUCT, 1, 0x60),
    (0x0062_2290, 0, 0),
    (0x0055_9450, 0, 4),
    // A collision object.
    (0x00b0_a2a0, 2, 0),
    (0x00b0_a2a0, 3, 0),
    (0x00b0_a2a0, 4, 0),
    (0x00ec_44d0, 0, 0),
    // The shapes' infos.
    (0x0066_d550, 0, 0),
    (0x0066_d650, 0, 0),
    (0x0066_d770, 0, 0),
    (0x004b_5020, 0, 0),
    (0x0056_e8d0, 0, 0),
    (0x0056_e900, 0, 0),
    (0x0068_15c0, 0, 0),
    (0x0056_e270, 0, 0),
    (0x0056_e120, 0, 0x40),
    (0x0066_d590, 1, 8),
    (TRANSFORM_INIT, 1, 8),
    (0x0066_d6a0, 1, 8),
    (CAPSULE_INIT, 1, 8),
    (0x0066_d490, 1, 0x10),
    (MULTI_SPHERE_INIT, 1, 0x10),
    // Vectors.
    (0x004b_4fa0, 0, 0),
    (0x004b_4fc0, 0, 0),
    (0x004b_4ff0, 0, 0),
    (0x0055_32a0, 0, 0),
    (0x004b_4db0, 0, 0x10),
    (0x004b_4db0, 1, 0x10),
    (0x0045_8700, 0, 0x10),
    (0x004a_3c90, 1, 0x10),
    (BOX_SHAPE_CONSTRUCT, 1, 0x10),
    // The spheres.
    (0x0062_99a0, 0, 0),
    (0x0062_9a80, 0, 0), // the embedded array header is output only
    (0x0066_d9b0, 0, 0xc),
    (0x0066_d9b0, 1, 0x10),
    (0x004a_4840, 1, 0xc),
    (0x0066_d9e0, 0, 0xc),
    (0x0066_d9e0, 2, 0x10),
    (0x0062_a100, 0, 0xc),
    (0x00c9_0940, 1, 0xc),
    (0x0066_db30, 2, 0x10),
    (0x004a_3f10, 1, 0x10),
    (0x0066_d7a0, 0, 0x10),
    (0x0066_da50, 0, 0xc),
    (0x0066_dab0, 0, 0xc),
    (0x0066_dae0, 0, 0xc),
    (0x0062_a120, 0, 0xc),
    (0x0048_3710, 0, 0xc),
];

#[test]
fn leaves_make_havok_leaves() {
    Diff::new(entry!(
        0x0066_cb40,
        tree_collision::make_havok_leaves(Ptr<_>, Ptr<_>, f32)
    ))
    .nodes()
    .locals(LEAVES_LOCALS)
    .inputs(LEAVES)
    .float_sweep(FLOAT_SWEEP)
    .setup(leaves_setup)
    .run()
    .assert_same();
}

#[test]
fn leaves_make_havok_leaves_reaches_every_branch() {
    reaches(
        0x0066_cb40,
        LEAVES,
        leaves_setup,
        |_| false,
        &[
            ("no leaves", |e| logged(e, SET_WORLD_OBJECT).is_empty()),
            ("a sphere", |e| {
                !logged(e, SPHERE_SHAPE_CONSTRUCT).is_empty()
                    && !logged(e, TRANSFORM_INIT).is_empty()
            }),
            ("a sphere that is not there", |e| {
                logged(e, TRANSFORM_INIT).get(2) == Some(&0)
            }),
            ("a transform shape that is not there", |e| {
                !logged(e, SPHERE_SHAPE_CONSTRUCT).is_empty()
                    && logged(e, TRANSFORM_INIT).is_empty()
            }),
            ("a box", |e| !logged(e, BOX_SHAPE_CONSTRUCT).is_empty()),
            ("a capsule", |e| !logged(e, CAPSULE_INIT).is_empty()),
            ("another kind", |e| {
                logged(e, PHANTOM_CONSTRUCT).get(2) == Some(&0x3c3c_3c3c)
            }),
            ("three spheres", |e| {
                logged(e, MULTI_SPHERE_INIT).get(1) == Some(&3)
            }),
            ("two spheres and two warnings", |e| {
                logged(e, MULTI_SPHERE_INIT).get(1) == Some(&2) && logged(e, WARN).len() == 2
            }),
            ("warnings only", |e| {
                logged(e, MULTI_SPHERE_INIT).get(1) == Some(&0) && logged(e, WARN).len() == 2
            }),
            ("no phantom", |e| {
                logged(e, SET_WORLD_OBJECT).get(1) == Some(&0)
            }),
            ("no collision object", |e| {
                logged(e, SET_WORLD_OBJECT).first() == Some(&0)
            }),
        ],
    );
}

/// The capsule's upper end is a sum less a radius with no store between: the sum loses the height in
/// the main thread's precision.
#[test]
fn leaves_make_havok_leaves_rounding() {
    const ONE: u32 = 0x3f80_0000;
    const ROUNDING: &[Input] = &[
        Input::Of(&[1]),
        Input::Of(&[CAPSULE]),
        Input::Of(&[0]),
        Input::F32Swept(ONE),
        Input::F32Swept(ONE),
        Input::F32Swept(ONE),
        Input::F32Swept(0x4000_0000),
        Input::F32Swept(0x4040_0000),
        Input::F32Swept(ONE),
        Input::F32Swept(ONE),
        Input::F32Swept(0x3300_0001),
        Input::F32Swept(0x4080_0000),
    ];
    rounds_by_thread(0x0066_cb40, ROUNDING, leaves_setup);
    Diff::new(entry!(
        0x0066_cb40,
        tree_collision::make_havok_leaves(Ptr<_>, Ptr<_>, f32)
    ))
    .nodes()
    .locals(LEAVES_LOCALS)
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(ROUNDING)
    .float_sweep(FLOAT_SWEEP)
    .setup(leaves_setup)
    .run()
    .assert_same();
}
