//! Batch 9 of the scene lane: the SpeedTree trees' per-frame update (`engine_typed::scene::trees`:
//! the tree node's passes, its falling leaves' timer, the tree model's level of detail, the node's
//! visibility setters and part getters, the tree manager's switches, the cull flag), SpeedTree's
//! level of detail and geometry record (`engine_typed::scene::speedtree`) and the tree node's
//! `OnVisible` (`engine_typed::culling::visible`), each against its translation.
//!
//! The tree manager's constructor, the tree node's slots and the math calls use stand-ins.
//! The leaf geometry uses the tree's LOD parameters and records, and also supplies the vertex
//! program table copied to the leaf shader data.

use super::*;
use engine_typed::culling::visible;
use engine_typed::scene::{speedtree, trees};
use engine_typed::speedtree::SPEEDTREE;

/// The manager's bytes, the node answered by the part slot, and the node answered by the
/// level slot.
const PLAN: u32 = 0x0310_0000;
const PLAN_MANAGER_BYTES: u32 = PLAN;
const PLAN_PART: u32 = PLAN + 4;
const PLAN_LEVEL: u32 = PLAN + 8;
/// The tree node's slot stand-ins: a part getter (+0x104..+0x10c), a level getter (+0x110, +0x114),
/// a setter (any word list; answers 1) and the model getter (+0x100; answers the word at +0xe4 xor 0).
const PART_FN: u32 = 0x00ff_4c00;
const LEVEL_FN: u32 = 0x00ff_4c10;
const SETTER_FN: u32 = 0x00ff_4c20;
const MODEL_FN: u32 = 0x00ff_4c30;
/// The globals the trees read: the manager (`011d5c48`), the update camera (`011d5c44`), the trees
/// setting (`011d5ce8`, its byte at +4), the timer's counter, slot count and interval settings, and
/// SpeedTree's camera position (`011f8e9c`).
const MANAGER: u32 = 0x011d_5c48;
const UPDATE_CAMERA: u32 = 0x011d_5c44;
const TREES_SETTING: u32 = 0x011d_5cec;
const TIMER_COUNTER: u32 = 0x011d_5e3c;
const TIMER_SLOTS: u32 = 0x011d_5e48;
const TIMER_INTERVAL: u32 = 0x011d_5e68;
const CAMERA_POSITION: u32 = 0x011f_8e9c;
/// The C runtime's SSE2 flag `_ftol2` reads (`01270a6c`).
const SSE2: u32 = 0x0127_0a6c;

/// A stand-in that logs its words under `TAG` and answers 1.
fn logged_one<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, TAG, *w);
    }
    ret(1)
}

/// A part slot: logs `this`, answers the plan's part node.
fn part_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x0104, a[0]);
    ret(e.mem.u32(PLAN_PART))
}

/// A level slot: logs `this` and the level word, answers the plan's level node below level 2.
fn level_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x0110, a[0]);
    log(e, 0x8110, a[1]);
    ret(if a[1] < 2 { e.mem.u32(PLAN_LEVEL) } else { 0 })
}

/// The model slot: logs `this`, answers its word at +0xe4.
fn model_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x0100, a[0]);
    ret(e.mem.u32(a[0] + 0xe4))
}

/// The tree manager's construction (`00664870`): a manager with the plan's bytes at +0x18.
fn make_manager(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x4870, a[0]);
    let m = e.mem.alloc(0x20);
    e.mem.set_u32(m + 0x18, e.mem.u32(PLAN_MANAGER_BYTES));
    e.mem.set_u32(MANAGER, m);
    ret(0)
}

fn double_argument(words: &[u32]) -> f64 {
    f64::from_bits(u64::from(words[0]) | u64::from(words[1]) << 32)
}

