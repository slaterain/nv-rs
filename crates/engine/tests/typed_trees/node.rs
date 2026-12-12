//! `BSTreeNode`, and the world the tests of the tree node share.

use super::*;
use engine_core::typed::diff::{cases, Case, MAIN_THREAD, OTHER_THREADS};
use engine_core::x87;
use engine_typed::scene::tree_node;
use engine_typed::{ai, ai_queries, cell_refs, pathing, setup};

pub(super) const NODE_VTABLE: u32 = 0x0106_68e4;
pub(super) const NODE_SIZE: u32 = 0xf8;
pub(super) const NI_NODE_VTABLE: u32 = 0x0109_b5ac;
/// `BSTreeNode`'s members after `BSFadeNode`'s.
pub(super) const MODEL: u32 = 0xe4;
const BRANCH_LEVELS: u32 = 0xe8;
const LEAF_LEVELS: u32 = 0xec;
const BILLBOARD: u32 = 0xf0;
/// `NiNode`'s child array: its block, capacity and used size.
const CHILDREN_BASE: u32 = 0xa0;
const CHILDREN_CAPACITY: u32 = 0xa4;
const CHILDREN_SIZE: u32 = 0xa6;
/// `NiNode::AttachChild` and `NiNode::DetachChild`.
const SLOT_ATTACH_CHILD: u32 = 0xdc;
const SLOT_DETACH_CHILD: u32 = 0xe8;

/// `bhkCollisionObject`'s vtable and the slot of `SetSceneNode`.
const COLLISION_VTABLE: u32 = 0x0103_046c;
const SLOT_SET_SCENE_NODE: u32 = 0x8c;

const TREE_MANAGER: u32 = 0x011d_5c48;
const ALLOCATE: u32 = 0x00aa_3e40;

/// The constants the trees' code reads, with the exe's values.
const DOUBLES: &[(u32, f64)] = &[
    (0x0101_1588, 0.5),
    (0x0101_1590, 2.0),
    (0x0101_2060, 0.0),
    (0x0101_2070, 1.0),
    (0x0101_7a40, 100.0),
    (0x0102_40c0, 64.0),
    (0x0102_90b0, 0.25),
    (0x0106_6808, 90.0),
];
const MINUS_HALF_PI: u32 = 0x0101_6b78;

pub(super) trait Nodes {
    /// The families the tree node's code reaches.
    fn nodes(self) -> Diff;
    /// The words of calls that point to locals, each with how much the callee finds there
    /// ([`Diff::local_at`]).
    fn locals(self, words: &[(u32, usize, u32)]) -> Diff;
}

impl Nodes for Diff {
    fn nodes(self) -> Diff {
        self.trees()
            .family(&pathing::PATHING)
            .family(&ai::AI)
            .family(&ai_queries::AI_QUERIES)
            .family(&cell_refs::CELL_REFS)
            .family(&setup::SETUP)
    }

    fn locals(self, words: &[(u32, usize, u32)]) -> Diff {
        words.iter().fold(self, |diff, &(callee, word, size)| {
            diff.local_at(callee, word, size)
        })
    }
}

/// The tree world with the read-only data, the tree manager and the node's vtable.
pub(super) fn node_world(e: &mut Engine) {
    world(e);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0102_4000,
        0x0102_9000,
        0x0103_0000,
        0x0106_6000,
        0x0109_b000,
        0x010c_7000,
        0x011c_3000,
        0x011c_5000,
        0x011f_4000,
        0x0126_8000,
    ] {
        e.map(page, 0x1000);
    }
    for &(at, value) in DOUBLES {
        e.mem.write(at, &value.to_le_bytes());
    }
    e.mem.set_u32(MINUS_HALF_PI, 0xbfc9_0fdb);
    let manager = dirty(e, 0x40);
    let flags = counted(e, 5);
    e.mem.set_u32(manager + 0x10, flags);
    e.mem.set_u32(TREE_MANAGER, manager);
}

/// Registers stand-ins that only log their words: one per address and count of words.
pub(super) fn logging(e: &mut Engine, stand_ins: &[(u32, usize)]) {
    for &(at, words) in stand_ins {
        stand_in(e, at, words, |_, _| Ret::default());
    }
}

