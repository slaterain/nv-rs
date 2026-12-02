//! Batch 7 of the scene lane: the update slots of the scene graph's other classes
//! (`engine_typed::scene::classes`: the particle system, the lights, the multi-bound node, the
//! temporary node manager), an object's controller list set (`scene::node`), the compound frustum's
//! program building and plane set tests (`engine_typed::culling::compound_build`) and the shadow scene
//! node's shared compound frustum (`engine_typed::scene_node::shared_frustum`), each against its
//! translation. The worlds keep their floats exact where the culling family's native maths runs on
//! both threads' words (no parent, small whole transforms), or run on the other threads' word and,
//! translated, on the main thread's.

use super::*;
use engine_typed::culling::compound_build;
use engine_typed::scene::{classes, node as scene_node_fns};
use engine_typed::scene_node::shared_frustum;

/// Stand-ins of this file: the array slots (allocate, free, regrow) and a temporary node's detach.
const ARRAY_ALLOCATE: u32 = 0x00ff_3c00;
const ARRAY_FREE: u32 = 0x00ff_3c10;
const ARRAY_REALLOCATE: u32 = 0x00ff_3c20;
/// The temporary node's `NiRTTI` record and a page for it.
const TEMP_NODE_RTTI: u32 = 0x0120_2e00;

/// A block allocated for an array: room for `count` plane sets (the larger item).
fn array_allocate(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x3c00, a[1]);
    ret(e.mem.alloc(0x64 * a[1].max(1)))
}

fn array_free(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x3c10, a[1]);
    ret(0)
}

/// The block regrown: a new one of `count` plane sets with the old one's first `count` sets copied.
fn array_reallocate(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x3c20, a[2]);
    let new = e.mem.alloc(0x64 * a[2].max(1));
    let old = e.mem.bytes(a[1], 0x64 * a[2].max(1));
    e.mem.write(new, &old);
    ret(new)
}

/// The child array's remove (`00869260`): the pointer into the word, its slot cleared, the used size
/// down when it was the last.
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

/// A stand-in that logs its words under `TAG` and answers 0.
fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    for w in a {
        log(e, TAG, *w);
    }
    ret(0)
}

/// The world of these tests: the dispatch file's stand-ins, the zero point and identity rotation a
/// world-space particle system takes (as distinct words), the temporary node's record, `DebugBreak`
/// and the stand-ins above.
fn world(e: &mut Engine) {
    pass_stand_ins(e);
    // The `double` constants 0.0 (`01012060`) and 1.0 (`01012070`) the translations read.
    e.map(0x0101_2000, 0x1000);
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    // A node's bound merges its children's (`NiBound::Merge`): the double 0.5 and the threshold 1e-6.
    e.map(0x0101_1000, 0x1000);
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.map(0x011a_b000, 0x1000);
    e.mem.set_u32(0x011a_b3c0, 0x3586_37bd);
    e.map(0x0120_2000, 0x1000);
    words(e, 0x011f_426c, &[0x1111_0001, 0x1111_0002, 0x1111_0003]);
    let rotation: Vec<u32> = (0..9).map(|i| 0x2222_0000 + i).collect();
    words(e, 0x011a_9448, &rotation);
    words(e, TEMP_NODE_RTTI, &[0x7e57, 0]);
    e.register(0x00fd_f0c8, logged::<0xf0c8>);
    e.register(ARRAY_ALLOCATE, array_allocate);
    e.register(ARRAY_FREE, array_free);
    e.register(ARRAY_REALLOCATE, array_reallocate);
    e.register(0x0086_9260, array_remove_at);
}

/// Small whole transform words: rotation, translation, scale (exact in any precision).
const WHOLE_TRANSFORM: [u32; 13] = [ONE, 0, 0, 0, ONE, 0, 0, 0, ONE, TWO, MINUS_ONE, HALF, ONE];

/// An object of `size` bytes with flags, no parent and no collision object, a world bound, the whole
/// transform as its local and world ones.
fn scene_object(e: &mut Engine, size: u32, flags: u32) -> u32 {
    let o = object(e, size);
    e.mem.set_u32(o + 0x30, flags);
    let bound = block(e, 0x10, &[ONE, TWO, HALF, THIRD]);
    e.mem.set_u32(o + 0x20, bound);
    words(e, o + 0x34, &WHOLE_TRANSFORM);
    words(e, o + 0x68, &WHOLE_TRANSFORM);
    o
}

