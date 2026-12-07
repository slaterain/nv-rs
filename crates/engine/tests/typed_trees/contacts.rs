//! What touches a tree's leaves.

use super::leaves::{log_words, ROUNDING_BY_THREAD};
use super::node::*;
use super::*;
use engine_core::typed::diff::Case;
use engine_typed::scene::tree_contacts;

const CONTROLLER_LISTENER: u32 = 0x410;
/// The stand-ins in slots that get a local of the caller's: a controller's
/// `contactPointAddedCallback`, and a motion's `setLinearVelocity` and `setAngularVelocity`.
const CONTACT_ADDED: u32 = 0x00ff_5100;
const SET_LINEAR_VELOCITY: u32 = 0x00ff_5110;
const SET_ANGULAR_VELOCITY: u32 = 0x00ff_5120;

const PLAY_COLLISION_SOUND: u32 = 0x0083_7550;
const RANDOM_INTEGER: u32 = 0x0094_4460;
const GAME_SCALE: u32 = 0x011c_3d18;
const PHANTOM_RTTI: u32 = 0x0126_8230;

/// The words of calls that point into the frame of the vector's normalisation, with how much the callee
/// finds there (nothing in what it fills).
const VECTOR_LOCALS: &[(u32, usize, u32)] = &[
    (0x0062_b0a0, 0, 0x10),
    (0x0062_b0a0, 1, 0),
    (0x0062_b0a0, 2, 0x10),
    (0x004a_3f10, 0, 0),
    (0x004a_3f10, 1, 0x10),
    (0x0056_1240, 0, 4),
    (0x0056_1240, 1, 0),
];

/// `NiDynamicCast`'s translation runs the cast without a call.
const CAST: &[u32] = &[0x0065_3290];
/// What the natives do in place: an accessor that answers its argument, and `hkVector4`'s copy.
const IN_PLACE: &[u32] = &[0x0068_15c0, 0x004a_3c90];

fn floats(e: &mut Engine, at: u32, words: &[u32]) {
    for (at, &word) in (at..).step_by(4).zip(words) {
        e.mem.set_u32(at, word);
    }
}

fn bits(case: &Case, inputs: impl Iterator<Item = usize>) -> Vec<u32> {
    inputs.map(|i| case.f32(i).to_bits()).collect()
}

#[test]
fn contacts_normalize() {
    Diff::new(entry!(0x0066_c930, tree_contacts::normalize(Ptr)))
        .nodes()
        .locals(VECTOR_LOCALS)
        .ignore_calls(IN_PLACE)
        .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            node_world(e);
            let vector = dirty(e, 0x10);
            floats(e, vector, &bits(case, 0..4));
            vec![vector]
        })
        .run()
        .assert_same();
}

#[test]
fn contacts_set_contact_point() {
    Diff::new(entry!(
        0x0066_c9c0,
        tree_contacts::set_contact_point(Ptr, u32, u32, f32)
    ))
    .nodes()
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .setup(|e, case| {
        node_world(e);
        let vectors = dirty(e, 0x20);
        let [a, b, distance] = [0, 1, 2].map(|i| case.f32(i).to_bits());
        floats(
            e,
            vectors,
            &[
                a,
                0x4000_0001,
                b,
                0x4000_0002,
                b,
                0x4000_0003,
                a,
                0x4000_0004,
            ],
        );
        vec![dirty(e, 0x30), vectors, vectors + 0x10, distance]
    })
    .run()
    .assert_same();
}

/// A character controller whose proxy moves at `velocity`.
fn controller(e: &mut Engine, velocity: &[u32]) -> u32 {
    let proxy = dirty(e, 0x100);
    floats(e, proxy + 0x10, velocity);
    let controller = dirty(e, CONTROLLER_LISTENER + 8);
    let vtable = e.mem.alloc(0x98);
    slot(e, (vtable, 0x94), 1, |_, _| Ret::default());
    e.mem.set_u32(controller, vtable);
    e.mem.set_u32(controller + 8, proxy);
    controller
}

