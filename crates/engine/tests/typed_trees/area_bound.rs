//! `LoadedAreaBound`.

use super::*;
use engine_core::typed::diff::{cases, Case, MAIN_THREAD, OTHER_THREADS};
use engine_typed::cell_refs::CELL_REFS;
use engine_typed::havok::area_bound::{self, LoadedAreaBound};
use engine_typed::multibound::GridCellArray;

/// The exe's floats the box starts at, the doubles it compares with, `0.1f` and `-1.0`.
const MAXIMUM_START: u32 = 0x0104_e148;
const MINIMUM_START: u32 = 0x0104_da48;
const MAXIMUM_EMPTY: u32 = 0x0104_e140;
const MINIMUM_EMPTY: u32 = 0x0104_e138;
const SHAPE_TOLERANCE: u32 = 0x0101_e2bc;
const MINUS_ONE: u32 = 0x0101_a6b0;
const START: f32 = 3.40282e38;
/// `hkpRigidBody::setLinearVelocity`'s tolerance and sign mask.
const VELOCITY_TOLERANCE: u32 = 0x0101_7d00;
const SIGN_MASK: u32 = 0x0101_7d10;
/// `spExteriorWorld` and `BaseExtraList::iDirty`.
const EXTERIOR_WORLD: u32 = 0x011c_a0d8;
const EXTRA_DIRTY: u32 = 0x011c_38e4;
/// What the natives do in place: `NiPointer`'s getter and the function that answers its word.
const IN_PLACE: &[u32] = &[0x0055_9450, 0x0068_15c0];
/// What `hkpRigidBody::setLinearVelocity`'s native does in place: the empty lock and the comparison
/// with the body's velocity.
const VELOCITY_IN_PLACE: &[u32] = &[
    0x00a2_9680,
    0x0045_8990,
    0x0045_89c0,
    0x0045_8a10,
    0x0045_8a60,
    0x0045_8ad0,
];
/// The collidable accessor's lock, which its translation (`0043b560`) reaches with a Rust call.
const COLLIDABLE_LOCK: &[u32] = &[0x0043_b5b0, 0x0043_b5d0, 0x0043_b5f0];

const CELL_MOPP: u32 = 0x0053_7b30;
const PHANTOM_CONSTRUCT: u32 = 0x0056_e550;
const INFO_CONSTRUCT: u32 = 0x0056_e4e0;
const INFO_DESTRUCT: u32 = 0x0056_d730;
const FIND_COLLIDABLE_REF: u32 = 0x0062_b4e0;
const AREA_ADD_WALLS: u32 = 0x0062_86f0;
const AREA_REMOVE_WALLS: u32 = 0x0062_8da0;
const AREA_MOVE_BODY: u32 = 0x0062_8f90;
const WARP_ACTOR: u32 = 0x0062_95e0;
const ARRAY_CONSTRUCT: u32 = 0x0062_99a0;
const ARRAY_PUSH_BACK: u32 = 0x0062_99c0;
const ARRAY_RESERVE: u32 = 0x0062_9a20;
const ARRAY_DESTRUCT: u32 = 0x0062_9b40;
const MAP_CONSTRUCT: u32 = 0x0062_99f0;
const MAP_SET: u32 = 0x0062_9c10;
const MAP_GET: u32 = 0x0062_9cf0;
const MAP_NEXT: u32 = 0x0062_9d70;
const MAP_DESTRUCT: u32 = 0x0062_9e50;
const MAP_REMOVE: u32 = 0x0040_5430;
const SIMPLE_ARRAY_CONSTRUCT: u32 = 0x0062_9fd0;
const SIMPLE_ARRAY_ADD: u32 = 0x007c_b2e0;
const SIMPLE_ARRAY_DESTRUCT: u32 = 0x0062_a000;

/// The virtual functions' stand-ins.
const BROAD_PHASE_AABB: u32 = 0x00ff_6000;
const SHAPE_AABB: u32 = 0x00ff_6010;
const HAVOK_WORLD: u32 = 0x00ff_6020;
const BODY_TRANSFORM: u32 = 0x00ff_6030;
const MOTION_LINEAR: u32 = 0x00ff_6040;
const IS_ACTOR: u32 = 0x00ff_6050;
/// A phantom's slot 0x9c, which adds it to the `bhkWorld` (`0056d2c0` calls it).
const PHANTOM_ADD_TO_WORLD: u32 = 0x00ff_6060;
const SLOT_ADD_TO_WORLD: u32 = 0x9c;

const MAX_CASES: usize = 200;

/// An object's box, transform or wall, where its stand-in looks for them.
const BODY_BOX: u32 = 0x1c0;
const SHAPE_BOX: u32 = 0x20;
const WRAPPER_WORLD: u32 = 0x10;
const WRAPPER_SLOT: u32 = 0x14;
const WRAPPER_NEXT: u32 = 0x18;
/// The phantoms the walls' construction hands out: an index, then six.
const NEW_PHANTOMS: u32 = 0x0301_0000;
/// The bodies `AREA_MOVE_BODY` adds: a count, then each.
const GROUP: u32 = 0x0301_0040;

fn set_floats(e: &mut Engine, at: u32, values: &[f32]) {
    for (i, value) in (0u32..).zip(values) {
        e.mem.set_u32(at + 4 * i, value.to_bits());
    }
}

fn log_words(e: &mut Engine, tag: u32, at: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(at + 4 * i);
        log(e, tag, word);
    }
}

fn with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x110);
    for &(slot, target) in slots {
        e.mem.set_u32(vtable + slot, target);
    }
    vtable
}

