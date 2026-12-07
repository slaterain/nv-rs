//! How `BSTreeModel`s are made.

use super::manager::*;
use super::rt_fixture::{self as rt, HALF, ONE, SIGNALING_NAN, TENTH, THIRD};
use super::*;
use engine_typed::scene::tree_init;
use engine_typed::speedtree::speedtreert::CSpeedTreeRT as Tree;

const MODEL_SIZE: u32 = 0x50;
const SPEED_TREE_SIZE: u32 = 0xa0;
/// `NiObject::Clone`, and with an `NiCloningProcess`.
pub(super) const CLONE: u32 = 0x00a5_d680;
const CLONE_WITH: u32 = 0x00a5_d2c0;
const PROCESS_CONSTRUCT: u32 = 0x004a_d050;
const PROCESS_DESTRUCT: u32 = 0x004a_d270;
const CLONING_BILLBOARD: u32 = 0x011f_4404;

const SPEED_TREE_CONSTRUCT: u32 = 0x00b0_2ef0;
const SPEED_TREE_DESTRUCT: u32 = 0x00b0_3b30;
const FILE_FINDER: u32 = 0x00af_df20;
const WARN: u32 = 0x005b_5e40;
const TEXTURES_CONSTRUCT: u32 = 0x00b0_2e20;
const TEXTURES_DESTRUCT: u32 = 0x00b0_2e80;
const SET_LEAF_LOD_METHOD: u32 = 0x0098_4f60;
const STRING_COPY: u32 = 0x0040_6d30;
const STRING_APPEND: u32 = 0x0040_6d50;

/// The functions behind the test's virtual slots.
const MODEL_PATH: u32 = 0x00ff_5200;
const APPLY_FORM: u32 = 0x00ff_5210;
const CREATE_GEOMETRY: u32 = 0x00ff_5220;
pub(super) const CREATE_ART: u32 = 0x00ff_5230;
pub(super) const DELETE_MODEL: u32 = 0x00ff_5240;
const DELETE_THIS: u32 = 0x00ff_5250;
const FILE_DELETE: u32 = 0x00ff_5260;
const FILE_SIZE: u32 = 0x00ff_5270;
const FILE_READ: u32 = 0x00ff_5280;

const DELETE_LEAF: u32 = 0x00ff_5290;
/// The stand-in `rt_fixture::throw_world` registers for `std::exception::what`.
const EXCEPTION_WHAT: u32 = 0x0f20_0010;

const MODEL_VTABLE: u32 = 0x0106_6768;