#[test]
fn contacts_character_velocity() {
    Diff::new(entry!(
        0x0066_ca00,
        tree_contacts::character_velocity(Ptr, u32)
    ))
    .nodes()
    .inputs(&[Input::Flag, Input::F32, Input::F32, Input::F32, Input::F32])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        node_world(e);
        e.mem.set_f32(GAME_SCALE, case.f32(4));
        let controller = controller(e, &bits(case, 1..4));
        if case.word(0) == 0 {
            e.mem.set_u32(controller + 8, 0);
        }
        vec![controller, dirty(e, 0x10)]
    })
    .run()
    .assert_same();
}

/// What the leaf node carries.
mod phantom {
    pub const THERE: u32 = 1;
    pub const OF_A_DERIVED_CLASS: u32 = 2;
    pub const OF_ANOTHER_CLASS: u32 = 3;
    pub const NO_LEAF_NODE: u32 = 4;
    pub const NO_COLLISION: u32 = 5;
    pub const NO_OBJECT: u32 = 6;
    pub const IN_NO_WORLD: u32 = 7;
}

/// Gives the node its leaf node with a phantom of this kind, and its collision object so many
/// references. Answers the phantom.
fn leaves(e: &mut Engine, kind: u32, references: u32) -> u32 {
    let vtable = e.mem.alloc(0x98);
    let rtti = if kind == phantom::THERE {
        PHANTOM_RTTI
    } else {
        let rtti = dirty(e, 8);
        let base = if kind == phantom::OF_ANOTHER_CLASS {
            0
        } else {
            PHANTOM_RTTI
        };
        e.mem.set_u32(rtti + 4, base);
        rtti
    };
    slot(e, (vtable, 8), 1, move |_, _| rtti.into_ret());
    let world = if kind == phantom::IN_NO_WORLD {
        0
    } else {
        0x1234_5670
    };
    slot(e, (vtable, 0x94), 1, move |_, _| world.into_ret());
    let object = dirty(e, 0x18);
    e.mem.set_u32(object, vtable);
    let havok_object = dirty(e, 0x80);
    e.mem.set_u32(object + 8, havok_object);

    let collision = counted(e, references);
    let world_object = e.mem.alloc(0x14);
    for at in [0, 4] {
        let word = e.mem.u32(collision + at);
        e.mem.set_u32(world_object + at, word);
    }
    let held = if kind == phantom::NO_OBJECT {
        0
    } else {
        object
    };
    e.mem.set_u32(world_object + 0x10, held);
    let leaf_node = dirty(e, 0x40);
    let held = if kind == phantom::NO_COLLISION {
        0
    } else {
        world_object
    };
    e.mem.set_u32(leaf_node + 0x1c, held);
    let answer = if kind == phantom::NO_LEAF_NODE {
        0
    } else {
        leaf_node
    };
    slot(e, (NODE_VTABLE, 0x108), 1, move |_, _| answer.into_ret());
    object
}

#[test]
fn contacts_leaf_phantom() {
    Diff::new(entry!(
        0x0066_d7c0,
        tree_contacts::leaf_phantom(Ptr<_>) -> u32
    ))
    .nodes()
    .translation_calls_plainly(CAST)
    .inputs(&[Input::Of(&[1, 2, 3, 4, 5, 6]), Input::Of(&[1, 0])])
    .setup(|e, case| {
        node_world(e);
        leaves(e, case.word(0), case.word(1));
        vec![node(e, 0)]
    })
    .run()
    .assert_same();
}

/// What is in the leaves.
#[derive(Clone, Copy, PartialEq)]
enum Hit {
    Character,
    WithoutReference,
    WithoutController,
    Body,
    Neither,
    CharacterAndBody,
}
use Hit::{Body, Character, CharacterAndBody, Neither, WithoutController, WithoutReference};