fn area_world(e: &mut Engine) {
    world(e);
    e.map(NEW_PHANTOMS, 0x1000);
    for page in [
        0x0101_7000,
        0x0101_a000,
        0x0101_e000,
        0x0104_d000,
        0x0104_e000,
        0x011b_0000,
        0x011c_3000,
        0x011c_a000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(MAXIMUM_START, -START);
    e.set_global(MINIMUM_START, START);
    e.set_global(MAXIMUM_EMPTY, f64::from(-START));
    e.set_global(MINIMUM_EMPTY, f64::from(START));
    e.set_global(SHAPE_TOLERANCE, 0.1f32);
    e.set_global(MINUS_ONE, -1.0f64);
    e.set_global(VELOCITY_TOLERANCE, 0.001f32);
    for lane in 0..4 {
        e.mem.set_u32(SIGN_MASK + 4 * lane, 0x7fff_ffff);
    }

    e.register_double(BROAD_PHASE_AABB, |e, a| {
        log(e, BROAD_PHASE_AABB, a[0]);
        log(e, BROAD_PHASE_AABB, a[1]);
        // The handle is at `+0x14` of the collidable, which is at `+0x10` of the body.
        let aabb = e.mem.bytes(a[1] - 0x24 + BODY_BOX, 0x20);
        e.mem.write(a[2], &aabb);
        Ret::default()
    });
    e.register_double(SHAPE_AABB, |e, a| {
        log(e, SHAPE_AABB, a[0]);
        log_words(e, SHAPE_AABB, a[1], 16);
        log(e, SHAPE_AABB, a[2]);
        let aabb = e.mem.bytes(a[0] + SHAPE_BOX, 0x20);
        e.mem.write(a[3], &aabb);
        Ret::default()
    });
    stand_in(e, HAVOK_WORLD, 1, |e, a| {
        e.mem.u32(a[0] + WRAPPER_WORLD).into_ret()
    });
    // Puts another body in the array, so the next read of the element shows it.
    e.register_double(BODY_TRANSFORM, |e, a| {
        log(e, BODY_TRANSFORM, a[0]);
        for i in 0..16 {
            e.mem.set_u32(a[1] + 4 * i, a[0] + i);
        }
        let next = e.mem.u32(a[0] + WRAPPER_NEXT);
        if next != 0 {
            let slot = e.mem.u32(a[0] + WRAPPER_SLOT);
            e.mem.set_u32(slot, next);
        }
        Ret::default()
    });
    e.register_double(MOTION_LINEAR, |e, a| {
        log(e, MOTION_LINEAR, a[0]);
        log_words(e, MOTION_LINEAR, a[1], 4);
        Ret::default()
    });
    stand_in(e, IS_ACTOR, 1, |e, a| e.mem.u32(a[0] + 4).into_ret());
}

/// An `hkpRigidBody` (1) or `hkpPhantom` (2) in its wrapper: answers the wrapper. The wrapper's
/// `+8` is the object, whose collidable is at `+0x10` and whose motion is at `+0xe0`.
fn havok_object(e: &mut Engine, kind: u8, layer: u32, motion: u8) -> u32 {
    let wrapper = dirty(e, 0x20);
    let object = dirty(e, 0x200);
    let island = dirty(e, 0x30);
    e.mem.set_u8(island + 0x26, 4);
    let vtable = with_slots(e, &[(0x94, HAVOK_WORLD), (0xf4, BODY_TRANSFORM)]);
    e.mem.set_u32(wrapper, vtable);
    e.mem.set_u32(wrapper + 8, object);
    e.mem.set_u32(wrapper + WRAPPER_NEXT, 0);
    e.mem.set_u32(object + 0xc, wrapper);
    e.mem.set_u32(object + 0xcc, island);
    e.mem.set_u8(object + 0x20, 0xf0);
    e.mem.set_u8(object + 0x28, kind);
    e.mem.set_u32(object + 0x2c, layer);
    let shape = shape(e);
    e.mem.set_u32(object + 0x10, shape);
    let motion_vtable = with_slots(e, &[(0x40, MOTION_LINEAR)]);
    e.mem.set_u32(object + 0xe0, motion_vtable);
    e.mem.set_u8(object + 0xe8, motion);
    wrapper
}

fn object_of(e: &Engine, wrapper: u32) -> u32 {
    e.mem.u32(wrapper + 8)
}

/// An `hkpShape` with its `bhkShape` at `+8`.
fn shape(e: &mut Engine) -> u32 {
    let shape = dirty(e, 0x40);
    let wrapper = dirty(e, 0x10);
    let vtable = with_slots(e, &[(0x1c, SHAPE_AABB)]);
    e.mem.set_u32(shape, vtable);
    e.mem.set_u32(shape + 8, wrapper);
    e.mem.set_u32(wrapper + 8, shape);
    shape
}

/// A `bhkWorld` with an `hkpWorld` whose broad phase is at `+0x58` and whose fixed island, at
/// `+0x20`, has `bodies`.
fn havok_world(e: &mut Engine, bodies: &[u32]) -> u32 {
    let broad_phase = dirty(e, 8);
    let vtable = with_slots(e, &[(0x3c, BROAD_PHASE_AABB)]);
    e.mem.set_u32(broad_phase, vtable);
    let island = dirty(e, 0x100);
    let list = e.mem.alloc(4 * bodies.len() as u32 + 4);
    for (i, &body) in (0u32..).zip(bodies) {
        let object = object_of(e, body);
        e.mem.set_u32(list + 4 * i, object);
    }
    let entities = e.call(0x0062_4700, &args![island]).u32();
    e.mem.set_u32(entities, list);
    e.mem.set_u32(entities + 4, bodies.len() as u32);
    let hkp_world = dirty(e, 0x60);
    e.mem.set_u32(hkp_world + 0x58, broad_phase);
    e.mem.set_u32(hkp_world + 0x20, island);
    let world = dirty(e, 0x20);
    let vtable = with_slots(e, &[(0x94, HAVOK_WORLD)]);
    e.mem.set_u32(world, vtable);
    e.mem.set_u32(world + WRAPPER_WORLD, hkp_world);
    world
}

/// A cell of `world`: an interior finds it in its extra data, an exterior in the global.
fn cell_of(e: &mut Engine, world: u32, interior: bool) -> u32 {
    let cell = dirty(e, 0x60);
    e.mem
        .set_u8(cell + 0x24, if interior { 0x6b } else { 0x6a });
    if interior {
        let extra = dirty(e, 0x18);
        e.mem.set_u32(extra + 0xc, world);
        let cache = e.tls();
        e.mem.set_u32(cache + 8, cell + 0x28);
        let dirty_count = e.mem.u32(EXTRA_DIRTY);
        e.mem.set_u32(cache + 0xc, dirty_count);
        e.mem.set_u32(cache + 0x10 + 4, extra);
        e.mem.set_u32(EXTERIOR_WORLD, 0x7777_0000);
    } else {
        e.mem.set_u32(EXTERIOR_WORLD, world);
    }
    cell
}

fn area(e: &mut Engine, walls: [u32; 6]) -> u32 {
    let area = dirty(e, 0x44);
    for (i, wall) in (0u32..).zip(walls) {
        e.mem.set_u32(area + 8 + 4 * i, wall);
    }
    area
}

/// What a run of `at` answered and logged, for each of the Diff's cases.
struct Run {
    case: Case,
    answer: Ret,
    log: Vec<(u32, u32)>,
}

impl Run {
    /// The words logged under `tag`.
    fn words(&self, tag: u32) -> Vec<u32> {
        let of_tag = self.log.iter().filter(|(at, _)| *at == tag);
        of_tag.map(|(_, word)| *word).collect()
    }

    /// The calls of `tag`, which logs `words` words each.
    fn calls(&self, tag: u32, words: usize) -> usize {
        let logged = self.words(tag).len();
        assert_eq!(logged % words, 0, "{tag:08x}");
        logged / words
    }
}

fn runs(at: u32, inputs: &[Input], setup: impl Fn(&mut Engine, &Case) -> Vec<u32>) -> Vec<Run> {
    let run = |case: Case| {
        let mut e = Engine::new();
        let words = setup(&mut e, &case);
        let answer = e.call(at, &words);
        let log = (0..e.mem.u32(LOG))
            .map(|i| (e.mem.u32(LOG + 4 + 8 * i), e.mem.u32(LOG + 8 + 8 * i)))
            .collect();
        Run { case, answer, log }
    };
    cases(inputs, MAX_CASES).into_iter().map(run).collect()
}

#[test]
fn area_bound_scale_by() {
    Diff::new(entry!(0x0062_7920, area_bound::scale_by(Ptr, Ptr)))
        .trees()
        .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32, Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .local_at(0x0056_1240, 1, 0x10)
        .setup(|e, case| {
            world(e);
            let value = dirty(e, 0x10);
            for lane in 0..4 {
                e.mem.set_f32(value + 4 * lane, case.f32(lane as usize));
            }
            let factor = dirty(e, 0x10);
            e.mem.set_f32(factor, case.f32(4));
            vec![value, factor]
        })
        .run()
        .assert_same();
}

#[test]
fn area_bound_copy_box() {
    Diff::new(entry!(0x0062_81a0, area_bound::copy_box(Ptr, Ptr) -> Ptr))
        .trees()
        .setup(|e, _| {
            world(e);
            let from = e.mem.alloc(0x20);
            for i in 0..8 {
                e.mem.set_u32(from + 4 * i, 0x3f80_0000 + i);
            }
            vec![dirty(e, 0x30), from]
        })
        .run()
        .assert_same();
}

/// The cases of `setMin4` and `setMax4`: two vectors, into another one or (as the area calls them) the
/// first.
fn of_two_vectors(diff: Diff) -> Diff {
    diff.trees()
        .ignore_calls(IN_PLACE)
        .inputs(&[Input::Flag, Input::F32, Input::F32, Input::F32, Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            world(e);
            let first = dirty(e, 0x10);
            let second = dirty(e, 0x10);
            let [a, b, c, d] = [1, 2, 3, 4].map(|i| case.f32(i));
            set_floats(e, first, &[a, b, c, d]);
            set_floats(e, second, &[b, a, d, 0.0]);
            let this = if case.word(0) == 1 {
                first
            } else {
                dirty(e, 0x10)
            };
            vec![this, first, second]
        })
}

#[test]
fn area_bound_set_minimum_and_maximum() {
    Diff::new(entry!(0x0062_85e0, area_bound::set_minimum(Ptr, Ptr, Ptr)))
        .with(of_two_vectors)
        .run()
        .assert_same();
    Diff::new(entry!(0x0062_8640, area_bound::set_maximum(Ptr, Ptr, Ptr)))
        .with(of_two_vectors)
        .run()
        .assert_same();
}

#[test]
fn area_bound_shape_box() {
    Diff::new(entry!(
        0x0062_86a0,
        area_bound::shape_box(Ptr, u32, f32, u32)
    ))
    .trees()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        area_world(e);
        let shape = shape(e);
        let transform = dirty(e, 0x40);
        let out = e.mem.alloc(0x20);
        vec![shape, transform, case.f32(0).to_bits(), out]
    })
    .run()
    .assert_same();
}