/// The first of the addresses the slots' stand-ins get.
const SLOT_BODIES: u32 = 0x00ff_6000;

/// A stand-in of its own in slot `slot` of the vtable at `vtable`.
pub(super) fn slot(
    e: &mut Engine,
    (vtable, slot): (u32, u32),
    words: usize,
    answer: impl Fn(&mut Engine, &[u32]) -> Ret + Send + Sync + 'static,
) {
    let body = (SLOT_BODIES..).find(|&at| !e.is_registered(at)).unwrap();
    e.mem.set_u32(vtable + slot, body);
    stand_in(e, body, words, answer);
}

/// Makes the `nth` allocation of either allocator fail (counted from 1, none for 0).
pub(super) fn fail_allocation(e: &mut Engine, nth: u32) {
    let made = e.mem.alloc(4);
    let answer = move |e: &mut Engine, size: u32| {
        let n = e.mem.u32(made) + 1;
        e.mem.set_u32(made, n);
        if n == nth {
            Ret::default()
        } else {
            dirty(e, size).into_ret()
        }
    };
    stand_in(e, ALLOCATE, 2, move |e, a| answer(e, a[1]));
    crate::ni_allocate(e, answer);
}

/// What the stand-in at `at` logged.
pub(super) fn logged(e: &Engine, at: u32) -> Vec<u32> {
    (0..e.mem.u32(LOG))
        .filter(|i| e.mem.u32(LOG + 4 + 8 * i) == at)
        .map(|i| e.mem.u32(LOG + 8 + 8 * i))
        .collect()
}