const HITS: &[&[Hit]] = &[
    &[Body, Character],
    &[Character, Character, Body, Body],
    &[WithoutReference, Neither, WithoutController, Body],
    &[CharacterAndBody],
    &[],
];
/// The word of a collector with a negative count of hits.
const NEGATIVE_COUNT: u32 = 5;

/// The model (1 its own `Update`, 2 another, 0 null), the time, the phantom, what is in the leaves'
/// text ([`TAGS`]), the hits, the roll against the chance, the roll for the new speed, and whether
/// the shapes have a wrapper; then the update interval, three random numbers, a body's velocities
/// and the game's scale.
const UPDATE: &[Input] = &[
    Input::Of(&[2, 1, 0]),
    Input::Of(&[0x41a0_0000, 0, 0x40a0_0000, 0x7fa0_0001]),
    Input::Of(&[1, 2, 3, 4, 5, 6, 7]),
    Input::Of(&[1, 0, 2, 3]),
    Input::Of(&[0, 1, 2, 3, 4, NEGATIVE_COUNT]),
    Input::Of(&[50, 0, 100, 33, 34, 0xffff_ffff]),
    Input::Of(&[33, 0, 7, 100]),
    Input::Flag,
    Input::F32,
    Input::F64,
    Input::F64,
    Input::F64,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
];
/// The tag in the SpeedTree's user data with its digit; the first word of the case finds none.
const TAGS: &[&[u8]] = &[b"~CF?", b"~CF1", b"~CF7", b"~CF\xf5"];
const TIMER: f32 = 10.0;

fn update_fires(case: &Case) -> bool {
    matches!(case.word(1), 0 | 0x41a0_0000)
}

/// The exe reads the SpeedTree of a null model.
fn update_stops(case: &Case) -> bool {
    let phantom = matches!(case.word(2), phantom::THERE | phantom::OF_A_DERIVED_CLASS);
    case.word(0) == 0 && update_fires(case) && phantom
}

/// A rigid body that moves at `linear` and turns at `angular`. It is fixed, so nothing wakes it.
fn body(e: &mut Engine, linear: &[u32], angular: &[u32]) -> u32 {
    let vtable = e.mem.alloc(0x48);
    e.mem.set_u32(vtable + 0x40, SET_LINEAR_VELOCITY);
    e.mem.set_u32(vtable + 0x44, SET_ANGULAR_VELOCITY);
    let body = dirty(e, 0x1d0);
    e.mem.set_u32(body + 0xcc, 0);
    e.mem.set_u32(body + 0xe0, vtable);
    e.mem.set_u8(body + 0xe8, 5);
    floats(e, body + 0x1b0, linear);
    floats(e, body + 0x1c0, angular);
    body
}