/// The walls' construction: each phantom's box is logged, it takes the next of [`NEW_PHANTOMS`],
/// and its add to the world is logged.
fn wall_stand_ins(e: &mut Engine) {
    let vtable = with_slots(e, &[(SLOT_ADD_TO_WORLD, PHANTOM_ADD_TO_WORLD)]);
    e.register_double(PHANTOM_CONSTRUCT, move |e, a| {
        log(e, PHANTOM_CONSTRUCT, a[0]);
        log_words(e, PHANTOM_CONSTRUCT, a[1], 1);
        log_words(e, PHANTOM_CONSTRUCT, a[1] + 0x20, 8);
        let index = e.mem.u32(NEW_PHANTOMS);
        e.mem.set_u32(NEW_PHANTOMS, index + 1);
        let phantom = e.mem.u32(NEW_PHANTOMS + 4 + 4 * (index % 6));
        e.mem.set_u32(a[0], vtable);
        e.mem.set_u32(a[0] + 8, phantom);
        a[0].into_ret()
    });
    stand_in(e, PHANTOM_ADD_TO_WORLD, 2, |_, _| Ret::default());
    e.register_double(INFO_CONSTRUCT, |e, a| {
        e.mem.write(a[0], &[DIRTY; 0x40]);
        a[0].into_ret()
    });
    e.register_double(INFO_DESTRUCT, |e, a| {
        log_words(e, INFO_DESTRUCT, a[0] + 0x20, 8);
        Ret::default()
    });
}

/// Locals of the walls' construction, by the callee that gets them.
fn wall_locals(diff: Diff) -> Diff {
    diff.local_at(INFO_CONSTRUCT, 0, 0x40)
        .local_at(INFO_DESTRUCT, 0, 0x40)
        .local_at(PHANTOM_CONSTRUCT, 1, 0x40)
        .local_at(0x0062_81a0, 0, 0x20)
        .local_at(0x0062_81a0, 1, 0x20)
        .local_at(0x0062_2290, 0, 4)
        .local_at(0x004b_4d50, 0, 0x10)
        .local_at(0x004a_3f10, 0, 0x10)
        .local_at(0x004a_3f10, 1, 0x10)
        .local_at(0x0043_7c10, 0, 0x20)
}

