//! The geometry a `BSTreeModel` makes.

use super::speed_tree::*;
use super::*;
use engine_core::typed::diff::{Case, Value};
use engine_typed::scene::tree_geometry;

const STRIPS_DATA_CONSTRUCT: u32 = 0x00a7_5dc0;
const SHAPE_DATA_CONSTRUCT: u32 = 0x00a7_b630;
const WIND_VERTICES_CONSTRUCT: u32 = 0x00bb_33c0;
const BRANCH_PROPERTY_CONSTRUCT: u32 = 0x00bb_3070;
const LEAF_PROPERTY_CONSTRUCT: u32 = 0x00bb_3ba0;
const LEAF_DATA_CONSTRUCT: u32 = 0x00bb_3950;
const DEFAULT_NORMAL: u32 = 0x011a_9484;

/// The addresses called for a case of the function at `at`, in order, and the engine afterwards.
pub fn calls(
    at: u32,
    setup: impl Fn(&mut Engine, &Case) -> Vec<u32>,
    case: &[u32],
) -> (Vec<u32>, Engine) {
    let mut e = Engine::new();
    let case = Case(case.iter().copied().map(Value::Word).collect());
    let words = setup(&mut e, &case);
    e.call_log = Some(Vec::new());
    e.call(at, &words);
    let log = e.call_log.take().unwrap();
    (log.iter().map(|call| call.0).collect(), e)
}

pub fn count(calls: &[u32], at: u32) -> usize {
    calls.iter().filter(|call| **call == at).count()
}