/// The world of these tests.
fn tree_world(e: &mut Engine) {
    pass_stand_ins(e);
    e.map(PLAN, 0x1000);
    for page in [
        0x011d_5000,
        0x011f_8000,
        0x0101_2000,
        0x0101_a000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u32(0x0101_2054, MINUS_ONE);
    e.mem.set_u64(0x0101_a6b0, (-1.0f64).to_bits());
    e.mem.set_u32(SSE2, 1);
    e.mem.set_u8(TREES_SETTING, 1);
    words(e, CAMERA_POSITION, &[ONE, TWO, HALF]);
    e.register(0x0066_4870, make_manager);
    e.register(PART_FN, part_slot);
    e.register(LEVEL_FN, level_slot);
    e.register(SETTER_FN, logged_one::<0x0128>);
    e.register(MODEL_FN, model_slot);
}

/// The tree manager with `bytes` at +0x18 (trees on, leaves visible, -, level forced), or none (the
/// stand-in then makes one with them).
fn manager(e: &mut Engine, made: bool, bytes: u32) {
    e.mem.set_u32(PLAN_MANAGER_BYTES, bytes);
    if made {
        let m = e.mem.alloc(0x20);
        e.mem.set_u32(m + 0x18, bytes);
        e.mem.set_u32(MANAGER, m);
    }
}

/// A scene object (0xc4 bytes) with flags, a world bound of radius `radius`, its world translation
/// and a property list holding a property (kind 0 from the logging vtable) unless `bare`.
fn part(e: &mut Engine, flags: u32, bare: bool) -> u32 {
    let o = object(e, 0xc4);
    e.mem.set_u32(o + 0x30, flags);
    let bound = block(e, 0x10, &[ONE, TWO, HALF, TWO]);
    e.mem.set_u32(o + 0x20, bound);
    if !bare {
        let property = object(e, 0x20);
        e.mem.set_u8(property + 0x1a, 0x55);
        let node = block(e, 0xc, &[0, 0, property]);
        e.mem.set_u32(o + 0x24, node);
    }
    o
}

/// A tree engine: its position, level, far and near, branch and leaf level counts.
fn tree_engine(e: &mut Engine, far: u32, near: u32, branches: u32, leaves: u32) -> u32 {
    let t = e.mem.alloc(0xdc);
    words(e, t + 4, &[TWO, ONE, MINUS_ONE]);
    e.mem.set_u32(t + 0x14, HALF);
    e.mem.set_u32(t + 0x40, far);
    e.mem.set_u32(t + 0x44, near);
    e.mem.set_u32(t + 0x78, branches | 0xabcd_0000);
    e.mem.set_u32(t + 0xd8, leaves | 0x1234_0000);
    t
}

/// A `CSpeedTreeRT` over `engine`: instance data (position, level, the parent `parent`) or none.
fn speed_tree(e: &mut Engine, engine: u32, instance: bool, parent: u32, lod: u32) -> u32 {
    let tree = e.mem.alloc(0xa0);
    e.mem.set_u32(tree, engine);
    if instance {
        let data = block(e, 0x14, &[parent, HALF, TWO, ONE, lod]);
        e.mem.set_u32(tree + 0x34, data);
    }
    tree
}

/// A tree model over `tree` (or none): its leaf shader data with an angle table (or none).
fn tree_model(e: &mut Engine, tree: u32, leaf_data: bool) -> u32 {
    let m = e.mem.alloc(0x24);
    e.mem.set_u32(m + 0xc, tree);
    if leaf_data {
        let table = e.mem.alloc(0x300);
        for i in 0..0xc0 {
            e.mem.set_u32(table + 4 * i, 0x4400_0000 + i);
        }
        let data = block(e, 0xc, &[0, 0, table]);
        e.mem.set_u32(m + 0x20, data);
    }
    m
}

/// A tree node (0xf8 bytes, the logging vtable with `slots` of its own): flags, a world bound of
/// radius `radius`, its world translation, three part children, the model, the branch and leaf level
/// arrays (`levels` entries, the second null, or no array), the billboard, the timer.
fn tree_node(e: &mut Engine, model: u32, levels: u32, timer: u32, radius: u32) -> u32 {
    let n = object(e, 0xf8);
    e.mem.set_u32(n + 0x30, 0x10);
    let bound = block(e, 0x10, &[ONE, TWO, HALF, radius]);
    e.mem.set_u32(n + 0x20, bound);
    words(e, n + 0x8c, &[0x4120_0000, 0xc0a0_0000, 0x3e80_0000]);
    let children = [part(e, 0, false), part(e, 1, false), part(e, 0x11, true)];
    let base = block(e, 0xc, &children);
    let vt = vtable(e);
    e.mem.set_u32(n + 0x9c, vt);
    e.mem.set_u32(n + 0xa0, base);
    e.mem.set_u16(n + 0xa4, 3);
    e.mem.set_u16(n + 0xa6, 3);
    e.mem.set_u32(n + 0xe4, model);
    for array in [0xe8, 0xec] {
        if levels != 0 {
            let a = e.mem.alloc(4 * levels);
            for i in 0..levels {
                let node = if i == 1 { 0 } else { part(e, i, i == 2) };
                e.mem.set_u32(a + 4 * i, node);
            }
            e.mem.set_u32(n + array, a);
        }
    }
    let billboard = part(e, 0x10, false);
    e.mem.set_u32(n + 0xf0, billboard);
    e.mem.set_u32(n + 0xf4, timer);
    n
}

/// The tree node's own slots (`own`) or the stand-ins.
fn tree_slots(e: &mut Engine, n: u32, own: bool) {
    let table: [(u32, u32, u32); 13] = [
        (0x100, 0x008d_83e0, MODEL_FN),
        (0x104, 0x0066_b5c0, PART_FN),
        (0x108, 0x0066_b5e0, PART_FN),
        (0x10c, 0x0066_b600, PART_FN),
        (0x110, 0x0066_b7d0, LEVEL_FN),
        (0x114, 0x0066_b840, LEVEL_FN),
        (0x128, 0x0066_bc40, SETTER_FN),
        (0x12c, 0x0066_bc90, SETTER_FN),
        (0x130, 0x0066_bce0, SETTER_FN),
        (0x134, 0x0066_bd30, SETTER_FN),
        (0x138, 0x0066_bdb0, SETTER_FN),
        (0x13c, 0x0066_be30, SETTER_FN),
        (0x144, SETTER_FN, SETTER_FN),
    ];
    for (slot, body, stand_in) in table {
        set_slot(e, n, slot, if own { body } else { stand_in });
    }
}

/// The calls the typed code makes in place that its translation makes: the point leaf (`006815c0`),
/// the world translation (`0045bb80`), an alpha property's byte (`0094db80`), the settings' readers
/// (`00408d60`, `00403e20`, `0043d4d0`) and the update camera (`00552380`). The model's update also
/// does an instance's tree (`00b051e0`, this family's) in place: its Diffs list it.
const IN_PLACE: &[u32] = &[
    0x0068_15c0,
    0x0045_bb80,
    0x0094_db80,
    0x0040_8d60,
    0x0040_3e20,
    0x0043_d4d0,
    0x0055_2380,
];

/// The other families' functions the trees call, by address to their translations on both sides
/// (their own tests compare them; the dispatch file's stand-ins replace a member of the C runtime's
/// and of the cell family, so neither is named here): `_ftol2`, `memcpy`, `memset`, `atan2`,
/// `GetProperty` (`00a59d30`) and the node's model getter (`008d83e0`, the AI family's).
const OTHERS_CALLED: &[u32] = &[
    0x00ec_62c0,
    0x00ec_44d0,
    0x00ec_61c0,
    0x00ec_9760,
    0x00a5_9d30,
    0x008d_83e0,
];

/// What the tests here add to a comparison.
trait Trees {
    /// The scene, culling, dispatch and leaf families ([`Common::common`]), the other families'
    /// functions by address, the in-place calls.
    fn trees(self, function: u32) -> Diff;
    /// The inputs and setup several functions share (`f`).
    fn then(self, f: impl FnOnce(Diff) -> Diff) -> Diff;
}

impl Trees for Diff {
    fn trees(self, function: u32) -> Diff {
        self.common(function)
            .goes_by_address(OTHERS_CALLED)
            .ignore_calls(IN_PLACE)
    }

    fn then(self, f: impl FnOnce(Diff) -> Diff) -> Diff {
        f(self)
    }
}

// ---- The cull flag and the manager ----

#[test]
fn trees_set_flag() {
    Diff::new(entry!(0x0043_b370, trees::set_flag(Ptr<_>, u8, u32)))
        .common(0x0043_b370)
        .inputs(&[
            Input::Of(&[1, 0, 0x80]),
            Input::Of(&[1, 0x80, 0x8000_0001]),
            Input::Of(&[0, 0x81, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            tree_world(e);
            let o = part(e, case.word(2), true);
            vec![o, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn trees_set_app_culled() {
    Diff::new(entry!(0x0045_0f90, trees::set_app_culled(Ptr<_>, u8)))
        .common(0x0045_0f90)
        .inputs(&[Input::Of(&[1, 0, 0x100]), Input::Of(&[0, 1, 0x3])])
        .setup(|e, case| {
            tree_world(e);
            let o = part(e, case.word(1), true);
            vec![o, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn trees_manager() {
    // Made or not; asked to make it or not.
    Diff::new(entry!(0x0066_4840, trees::tree_manager(u8) -> Ptr<_>))
        .common(0x0066_4840)
        .inputs(&[Input::Flag, Input::Of(&[1, 0, 0x100])])
        .setup(|e, case| {
            tree_world(e);
            manager(e, case.word(0) != 0, 0x0101_0101);
            vec![case.word(1)]
        })
        .run()
        .assert_same();
}

/// The manager's byte rows: trees on and leaves visible and the level forced in every mix.
const MANAGER_BYTES: &[u32] = &[
    0x0101_0101,
    0,
    0x0100_0001,
    0x0001_0100,
    0x8000_8001,
    0x0000_0100,
];

#[test]
fn trees_switches() {
    // The setting's byte; the manager made or not, and its bytes.
    let check = |d: Diff| {
        d.inputs(&[
            Input::Of(&[1, 0, 0x80]),
            Input::Flag,
            Input::Of(MANAGER_BYTES),
        ])
        .setup(|e, case| {
            tree_world(e);
            e.mem.set_u8(TREES_SETTING, case.word(0) as u8);
            manager(e, case.word(1) != 0, case.word(2));
            vec![]
        })
    };
    Diff::new(entry!(0x0051_d740, trees::trees_setting() -> u8))
        .trees(0x0051_d740)
        .then(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_ee20, trees::trees_on() -> u8))
        .trees(0x0054_ee20)
        .then(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_9790, trees::leaves_visible() -> bool))
        .trees(0x005b_9790)
        .then(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_9fb0, trees::lod_forced() -> u8))
        .trees(0x0066_9fb0)
        .then(check)
        .run()
        .assert_same();
}

// ---- The tree node's getters and setters ----

#[test]
fn trees_model_levels() {
    // The model's SpeedTree or none; the counts' words (their low halves).
    let check = |d: Diff| {
        d.inputs(&[Input::Flag, Input::Of(&[3, 0, 0xffff])])
            .setup(|e, case| {
                tree_world(e);
                let engine = tree_engine(e, TWO, ONE, case.word(1), case.word(1) ^ 1);
                let tree = if case.word(0) != 0 {
                    speed_tree(e, engine, false, 0, HALF)
                } else {
                    0
                };
                vec![tree_model(e, tree, false)]
            })
    };
    Diff::new(entry!(
        0x0066_9990,
        trees::model_branch_levels(Ptr<_>) -> u16
    ))
    .trees(0x0066_9990)
    .then(check)
    .run()
    .assert_same();
    Diff::new(entry!(0x0066_99d0, trees::model_leaf_levels(Ptr<_>) -> u16))
        .trees(0x0066_99d0)
        .then(check)
        .run()
        .assert_same();
}

#[test]
fn trees_part_nodes() {
    let check = |d: Diff| {
        d.inputs(&[Input::Flag]).setup(|e, case| {
            tree_world(e);
            let n = tree_node(e, 0, 0, 0, TWO);
            if case.word(0) == 0 {
                // A null child at every index.
                let base = e.mem.u32(n + 0xa0);
                words(e, base, &[0, 0, 0]);
            }
            vec![n]
        })
    };
    Diff::new(entry!(0x0066_b5c0, trees::branch_node(Ptr<_>) -> u32))
        .trees(0x0066_b5c0)
        .then(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_b5e0, trees::leaf_node(Ptr<_>) -> u32))
        .trees(0x0066_b5e0)
        .then(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_b600, trees::billboard_node(Ptr<_>) -> u32))
        .trees(0x0066_b600)
        .then(check)
        .run()
        .assert_same();
}

#[test]
fn trees_level_nodes() {
    // A model or none; the arrays or none; the level against the model's count (3), its high bit.
    let check = |d: Diff| {
        d.inputs(&[
            Input::Of(&[2, 0, 1]),
            Input::Flag,
            Input::Of(&[0, 1, 2, 3, 0x8000, 0x1_0000]),
        ])
        .setup(|e, case| {
            tree_world(e);
            let model = match case.word(0) {
                0 => 0,
                1 => tree_model(e, 0, false),
                _ => {
                    let engine = tree_engine(e, TWO, ONE, 3, 3);
                    let tree = speed_tree(e, engine, false, 0, HALF);
                    tree_model(e, tree, false)
                }
            };
            let levels = if case.word(1) != 0 { 4 } else { 0 };
            vec![tree_node(e, model, levels, 0, TWO), case.word(2)]
        })
    };
    Diff::new(entry!(0x0066_b7d0, trees::branch_level(Ptr<_>, u16) -> u32))
        .trees(0x0066_b7d0)
        .then(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_b840, trees::leaf_level(Ptr<_>, u16) -> u32))
        .trees(0x0066_b840)
        .then(check)
        .run()
        .assert_same();
}

#[test]
fn trees_visibility_for() {
    // The node's own getters or the stand-in; a part node or none; visible or not (a high byte).
    let check = |d: Diff| {
        d.inputs(&[Input::Flag, Input::Flag, Input::Of(&[1, 0, 0x100])])
            .setup(|e, case| {
                tree_world(e);
                let n = tree_node(e, 0, 0, 0, TWO);
                tree_slots(e, n, case.word(0) != 0);
                let stand_in = if case.word(1) != 0 {
                    part(e, 4, true)
                } else {
                    0
                };
                e.mem.set_u32(PLAN_PART, stand_in);
                if case.word(1) == 0 {
                    let base = e.mem.u32(n + 0xa0);
                    words(e, base, &[0, 0, 0]);
                }
                vec![n, case.word(2)]
            })
    };
    Diff::new(entry!(
        0x0066_bc40,
        trees::set_visibility_for_branches(Ptr<_>, u8) -> bool
    ))
    .trees(0x0066_bc40)
    .then(check)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_bc90,
        trees::set_visibility_for_leaves(Ptr<_>, u8) -> bool
    ))
    .trees(0x0066_bc90)
    .then(check)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_bce0,
        trees::set_visibility_for_billboards(Ptr<_>, u8) -> bool
    ))
    .trees(0x0066_bce0)
    .then(check)
    .run()
    .assert_same();
}

#[test]
fn trees_visibility_on_levels() {
    // The node's own level getters (with a model of 3 levels) or the stand-in; the level; hidden
    // (0xff), shown with an alpha, the alpha in a word's high bits; the level node without a property.
    let check = |d: Diff| {
        d.inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 2, 3, 0x1_0000]),
            Input::Of(&[0x7f, 0xff, 0, 0x1ff]),
            Input::Flag,
        ])
        .setup(|e, case| {
            tree_world(e);
            let engine = tree_engine(e, TWO, ONE, 3, 3);
            let tree = speed_tree(e, engine, false, 0, HALF);
            let model = tree_model(e, tree, false);
            let n = tree_node(e, model, 4, 0, TWO);
            tree_slots(e, n, case.word(0) != 0);
            let stand_in = part(e, 6, case.word(3) == 0);
            e.mem.set_u32(PLAN_LEVEL, stand_in);
            vec![n, case.word(1), case.word(2)]
        })
    };
    Diff::new(entry!(
        0x0066_bd30,
        trees::set_visibility_on_branch(Ptr<_>, u16, u8) -> bool
    ))
    .trees(0x0066_bd30)
    .then(check)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_bdb0,
        trees::set_visibility_on_leaf(Ptr<_>, u16, u8) -> bool
    ))
    .trees(0x0066_bdb0)
    .then(check)
    .run()
    .assert_same();
}