/// The collidables of a hit, one for each time the caller asks for the hit: all of them of the same
/// phantom and body, each with a shape and a place of its own.
fn hit(e: &mut Engine, case: &Case, hit: Hit) -> Vec<u32> {
    let reference = dirty(e, 0x80);
    let process = dirty(e, 0x140);
    let process_vtable = e.mem.alloc(0x290);
    e.mem.set_u32(process_vtable + 0x28c, 0x008d_8480);
    e.mem.set_u32(process, process_vtable);
    let controller = controller(e, &[0x4040_0000, 0xc0a0_0001, 0x3f20_0000]);
    let listener_vtable = e.mem.alloc(0xc);
    e.mem.set_u32(listener_vtable + 8, CONTACT_ADDED);
    e.mem
        .set_u32(controller + CONTROLLER_LISTENER, listener_vtable);
    let held = if hit == WithoutController {
        0
    } else {
        controller
    };
    e.mem.set_u32(process + 0x138, held);
    e.mem.set_u32(reference + 0x68, process);

    let phantom = dirty(e, 0x10);
    let held = if hit == WithoutReference {
        0
    } else {
        reference
    };
    e.mem.set_u32(phantom, held);
    let mut linear = bits(case, 12..15);
    let mut angular = bits(case, 15..18);
    linear.push(0);
    angular.push(0);
    let body = body(e, &linear, &angular);

    let phantom = if matches!(hit, Body | Neither) {
        0
    } else {
        phantom
    };
    let body = if matches!(hit, Body | CharacterAndBody) {
        body
    } else {
        0
    };
    (0..4)
        .map(|i| {
            let wrapper = dirty(e, 0x14);
            e.mem.set_u32(wrapper + 0x10, 0xffff_ffe0 | (9 + i));
            let shape = dirty(e, 0x10);
            let held = if case.word(7) == 0 { 0 } else { wrapper };
            e.mem.set_u32(shape + 8, held);
            let transform = dirty(e, 0x40);
            let place = [0x4120_0000, 0xc1c8_0001, 0x7fa0_0003, 0x3f00_0000].map(|word| word + i);
            floats(e, transform + 0x30, &place);
            let collidable = dirty(e, 0x20);
            e.mem.set_u32(collidable, shape);
            e.mem.set_u32(collidable + 8, transform);
            e.mem.set_u32(collidable + 0x18, phantom);
            e.mem.set_u32(collidable + 0x1c, body);
            let entry = dirty(e, 0x10);
            e.mem.set_u32(entry + 8, collidable);
            entry
        })
        .collect()
}