#[test]
fn geometry_set_wind_vertices() {
    Diff::new(entry!(
        0x0066_84d0,
        tree_geometry::set_wind_vertices(Ptr<_>, u32, u16)
    ))
    .trees()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        world(e);
        vec![dirty(e, 0x14), case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_set_rustle_scale() {
    Diff::new(entry!(
        0x0066_94c0,
        tree_geometry::set_rustle_scale(Ptr, f32)
    ))
    .trees()
    .inputs(&[Input::F32])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        world(e);
        vec![dirty(e, 0x20), case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_shader_declaration() {
    Diff::new(entry!(0x0066_98d0, tree_geometry::shader_declaration(Ptr) -> u32))
        .trees()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let shader = dirty(e, 0x80);
            e.mem.set_u32(shader + 0x6c, case.word(0));
            vec![shader]
        })
        .run()
        .assert_same();
}

/// Two counted pointers behind their count: the arrays a model is made anew with.
fn old_array(e: &mut Engine) -> u32 {
    let block = dirty(e, 12);
    let [last, shared] = [1, 4].map(|references| counted(e, references));
    words(e, block, &[2, last, shared]);
    block + 4
}

const COMPLETE: u32 = 0;
const NO_TREE: u32 = 1;
const INSTANCE: u32 = 2;
const NO_LEVELS: u32 = 3;
const NO_OLD_ARRAYS: u32 = 4;
const NO_TANGENTS: u32 = 5;
const NO_BINORMALS: u32 = 6;
const NO_COORDINATES: u32 = 7;
const NO_NORMALS: u32 = 8;
const NO_TEXTURE_COORDINATES: u32 = 9;
const NO_COLOURS: u32 = 10;
const NO_WEIGHTS: u32 = 11;
const NO_MATRICES: u32 = 12;
/// Coordinates, but not enough for a vertex.
const NO_VERTEX: u32 = 13;
const LEVEL_WITHOUT_LENGTHS: u32 = 14;
const LEVEL_WITHOUT_STRIPS: u32 = 15;
/// The vertices go away before the levels are made.
const VERTICES_LOST: u32 = 16;
const NO_WIND_OBJECT: u32 = 17;
const NO_DATA: u32 = 18;
const NO_PROPERTY: u32 = 19;
const BRANCH_CASES: &[u32] = &[
    COMPLETE,
    NO_TREE,
    INSTANCE,
    NO_LEVELS,
    NO_OLD_ARRAYS,
    NO_TANGENTS,
    NO_BINORMALS,
    NO_COORDINATES,
    NO_NORMALS,
    NO_TEXTURE_COORDINATES,
    NO_COLOURS,
    NO_WEIGHTS,
    NO_MATRICES,
    NO_VERTEX,
    LEVEL_WITHOUT_LENGTHS,
    LEVEL_WITHOUT_STRIPS,
    VERTICES_LOST,
    NO_WIND_OBJECT,
    NO_DATA,
    NO_PROPERTY,
];

/// The callees of the geometry that construct objects.
pub fn constructors(e: &mut Engine) {
    // The block's eleven words: the arrays in it are compared as memory.
    constructor(e, STRIPS_DATA_CONSTRUCT, 12, 0x50);
    constructor(e, SHAPE_DATA_CONSTRUCT, 10, 0x58);
    constructor(e, WIND_VERTICES_CONSTRUCT, 1, 0x10);
    constructor(e, BRANCH_PROPERTY_CONSTRUCT, 2, 0x108);
    constructor(e, LEAF_PROPERTY_CONSTRUCT, 4, 0x90);
    constructor(e, LEAF_DATA_CONSTRUCT, 1, 0x20);
}

fn branch_setup(e: &mut Engine, case: u32) -> (u32, u32) {
    tree_world(e);
    constructors(e);
    let levels = if case == NO_LEVELS { 0 } else { 3 };
    let tree = speed_tree(e, levels, 3, &[b"Leaf.tga"]);
    let model = model(e, tree);
    if case != NO_OLD_ARRAYS {
        for at in [MODEL_BRANCH_DATA, MODEL_BRANCH_PROPERTIES] {
            let old = old_array(e);
            e.mem.set_u32(model + at, old);
        }
    }
    let geometry = e.mem.u32(tree + TREE_BRANCHES);
    let row = |e: &Engine, table: u32, level: u32| e.mem.u32(geometry + table + 0xc) + 0x18 * level;
    match case {
        NO_TREE => e.mem.set_u32(model + MODEL_TREE, 0),
        INSTANCE => e.mem.set_u32(model + 8, 2),
        NO_TANGENTS => empty(e, geometry + 0xe8),
        NO_BINORMALS => empty(e, geometry + 0xd0),
        NO_COORDINATES => empty(e, geometry + 0x88),
        NO_NORMALS => empty(e, geometry + 0xb8),
        NO_TEXTURE_COORDINATES => empty(e, geometry + 0x100),
        NO_COLOURS => empty(e, geometry + 0x70),
        NO_WEIGHTS => empty(e, geometry + 0x160),
        NO_MATRICES => empty(e, geometry + 0x178),
        NO_VERTEX => {
            let first = e.mem.u32(geometry + 0x94);
            e.mem.set_u32(geometry + 0x98, first + 8);
        }
        LEVEL_WITHOUT_LENGTHS => empty(e, row(e, 0x40, 1)),
        LEVEL_WITHOUT_STRIPS => empty(e, row(e, 0x58, 1)),
        VERTICES_LOST => stand_in(e, ALLOCATE, 2, move |e, a| {
            let first = e.mem.u32(geometry + 0x94);
            e.mem.set_u32(geometry + 0x98, first + 8);
            dirty(e, a[1]).into_ret()
        }),
        NO_WIND_OBJECT => fail_allocation(e, 0x10),
        NO_DATA => fail_allocation(e, 0x50),
        NO_PROPERTY => fail_allocation(e, 0x108),
        _ => {}
    }
    (model, geometry)
}

#[test]
fn geometry_create_branches() {
    Diff::new(entry!(0x0066_7470, tree_geometry::create_branches(Ptr<_>)))
        .trees()
        .inputs(&[Input::Of(BRANCH_CASES)])
        .setup(|e, case| vec![branch_setup(e, case.word(0)).0])
        .run()
        .assert_same();
}

#[test]
fn geometry_create_branches_reaches_its_branches() {
    let made = |case: u32| {
        let (calls, _) = calls(
            0x0066_7470,
            |e, case| vec![branch_setup(e, case.word(0)).0],
            &[case],
        );
        [
            count(&calls, 0x0066_7120),
            count(&calls, 0x00b0_ab20),
            count(&calls, STRIPS_DATA_CONSTRUCT),
            count(&calls, BRANCH_PROPERTY_CONSTRUCT),
            count(&calls, 0x00ec_75b1),
            count(&calls, 0x00b0_8750),
        ]
    };
    let vertices = VERTICES as usize * 3;
    for (case, expected) in [
        (COMPLETE, [2, 4, 3, 3, vertices, 1]),
        (NO_TREE, [0; 6]),
        (INSTANCE, [0; 6]),
        (NO_LEVELS, [2, 0, 0, 0, 0, 0]),
        (NO_OLD_ARRAYS, [0, 4, 3, 3, vertices, 1]),
        (NO_TANGENTS, [2, 4, 3, 3, 0, 1]),
        (NO_BINORMALS, [2, 4, 3, 3, 0, 1]),
        (NO_COORDINATES, [2, 1, 0, 0, 0, 0]),
        (NO_NORMALS, [2, 1, 0, 0, 0, 0]),
        (NO_TEXTURE_COORDINATES, [2, 1, 0, 0, 0, 0]),
        (NO_COLOURS, [2, 1, 0, 0, 0, 0]),
        (NO_WEIGHTS, [2, 1, 0, 0, 0, 0]),
        (NO_MATRICES, [2, 1, 0, 0, 0, 0]),
        (NO_VERTEX, [2, 1, 0, 0, 0, 0]),
        (LEVEL_WITHOUT_LENGTHS, [2, 4, 2, 2, vertices, 1]),
        (LEVEL_WITHOUT_STRIPS, [2, 4, 2, 2, vertices, 1]),
        (VERTICES_LOST, [2, 4, 0, 0, vertices, 1]),
        (NO_WIND_OBJECT, [2, 4, 3, 3, vertices, 1]),
        (NO_DATA, [2, 4, 0, 3, vertices, 1]),
        (NO_PROPERTY, [2, 4, 3, 0, vertices, 1]),
    ] {
        assert_eq!(made(case), expected, "case {case}");
    }
}

/// The floats of vertex 5, which two levels use: the position, the normal, the binormal, the tangent,
/// the texture coordinate and the wind weight.
#[test]
fn geometry_create_branches_floats() {
    Diff::new(entry!(0x0066_7470, tree_geometry::create_branches(Ptr<_>)))
        .trees()
        .inputs(&[
            Input::Of(&[COMPLETE, NO_TANGENTS]),
            Input::F32,
            Input::F32,
            Input::F32,
            Input::F32,
            Input::F32,
            Input::F32,
            Input::F32,
            Input::F32,
        ])
        .max_cases(1)
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            let (model, geometry) = branch_setup(e, case.word(0));
            for (i, (at, per_vertex, part)) in [
                (0x88, 3, 1),
                (0xb8, 3, 0),
                (0xb8, 3, 1),
                (0xb8, 3, 2),
                (0xd0, 3, 2),
                (0xe8, 3, 0),
                (0x100, 2, 1),
                (0x160, 1, 0),
            ]
            .into_iter()
            .enumerate()
            {
                let first = e.mem.u32(geometry + at + 0xc);
                let value = case.f32(i + 1).to_bits();
                e.mem.set_u32(first + 4 * (5 * per_vertex + part), value);
            }
            vec![model]
        })
        .run()
        .assert_same();
}