/// A branch and how to tell from the engine after the call that the translation took it.
pub(super) type Branch = (&'static str, fn(&Engine) -> bool);

/// Runs the translation over a comparison's own cases but those that stop: each branch has to be
/// taken by one.
pub(super) fn reaches(
    at: u32,
    inputs: &[Input],
    setup: impl Fn(&mut Engine, &Case) -> Vec<u32>,
    stops: impl Fn(&Case) -> bool,
    branches: &[Branch],
) {
    let mut taken = vec![0; branches.len()];
    for case in cases(inputs, 512).iter().filter(|case| !stops(case)) {
        let mut e = Engine::new_untyped_for_test();
        let words = setup(&mut e, case);
        e.call(at, &words);
        for (n, (_, is_taken)) in taken.iter_mut().zip(branches) {
            *n += u32::from(is_taken(&e));
        }
    }
    for ((name, _), n) in branches.iter().zip(&taken) {
        assert!(*n > 0, "{at:08x}: no case takes \"{name}\": {taken:?}");
    }
}

/// Runs the translation over the cases in both threads' precisions: one has to log something else.
pub(super) fn rounds_by_thread(
    at: u32,
    inputs: &[Input],
    setup: impl Fn(&mut Engine, &Case) -> Vec<u32>,
) {
    let log = |case: &Case, control_word: u16| {
        let mut e = Engine::new_untyped_for_test();
        let words = setup(&mut e, case);
        x87::set_control_word(control_word);
        e.call(at, &words);
        x87::set_control_word(x87::DEFAULT_CONTROL_WORD);
        e.mem.bytes(LOG, LOG_SIZE)
    };
    assert!(
        cases(inputs, 512)
            .iter()
            .any(|case| log(case, MAIN_THREAD) != log(case, OTHER_THREADS)),
        "{at:08x}: both precisions give the same"
    );
}

/// A `BSTreeModel` with `references`, its SpeedTree with these level counts, and the body `body`.
pub(super) fn model(e: &mut Engine, references: u32, levels: [u16; 2], body: u32) -> u32 {
    let engine = dirty(e, 0x100);
    e.mem.set_u16(engine + 0x78, levels[0]);
    e.mem.set_u16(engine + 0xd8, levels[1]);
    let tree = dirty(e, 0xa0);
    e.mem.set_u32(tree, engine);
    let model = dirty(e, 0x50);
    let object = counted(e, references);
    for offset in [0, 4] {
        let word = e.mem.u32(object + offset);
        e.mem.set_u32(model + offset, word);
    }
    e.mem.set_u32(model + 0xc, tree);
    e.mem.set_u32(model + 0x38, body);
    model
}

/// A node with this model, without levels or a billboard.
pub(super) fn node(e: &mut Engine, model: u32) -> u32 {
    let node = dirty(e, NODE_SIZE);
    e.mem.set_u32(node, NODE_VTABLE);
    e.mem.set_u32(node + MODEL, model);
    for at in [BRANCH_LEVELS, LEAF_LEVELS, BILLBOARD] {
        e.mem.set_u32(node + at, 0);
    }
    node
}

/// Counted pointers behind their count, each to an object with that many references, null for 0.
fn level_array(e: &mut Engine, references: &[u32]) -> u32 {
    let count = references.len() as u32;
    let block = dirty(e, 4 * count + 8);
    e.mem.set_u32(block, count);
    for (at, &references) in (block + 4..).step_by(4).zip(references) {
        let object = maybe_counted(e, references);
        e.mem.set_u32(at, object);
    }
    block + 4
}

fn maybe_counted(e: &mut Engine, references: u32) -> u32 {
    if references == 0 {
        0
    } else {
        counted(e, references)
    }
}

/// What `BSTreeNode`'s constructor calls.
pub(super) fn construct_world(e: &mut Engine) {
    logging(
        e,
        &[
            (0x00b4_dec0, 2),
            (0x0049_02f0, 2),
            (0x0051_d000, 2),
            (0x0064_04b0, 5),
            (0x00a5_bca0, 2),
            (0x00c6_b980, 2),
            (0x004a_ff00, 3),
        ],
    );
    e.mem.set_u32(NODE_VTABLE + 0xf4, 0x00a5_ee30);
    // `BSFadeNode`'s constructor leaves room for four children.
    stand_in(e, 0x00b4_e150, 1, |e, a| {
        let children = e.mem.alloc(0x10);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 0x18, 0);
        e.mem.set_u32(a[0] + CHILDREN_BASE, children);
        e.mem.set_u16(a[0] + CHILDREN_CAPACITY, 4);
        e.mem.set_u16(a[0] + CHILDREN_SIZE, 0);
        a[0].into_ret()
    });
    // `NiObjectNET`'s constructor.
    stand_in(e, 0x00a5_c200, 1, |e, a| {
        e.mem.set_u32(a[0] + 4, 0);
        a[0].into_ret()
    });
    // `NiBillboardNode`'s answers another address than the block's, of an object without a parent.
    stand_in(e, 0x0051_cf00, 1, |e, a| {
        let node = a[0] + 0x20;
        e.mem.set_u32(node, NI_NODE_VTABLE);
        e.mem.set_u32(node + 4, 0);
        e.mem.set_u32(node + 0x18, 0);
        node.into_ret()
    });
    // `NiTArray::SetAt` (the scene family's) runs, its empty pointer already made (`011c5f38`, its
    // guard's bit 0 set); the pointer test it calls (`00631820`) stands in: whether two differ.
    e.map(0x011c_5000, 0x1000);
    e.mem.set_u32(0x011c_5f38, 0);
    e.mem.set_u32(0x011c_5f3c, 1);
    stand_in(e, 0x0063_1820, 0, |e, a| {
        u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])).into_ret()
    });
    // The vector iterator leaves objects on their last reference, which the node then drops.
    stand_in(e, 0x00ec_782f, 5, |e, a| {
        for i in 0..a[2] {
            let object = counted(e, 1 + i % 2);
            e.mem.set_u32(a[0] + 4 * i, object);
        }
        Ret::default()
    });
}

/// The branch and leaf level counts, whose body the tree takes (0 none, 1 the model's, 2 the given
/// one, 3 the model's, which changes meanwhile), and which allocation fails.
const CONSTRUCT: &[Input] = &[
    Input::Of(&[3, 0, 1]),
    Input::Of(&[2, 0, 1]),
    Input::Of(&[1, 0, 2, 3]),
    Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
];
const MODEL_BODY: u32 = 0x1234_5670;
const OTHER_BODY: u32 = 0x1234_5680;
const GIVEN_BODY: u32 = 0x1234_5690;