/// The collector and what it finds.
fn collector_world(e: &mut Engine, case: &Case) {
    let count = case.word(4);
    let hits: Vec<Vec<u32>> = HITS
        .get(count as usize)
        .map_or(&[][..], |hits| hits)
        .iter()
        .map(|&kind| hit(e, case, kind))
        .collect();
    let size = if count == NEGATIVE_COUNT {
        u32::MAX
    } else {
        hits.len() as u32
    };
    stand_in(e, 0x0062_d350, 0, |e, a| {
        e.mem.write(a[0], &[0x3c; 0x114]);
        a[0].into_ret()
    });
    stand_in(e, 0x0062_3150, 1, move |e, a| {
        e.mem.set_u32(a[1] + 0xc, size);
        Ret::default()
    });
    stand_in(e, 0x0062_d4b0, 0, |_, _| Ret::default());
    let asked = e.mem.alloc(4);
    stand_in(e, 0x0062_e150, 0, move |e, a| {
        log(e, 0x0062_e150, a[1]);
        let n = e.mem.u32(asked);
        e.mem.set_u32(asked, n + 1);
        hits[a[1] as usize][n as usize % 4].into_ret()
    });
    stand_in(e, 0x004b_5950, 1, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
    stand_in(e, 0x004b_59f0, 1, |e, a| e.mem.u32(a[0] + 0x1c).into_ret());
    stand_in(e, 0x00c6_dec0, 2, |e, a| e.mem.u32(a[1]).into_ret());
}

fn random_world(e: &mut Engine, case: &Case) {
    let randoms = [9, 10, 11].map(|i| case.f64(i));
    let drawn = e.mem.alloc(4);
    for generator in [0x005c_5420, 0x004d_fea0] {
        stand_in(e, generator, 0, move |e, _| {
            let n = e.mem.u32(drawn);
            e.mem.set_u32(drawn, n + 1);
            let value = randoms[n as usize % 3];
            if n % 2 == 0 { value } else { -value }.into_ret()
        });
    }
    let (roll, speed_roll) = (case.word(5), case.word(6));
    stand_in(e, RANDOM_INTEGER, 2, move |_, a| {
        match a[..2] {
            [0, 100] => roll,
            [0, 20] => speed_roll + 1,
            _ => speed_roll,
        }
        .into_ret()
    });
}

/// `__getptd_noexit`'s imports: `GetLastError`, `SetLastError`, and `TlsGetValue` with a getter that
/// finds no block; `__calloc_crt` has no memory for a new one.
fn no_thread_data(e: &mut Engine) {
    const FLS_GETTER: u32 = 0x00ff_5010;
    for (at, answer) in [
        (0x00fd_f094, 0),
        (0x00fd_f1dc, 0),
        (0x00fd_f044, FLS_GETTER),
        (FLS_GETTER, 0),
        (0x00ed_0d24, 0),
    ] {
        e.register_double(at, move |_, _| answer.into_ret());
    }
}

fn update_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    node_world(e);
    collector_world(e, case);
    random_world(e, case);
    // The C runtime's `sqrt` sets `errno` to `EDOM` on a NaN, which the native `NiPoint3::Length` leaves
    // out: it is set before. The thread has no data block, so `errno` is the static one.
    e.map(0x011c_1000, 0x1000);
    no_thread_data(e);
    e.mem.set_u32(0x011c_18c0, 0x21);
    for (setting, value) in [
        (0x011d_5ea0, 5),
        (0x011d_5e44, 2),
        (0x011d_5e58, 0x32),
        (0x011d_5e94, 0x50),
        (0x011d_5e64, case.f32(8).to_bits()),
    ] {
        e.mem.set_u32(setting + 4, value);
    }
    e.mem.set_f32(GAME_SCALE, case.f32(18));
    e.mem.set_f32(0x0101_7d00, 0.001);
    floats(e, 0x0101_7d10, &[0x7fff_ffff; 4]);

    let text = e.mem.alloc(0x10);
    e.mem.write(text, TAGS[case.word(3) as usize]);
    let tag = if case.word(3) == 0 { 0 } else { text };
    stand_in(e, 0x00ec_7750, 2, move |_, _| tag.into_ret());
    // Each fills its record: the exe sets only some of its members.
    stand_in(e, 0x0062_1c40, 0, |e, a| {
        e.mem.write(a[0], &[0x3c; 0x70]);
        a[0].into_ret()
    });
    stand_in(e, 0x0062_40d0, 0, |e, a| {
        e.mem.write(a[0], &[0x3d; 0x24]);
        a[0].into_ret()
    });
    stand_in(e, CONTACT_ADDED, 2, |e, a| {
        log_words(e, CONTACT_ADDED, a[2], 0x1c);
        Ret::default()
    });
    stand_in(e, PLAY_COLLISION_SOUND, 0, |e, a| {
        log_words(e, PLAY_COLLISION_SOUND, a[0], 9);
        Ret::default()
    });
    for set in [SET_LINEAR_VELOCITY, SET_ANGULAR_VELOCITY] {
        stand_in(e, set, 1, move |e, a| {
            log_words(e, set, a[1], 4);
            Ret::default()
        });
    }
    let transform = dirty(e, 0x40);
    floats(
        e,
        transform + 0x30,
        &[0xc220_0001, 0x7fa0_0005, 0x40c0_0003, 0x3f00_0001],
    );
    stand_in(e, 0x004b_4f00, 1, move |_, _| transform.into_ret());

    let model = match case.word(0) {
        0 => 0,
        update => {
            let model = model(e, 2, [1, 1], 0);
            let vtable = e.mem.u32(model);
            let own = e.mem.alloc(0xc);
            let word = e.mem.u32(vtable + 4);
            e.mem.set_u32(own + 4, word);
            e.mem.set_u32(model, own);
            if update == 1 {
                e.mem.set_u32(own + 8, 0x0066_9a10);
            } else {
                slot(e, (own, 8), 2, |_, _| Ret::default());
            }
            let tree = e.mem.u32(model + 0xc);
            e.mem.set_u32(tree + 0x68, text);
            model
        }
    };
    let node = node(e, model);
    e.mem.set_u32(NODE_VTABLE + 0x100, 0x008d_83e0);
    e.mem.set_f32(node + 0xf4, TIMER);
    leaves(e, case.word(2), 2);
    vec![node, case.word(1)]
}