#[test]
fn trees_visibility_on_billboard() {
    // A billboard or none, with or without a property; hidden, shown with an alpha.
    Diff::new(entry!(
        0x0066_be30,
        trees::set_visibility_on_billboard(Ptr<_>, u8) -> bool
    ))
    .trees(0x0066_be30)
    .inputs(&[Input::Of(&[1, 0, 2]), Input::Of(&[0x40, 0xff, 0x1ff])])
    .setup(|e, case| {
        tree_world(e);
        let n = tree_node(e, 0, 0, 0, TWO);
        let billboard = match case.word(0) {
            0 => 0,
            1 => part(e, 0x10, false),
            _ => part(e, 0x10, true),
        };
        e.mem.set_u32(n + 0xf0, billboard);
        vec![n, case.word(1)]
    })
    .run()
    .assert_same();
}

// ---- The falling leaves' timer ----

#[test]
fn trees_timer() {
    // The time (zero, a NaN, any float); the timer unset, below or above the time, a NaN; the
    // interval (any float); the slots (one, three, a negative count); the counter.
    Diff::new(entry!(0x0066_ca50, trees::timer_fires(Ptr<_>, f32) -> bool))
        .trees(0x0066_ca50)
        .inputs(&[
            Input::F32Swept(TWO),
            Input::Of(&[0, ONE, 0x4040_0000, 0x7fc0_0000, 0x8000_0000]),
            Input::F32Swept(HALF),
            Input::Of(&[3, 1, 0xffff_fffe]),
            Input::Of(&[0, 2, 0xff]),
        ])
        .max_cases(256)
        .setup(|e, case| {
            tree_world(e);
            e.mem.set_u32(TIMER_INTERVAL, bits(case, 2));
            e.mem.set_u32(TIMER_SLOTS, case.word(3));
            e.mem.set_u8(TIMER_COUNTER, case.word(4) as u8);
            let n = tree_node(e, 0, 0, case.word(1), TWO);
            vec![n, bits(case, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn trees_timer_reach() {
    // Each of the timer's ways out, every input class of the time: zero (+0 and -0), unset, below,
    // above or level with the timer, NaNs on either side.
    Diff::new(entry!(0x0066_ca50, trees::timer_fires(Ptr<_>, f32) -> bool))
        .trees(0x0066_ca50)
        .inputs(&[
            Input::F32,
            Input::Of(&[0, ONE, 0x4040_0000, 0x7f80_0001, 0xff80_0000]),
        ])
        .setup(|e, case| {
            tree_world(e);
            e.mem.set_u32(TIMER_INTERVAL, 0x3fc0_0000);
            e.mem.set_u32(TIMER_SLOTS, 3);
            e.mem.set_u8(TIMER_COUNTER, 2);
            let n = tree_node(e, 0, 0, case.word(1), TWO);
            vec![n, bits(case, 0)]
        })
        .run()
        .assert_same();
}

// ---- The tree node's passes and OnVisible ----

#[test]
fn trees_update_passes() {
    // Trees on or off; the time (positive, zero, negative, a NaN, a signalling NaN); the frustum
    // test's camera none, the bound inside or outside; the update data's flags; no children, or one
    // child that is a tree node with the tree's own passes in its slots (+0xa4, +0xa8) and the selected
    // bit, so the NiNode passes reach the scene walk's tree arms for it; both trees' +0x144 the
    // logging stand-in, or `UpdateBSTreeNode`, which sets the timer and finds no leaf node.
    let check = |d: Diff| {
        d.translation_calls_plainly(&[0x004b_5ff0, 0x004b_6100, 0x004f_0000])
            // `UpdateBSTreeNode` reads its counted pointers in place.
            .ignore_calls(&[0x0055_9450])
            .inputs(&[
                Input::Of(&[0x0101_0101, 0]),
                Input::Of(&[ONE, 0, MINUS_ONE, 0x7fc0_0000, 0x7f80_0001]),
                Input::Of(&[1, 0, 2]),
                Input::Of(&[0, 0x101]),
                Input::Of(&[0, 1]),
                Input::Flag,
            ])
            .setup(|e, case| {
                let slots = |e: &mut Engine, n: u32| {
                    tree_slots(e, n, false);
                    if case.word(5) == 1 {
                        set_slot(e, n, 0x144, 0x0066_c160);
                    }
                };
                tree_world(e);
                e.mem.set_u32(TIMER_INTERVAL, 0x3fc0_0000);
                e.mem.set_u32(TIMER_SLOTS, 3);
                manager(e, true, case.word(0));
                let camera = match case.word(2) {
                    0 => 0,
                    1 => block(e, 8, &[0, 0xc2c8_0000]),
                    _ => block(e, 8, &[0, 0x42c8_0000]),
                };
                e.mem.set_u32(UPDATE_CAMERA, camera);
                let n = tree_node(e, 0, 0, 0, TWO);
                slots(e, n);
                if case.word(4) == 1 {
                    let child = tree_node(e, 0, 0, 0, TWO);
                    // Selected (bit 1) and not rigid (bit 4): the selected pass takes its +0xa8.
                    e.mem.set_u32(child + 0x30, 2);
                    slots(e, child);
                    set_slot(e, child, 0xa4, 0x0066_bf80);
                    set_slot(e, child, 0xa8, 0x0066_c070);
                    e.mem.set_u16(child + 0xa6, 0);
                    let children = block(e, 4, &[child]);
                    e.mem.set_u32(n + 0xa0, children);
                    e.mem.set_u16(n + 0xa4, 1);
                    e.mem.set_u16(n + 0xa6, 1);
                } else {
                    // No children walked: the children array holds none.
                    e.mem.set_u16(n + 0xa6, 0);
                }
                vec![n, block(e, 8, &[case.word(1), case.word(3)]), 3]
            })
    };
    Diff::new(entry!(
        0x0066_c070,
        trees::update_selected(Ptr<_>, Ptr<_>, u32)
    ))
    .trees(0x0066_c070)
    .then(check)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_bf80,
        trees::update_downward(Ptr<_>, Ptr<_>, u32)
    ))
    .trees(0x0066_bf80)
    .then(check)
    .run()
    .assert_same();
}

#[test]
fn trees_on_visible() {
    // Trees on or off; the node's bound radius zero (nothing walked) or not, with its three part
    // children culled by the process (the logging slots).
    Diff::new(entry!(
        0x0066_bf50,
        visible::tree_on_visible(Ptr<_>, Ptr<_>)
    ))
    .trees(0x0066_bf50)
    .inputs(&[Input::Of(&[0x0101_0101, 0]), Input::Of(&[TWO, 0])])
    .setup(|e, case| {
        tree_world(e);
        manager(e, true, case.word(0));
        let n = tree_node(e, 0, 0, 0, case.word(1));
        let process = object(e, 0x90);
        vec![n, process]
    })
    .run()
    .assert_same();
}

// ---- The tree model's update ----

/// The model's update world, from the case's words: the gate (0 everything there, 1 no node, 2 the
/// model slot answering none, 3 no SpeedTree, 4 trees off), the manager's bytes, the leaf LOD scenario,
/// the branch and leaf counts (the low and high halves), the leaf data and instance (0 neither, 1
/// data and an instance with a parent, 2 data and an instance without one, 3 data and no instance),
/// the node's own slots or the stand-ins, the leaf geometry's texture count (the angle count is 32
/// times it); the engine's near distance (swept).
fn model_update_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    tree_world(e);
    for page in [0x0101_1000, 0x0102_3000, 0x010a_4000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    e.mem.set_f32(0x0102_3cd8, 255.0);
    e.mem.set_u64(0x010a_4d90, 0x404c_a5dc_2000_0000);
    words(e, 0x011f_8eac, &[ONE, HALF, HALF]);
    e.register(0x00ec_6cde, |_, a| ret_f(double_argument(a).abs()));
    e.register(0x00ec_9ac0, |_, a| {
        ret_f(double_argument(a).powf(double_argument(&a[2..])))
    });
    e.register(0x00ec_9760, |_, a| {
        ret_f(double_argument(a).atan2(double_argument(&a[2..])))
    });
    e.register(0x00ec_9610, |_, a| ret_f(double_argument(a).asin()));
    let gate = case.word(0);
    let bytes = if gate == 4 { 0 } else { case.word(1) };
    manager(e, true, bytes);
    let counts = case.word(3);
    let (branches, leaves) = (counts & 0xffff, counts >> 16);
    let engine = tree_engine(e, 0x4120_0000, bits(case, 7), branches, leaves);
    let variant = case.word(4);
    let parent = if variant == 1 {
        speed_tree(e, engine, false, 0, HALF)
    } else {
        0
    };
    let tree = speed_tree(e, engine, variant == 1 || variant == 2, parent, HALF);
    let lod_case = case.word(2) as usize;
    let (method, radius, factor, exponent, alpha) = [
        (1, 0.2, 0.25, 1.5, 100),
        (2, 0.15, 0.5, 1.0, 0),
        (3, 0.25, 0.5, 2.0, 255),
        (1, 0.03, 0.75, 0.5, 202),
        (1, 0.5, 0.1, 1.5, 128),
    ][lod_case];
    e.mem.set_u8(0x011f_8b78, u8::from(lod_case != 1));
    e.mem.set_u32(tree + 0x18, method);
    e.mem.set_f32(tree + 0x1c, radius);
    e.mem.set_f32(tree + 0x20, exponent);
    e.mem.set_f32(tree + 0x24, 0.75);
    e.mem.set_f32(tree + 0x28, factor);
    e.mem.set_u8(tree + 0x44, alpha);
    let tree = if gate == 3 { 0 } else { tree };
    let model = tree_model(e, tree, variant != 0);
    let n = tree_node(e, model, 3, 0, TWO);
    tree_slots(e, n, case.word(5) != 0);
    if gate == 2 {
        set_slot(e, n, 0x100, MODEL_FN);
        e.mem.set_u32(n + 0xe4, 0);
    }
    let (part_node, level_node) = (part(e, 2, false), part(e, 3, false));
    e.mem.set_u32(PLAN_PART, part_node);
    e.mem.set_u32(PLAN_LEVEL, level_node);
    for t in [tree, parent] {
        if t != 0 {
            let geometry = angle_geometry(e, case.word(6));
            e.mem.set_u32(t + 8, geometry);
        }
    }
    let node = if gate == 1 { 0 } else { n };
    vec![model, node]
}

/// A leaf geometry whose vertex program table (`00b27870`) copies `textures` blocks of 0x80 bytes
/// (one rocking group), so the angle count is `textures * 32`.
fn angle_geometry(e: &mut Engine, textures: u32) -> u32 {
    let bytes = 0x80 * textures.max(1);
    let first = e.mem.alloc(bytes);
    for i in 0..bytes / 4 {
        e.mem.set_u32(first + 4 * i, 0x3c00_0000 + i);
    }
    let g = e.mem.alloc(0x30);
    let vertexes = block(e, 4, &[first]);
    e.mem.set_u32(g + 0x10, vertexes);
    e.mem.set_u16(g + 8, textures as u16);
    e.mem.set_u16(g + 0x1c, 1);
    let table = e.mem.alloc(bytes);
    e.mem.set_u32(g + 0x18, table);
    let records = e.mem.alloc(3 * 0x44);
    e.mem.set_u16(g + 0x28, 3);
    e.mem.set_u32(g + 0x2c, records);
    for offset in [4, 0xc, 0x20, 0x24] {
        e.mem.set_u32(g + offset, records);
    }
    for level in 0..3 {
        words(e, records + level * 0x44, &[0, 0, level, ONE]);
    }
    g
}

#[test]
fn trees_model_update() {
    Diff::new(entry!(0x0066_9a10, trees::model_update(Ptr<_>, Ptr<_>)))
        .trees(0x0066_9a10)
        .family(&SPEEDTREE)
        .ignore_calls(&[0x00b0_51e0])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0x0001_0101, 0x0101_0101, 0x0000_0101, 0x8000_0001]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0x0002_0002, 0, 0x0001_0003, 0x0003_0001, 0x8000_8000]),
            Input::Of(&[1, 0, 2, 3]),
            Input::Flag,
            Input::Of(&[1, 0, 6, 7]),
            Input::F32Swept(TWO),
        ])
        .max_cases(320)
        .setup(model_update_world)
        .run()
        .assert_same();
}