/// A NaN in any of a normal's three floats replaces the whole normal, and only with tangents.
#[test]
fn geometry_nan_normals_become_the_default() {
    let normal = |axis: u32, tangents: bool| {
        let setup = |e: &mut Engine, _: &Case| {
            let (model, geometry) = branch_setup(e, if tangents { COMPLETE } else { NO_TANGENTS });
            let first = e.mem.u32(geometry + 0xc4);
            e.mem.set_u32(first + 4 * (15 + axis), 0x7f80_0001);
            vec![model, first + 60]
        };
        let (_, e) = calls(0x0066_7470, setup, &[]);
        let mut again = Engine::new();
        let first = setup(&mut again, &Case(vec![]))[1];
        let read = |e: &Engine| [0, 4, 8].map(|at| e.mem.u32(first + at));
        (
            read(&e),
            read(&again),
            [0, 4, 8].map(|at| e.mem.u32(DEFAULT_NORMAL + at)),
        )
    };
    for axis in 0..3 {
        let (after, before, default) = normal(axis, true);
        assert_eq!(after, default, "axis {axis}");
        assert_ne!(after, before, "axis {axis}");
        let (after, before, _) = normal(axis, false);
        assert_eq!(after, before, "axis {axis} without tangents");
    }
}

const ONE_MAP: u32 = 5;
const SAME_MAPS: u32 = 6;
const FIRST_PAIR_DIFFERS: u32 = 7;
const LAST_PAIR_DIFFERS: u32 = 8;
const NO_MAPS: u32 = 9;
/// 0x10000 leaf textures, of which the exe counts none, and one more, of which it counts one.
const LOW_HALF_ZERO: u32 = 10;
const LOW_HALF_ONE: u32 = 11;
const NO_FACTORS: u32 = 12;
const NO_WIND: u32 = 13;
const NO_FORM: u32 = 14;
const NO_LEAF_WIND_OBJECT: u32 = 15;
const NO_LEAF_DATA: u32 = 16;
const NO_LEAF_PROPERTY: u32 = 17;
const NO_SHADER_DATA: u32 = 18;
/// The model's SpeedTree goes away when the leaf shader data gets its curve scalar.
const TREE_LOST: u32 = 19;
const LEAF_CASES: &[u32] = &[
    COMPLETE,
    NO_TREE,
    INSTANCE,
    NO_LEVELS,
    NO_OLD_ARRAYS,
    ONE_MAP,
    SAME_MAPS,
    FIRST_PAIR_DIFFERS,
    LAST_PAIR_DIFFERS,
    NO_MAPS,
    LOW_HALF_ZERO,
    LOW_HALF_ONE,
    NO_FACTORS,
    NO_WIND,
    NO_FORM,
    NO_LEAF_WIND_OBJECT,
    NO_LEAF_DATA,
    NO_LEAF_PROPERTY,
    NO_SHADER_DATA,
    TREE_LOST,
];