#[test]
fn init_construct() {
    Diff::new(entry!(0x0066_6650, tree_init::construct(Ptr<_>) -> Ptr<_>))
        .manager()
        .setup(|e, _| {
            manager_world(e);
            vec![dirty(e, MODEL_SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn init_set_initialized() {
    Diff::new(entry!(0x0066_52c0, tree_init::set_initialized(Ptr<_>, u8)))
        .manager()
        .inputs(&[Input::Of(&[0, 1, 0xff00, 0x1234_5680])])
        .setup(|e, case| {
            manager_world(e);
            vec![dirty(e, MODEL_SIZE), case.word(0)]
        })
        .run()
        .assert_same();
}

/// The calls of SpeedTree's natives that the models' initialisation makes.
pub(super) trait SpeedTrees {
    /// SpeedTree's locals that are alone in a native frame, and what its natives do in place.
    fn speed_trees(self) -> Diff;
}

impl SpeedTrees for Diff {
    fn speed_trees(self) -> Diff {
        self.local_at(0x00b0_ddc0, 1, 4)
            .local_at(0x00b3_6b10, 2, 4)
            .local_at(0x00b0_ecf0, 4, 1)
            .local_at(0x00b1_8860, 0, 0x1c)
            .local_at(0x00b1_8860, 2, 0x104)
            .local_at(0x00b3_36a0, 0, 0x18)
            .local_at(rt::CXX_THROW, 0, 0xc)
            .local_at(0x00ec_78f1, 0, 0xc)
            .local_at(EXCEPTION_WHAT, 0, 0xc)
            .local_at(0x00ec_79a1, 0, 0xc)
            .local_at(FILE_READ, 3, 4)
            .local_at(PROCESS_CONSTRUCT, 0, 0x34)
            .local_at(PROCESS_DESTRUCT, 0, 0x34)
            .local_at(CLONE_WITH, 1, 0x34)
            .local_at(STRING_COPY, 0, 0x104)
            .local_at(STRING_APPEND, 0, 0x104)
            .local_at(TEXTURES_CONSTRUCT, 0, 0x1c)
            .local_at(TEXTURES_DESTRUCT, 0, 0x1c)
            .local_at(0x00b0_5420, 1, 0x104)
            .local_at(FILE_FINDER, 0, 0x104)
            .local_at(0x00b0_d040, 1, 0x1c)
            .local_at(0x00b0_6260, 1, 4)
            .local_at(0x00b0_6260, 2, 4)
            .local_at(0x00b2_bcf0, 1, 4)
            .local_at(0x00b2_bcf0, 2, 4)
            .translation_calls_plainly(&[0x00b3_2880, 0x00b3_2de0])
            // The string and vector accessors and the square root.
            .ignore_calls(&[
                0x0044_a2c0,
                0x0044_a7b0,
                0x0044_a7d0,
                0x0044_a880,
                0x0044_a8c0,
                0x0044_a970,
                0x0044_a9d0,
                0x0044_ab90,
                0x0044_abf0,
                0x0065_de30,
                0x0065_f7f0,
                0x0068_15c0,
                0x0082_5c00,
                0x00b1_7f50,
                0x00b3_3bd0,
                0x00b3_4450,
                0x00b3_4d90,
                0x00ec_605d,
                0x00ed_27c5,
            ])
            .stack_bytes(0x140)
            .max_calls(100_000)
    }
}

/// The vtable the constructor gives a model, every slot with a stand-in.
pub(super) fn model_vtable(e: &mut Engine) {
    for (slot, function, words) in [
        (0, DELETE_MODEL, 2),
        (4, DELETE_THIS, 1),
        (0xc, CREATE_ART, 2),
        (0x10, APPLY_FORM, 2),
        (0x18, CREATE_GEOMETRY, 2),
    ] {
        e.mem.set_u32(MODEL_VTABLE + slot, function);
        stand_ins(e, &[(function, words)]);
    }
}

/// A model of `dirty` words with nothing held, as its constructor leaves it.
pub(super) fn empty_model(e: &mut Engine, references: u32) -> u32 {
    let model = dirty(e, MODEL_SIZE);
    for pointer in (8..0x3c).step_by(4) {
        e.mem.set_u32(model + pointer, 0);
    }
    e.mem.set_u32(model, MODEL_VTABLE);
    e.mem.set_u32(model + 4, references);
    model
}

/// Why a model is not made an instance, if it is not.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Instance {
    NoBase,
    NoTree,
    BaseNotOriginal,
    Taken,
    NoBlock,
    Made,
}
const INSTANCES: [Instance; 6] = [
    Instance::NoBase,
    Instance::NoTree,
    Instance::BaseNotOriginal,
    Instance::Taken,
    Instance::NoBlock,
    Instance::Made,
];

/// What a base model has: its levels of branches and leaves, which of its four level arrays is
/// missing (4: none), and whether it has a rigid body and a billboard.
#[derive(Clone, Copy)]
pub(super) struct Base {
    pub levels: [u16; 2],
    pub missing: u32,
    pub body: bool,
    pub billboard: bool,
    pub floats: [f32; 3],
}

/// The level arrays' offsets in a model.
const LEVEL_ARRAYS: [u32; 4] = [0x14, 0x24, 0x18, 0x28];

/// An array of `count` pointers, the second empty.
fn levels(e: &mut Engine, count: u16) -> u32 {
    let array = dirty(e, 4 * u32::from(count) + 4);
    for level in 0..u32::from(count) {
        let object = if level == 1 { 0 } else { counted(e, level + 2) };
        e.mem.set_u32(array + 4 * level, object);
    }
    array
}

pub(super) fn base_model(e: &mut Engine, base: Base) -> u32 {
    rt::world(e);
    manager_world(e);
    model_vtable(e);
    let tree = rt::tree(e);
    rt::instance_world(e, tree, false);
    let engine = e.get(tree, Tree::m_pEngine).addr();
    e.mem
        .set_u32(engine + 0x78, 0x0007_0000 | u32::from(base.levels[0]));
    e.mem
        .set_u32(engine + 0xd8, 0x0005_0000 | u32::from(base.levels[1]));

    let model = empty_model(e, 5);
    e.mem.set_u32(model + 8, 1);
    e.mem.set_u32(model + 0xc, tree.addr());
    for (array, offset) in (0u32..).zip(LEVEL_ARRAYS) {
        let made = levels(e, base.levels[array as usize / 2]);
        let made = if array == base.missing { 0 } else { made };
        e.mem.set_u32(model + offset, made);
    }
    for (references, held) in (2..).zip([0x20, 0x2c, 0x30, 0x34]) {
        let object = counted(e, references);
        e.mem.set_u32(model + held, object);
    }
    for (has, held) in [(base.body, 0x38), (base.billboard, 0x1c)] {
        let object = if has { counted(e, 7) } else { 0 };
        e.mem.set_u32(model + held, object);
    }
    e.mem.set_u32(model + 0x40, 0x0000_731a);
    for (at, value) in [0x3c, 0x48, 0x4c].into_iter().zip(base.floats) {
        e.set_global(model + at, value);
    }
    e.mem.set_u8(CLONING_BILLBOARD, 0x55);
    stand_in(e, PROCESS_CONSTRUCT, 2, |e, a| {
        e.mem.write(a[0], &[0x3c; 0x34]);
        a[0].into_ret()
    });
    stand_ins(e, &[(PROCESS_DESTRUCT, 1)]);
    stand_in(e, CLONE_WITH, 2, |e, _| counted(e, 0).into_ret());
    stand_in(e, CLONE, 1, |e, _| {
        let cloning = e.mem.u8(CLONING_BILLBOARD);
        log(e, CLONING_BILLBOARD, u32::from(cloning));
        counted(e, 0).into_ret()
    });
    model
}

/// Each clone moves the property arrays of `model`.
fn clones_move_arrays(e: &mut Engine, model: u32) {
    stand_in(e, CLONE, 1, move |e, _| {
        let cloning = e.mem.u8(CLONING_BILLBOARD);
        log(e, CLONING_BILLBOARD, u32::from(cloning));
        for array in [0x24, 0x28] {
            let old = e.mem.u32(model + array);
            if old != 0 {
                let count = e.mem.u32(old - 4);
                let bytes = e.mem.bytes(old - 4, 4 * count + 4);
                let new = e.mem.alloc(4 * count + 4);
                e.mem.write(new, &bytes);
                e.mem.set_u32(model + array, new + 4);
            }
        }
        counted(e, 0).into_ret()
    });
}

fn instance_world(e: &mut Engine, instance: Instance, base: Base) -> Vec<u32> {
    let base = base_model(e, base);
    let this = empty_model(e, 1);
    clones_move_arrays(e, this);
    match instance {
        Instance::NoTree => e.mem.set_u32(base + 0xc, 0),
        Instance::BaseNotOriginal => e.mem.set_u32(base + 8, 2),
        Instance::Taken => e.mem.set_u32(this + 8, 1),
        Instance::NoBlock => no_block_of(e, SPEED_TREE_SIZE),
        Instance::NoBase | Instance::Made => {}
    }
    vec![
        this,
        if instance == Instance::NoBase {
            0
        } else {
            base
        },
    ]
}

#[test]
fn init_as_instance() {
    Diff::new(entry!(
        0x0066_a650,
        tree_init::init_as_instance(Ptr<_>, Ptr<_>) -> bool
    ))
    .manager()
    .speed_trees()
    .inputs(&[
        Input::Of(&[5, 0, 1, 2, 3, 4]),
        Input::Of(&[3, 0, 1]),
        Input::Of(&[2, 0, 4]),
        Input::Of(&[4, 0, 1, 2, 3]),
        Input::Of(&[3, 0, 1, 2]),
        Input::F32Swept(SIGNALING_NAN),
        Input::F32Swept(0x3eaa_aaab),
        Input::F32Swept(0xc2f6_e979),
    ])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        let base = Base {
            levels: [case.word(1) as u16, case.word(2) as u16],
            missing: case.word(3),
            body: case.word(4) & 1 != 0,
            billboard: case.word(4) & 2 != 0,
            floats: [5, 6, 7].map(|i| case.f32(i)),
        };
        instance_world(e, INSTANCES[case.word(0) as usize], base)
    })
    .run()
    .assert_same();
}

/// A base model with everything.
pub(super) const FULL_BASE: Base = Base {
    levels: [3, 2],
    missing: 4,
    body: true,
    billboard: true,
    floats: [0.25, -3.5, 7.75],
};

#[test]
fn init_as_instance_reaches() {
    for instance in INSTANCES {
        let (e, words, result) =
            translated(0x0066_a650, |e| instance_world(e, instance, FULL_BASE));
        let is_made = instance == Instance::Made;
        assert_eq!(result.eax as u8 != 0, is_made, "{instance:?}");
        assert_eq!(e.mem.u32(words[0] + 0x10) != 0, is_made);
        // Two of three branch levels and one of two leaf levels have a property, and the billboard.
        assert_eq!(calls(&e, CLONE, 1), if is_made { 4 } else { 0 });
        assert_eq!(calls(&e, CLONE_WITH, 2), u32::from(is_made));
        if is_made {
            assert_eq!(logged_words(&e, CLONING_BILLBOARD), [0x55, 0x55, 0x55, 1]);
            assert_eq!(e.mem.u8(CLONING_BILLBOARD), 0);
            for (array, count) in LEVEL_ARRAYS.into_iter().zip([3, 3, 2, 2]) {
                assert_eq!(e.mem.u32(e.mem.u32(words[0] + array) - 4), count);
            }
        }
    }
}

/// How far a model gets with a form.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Loading {
    NoForm,
    NoPath,
    EmptyPath,
    Taken,
    NoBlock,
    NoFile,
    ComputeThrows,
    Made,
}
const LOADINGS: [Loading; 8] = [
    Loading::NoForm,
    Loading::NoPath,
    Loading::EmptyPath,
    Loading::Taken,
    Loading::NoBlock,
    Loading::NoFile,
    Loading::ComputeThrows,
    Loading::Made,
];

/// The tree's size and size variance, and the settings of the size scale and the distances.
pub(super) const SIZES: [f32; 6] = [1.1, 0.7, 0.3, 1234.5, 5678.5, 1.41];

/// A tree form whose path is another string every time it is asked for.
pub(super) fn tree_form(e: &mut Engine, loading: Loading) -> u32 {
    let mut paths: Vec<u32> = (0..8u8)
        .map(|n| {
            let path = dirty(e, 0x10);
            e.mem.set_cstr(path, &[b'p', b'0' + n]);
            path
        })
        .collect();
    match loading {
        Loading::NoPath => paths[0] = 0,
        Loading::EmptyPath => e.mem.set_u8(paths[1], 0),
        _ => {}
    }
    stand_in(e, MODEL_PATH, 1, move |e, _| {
        let call = calls(e, MODEL_PATH, 1) - 1;
        paths[call as usize % paths.len()].into_ret()
    });
    let vtable = dirty(e, 0x18);
    e.mem.set_u32(vtable + 0x14, MODEL_PATH);
    let form = dirty(e, 0x80);
    e.mem.set_u32(form + 0x30, vtable);
    form
}

/// Puts the leaf levels' vectors in an array with its count before it and gives their leaves a
/// destructor, as `DeleteTransientData` needs them.
fn deletable_leaves(e: &mut Engine, engine: u32) {
    let levels = e.mem.u32(engine + 0xd8);
    let old = e.mem.u32(engine + 0xec);
    let vtable = dirty(e, 4);
    e.mem.set_u32(vtable, DELETE_LEAF);
    stand_ins(e, &[(DELETE_LEAF, 2)]);
    let block = dirty(e, 4 + levels * 0x18);
    e.mem.set_u32(block, levels);
    for level in 0..levels {
        let items = e.mem.u32(old + level * 0x18 + 0xc);
        let leaf = e.mem.u32(items);
        e.mem.set_u32(leaf, vtable);
        rt::vector(e, block + 4 + level * 0x18, items, 4);
    }
    e.mem.set_u32(engine + 0xec, block + 4);
}

/// What the models' SpeedTree files come from, and the tree with `leaf_maps` leaf maps that the
/// constructor answers.
pub(super) fn tree_files(e: &mut Engine, loading: Loading, leaf_maps: u32, sizes: [f32; 6]) {
    let tree = rt::tree(e);
    e.mem
        .set_u32(e.get(tree, Tree::m_pInstanceRefCount).addr(), 1);
    rt::file_access(e);
    rt::throw_world(e, true);
    rt::tree_loader_state(e, tree);
    let frond_points = [-0.75, -0.5, -0.25, 1.0, 1.5, 2.0].map(f32::to_bits);
    rt::compute_state(e, tree, frond_points, THIRD, true);
    let engine = e.get(tree, Tree::m_pEngine).addr();
    e.mem.set_u8(engine + 0x21, 1);
    deletable_leaves(e, engine);
    let maps = e.mem.alloc(leaf_maps * 0x54);
    rt::vector(e, engine + 0xa4, maps, leaf_maps * 0x54);
    for map in 0..leaf_maps {
        rt::words(e, maps + map * 0x54 + 0x30, &[HALF, THIRD, TENTH]);
        rt::words(e, maps + map * 0x54 + 0x48, &[ONE, HALF, THIRD]);
    }
    for (at, value) in [
        engine + 0x4c,
        engine + 0x50,
        0x011d_5d34,
        0x011d_5d68,
        0x011d_5d78,
        0x011f_915c,
    ]
    .into_iter()
    .zip(sizes)
    {
        e.set_global(at, value);
    }
    e.mem.set_u16(0x011f_8d84, 4);
    stand_in(e, SPEED_TREE_CONSTRUCT, 1, move |_, _| {
        tree.addr().into_ret()
    });

    let vtable = dirty(e, 0x2c);
    e.mem.set_u32(vtable, FILE_DELETE);
    e.mem.set_u32(vtable + 0x28, FILE_SIZE);
    let file = dirty(e, 0xc);
    e.mem.set_u32(file, vtable);
    e.mem.set_u32(file + 8, FILE_READ);
    let found = !matches!(loading, Loading::NoFile | Loading::NoBlock);
    e.register_double(FILE_FINDER, move |e, a| {
        for character in e.mem.cstr(a[0]) {
            log(e, FILE_FINDER, u32::from(character));
        }
        if found { file } else { 0 }.into_ret()
    });
    stand_ins(e, &[(FILE_DELETE, 2)]);
    let bytes = rt::tree_header();
    let size = bytes.len() as u32;
    stand_in(e, FILE_SIZE, 1, move |_, _| size.into_ret());
    stand_in(e, FILE_READ, 1, move |e, a| {
        e.mem.write(a[1], &bytes);
        a[2].into_ret()
    });
    stand_in(e, STRING_COPY, 3, |e, a| {
        let text = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    stand_in(e, STRING_APPEND, 3, |e, a| {
        let text = [e.mem.cstr(a[0]), e.mem.cstr(a[2])].concat();
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.mem.set_cstr(0x0106_68a0, b"trees\\");
    stand_in(e, TEXTURES_CONSTRUCT, 1, |e, a| {
        e.mem.write(a[0], &[0x3c; 0x1c]);
        a[0].into_ret()
    });
    stand_ins(
        e,
        &[
            (TEXTURES_DESTRUCT, 1),
            (SET_LEAF_LOD_METHOD, 2),
            (WARN, 2),
            (SPEED_TREE_DESTRUCT, 1),
            (0x00fd_f05c, 1),
            (0x00fd_f100, 1),
        ],
    );
    if loading == Loading::ComputeThrows {
        let vtable = rt::block(e, 8, &[0, EXCEPTION_WHAT]);
        let exception = rt::block(e, 0xc, &[vtable]);
        stand_in(e, APPLY_FORM, 2, move |e, _| {
            stand_in(e, ALLOCATE, 2, move |e, _| {
                // The message of the caught exception can allocate.
                stand_in(e, ALLOCATE, 2, |e, a| dirty(e, a[1]).into_ret());
                e.call(rt::CXX_THROW, &args![exception, rt::THROW_INFO])
            });
            Ret::default()
        });
    }
}

fn from_base_world(e: &mut Engine, loading: Loading, leaf_maps: u32, sizes: [f32; 6]) -> Vec<u32> {
    rt::world(e);
    manager_world(e);
    model_vtable(e);
    let form = tree_form(e, loading);
    tree_files(e, loading, leaf_maps, sizes);
    if loading == Loading::NoBlock {
        no_block_of(e, SPEED_TREE_SIZE);
    }
    let model = empty_model(e, 1);
    if loading == Loading::Taken {
        e.mem.set_u32(model + 8, 2);
    }
    let form = if loading == Loading::NoForm { 0 } else { form };
    vec![model, form, 0x0000_731a]
}

#[test]
fn init_from_base() {
    Diff::new(entry!(
        0x0066_ac40,
        tree_init::init_from_base(Ptr<_>, Ptr, u32) -> bool
    ))
    .manager()
    .speed_trees()
    .inputs(&[
        Input::Of(&[7, 0, 1, 2, 3, 4, 5, 6]),
        Input::Of(&[2, 3, 4, 6, 7]),
        Input::F32Swept(0x3f8c_cccd),
        Input::F32Swept(0x3f33_3333),
        Input::F32Swept(0x3e99_999a),
        Input::F32Swept(0x449a_5000),
        Input::F32Swept(0x45b1_7400),
        Input::F32Swept(0x3fb4_7ae1),
    ])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        let sizes = [2, 3, 4, 5, 6, 7].map(|i| case.f32(i));
        from_base_world(e, LOADINGS[case.word(0) as usize], case.word(1), sizes)
    })
    .run()
    .assert_same();
}

#[test]
fn init_from_base_reaches() {
    for loading in LOADINGS {
        for leaf_maps in [3, 4, 6, 7] {
            let (e, words, result) = translated(0x0066_ac40, |e| {
                from_base_world(e, loading, leaf_maps, SIZES)
            });
            let fails = matches!(
                loading,
                Loading::NoBlock | Loading::NoFile | Loading::ComputeThrows
            );
            assert_eq!(result.eax as u8 == 0, fails, "{loading:?}");
            let is_loaded = matches!(loading, Loading::ComputeThrows | Loading::Made);
            assert_eq!(e.mem.u32(words[0] + 0xc) != 0, is_loaded, "{loading:?}");
            assert_eq!(calls(&e, APPLY_FORM, 2), u32::from(is_loaded));
            assert_eq!(calls(&e, WARN, 2), u32::from(is_loaded && leaf_maps > 6));
            let is_made = loading == Loading::Made;
            assert_eq!(calls(&e, CREATE_GEOMETRY, 2), u32::from(is_made));
        }
    }
}