/// The same for `UpdateBSTreeNode`, with those above.
const UPDATE_LOCALS: &[(u32, usize, u32)] = &[
    // The geometry record of the model's `Update` and its parts, which the constructor fills only in
    // places.
    (0x00b0_2ac0, 0, 0),
    (0x00b0_2e00, 0, 0),
    (0x00b0_2d40, 0, 0),
    (0x00b0_2c10, 0, 0),
    (0x0062_d350, 0, 0),
    (0x0062_3150, 1, 0x114),
    (0x0041_3f40, 0, 0x114),
    (0x0072_6070, 0, 8),
    (0x0062_e150, 0, 8),
    (0x0062_d4b0, 0, 0x114),
    // A character's contact.
    (0x0062_1c40, 0, 0),
    (0x0066_c9c0, 0, 0x70),
    (0x0066_c9c0, 1, 0x10),
    (0x0066_c9c0, 2, 0x10),
    (0x0056_0d30, 0, 0x10),
    (CONTACT_ADDED, 2, 0x70),
    // Vectors.
    (0x0055_32a0, 0, 0),
    (0x0066_c930, 0, 0x10),
    (0x0063_0100, 0, 0x10),
    (0x0063_0100, 1, 0),
    (0x0063_0b40, 0, 0x10),
    (0x0063_0b40, 1, 0),
    (0x0045_86d0, 0, 4),
    (0x005d_bf20, 0, 0),
    (0x0062_7920, 0, 0x10),
    (0x0062_7920, 1, 0x10),
    (0x0056_16d0, 1, 0x10),
    (0x0056_1800, 1, 0x10),
    (0x0056_1730, 0, 0x10),
    (SET_LINEAR_VELOCITY, 1, 0x10),
    (SET_ANGULAR_VELOCITY, 1, 0x10),
    // The sound record and its point.
    (0x0062_40d0, 0, 0),
    (0x0066_ca00, 1, 0),
    (0x0045_8620, 0, 0),
    (0x0045_8620, 1, 0x10),
    (0x0045_7990, 0, 0xc),
    (PLAY_COLLISION_SOUND, 0, 0x24),
];

/// What `UpdateBSTreeNode` and its callees do in place besides: the reads of counted pointers and of
/// settings, the steps of the comparison of two velocities, and the C runtime's `sqrt`.
const UPDATE_IN_PLACE: &[u32] = &[
    0x0055_9450,
    0x0040_3e20,
    0x0040_8d60,
    0x0043_d4d0,
    0x0045_8990,
    0x0045_89c0,
    0x0045_8a10,
    0x0045_8a60,
    0x0045_8ad0,
    0x00ec_6054,
];
/// What the translations of its callees run without a call: the lock around the read of a phantom's
/// collidable, and the square root under a point's length.
const UPDATE_PLAIN: &[u32] = &[0x0043_b5b0, 0x0043_b5f0, 0x0043_b5d0, 0x0040_19d0];

trait Updates {
    /// What the comparisons of `UpdateBSTreeNode` have in common.
    fn updates(self) -> Diff;
}

impl Updates for Diff {
    fn updates(self) -> Diff {
        self.nodes()
            .ignore_calls(IN_PLACE)
            .ignore_calls(UPDATE_IN_PLACE)
            .translation_calls_plainly(CAST)
            .translation_calls_plainly(UPDATE_PLAIN)
            .locals(VECTOR_LOCALS)
            .locals(UPDATE_LOCALS)
            .setup(update_setup)
    }
}

#[test]
fn contacts_update() {
    Diff::new(entry!(0x0066_c160, tree_contacts::update(Ptr<_>, f32)))
        .updates()
        .inputs(UPDATE)
        .float_sweep(FLOAT_SWEEP)
        .expect_stops(update_stops)
        .run()
        .assert_same();
}

/// What the stand-ins log of one contact and of one sound.
const CONTACT_WORDS: usize = 0x1e;
const SOUND_WORDS: usize = 9;