fn leaf_setup(e: &mut Engine, case: u32) -> (u32, u32, u32) {
    tree_world(e);
    constructors(e);
    let levels = if matches!(case, NO_LEVELS | NO_FACTORS) {
        0
    } else {
        3
    };
    let maps: &[&[u8]] = match case {
        NO_MAPS => &[],
        ONE_MAP | LOW_HALF_ZERO | LOW_HALF_ONE => &[b"Leaf.tga"],
        FIRST_PAIR_DIFFERS => &[b"LeafA.tga", b"LeafB.tga", b"LeafB.tga"],
        LAST_PAIR_DIFFERS => &[b"LeafA.tga", b"LeafB.tga"],
        _ => &[b"Leaf.tga", b"Leaf.tga", b"Leaf.tga"],
    };
    let tree = speed_tree(e, 3, levels, maps);
    let model = model(e, tree);
    if case != NO_OLD_ARRAYS {
        for at in [MODEL_LEAF_DATA, MODEL_LEAF_PROPERTIES] {
            let old = old_array(e);
            e.mem.set_u32(model + at, old);
        }
    }
    for at in [MODEL_FROND_TEXTURE, MODEL_LEAF_SHADER_DATA] {
        let held = counted(e, 2);
        e.mem.set_u32(model + at, held);
    }
    let form = if case == NO_FORM {
        0
    } else {
        form(e, FORM_VALUES, b"Leaf.dds", b"Tree.spt")
    };
    match case {
        NO_TREE => e.mem.set_u32(model + MODEL_TREE, 0),
        INSTANCE => e.mem.set_u32(model + 8, 2),
        LOW_HALF_ZERO | LOW_HALF_ONE => {
            let textures = e.mem.u32(tree) + 0xa4;
            let first = e.mem.u32(textures + 0xc);
            let entries = 0x1_0000 + u32::from(case == LOW_HALF_ONE);
            e.mem.set_u32(textures + 0x10, first + 0x54 * entries);
            // Back to one entry before the library reads the names.
            stand_in(e, ALLOCATE, 2, move |e, a| {
                if a[1] == 4 * entries {
                    e.mem.set_u32(textures + 0x10, first + 0x54);
                    dirty(e, 4).into_ret()
                } else {
                    dirty(e, a[1]).into_ret()
                }
            });
        }
        NO_FACTORS => stand_in(e, ALLOCATE, 2, |_, _| Ret::default()),
        NO_WIND => e.mem.set_u32(tree + TREE_WIND, 0),
        NO_LEAF_WIND_OBJECT => fail_allocation(e, 0x10),
        NO_LEAF_DATA => fail_allocation(e, 0x58),
        NO_LEAF_PROPERTY => fail_allocation(e, 0x90),
        NO_SHADER_DATA => fail_allocation(e, 0x20),
        TREE_LOST => {
            e.map(0, 0x1000);
            stand_in(e, 0x0063_f790, 2, move |e, _| {
                e.mem.set_u32(model + MODEL_TREE, 0);
                Ret::default()
            });
        }
        _ => {}
    }
    (model, form, e.mem.u32(tree + TREE_LEAVES))
}