const WALL_INPUTS: &[Input] = &[
    // The cell's kind, and whether the allocator fails.
    Input::Flag,
    Input::Flag,
    // The box.
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    // The offset, the depth and the height.
    Input::F32,
    Input::F32,
    Input::F32,
];

fn walls(e: &mut Engine, case: &Case) -> Vec<u32> {
    area_world(e);
    wall_stand_ins(e);
    if case.word(1) == 0 {
        crate::ni_allocate(e, |_, _| Ret::default());
    }
    let world = havok_world(e, &[]);
    let cell = cell_of(e, world, case.word(0) == 0);
    let walls = [counted(e, 1), 0, counted(e, 2), counted(e, 3), 0, 0];
    let area = area(e, walls);
    set_floats(e, area + 0x34, &[case.f32(8), case.f32(9), case.f32(10)]);
    let bounds = dirty(e, 0x20);
    set_floats(e, bounds, &[case.f32(2), case.f32(3), case.f32(4)]);
    set_floats(e, bounds + 0x10, &[case.f32(5), case.f32(6), case.f32(7)]);
    vec![area, cell, bounds]
}

#[test]
fn area_bound_build_walls() {
    Diff::new(entry!(
        0x0062_7980,
        area_bound::build_walls(Ptr<LoadedAreaBound>, u32, Ptr)
    ))
    .with(wall_locals)
    .trees()
    .family(&CELL_REFS)
    .inputs(WALL_INPUTS)
    .float_sweep(2 * FLOAT_SWEEP)
    .ignore_calls(IN_PLACE)
    .translation_calls_plainly(COLLIDABLE_LOCK)
    .max_cases(MAX_CASES)
    .setup(walls)
    .run()
    .assert_same();
}

/// Each sum of the ceiling's top is rounded at the thread's precision: 1 plus halves of the last place
/// is 1 at 24 bits.
#[test]
fn area_bound_walls_round_by_thread() {
    const HALF_PLACE: f32 = 5.960_464_5e-8;
    let top = |mut e: Engine, word: u16| {
        let mut case = cases(WALL_INPUTS, 1).remove(0);
        for (i, value) in [
            (7, 1.0f32),
            (8, HALF_PLACE),
            (9, HALF_PLACE),
            (10, HALF_PLACE),
        ] {
            case.0[i] = engine_core::typed::diff::Value::F32(value.to_bits());
        }
        let words = walls(&mut e, &case);
        engine_core::units::crt::set_x87_control_word(&mut e, word);
        e.call(0x0062_7980, &words);
        engine_core::units::crt::set_x87_control_word(&mut e, OTHER_THREADS);
        // Wall 1's box is the second of the phantoms' ten logged words; its maximum z the tenth.
        let of_phantoms: Vec<u32> = (0..e.mem.u32(LOG))
            .filter(|i| e.mem.u32(LOG + 4 + 8 * i) == PHANTOM_CONSTRUCT)
            .map(|i| e.mem.u32(LOG + 8 + 8 * i))
            .collect();
        assert_eq!(of_phantoms.len(), 60);
        of_phantoms[10 + 2 + 6]
    };
    for (word, expected) in [(MAIN_THREAD, 1.0), (OTHER_THREADS, 1.0 + f32::EPSILON)] {
        assert_eq!(top(Engine::new(), word), expected.to_bits());
        assert_eq!(
            top(Engine::new_untyped_for_test(), word),
            expected.to_bits()
        );
    }
}

/// What [`boxes`] sets up: the cell (an interior 1; an exterior with a grid of two 2, of none 0, or
/// without one 3); what is missing (the `hkpWorld` 1, the `bhkWorld` 2, the first body's object 3,
/// with JIP LN NVSE's game patches in, or 4, without them and address 0 mapped); the bodies with
/// a Havok world, a bit each; the one whose transform puts another in its place; and what the boxes
/// leave as it starts (all 1, the maximum's x 2, the minimum's 3).
const BOXES: [[u32; 5]; 22] = [
    [2, 0, 5, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 7, 0, 1],
    [1, 0, 7, 0, 2],
    [1, 0, 7, 0, 3],
    [1, 1, 7, 0, 0],
    [1, 2, 7, 0, 0],
    [2, 0, 0, 0, 0],
    [2, 0, 11, 0, 0],
    [2, 0, 5, 1, 0],
    [2, 0, 5, 2, 0],
    [2, 0, 0, 1, 0],
    [2, 0, 0, 2, 0],
    [2, 0, 5, 0, 1],
    [2, 0, 11, 0, 2],
    [2, 0, 11, 0, 3],
    [2, 1, 5, 0, 0],
    [2, 2, 5, 0, 0],
    [0, 0, 5, 0, 0],
    [3, 0, 5, 0, 0],
    [2, 3, 5, 0, 0],
    [2, 4, 0, 0, 0],
];

const BOX_INPUTS: &[Input] = &[
    Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21,
    ]),
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
];