#[test]
fn contacts_update_reaches_every_branch() {
    reaches(
        0x0066_c160,
        UPDATE,
        update_setup,
        update_stops,
        &[
            ("nothing collected", |e| logged(e, 0x0062_3150).is_empty()),
            ("no hits", |e| {
                !logged(e, 0x0062_3150).is_empty() && logged(e, 0x0062_e150).is_empty()
            }),
            ("four hits", |e| logged(e, 0x0062_e150).contains(&3)),
            ("two characters", |e| {
                logged(e, CONTACT_ADDED).len() >= 2 * CONTACT_WORDS
            }),
            ("no reference and no controller", |e| {
                logged(e, 0x00c6_dec0).len() == 4 && logged(e, CONTACT_ADDED).is_empty()
            }),
            ("a body left alone", |e| {
                let of_characters = logged(e, CONTACT_ADDED).len() / CONTACT_WORDS;
                !logged(e, RANDOM_INTEGER).is_empty()
                    && logged(e, PLAY_COLLISION_SOUND).len() / SOUND_WORDS == of_characters
            }),
            ("a new linear velocity only", |e| {
                !logged(e, SET_LINEAR_VELOCITY).is_empty()
                    && logged(e, SET_ANGULAR_VELOCITY).is_empty()
            }),
            ("a new angular velocity only", |e| {
                logged(e, SET_LINEAR_VELOCITY).is_empty()
                    && !logged(e, SET_ANGULAR_VELOCITY).is_empty()
            }),
            ("a thrown body that rests", |e| {
                logged(e, RANDOM_INTEGER).len() == 2 && !logged(e, PLAY_COLLISION_SOUND).is_empty()
            }),
            ("a material", |e| {
                logged(e, PLAY_COLLISION_SOUND)
                    .chunks(SOUND_WORDS)
                    .any(|sound| (sound[5] >> 8) & 0xff > 7)
            }),
        ],
    );
}

/// A body keeps a velocity whose square is 1.
#[test]
fn contacts_update_slow_body() {
    const ONE: Input = Input::F32Swept(0x3f80_0000);
    const ZERO: Input = Input::F32Swept(0);
    Diff::new(entry!(0x0066_c160, tree_contacts::update(Ptr<_>, f32)))
        .updates()
        .inputs(&[
            Input::Of(&[2]),
            Input::Of(&[0]),
            Input::Of(&[phantom::THERE]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[33]),
            Input::Of(&[1]),
            ONE,
            Input::F64,
            Input::F64,
            Input::F64,
            ONE,
            ZERO,
            ZERO,
            ZERO,
            ONE,
            ZERO,
            Input::F32Swept(0x428c_0000),
        ])
        .max_cases(64)
        .run()
        .assert_same();
}

/// The steps of the new speeds round differently in the two precisions, and so does the chance: it is 47
/// in the other threads' and just below in the main thread's.
#[test]
fn contacts_update_rounding() {
    const ROUNDING: &[Input] = &[
        Input::Of(&[2]),
        Input::Of(&[0]),
        Input::Of(&[1]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 47]),
        Input::Of(&[33, 7, 57, 61]),
        Input::Of(&[1]),
        Input::F32Swept(0x3dc0_8312),
        Input::F64,
        Input::F64,
        Input::F64,
        Input::F32Swept(0x4048_f5c3),
        Input::F32Swept(0xc02d_f84d),
        Input::F32Swept(0x3fb5_04f3),
        Input::F32Swept(0x402d_f854),
        Input::F32Swept(0x3f9d_f3b6),
        Input::F32Swept(0xc049_0fdb),
        Input::F32Swept(0x428c_0000),
    ];
    rounds_by_thread(0x0066_c160, ROUNDING, update_setup);
    Diff::new(entry!(0x0066_c160, tree_contacts::update(Ptr<_>, f32)))
        .updates()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(ROUNDING)
        .max_cases(128)
        .float_sweep(FLOAT_SWEEP)
        .run()
        .assert_same();
}