/// A particle system (0x110 bytes): its data's bound from `f` (centre and radius), the world-space
/// and dynamic-bounds flags, the unmodified world transform the whole one, the world scale `scale`.
fn particle_system(
    e: &mut Engine,
    flags: u32,
    world_space: bool,
    dynamic: bool,
    f: [u32; 5],
) -> u32 {
    let o = scene_object(e, 0x110, flags);
    let data = block(e, 0x20, &[0, 0, 0, 0, f[0], f[1], f[2], f[3]]);
    e.mem.set_u32(o + 0xb8, data);
    e.mem.set_u8(o + 0xc4, u8::from(world_space));
    e.mem.set_u8(o + 0xd9, u8::from(dynamic));
    words(e, o + 0xdc, &WHOLE_TRANSFORM);
    e.mem.set_u32(o + 0x98, f[4]);
    o
}

/// The world-data slots a particle system or light may hold: a stand-in, `NiAVObject`'s, the
/// particle system's, the point, directional and spot lights'.
const WORLD_DATA_SLOTS: &[u32] = &[
    0,
    0x00a6_8c60,
    0x00c1_add0,
    0x00a7_d7a0,
    0x00a7_5cb0,
    0x00a9_4d90,
];

// ---- The particle system ----

#[test]
fn scene_particles_world_data() {
    // World space or not.
    Diff::new(entry!(
        0x00c1_add0,
        classes::particles_world_data(Ptr<_>, u32)
    ))
    .common(0x00c1_add0)
    .inputs(&[Input::Flag, Input::Of(&[0, 0x55])])
    .setup(|e, case| {
        world(e);
        let o = particle_system(e, 0, case.word(0) != 0, false, [ONE, TWO, HALF, ONE, TWO]);
        vec![o, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_particles_world_bound() {
    // World space or not; dynamic bounds or not; the data's bound and the world scale (any floats
    // with dynamic bounds: each one product; whole ones moved by the whole transform otherwise); the
    // geometry's own pass held (flag bit 19) or not.
    Diff::new(entry!(0x00c1_af60, classes::particles_world_bound(Ptr<_>)))
        .common(0x00c1_af60)
        // Two NaN factors: the x87 keeps the larger payload, `f32` the first.
        .allow_nan_payloads()
        .inputs(&inputs(&[
            &[Input::Flag, Input::Flag, Input::Of(&[0, 0x8_0000])],
            &[
                Input::F32,
                Input::F32Swept(ONE),
                Input::F32,
                Input::F32Swept(HALF),
                Input::F32Swept(TWO),
            ],
        ]))
        .max_cases(256)
        .setup(|e, case| {
            world(e);
            let dynamic = case.word(1) != 0;
            let f = if dynamic {
                [
                    bits(case, 3),
                    bits(case, 4),
                    bits(case, 5),
                    bits(case, 6),
                    bits(case, 7),
                ]
            } else {
                [ONE, MINUS_ONE, TWO, HALF, ONE]
            };
            let o = particle_system(e, case.word(2), case.word(0) != 0, dynamic, f);
            vec![o]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_particles_update_selected() {
    // The data's skip byte; flag bit 2; the world data slot (a stand-in, the particle system's).
    Diff::new(entry!(
        0x00c1_af20,
        classes::particles_update_selected(Ptr<_>, Ptr<_>, u32)
    ))
    .common(0x00c1_af20)
    .inputs(&[Input::Of(DATA_FLAGS), Input::Of(&[0, 4, 0x14]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let o = particle_system(e, case.word(1), true, false, [ONE, TWO, HALF, ONE, TWO]);
        if case.word(2) != 0 {
            set_slot(e, o, 0xb8, 0x00c1_add0);
        }
        vec![o, block(e, 8, &[ONE, case.word(0)]), 3]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_particles_selective_flags() {
    // The flags before; the three answer bytes apart, or the first and third the same byte (read
    // back: the third's 0 clears bit 1).
    Diff::new(entry!(
        0x00c1_b020,
        classes::particles_selective_flags(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .common(0x00c1_b020)
    .inputs(&[Input::Of(&[0, 2, 0x12, 0xffff_ffff]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let o = particle_system(e, case.word(0), false, false, [ONE, TWO, HALF, ONE, TWO]);
        let first = block(e, 4, &[0x0101_0101]);
        let third = if case.word(1) != 0 {
            first
        } else {
            block(e, 4, &[0x0101_0101])
        };
        vec![o, first, block(e, 4, &[7]), third]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_particles_rtti() {
    Diff::new(entry!(0x00c1_b5b0, classes::particles_rtti() -> Ptr<_>))
        .common(0x00c1_b5b0)
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

// ---- The lights ----

/// A light (0x110 bytes) with its revision word.
fn light(e: &mut Engine, revision: u32) -> u32 {
    let l = scene_object(e, 0x110, 0);
    e.mem.set_u32(l + 0xa8, revision);
    l
}

#[test]
fn scene_point_light_world_data() {
    Diff::new(entry!(
        0x00a7_d7a0,
        classes::point_light_world_data(Ptr<_>, u32)
    ))
    .common(0x00a7_d7a0)
    .inputs(&[Input::Of(&[0, 7, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        vec![light(e, case.word(0)), 9]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_directional_light_world_data() {
    // The revision (and its wrap); the rotation's first column a signalling NaN or not (quieted).
    Diff::new(entry!(
        0x00a7_5cb0,
        classes::directional_light_world_data(Ptr<_>, u32)
    ))
    .common(0x00a7_5cb0)
    .inputs(&[
        Input::Of(&[0, 0xffff_ffff]),
        Input::Of(&[ONE, 0x7f80_0001, 0xff80_0002]),
    ])
    .setup(|e, case| {
        world(e);
        let l = light(e, case.word(0));
        // The local rotation's first column becomes the world one (no parent).
        words(
            e,
            l + 0x34,
            &[case.word(1), 0, 0, HALF, ONE, 0, case.word(1), 0, ONE],
        );
        vec![l, 2]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_spot_light_world_data() {
    Diff::new(entry!(
        0x00a9_4d90,
        classes::spot_light_world_data(Ptr<_>, u32)
    ))
    .common(0x00a9_4d90)
    .inputs(&[Input::Of(&[0, 0xffff_fffe]), Input::Of(&[ONE, 0x7f80_0001])])
    .setup(|e, case| {
        world(e);
        let l = light(e, case.word(0));
        words(
            e,
            l + 0x34,
            &[case.word(1), 0, 0, HALF, ONE, 0, TWO, 0, ONE],
        );
        vec![l, 4]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_world_data_slots() {
    // The typed passes reach each class's world data through the slot (`walk::world_data`): a plain
    // object's downward pass with each world-data body in place.
    Diff::new(entry!(
        0x00a5_9f90,
        engine_typed::scene::walk::object_update_downward(Ptr<_>, Ptr<_>, u32)
    ))
    .common(0x00a5_9f90)
    .inputs(&[Input::Of(WORLD_DATA_SLOTS), Input::Of(&[0, 0x00c1_af60])])
    .setup(|e, case| {
        world(e);
        let o = particle_system(e, 0, true, true, [ONE, TWO, HALF, ONE, TWO]);
        e.mem.set_u32(o + 0xa8, 5);
        if case.word(0) != 0 {
            set_slot(e, o, 0xb8, case.word(0));
        }
        if case.word(1) != 0 {
            set_slot(e, o, 0xbc, case.word(1));
        }
        vec![o, block(e, 8, &[ONE, 0]), 0]
    })
    .run()
    .assert_same();
}

// ---- The multi-bound node ----

/// A multi-bound node: [`node`]'s with `children` children (child 0's radius `radius`), the flags,
/// and a multi-bound (none, without a shape, with a logging shape) at +0xac.
fn multi_bound_node(e: &mut Engine, flags: u32, children: u32, radius: u32, multi: u32) -> u32 {
    let n = node(e, flags, children, radius);
    let mb = match multi {
        0 => 0,
        1 => block(e, 0x10, &[0, 1, 0, 0]),
        _ => {
            let shape = object(e, 0x40);
            block(e, 0x10, &[0, 1, 0, shape])
        }
    };
    e.mem.set_u32(n + 0xac, mb);
    n
}

#[test]
fn scene_multi_bound_world_bound() {
    // The flags (bound held or not); children (none, one, three with a null); child 0's radius
    // (zero, a float, a NaN); the multi-bound. Bit for bit on the other threads' word.
    Diff::new(entry!(
        0x00c4_7250,
        classes::multi_bound_world_bound(Ptr<_>)
    ))
    .common(0x00c4_7250)
    .other_threads()
    .inputs(&[
        Input::Of(&[0, 0x8_0000, 0x8_2000]),
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, ONE, 0x7fc0_0000, 0x7f80_0001]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        vec![multi_bound_node(
            e,
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
        )]
    })
    .run()
    .assert_same();
    // On the main thread's word with the culling family's maths translated on both sides.
    Diff::new(entry!(
        0x00c4_7250,
        classes::multi_bound_world_bound(Ptr<_>)
    ))
    .culling_translated(0x00c4_7250)
    .goes_by_address(&[0x0054_67e0])
    .main_thread(0)
    .inputs(&[
        Input::Of(&[0x8_0000]),
        Input::Of(&[1, 3]),
        Input::Of(&[0, ONE]),
        Input::Of(&[0, 2]),
    ])
    .setup(|e, case| {
        world(e);
        vec![multi_bound_node(
            e,
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
        )]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_multi_bound_update_downward() {
    // The data's flags; the bound slot a stand-in or the multi-bound node's; the multi-bound.
    Diff::new(entry!(
        0x00c3_a5b0,
        classes::multi_bound_update_downward(Ptr<_>, u32, u32)
    ))
    .common(0x00c3_a5b0)
    .other_threads()
    .inputs(&[Input::Of(DATA_FLAGS), Input::Flag, Input::Of(&[0, 2])])
    .setup(|e, case| {
        world(e);
        let n = multi_bound_node(e, 0x8_0000, 3, ONE, case.word(2));
        if case.word(1) != 0 {
            set_slot(e, n, 0xbc, 0x00c4_7250);
        }
        vec![n, block(e, 8, &[ONE, case.word(0)]), 1]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_multi_bound_update_upward() {
    // The bound slot a stand-in or the multi-bound node's; no parent, a plain one, or a multi-bound
    // node whose upward pass is the native one (so the node pass's walk::upward answers it in place).
    Diff::new(entry!(
        0x00c3_a5e0,
        classes::multi_bound_update_upward(Ptr<_>)
    ))
    .common(0x00c3_a5e0)
    .other_threads()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let n = multi_bound_node(e, 0x8_0000, 1, ONE, 2);
        if case.word(0) != 0 {
            set_slot(e, n, 0xbc, 0x00c4_7250);
        }
        let parent = match case.word(1) {
            0 => 0,
            1 => object(e, 0xc4),
            _ => {
                let p = multi_bound_node(e, 0x8_0000, 1, ONE, 2);
                set_slot(e, p, 0xfc, 0x00c3_a5e0);
                set_slot(e, p, 0xbc, 0x00c4_7250);
                p
            }
        };
        if parent != 0 {
            e.mem.set_u32(n + 0x18, parent);
        }
        vec![n]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_multi_bound_rtti() {
    Diff::new(entry!(
        0x00c4_7650,
        classes::multi_bound_rtti(Ptr<_>) -> u32
    ))
    .common(0x00c4_7650)
    .setup(|e, _| {
        world(e);
        vec![object(e, 0xc4)]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_fade_node_rtti() {
    Diff::new(entry!(0x00b4_e1d0, classes::fade_node_rtti(Ptr<_>) -> u32))
        .common(0x00b4_e1d0)
        .setup(|e, _| {
            world(e);
            vec![object(e, 0xc4)]
        })
        .run()
        .assert_same();
}

// ---- The temporary node manager ----

/// A temporary node manager: [`node`]'s with four children (child 1 null); child 0 a temporary
/// node, child 2 derived from one, child 3 another class; their times left from `times`, the
/// manager's last time `last`; its detach slot a stand-in or `NiNode`'s.
fn temp_manager(e: &mut Engine, last: u32, times: [u32; 3], detach: bool) -> u32 {
    let n = node(e, 0, 4, ONE);
    e.mem.set_u32(n + 0xac, last);
    // The child array's object (the remove reads its block at +4 and used size at +0xa).
    let derived = block(e, 8, &[0x0de7, TEMP_NODE_RTTI]);
    let other = block(e, 8, &[0x07e4, 0]);
    let base = e.mem.u32(n + 0xa0);
    for (i, record) in [(0u32, TEMP_NODE_RTTI), (2, derived), (3, other)] {
        let child = e.mem.u32(base + 4 * i);
        e.mem.set_u32(child + 0x40, record);
        e.mem.set_u32(child + 4, 1);
        e.mem.set_u32(child + 0xac, times[(i as usize).div_ceil(2)]);
    }
    if detach {
        set_slot(e, n, 0xec, 0x00a5_e690);
    }
    n
}

/// The times the cases choose from: none passed (0.0), some, a NaN, more than is left.
const TIMES: &[u32] = &[0, ONE, HALF, TWO, 0x7fc0_0000];

#[test]
fn scene_temp_remove_expired() {
    // The manager's last time (0.0 keeps the time passed at 0.0); the new time; the nodes' times
    // left (above, at and below the time passed, a NaN); the detach a stand-in or `NiNode`'s.
    Diff::new(entry!(0x00c4_4ed0, classes::remove_expired(Ptr<_>, f32)))
        .common(0x00c4_4ed0)
        // Two NaN operands: the x87 keeps the larger payload, `f32` the first.
        .allow_nan_payloads()
        .inputs(&[
            Input::Of(&[0, HALF, ONE, 0x7f80_0001]),
            Input::Of(&[ONE, TWO, 0x7f80_0001]),
            Input::Of(TIMES),
            Input::Of(TIMES),
            Input::Flag,
        ])
        .max_cases(400)
        .setup(|e, case| {
            world(e);
            let times = [case.word(2), case.word(3), HALF];
            let n = temp_manager(e, case.word(0), times, case.word(4) != 0);
            vec![n, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn scene_temp_update_downward() {
    Diff::new(entry!(
        0x00c4_4e40,
        classes::temp_update_downward(Ptr<_>, u32, u32)
    ))
    .common(0x00c4_4e40)
    .other_threads()
    .inputs(&[Input::Of(DATA_FLAGS), Input::Of(&[HALF, TWO]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let n = temp_manager(e, HALF, [ONE, TWO, HALF], case.word(2) != 0);
        vec![n, block(e, 8, &[case.word(1), case.word(0)]), 1]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_temp_update_selected() {
    Diff::new(entry!(
        0x00c4_4e70,
        classes::temp_update_selected(Ptr<_>, u32, u32)
    ))
    .common(0x00c4_4e70)
    .other_threads()
    .inputs(&[Input::Of(DATA_FLAGS), Input::Of(&[HALF, TWO]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let n = temp_manager(e, HALF, [ONE, TWO, HALF], case.word(2) != 0);
        e.mem.set_u32(n + 0x30, 0x1e);
        vec![n, block(e, 8, &[case.word(1), case.word(0)]), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_temp_update_rigid() {
    Diff::new(entry!(
        0x00c4_4ea0,
        classes::temp_update_rigid(Ptr<_>, u32, u32)
    ))
    .common(0x00c4_4ea0)
    .other_threads()
    .inputs(&[Input::Of(DATA_FLAGS), Input::Of(&[HALF, TWO]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let n = temp_manager(e, HALF, [ONE, TWO, HALF], case.word(2) != 0);
        e.mem.set_u32(n + 0x30, 0x1e);
        vec![n, block(e, 8, &[case.word(1), case.word(0)]), 1]
    })
    .run()
    .assert_same();
}

#[test]
fn scene_class_slots_in_walks() {
    // A node's downward, selected and rigid passes reach the classes' passes through the slots: child 0
    // a multi-bound node (its bound slot the native one) or a temporary node manager, child 2 a particle
    // system (its world data and bound slots the native ones; its selected pass in the rigid slot too).
    for (function, slot, first_class, third_class) in [
        (0x00a5_dd70u32, 0xa4u32, 0x00c3_a5b0u32, 0x00c1_ad90u32),
        (0x00a5_dd70, 0xa4, 0x00c4_4e40, 0x00c1_ad90),
        (0x00a5_ded0, 0xa8, 0x00c4_4e70, 0x00c1_af20),
        (0x00a5_e1f0, 0xac, 0x00c4_4ea0, 0x00c1_af20),
    ] {
        let d = match function {
            0x00a5_dd70 => Diff::new(entry!(
                0x00a5_dd70,
                engine_typed::dispatch::scene::update_downward(Ptr<_>, u32, u32)
            )),
            0x00a5_ded0 => Diff::new(entry!(
                0x00a5_ded0,
                engine_typed::dispatch::scene::update_selected_downward(Ptr<_>, u32, u32)
            )),
            _ => Diff::new(entry!(
                0x00a5_e1f0,
                engine_typed::scene::passes::node_update_rigid(Ptr<_>, u32, u32)
            )),
        };
        d.common(function)
            .other_threads()
            .inputs(&[Input::Of(DATA_FLAGS)])
            .setup(move |e, case| {
                world(e);
                let n = node(e, 0x8_0016, 3, ONE);
                let base = e.mem.u32(n + 0xa0);
                let first = if first_class == 0x00c3_a5b0 {
                    let m = multi_bound_node(e, 0x8_0000, 3, ONE, 0);
                    set_slot(e, m, 0xbc, 0x00c4_7250);
                    m
                } else {
                    temp_manager(e, HALF, [ONE, TWO, HALF], true)
                };
                e.mem.set_u32(first + 0x30, e.mem.u32(first + 0x30) | 0x2);
                set_slot(e, first, slot, first_class);
                e.mem.set_u32(base, first);
                let third = particle_system(e, 0x6, true, true, [ONE, TWO, HALF, ONE, TWO]);
                set_slot(e, third, slot, third_class);
                set_slot(e, third, 0xb8, 0x00c1_add0);
                set_slot(e, third, 0xbc, 0x00c1_af60);
                e.mem.set_u32(base + 8, third);
                vec![n, block(e, 8, &[ONE, case.word(0)]), 0]
            })
            .run()
            .assert_same();
    }
}

// ---- An object's controller list ----

#[test]
fn scene_set_controllers() {
    // The old controller (none, the same, another); the new one (none, one).
    Diff::new(entry!(
        0x00a5_c000,
        scene_node_fns::set_controllers(Ptr<_>, u32)
    ))
    .common(0x00a5_c000)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let o = object(e, 0x40);
        let new = if case.word(1) != 0 {
            let c = object(e, 0x40);
            e.mem.set_u32(c + 4, 1);
            c
        } else {
            0
        };
        let old = match case.word(0) {
            0 => 0,
            1 => new,
            _ => {
                let c = object(e, 0x40);
                e.mem.set_u32(c + 4, 1);
                c
            }
        };
        e.mem.set_u32(o + 0xc, old);
        vec![o, new]
    })
    .run()
    .assert_same();
}

// ---- The compound frustum's program ----

/// The programs the cases choose from (operation codes; a test's next entry is its plane set): none;
/// a portal; a union of a portal and an occluder; empty groups; a nested empty group; an
/// intersection spanning the list; a union spanning it; a union not spanning it; unbalanced groups.
const PROGRAMS: &[&[u32]] = &[
    &[],
    &[7, 0, 2],
    &[5, 7, 0, 8, 1, 6],
    &[4, 6, 5, 6, 7, 1],
    &[5, 4, 6, 6, 8, 0],
    &[4, 7, 0, 6],
    &[5, 7, 0, 6],
    &[5, 7, 0, 6, 8, 1],
    &[6, 4, 4],
];

/// An array (`BSSimpleArray`, 0x10 bytes at `at`) with the logging slots, a buffer of `reserved`
/// items of `item` bytes (each word distinct) and `size` in use.
fn array(e: &mut Engine, at: u32, item: u32, size: u32, reserved: u32) {
    let vt = vtable(e);
    e.mem.set_u32(vt + 4, ARRAY_ALLOCATE);
    e.mem.set_u32(vt + 8, ARRAY_FREE);
    e.mem.set_u32(vt + 0xc, ARRAY_REALLOCATE);
    let buffer = if reserved == 0 {
        0
    } else {
        let b = e.mem.alloc(item * reserved);
        for w in 0..item * reserved / 4 {
            e.mem.set_u32(b + 4 * w, 0x4400_0000 + w);
        }
        b
    };
    words(e, at, &[vt, buffer, size, reserved]);
}

/// A compound frustum with program `program` (its codes in use; `tight` leaves no room beyond them)
/// and `planes` plane sets.
fn frustum(e: &mut Engine, program: u32, planes: u32, tight: bool) -> u32 {
    let f = e.mem.alloc(0xa4);
    let codes = PROGRAMS[program as usize];
    let ops = codes.len() as u32;
    // Tight: no room beyond what is in use (one at least: an empty list still has its buffer).
    let op_room = if tight { ops.max(1) } else { ops + 24 };
    array(e, f + 0x14, 0xc, ops, op_room);
    let plane_room = if tight { planes.max(1) } else { planes + 6 };
    array(e, f + 4, 0x64, planes, plane_room);
    let buffer = e.mem.u32(f + 0x18);
    for (i, &code) in (0u32..).zip(codes) {
        e.mem.set_u32(buffer + 0xc * i, code);
    }
    e.mem.set_u8(f, 1);
    e.mem.set_u32(f + 0x24, planes);
    e.mem.set_u32(f + 0x28, ops);
    f
}

/// The programs and the two room choices every program test takes.
fn program_inputs() -> Vec<Input> {
    vec![Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]), Input::Flag]
}

#[test]
fn compound_start_group_intersection() {
    Diff::new(entry!(
        0x00c4_7a00,
        compound_build::start_group_intersection(Ptr<_>)
    ))
    .common(0x00c4_7a00)
    .inputs(&program_inputs())
    .setup(|e, case| {
        world(e);
        vec![frustum(e, case.word(0), 2, case.word(1) != 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn compound_start_group_union() {
    Diff::new(entry!(
        0x00c4_7a70,
        compound_build::start_group_union(Ptr<_>)
    ))
    .common(0x00c4_7a70)
    .inputs(&program_inputs())
    .setup(|e, case| {
        world(e);
        vec![frustum(e, case.word(0), 2, case.word(1) != 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn compound_end_group() {
    Diff::new(entry!(0x00c4_7ae0, compound_build::end_group(Ptr<_>)))
        .common(0x00c4_7ae0)
        .inputs(&program_inputs())
        .setup(|e, case| {
            world(e);
            vec![frustum(e, case.word(0), 2, case.word(1) != 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn compound_add_compound_frustum() {
    // This program and the other's; this frustum's plane sets (none, two) and the other's (none,
    // three); room or none.
    Diff::new(entry!(
        0x00c4_8800,
        compound_build::add_compound_frustum(Ptr<_>, Ptr<_>)
    ))
    .common(0x00c4_8800)
    .inputs(&[
        Input::Of(&[0, 2, 7]),
        Input::Of(&[0, 1, 2, 4]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        let tight = case.word(4) != 0;
        let this = frustum(e, case.word(0), case.word(2), tight);
        let other = frustum(e, case.word(1), case.word(3), false);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn compound_shift_ops() {
    // The program; the shift (a gap of one, two or twelve, none, one or three taken out, more than
    // there are); clear or not; room or none.
    Diff::new(entry!(
        0x00c4_8a10,
        compound_build::shift_ops(Ptr<_>, i32, bool)
    ))
    .common(0x00c4_8a10)
    .inputs(&[
        Input::Of(&[0, 2, 3, 7]),
        Input::Of(&[1, 2, 12, 0, 0xffff_ffff, 0xffff_fffd, 0xffff_fff0]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        let f = frustum(e, case.word(0), 2, case.word(3) != 0);
        vec![f, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn compound_wrap_in_union() {
    Diff::new(entry!(0x00c4_8b90, compound_build::wrap_in_union(Ptr<_>)))
        .common(0x00c4_8b90)
        .inputs(&program_inputs())
        .setup(|e, case| {
            world(e);
            vec![frustum(e, case.word(0), 2, case.word(1) != 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn compound_wrap_in_intersection() {
    Diff::new(entry!(
        0x00c4_8ca0,
        compound_build::wrap_in_intersection(Ptr<_>)
    ))
    .common(0x00c4_8ca0)
    .inputs(&program_inputs())
    .setup(|e, case| {
        world(e);
        vec![frustum(e, case.word(0), 2, case.word(1) != 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn compound_count_tests() {
    Diff::new(entry!(
        0x00c4_8fe0,
        compound_build::count_tests(Ptr<_>) -> i32
    ))
    .common(0x00c4_8fe0)
    .inputs(&program_inputs())
    .setup(|e, case| {
        world(e);
        vec![frustum(e, case.word(0), 2, case.word(1) != 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn compound_remove_empty_groups() {
    Diff::new(entry!(
        0x00c4_9700,
        compound_build::remove_empty_groups(Ptr<_>)
    ))
    .common(0x00c4_9700)
    .inputs(&program_inputs())
    .setup(|e, case| {
        world(e);
        vec![frustum(e, case.word(0), 2, case.word(1) != 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn compound_check_groups() {
    Diff::new(entry!(0x00c4_9f10, compound_build::check_groups(Ptr<_>)))
        .common(0x00c4_9f10)
        .inputs(&program_inputs())
        .setup(|e, case| {
            world(e);
            vec![frustum(e, case.word(0), 2, case.word(1) != 0)]
        })
        .run()
        .assert_same();
}

/// A plane set: six planes from `normals` (each a whole axis direction) with constants `c`, the
/// active mask `mask`.
fn plane_set(e: &mut Engine, c: u32, mask: u32) -> u32 {
    let p = e.mem.alloc(0x64);
    let normals = [
        [ONE, 0, 0],
        [MINUS_ONE, 0, 0],
        [0, ONE, 0],
        [0, MINUS_ONE, 0],
        [0, 0, ONE],
        [0, 0, MINUS_ONE],
    ];
    for (i, n) in (0u32..).zip(normals) {
        words(e, p + 16 * i, &[n[0], n[1], n[2], c]);
    }
    e.mem.set_u32(p + 0x60, mask);
    p
}

/// The bound and plane inputs: the bound's centre on x, its radius, the planes' constant, the mask.
fn bound_inputs() -> Vec<Input> {
    vec![
        Input::Of(&[0, TWO, 0xc0a0_0000]),
        Input::Of(&[HALF, 0x4100_0000]),
        Input::Of(&[MINUS_ONE, 0xc080_0000]),
        Input::Of(&[0, 1, 0x15, 0x3f, 0x2a]),
    ]
}

#[test]
fn compound_bound_in_planes() {
    Diff::new(entry!(
        0x00c4_a6e0,
        compound_build::bound_in_planes(Ptr<_>, Ptr<_>, Ptr<_>) -> bool
    ))
    .common(0x00c4_a6e0)
    .inputs(&bound_inputs())
    .setup(|e, case| {
        world(e);
        let bound = block(e, 0x10, &[case.word(0), 0, 0, case.word(1)]);
        let planes = plane_set(e, case.word(2), case.word(3));
        vec![0x0bad_f00d, bound, planes]
    })
    .run()
    .assert_same();
}

#[test]
fn compound_bound_past_occluder() {
    Diff::new(entry!(
        0x00c4_a790,
        compound_build::bound_past_occluder(Ptr<_>, Ptr<_>, Ptr<_>) -> bool
    ))
    .common(0x00c4_a790)
    .inputs(&bound_inputs())
    .setup(|e, case| {
        world(e);
        let bound = block(e, 0x10, &[case.word(0), 0, 0, case.word(1)]);
        let planes = plane_set(e, case.word(2), case.word(3));
        vec![0x0bad_f00d, bound, planes]
    })
    .run()
    .assert_same();
}

// ---- The shadow scene node's shared compound frustum ----

/// The culling family's frustum functions the build calls, standing in here (their own tests are
/// above), and the op list's preparation.
const SHARED_FRUSTUM_CALLS: &[u32] = &[
    0x00c4_7980,
    0x00c4_7a70,
    0x00c4_8800,
    0x00c4_7ae0,
    0x00c4_9700,
];

/// A room of the portal graph: none, one in view with a frustum (its `iFreeOp` `ops`), out of view
/// with one (a room in view always has one: the exe reads it).
fn room(e: &mut Engine, kind: u32, ops: u32) -> u32 {
    if kind == 0 {
        return 0;
    }
    let r = e.mem.alloc(0xd0);
    let record = block(e, 0xc, &[0, 0, u32::from(kind != 3)]);
    let object = block(e, 0x10, &[0, 0, 0, record]);
    e.mem.set_u32(r + 0xac, object);
    if kind != 2 {
        let f = block(e, 0x30, &[]);
        e.mem.set_u32(f + 0x28, ops);
        e.mem.set_u32(r + 0xcc, f);
    }
    r
}

#[test]
fn scene_node_build_shared_compound_frustum() {
    // The two rooms (none, in view with a frustum, out of view); the first room's frustum culling
    // nothing or not; the node's unbound space in view or not, and its own frustum's operations (+0x160:
    // none or some).
    Diff::new(entry!(
        0x00b5_ba80,
        shared_frustum::build_shared_compound_frustum(Ptr<_>, u32, u32)
    ))
    .family(&engine_typed::scene_node::SCENE_NODE)
    .family(&leaf::LEAVES)
    .goes_by_address(SHARED_FRUSTUM_CALLS)
    .max_calls(MAX_CALLS)
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 3]),
        Input::Flag,
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        for (address, f) in [
            (0x00c4_7980u32, logged::<0x7980> as AbiFn),
            (0x00c4_7a70, logged::<0x7a70>),
            (0x00c4_8800, logged::<0x8800>),
            (0x00c4_7ae0, logged::<0x7ae0>),
            (0x00c4_9700, logged::<0x9700>),
            (0x00c4_9850, logged::<0x9850>),
        ] {
            e.register(address, f);
        }
        let node = e.mem.alloc(0x200);
        e.mem.set_u8(node + 0x1dc, case.word(3) as u8);
        e.mem.set_u32(node + 0x160, case.word(4));
        let portal = e.mem.alloc(0x110);
        let target = e.mem.alloc(0xb0);
        let compound = e.mem.alloc(0xa4);
        e.mem.set_u32(target + 0xac, compound);
        e.mem.set_u32(portal + 0x104, target);
        let first = room(e, case.word(0), case.word(2));
        let second = room(e, case.word(1), 3);
        e.mem.set_u32(portal + 0xfc, first);
        e.mem.set_u32(portal + 0x100, second);
        vec![node, 0x00ca_3e7a, portal]
    })
    .run()
    .assert_same();
}