fn boxes(e: &mut Engine, case: &Case) -> Vec<u32> {
    area_world(e);
    let [kind, missing, with_world, swaps, stays] = BOXES[case.word(0) as usize];
    let [a, b, c, d, f, g] = [1, 2, 3, 4, 5, 6].map(|i| case.f32(i));
    let mut bodies = Vec::new();
    for i in 0..4u32 {
        let body = havok_object(e, 1, 5 + i, 1);
        let object = object_of(e, body);
        // Each body's box has the floats at other lanes.
        let floats = match i {
            0 => [a, b, c, 1.0, d, f, g, 2.0],
            1 => [c, a, b, 3.0, g, d, f, 4.0],
            2 => [-1e3; 8],
            _ => [b, c, -7.5, 5.0, f, g, 8.25, 6.0],
        };
        let mut low_high = floats;
        match stays {
            1 => low_high = [START, START, START, START, -START, -START, -START, -START],
            2 => low_high[4] = -START,
            3 => low_high[0] = START,
            _ => {}
        }
        set_floats(e, object + BODY_BOX, &low_high);
        let shape = e.mem.u32(object + 0x10);
        set_floats(
            e,
            shape + SHAPE_BOX,
            &low_high.map(|lane| if stays == 0 { lane * 0.5 } else { lane }),
        );
        let has_world = with_world >> i & 1;
        e.mem.set_u32(body + WRAPPER_WORLD, has_world * 0x5555_0000);
        bodies.push(body);
    }
    // The third body has no shape: it counts nowhere.
    let shapeless = object_of(e, bodies[2]);
    e.mem.set_u32(shapeless + 0x10, 0);

    let world = havok_world(e, &bodies);
    if missing == 1 {
        e.mem.set_u32(world + WRAPPER_WORLD, 0);
    }
    let world = if missing == 2 { 0 } else { world };
    let cell = cell_of(e, world, kind == 1);

    // A grid of four slots: a cell with the first two bodies, none, and a cell with the others.
    let slots = e.mem.alloc(0x10);
    let mopps = [&bodies[..2], &bodies[2..]].map(|bodies| {
        let list = e.mem.alloc(0x10);
        for (i, &body) in (0u32..).zip(bodies) {
            e.mem.set_u32(list + 4 * i, body);
            e.mem.set_u32(body + WRAPPER_SLOT, list + 4 * i);
        }
        let mopp = dirty(e, 0x20);
        e.mem.set_u32(mopp + 8 + 4, list);
        e.mem.set_u16(mopp + 8 + 0xa, bodies.len() as u16);
        mopp
    });
    if swaps != 0 {
        let of = bodies[swaps as usize - 1];
        e.mem.set_u32(of + WRAPPER_NEXT, bodies[3]);
    }
    for (slot, mopp) in [(0, mopps[0]), (3, mopps[1])] {
        let grid_cell = dirty(e, 0x10);
        e.mem.set_u32(grid_cell, mopp);
        e.mem.set_u32(slots + 4 * slot, grid_cell);
    }
    stand_in(e, CELL_MOPP, 1, |e, a| e.mem.u32(a[0]).into_ret());
    let grid = dirty(e, 0x14);
    e.mem.set_u32(grid + 0xc, if kind == 2 { 2 } else { 0 });
    e.mem.set_u32(grid + 0x10, slots);
    if missing == 3 {
        // The first body's wrapper holds no object: `0043b560` answers 0, whose word `00559450` reads
        // as 0 with JIP's null check, so the body is passed over.
        e.set_jip_patches(engine_core::extend::jip_patches::FIXES);
        e.mem.set_u32(bodies[0] + 8, 0);
    }
    if missing == 4 {
        // No patches: `00559450` reads address 0, mapped here and 0, so the body is passed over as
        // with them. (A word that isn't 0 would send the game on to the missing object: the crash
        // JIP's null check is for.)
        e.map(0, 0x1000);
        e.mem.set_u32(0, 0);
        e.mem.set_u32(bodies[0] + 8, 0);
    }
    let grid = if kind == 3 { 0 } else { grid };
    let area = dirty(e, 0x44);
    vec![area, cell, grid, dirty(e, 0x20)]
}

/// Locals of the loaded box, by the callee that gets them.
fn box_locals(diff: Diff) -> Diff {
    diff.local_at(0x0043_7c10, 0, 0x20)
        .local_at(0x0062_8640, 0, 0x10)
        .local_at(0x0062_8640, 1, 0x10)
        .local_at(0x0062_8640, 2, 0x10)
        .local_at(0x0062_85e0, 0, 0x10)
        .local_at(0x0062_85e0, 1, 0x10)
        .local_at(0x0062_85e0, 2, 0x10)
        .local_at(0x0056_ded0, 0, 0x40)
        .local_at(0x0062_1990, 0, 0x30)
        .local_at(0x0062_86a0, 1, 0x40)
        .local_at(0x0062_86a0, 3, 0x20)
        .local_at(BROAD_PHASE_AABB, 2, 0x20)
        .local_at(SHAPE_AABB, 1, 0x40)
        .local_at(SHAPE_AABB, 3, 0x20)
        .local_at(BODY_TRANSFORM, 1, 0x40)
        .local_at(0x004a_3f10, 1, 0x10)
        .local_at(0x0056_0d30, 0, 0x10)
}

#[test]
fn area_bound_loaded_bounds() {
    Diff::new(entry!(
        0x0062_81d0,
        area_bound::loaded_bounds(Ptr<LoadedAreaBound>, u32, Ptr<GridCellArray>, Ptr) -> bool
    ))
    .with(box_locals)
    .trees()
    .local_at(0x0045_89c0, 0, 0x10)
    .inputs(BOX_INPUTS)
    .float_sweep(4 * FLOAT_SWEEP)
    .ignore_calls(IN_PLACE)
    .translation_calls_plainly(COLLIDABLE_LOCK)
    .max_cases(MAX_CASES)
    .setup(boxes)
    .run()
    .assert_same();
}

#[test]
fn area_bound_loaded_bounds_reaches() {
    let runs = runs(0x0062_81d0, BOX_INPUTS, boxes);
    // Each scenario's first run: the bodies measured by the broad phase and by their shape, and
    // whether there is a box.
    let seen: Vec<(usize, usize, bool)> = (0..BOXES.len() as u32)
        .map(|scenario| {
            let run = runs
                .iter()
                .find(|run| run.case.word(0) == scenario)
                .unwrap();
            let (broad_phase, shape) = (run.calls(BROAD_PHASE_AABB, 2), run.calls(SHAPE_AABB, 18));
            (broad_phase, shape, run.answer.bool())
        })
        .collect();
    let wanted = [
        (1, 2, true),
        (3, 0, true),
        (3, 0, false),
        (3, 0, false),
        (3, 0, false),
        (0, 0, false),
        (0, 0, false),
        (0, 3, true),
        (3, 0, true),
        (1, 2, true),
        (1, 2, true),
        (0, 3, true),
        (0, 3, true),
        (1, 2, false),
        (3, 0, false),
        (3, 0, false),
        (0, 0, false),
        (0, 0, false),
        (0, 0, false),
        (0, 0, false),
        (0, 2, true),
        (0, 2, true),
    ];
    assert_eq!(seen, wanted);
    // The shape asked is the one of the body the transform put in the array.
    let shape_of = |scenario: usize| {
        let run = runs.iter().find(|run| run.case.word(0) == scenario as u32);
        run.unwrap().words(SHAPE_AABB)[0]
    };
    assert_ne!(shape_of(7), shape_of(11));
}

