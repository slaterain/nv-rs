//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod bhkragdollcontroller {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const NEG_HALF_LANES: u32 = 0x010c_71e0;
    const ROOT_HALF: u32 = 0x0101_6248;
    const ROOT_THREE: u32 = 0x0101_7718;
    const TARGET_CLAMP_DISTANCE: u32 = 0x011b_05a8;
    const TARGET_OFFSET_NEGATIVE: u32 = 0x0102_caf8;
    const TARGET_OFFSET_POSITIVE: u32 = 0x0101_712c;
    const TRANSFORM_POINT: u32 = 0x00c7_f7a0;
    const TRANSFORM_POINT_INVERSE: u32 = 0x00c7_f840;
    const VECTOR_FILL: u32 = 0x0101_1d78;
    fn load4(e: &Engine, address: u32) -> [f32; 4] {
        [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
    }
    fn store4(e: &mut Engine, address: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Scene {
        seen: Seen,
        this: u32,
        pose: u32,
        outputs: u32,
        locals: u32,
        flags: u32,
        solved: Rc<Cell<u8>>,
        scribble: Rc<Cell<bool>>,
        check: Rc<Cell<u8>>,
        angle: Rc<Cell<f64>>,
        vector: u32,
    }
    type Seen = crate::Observations<(u32, Vec<u32>)>;
    const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
    const LOOK_AT_ACCESS_MODEL_SPACE: u32 = 0x00cd_ad80;
    const LOOK_AT_ANGLE_LIMIT: u32 = 0x0126_7d3c;
    const LOOK_AT_REFERENCE: u32 = 0x0126_7e30;
    const LOOK_AT_SOLVE: u32 = 0x00ce_0290;
    const MASK_XYZ_LANES: u32 = 0x010c_4c10;
    const ONE_LANES: u32 = 0x010c_7170;
    const POSE_BONE_TRANSFORM: u32 = 0x00cd_a8e0;
    const QUATERNION_ABS_MASK: u32 = 0x0101_7d10;
    const QUATERNION_CHECK: u32 = 0x00cb_24c0;
    const QUATERNION_TOLERANCE: u32 = 0x0101_7d00;
    const SIGN_LANES: u32 = 0x010c_44d0;
    const SIGN_XYZ_LANES: u32 = 0x010c_4c00;
    const UNIT_QUATERNION: u32 = 0x010c_71b0;
    const BONE_INFO: u32 = 0x5555;
    fn fill(e: &mut Engine, address: u32, words: [u32; 4]) {
        for (lane, word) in words.into_iter().enumerate() {
            e.mem.set_u32(address + 4 * lane as u32, word);
        }
    }
    #[test]
    fn bhk_ragdoll_controller_adjust_current_target() {
        Diff::new(entry!(
            0x00c7_8160,
            conversion_ops::bhkragdollcontroller::bhk_ragdoll_controller_adjust_current_target(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let inverse_point: [f32; 4] = [0.0, 3.0, 0.0, 0.0];
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(ROOT_THREE, 3.0f32);
            e.set_global(ROOT_HALF, 0.5f32);
            e.set_global(VECTOR_FILL, 0.0f32);
            e.set_global(TARGET_CLAMP_DISTANCE, 10.0f32);
            e.set_global(TARGET_OFFSET_POSITIVE, 0.5f32);
            e.set_global(TARGET_OFFSET_NEGATIVE, -0.25f32);
            for lane in 0..4 {
                e.mem.set_f32(NEG_HALF_LANES + 4 * lane, -0.5);
            }
            let seen: Seen = Rc::new(RefCell::new(Vec::new()));
            let this = e.mem.alloc(0x400);
            let pose = e.mem.alloc(0x40);
            let transforms = e.mem.alloc(0x100);
            let flags = e.mem.alloc(0x20);
            e.mem.set_u32(pose + 0x10, transforms);
            e.mem.set_u32(pose + 0x1c, flags);
            e.mem.set_u32(this + 0x88, pose);
            e.mem.set_u16(this + 0x144, 1);
            let bone_transform = transforms + 0x30;
            store4(e, bone_transform + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store4(e, this + 0x20, [0.0, 0.0, 0.0, 1.0]);
            let log = Rc::clone(&seen);
            e.register_double(TRANSFORM_POINT_INVERSE, move |e, a| {
                log.borrow_mut().push((TRANSFORM_POINT_INVERSE, a.to_vec()));
                store4(e, a[0], inverse_point);
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(TRANSFORM_POINT, move |e, a| {
                log.borrow_mut().push((TRANSFORM_POINT, a.to_vec()));
                let lanes = load4(e, a[2]);
                store4(e, a[0], lanes);
                Ret::default()
            });
            store4(e, this + 0xd0, [1.0, 2.0, 3.0, 0.0]);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00c7_f840, 0x00c7_f7a0])
        .run()
        .assert_same();
    }
    #[test]
    fn the_solver_gets_the_axis_the_target_and_the_bone_info() {
        Diff::new(
            entry!(0x00c7_8610, conversion_ops::bhkragdollcontroller::the_solver_gets_the_axis_the_target_and_the_bone_info(Ptr, u32, u32) -> bool),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let index: u32 = 0;
                let inverse_point: [f32; 4] = [1.0, 2.0, 3.0, 0.0];
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(VECTOR_FILL, 0.0f32);
                e.set_global(ROOT_THREE, 3.0f32);
                e.set_global(ROOT_HALF, 0.5f32);
                e.set_global(QUATERNION_TOLERANCE, 0.001f32);
                e.set_global(LOOK_AT_ANGLE_LIMIT, 10.0f32);
                e.set_global(DEGREES_TO_RADIANS, 0.017453292519943295f64);
                for lane in 0..4 {
                    e.mem.set_f32(NEG_HALF_LANES + 4 * lane, -0.5);
                    e.mem.set_f32(ONE_LANES + 4 * lane, 1.0);
                    e.mem.set_u32(QUATERNION_ABS_MASK + 4 * lane, 0x7fff_ffff);
                }
                fill(e, SIGN_LANES, [0x8000_0000; 4]);
                fill(
                    e,
                    SIGN_XYZ_LANES,
                    [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
                );
                fill(e, MASK_XYZ_LANES, [u32::MAX, u32::MAX, u32::MAX, 0]);
                store4(e, LOOK_AT_REFERENCE, [0.0, 0.0, 0.0, 1.0]);
                store4(e, UNIT_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
                let seen: Seen = Rc::new(RefCell::new(Vec::new()));
                let this = e.mem.alloc(0x400);
                let entry = this + index * 0x50;
                let block = this + (index * 5 + 0xf) * 0x10;
                let pose = e.mem.alloc(0x40);
                let skeleton = e.mem.alloc(0x40);
                let parents = e.mem.alloc(0x10);
                let outputs = e.mem.alloc(0x30 * 4);
                let locals = e.mem.alloc(0x30 * 4);
                let flags = e.mem.alloc(0x20);
                e.mem.set_u32(pose, skeleton);
                e.mem.set_u32(pose + 4, outputs);
                e.mem.set_u32(pose + 0x10, locals);
                e.mem.set_u32(pose + 0x1c, flags);
                e.mem.set_u32(skeleton + 0xc, parents);
                e.mem.set_u32(skeleton + 0x1c, 3);
                e.mem.set_u16(parents, 0xffff);
                e.mem.set_u16(parents + 2, 0);
                e.mem.set_u16(parents + 4, 1);
                for bone in 0..3 {
                    store4(e, outputs + 0x30 * bone + 0x10, [0.0, 0.0, 0.0, 1.0]);
                    store4(e, outputs + 0x30 * bone + 0x20, [1.0; 4]);
                }
                e.mem.set_u32(block, pose);
                e.mem.set_u16(entry + 0xf4, 1);
                e.mem.set_u16(entry + 0xf6, 0);
                store4(e, entry + 0x100, [0.0, 1.0, 0.0, 0.0]);
                store4(e, entry + 0x120, [0.0, 0.0, 0.0, 1.0]);
                let vector = e.mem.alloc(0x10);
                let solved = Rc::new(Cell::new(1u8));
                let scribble = Rc::new(Cell::new(false));
                let check = Rc::new(Cell::new(1u8));
                let angle = Rc::new(Cell::new(0.0f64));
                let log = Rc::clone(&seen);
                e.register_double(TRANSFORM_POINT_INVERSE, move |e, a| {
                    log.borrow_mut().push((TRANSFORM_POINT_INVERSE, a.to_vec()));
                    store4(e, a[0], inverse_point);
                    Ret::default()
                });
                let log = Rc::clone(&seen);
                e.register_double(POSE_BONE_TRANSFORM, move |_, a| {
                    log.borrow_mut().push((POSE_BONE_TRANSFORM, a.to_vec()));
                    vector.into_ret()
                });
                let log = Rc::clone(&seen);
                e.register_double(LOOK_AT_ACCESS_MODEL_SPACE, move |_, a| {
                    log.borrow_mut()
                        .push((LOOK_AT_ACCESS_MODEL_SPACE, a.to_vec()));
                    BONE_INFO.into_ret()
                });
                let log = Rc::clone(&seen);
                let (answer, damage) = (Rc::clone(&solved), Rc::clone(&scribble));
                e.register_double(LOOK_AT_SOLVE, move |e, a| {
                    let mut words = a.to_vec();
                    words.extend((0..13).map(|word| e.mem.u32(a[1] + 4 * word)));
                    words.extend((0..4).map(|word| e.mem.u32(a[2] + 4 * word)));
                    log.borrow_mut().push((LOOK_AT_SOLVE, words));
                    e.mem.set_u8(a[0], answer.get());
                    if damage.get() {
                        e.mem.set_u32(outputs + 0x30, 0xdead);
                    }
                    a[0].into_ret()
                });
                let log = Rc::clone(&seen);
                let verdict = Rc::clone(&check);
                e.register_double(QUATERNION_CHECK, move |e, a| {
                    log.borrow_mut().push((QUATERNION_CHECK, a.to_vec()));
                    e.mem.set_u8(a[1], verdict.get());
                    a[1].into_ret()
                });
                let log = Rc::clone(&seen);
                let turned = Rc::clone(&angle);
                e.register_double(0x00c7_55e0, move |e, a| {
                    let mut words = a.to_vec();
                    words.extend((0..4).map(|word| e.mem.u32(a[2] + 4 * word)));
                    log.borrow_mut().push((0x00c7_55e0, words));
                    Ret {
                        st0: turned.get(),
                        ..Ret::default()
                    }
                });
                let s = Scene {
                    seen,
                    this,
                    pose,
                    outputs,
                    locals,
                    flags,
                    solved,
                    scribble,
                    check,
                    angle,
                    vector,
                };
                let transform = e.mem.alloc(0x30);
                args![s.this, 0u32, transform].to_vec()
            })
            .goes_by_address(&[0x00c7_f840,0x00cd_ad80,0x00cb_24c0]).run()
            .assert_same();
    }
}
mod hkvector4 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{conversion_ops, HAVOK};
    #[test]
    fn with_the_identity_rotation_scales_and_translates() {
        Diff::new(entry!(
            0x00c7_f7a0,
            conversion_ops::hkvector4::with_the_identity_rotation_scales_and_translates(
                Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let translation: [f32; 4] = [1.0, 2.0, 3.0, 0.0];
            let quaternion: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
            let scale: [f32; 4] = [2.0, 2.0, 2.0, 1.0];
            let vector: [f32; 4] = [4.0, 5.0, 6.0, 0.0];
            e.map(0x010c_7000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(0x010c_71e0 + 4 * lane, -0.5);
            }
            let transform = e.mem.alloc(0x40);
            let vector_at = e.mem.alloc(0x10);
            let out = e.mem.alloc(0x10);
            for lane in 0..4usize {
                let at = 4 * lane as u32;
                e.mem.set_f32(transform + at, translation[lane]);
                e.mem.set_f32(transform + 0x10 + at, quaternion[lane]);
                e.mem.set_f32(transform + 0x20 + at, scale[lane]);
                e.mem.set_f32(vector_at + at, vector[lane]);
            }
            let (transform, vector, out) = (transform, vector_at, out);
            args![out, transform, vector].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn undoes_the_transform_of() {
        Diff::new(entry!(
            0x00c7_f840,
            conversion_ops::hkvector4::undoes_the_transform_of(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let s = std::f32::consts::FRAC_1_SQRT_2;
            let translation: [f32; 4] = [1.0, 2.0, 3.0, 0.0];
            let quaternion: [f32; 4] = [0.0, 0.0, s, s];
            let scale: [f32; 4] = [2.0, 2.0, 2.0, 1.0];
            let vector: [f32; 4] = [1.0, 4.0, 3.0, 0.0];
            e.map(0x010c_7000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(0x010c_71e0 + 4 * lane, -0.5);
            }
            let transform = e.mem.alloc(0x40);
            let vector_at = e.mem.alloc(0x10);
            let out = e.mem.alloc(0x10);
            for lane in 0..4usize {
                let at = 4 * lane as u32;
                e.mem.set_f32(transform + at, translation[lane]);
                e.mem.set_f32(transform + 0x10 + at, quaternion[lane]);
                e.mem.set_f32(transform + 0x20 + at, scale[lane]);
                e.mem.set_f32(vector_at + at, vector[lane]);
            }
            let (transform, vector, out) = (transform, vector_at, out);
            args![out, transform, vector].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpackednitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{conversion_ops, HAVOK};
    fn shape_with_data(e: &mut Engine) -> (u32, u32) {
        let shape = e.mem.alloc(0xb0);
        let data = e.mem.alloc(0x30);
        e.mem.set_u32(shape + 0x84, data);
        (shape, data)
    }
    #[test]
    fn hk_packed_ni_tri_strips_shape_get_next_key() {
        Diff::new(
            entry!(0x00ca_35d0, conversion_ops::hkpackednitristripsshape::hk_packed_ni_tri_strips_shape_get_next_key(Ptr, u32) -> u32),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                let (shape, data) = shape_with_data(e);
                let sub_parts = e.mem.alloc(0x24);
                let triangles = e.mem.alloc(0x50);
                e.mem.set_u32(data + 8, 10);
                e.mem.set_u16(data + 0x10, 3);
                e.mem.set_u32(data + 0x14, triangles);
                e.mem.set_u32(data + 0x24, sub_parts);
                for (part, count) in [3u32, 4, 5].into_iter().enumerate() {
                    e.mem.set_u32(sub_parts + 12 * part as u32 + 4, count);
                }
                let container = shape + 0x10;
                args![container, 9u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpworldoperationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const AGENT_COPY_AND_RELINK_ENTRY: u32 = 0x00cf_eca0;
    const AGENT_DEALLOCATE_ENTRY: u32 = 0x00cf_e020;
    const ARRAY_REDUCE: u32 = 0x00c9_09d0;
    const ARRAY_RESERVE_EXACT: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ENTITY_ISLAND: u32 = 0xcc;
    const ISLAND_ARRAY_38: u32 = 0x38;
    const ISLAND_BUILD_UNION_FIND: u32 = 0x00d0_74c0;
    const ISLAND_BYTE_INDEX: u32 = 0x24;
    const ISLAND_CONSTRUCTOR: u32 = 0x00d0_7830;
    const ISLAND_DIRTY_INDEX: u32 = 0x22;
    const ISLAND_ENTITIES: u32 = 0x48;
    const ISLAND_ENTITY_COUNT: u32 = 0x4c;
    const ISLAND_FLAGS_25: u32 = 0x25;
    const ISLAND_FLAGS_26: u32 = 0x26;
    const ISLAND_INDEX: u32 = 0x20;
    const ISLAND_TRACK_CAPACITY: u32 = 0x64;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00cb_1280;
    const UNION_FIND_CONSTRUCTOR: u32 = 0x00d2_7f70;
    const UNION_FIND_FILL_SIZES: u32 = 0x00d2_8120;
    const UNION_FIND_PICK_GROUP: u32 = 0x00d2_81b0;
    const UNION_FIND_REINDEX: u32 = 0x00d2_82c0;
    const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
    const WORLD_AFTER_SPLIT: u32 = 0x00c9_1230;
    const WORLD_AFTER_SPLIT_MOVE: u32 = 0x00c9_11f0;
    const WORLD_DIRTY_ISLANDS: u32 = 0x40;
    const WORLD_FIXED_ISLAND: u32 = 0x20;
    const ALLOCATE_BLOCK: u32 = 0x0300_0100;
    const ALLOCATOR_VTABLE: u32 = 0x0300_0000;
    const CONSTRAINT_ENTITIES: u32 = 0x0300_0210;
    const CONSTRAINT_VTABLE: u32 = 0x0300_0200;
    const FREE_ARRAY: u32 = 0x0300_0120;
    const FREE_BLOCK: u32 = 0x0300_0110;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const NEW_ISLAND_BYTES: u32 = 0x70;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Scene {
        log: Log,
        router: u32,
        stack_top: u32,
        world: u32,
        island: u32,
        list: u32,
        new_island: u32,
    }
    fn array(e: &mut Engine, header: u32, values: &[u32], capacity: u32) {
        let data = e.mem.alloc(capacity * 4 + 4);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, values.len() as u32);
        e.mem.set_u32(header + 8, capacity);
    }
    fn array_header(e: &mut Engine, header: u32, capacity: u32) {
        array(e, header, &[], capacity);
    }
    fn fill_island(e: &mut Engine, s: &Scene, count: u32) -> Vec<u32> {
        let island = s.island;
        let entities: Vec<u32> = (0..count).map(|_| entity(e, island)).collect();
        array(e, island + ISLAND_ENTITIES, &entities, 8);
        e.mem.set_u32(island + ISLAND_ENTITY_COUNT, count);
        array(e, island + ISLAND_ARRAY_38, &[], 4);
        e.mem.set_u16(island + ISLAND_INDEX, 0);
        e.mem.set_u32(s.world + WORLD_FIXED_ISLAND, 0x7777);
        e.mem.set_u32(island + ISLAND_TRACK_CAPACITY, 0x8000_0000);
        entities
    }
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn entity(e: &mut Engine, island: u32) -> u32 {
        let entity = e.mem.alloc(0x120);
        e.mem.set_u32(entity + ENTITY_ISLAND, island);
        entity
    }
    #[test]
    fn hkp_world_operation_util_split_simulation_island_ov2() {
        Diff::new(entry!(0x00cb_6e70, conversion_ops::hkpworldoperationutil::hkp_world_operation_util_split_simulation_island_ov2(Ptr, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let entity_groups: &[u32] = &[0, 0, 0];
                let sizes: &[u32] = &[3, 0];
                let picked: u32 = 0;
                let nothing_to_split: bool = false;
                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let router = e.mem.alloc(0x20);
                let stack = e.mem.alloc(0x1000);
                e.mem.set_u32(router, stack);
                for (i, group) in entity_groups.iter().enumerate() {
                    e.mem.set_u32(stack + 4 * i as u32, *group);
                }
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(router + 0x10, allocator);
                e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
                e.put_vtable(
                    ALLOCATOR_VTABLE,
                    &[0, ALLOCATE_BLOCK, FREE_BLOCK, 0, FREE_ARRAY],
                );
                e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
                let new_island = e.mem.alloc(NEW_ISLAND_BYTES);
                e.register_double(ALLOCATE_BLOCK, move |_, a| {
                    assert_eq!(a[1], 0x6c);
                    new_island.into_ret()
                });
                for address in [FREE_BLOCK, FREE_ARRAY] {
                    record(e, &log, address, 0);
                }
                for address in [
                    MEM_SET,
                    WORLD_AFTER_SPLIT_MOVE,
                    WORLD_AFTER_SPLIT,
                    AGENT_COPY_AND_RELINK_ENTRY,
                    ARRAY_REDUCE,
                    UNION_FIND_REINDEX,
                ] {
                    record(e, &log, address, 0);
                }
                let seen = Rc::clone(&log);
                e.register_double(UNION_FIND_CONSTRUCTOR, move |e, a| {
                    seen.borrow_mut().push((UNION_FIND_CONSTRUCTOR, a.to_vec()));
                    e.mem.set_u32(a[0], a[1]);
                    e.mem.set_u32(a[0] + 4, a[2]);
                    Ret::default()
                });
                record(e, &log, ISLAND_BUILD_UNION_FIND, nothing_to_split as u32);
                record(e, &log, UNION_FIND_PICK_GROUP, picked);
                let group_sizes = sizes.to_vec();
                let seen = Rc::clone(&log);
                e.register_double(UNION_FIND_FILL_SIZES, move |e, a| {
                    seen.borrow_mut().push((UNION_FIND_FILL_SIZES, a.to_vec()));
                    let array = a[1];
                    let data = e.mem.u32(array);
                    for (i, size) in group_sizes.iter().enumerate() {
                        e.mem.set_u32(data + 4 * i as u32, *size);
                    }
                    e.mem.set_u32(array + 4, group_sizes.len() as u32);
                    Ret::default()
                });
                e.register(ISLAND_CONSTRUCTOR, |e, a| {
                    let island = a[0];
                    e.mem.set_u16(island + ISLAND_DIRTY_INDEX, 0xffff);
                    array_header(e, island + ISLAND_ENTITIES, 8);
                    a[0].into_ret()
                });
                e.register(ARRAY_RESERVE_MORE, |_, _| Ret::default());
                e.register(ARRAY_RESERVE_EXACT, |_, _| Ret::default());
                e.register(AGENT_DEALLOCATE_ENTRY, |e, a| {
                    let used = e.mem.u32(a[0]).wrapping_sub(0x20);
                    e.mem.set_u32(a[0], used);
                    Ret::default()
                });
                e.put_vtable(CONSTRAINT_VTABLE, &[0, 0, 0, 0, CONSTRAINT_ENTITIES]);
                let world = e.mem.alloc(0x400);
                let island = e.mem.alloc(0x80);
                e.mem.set_u32(island, 0);
                let list = e.mem.alloc(0x10);
                array(e, list, &[], 4);
                let stack_top = stack;
                let s = Scene {
                    log,
                    router,
                    stack_top,
                    world,
                    island,
                    list,
                    new_island,
                };
                fill_island(e, &s, 3);
                let (island, world) = (s.island, s.world);
                e.mem.set_u8(island + ISLAND_FLAGS_26, 0b01);
                e.mem.set_u8(island + ISLAND_BYTE_INDEX, 20);
                array(e, world + WORLD_ACTIVE_ISLANDS, &[island, 0x4242], 4);
                array(e, world + WORLD_DIRTY_ISLANDS, &[], 4);
                e.mem.set_u8(island + ISLAND_FLAGS_25, 0x03);
                args![world, island].to_vec()
            })
            .goes_by_address(&[0x00cb_5420]).run()
            .assert_same();
    }
}
mod bhkliquidaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use engine_typed::havok::conversion_ops::layouts::BhkLiquidAction;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ACTIVATE: u32 = 0x00c9_c1d0;
    const BRACKET: u32 = 0x00a2_9680;
    const CLAMP_HIGH_DOUBLE: u32 = 0x0101_2070;
    const CLAMP_LOW_DOUBLE: u32 = 0x0101_1598;
    const CONTACT_COUNT: u32 = 0x00c9_c380;
    const COPY_POINT: u32 = 0x0045_8620;
    const FACTOR_FLOAT_MOVING: u32 = 0x011b_2184;
    const FACTOR_FLOAT_RESTING: u32 = 0x011b_2180;
    const FORCE_SCALE: u32 = 0x0126_8428;
    const GET_PROPERTY: u32 = 0x00c8_5ef0;
    const GRAVITY_SCALE_A: u32 = 0x011b_218c;
    const GRAVITY_SCALE_B: u32 = 0x011b_217c;
    const HALF_FLOAT: u32 = 0x0101_6248;
    const MAP_GET_AT: u32 = 0x00a5_3c30;
    const NEGATIVE_HALF_FLOAT: u32 = 0x0102_295c;
    const NEIGHBOR_RANGE_SCALE: u32 = 0x011b_2178;
    const NEIGHBOR_VELOCITY_SCALE: u32 = 0x011b_2188;
    const POINT_EQUAL: u32 = 0x0043_90c0;
    const POINT_FROM_VECTOR: u32 = 0x004a_3970;
    const SET_LINEAR_VELOCITY: u32 = 0x0056_16d0;
    const SPEED_FACTOR_DOUBLE: u32 = 0x0101_a6b0;
    const STICK_DECAY_DOUBLE: u32 = 0x0106_b9e8;
    const STICK_DIRECTION: u32 = 0x011a_9484;
    const UNITIZE_GET_LENGTH: u32 = 0x0045_7910;
    const X87_EXP: u32 = 0x00ec_ae6c;
    pub(crate) type Calls = crate::Observations<(u32, Vec<u32>)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Scene {
        log: Calls,
        this: u32,
        holder: u32,
        body: u32,
        velocity: Rc<RefCell<Vec<u8>>>,
    }
    fn action_for(e: &mut Engine, holder: u32) -> u32 {
        let this = e.mem.alloc(0x40);
        let hk_object = e.mem.alloc(0x40);
        let world_object = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, hk_object);
        e.mem.set_u32(hk_object + 0x18, world_object);
        e.mem.set_u32(world_object + 0xc, holder);
        this
    }
    fn holder_with_vector(e: &mut Engine, slot_double: u32, vector: [f32; 3]) -> u32 {
        let holder = e.mem.alloc(0x20);
        let table = e.mem.alloc(0xe0);
        e.mem.set_u32(holder, table);
        e.mem.set_u32(table + 0xd4, slot_double);
        let block = e.mem.alloc(16);
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(block + 4 * lane as u32, value);
        }
        e.register_double(slot_double, move |_, _| ret(block));
        holder
    }
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    #[test]
    fn bhk_liquid_action_update() {
        Diff::new(entry!(
            0x00cb_ccb0,
            conversion_ops::bhkliquidaction::bhk_liquid_action_update(Ptr<BhkLiquidAction>, f32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let body_velocity: [f32; 3] = [1.0, 2.0, 3.0];
            e.map(0x0100_0000, 0x0030_0000);
            let log: Calls = Rc::default();
            e.set_global(HALF_FLOAT, 0.5f32);
            e.set_global(NEGATIVE_HALF_FLOAT, -0.5f32);
            e.set_global(CLAMP_HIGH_DOUBLE, 1.0f64);
            e.set_global(CLAMP_LOW_DOUBLE, -0.5f64);
            e.set_global(SPEED_FACTOR_DOUBLE, -1.0f64);
            e.set_global(STICK_DECAY_DOUBLE, 0.9f64);
            e.set_global(FACTOR_FLOAT_MOVING, 1.0f32);
            e.set_global(FACTOR_FLOAT_RESTING, 0.5f32);
            e.set_global(GRAVITY_SCALE_A, 2.0f32);
            e.set_global(GRAVITY_SCALE_B, 3.0f32);
            e.set_global(NEIGHBOR_VELOCITY_SCALE, 2.0f32);
            e.set_global(NEIGHBOR_RANGE_SCALE, 0.5f32);
            e.set_global(FORCE_SCALE, 2.0f32);
            e.set_global(STICK_DIRECTION + 8, 1.0f32);
            let holder = holder_with_vector(e, 0x0900_00d4, [0.0, 0.0, 0.0]);
            let this = action_for(e, holder);
            let body = e.mem.alloc(0x200);
            e.mem.set_u32(holder + 8, body);
            for (lane, value) in body_velocity.into_iter().enumerate() {
                e.mem.set_f32(body + 0x1b0 + 4 * lane as u32, value);
            }
            let property = e.mem.alloc(4);
            record(e, GET_PROPERTY, property, &log);
            record(e, CONTACT_COUNT, 0, &log);
            record(e, BRACKET, 0, &log);
            record(e, ACTIVATE, 0, &log);
            record(e, MAP_GET_AT, 0, &log);
            e.register_double(COPY_POINT, |e, a| {
                let bytes = e.mem.bytes(a[1], 12);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            e.register_double(POINT_FROM_VECTOR, |e, a| {
                let bytes = e.mem.bytes(a[1], 12);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            e.register_double(POINT_EQUAL, |e, a| {
                ret(u32::from((0..3).all(|lane| {
                    e.mem.f32(a[0] + 4 * lane) == e.mem.f32(a[1] + 4 * lane)
                })))
            });
            e.register_double(X87_EXP, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    st0: value.exp(),
                    ..Ret::default()
                }
            });
            e.register_double(UNITIZE_GET_LENGTH, |e, a| {
                let v: Vec<f32> = (0..3).map(|lane| e.mem.f32(a[0] + 4 * lane)).collect();
                let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                for (lane, value) in v.iter().enumerate() {
                    e.mem.set_f32(a[0] + 4 * lane as u32, value / length);
                }
                Ret {
                    st0: f64::from(length),
                    ..Ret::default()
                }
            });
            let velocity = Rc::new(RefCell::new(Vec::new()));
            let captured = Rc::clone(&velocity);
            e.register_double(SET_LINEAR_VELOCITY, move |e, a| {
                *captured.borrow_mut() = e.mem.bytes(a[1], 16);
                Ret::default()
            });
            let s = Scene {
                log,
                this,
                holder,
                body,
                velocity,
            };
            e.mem.set_u8(s.this + 0x3c, 1);
            args![s.this, 0.5f32].to_vec()
        })
        .goes_by_address(&[0x00c8_5ef0, 0x00c9_c380, 0x0056_16d0])
        .run()
        .assert_same();
    }
}
mod bhkhingeconstraint {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub(crate) const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
    pub(crate) const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
    pub(crate) const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
    pub(crate) const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
    pub(crate) const CONSTRAINT_ADOPT_CINFO: u32 = 0x00c8_9c80;
    pub(crate) const CONSTRAINT_CONSTRUCT: u32 = 0x00c8_7c30;
    pub(crate) const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
    pub(crate) const CONSTRAINT_COUNT: u32 = 0x0126_8188;
    pub(crate) const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;
    const HINGE_DATA_CONSTRUCT: u32 = 0x00cb_e7b0;
    const HINGE_DATA_SCALE: u32 = 0x00cb_d9e0;
    pub(crate) fn allocator_doubles(e: &mut Engine) {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(vtable + 4, 0x0900_0f04);
        e.mem.set_u32(vtable + 8, 0x0900_0f08);
        e.map(ROUTER_CELL, 4);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register(MEMORY_ROUTER, |e, _| Ret {
            eax: e.mem.u32(ROUTER_CELL),
            ..Ret::default()
        });
        e.register(0x0900_0f04, |e, a| Ret {
            eax: e.mem.alloc(a[1] + 8),
            ..Ret::default()
        });
        e.register(0x0900_0f08, |_, _| Ret::default());
        e.register(HEAP_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
        e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1] + 0x20) + 3,
            ..Ret::default()
        });
        e.register(CLONE_LOCK, |_, _| Ret::default());
        e.register(CLONE_UNLOCK, |_, _| Ret::default());
    }
    pub(crate) fn constraint_doubles(e: &mut Engine, counters: &[u32]) {
        e.map(CONSTRAINT_COUNT, 4);
        for &counter in counters {
            e.map(counter, 4);
        }
        for addr in [
            CONSTRAINT_CONSTRUCT,
            CONSTRAINT_DESTRUCT,
            CONSTRAINT_COPY_MEMBERS,
            CONSTRAINT_ADOPT_CINFO,
            CINFO_LOAD_BINARY,
            CINFO_SAVE_BINARY,
            CINFO_CLONE_DATA,
            CINFO_GET_VIEWER_STRINGS,
            SERIALIZABLE_KILL,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
    }
    pub(crate) fn holder_with_data(e: &mut Engine, size: u32) -> (u32, u32) {
        let holder = e.mem.alloc(0x20);
        let data = e.mem.alloc(size);
        for offset in (0..size).step_by(4) {
            e.mem.set_u32(data + offset, offset / 4 + 1);
        }
        e.mem.set_u32(holder + 4, data);
        (holder, data)
    }
    const ROUTER_CELL: u32 = 0x0900_0f00;
    pub(crate) const CLONE_LOCK: u32 = 0x00c8_76f0;
    pub(crate) const CLONE_UNLOCK: u32 = 0x00c8_7700;
    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    pub(crate) const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    #[test]
    fn hk_hinge_constraint_cinfo_clone_data() {
        Diff::new(
            entry!(0x00cb_db70, conversion_ops::bhkhingeconstraint::hk_hinge_constraint_cinfo_clone_data(Ptr, u32, u32) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                constraint_doubles(e, &[]);
                allocator_doubles(e);
                e.register(HINGE_DATA_CONSTRUCT, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
                e.register(HINGE_DATA_SCALE, |_, _| Ret::default());
                e.register(CINFO_CLONE_DATA, |_, _| Ret {
                    eax: 0x55,
                    ..Ret::default()
                });
                let (holder, _) = holder_with_data(e, 0xb0);
                let context = e.mem.alloc(0x20);
                let destination = e.mem.alloc(0xb0);
                let tls = e.tls();
                e.mem.set_u32(tls + SCOPE_WORD, 6);
                e.mem.set_f32(context + 0x10, 1.0);
                let _call_args = args![holder, destination, context];
                e.mem.set_f32(context + 0x10, 2.0);
                args![holder, 0u32, context].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00cb_e7b0,0x00cb_d9e0]).run()
            .assert_same();
    }
}
mod bhkragdollconstraint {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{conversion_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;
    const COUNT_RAGDOLL_CONSTRAINT: u32 = 0x0126_860c;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn returning(e: &mut Engine, log: &Log, address: u32, value: u32) {
        let kept = Rc::clone(log);
        e.register_double(address, move |_, a| {
            kept.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }
    const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
    const DATA_GET_TWIST_MOTOR: u32 = 0x00cd_ea20;
    const DATA_SET_MAX_FRICTION_TORQUE: u32 = 0x00cd_e9f0;
    const DATA_SET_MOTOR_0: u32 = 0x00cd_ea70;
    const DATA_SET_MOTOR_1: u32 = 0x00cd_eab0;
    const DATA_SET_MOTOR_2: u32 = 0x00cd_ea90;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    fn source_data(e: &mut Engine) -> u32 {
        let data = e.mem.alloc(0x140);
        for offset in (0x20..0xa0).step_by(4) {
            e.mem.set_f32(data + offset, 0.25 * offset as f32);
        }
        for (index, offset) in [0x11cu32, 0x12c, 0x130, 0x104, 0x108].iter().enumerate() {
            e.mem.set_f32(data + offset, 10.0 + index as f32);
        }
        e.mem.set_u32(data + 0xf8, 0x7f80_0001);
        e.mem.set_u8(data + 0xa2, 0x5a);
        data
    }
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const CONSTRAINT_CLONE: u32 = 0x00c8_9730;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    const SCOPE_WORD: u32 = 0x2b4;
    const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
    const CINFO_SAVE_MOTOR: u32 = 0x00c8_a4b0;
    const WRITE_DOUBLE: u32 = 0x0900_0020;
    fn stream_owner(e: &mut Engine, version: u32) -> (u32, u32) {
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 8, READ_DOUBLE);
        e.mem.set_u32(stream + 0xc, WRITE_DOUBLE);
        let owner = e.mem.alloc(0x260);
        e.mem.set_u32(owner + 4, version);
        e.mem.set_u32(owner + 0x24c, stream);
        e.mem.set_u32(owner + 0x250, stream);
        (owner, stream)
    }
    const READ_DOUBLE: u32 = 0x0900_0010;
    const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
    const COPY_POINT: u32 = 0x004a_3970;
    const DEGREES_PER_RADIAN: u32 = 0x0102_f248;
    const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    fn viewer_array(e: &mut Engine, log: &Log, capacity: u16) -> u32 {
        let array = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x100);
        e.mem.set_u32(array + 4, table);
        e.mem.set_u16(array + 8, capacity);
        e.mem.set_u16(array + 0xe, 4);
        let kept = Rc::clone(log);
        e.register_double(STRINGS_GROW, move |e, a| {
            kept.borrow_mut().push((STRINGS_GROW, a.to_vec()));
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register_double(STRINGS_SET_AT, move |e, a| {
            let table = e.mem.u32(a[0] + 4);
            let value = e.mem.u32(a[2]);
            e.mem.set_u32(table + 4 * a[1], value);
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
            Ret::default()
        });
        array
    }
    #[test]
    fn bhk_ragdoll_constraint_destruct() {
        Diff::new(entry!(
            0x00cc_66b0,
            conversion_ops::bhkragdollconstraint::bhk_ragdoll_constraint_destruct(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let quiet: &[u32] = &[SERIALIZABLE_KILL, CONSTRAINT_DESTRUCT];
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for &address in quiet {
                returning(e, &log, address, 0);
            }
            let _log = log;
            e.set_global(COUNT_RAGDOLL_CONSTRAINT, 5u32);
            let this = e.mem.alloc(0x10);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00c8_76a0])
        .run()
        .assert_same();
    }
    #[test]
    fn hk_ragdoll_constraint_cinfo_clone_data() {
        Diff::new(entry!(
            0x00cc_6830,
            conversion_ops::bhkragdollconstraint::hk_ragdoll_constraint_cinfo_clone_data(
                Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let quiet: &[u32] = &[CINFO_CLONE_DATA, REMOVE_REFERENCE];
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for &address in quiet {
                returning(e, &log, address, 0);
            }

            for address in [
                DATA_SET_MAX_FRICTION_TORQUE,
                DATA_SET_MOTOR_0,
                DATA_SET_MOTOR_1,
                DATA_SET_MOTOR_2,
            ] {
                returning(e, &log, address, 0);
            }
            let source = source_data(e);
            let motor_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(motor_vtable + 0xc, 0x0900_0040);
            let motor = e.mem.alloc(0x10);
            e.mem.set_u32(motor, motor_vtable);
            returning(e, &log, 0x0900_0040, 0x7000);
            returning(e, &log, DATA_GET_TWIST_MOTOR, motor);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, source);
            let target = e.mem.alloc(0x140);
            e.mem.set_u8(target + 0xa2, 0);
            let options = e.mem.alloc(0x20);
            e.mem.set_f32(options + 0x10, 2.0);
            args![this, target, options].to_vec()
        })
        .goes_by_address(&[0x00cb_d9e0])
        .run()
        .assert_same();
    }
    #[test]
    fn bhk_ragdoll_constraint_create_clone() {
        Diff::new(
            entry!(0x00cc_69d0, conversion_ops::bhkragdollconstraint::bhk_ragdoll_constraint_create_clone(Ptr, u32) -> Ptr),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let quiet: &[u32] = &[
                    CLONE_LOCK,
                    CLONE_UNLOCK,
                    REF_OBJECT_CONSTRUCT,
                    CONSTRAINT_CLONE,
                ];
                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                for &address in quiet {
                    returning(e, &log, address, 0);
                }
                let _log = log;
                let block = e.mem.alloc(0x10);
                e.register_double(HEAP_ALLOCATE, move |e, _| {
                    let _word = e.tls() + SCOPE_WORD;
                    Ret {
                        eax: block,
                        ..Ret::default()
                    }
                });
                e.set_global(COUNT_RAGDOLL_CONSTRAINT, 0u32);
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let this = e.mem.alloc(0x10);
                args![this, 0x55u32].to_vec()
            })
            .goes_by_address(&[0x00c8_76f0,0x00c8_7c30,0x00c8_7700]).run()
            .assert_same();
    }
    #[test]
    fn hk_ragdoll_constraint_cinfo_save_binary() {
        Diff::new(entry!(
            0x00cc_6ef0,
            conversion_ops::bhkragdollconstraint::hk_ragdoll_constraint_cinfo_save_binary(Ptr, Ptr)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let quiet: &[u32] = &[CINFO_SAVE_BINARY, CINFO_SAVE_MOTOR];
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for &address in quiet {
                returning(e, &log, address, 0);
            }
            let _log = log;
            let written: crate::Observations<(u32, Vec<u8>)> = Rc::new(RefCell::new(Vec::new()));
            let kept = Rc::clone(&written);
            e.register_double(WRITE_DOUBLE, move |e, a| {
                kept.borrow_mut().push((a[1], e.mem.bytes(a[1], a[2])));
                Ret {
                    eax: a[2],
                    ..Ret::default()
                }
            });
            let (writer, _stream) = stream_owner(e, 0);
            let data = source_data(e);
            e.mem.set_u32(data + 0xe0, 0x7000);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, data);
            args![this, writer].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn hk_ragdoll_constraint_cinfo_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_7090,
            conversion_ops::bhkragdollconstraint::hk_ragdoll_constraint_cinfo_get_viewer_strings(
                Ptr, u32
            )
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let quiet: &[u32] = &[CINFO_GET_VIEWER_STRINGS, COPY_POINT];
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for &address in quiet {
                returning(e, &log, address, 0);
            }

            let next = Rc::new(RefCell::new(0x100u32));
            for address in [NI_POINT3_GET_VIEWER_STRING, NI_GET_VIEWER_STRING_FLOAT] {
                let kept = Rc::clone(&log);
                let next = Rc::clone(&next);
                e.register_double(address, move |_, a| {
                    kept.borrow_mut().push((address, a.to_vec()));
                    *next.borrow_mut() += 1;
                    Ret {
                        eax: *next.borrow() - 1,
                        ..Ret::default()
                    }
                });
            }
            e.set_global(DEGREES_PER_RADIAN, 57.295_776_f64);
            let array = viewer_array(e, &log, 4);
            let data = e.mem.alloc(0x140);
            for (index, offset) in [0x11cu32, 0x12c, 0x130, 0x104, 0x108].iter().enumerate() {
                e.mem.set_f32(data + offset, 0.5 + index as f32);
            }
            e.mem.set_u32(data + 0xf8, 0x7f80_0001);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, data);
            args![this, array].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkvisualdebugger {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEM_MOVE: u32 = 0x00d2_cc70;
    type Reserved = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn splice_replaces_a_range_without_growing() {
        Diff::new(entry!(
            0x00cd_1d80,
            conversion_ops::hkvisualdebugger::splice_replaces_a_range_without_growing(
                Ptr, u32, i32, i32, u32, i32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let words: &[u32] = &[1, 2, 3, 4, 5];
            let capacity: u32 = 8;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let array = e.mem.alloc(0x10);
            let data = e.mem.alloc(capacity * 4);
            for (i, w) in words.iter().enumerate() {
                e.mem.set_u32(data + 4 * i as u32, *w);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, words.len() as u32);
            e.mem.set_u32(array + 8, 0x8000_0000 | capacity);
            let reserved: Reserved = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&reserved);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                log.borrow_mut().push(a.to_vec());
                let old = e.mem.u32(a[1]);
                let size = e.mem.u32(a[1] + 4);
                let block = e.mem.alloc(a[2] * 4);
                let bytes = e.mem.bytes(old, size * 4);
                e.mem.write(block, &bytes);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            e.register_double(MEM_MOVE, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            let (array, _reserved) = (array, reserved);
            let source = e.mem.alloc(8);
            e.mem.set_u32(source, 9);
            args![array, 0x55u32, 1u32, 2u32, source, 1u32].to_vec()
        })
        .goes_by_address(&[0x00d2_cc70])
        .run()
        .assert_same();
    }
    #[test]
    fn insert_grows_to_the_larger_of_the_new_size_and_twice_the_capacity() {
        Diff::new(entry!(0x00cd_1e20, conversion_ops::hkvisualdebugger::insert_grows_to_the_larger_of_the_new_size_and_twice_the_capacity(Ptr, u32, i32, u32, i32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let words: &[u32] = &[1, 2, 3, 4];
                let capacity: u32 = 4;
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                let array = e.mem.alloc(0x10);
                let data = e.mem.alloc(capacity * 4);
                for (i, w) in words.iter().enumerate() {
                    e.mem.set_u32(data + 4 * i as u32, *w);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 4, words.len() as u32);
                e.mem.set_u32(array + 8, 0x8000_0000 | capacity);
                let reserved: Reserved = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&reserved);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    log.borrow_mut().push(a.to_vec());
                    let old = e.mem.u32(a[1]);
                    let size = e.mem.u32(a[1] + 4);
                    let block = e.mem.alloc(a[2] * 4);
                    let bytes = e.mem.bytes(old, size * 4);
                    e.mem.write(block, &bytes);
                    e.mem.set_u32(a[1], block);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                e.register_double(MEM_MOVE, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                let (array, _reserved) = (array, reserved);
                let source = e.mem.alloc(8);
                e.mem.set_u32(source, 9);
                e.mem.set_u32(source + 4, 8);
                args![array, 0x55u32, 1u32, source, 2u32].to_vec()
            })
            .goes_by_address(&[0x00cd_1d80]).run()
            .assert_same();
    }
}
mod support_90_splice_replaces_words_in_place_when_there_is_room {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEM_MOVE: u32 = 0x00d2_cc70;
    fn source(e: &mut Engine, words: &[u16]) -> u32 {
        let at = e.mem.alloc(2 * words.len().max(1) as u32);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u16(at + 2 * i as u32, *word);
        }
        at
    }
    #[test]
    fn splice_replaces_words_in_place_when_there_is_room() {
        Diff::new(entry!(0x00cd_e880, conversion_ops::support_90_splice_replaces_words_in_place_when_there_is_room::splice_replaces_words_in_place_when_there_is_room(Ptr, u32, i32, i32, u32, i32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let words: &[u16] = &[1, 2, 3, 4, 5];
                let capacity: u32 = 8;
                e.register_double(ARRAY_RESERVE, |e, a| {
                    let (array, capacity) = (a[1], a[2]);
                    let new = e.mem.alloc(capacity * 2);
                    let size = e.mem.u32(array + 4);
                    let old = e.mem.u32(array);
                    let bytes = e.mem.bytes(old, size * 2);
                    e.mem.write(new, &bytes);
                    e.mem.set_u32(array, new);
                    e.mem.set_u32(array + 8, capacity);
                    Ret::default()
                });
                e.register_double(MEM_MOVE, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                let array = e.mem.alloc(0x10);
                let data = e.mem.alloc(capacity * 2);
                for (i, word) in words.iter().enumerate() {
                    e.mem.set_u16(data + 2 * i as u32, *word);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 4, words.len() as u32);
                e.mem.set_u32(array + 8, capacity);

                let new = source(e, &[10, 11, 12]);
                args![array, 0x77u32, 1i32, 2i32, new, 3i32].to_vec()
            })
            .goes_by_address(&[0x00d2_cc70]).run()
            .assert_same();
    }
    #[test]
    fn insert_wrapper_splices_with_nothing_removed() {
        Diff::new(entry!(0x00cd_e920, conversion_ops::support_90_splice_replaces_words_in_place_when_there_is_room::insert_wrapper_splices_with_nothing_removed(Ptr, u32, i32, u32, i32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let words: &[u16] = &[1, 2, 3];
                let capacity: u32 = 8;
                e.register_double(ARRAY_RESERVE, |e, a| {
                    let (array, capacity) = (a[1], a[2]);
                    let new = e.mem.alloc(capacity * 2);
                    let size = e.mem.u32(array + 4);
                    let old = e.mem.u32(array);
                    let bytes = e.mem.bytes(old, size * 2);
                    e.mem.write(new, &bytes);
                    e.mem.set_u32(array, new);
                    e.mem.set_u32(array + 8, capacity);
                    Ret::default()
                });
                e.register_double(MEM_MOVE, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                let array = e.mem.alloc(0x10);
                let data = e.mem.alloc(capacity * 2);
                for (i, word) in words.iter().enumerate() {
                    e.mem.set_u16(data + 2 * i as u32, *word);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 4, words.len() as u32);
                e.mem.set_u32(array + 8, capacity);

                let new = source(e, &[7, 8]);
                args![array, 0x77u32, 1i32, new, 2i32].to_vec()
            })
            .goes_by_address(&[0x00cd_e880]).run()
            .assert_same();
    }
}
mod hkorienthingedbodyaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    const ACOS: u32 = 0x00c7_4a70;
    const APPLY_SLOT: u32 = 0x54;
    const HALF: u32 = 0x0101_6248;
    const PREPARE_BODY: u32 = 0x00c9_c1d0;
    const SIGN_MASK: u32 = 0x0101_7d10;
    const SQUARE_BIAS: u32 = 0x010c_71e0;
    const THREE: u32 = 0x0101_7718;
    type Vec4 = [f32; 4];
    const ZERO: u32 = 0x0101_1d78;
    fn store_vec(e: &mut Engine, address: u32, lanes: Vec4) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }
    const SLOT_DOUBLE: u32 = 0x0900_0054;
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn step_info(e: &mut Engine, step: f32) -> u32 {
        let info = e.mem.alloc(0x10);
        e.mem.set_f32(info + 0xc, step);
        info
    }
    #[test]
    fn hk_orient_hinged_body_action_apply_action() {
        Diff::new(entry!(
            0x00d2_ad50,
            conversion_ops::hkorienthingedbodyaction::hk_orient_hinged_body_action_apply_action(
                u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let reference: Vec4 = [0.0, 1.0, 0.0, 0.0];
            for (address, bits) in [
                (SQUARE_BIAS, (-0.5f32).to_bits()),
                (SQUARE_BIAS + 4, (-0.5f32).to_bits()),
                (SQUARE_BIAS + 8, (-0.5f32).to_bits()),
                (SQUARE_BIAS + 12, (-0.5f32).to_bits()),
                (ZERO, 0),
                (THREE, 3.0f32.to_bits()),
                (HALF, 0.5f32.to_bits()),
                (SIGN_MASK, 0x7fff_ffff),
            ] {
                e.map(address, 4);
                e.mem.set_u32(address, bits);
            }
            e.register(PREPARE_BODY, nothing);
            e.register(ACOS, |_, a| Ret {
                st0: f64::from(f32::from_bits(a[0])).acos(),
                ..Ret::default()
            });
            let record = e.mem.alloc(0x10);
            e.register_double(SLOT_DOUBLE, move |e, a| {
                for lane in 0..4 {
                    let value = e.mem.u32(a[1] + 4 * lane);
                    e.mem.set_u32(record + 4 * lane, value);
                }
                Ret::default()
            });
            let body = e.mem.alloc(0x200);
            let slot_vtable = e.mem.alloc(0x100);
            e.mem.set_u32(slot_vtable + APPLY_SLOT, SLOT_DOUBLE);
            e.mem.set_u32(body + 0xe0, slot_vtable);
            store_vec(e, body + 0x160, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, body + 0x1c0, [1.0, 2.0, 3.0, 4.0]);
            let this = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0x18, body);
            store_vec(e, this + 0x20, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, this + 0x30, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, this + 0x40, reference);
            e.mem.set_f32(this + 0x50, 2.0);
            e.mem.set_f32(this + 0x54, 3.0);
            e.mem.set_u8(this + 0x5c, 1);
            let (this, _, _) = (this, body, record);
            e.mem.set_u8(this + 0x5c, 0);
            let info = step_info(e, 0.5);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpheightfieldagent {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    const ALLOCATOR: u32 = 0x0950_0000;
    const COLLECTOR: u32 = 0x0920_0000;
    const MOVE: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];
    const ROWS_A: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [100.0, 200.0, 300.0, 1.0],
    ];
    const ROWS_B: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [1.0, 2.0, 3.0, 1.0],
    ];
    type Requests = Rc<RefCell<Vec<Vec<u32>>>>;
    const SHAPE_A: u32 = 0x0900_0000;
    const SHAPE_B: u32 = 0x0910_0000;
    const SPHERES: [Vec4; 3] = [
        [1.0, 2.0, 3.0, 0.5],
        [4.0, 5.0, 6.0, 0.25],
        [7.0, 8.0, 9.0, 0.125],
    ];
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Scene {
        log: Log,
        body_a: u32,
        body_b: u32,
        input: u32,
        collector: u32,
        stack: u32,
        router: u32,
        stream: u32,
        records: u32,
        requests: Requests,
    }

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    fn capture(e: &mut Engine, address: u32, eax: u32, blocks: &'static [(usize, u32)]) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            let words = blocks
                .iter()
                .map(|&(index, len)| (0..len / 4).map(|n| e.mem.u32(a[index] + 4 * n)).collect())
                .collect();
            sink.borrow_mut().push((a.to_vec(), words));
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }
    type Seen = crate::Observations<(Vec<u32>, Vec<Vec<u32>>)>;
    const MANAGER: u32 = 0x0930_0000;
    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    #[test]
    fn hkp_height_field_agent_static_get_penetrations() {
        Diff::new(entry!(
            0x00d3_17d0,
            conversion_ops::hkpheightfieldagent::hkp_height_field_agent_static_get_penetrations(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let distances: &[f32] = &[0.5, -1.0, -2.0];
            e.map(0x0100_0000, 0x0030_0000);
            let log = new_log();
            let (stream, records) = monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            let collector = logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                log,
                body_a: bodies[0],
                body_b: bodies[1],
                input,
                collector,
                stack,
                router,
                stream,
                records,
                requests,
            };
            args![s.body_a, s.body_b, s.input, s.collector].to_vec()
        })
        .goes_by_address(&[0x00cb_22f0, 0x00c8_5750])
        .run()
        .assert_same();
    }
    #[test]
    fn hkp_height_field_agent_static_get_closest_points() {
        Diff::new(entry!(
            0x00d3_19e0,
            conversion_ops::hkpheightfieldagent::hkp_height_field_agent_static_get_closest_points(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let distances: &[f32] = &[0.5, 3.0, 1.0];
            e.map(0x0100_0000, 0x0030_0000);
            let log = new_log();
            let (stream, records) = monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            let collector = logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                log,
                body_a: bodies[0],
                body_b: bodies[1],
                input,
                collector,
                stack,
                router,
                stream,
                records,
                requests,
            };
            let _contacts = capture(e, COLLECTOR + 4, 0, &[(1, 0x28)]);
            args![s.body_a, s.body_b, s.input, s.collector].to_vec()
        })
        .goes_by_address(&[0x00cb_22f0, 0x00c8_5750])
        .run()
        .assert_same();
    }
    #[test]
    fn hkp_height_field_agent_static_linear_cast() {
        Diff::new(entry!(
            0x00d3_1d30,
            conversion_ops::hkpheightfieldagent::hkp_height_field_agent_static_linear_cast(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let distances: &[f32] = &[5.0, 5.0];
            e.map(0x0100_0000, 0x0030_0000);
            let log = new_log();
            let (stream, records) = monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            let collector = logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                log,
                body_a: bodies[0],
                body_b: bodies[1],
                input,
                collector,
                stack,
                router,
                stream,
                records,
                requests,
            };
            let _casts = capture(e, SHAPE_B + 0x30, 0, &[(1, 0x38), (3, 0x48)]);
            args![s.body_a, s.body_b, s.input, 0x7777u32, 0u32].to_vec()
        })
        .goes_by_address(&[0x00cb_22f0, 0x00c8_5750])
        .run()
        .assert_same();
    }
    #[test]
    fn constructor_sizes_the_id_array_for_the_spheres() {
        Diff::new(
            entry!(0x00d3_2060, conversion_ops::hkpheightfieldagent::constructor_sizes_the_id_array_for_the_spheres(Ptr, Ptr, u32, u32, u32) -> Ptr),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let distances: &[f32] = &[0.5, 0.5, 0.5];
                e.map(0x0100_0000, 0x0030_0000);
                let log = new_log();
                let (stream, records) = monitor(e, 0x400);
                let stack = e.mem.alloc(0x1000);
                let allocator = logging_object(e, &log, ALLOCATOR);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router, stack);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                    for (row, value) in MOVE.into_iter().enumerate() {
                        store_vec(e, a[0] + 0x10 * row as u32, value);
                    }
                    Ret::default()
                });
                let spheres = e.mem.alloc(0x40);
                for (n, sphere) in SPHERES.into_iter().enumerate() {
                    store_vec(e, spheres + 0x10 * n as u32, sphere);
                }
                let shape_a = logging_object(e, &log, SHAPE_A);
                log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
                log_double(e, &log, SHAPE_A + 0x30, spheres);
                let shape_b = logging_object(e, &log, SHAPE_B);
                let requests: Requests = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&requests);
                let answers = distances.to_vec();
                e.register_double(SHAPE_B + 0x2c, move |e, a| {
                    let request = vec![
                        e.mem.u32(a[1]),
                        e.mem.u32(a[1] + 4),
                        e.mem.u32(a[1] + 8),
                        a[2],
                    ];
                    sink.borrow_mut().push(request);
                    for (n, distance) in answers.iter().enumerate() {
                        store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                    }
                    Ret::default()
                });
                let collector = logging_object(e, &log, COLLECTOR);
                let mut bodies = [0u32; 2];
                for (body, (shape, rows)) in bodies
                    .iter_mut()
                    .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
                {
                    let motion = e.mem.alloc(0x40);
                    for (row, value) in rows.into_iter().enumerate() {
                        store_vec(e, motion + 0x10 * row as u32, value);
                    }
                    *body = e.mem.alloc(0x10);
                    e.mem.set_u32(*body, shape);
                    e.mem.set_u32(*body + 8, motion);
                }
                let input = e.mem.alloc(0x100);
                e.mem.set_f32(input + 8, 1.0);
                store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
                e.mem.set_f32(input + 0x60, 3.0);
                let s = Scene {
                    log,
                    body_a: bodies[0],
                    body_b: bodies[1],
                    input,
                    collector,
                    stack,
                    router,
                    stream,
                    records,
                    requests,
                };
                let data = e.mem.alloc(0x10);
                let reserved = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&reserved);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push(a.to_vec());
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let this = e.mem.alloc(0x30);
                for offset in (0..0x30).step_by(4) {
                    e.mem.set_u32(this + offset, 0xdead_beef);
                }
                let _allocator = e.mem.u32(s.router + 0x10);
                args![this, s.body_a, 0x1111u32, 0x2222u32, MANAGER].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00c9_08c0]).run()
            .assert_same();
    }
}
mod hkppredgskagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GSK_REFRESH_CACHE: u32 = 0x00da_9790;
    const GSK_SOLVE: u32 = 0x00da_ad40;
    const SLOT_GET_VERTICES: u32 = 0x3c;
    const FAKE_VERTICES_A: u32 = 0x0900_0501;
    const FAKE_VERTICES_B: u32 = 0x0900_0502;
    type Seen<T> = Rc<RefCell<Vec<T>>>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct SepWorld {
        pair: u32,
        data: u32,
        out: u32,
        solver_words: Seen<u32>,
    }
    fn body(e: &mut Engine, slot: u32, rows: [Vec4; 4]) -> u32 {
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + SLOT_GET_VERTICES, slot);
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape, table);
        let motion = e.mem.alloc(0x40);
        for (index, row) in rows.into_iter().enumerate() {
            store_vec(e, motion + 0x10 * index as u32, row);
        }
        let body = e.mem.alloc(0x60);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }
    fn vertex_source(e: &mut Engine, slot: u32, seed: f32) {
        e.register_double(slot, move |e, a| {
            for index in 0..a[2] {
                store_vec(e, a[3] + 0x10 * index, [seed + index as f32, 0.0, 0.0, 9.0]);
            }
            Ret::default()
        });
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn hkp_pred_gsk_agent3_sep_normal() {
        Diff::new(entry!(
            0x00d4_1930,
            conversion_ops::hkppredgskagent3::hkp_pred_gsk_agent3_sep_normal(Ptr, u32, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let result: Vec4 = [1.0, 2.0, 3.0, 10.0];
            let refresh: u32 = 0;
            let body_a = body(
                e,
                FAKE_VERTICES_A,
                [
                    [1.0, 2.0, 3.0, 4.0],
                    [5.0, 6.0, 7.0, 8.0],
                    [9.0, 10.0, 11.0, 12.0],
                    [0.0; 4],
                ],
            );
            let body_b = body(e, FAKE_VERTICES_B, [[0.0; 4]; 4]);
            let shape_a = e.mem.u32(body_a);
            let shape_b = e.mem.u32(body_b);
            e.mem.set_f32(shape_a + 0x10, 0.25);
            e.mem.set_f32(shape_b + 0x10, 0.5);
            vertex_source(e, FAKE_VERTICES_A, 1.0);
            vertex_source(e, FAKE_VERTICES_B, 5.0);
            let pair = e.mem.alloc(0x40);
            e.mem.set_u32(pair, body_a);
            e.mem.set_u32(pair + 4, body_b);
            let data = e.mem.alloc(0x40);
            e.mem.set_u8(data + 8, 2);
            e.mem.set_u8(data + 9, 3);
            e.mem.set_u8(data + 0xa, 0xa5);
            let out = e.mem.alloc(0x10);
            let solver_words: Seen<u32> = Rc::default();
            let sink = solver_words.clone();
            e.register_double(GSK_SOLVE, move |e, a| {
                sink.borrow_mut()
                    .extend((0..6).map(|i| e.mem.u32(a[0] + 4 * i)));
                store_vec(e, a[4], result);
                e.mem.set_u32(a[0] + 0x14, refresh);
                Ret::default()
            });
            e.register_double(GSK_REFRESH_CACHE, |_, _| Ret::default());
            let w = SepWorld {
                pair,
                data,
                out,
                solver_words,
            };
            args![w.pair, 0u32, w.data, w.out].to_vec()
        })
        .goes_by_address(&[0x00da_ad40])
        .run()
        .assert_same();
    }
}
mod hkserializeutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use engine_typed::havok::conversion_ops::layouts::ForwardingPackfileListerer;
    const APPLY_PATCHES: u32 = 0x00db_a0d0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;
    const CRT_MEMSET: u32 = 0x00ec_61c0;
    const CURRENT_CONTENTS_VERSION: u32 = 0x010c_f830;
    const CURRENT_VERSION: u32 = 0x00dc_0fb0;
    const DATA_CLASS_DESTRUCTOR: u32 = 0x00db_a660;
    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;
    const DATA_OBJECT_CONSTRUCTOR: u32 = 0x00db_a760;
    const DATA_OBJECT_COPY_CONSTRUCTOR: u32 = 0x00db_a780;
    const DATA_OBJECT_DESTRUCTOR: u32 = 0x00db_a7f0;
    const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;
    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;
    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;
    const DEPRECATED_LOADER_SINGLETON: u32 = 0x0126_9b74;
    const DICT_CONSTRUCTOR: u32 = 0x00dc_8030;
    const DICT_DESTRUCTOR: u32 = 0x00dc_8080;
    const DICT_GET_CONTENTS: u32 = 0x00dc_72a0;
    const ISTREAM_CONSTRUCTOR: u32 = 0x00dc_c6a0;
    const ISTREAM_DESTRUCTOR: u32 = 0x00dc_c160;
    const KEY_CLASS_VERSION: u32 = 0x010c_fa58;
    const KEY_CONTENTS_VERSION: u32 = 0x010c_fa48;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1cb0;
    const MEMORY_COMPARE: u32 = 0x00cb_1290;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEMORY_SET: u32 = 0x00cb_1280;
    const MEM_UTIL_COPY: u32 = 0x00d2_caa0;
    const MEM_UTIL_SET: u32 = 0x00d2_cab0;
    const MESSAGE_STREAM_NOT_OK: u32 = 0x010c_fab8;
    const MESSAGE_STREAM_NULL: u32 = 0x010c_facc;
    const MESSAGE_UNABLE_TO_DETECT: u32 = 0x010c_fa94;
    const MESSAGE_WRONG_PLATFORM: u32 = 0x010c_f9d8;
    const NATIVE_PACKFILE_LOAD: u32 = 0x00dc_0cd0;
    const PATCH_MANAGER_GET_UID: u32 = 0x00db_7dd0;
    const PATCH_MANAGER_SINGLETON: u32 = 0x0126_9b70;
    const PLATFORM_LAYOUT_RULES: u32 = 0x011b_7b88;
    const RECOMPUTE_PATCH_DEPENDENCIES: u32 = 0x00db_8670;
    const REGISTRIES_SINGLETON: u32 = 0x0126_8b08;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_BUF_CONSTRUCTOR: u32 = 0x00d6_1a50;
    const STRING_CHR: u32 = 0x00cb_1140;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    const STRING_LEN: u32 = 0x00cb_10d0;
    const STRING_MAP_CONSTRUCTOR: u32 = 0x00d8_7790;
    const STRING_MAP_DESTRUCTOR: u32 = 0x00d8_77d0;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
    const STRING_PTR_CONSTRUCTOR: u32 = 0x00cb_0a60;
    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;
    const STRING_PTR_PRINTF: u32 = 0x00cb_0c70;
    const STRING_PTR_SET: u32 = 0x00cb_0c50;
    const STRING_STR: u32 = 0x00cb_1130;
    const STRING_TO_INT: u32 = 0x00cb_10f0;
    const TAGFILE_READER_CONSTRUCTOR: u32 = 0x00dc_5d30;
    const TAGFILE_READER_DETECT_FORMAT: u32 = 0x00dc_ca60;
    const TAGFILE_READER_LOAD: u32 = 0x00dc_5d50;
    const TAG_PACKFILE_OPEN: u32 = 0x010c_fa68;
    const TAG_PACKFILE_OPEN_CLOSE: u32 = 0x010c_fa74;
    const TAG_PACKFILE_OPEN_SPACE: u32 = 0x010c_fa84;
    const TO_OBJECT_WITH_REGISTRY: u32 = 0x00dc_32c0;
    const TO_RESOURCE_WITH_REGISTRY: u32 = 0x00dc_3300;
    const TYPE_INFO_REGISTRY_MERGE: u32 = 0x00d4_7970;
    const VERSION_3_0_0: u32 = 0x010c_fa28;
    const VERSION_3_1_0: u32 = 0x010c_fa3c;
    const VERSION_ERROR: u32 = 0x010c_fa34;
    const WORLD_CONSTRUCTOR: u32 = 0x00db_b360;
    const WORLD_DESTRUCTOR: u32 = 0x00db_b3f0;
    const WORLD_GET_CONTENTS: u32 = 0x00db_b620;
    const WORLD_SET_CLASS_REGISTRY: u32 = 0x00db_b490;
    const WORLD_SET_CONTENTS: u32 = 0x00db_b730;
    const WORLD_WRAP_OBJECT: u32 = 0x00db_b4f0;
    const CLASS_REGISTRY_LOOKUP: u32 = 0x0a40_0010;
    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        STRING_PTR_CONSTRUCTOR,
        STRING_PTR_DESTRUCTOR,
        STRING_PTR_ASSIGN,
        STRING_PTR_SET,
        STRING_PTR_PRINTF,
        STRING_STR,
        STRING_LEN,
        STRING_CHR,
        STRING_COMPARE,
        MEMORY_COMPARE,
        MEMORY_SET,
        STRING_TO_INT,
        MEM_UTIL_SET,
        MEM_UTIL_COPY,
        CRT_MEMSET,
        STRING_BUF_CONSTRUCTOR,
        ARRAY_RESERVE,
        REMOVE_REFERENCE,
        STRING_MAP_CONSTRUCTOR,
        STRING_MAP_DESTRUCTOR,
        TYPE_INFO_REGISTRY_MERGE,
        CURRENT_VERSION,
        NATIVE_PACKFILE_LOAD,
        TAGFILE_READER_CONSTRUCTOR,
        TAGFILE_READER_LOAD,
        TAGFILE_READER_DETECT_FORMAT,
        WORLD_CONSTRUCTOR,
        WORLD_DESTRUCTOR,
        WORLD_SET_CONTENTS,
        WORLD_GET_CONTENTS,
        WORLD_SET_CLASS_REGISTRY,
        WORLD_WRAP_OBJECT,
        DICT_CONSTRUCTOR,
        DICT_DESTRUCTOR,
        DICT_GET_CONTENTS,
        DATA_OBJECT_CONSTRUCTOR,
        DATA_OBJECT_COPY_CONSTRUCTOR,
        DATA_OBJECT_DESTRUCTOR,
        DATA_OBJECT_IS_NULL,
        DATA_OBJECT_GET_CLASS,
        DATA_OBJECT_GET_HANDLE,
        DATA_CLASS_DESTRUCTOR,
        DATA_CLASS_GET_NAME,
        TO_OBJECT_WITH_REGISTRY,
        TO_RESOURCE_WITH_REGISTRY,
        CLASS_GET_DESCRIBED_VERSION,
        RECOMPUTE_PATCH_DEPENDENCIES,
        PATCH_MANAGER_GET_UID,
        APPLY_PATCHES,
        MAP_GET_WITH_DEFAULT,
        ISTREAM_CONSTRUCTOR,
        ISTREAM_DESTRUCTOR,
    ];
    const LISTENER_CALLBACK: u32 = 0x0a70_000c;
    const REGISTRIES_SLOTS: u32 = 0x0a20_0000;
    const STRINGS: &[(u32, &str)] = &[
        (VERSION_3_0_0, "Havok-3.0.0"),
        (VERSION_3_1_0, "Havok-3.1.0"),
        (VERSION_ERROR, "error"),
        (KEY_CLASS_VERSION, "classversion"),
        (KEY_CONTENTS_VERSION, "contentsversion"),
        (TAG_PACKFILE_OPEN, "<hkpackfile"),
        (TAG_PACKFILE_OPEN_SPACE, "<hkpackfile "),
        (TAG_PACKFILE_OPEN_CLOSE, "<hkpackfile>"),
        (CURRENT_CONTENTS_VERSION, "Havok-7.1.0-r1"),
        (
            MESSAGE_UNABLE_TO_DETECT,
            "Unable to detect format from stream",
        ),
        (MESSAGE_STREAM_NOT_OK, "Stream is not ok"),
        (MESSAGE_STREAM_NULL, "Stream pointer is null"),
        (MESSAGE_WRONG_PLATFORM, "Wrong platform for packfile"),
    ];
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn clear_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], 0);
        answer(a[0])
    }
    fn install_singletons(e: &mut Engine) -> u32 {
        let class_registry = object_with_slots(e, &[(0x10, CLASS_REGISTRY_LOOKUP)]);
        e.register_double(CLASS_REGISTRY_LOOKUP, |_, _| answer(0));
        e.register(REGISTRIES_SLOTS + 0xc, |_, _| answer(0x7001));
        e.register_double(REGISTRIES_SLOTS + 0x10, move |_, _| answer(class_registry));
        let registries = object_with_slots(
            e,
            &[
                (0xc, REGISTRIES_SLOTS + 0xc),
                (0x10, REGISTRIES_SLOTS + 0x10),
            ],
        );
        e.mem.set_u32(REGISTRIES_SINGLETON, registries);
        for slot in [0x10, 0x14, 0x18] {
            e.register_double(DEPRECATED_SLOTS + slot, move |_, _| answer(0xd000 + slot));
        }
        let deprecated = object_with_slots(
            e,
            &[
                (0x10, DEPRECATED_SLOTS + 0x10),
                (0x14, DEPRECATED_SLOTS + 0x14),
                (0x18, DEPRECATED_SLOTS + 0x18),
            ],
        );
        e.mem.set_u32(DEPRECATED_LOADER_SINGLETON, deprecated);
        e.mem.set_u32(PATCH_MANAGER_SINGLETON, 0x7002);
        class_registry
    }
    fn mem_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        let (x, y) = (e.mem.bytes(a[0], a[2]), e.mem.bytes(a[1], a[2]));
        answer(u32::from(x != y))
    }
    fn mem_copy(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        answer(a[0])
    }
    fn mem_set(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        answer(a[0])
    }
    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }
    fn store_first_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], a[1]);
        answer(a[0])
    }
    fn str_chr(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.cstr(a[0]);
        let at = text.iter().position(|c| u32::from(*c) == a[1]);
        answer(at.map_or(0, |i| a[0] + i as u32))
    }
    fn str_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
    }
    fn str_len(e: &mut Engine, a: &[u32]) -> Ret {
        answer(e.mem.cstr(a[0]).len() as u32)
    }
    fn str_str(e: &mut Engine, a: &[u32]) -> Ret {
        let haystack = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        let at = haystack
            .windows(needle.len())
            .position(|window| window == needle.as_slice());
        answer(at.map_or(0, |i| a[0] + i as u32))
    }
    fn string_ptr_assign(e: &mut Engine, a: &[u32]) -> Ret {
        if a[1] == 0 {
            e.mem.set_u32(a[0], 0);
        } else {
            let text = e.mem.cstr(a[1]);
            let copy = e.mem.alloc(text.len() as u32 + 1);
            e.mem.set_cstr(copy, &text);
            e.mem.set_u32(a[0], copy | 1);
        }
        Ret::default()
    }
    fn string_ptr_set(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.bytes(a[1], a[2]);
        let copy = e.mem.alloc(a[2] + 1);
        e.mem.set_cstr(copy, &text);
        e.mem.set_u32(a[0], copy | 1);
        Ret::default()
    }

    fn to_int(e: &mut Engine, a: &[u32]) -> Ret {
        let text = String::from_utf8(e.mem.cstr(a[0])).unwrap();
        answer(text.trim().parse::<i32>().map_or(a[1], |n| n as u32))
    }
    fn zero(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    const DEPRECATED_SLOTS: u32 = 0x0a30_0000;

    #[test]
    fn forwarding_packfile_listerer_add_data_object_callback() {
        Diff::new(entry!(0x00d4_9420, conversion_ops::hkserializeutil::forwarding_packfile_listerer_add_data_object_callback(Ptr<ForwardingPackfileListerer>, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let handle_class: u32 = 0;
                let callback = |e: &mut Engine, a: &[u32]| {
                    e.mem.set_u32(a[1], 0xbad);
                    Ret::default()
                };
                e.map(0x010c_f000, 0x1000);
                e.map(0x011b_7000, 0x1000);
                e.map(0x0126_8000, 0x2000);
                for address in EXTERNAL {
                    e.register(*address, zero);
                }
                e.register(STRING_STR, str_str);
                e.register(STRING_LEN, str_len);
                e.register(STRING_CHR, str_chr);
                e.register(STRING_COMPARE, str_cmp);
                e.register(MEMORY_COMPARE, mem_cmp);
                e.register(MEMORY_SET, mem_set);
                e.register(MEM_UTIL_SET, mem_set);
                e.register(CRT_MEMSET, mem_set);
                e.register(MEM_UTIL_COPY, mem_copy);
                e.register(STRING_TO_INT, to_int);
                e.register(STRING_PTR_CONSTRUCTOR, clear_word);
                e.register(STRING_PTR_ASSIGN, string_ptr_assign);
                e.register(STRING_PTR_SET, string_ptr_set);
                e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
                for (address, text) in STRINGS {
                    e.mem.set_cstr(*address, text.as_bytes());
                }
                e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);
                install_singletons(e);
                let registry = object_with_slots(e, &[(0x10, CLASS_REGISTRY_LOOKUP)]);
                e.register(CLASS_REGISTRY_LOOKUP, |_, _| answer(0xc1a5));
                e.register_double(REGISTRIES_SLOTS + 0x10, move |_, _| answer(registry));
                e.register(DATA_CLASS_GET_NAME, |_, _| answer(0x4e4e));
                e.register_double(DATA_OBJECT_GET_HANDLE, move |e, a| {
                    e.mem.set_u32(a[1], 0xabc);
                    e.mem.set_u32(a[1] + 4, handle_class);
                    Ret::default()
                });
                e.register(LISTENER_CALLBACK, callback);
                let forwarded = object_with_slots(e, &[(0xc, LISTENER_CALLBACK)]);
                let listener = e.mem.alloc(0x10);
                e.mem.set_u32(listener + 8, forwarded);
                e.mem.set_u32(listener + 0xc, 0x77);

                e.register(WORLD_WRAP_OBJECT, |_, a| answer(a[1]));
                let (out, input) = (e.mem.alloc(4), e.mem.alloc(4));
                args![listener, out, input].to_vec()
            })
            .goes_by_address(&[0x00db_a980,0x00db_a850,0x00db_a680,0x00db_a810,0x00d4_93e0,0x00db_a660]).run()
            .assert_same();
    }
}
mod hkpconvexlistshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{conversion_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT_0126835C: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const CHILD_CAST: u32 = 0x0090_5300;
    const ITERATOR_CHILD: u32 = 0x0090_5200;
    const ITERATOR_FIRST: u32 = 0x0090_5000;
    const ITERATOR_NEXT: u32 = 0x0090_5100;
    #[test]
    fn hkp_convex_list_shape_cast_ray_impl() {
        Diff::new(
            entry!(0x00d5_e500, conversion_ops::hkpconvexlistshape::hkp_convex_list_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let hits: [bool; 3] = [true, false, true];
                e.map(0x0126_8000, 0x1000);
                let stream = e.mem.alloc(0x40);
                let records = e.mem.alloc(0x30);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records);
                e.set_global(PROFILE_SLOT_0126835C, 5u32);
                e.register_double(TLS_GET_VALUE, move |_, a| {
                    assert_eq!(a, [5]);
                    Ret {
                        eax: stream,
                        ..Ret::default()
                    }
                });
                let mut slots = vec![0u32; 8];
                slots[2] = ITERATOR_FIRST;
                slots[3] = ITERATOR_NEXT;
                slots[5] = ITERATOR_CHILD;
                e.put_vtable(0x0090_2000, &slots);
                let mut child_slots = vec![0u32; 9];
                child_slots[8] = CHILD_CAST;
                e.put_vtable(0x0090_3000, &child_slots);
                let children: Vec<u32> = (0..3)
                    .map(|_| {
                        let child = e.mem.alloc(8);
                        e.mem.set_u32(child, 0x0090_3000);
                        child
                    })
                    .collect();
                e.register(ITERATOR_FIRST, |_, _| Ret::default());
                e.register(ITERATOR_NEXT, |_, a| Ret {
                    eax: if a[1] >= 2 { u32::MAX } else { a[1] + 1 },
                    ..Ret::default()
                });
                e.register_double(ITERATOR_CHILD, move |_, a| Ret {
                    eax: children[a[1] as usize],
                    ..Ret::default()
                });
                let casts = Rc::new(RefCell::new(Vec::new()));
                let cast_log = Rc::clone(&casts);
                e.register_double(CHILD_CAST, move |e, a| {
                    let index = cast_log.borrow().len();
                    cast_log.borrow_mut().push(a.to_vec());
                    e.mem.set_u8(a[1], hits[index] as u8);
                    Ret::default()
                });
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x14, 0x0090_2000);
                let collector = e.mem.alloc(0x60);
                e.mem.set_u32(collector + 0x40, 2);
                let (this, collector, _stream, _casts) = (this, collector, stream, casts);
                let result = e.mem.alloc(4);
                let input = e.mem.alloc(0x20);
                args![
                    Ptr::<()>::new(this),
                    Ptr::<()>::new(result),
                    Ptr::<()>::new(input),
                    Ptr::<()>::new(collector)
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_95_draws_an_arrow_from_the_centre_of_the_face {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{conversion_ops, HAVOK};
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;
    const ARROW_DIRECTIONS: u32 = 0x0126_7e30;
    const HALF: u32 = 0x0101_6248;
    const DRAW_FIRST: u32 = 0x0900_0201;
    const DRAW_SECOND: u32 = 0x0900_0202;
    const GET_BOX: u32 = 0x0900_0203;
    type Points = crate::Observations<(u32, Vec<u32>, [f32; 4])>;
    const SHAPE: u32 = 0x0900_0140;
    const SHAPE_VTABLE: u32 = 0x0900_0160;
    const TARGET: u32 = 0x0900_0100;
    const TARGET_VTABLE: u32 = 0x0900_0120;
    #[test]
    fn draws_an_arrow_from_the_centre_of_the_face() {
        Diff::new(entry!(0x00d6_7a50, conversion_ops::support_95_draws_an_arrow_from_the_centre_of_the_face::draws_an_arrow_from_the_centre_of_the_face(Ptr, u32, Ptr, i32, u32, u32, f32, u8)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let directions: [f32; 4] = [0.0, 0.0, 0.0, 7.0];
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x0126_8000, 0x2000);
                for lane in 0..4 {
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                }
                e.mem.set_u32(HALF, 0.5f32.to_bits());
                e.map(0x0900_0000, 0x1000);
                for (i, v) in directions.iter().enumerate() {
                    e.mem.set_f32(ARROW_DIRECTIONS + 4 * i as u32, *v);
                }
                e.mem.set_u32(TARGET, TARGET_VTABLE);
                e.mem.set_u32(TARGET_VTABLE + 0x30, DRAW_FIRST);
                e.mem.set_u32(TARGET_VTABLE + 0x24, DRAW_SECOND);
                e.mem.set_u32(SHAPE, SHAPE_VTABLE);
                e.mem.set_u32(SHAPE_VTABLE + 0x1c, GET_BOX);
                let points: Points = Rc::default();
                let seen = Rc::clone(&points);
                e.register_double(DRAW_FIRST, move |e, a| {
                    let at = a[2];
                    let lanes = std::array::from_fn(|i| e.mem.f32(at + 4 * i as u32));
                    seen.borrow_mut().push((DRAW_FIRST, a.to_vec(), lanes));
                    Ret::default()
                });
                let seen = Rc::clone(&points);
                e.register_double(DRAW_SECOND, move |e, a| {
                    let at = a[1];
                    let lanes = std::array::from_fn(|i| e.mem.f32(at + 4 * i as u32));
                    seen.borrow_mut().push((DRAW_SECOND, a.to_vec(), lanes));
                    Ret::default()
                });
                e.register_double(GET_BOX, move |e, a| {
                    assert_eq!(a[2], 0);
                    for (i, v) in [-1.0f32, -2.0, -3.0, 0.0, 3.0, 4.0, 5.0, 0.0]
                        .iter()
                        .enumerate()
                    {
                        e.mem.set_f32(a[3] + 4 * i as u32, *v);
                    }
                    Ret::default()
                });
                let entity = e.mem.alloc(0x200);
                e.mem.set_u32(entity + 0x10, SHAPE);
                let (_points, entity) = (points, entity);
                args![TARGET, 0x22u32, entity, 4i32, 0x55u32, 0x66u32, 2.0f32, 0u8].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpconstraintsolversetup {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{conversion_ops, HAVOK};
    fn sized_constraint(e: &mut Engine, kind: u8, uses: u16, size: u16) -> u32 {
        let constraint = e.mem.alloc(0x40);
        let info = e.mem.alloc(0x40);
        e.mem.set_u8(constraint + 0x1c, kind);
        e.mem.set_u32(constraint + 0x30, info);
        e.mem.set_u16(info + 0x14, uses);
        e.mem.set_u16(info + 0x18, size);
        constraint
    }
    #[test]
    fn constraints_fit_buffers() {
        Diff::new(
            entry!(0x00d8_8470, conversion_ops::hkpconstraintsolversetup::constraints_fit_buffers(Ptr, Ptr, Ptr, u32) -> Ptr),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let state = e.mem.alloc(0x60);
                e.mem.set_u32(state + 0x28, 1);
                e.mem.set_u32(state + 0x38, 2);
                e.mem.set_u32(state + 0x48, 4);
                let list = [
                    sized_constraint(e, 0, 3, 5),
                    sized_constraint(e, 5, 7, 2),
                    sized_constraint(e, 4, 1, 1),
                ];
                let array = e.mem.alloc(0x20);
                for (index, constraint) in list.iter().enumerate() {
                    e.mem.set_u32(array + 4 * index as u32, *constraint);
                }
                let out = e.mem.alloc(4);
                e.mem.set_u8(out, 0xee);
                args![out, state, array, 3u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkversionpatchmanager {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{conversion_ops, HAVOK};
    #[test]
    fn finds_a_record_by_its_first_two_words() {
        Diff::new(
            entry!(0x00db_a230, conversion_ops::hkversionpatchmanager::finds_a_record_by_its_first_two_words(Ptr, Ptr) -> bool),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let array = e.mem.alloc(12);
                let data = e.mem.alloc(32);
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 4, 2);
                e.mem.set_u32(array + 8, 2);
                e.mem.set_u32(data, 1);
                e.mem.set_u32(data + 4, 2);
                e.mem.set_u32(data + 16, 4);
                e.mem.set_u32(data + 20, 5);
                let key = e.mem.alloc(8);
                e.mem.set_u32(key, 4);
                e.mem.set_u32(key + 4, 5);
                args![array, key].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_99_entries_are_found_by_text_with_null_matching_the_empty_one {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use std::rc::Rc;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    fn table(e: &mut Engine) -> (u32, Log) {
        let this = e.mem.alloc(0x40);
        let entries = e.mem.alloc(0x30);
        let alpha = e.mem.alloc(8);
        e.mem.set_cstr(alpha, b"alpha");
        let beta = e.mem.alloc(8);
        e.mem.set_cstr(beta, b"beta");
        e.mem.set_u32(entries, alpha | 1);
        e.mem.set_u32(entries + 0xc, beta);
        e.mem.set_u32(entries + 0x18, 0);
        for (i, f) in [0x0079_0100u32, 0x0079_0200, 0x0079_0300]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(entries + 0xc * i as u32 + 4, f);
            let add = 100 * (i as u32 + 1);
            e.register_double(f, move |_, a| Ret {
                eax: a[0] + add,
                ..Ret::default()
            });
        }
        let section = e.mem.alloc(8);
        e.mem.set_u32(this + 0xc, entries);
        e.mem.set_u32(this + 0x10, 3);
        e.mem.set_u32(this + 0x18, section);
        let log: Log = Rc::default();
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, vec![a[0]]));
                Ret::default()
            });
        }
        e.register(STRING_COMPARE, |e, a| {
            let (x, y) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: u32::from(x != y),
                ..Ret::default()
            }
        });
        (this, log)
    }
    type Log = crate::Observations<(&'static str, Vec<u32>)>;
    #[test]
    fn entries_are_found_by_text_with_null_matching_the_empty_one() {
        Diff::new(
            entry!(0x00dd_9270, conversion_ops::support_99_entries_are_found_by_text_with_null_matching_the_empty_one::entries_are_found_by_text_with_null_matching_the_empty_one(u32, u32) -> i32),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _) = table(e);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkgeometryprocessing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{conversion_ops, HAVOK};
    const ABS_MASK: u32 = 0x0101_7d10;
    const BLEND_SCALAR: u32 = 0x0101_6248;
    const HALVES: u32 = 0x010c_71d0;
    pub(crate) const ONES: u32 = 0x010e_c7f0;
    const QUARTER_SCALAR: u32 = 0x0101_622c;
    const THIRD_SCALAR: u32 = 0x0106_c2e0;
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }
    fn constants(e: &mut Engine) {
        for page in [
            0x010c_7000,
            0x0101_7000,
            0x0101_1000,
            0x0101_6000,
            0x010e_c000,
            0x0106_c000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.write(HALVES, &[0, 0, 0, 0x3f].repeat(4));
        e.mem.write(ABS_MASK, &[0xff, 0xff, 0xff, 0x7f].repeat(4));
        e.mem.write(ONES, &[0, 0, 0x80, 0x3f].repeat(4));
        e.mem.set_f32(BLEND_SCALAR, 0.25);
        e.mem.set_f32(THIRD_SCALAR, 0.5);
        e.mem.set_f32(QUARTER_SCALAR, 0.25);
    }
    fn vector(e: &mut Engine, lanes: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec4(e, at, lanes);
        at
    }
    #[test]
    fn hk_geometry_processing_squared_distance_from_point_to_line() {
        Diff::new(
            entry!(0x00de_94b0, conversion_ops::hkgeometryprocessing::hk_geometry_processing_squared_distance_from_point_to_line(u32, u32, u32, u32) -> f32),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                constants(e);
                let start = vector(e, [0.0; 4]);
                let end = vector(e, [2.0, 0.0, 0.0, 0.0]);
                let out = e.mem.alloc(4);
                let at = vector(e, [0.5, 1.0, 0.0, 0.0]);
                args![at, start, end, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_101_a_small_divisor_is_raised_to_the_floor_first {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{conversion_ops, HAVOK};
    struct Rig {
        this: u32,
        pair: u32,
    }
    fn put(e: &mut Engine, at: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
    }
    #[test]
    fn a_small_divisor_is_raised_to_the_floor_first() {
        Diff::new(
            entry!(0x00df_6380, conversion_ops::support_101_a_small_divisor_is_raised_to_the_floor_first::a_small_divisor_is_raised_to_the_floor_first(Ptr, Ptr) -> f32),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let divisor: [f32; 4] = [-1.0, 0.0, f32::NAN, 0.25];
                let floor: [f32; 4] = [0.5, 0.5, 0.5, 0.5];
                let this = e.mem.alloc(0x80);
                let rows = e.mem.alloc(0x30);
                let pair = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x74, rows);
                put(e, rows, [1.0, 2.0, 3.0, 0.0]);
                put(e, rows + 0x10, [4.0, 5.0, 6.0, 0.0]);
                put(e, rows + 0x20, [7.0, 8.0, 9.0, 0.0]);
                put(e, this + 0x60, divisor);
                put(e, pair, [1.0, 2.0, 3.0, 0.0]);
                put(e, pair + 0x10, [1.0, 0.5, 2.0, 0.0]);
                e.map(0x0100_0000, 0x0030_0000);
                put(e, 0x010c_7200, floor);
                let r = Rig { this, pair };
                args![r.this, r.pair].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkaboneattachmentclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use std::rc::Rc;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_DESTRUCT: u32 = 0x00cb_0c00;
    const FREE_ARRAY: u32 = 0x00cc_0010;
    const FREE_BLOCK: u32 = 0x00cc_0008;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn hka_bone_attachment_scalar_deleting_destructor() {
        Diff::new(
            entry!(0x00df_e620, conversion_ops::hkaboneattachmentclass::hka_bone_attachment_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let others: &[u32] = &[REMOVE_REFERENCE, STRING_DESTRUCT];
                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::default();
                let vtable = e.mem.alloc(0x20);
                let alloc = e.mem.alloc(0x10);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(alloc, vtable);
                e.mem.set_u32(vtable + 8, FREE_BLOCK);
                e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
                e.mem.set_u32(router + 0x10, alloc);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [FREE_BLOCK, FREE_ARRAY]
                    .iter()
                    .chain(others.iter())
                    .copied()
                {
                    let log = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let (_log, _) = (log, alloc);
                let this = e.mem.alloc(0x60);
                e.mem.set_u32(this + 0x50, 0x7777);
                args![Ptr::<()>::new(this), 0].to_vec()
            })
            .goes_by_address(&[0x00cb_0c00]).run()
            .assert_same();
    }
}
mod hkaanimationbindingclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_DESTRUCT: u32 = 0x00cb_0c00;
    const FREE_ARRAY: u32 = 0x00cc_0010;
    const FREE_BLOCK: u32 = 0x00cc_0008;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn array(e: &mut Engine, header: u32, capacity: u32, element: u32, owned: bool) -> u32 {
        let data = e.mem.alloc(capacity * element);
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, 2);
        e.mem
            .set_u32(header + 8, capacity | if owned { 0 } else { 0x8000_0000 });
        data
    }
    #[test]
    fn hka_animation_binding_destructor() {
        Diff::new(entry!(
            0x00df_e9e0,
            conversion_ops::hkaanimationbindingclass::hka_animation_binding_destructor(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let others: &[u32] = &[REMOVE_REFERENCE, STRING_DESTRUCT];
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x20);
            let alloc = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(alloc, vtable);
            e.mem.set_u32(vtable + 8, FREE_BLOCK);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
            e.mem.set_u32(router + 0x10, alloc);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [FREE_BLOCK, FREE_ARRAY]
                .iter()
                .chain(others.iter())
                .copied()
            {
                let log = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let (_log, _alloc) = (log, alloc);
            let this = e.mem.alloc(0x40);
            let _tracks = array(e, this + 0x1c, 4, 2, true);
            array(e, this + 0x10, 4, 2, false);
            e.mem.set_u32(this + 0xc, 0x5000);
            args![Ptr::<()>::new(this)].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00cb_0c00])
        .run()
        .assert_same();
    }
}
mod support_113_walks_a_field {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn walks_a_field() {
        Diff::new(entry!(
            0x00e3_1740,
            conversion_ops::support_113_walks_a_field::walks_a_field(u8, u32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let addresses: &[u32] = &[0x00e3_1570, 0x00e3_15a0];
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for &address in addresses {
                let calls = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let allocator = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let (_log, _) = (log, allocator);
            let cursor = e.mem.alloc(4);
            e.mem.set_u32(cursor, 0x100);
            args![0u32, 5u32, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn walks_a_field_through() {
        Diff::new(entry!(
            0x00e3_1780,
            conversion_ops::support_113_walks_a_field::walks_a_field_through(u8, u32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let addresses: &[u32] = &[0x00e3_1570, 0x00e3_1010];
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for &address in addresses {
                let calls = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let allocator = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let (_log, _) = (log, allocator);
            let cursor = e.mem.alloc(4);
            e.mem.set_u32(cursor, 0x100);
            args![0u32, 5u32, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkppoweredchaindata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BALL_CURSOR: u32 = 0x00dd_13d0;
    const CALC_MOTOR_DATA: u32 = 0x00dc_fff0;
    const FINISH_JACOBIANS: u32 = 0x00df_21c0;
    const HEADER_RECORD: u32 = 0x00d6_f2b0;
    const LOAD_VELOCITY_ACCUMULATORS: u32 = 0x00dc_ee70;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MOTOR_BEGIN_JACOBIAN: u32 = 0x00d6_cd70;
    const MOTOR_CURSOR: u32 = 0x00dd_13e0;
    const NEGATE_XYZ: u32 = 0x010c_4c00;
    const QUATERNION_SET: u32 = 0x00cb_26e0;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const ROTATION_FROM_QUATERNION: u32 = 0x00cb_2d90;
    const STABILIZED_BALL_SOCKET: u32 = 0x00dc_fc00;

    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct FinishCall {
        block: Vec<u32>,
        indices: Vec<u32>,
        flag_bytes: Vec<u8>,
    }
    const MOTOR_TABLE_DOUBLE: u32 = 0x0900_0228;
    #[derive(Default)]
    struct Seen {
        ball: Vec<BallCall>,
        products: Vec<Vec4>,
        begin: Vec<(u32, Vec4, u32)>,
        calc: Vec<(u32, Vec<u32>)>,
        finish: Vec<FinishCall>,
        table_arguments: Vec<u32>,
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Setup {
        seen: Rc<RefCell<Seen>>,
        allocator: u32,
        frees: Log,
        this: u32,
        input: u32,
        output: u32,
        cursors: u32,
        cells: u32,
        flags: u32,
        bodies: Vec<u32>,
    }
    fn install_router(e: &mut Engine) -> (u32, Log) {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            frees.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (allocator, log)
    }
    type BallCall = (Vec<u32>, Vec4, Vec4, Vec<u32>);
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0210;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    #[test]
    fn powered_chain_build_jacobian() {
        Diff::new(entry!(
            0x00e3_ba40,
            conversion_ops::hkppoweredchaindata::powered_chain_build_jacobian(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let count: u32 = 2;
            let links = count.saturating_sub(1);
            let flag: u8 = 1;
            let persisted: Vec4 = [0.0, 0.0, 1.0, 0.0];
            for page in [
                0x0101_8000,
                0x010d_0000,
                0x0101_e000,
                0x0126_8000,
                0x010c_4000,
            ] {
                e.map(page, 0x1000);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            for lane in 0..3 {
                e.mem.set_u32(NEGATE_XYZ + 4 * lane, 0x8000_0000);
            }
            let (allocator, frees) = install_router(e);
            let seen = Rc::new(RefCell::new(Seen::default()));
            let bodies: Vec<u32> = (0..count).map(|_| e.mem.alloc(0x110)).collect();
            let matrix_a = bodies[0] + 0xf0;
            for address in [HEADER_RECORD, LOAD_VELOCITY_ACCUMULATORS] {
                e.register_double(address, |_, _| Ret::default());
            }
            e.register_double(BALL_CURSOR, |_, _| Ret {
                eax: 0x1000,
                ..Ret::default()
            });
            let cursors = e.mem.alloc(0x60 * links + 0x100);
            e.register_double(MOTOR_CURSOR, move |_, _| Ret {
                eax: cursors,
                ..Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(STABILIZED_BALL_SOCKET, move |e, a| {
                let copy: Vec<u32> = (0..0x20).map(|i| e.mem.u32(a[3] + 4 * i)).collect();
                let call = (a.to_vec(), load_vec(e, a[0]), load_vec(e, a[1]), copy);
                log.borrow_mut().ball.push(call);
                Ret::default()
            });
            e.register_double(QUATERNION_SET, move |e, a| {
                let q = if a[1] == matrix_a {
                    [0.0, 0.0, 0.0, 1.0]
                } else {
                    [0.0, 1.0, 0.0, 0.0]
                };
                store_vec(e, a[0], q);
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(QUATERNION_SET_MUL, move |e, a| {
                log.borrow_mut().products.push(load_vec(e, a[1]));
                let second = load_vec(e, a[2]);
                store_vec(e, a[0], second);
                Ret::default()
            });
            e.register_double(ROTATION_FROM_QUATERNION, |e, a| {
                store_vec(e, a[0], [1.0, 0.0, 0.0, 0.0]);
                store_vec(e, a[0] + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, a[0] + 0x20, [0.0, 0.0, 1.0, 0.0]);
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(MOTOR_BEGIN_JACOBIAN, move |e, a| {
                let call = (a[2], load_vec(e, a[0]), a[1]);
                log.borrow_mut().begin.push(call);
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(CALC_MOTOR_DATA, move |e, a| {
                let query: Vec<u32> = (1..6).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                log.borrow_mut().calc.push((a[0], query));
                for (i, value) in [0.5f32, 1.5, 2.5, 3.5, 4.5, 5.5].into_iter().enumerate() {
                    e.mem.set_f32(a[2] + 4 * i as u32, value);
                }
                Ret::default()
            });
            let table = e.mem.alloc(0x80 * links + 0x80);
            for link in 0..links {
                for axis in 0..3 {
                    let pair = table + 0x18 + 0x30 * link + 8 * axis;
                    e.mem.set_u32(pair, 0x11 + 0x10 * axis);
                    e.mem.set_u32(pair + 4, 0x12 + 0x10 * axis);
                }
            }
            let log = Rc::clone(&seen);
            e.register_double(MOTOR_TABLE_DOUBLE, move |_, a| {
                log.borrow_mut().table_arguments.push(a[1]);
                Ret {
                    eax: table,
                    ..Ret::default()
                }
            });
            let log = Rc::clone(&seen);
            e.register_double(FINISH_JACOBIANS, move |e, a| {
                let block: Vec<u32> = (0..13).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
                let indices = (0..block[0].min(3) + 1)
                    .map(|i| e.mem.u32(block[7] + 4 * i))
                    .collect();
                let flag_bytes = (0..block[0])
                    .map(|i| e.mem.u8(block[9] + 0x40 * i))
                    .collect();
                log.borrow_mut().finish.push(FinishCall {
                    block,
                    indices,
                    flag_bytes,
                });
                Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x28, MOTOR_TABLE_DOUBLE);
            let this = e.mem.alloc(0x60);
            e.mem.set_u32(this, vtable);
            let entries = e.mem.alloc(0x50 * links + 0x50);
            e.mem.set_u32(this + 0x18, entries);
            e.mem.set_u32(this + 0x1c, links);
            for (i, value) in [0.5f32, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5]
                .into_iter()
                .enumerate()
            {
                e.mem.set_f32(this + 0x24 + 4 * i as u32, value);
            }
            for link in 0..links {
                let entry = entries + 0x50 * link;
                store_vec(e, entry, [1.0, 2.0, 3.0, 0.0]);
                store_vec(e, entry + 0x10, [4.0, 5.0, 6.0, 0.0]);
                store_vec(e, entry + 0x20, [0.0, 0.0, 0.0, 1.0]);
                store_vec(e, entry + 0x30, [0.0, 1.0, 0.0, 0.0]);
                for (i, motor) in [0xaau32, 0xbb, 0xcc].into_iter().enumerate() {
                    e.mem.set_u32(entry + 0x40 + 4 * i as u32, motor);
                }
                e.mem.set_u8(entry + 0x4c, flag);
            }
            for (i, &body) in bodies.iter().enumerate() {
                e.mem.set_u32(body + 0xa4, 100 + i as u32);
                let shift = if i == 0 { 10.0 } else { 100.0 };
                for row in 0..3 {
                    let mut v = [0.0f32; 4];
                    v[row] = 1.0;
                    store_vec(e, body + 0xf0 + 0x10 * row as u32, v);
                }
                store_vec(e, body + 0x120, [shift, shift * 2.0, shift * 3.0, 1.0]);
            }
            let list = e.mem.alloc(4 * count);
            for (i, &body) in bodies.iter().enumerate() {
                e.mem.set_u32(list + 4 * i as u32, body);
            }
            let side = e.mem.alloc(0x40);
            let flags = e.mem.alloc(0x30 * links + 0x100);
            e.mem.set_u32(side + 0x1c, flags);
            for link in 0..links {
                e.mem
                    .set_u8(flags + 0x30 * links + link, 0x50 + (link & 0xf) as u8);
            }
            let chain = e.mem.alloc(0x50);
            e.mem.set_u32(chain + 0x14, bodies[0]);
            e.mem.set_u32(chain + 0x30, side);
            e.mem.set_u32(chain + 0x38, list);
            e.mem.set_u32(chain + 0x3c, count);
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 4, 2.0);
            e.mem.set_f32(input + 8, 3.0);
            e.mem.set_u32(input + 0x30, 1000);
            e.mem.set_u32(input + 0x60, chain);
            let cells = e.mem.alloc(0x40 * links + 0x100);
            e.mem.set_u32(input + 0x64, cells);
            store_vec(e, cells + ((links + 3) & !3) + 3 * links * 16, persisted);
            let output = e.mem.alloc(0x20);
            e.mem.set_u32(output, 0x77);
            let s = Setup {
                seen,
                allocator,
                frees,
                this,
                input,
                output,
                cursors,
                cells,
                flags,
                bodies,
            };
            args![s.this, s.input, s.output].to_vec()
        })
        .goes_by_address(&[
            0x00d6_f2b0,
            0x00c8_5750,
            0x00dd_13d0,
            0x00dd_13e0,
            0x00dc_ee70,
            0x00cb_26e0,
            0x00c6_6320,
            0x00e3_b680,
            0x00cb_2d90,
            0x00dc_fff0,
            0x00df_21c0,
        ])
        .run()
        .assert_same();
    }
}
mod support_113_starts_after_the_index {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Mesh {
        this: u32,
        vertices: u32,
        log: Rc<RefCell<Vec<Vec<u32>>>>,
    }
    #[test]
    fn starts_after_the_index() {
        Diff::new(
            entry!(0x00e3_c3b0, conversion_ops::support_113_starts_after_the_index::starts_after_the_index(Ptr, i32) -> i32),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let answers: Vec<u8> = vec![1, 0];
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(0x0104_da48, 0x7f7f_ffeeu32);
                e.set_global(0x0104_e148, 0xff7f_ffeeu32);
                e.set_global(0x0101_1d78, 0u32);
                e.set_global(0x011b_2e90, 0x3c23_d70au32);
                let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
                let calls = Rc::clone(&log);
                let remaining = Rc::new(RefCell::new(answers.into_iter()));
                e.register_double(0x00ce_b8d0, move |e, a| {
                    calls.borrow_mut().push(a.to_vec());
                    let answer = remaining.borrow_mut().next().unwrap_or(0);
                    e.mem.set_u8(a[0], answer);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                let this = e.mem.alloc(0x40);
                let vertices = e.mem.alloc(0x80);
                let triangles = e.mem.alloc(0x40);
                for (index, corners) in [[0u32, 1, 2], [1, 2, 3], [2, 3, 4]].into_iter().enumerate()
                {
                    for (field, corner) in corners.into_iter().enumerate() {
                        e.mem
                            .set_u32(triangles + 16 * index as u32 + 4 * field as u32, corner);
                    }
                }
                e.mem.set_u32(this + 8, vertices);
                e.mem.set_u32(this + 0x14, triangles);
                e.mem.set_u32(this + 0x18, 3);
                let m = Mesh {
                    this,
                    vertices,
                    log,
                };
                args![m.this, 0i32].to_vec()
            })
            .goes_by_address(&[0x00ce_b8d0]).run()
            .assert_same();
    }
}
mod hkpconstraintchainutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::conversion_ops;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;
    const ADD_CONSTRAINT_INFO: u32 = 0x00e3_b850;
    const CHAIN_ADD_ENTITY: u32 = 0x00dd_04d0;
    const CHAIN_INSTANCE_CONSTRUCT: u32 = 0x00dd_0530;
    const GET_CONSTRAINT_MOTORS: u32 = 0x00e5_ae60;
    const GET_CONSTRAINT_PIVOTS: u32 = 0x00e5_ad40;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const POWERED_CHAIN_DATA_CONSTRUCT: u32 = 0x00e3_b8f0;
    const QUATERNION_PRODUCT: u32 = 0x00c7_4b70;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const REPORT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;
    const REPORT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;
    const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;
    type Calls = crate::Observations<(u32, Vec<u32>)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        log: Calls,
        constraints: u32,
        chain: u32,
        data: u32,
        entities: [u32; 3],
    }
    #[test]
    fn build_powered_chain() {
        Diff::new(
            entry!(0x00e5_b510, conversion_ops::hkpconstraintchainutil::build_powered_chain(Ptr, u8) -> Ptr),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let pairs = [(0usize, 1usize), (1, 2)];
                let motors = [[0x71u32, 0x72, 0x73], [0x74, 0, 0]];
                e.map(0x0100_0000, 0x0030_0000);
                let log: Calls = Rc::new(RefCell::new(Vec::new()));
                let data_block = e.mem.alloc(0x40);
                let chain_block = e.mem.alloc(0x48);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, 0x0900_0004);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let blocks = Rc::new(RefCell::new(VecDeque::from([data_block, chain_block])));
                let sink = Rc::clone(&log);
                e.register_double(0x0900_0004, move |_, a| {
                    sink.borrow_mut().push((4, a[1..].to_vec()));
                    Ret {
                        eax: blocks.borrow_mut().pop_front().unwrap(),
                        ..Ret::default()
                    }
                });
                for address in [POWERED_CHAIN_DATA_CONSTRUCT, CHAIN_INSTANCE_CONSTRUCT] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret {
                            eax: a[0],
                            ..Ret::default()
                        }
                    });
                }
                let list = e.mem.alloc(0x20);
                e.mem.set_u32(chain_block + 0x38, list);
                let sink = Rc::clone(&log);
                e.register_double(CHAIN_ADD_ENTITY, move |e, a| {
                    sink.borrow_mut().push((CHAIN_ADD_ENTITY, a.to_vec()));
                    let count = e.mem.u32(a[0] + 0x3c);
                    e.mem.set_u32(list + 4 * count, a[1]);
                    e.mem.set_u32(a[0] + 0x3c, count + 1);
                    Ret::default()
                });
                for address in [
                    REMOVE_REFERENCE,
                    QUATERNION_PRODUCT,
                    REPORT_BUILDER_CONSTRUCT,
                    REPORT_BUILDER_TEXT,
                    REPORT_BUILDER_DESTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ADD_CONSTRAINT_INFO, move |e, a| {
                    sink.borrow_mut().push((
                        ADD_CONSTRAINT_INFO,
                        vec![
                            a[0],
                            e.mem.u32(a[1]),
                            e.mem.u32(a[2]),
                            a[3],
                            a[4],
                            a[5],
                            a[6],
                        ],
                    ));
                    Ret::default()
                });
                let infos = e.mem.alloc(0x200);
                e.mem.set_u32(data_block + 0x18, infos);
                e.mem.set_u32(data_block + 0x1c, 2);
                let entities = [e.mem.alloc(0x200), e.mem.alloc(0x200), e.mem.alloc(0x200)];
                let array = e.mem.alloc(8);
                for (slot, (a, b)) in pairs.into_iter().enumerate() {
                    let constraint = e.mem.alloc(0x40);
                    e.mem.set_u32(constraint + 0x14, entities[a]);
                    e.mem.set_u32(constraint + 0x18, entities[b]);
                    e.mem.set_u32(constraint + 0xc, 0xda70 + slot as u32);
                    e.mem.set_u32(array + 4 * slot as u32, constraint);
                }
                let constraints = e.mem.alloc(8);
                e.mem.set_u32(constraints, array);
                e.mem.set_u32(constraints + 4, 2);
                let sink = Rc::clone(&log);
                e.register_double(GET_CONSTRAINT_PIVOTS, move |e, a| {
                    sink.borrow_mut().push((GET_CONSTRAINT_PIVOTS, vec![a[0]]));
                    let data_word = e.mem.u32(a[0] + 0xc);
                    e.mem.set_u32(a[1], data_word);
                    e.mem.set_u32(a[2], data_word + 0x10);
                    Ret::default()
                });
                let queue = Rc::new(RefCell::new(VecDeque::from(motors)));
                let sink = Rc::clone(&log);
                e.register_double(GET_CONSTRAINT_MOTORS, move |e, a| {
                    sink.borrow_mut().push((GET_CONSTRAINT_MOTORS, vec![a[0]]));
                    let [twist, cone, plane] = queue.borrow_mut().pop_front().unwrap();
                    e.mem.set_u32(a[1], twist);
                    e.mem.set_u32(a[2], cone);
                    e.mem.set_u32(a[3], plane);
                    Ret::default()
                });
                let rig = Rig {
                    log,
                    constraints,
                    chain: chain_block,
                    data: data_block,
                    entities,
                };
                let [_e1, _e2, _e3] = rig.entities;
                args![rig.constraints, 0u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00e3_b8f0,0x00dd_0530,0x00dd_04d0,0x00e5_ad40,0x00c7_4b70,0x00e5_ae60,0x00e3_b850]).run()
            .assert_same();
    }
}