#[test]
fn geometry_create_leaves() {
    Diff::new(entry!(
        0x0066_8500,
        tree_geometry::create_leaves(Ptr<_>, Ptr)
    ))
    .trees_crt_by_address()
    .inputs(&[Input::Of(LEAF_CASES)])
    .setup(|e, case| {
        let (model, form, _) = leaf_setup(e, case.word(0));
        asin_stand_in(e);
        vec![model, form]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn geometry_create_leaves_reaches_its_branches() {
    let made = |case: u32| {
        let setup = |e: &mut Engine, case: &Case| {
            let (model, form, _) = leaf_setup(e, case.word(0));
            vec![model, form]
        };
        let (calls, _) = calls(0x0066_8500, setup, &[case]);
        [
            count(&calls, 0x0066_7120),
            count(&calls, 0x0040_8b20),
            count(&calls, 0x0066_94c0),
            count(&calls, 0x0081_9a50),
            count(&calls, SHAPE_DATA_CONSTRUCT),
            count(&calls, LEAF_PROPERTY_CONSTRUCT),
            count(&calls, 0x0045_2dc0),
            count(&calls, 0x00b0_88b0),
        ]
    };
    let corners = 4 * LEAVES.iter().sum::<u32>() as usize;
    for (case, expected) in [
        (COMPLETE, [2, 3, 1, 1, 2, 2, corners, 1]),
        (NO_TREE, [0; 8]),
        (INSTANCE, [0; 8]),
        (NO_LEVELS, [2, 0, 0, 0, 0, 0, 0, 0]),
        (NO_OLD_ARRAYS, [0, 3, 1, 1, 2, 2, corners, 1]),
        (ONE_MAP, [2, 0, 1, 1, 2, 2, corners, 1]),
        (SAME_MAPS, [2, 3, 1, 1, 2, 2, corners, 1]),
        (FIRST_PAIR_DIFFERS, [2, 3, 1, 1, 2, 2, corners, 1]),
        (LAST_PAIR_DIFFERS, [2, 1, 1, 1, 2, 2, corners, 1]),
        (NO_MAPS, [2, 0, 0, 0, 0, 0, 0, 0]),
        (LOW_HALF_ZERO, [2, 0, 0, 0, 0, 0, 0, 0]),
        (LOW_HALF_ONE, [2, 0, 1, 1, 2, 2, corners, 1]),
        (NO_FACTORS, [0; 8]),
        (NO_WIND, [2, 3, 0, 0, 2, 2, corners, 1]),
        (NO_FORM, [2, 3, 1, 0, 2, 2, corners, 1]),
        (NO_LEAF_WIND_OBJECT, [2, 3, 1, 1, 2, 2, corners, 1]),
        (NO_LEAF_DATA, [2, 3, 1, 1, 0, 2, corners, 1]),
        (NO_LEAF_PROPERTY, [2, 3, 1, 1, 2, 0, corners, 1]),
        (NO_SHADER_DATA, [2, 3, 1, 1, 2, 2, corners, 1]),
        (TREE_LOST, [2, 3, 0, 0, 0, 0, 0, 1]),
    ] {
        assert_eq!(made(case), expected, "case {case}");
    }
}

/// The floats of the second leaf of level 0, the model's curve scalar, the wind engine's two scales,
/// the leaf size step and the form's speeds.
#[test]
fn geometry_create_leaves_floats() {
    Diff::new(entry!(
        0x0066_8500,
        tree_geometry::create_leaves(Ptr<_>, Ptr)
    ))
    .trees_crt_by_address()
    .inputs(&[
        Input::Of(&[COMPLETE, LAST_PAIR_DIFFERS]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F64,
        Input::F64,
        // The shade, as the colour's second byte.
        Input::Of(&[0, 1, 0x2b, 0x7f, 0xb3, 0xfd, 0xfe, 0xff]),
    ])
    .max_cases(1)
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        let (model, _, leaves) = leaf_setup(e, case.word(0));
        asin_stand_in(e);
        let record = e.mem.u32(leaves + 0x2c);
        let tree = e.mem.u32(model + MODEL_TREE);
        let array = |e: &Engine, at: u32| e.mem.u32(record + at);
        let map = e.mem.u32(array(e, 0x1c) + 4);
        let places = [
            array(e, 0x18) + 12 + 4,
            array(e, 0x28) + 12 + 8,
            array(e, 0x34) + 4,
            map + 0x10,
            map + 0x14,
            model + MODEL_CURVE,
            e.mem.u32(tree + TREE_WIND) + 0x3c,
            e.mem.u32(tree + TREE_WIND) + 0x40,
            tree + 0x24,
        ];
        for (i, at) in places.into_iter().enumerate() {
            e.mem.set_u32(at, case.f32(i + 1).to_bits());
        }
        let colour = array(e, 0x24) + 4;
        e.mem.set_u32(colour, 0xa5c3_0096 | case.word(12) << 8);
        let mut values = FORM_VALUES;
        values[5] = case.f64(10);
        values[6] = case.f64(11);
        vec![model, form(e, values, b"Leaf.dds", b"Tree.spt")]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

const SHADER_NONE: u32 = 3;
const NO_BILLBOARD_FORM: u32 = 4;
const NO_SHAPE: u32 = 5;
const NO_LIGHTING: u32 = 6;
const NO_ALPHA: u32 = 7;
/// The form makes no geometry data.
const NO_BILLBOARD_DATA: u32 = 8;
const BILLBOARD_CASES: &[u32] = &[
    COMPLETE,
    NO_TREE,
    INSTANCE,
    SHADER_NONE,
    NO_BILLBOARD_FORM,
    NO_SHAPE,
    NO_LIGHTING,
    NO_ALPHA,
    NO_BILLBOARD_DATA,
];

const SHAPE_CONSTRUCT: u32 = 0x00a7_4480;
const LIGHTING_CONSTRUCT: u32 = 0x00ba_8630;
const CREATE_BILLBOARD_DATA: u32 = 0x0051_c490;
const RENDERER: u32 = 0x0043_c4b0;
const PERFORM_PRECACHE: u32 = 0x00e7_4120;

/// The callees of the billboard. The shape's shader has the type `kind`.
pub fn billboard_callees(e: &mut Engine, case: u32, kind: u32) {
    let shader = if case == SHADER_NONE {
        0
    } else {
        let shader = dirty(e, 0x80);
        words(e, shader + 0x68, &[kind, 0x0dec_1a7e]);
        shader
    };
    stand_in(e, SHAPE_CONSTRUCT, 2, move |e, _| {
        let shape = object(e, 0xc4, 0);
        e.mem.set_u32(shape + 0xc0, shader);
        shape.into_ret()
    });
    constructor(e, LIGHTING_CONSTRUCT, 1, 0x104);
    stand_in(e, 0x0043_91c0, 1, |e, _| object(e, 0x1c, 0).into_ret());
    for setter in [0x0049_ed90, 0x0043_93c0, 0x0043_93e0, 0x0094_db80] {
        stand_in(e, setter, 2, |_, _| Ret::default());
    }
    if case == NO_ALPHA {
        stand_in(e, 0x0043_91c0, 1, |_, _| Ret::default());
    }
    if case != NO_BILLBOARD_DATA {
        stand_in(e, CREATE_BILLBOARD_DATA, 2, |e, a| {
            let data = object(e, 0x50, 1);
            e.mem.set_u32(a[2], data);
            Ret::default()
        });
    } else {
        e.map(0, 0x1000);
        stand_in(e, CREATE_BILLBOARD_DATA, 2, |_, _| Ret::default());
    }
    for (at, logged) in [
        (0x0043_9410, 2),
        (0x00b6_6ad0, 3),
        (0x0044_1130, 3),
        (0x00b5_7e30, 3),
        (PERFORM_PRECACHE, 1),
    ] {
        stand_in(e, at, logged, |_, _| Ret::default());
    }
    e.mem.set_u32(0x011f_9510, 0x7e37_0001);
    // Another renderer at every call.
    stand_in(e, RENDERER, 0, |e, _| object(e, 0x10, 1).into_ret());
}

fn billboard_setup(e: &mut Engine, case: u32, kind: u32) -> Vec<u32> {
    tree_world(e);
    let tree = speed_tree(e, 1, 1, &[b"Leaf.tga"]);
    let model = model(e, tree);
    billboard_callees(e, case, kind);
    for at in [MODEL_BILLBOARD, MODEL_BILLBOARD_TEXTURES] {
        let held = counted(e, 1);
        e.mem.set_u32(model + at, held);
    }
    match case {
        NO_TREE => e.mem.set_u32(model + MODEL_TREE, 0),
        INSTANCE => e.mem.set_u32(model + 8, 2),
        NO_SHAPE => {
            fail_allocation(e, 0xc4);
            e.mem.set_u32(0xc0, 0);
        }
        NO_LIGHTING => fail_allocation(e, 0x104),
        _ => {}
    }
    let form = if case == NO_BILLBOARD_FORM {
        0
    } else {
        form(e, FORM_VALUES, b"Leaf.dds", b"Tree.spt")
    };
    vec![model, form]
}

const SHADER_TYPES: &[u32] = &[1, 0, 2, 5, 6, u32::MAX, 0x8000_0001];

#[test]
fn geometry_create_billboard() {
    Diff::new(entry!(
        0x0066_9500,
        tree_geometry::create_billboard(Ptr<_>, Ptr)
    ))
    .trees_crt_by_address()
    .inputs(&[Input::Of(BILLBOARD_CASES), Input::Of(SHADER_TYPES)])
    .setup(|e, case| {
        let words = billboard_setup(e, case.word(0), case.word(1));
        asin_stand_in(e);
        words
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn geometry_create_billboard_reaches_its_branches() {
    let made = |case: u32, kind: u32| {
        let setup = |e: &mut Engine, case: &Case| billboard_setup(e, case.word(0), case.word(1));
        let (calls, _) = calls(0x0066_9500, setup, &[case, kind]);
        [
            count(&calls, 0x00b0_6c10),
            count(&calls, SHAPE_CONSTRUCT),
            count(&calls, LIGHTING_CONSTRUCT),
            count(&calls, 0x0043_9410),
            count(&calls, PERFORM_PRECACHE),
        ]
    };
    for (case, kind, expected) in [
        (COMPLETE, 1, [2, 1, 1, 2, 1]),
        (COMPLETE, 5, [2, 1, 1, 2, 1]),
        (COMPLETE, 0, [2, 1, 1, 2, 0]),
        (COMPLETE, 6, [2, 1, 1, 2, 0]),
        (COMPLETE, u32::MAX, [2, 1, 1, 2, 0]),
        (NO_TREE, 1, [0; 5]),
        (INSTANCE, 1, [0; 5]),
        (NO_BILLBOARD_FORM, 1, [0; 5]),
        (SHADER_NONE, 1, [2, 1, 1, 2, 0]),
        (NO_SHAPE, 1, [2, 0, 1, 2, 0]),
        (NO_LIGHTING, 1, [2, 1, 0, 2, 1]),
        (NO_ALPHA, 1, [2, 1, 1, 1, 1]),
        (NO_BILLBOARD_DATA, 1, [2, 1, 1, 2, 1]),
    ] {
        assert_eq!(made(case, kind), expected, "case {case}, type {kind:#x}");
    }
}

/// The billboard is made with SpeedTree's camera at the origin, looking along -y, and at level 0, and
/// the camera is put back.
#[test]
fn geometry_create_billboard_moves_the_camera() {
    let mut e = Engine::new();
    let words = billboard_setup(&mut e, COMPLETE, 1);
    let camera = |e: &Engine| {
        [0, 4, 8].map(|at| {
            (
                e.mem.f32(CAMERA_POSITION + at),
                e.mem.f32(CAMERA_DIRECTION + at),
            )
        })
    };
    let before = camera(&e);
    let seen = dirty(&mut e, 0x1c);
    let engine = e.mem.u32(e.mem.u32(words[0] + MODEL_TREE));
    stand_in(&mut e, CREATE_BILLBOARD_DATA, 2, move |e, _| {
        for at in [0, 4, 8] {
            e.mem.set_u32(seen + at, e.mem.u32(CAMERA_POSITION + at));
            e.mem
                .set_u32(seen + 12 + at, e.mem.u32(CAMERA_DIRECTION + at));
        }
        e.mem.set_u32(seen + 24, e.mem.u32(engine + 0x14));
        let data = object(e, 0x50, 1);
        data.into_ret()
    });
    e.map(0, 0x1000);
    e.call(0x0066_9500, &words);
    let seen: Vec<f32> = (0..7).map(|i| e.mem.f32(seen + 4 * i)).collect();
    assert_eq!(seen, [0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0]);
    assert_eq!(camera(&e), before);
}