/// The containers of the area's update, at the game's offsets.
fn containers(e: &mut Engine) {
    stand_in(e, ARRAY_CONSTRUCT, 0, |e, a| {
        log(e, ARRAY_CONSTRUCT, 0);
        let data = dirty(e, 0x40);
        e.mem.set_u32(a[0], data);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0x8000_0000);
        a[0].into_ret()
    });
    stand_in(e, ARRAY_PUSH_BACK, 0, |e, a| {
        log_words(e, ARRAY_PUSH_BACK, a[1], 1);
        let (data, size) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
        assert!(size < 0x10);
        let word = e.mem.u32(a[1]);
        e.mem.set_u32(data + 4 * size, word);
        e.mem.set_u32(a[0] + 4, size + 1);
        Ret::default()
    });
    stand_in(e, ARRAY_RESERVE, 0, |e, a| {
        log(e, ARRAY_RESERVE, a[1]);
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    stand_in(e, ARRAY_DESTRUCT, 0, |e, a| {
        log_words(e, ARRAY_DESTRUCT, a[0], 3);
        Ret::default()
    });

    stand_in(e, MAP_CONSTRUCT, 0, |e, a| {
        log(e, MAP_CONSTRUCT, a[1]);
        map_of(e, a[0], a[1]);
        a[0].into_ret()
    });
    stand_in(e, MAP_GET, 0, |e, a| {
        log(e, MAP_GET, a[1]);
        let item = map_find(e, a[0], a[1]);
        if item == 0 {
            return false.into_ret();
        }
        let value = e.mem.u16(item + 8);
        e.mem.set_u16(a[2], value);
        true.into_ret()
    });
    stand_in(e, MAP_SET, 0, |e, a| {
        log(e, MAP_SET, a[1]);
        log(e, MAP_SET, a[2]);
        map_set(e, a[0], a[1], a[2] as u16);
        Ret::default()
    });
    stand_in(e, MAP_NEXT, 0, |e, a| {
        let item = e.mem.u32(a[1]);
        log(e, MAP_NEXT, item);
        let key = e.mem.u32(item + 4);
        let value = e.mem.u16(item + 8);
        e.mem.set_u32(a[2], key);
        e.mem.set_u16(a[3], value);
        let (size, table) = (e.mem.u32(a[0] + 4), e.mem.u32(a[0] + 8));
        let next = std::iter::once(e.mem.u32(item))
            .chain((key % size + 1..size).map(|bucket| e.mem.u32(table + 4 * bucket)))
            .find(|next| *next != 0);
        e.mem.set_u32(a[1], next.unwrap_or(0));
        Ret::default()
    });
    stand_in(e, MAP_REMOVE, 0, |e, a| {
        log(e, MAP_REMOVE, a[1]);
        let (size, table) = (e.mem.u32(a[0] + 4), e.mem.u32(a[0] + 8));
        let mut link = table + 4 * (a[1] % size);
        loop {
            let item = e.mem.u32(link);
            if item == 0 {
                return false.into_ret();
            }
            if e.mem.u32(item + 4) == a[1] {
                let next = e.mem.u32(item);
                e.mem.set_u32(link, next);
                return true.into_ret();
            }
            link = item;
        }
    });
    stand_in(e, MAP_DESTRUCT, 0, |e, a| {
        log_words(e, MAP_DESTRUCT, a[0] + 4, 2);
        Ret::default()
    });

    stand_in(e, SIMPLE_ARRAY_CONSTRUCT, 0, |e, a| {
        let data = dirty(e, 0x40);
        e.mem.set_u32(a[0] + 4, data);
        e.mem.set_u32(a[0] + 8, 0);
        a[0].into_ret()
    });
    stand_in(e, SIMPLE_ARRAY_ADD, 0, |e, a| {
        log_words(e, SIMPLE_ARRAY_ADD, a[1], 1);
        let (data, size) = (e.mem.u32(a[0] + 4), e.mem.u32(a[0] + 8));
        let word = e.mem.u32(a[1]);
        e.mem.set_u32(data + 4 * size, word);
        e.mem.set_u32(a[0] + 8, size + 1);
        size.into_ret()
    });
    stand_in(e, SIMPLE_ARRAY_DESTRUCT, 0, |e, a| {
        log_words(e, SIMPLE_ARRAY_DESTRUCT, a[0] + 4, 2);
        Ret::default()
    });
}

fn map_of(e: &mut Engine, map: u32, size: u32) {
    let table = e.mem.alloc(4 * size);
    e.mem.set_u32(map + 4, size);
    e.mem.set_u32(map + 8, table);
}

fn map_find(e: &Engine, map: u32, key: u32) -> u32 {
    let (size, table) = (e.mem.u32(map + 4), e.mem.u32(map + 8));
    let mut item = e.mem.u32(table + 4 * (key % size));
    while item != 0 && e.mem.u32(item + 4) != key {
        item = e.mem.u32(item);
    }
    item
}

fn map_set(e: &mut Engine, map: u32, key: u32, value: u16) {
    let mut item = map_find(e, map, key);
    if item == 0 {
        let (size, table) = (e.mem.u32(map + 4), e.mem.u32(map + 8));
        let head = table + 4 * (key % size);
        item = e.mem.alloc(0xc);
        let next = e.mem.u32(head);
        e.mem.set_u32(item, next);
        e.mem.set_u32(item + 4, key);
        e.mem.set_u32(head, item);
    }
    e.mem.set_u16(item + 8, value);
}

/// What [`touched`] sets up: the cell (the current one 0, a new one 1, a new one without a world 2,
/// none 3); whether it is an interior; the walls that overlap something, a bit each; the first
/// body's motion type; the walls it touched at the last update (`0x100` for no entry); how many
/// bodies move with one (after a group of one the area's cell is an exterior); the first phantom's filter word; and its reference (an actor 1, none 0,
/// another one 2).
const TOUCHES: [[u32; 8]; 28] = [
    [0, 0, 0x3f, 1, 0x100, 2, 0x1234_001e, 1],
    [0, 0, 0x3f, 1, 0x3f, 2, 0x1234_001e, 1],
    [0, 0, 4, 1, 4, 2, 0x1234_001e, 1],
    [0, 0, 4, 1, 2, 2, 0x1234_001e, 1],
    [0, 0, 2, 1, 0, 2, 0x1234_001e, 1],
    [0, 0, 1, 1, 0x100, 2, 0x1234_001e, 1],
    [0, 0, 1, 1, 0x100, 0, 0x1234_001e, 1],
    [0, 0, 4, 4, 0x100, 2, 0x1234_001e, 1],
    [0, 0, 4, 5, 0x100, 2, 0x1234_001e, 1],
    [0, 0, 4, 7, 0x100, 2, 0x1234_001e, 1],
    [0, 0, 4, 6, 0x100, 2, 0x1234_001e, 1],
    [0, 0, 0, 1, 0x3f, 2, 0x1234_001e, 1],
    [0, 1, 0x3f, 1, 0x100, 2, 0x1234_001e, 1],
    [0, 1, 0x28, 1, 0x100, 1, 0x1234_001e, 1],
    [0, 1, 8, 1, 0x100, 0, 0x1234_001e, 1],
    [0, 1, 8, 1, 0x100, 0, 0x1234_009e, 1],
    [0, 1, 8, 1, 0x100, 0, 0x1234_001f, 1],
    [0, 1, 8, 1, 0x100, 0, 0x1234_001e, 0],
    [0, 1, 8, 1, 0x100, 0, 0x1234_001e, 2],
    [0, 1, 8, 7, 0x100, 0, 0x1234_001e, 1],
    [1, 0, 0x3f, 1, 0x100, 2, 0x1234_001e, 1],
    [1, 1, 0x3f, 1, 0x100, 2, 0x1234_001e, 1],
    [1, 0, 0, 1, 2, 2, 0x1234_001e, 1],
    [1, 1, 2, 1, 2, 1, 0x1234_001e, 1],
    [2, 0, 0x3f, 1, 0x100, 2, 0x1234_001e, 1],
    [2, 1, 0x3f, 1, 0x100, 2, 0x1234_001e, 1],
    [3, 0, 0x3f, 1, 0x100, 2, 0x1234_001e, 1],
    [3, 1, 0x3f, 1, 0x100, 2, 0x1234_001e, 1],
];

const UPDATE_INPUTS: &[Input] = &[
    Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27,
    ]),
    // The damping and the velocity.
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
    Input::F32,
];