#[test]
fn trees_model_update_levels() {
    // The level from the distance: the near distance any float (a NaN, the far one, past it), so
    // the level is above 1, below 0, between, a NaN or an infinity; the node's own slots.
    Diff::new(entry!(0x0066_9a10, trees::model_update(Ptr<_>, Ptr<_>)))
        .trees(0x0066_9a10)
        .family(&SPEEDTREE)
        .ignore_calls(&[0x00b0_51e0])
        .inputs(&[
            Input::Of(&[0]),
            Input::Of(&[0x0001_0101]),
            Input::Of(&[0, 3]),
            Input::Of(&[0x0002_0002]),
            Input::Of(&[2]),
            Input::Of(&[1]),
            Input::Of(&[5]),
            Input::F32,
        ])
        .setup(model_update_world)
        .run()
        .assert_same();
}

#[test]
fn trees_model_update_branch_alpha_byte() {
    let reached = std::rc::Rc::new(std::cell::Cell::new(0u8));
    let observed = reached.clone();
    Diff::new(entry!(0x0066_9a10, trees::model_update(Ptr<_>, Ptr<_>)))
        .trees(0x0066_9a10)
        .family(&SPEEDTREE)
        .ignore_calls(&[0x00b0_51e0])
        .inputs(&[
            Input::Of(&[0]),
            Input::Of(&[0x0001_0101]),
            Input::Of(&[0]),
            Input::Of(&[0x0002_0002]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[1]),
            Input::F32Swept(0),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .float_sweep(0)
        .setup(move |e, case| {
            let args = model_update_world(e, case);
            let tree = e.mem.u32(args[0] + 0xc);
            let engine = e.mem.u32(tree);
            // The camera is seven units away. This selects the last LOD with a positive level
            // of detail, so the branch record copies the alpha from 01023cd8.
            e.mem.set_f32(engine + 0x40, 8.0);
            words(e, args[1] + 0x8c, &[8.0f32.to_bits(), TWO, HALF]);
            let index = case.word(8);
            let (alpha, expected) =
                [(f32::NAN, 0), (-1.0, 255), (300.0, 44), (3.0e9, 0)][index as usize];
            e.mem.set_f32(0x0102_3cd8, alpha);
            let slot = 0x00ff_4c40;
            set_slot(e, args[1], 0x134, slot);
            let observed = observed.clone();
            e.register_double(slot, move |_, a| {
                if a[1] == 1 {
                    assert_eq!(a[2], expected);
                    observed.set(observed.get() | (1 << index));
                }
                ret(1)
            });
            args
        })
        .run()
        .assert_same();
    assert_eq!(reached.get(), 0xf);
}

#[test]
fn trees_model_update_blends_two_leaf_levels() {
    let reached = std::rc::Rc::new(std::cell::Cell::new([None; 2]));
    let observed = reached.clone();
    Diff::new(entry!(0x0066_9a10, trees::model_update(Ptr<_>, Ptr<_>)))
        .trees(0x0066_9a10)
        .family(&SPEEDTREE)
        .ignore_calls(&[0x00b0_51e0])
        .inputs(&[
            Input::Of(&[0]),
            Input::Of(&[0x0001_0101]),
            Input::Of(&[0]),
            Input::Of(&[0x0002_0002]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[1]),
            Input::F32Swept(TWO),
        ])
        .float_sweep(0)
        .setup(move |e, case| {
            let args = model_update_world(e, case);
            let node = args[1];
            // Distance 5 is between the near and far distances, where the leaf levels blend.
            words(e, node + 0x8c, &[6.0f32.to_bits(), TWO, HALF]);
            let slot = 0x00ff_4c44;
            set_slot(e, node, 0x138, slot);
            let observed = observed.clone();
            e.register_double(slot, move |_, a| {
                assert_eq!(a[0], node);
                assert!(a[2] < 255);
                let mut alphas = observed.get();
                alphas[usize::try_from(a[1]).unwrap()] = Some(a[2]);
                observed.set(alphas);
                ret(1)
            });
            args
        })
        .run()
        .assert_same();
    let [first, second] = reached.get().map(Option::unwrap);
    assert_ne!(first, second);
}

// ---- SpeedTree ----

#[test]
fn speedtree_set_position() {
    Diff::new(entry!(
        0x00b0_65e0,
        speedtree::set_position(Ptr<_>, f32, f32, f32)
    ))
    .trees(0x00b0_65e0)
    .inputs(&[
        Input::Flag,
        Input::F32,
        Input::F32Swept(HALF),
        Input::Of(&[0x7f80_0001]),
    ])
    .setup(|e, case| {
        tree_world(e);
        let engine = tree_engine(e, TWO, ONE, 1, 1);
        let tree = speed_tree(e, engine, case.word(0) != 0, 0, HALF);
        vec![tree, bits(case, 1), bits(case, 2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_set_lod_level() {
    // Instance data or not; the level every float class (inside 0..1, its ends, outside, NaNs).
    Diff::new(entry!(0x00b0_8480, speedtree::set_lod_level(Ptr<_>, f32)))
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::speedtree::SPEEDTREE)
        .family(&engine_typed::crt::CRT)
        .family(&engine_typed::forms::FORMS)
        .ignore_calls(&[
            0x0044_a880,
            0x0044_a970,
            0x0044_a9d0,
            0x0044_ab90,
            0x0065_f7f0,
        ])
        .inputs(&[Input::Flag, Input::F32])
        .setup(|e, case| {
            for page in [0x0101_2000, 0x010a_5000, 0x011f_8000] {
                e.map(page, 0x1000);
            }
            e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
            e.mem.set_cstr(0x010a_5094, b"Invalid LOD");
            e.mem.set_u32(0x011f_8bbc, 15);
            let engine = tree_engine(e, TWO, ONE, 1, 1);
            let tree = speed_tree(e, engine, case.word(0) != 0, 0, HALF);
            vec![tree, bits(case, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_get_lod_level() {
    // Instance data or not; the level kept (a signalling NaN comes back quiet).
    Diff::new(entry!(0x00b0_8440, speedtree::get_lod_level(Ptr<_>) -> f32))
        .trees(0x00b0_8440)
        .inputs(&[Input::Flag, Input::Of(&[HALF, 0x7f80_0001, 0xff80_0123])])
        .setup(|e, case| {
            tree_world(e);
            let engine = tree_engine(e, TWO, ONE, 1, 1);
            e.mem.set_u32(engine + 0x14, case.word(1) ^ 0x0040_0000);
            let tree = speed_tree(e, engine, case.word(0) != 0, 0, case.word(1));
            vec![tree]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_compute_lod_level() {
    // Instance data or not; the engine's level a signalling NaN (kept and put back quiet); the near
    // distance (swept: the level computed past either end).
    Diff::new(entry!(0x00b0_8200, speedtree::compute_lod_level(Ptr<_>)))
        .trees(0x00b0_8200)
        .inputs(&[
            Input::Flag,
            Input::Of(&[HALF, 0x7f80_0001]),
            Input::F32Swept(ONE),
        ])
        .setup(|e, case| {
            tree_world(e);
            let engine = tree_engine(e, 0x4120_0000, bits(case, 2), 1, 1);
            e.mem.set_u32(engine + 0x14, case.word(1));
            let tree = speed_tree(e, engine, case.word(0) != 0, 0, ONE);
            vec![tree]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_compute_lod() {
    // The engine's position against the camera at (1, 2, 0.5): any floats in x and y (the distance's
    // sum a NaN or an infinity), or the camera's own position (a sum of 0, the root's bias alone);
    // the far and near distances, near 2 or equal to far's 10 (a zero denominator, an infinite
    // quotient).
    Diff::new(entry!(0x00b2_bd40, speedtree::compute_lod(Ptr<_>) -> f32))
        .trees(0x00b2_bd40)
        .inputs(&[
            Input::F32,
            Input::F32Swept(ONE),
            Input::F32Swept(0x4120_0000),
            Input::Of(&[TWO, 0x4120_0000]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            tree_world(e);
            let engine = tree_engine(e, bits(case, 2), case.word(3), 1, 1);
            let position = if case.word(4) == 1 {
                [ONE, TWO, HALF]
            } else {
                [bits(case, 0), bits(case, 1), MINUS_ONE]
            };
            words(e, engine + 4, &position);
            vec![engine]
        })
        .run()
        .assert_same();
}

#[test]
fn speedtree_distance() {
    // Any floats on both sides of each axis.
    Diff::new(entry!(
        0x00b0_4d40,
        speedtree::distance(Ptr<_>, Ptr<_>) -> f32
    ))
    .trees(0x00b0_4d40)
    .inputs(&[
        Input::F32,
        Input::F32Swept(ONE),
        Input::F32Swept(TWO),
        Input::F32Swept(HALF),
        Input::F32Swept(MINUS_ONE),
        Input::F32Swept(THIRD),
    ])
    .setup(|e, case| {
        tree_world(e);
        let a = point(e, case, 0);
        let b = point(e, case, 3);
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_discrete_branch_lod_level() {
    // The level any float or exactly -1 (the tree's own, here instance data's); the branch count
    // (0, 1, 3, a large one); `_ftol2`'s answer equal to the count (level 0).
    Diff::new(entry!(
        0x00b0_8530,
        speedtree::discrete_branch_lod_level(Ptr<_>, f32) -> u16
    ))
    .trees(0x00b0_8530)
    .inputs(&[
        Input::F32,
        Input::Of(&[3, 0, 1, 0x7fff, 0xffff]),
        Input::Of(&[THIRD, MINUS_ONE, 0x7f80_0001]),
    ])
    .setup(|e, case| {
        tree_world(e);
        let engine = tree_engine(e, TWO, ONE, case.word(1), 1);
        let tree = speed_tree(e, engine, true, 0, case.word(2));
        vec![tree, bits(case, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_discrete_branch_lod_level_sentinel() {
    // Exactly -1 (and its neighbours): the tree's own level, from instance data or the engine.
    Diff::new(entry!(
        0x00b0_8530,
        speedtree::discrete_branch_lod_level(Ptr<_>, f32) -> u16
    ))
    .trees(0x00b0_8530)
    .inputs(&[
        Input::Of(&[MINUS_ONE, 0xbf80_0001, 0, ONE]),
        Input::Flag,
        Input::Of(&[THIRD, 0, ONE, 0x7f80_0001]),
    ])
    .setup(|e, case| {
        tree_world(e);
        let engine = tree_engine(e, TWO, ONE, 3, 1);
        e.mem.set_u32(engine + 0x14, case.word(2));
        let tree = speed_tree(e, engine, case.word(1) != 0, 0, case.word(2));
        vec![tree, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn speedtree_counts_and_parent() {
    let check = |d: Diff| {
        d.inputs(&[Input::Flag, Input::Of(&[0x1234, 0])])
            .setup(|e, case| {
                tree_world(e);
                let engine = tree_engine(e, TWO, ONE, 5, 7);
                let tree = speed_tree(e, engine, case.word(0) != 0, case.word(1), HALF);
                vec![tree]
            })
    };
    Diff::new(entry!(
        0x00b0_86f0,
        speedtree::branch_lod_levels(Ptr<_>) -> u16
    ))
    .trees(0x00b0_86f0)
    .then(check)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b0_8710,
        speedtree::leaf_lod_levels(Ptr<_>) -> u16
    ))
    .trees(0x00b0_8710)
    .then(check)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b0_51e0,
        speedtree::instance_parent(Ptr<_>) -> Ptr<_>
    ))
    .trees(0x00b0_51e0)
    .then(check)
    .run()
    .assert_same();
}

#[test]
fn speedtree_geometry_record() {
    // Each constructor and destructor on a block of marked words (every word it leaves shows).
    let check = |d: Diff| {
        d.setup(|e, _| {
            tree_world(e);
            let record = e.mem.alloc(0x140);
            for i in 0..0x50 {
                e.mem.set_u32(record + 4 * i, 0xa5a5_0000 + i);
            }
            vec![record]
        })
    };
    Diff::new(entry!(
        0x00b0_29f0,
        speedtree::geometry_new(Ptr<_>) -> Ptr<_>
    ))
    .trees(0x00b0_29f0)
    .then(check)
    .run()
    .assert_same();
    Diff::new(entry!(0x00b0_2ac0, speedtree::geometry_drop(Ptr<_>)))
        .trees(0x00b0_2ac0)
        .then(check)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b0_2b70,
        speedtree::indexed_new(Ptr<_>) -> Ptr<_>
    ))
    .trees(0x00b0_2b70)
    .then(check)
    .run()
    .assert_same();
    Diff::new(entry!(0x00b0_2c90, speedtree::leaf_new(Ptr<_>) -> Ptr<_>))
        .trees(0x00b0_2c90)
        .then(check)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b0_2dc0,
        speedtree::billboard_new(Ptr<_>) -> Ptr<_>
    ))
    .trees(0x00b0_2dc0)
    .then(check)
    .run()
    .assert_same();
    Diff::new(entry!(0x00b0_2e00, speedtree::billboard_drop(Ptr<_>)))
        .trees(0x00b0_2e00)
        .then(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_2d40, speedtree::leaf_drop(Ptr<_>)))
        .trees(0x00b0_2d40)
        .then(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_2c10, speedtree::indexed_drop(Ptr<_>)))
        .trees(0x00b0_2c10)
        .then(check)
        .run()
        .assert_same();
}

#[test]
fn speedtree_leaf_angles() {
    // The angles or none; the data's table or none; the count (0, a few, the table's length, past it).
    Diff::new(entry!(
        0x00bb_39e0,
        speedtree::set_leaf_angles(Ptr<_>, u32, u32)
    ))
    .trees(0x00bb_39e0)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[5, 0, 0xbf, 0xc0, 0xc1, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        tree_world(e);
        let model = tree_model(e, 0, true);
        let data = e.mem.u32(model + 0x20);
        if case.word(1) == 0 {
            e.mem.set_u32(data + 8, 0);
        }
        let angles = if case.word(0) != 0 {
            let a = e.mem.alloc(0x400);
            for i in 0..0x100 {
                e.mem.set_u32(a + 4 * i, 0x3d00_0000 + i);
            }
            a
        } else {
            0
        };
        vec![data, angles, case.word(2)]
    })
    .run()
    .assert_same();
}

/// The bodies this batch runs or answers in place, with their sizes in bytes (Ghidra): the scene
/// family's tree and SpeedTree members, the culling family's `BSTreeNode::OnVisible`, and the other
/// families' or translated bodies the trees answer in place (the model getter, the world
/// translation, the alpha byte, the update camera, the settings' readers, the point leaf, an
/// instance's tree).
const TREE_BODIES: [(u32, u32); 57] = [
    (0x0066_c070, 0xe7),
    (0x0066_bf80, 0xe7),
    (0x0066_c160, 0x7c7),
    (0x0066_c930, 0x8a),
    (0x0066_c9c0, 0x3a),
    (0x0066_ca00, 0x45),
    (0x0066_d7c0, 0xb3),
    (0x0066_bf50, 0x25),
    (0x0066_9a10, 0x599),
    (0x008d_83e0, 0x19),
    (0x0066_b5c0, 0x15),
    (0x0066_b5e0, 0x15),
    (0x0066_b600, 0x15),
    (0x0066_b7d0, 0x66),
    (0x0066_b840, 0x66),
    (0x0066_bc40, 0x43),
    (0x0066_bc90, 0x43),
    (0x0066_bce0, 0x43),
    (0x0066_bd30, 0x75),
    (0x0066_bdb0, 0x75),
    (0x0066_be30, 0x8f),
    (0x0045_bb80, 0x13),
    (0x0094_db80, 0x16),
    (0x0055_2380, 0xa),
    (0x0040_8d60, 0x35),
    (0x0040_3e20, 0x36),
    (0x0043_d4d0, 0x38),
    (0x00b0_51e0, 0x2b),
    (0x0066_ca50, 0xee),
    (0x0066_9990, 0x34),
    (0x0066_99d0, 0x34),
    (0x0066_9fb0, 0x12),
    (0x0054_ee20, 0x39),
    (0x0051_d740, 0x11),
    (0x0066_4840, 0x25),
    (0x005b_9790, 0x39),
    (0x0045_0f90, 0x1c),
    (0x0043_b370, 0x37),
    (0x00b0_65e0, 0x71),
    (0x00b0_8480, 0x66),
    (0x00b0_8440, 0x3b),
    (0x00b0_8200, 0x23d),
    (0x00b2_bd40, 0x80),
    (0x00b0_4d40, 0x70),
    (0x00b0_8530, 0x6a),
    (0x00b0_86f0, 0x1c),
    (0x00b0_8710, 0x1f),
    (0x00b0_29f0, 0xc8),
    (0x00b0_2ac0, 0xad),
    (0x00b0_2b70, 0x97),
    (0x00b0_2c90, 0xa1),
    (0x00b0_2dc0, 0x3d),
    (0x00b0_2e00, 0x1f),
    (0x00b0_2d40, 0x79),
    (0x00b0_2c10, 0x79),
    (0x00bb_39e0, 0x65),
    (0x0068_15c0, 0xe),
];

/// None of those bodies, nor any member of the scene family, is one an extender wraps or patches
/// (`all_wraps`, `all_sites`) or one a fix or plugin registers over (`overridable.tsv`): a direct
/// call or an answer in place would skip what the game expects to run.
#[test]
fn trees_direct_bodies_are_not_wrapped() {
    use engine_core::extend::{all_sites, all_wraps};
    let wrapped: Vec<u32> = all_wraps().map(|w| w.addr).collect();
    let sites: Vec<u32> = all_sites().map(|s| s.addr).collect();
    let overridable: Vec<u32> = include_str!("../../../engine-core/data/overridable.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter_map(|l| u32::from_str_radix(l.split('\t').next().unwrap_or_default(), 16).ok())
        .collect();
    for (a, _) in (engine_typed::scene::SCENE.funcs)() {
        assert!(!wrapped.contains(&a), "{a:08x} is wrapped");
        assert!(!overridable.contains(&a), "{a:08x} is overridable");
    }
    for (body, size) in TREE_BODIES {
        let inside = |x: u32| (body..body + size).contains(&x);
        assert!(!wrapped.iter().any(|&w| inside(w)), "{body:08x} is wrapped");
        assert!(!sites.iter().any(|&s| inside(s)), "{body:08x} holds a site");
        assert!(
            !overridable.iter().any(|&o| inside(o)),
            "{body:08x} is overridable"
        );
    }
}

/// The model map base's destructor: a map of no buckets with no table, and of four with a table
/// of empty buckets that the translated `00438af0` walks; the free (`00aa10f0`) is logged by its
/// words.
#[test]
fn trees_model_map_base_drop() {
    Diff::new(entry!(0x0066_6020, trees::model_map_base_drop(Ptr<_>)))
        .family(&engine_typed::scene::SCENE)
        .inputs(&[Input::Of(&[0, 4])])
        .setup(|e, case| {
            e.register(0x00aa_10f0, |_, _| Ret::default());
            let map = e.mem.alloc(0x10);
            e.mem.set_u32(map, 0x0106_6434);
            e.mem.set_u32(map + 4, case.word(0));
            e.mem.set_u32(map + 0xc, case.word(0));
            let table = if case.word(0) == 0 {
                0
            } else {
                let table = e.mem.alloc(0x10);
                for k in 0..4 {
                    e.mem.set_u32(table + 4 * k, 0);
                }
                table
            };
            e.mem.set_u32(map + 8, table);
            vec![map]
        })
        .run()
        .assert_same();
}