fn construct_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    node_world(e);
    construct_world(e);
    fail_allocation(e, case.word(3));
    let body = case.word(2);
    let model_body = if body == 0 { 0 } else { MODEL_BODY };
    let levels = [case.word(0) as u16, case.word(1) as u16];
    let model = model(e, 3, levels, model_body);
    stand_in(e, 0x00c6_b910, 1, move |e, a| {
        if body == 3 {
            e.mem.set_u32(model + 0x38, OTHER_BODY);
        }
        (a[0] + 4).into_ret()
    });
    slot(e, (COLLISION_VTABLE, SLOT_SET_SCENE_NODE), 2, |_, _| {
        Ret::default()
    });
    let given = if body == 2 { GIVEN_BODY } else { 0 };
    vec![dirty(e, NODE_SIZE), model, given]
}

/// The exe writes through an array or a collision object it could not allocate.
fn construct_stops(case: &Case) -> bool {
    let arrays = u32::from(case.word(0) != 0) + u32::from(case.word(1) != 0);
    let failing = case.word(3);
    (4..4 + arrays).contains(&failing) || (case.word(2) != 0 && failing == 4 + arrays)
}

#[test]
fn node_construct() {
    Diff::new(entry!(
        0x0066_b120,
        tree_node::construct(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .nodes()
    .inputs(CONSTRUCT)
    .setup(construct_setup)
    .expect_stops(construct_stops)
    .local_at(0x004b_0310, 2, 4)
    .run()
    .assert_same();
}

#[test]
fn node_construct_reaches_every_branch() {
    reaches(
        0x0066_b120,
        CONSTRUCT,
        construct_setup,
        construct_stops,
        &[
            ("two arrays of levels", |e| {
                logged(e, 0x00ec_782f).len() == 10
            }),
            ("no levels", |e| logged(e, 0x00ec_782f).is_empty()),
            ("no billboard node", |e| logged(e, 0x0051_cf00).is_empty()),
            ("one part missing", |e| logged(e, 0x004a_ff00).len() == 3),
            ("no collision", |e| logged(e, 0x00c6_b980).is_empty()),
            ("the model's body", |e| {
                logged(e, 0x00c6_b980).get(1) == Some(&MODEL_BODY)
            }),
            ("the model's new body", |e| {
                logged(e, 0x00c6_b980).get(1) == Some(&OTHER_BODY)
            }),
            ("the given body", |e| {
                logged(e, 0x00c6_b980).get(1) == Some(&GIVEN_BODY)
            }),
            ("an old level dropped", |e| {
                !logged(e, 0x00ff_5000).is_empty()
            }),
        ],
    );
}

#[test]
fn node_rtti() {
    Diff::new(entry!(0x0066_b5b0, tree_node::rtti(Ptr) -> u32))
        .nodes()
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
}

#[test]
fn node_billboard() {
    Diff::new(entry!(0x0066_b620, tree_node::billboard(Ptr<_>) -> u32))
        .nodes()
        .inputs(&[Input::Of(&[0x1234_5678, 0])])
        .setup(|e, case| {
            node_world(e);
            let node = node(e, 0);
            e.mem.set_u32(node + BILLBOARD, case.word(0));
            vec![node]
        })
        .run()
        .assert_same();
}

#[test]
fn node_havok_flags() {
    Diff::new(entry!(0x0066_b660, tree_node::havok_flags() -> u32))
        .nodes()
        .setup(|e, _| {
            node_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

/// The branch and leaf arrays (0 none, 1 and 2 two lengths), and the references to the billboard and
/// to the model (0 for a null pointer).
const DESTRUCT: &[Input] = &[
    Input::Of(&[1, 0, 2]),
    Input::Of(&[2, 0, 1]),
    Input::Of(&[1, 0, 2]),
    Input::Of(&[1, 0, 2]),
];

fn destruct_setup(e: &mut Engine, case: &Case) -> u32 {
    node_world(e);
    logging(e, &[(0x00b4_e1e0, 1)]);
    let model = maybe_counted(e, case.word(3));
    let node = node(e, model);
    for (i, levels) in [BRANCH_LEVELS, LEAF_LEVELS].into_iter().enumerate() {
        let array = match case.word(i) {
            0 => 0,
            1 => level_array(e, &[1]),
            _ => level_array(e, &[1, 0, 2]),
        };
        e.mem.set_u32(node + levels, array);
    }
    let billboard = maybe_counted(e, case.word(2));
    e.mem.set_u32(node + BILLBOARD, billboard);
    e.mem.set_u32(node, 0x1234_5678);
    node
}

#[test]
fn node_destruct() {
    Diff::new(entry!(0x0066_b6c0, tree_node::destruct(Ptr<_>)))
        .nodes()
        .inputs(DESTRUCT)
        .setup(|e, case| vec![destruct_setup(e, case)])
        .run()
        .assert_same();
}

#[test]
fn node_delete() {
    let mut inputs = DESTRUCT.to_vec();
    inputs.push(Input::Of(&[0, 1, 2, 3, 0x100]));
    Diff::new(entry!(
        0x0066_b680,
        tree_node::delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .nodes()
    .inputs(&inputs)
    .setup(|e, case| vec![destruct_setup(e, case), case.word(4)])
    .run()
    .assert_same();
}

/// The level, the model (1 with the levels, 0 null, 2 without a SpeedTree), whether the node has the
/// array, the geometry (1 another, 0 null, 2 the one the level has), the references to the geometry
/// the level has, whether the part has a node, and whether a child's change moves the array.
const ADD_LEVEL: &[Input] = &[
    Input::Of(&[1, 0, 2, 0xffff, 0x7001_0001]),
    Input::Of(&[1, 0, 2]),
    Input::Flag,
    Input::Of(&[1, 0, 2]),
    Input::Of(&[1, 0, 2]),
    Input::Flag,
    Input::Flag,
];

/// The parent of a part: what it does to its children moves the node's pointer at `moved` on to the
/// next of `targets`.
fn part_node(e: &mut Engine, moved: u32, targets: [u32; 2]) -> u32 {
    let vtable = e.mem.alloc(0x100);
    for (at, words, target) in [
        (SLOT_DETACH_CHILD, 2, targets[0]),
        (SLOT_ATTACH_CHILD, 3, targets[1]),
    ] {
        slot(e, (vtable, at), words, move |e, _| {
            if target != 0 {
                e.mem.set_u32(moved, target);
            }
            Ret::default()
        });
    }
    let parent = dirty(e, 0x20);
    e.mem.set_u32(parent, vtable);
    parent
}

/// The two parts differ in their array and in the slot that answers their node.
fn add_level_setup(e: &mut Engine, case: &Case, levels: u32, parent_slot: u32) -> Vec<u32> {
    const COUNTS: [u16; 2] = [2, 3];
    node_world(e);
    logging(e, &[(0x0040_37b0, 0), (0x0040_37d0, 0)]);
    let model = match case.word(1) {
        0 => 0,
        kind => {
            let model = model(e, 2, COUNTS, 0);
            if kind == 2 {
                e.mem.set_u32(model + 0xc, 0);
            }
            model
        }
    };
    let node = node(e, model);
    let held = case.word(4);
    let array = level_array(e, &[2, held, held, 1]);
    if case.word(2) != 0 {
        e.mem.set_u32(node + levels, array);
    }
    let geometry = match case.word(3) {
        0 => 0,
        1 => counted(e, 1),
        _ => e.mem.u32(array + 4 * (case.word(0) & 3)),
    };
    let targets = if case.word(6) == 0 {
        [0; 2]
    } else {
        [0; 2].map(|_| level_array(e, &[1, 1, 1, 1]))
    };
    let parent = if case.word(5) == 0 {
        0
    } else {
        part_node(e, node + levels, targets)
    };
    for at in [0x104, 0x108, 0x10c] {
        let answer = if at == parent_slot { parent } else { 0 };
        slot(e, (NODE_VTABLE, at), 1, move |_, _| answer.into_ret());
    }
    vec![node, case.word(0), geometry]
}

#[test]
fn node_add_branch_level() {
    Diff::new(entry!(
        0x0066_b8b0,
        tree_node::add_branch_level(Ptr<_>, u16, u32) -> bool
    ))
    .nodes()
    .inputs(ADD_LEVEL)
    .setup(|e, case| add_level_setup(e, case, BRANCH_LEVELS, 0x104))
    .run()
    .assert_same();
}

#[test]
fn node_add_leaf_level() {
    Diff::new(entry!(
        0x0066_ba30,
        tree_node::add_leaf_level(Ptr<_>, u16, u32) -> bool
    ))
    .nodes()
    .inputs(ADD_LEVEL)
    .setup(|e, case| add_level_setup(e, case, LEAF_LEVELS, 0x108))
    .run()
    .assert_same();
}

/// The billboard (1 another, 0 null, 2 the node's own), the references to the node's own, whether the
/// part has a node, and whether a child's change puts another billboard into the node.
const SET_BILLBOARD: &[Input] = &[
    Input::Of(&[1, 0, 2]),
    Input::Of(&[1, 0, 2]),
    Input::Flag,
    Input::Flag,
];

#[test]
fn node_set_billboard() {
    Diff::new(entry!(0x0066_bbb0, tree_node::set_billboard(Ptr<_>, u32)))
        .nodes()
        .inputs(SET_BILLBOARD)
        .setup(|e, case| {
            node_world(e);
            let node = node(e, 0);
            let own = maybe_counted(e, case.word(1));
            e.mem.set_u32(node + BILLBOARD, own);
            let billboard = match case.word(0) {
                0 => 0,
                1 => counted(e, 1),
                _ => own,
            };
            let targets = if case.word(3) == 0 {
                [0; 2]
            } else {
                [0; 2].map(|_| counted(e, 1))
            };
            let parent = if case.word(2) == 0 {
                0
            } else {
                part_node(e, node + BILLBOARD, targets)
            };
            for at in [0x104, 0x108, 0x10c] {
                let answer = if at == 0x10c { parent } else { 0 };
                slot(e, (NODE_VTABLE, at), 1, move |_, _| answer.into_ret());
            }
            vec![node, billboard]
        })
        .run()
        .assert_same();
}

/// An object with a list of properties of these kinds.
fn with_properties(e: &mut Engine, kinds: &[u32]) -> (u32, Vec<u32>) {
    let object = dirty(e, 0x40);
    let mut properties = Vec::new();
    let mut next = 0;
    for &kind in kinds.iter().rev() {
        let vtable = e.mem.alloc(0x90);
        slot(e, (vtable, 0x8c), 1, move |_, _| kind.into_ret());
        let property = dirty(e, 0x10);
        e.mem.set_u32(property, vtable);
        let item = dirty(e, 0xc);
        e.mem.set_u32(item, next);
        e.mem.set_u32(item + 8, property);
        next = item;
        properties.insert(0, property);
    }
    e.mem.set_u32(object + 0x24, next);
    (object, properties)
}

/// Whether the node has a billboard, the billboard's properties (0 none, 1 two others, 2 with a
/// texturing one), the property to set (0 null, 1 another, 2 the billboard's own), and whether the
/// removal of the old one puts another billboard into the node.
const SET_PROPERTY: &[Input] = &[
    Input::Flag,
    Input::Of(&[2, 0, 1]),
    Input::Of(&[1, 0, 2]),
    Input::Flag,
];

#[test]
fn node_set_billboard_property() {
    const REMOVE_PROPERTY: u32 = 0x00a5_b230;
    Diff::new(entry!(
        0x0066_bec0,
        tree_node::set_billboard_property(Ptr<_>, u32) -> bool
    ))
    .nodes()
    .inputs(SET_PROPERTY)
    .setup(|e, case| {
        node_world(e);
        logging(e, &[(0x0043_9410, 2)]);
        let node = node(e, 0);
        let kinds: &[u32] = match case.word(1) {
            0 => &[],
            1 => &[0, 3],
            _ => &[3, 5, 5],
        };
        let (billboard, properties) = with_properties(e, kinds);
        if case.word(0) != 0 {
            e.mem.set_u32(node + BILLBOARD, billboard);
        }
        let property = match case.word(2) {
            0 => 0,
            1 => 0x1234_5678,
            _ => properties.get(1).copied().unwrap_or(0x1234_5688),
        };
        let moves = case.word(3) != 0;
        stand_in(e, REMOVE_PROPERTY, 2, move |e, a| {
            if moves {
                e.mem.set_u32(node + BILLBOARD, a[0] + 0x10);
            }
            Ret::default()
        });
        vec![node, property]
    })
    .run()
    .assert_same();
}

/// The model (0 null, else its type), which allocation fails, and whether the model changes: after
/// which string.
const VIEWER_STRINGS: &[Input] = &[
    Input::Of(&[1, 0, 2, 3]),
    Input::Of(&[0, 1, 2]),
    Input::Of(&[0, 1, 2, 3]),
];

fn viewer_strings_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    node_world(e);
    fail_allocation(e, case.word(1));
    logging(e, &[(0x00a5_ea70, 2)]);
    stand_in(e, 0x00a7_d330, 1, |_, a| (a[0] + 0x1000).into_ret());
    // The formats at `01066f0c` to `01066f40`, as the exe has them.
    crt_printf(
        e,
        &[
            (0x0106_6f0c, b"-No Model-"),
            (0x0106_6f18, b"Seed = %d"),
            (0x0106_6f24, b"Type = Base"),
            (0x0106_6f30, b"Type = Instance"),
            // The class name the stand-in at `00a7d330` answers for `01066f40`.
            (0x0106_7f40, b"BSTreeNode"),
        ],
    );
    let mut models = [0; 2];
    if case.word(0) != 0 {
        for (i, (at, kind)) in models.iter_mut().zip([case.word(0), 2]).enumerate() {
            *at = model(e, 2, [1, 1], 0);
            e.mem.set_u32(*at + 8, kind);
            e.mem.set_u32(*at + 0x40, 0x8765_4321 + i as u32);
        }
    }
    let node = node(e, models[0]);
    let changes = case.word(2);
    let added = e.mem.alloc(4);
    stand_in(e, 0x0096_a610, 1, move |e, a| {
        let string = e.mem.u32(a[1]);
        log(e, 0x0096_a610, string);
        let n = e.mem.u32(added) + 1;
        e.mem.set_u32(added, n);
        if n == changes {
            e.mem.set_u32(node + MODEL, models[1]);
        }
        Ret::default()
    });
    vec![node, STRINGS]
}

#[test]
fn node_viewer_strings() {
    Diff::new(entry!(0x0066_d880, tree_node::viewer_strings(Ptr<_>, u32)))
        .nodes()
        .inputs(VIEWER_STRINGS)
        .setup(viewer_strings_setup)
        .local_at(0x0096_a610, 1, 4)
        .run()
        .assert_same();
}

#[test]
fn node_levels_and_strings_reach_every_branch() {
    reaches(
        0x0066_b8b0,
        ADD_LEVEL,
        |e, case| add_level_setup(e, case, BRANCH_LEVELS, 0x104),
        |_| false,
        &[
            ("no such level", |e| logged_by_slots(e) == 0),
            ("no node for the part", |e| logged_by_slots(e) == 1),
            ("the first geometry of a level", |e| logged_by_slots(e) == 4),
            ("another geometry of a level", |e| logged_by_slots(e) == 6),
        ],
    );
    reaches(
        0x0066_d880,
        VIEWER_STRINGS,
        viewer_strings_setup,
        |_| false,
        &[
            ("no model", |e| {
                added_lines(e).contains(&b"-No Model-".to_vec())
            }),
            ("an instance", |e| {
                added_lines(e).contains(&b"Type = Instance".to_vec())
            }),
            ("a base", |e| {
                added_lines(e).contains(&b"Type = Base".to_vec())
            }),
            ("the seed of another model", |e| {
                added_lines(e).contains(&format!("Seed = {}", 0x8765_4322u32 as i32).into_bytes())
            }),
            ("a failed allocation", |e| {
                logged(e, ADD_STRING).contains(&0)
            }),
        ],
    );
}

/// The viewer strings' add (`0096a610`), whose stand-in logs each line it is handed.
const ADD_STRING: u32 = 0x0096_a610;

/// The list the viewer strings are added to, which the add's stand-in logs first.
const STRINGS: u32 = 0x1234_5678;

/// The texts of the lines the viewer strings added (a failed allocation's null line left out).
fn added_lines(e: &Engine) -> Vec<Vec<u8>> {
    logged(e, ADD_STRING)
        .into_iter()
        .filter(|&line| line != 0 && line != STRINGS)
        .map(|line| e.mem.cstr(line))
        .collect()
}

/// How many words the slots' stand-ins logged.
fn logged_by_slots(e: &Engine) -> usize {
    (0..e.mem.u32(LOG))
        .filter(|i| e.mem.u32(LOG + 4 + 8 * i) >= SLOT_BODIES)
        .count()
}