fn touched(e: &mut Engine, case: &Case) -> Vec<u32> {
    area_world(e);
    wall_stand_ins(e);
    containers(e);
    let [kind, interior, overlapping, motion, before, group_size, layer, reference] =
        TOUCHES[case.word(0) as usize];
    let bodies = [motion, 2, 1].map(|motion| havok_object(e, 1, 5, motion as u8));
    for (i, body) in (0u32..).zip(bodies) {
        let object = object_of(e, body);
        let aabb = [-1.0, -2.0, -3.0, 0.0, 4.0, 5.0, 6.0, 0.0f32];
        set_floats(
            e,
            object + BODY_BOX,
            &aabb.map(|lane| lane * (1 + i) as f32),
        );
        let velocity = [2, 3, 4, 5].map(|f| case.f32(f) + i as f32);
        set_floats(e, object + 0xe0 + 0xd0, &velocity);
    }
    let characters = [layer, 0x1e].map(|layer| havok_object(e, 2, layer, 1));
    // A collidable of neither kind.
    let other = havok_object(e, 3, 0x1e, 1);

    let actor = dirty(e, 0x10);
    let vtable = with_slots(e, &[(0x100, IS_ACTOR)]);
    e.mem.set_u32(actor, vtable);
    e.mem.set_u32(actor + 4, u32::from(reference == 1));
    let actor = if reference == 0 { 0 } else { actor };
    let player = dirty(e, 0x10);
    e.mem.set_u32(player, vtable);
    let first = object_of(e, characters[0]) + 0x10;
    stand_in(e, FIND_COLLIDABLE_REF, 1, move |_, a| {
        if a[0] == first { actor } else { player }.into_ret()
    });
    stand_in(e, WARP_ACTOR, 2, |_, _| Ret::default());

    // What a wall overlaps: the first body twice, the characters and the others between.
    let overlapped = [
        bodies[0],
        characters[0],
        bodies[1],
        other,
        bodies[0],
        characters[1],
        bodies[2],
    ]
    .map(|wrapper| object_of(e, wrapper) + 0x10);
    let walls: Vec<u32> = (0..6u32)
        .map(|wall| {
            let phantom = dirty(e, 0xe0);
            let list = e.mem.alloc(4 * overlapped.len() as u32);
            for (i, collidable) in (0u32..).zip(overlapped) {
                e.mem.set_u32(list + 4 * i, collidable);
            }
            e.mem.set_u32(phantom + 0xd0, list);
            let size = (overlapping >> wall & 1) * overlapped.len() as u32;
            e.mem.set_u32(phantom + 0xd4, size);
            e.mem.set_u32(NEW_PHANTOMS + 4 + 4 * wall, phantom);
            let wrapper = counted(e, 2);
            e.mem.set_u32(wrapper + 8, phantom);
            wrapper
        })
        .collect();
    let area = area(e, walls.try_into().unwrap());
    set_floats(e, area + 0x34, &[16.0, 32.0, 8.0, case.f32(1)]);

    // The moved body itself and the one after the first.
    let group = [bodies[1], bodies[2]].map(|body| object_of(e, body));
    e.mem.set_u32(GROUP, group_size);
    e.mem.set_u32(GROUP + 4, group[0]);
    e.mem.set_u32(GROUP + 8, group[1]);
    // With a group of one, the area is in an exterior from then on.
    let elsewhere = dirty(e, 0x60);
    e.mem.set_u8(elsewhere + 0x24, 0x6a);
    stand_in(e, AREA_MOVE_BODY, 2, move |e, a| {
        let count = e.mem.u32(GROUP);
        for i in 0..count {
            e.call(ARRAY_PUSH_BACK, &args![a[2], GROUP + 4 + 4 * i]);
        }
        if count == 1 {
            e.mem.set_u32(a[0] + 0x20, elsewhere);
        }
        Ret::default()
    });
    for members in [AREA_ADD_WALLS, AREA_REMOVE_WALLS] {
        stand_in(e, members, 1, |_, _| Ret::default());
    }

    let map = area + 0x24;
    map_of(e, map, 3);
    for stale in [0x5000, 0x5003] {
        map_set(e, map, stale, 9);
    }
    if before != 0x100 {
        map_set(e, map, bodies[0], before as u16);
    }

    let world = havok_world(e, &bodies[..2]);
    let world = if kind == 2 { 0 } else { world };
    let cell = cell_of(e, world, interior == 1);
    let current = if kind == 0 { cell } else { dirty(e, 0x60) };
    e.mem.set_u32(area + 0x20, current);
    // An exterior's box comes from one grid cell.
    let mopp = dirty(e, 0x20);
    let list = e.mem.alloc(4);
    e.mem.set_u32(list, bodies[1]);
    e.mem.set_u32(mopp + 8 + 4, list);
    e.mem.set_u16(mopp + 8 + 0xa, 1);
    stand_in(e, CELL_MOPP, 1, move |_, _| mopp.into_ret());
    let slots = e.mem.alloc(4);
    e.mem.set_u32(slots, cell);
    let grid = dirty(e, 0x14);
    e.mem.set_u32(grid + 0xc, 1);
    e.mem.set_u32(grid + 0x10, slots);
    let cell = if kind == 3 { 0 } else { cell };
    vec![area, cell, grid]
}

/// Locals of the update, by the callee that gets them.
fn update_locals(mut diff: Diff) -> Diff {
    for (callee, word, size) in [
        (0x0062_81d0, 3, 0x20),
        (0x0062_7980, 2, 0x20),
        (0x004a_3f10, 0, 0x10),
        (0x0062_e120, 1, 1),
        (0x0062_2570, 0, 1),
        (0x0056_09f0, 0, 1),
        (ARRAY_CONSTRUCT, 0, 0xc),
        (ARRAY_PUSH_BACK, 0, 0xc),
        (ARRAY_PUSH_BACK, 1, 4),
        (ARRAY_RESERVE, 0, 0xc),
        (ARRAY_DESTRUCT, 0, 0xc),
        (0x0062_9ab0, 0, 0xc),
        (0x0062_9f10, 0, 0xc),
        (0x0062_9f10, 1, 4),
        (0x0072_6070, 0, 0xc),
        (AREA_MOVE_BODY, 2, 0xc),
        (MAP_CONSTRUCT, 0, 0x10),
        (MAP_SET, 0, 0x10),
        (MAP_GET, 0, 0x10),
        (MAP_GET, 2, 2),
        (MAP_NEXT, 0, 0x10),
        (MAP_NEXT, 1, 4),
        (MAP_NEXT, 2, 4),
        (MAP_NEXT, 3, 2),
        (MAP_DESTRUCT, 0, 0x10),
        (0x004b_9ba0, 0, 0x10),
        (SIMPLE_ARRAY_CONSTRUCT, 0, 0x10),
        (SIMPLE_ARRAY_ADD, 0, 0x10),
        (SIMPLE_ARRAY_ADD, 1, 4),
        (SIMPLE_ARRAY_DESTRUCT, 0, 0x10),
        (0x0044_ddc0, 0, 0x10),
        (0x0087_7a30, 0, 0x10),
        (0x008c_71b0, 0, 4),
        (0x0043_b4d0, 0, 4),
        (0x004a_3c90, 0, 0x10),
        (0x005d_bf20, 0, 0x10),
        (0x0062_7920, 0, 0x10),
        (0x0062_7920, 1, 0x10),
        (0x0056_1240, 0, 0x10),
        (0x0056_1240, 1, 0x10),
        (0x0056_1690, 1, 0x10),
        (0x0056_16d0, 1, 0x10),
        (0x0056_1730, 0, 0x10),
        (MOTION_LINEAR, 1, 0x10),
    ] {
        diff = diff.local_at(callee, word, size);
    }
    diff
}

#[test]
fn area_bound_update() {
    Diff::new(entry!(
        0x0062_71b0,
        area_bound::update(Ptr<LoadedAreaBound>, u32, Ptr<GridCellArray>)
    ))
    .with(box_locals)
    .with(wall_locals)
    .with(update_locals)
    .trees()
    .family(&CELL_REFS)
    .goes_by_address(&[MAP_REMOVE])
    .inputs(UPDATE_INPUTS)
    .float_sweep(FLOAT_SWEEP)
    .ignore_calls(IN_PLACE)
    .ignore_calls(VELOCITY_IN_PLACE)
    .translation_calls_plainly(COLLIDABLE_LOCK)
    .max_cases(MAX_CASES)
    .setup(touched)
    .run()
    .assert_same();
}

#[test]
fn area_bound_update_reaches() {
    let runs = runs(0x0062_71b0, UPDATE_INPUTS, touched);
    let of = |scenario: u32| {
        runs.iter()
            .find(|run| run.case.word(0) == scenario)
            .unwrap()
    };
    // Bodies turned back, bodies moved and actors warped. A wall overlaps three bodies, the first
    // one twice: it may have touched the wall before or be left alone, and the others may move with
    // it.
    let seen = |scenario: u32| {
        let run = of(scenario);
        (
            run.calls(MOTION_LINEAR, 5),
            run.calls(AREA_MOVE_BODY, 2),
            run.calls(WARP_ACTOR, 2),
        )
    };
    let wanted = [
        (0, (20, 2, 2)),
        (1, (10, 2, 2)),
        (2, (2, 0, 0)),
        (3, (4, 0, 0)),
        (6, (0, 4, 2)),
        (7, (2, 0, 0)),
        (8, (2, 0, 0)),
        (9, (2, 0, 0)),
        (10, (4, 0, 0)),
        (11, (0, 0, 0)),
        (13, (4, 3, 2)),
        (14, (0, 4, 2)),
        (15, (0, 4, 2)),
        (16, (0, 4, 1)),
        (17, (0, 4, 1)),
        (18, (0, 4, 1)),
        (19, (0, 2, 2)),
    ];
    assert_eq!(
        wanted.map(|(scenario, _)| (scenario, seen(scenario))),
        wanted
    );
    // The stale entries are taken out of the map.
    assert_eq!(of(11).calls(MAP_REMOVE, 1), 3);
    // New walls and what they overlap; no box; no cell.
    for (scenario, built, added, removed) in [
        (20, 6, 1, 0),
        (21, 6, 1, 0),
        (24, 0, 0, 0),
        (25, 0, 0, 0),
        (26, 0, 0, 1),
    ] {
        let run = of(scenario);
        assert_eq!(run.calls(PHANTOM_CONSTRUCT, 10), built, "{scenario}");
        assert_eq!(run.calls(AREA_ADD_WALLS, 1), added, "{scenario}");
        assert_eq!(run.calls(AREA_REMOVE_WALLS, 1), removed, "{scenario}");
        assert_eq!(run.calls(ARRAY_PUSH_BACK, 1) > 0, built > 0, "{scenario}");
    }
}
