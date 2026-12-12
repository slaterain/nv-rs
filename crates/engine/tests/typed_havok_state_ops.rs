//! Profiling buffers start full so comparisons do not depend on host clock readings.
//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod bhkworld {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops::layouts::{BhkPickData, BhkWorld};
    use engine_typed::havok::{state_ops, HAVOK};
    const HAVOK_WORLD_DESTRUCTOR: u32 = 0x00c9_3e50;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const MEMORY_ALLOCATOR_DESTRUCTOR: u32 = 0x00cb_f1a0;
    #[test]
    fn bhk_world_set_hk_object() {
        Diff::new(entry!(
            0x00c6_6240,
            state_ops::bhkworld::bhk_world_set_hk_object(Ptr<BhkWorld>, u32)
        ))
        .goes_by_address(&[0x00c8_7c50])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this: Ptr<BhkWorld> = e.new_object();
            e.register_double(0x00c8_7c50, move |_, a| {
                assert_eq!(a, [this.addr(), 0x5555_0001]);
                Ret::default()
            });
            args![this, 0x5555_0001u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ahkp_world_delete() {
        Diff::new(entry!(0x00c6_6510, state_ops::bhkworld::ahkp_world_delete(Ptr, u8) -> Ptr))
            .goes_by_address(&[0x00c9_3e50, 0x00c8_5750])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let this = e.mem.alloc(8);
                let router = e.mem.alloc(0x14);
                let allocator = e.mem.alloc(4);
                e.map(0x0400_0000, 0x1000);
                e.mem.set_u16(this + 4, 0x360);
                e.mem.set_u32(router + 0x10, allocator);
                e.put_vtable(0x0400_0000, &[0, 0, 0x0400_0100]);
                e.mem.set_u32(allocator, 0x0400_0000);
                e.register_double(HAVOK_WORLD_DESTRUCTOR, move |_, a| {
                    assert_eq!(a, [this]);
                    Ret::default()
                });
                e.register_double(0x00c8_5750, move |_, _| ret(router));
                e.register_double(0x0400_0100, move |_, a| {
                    assert_eq!(a, [allocator, this, 0x360]);
                    Ret::default()
                });
                args![this, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_memory_allocator_delete() {
        Diff::new(
            entry!(0x00c6_6540, state_ops::bhkworld::bhk_memory_allocator_delete(Ptr, u32) -> Ptr),
        )
        .goes_by_address(&[0x00cb_f1a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = e.mem.alloc(4);
            e.register_double(MEMORY_ALLOCATOR_DESTRUCTOR, move |_, a| {
                assert_eq!(a[0], this);
                Ret::default()
            });
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_memory_allocator_delete() {
        Diff::new(
            entry!(0x00c6_6560, state_ops::bhkworld::hk_memory_allocator_delete(Ptr, u32) -> Ptr),
        )
        .goes_by_address(&[0x00cb_f1a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = e.mem.alloc(4);
            e.mem.set_u32(this, 0x1234);
            e.register_double(MEMORY_ALLOCATOR_DESTRUCTOR, move |_, a| {
                assert_eq!(a[0], this);
                Ret::default()
            });
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_scale_origin() {
        Diff::new(entry!(
            0x00c6_6be0,
            state_ops::bhkworld::bhk_world_scale_origin(Ptr<BhkWorld>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this: Ptr<BhkWorld> = e.new_object();
            let input = e.mem.alloc(16);
            e.register_double(0x0045_8620, move |_, a| {
                assert_eq!(a, [input, this.addr() + 0x60]);
                Ret::default()
            });
            args![this, input].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_kill_cinfo() {
        Diff::new(entry!(
            0x00c6_6e70,
            state_ops::bhkworld::bhk_world_kill_cinfo(Ptr<BhkWorld>, u8)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this: Ptr<BhkWorld> = e.new_object();
            let base = e.mem.alloc(4);
            e.set(this, BhkWorld::pInfo, Ptr::new(base + 0xf0));
            e.put_vtable(0x0400_0000, &[0x0400_0100]);
            e.mem.set_u32(base, 0x0400_0000);
            e.register_double(0x0400_0100, move |_, a| {
                assert_eq!(a, [base, 1]);
                Ret::default()
            });
            let tls = e.tls();
            e.mem.set_u32(tls + 0x2b4, 3);
            args![this, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_pick_data_get_ni_av_object() {
        Diff::new(entry!(
            0x00c6_6fb0,
            state_ops::bhkworld::bhk_pick_data_get_ni_av_object(Ptr<BhkPickData>) -> Ptr
        ))
        .goes_by_address(&[0x00c7_fa90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this: Ptr<BhkPickData> = e.new_object();
            let collidable = e.mem.alloc(4);
            e.set(this, BhkPickData::rootCollidable, Ptr::new(collidable));
            e.register_double(0x00c7_fa90, move |_, a| {
                assert_eq!(a[0], collidable);
                ret(0x0700_1234)
            });
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhknicollisionobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops::layouts::BhkNiCollisionObject;
    use engine_typed::havok::{state_ops, HAVOK};
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const OBJECT_COUNT: u32 = 0x0126_7b60;
    const ROTATION_EPSILON: u32 = 0x0101_7d00;
    const TRANSLATION_EPSILON: u32 = 0x0101_3ea4;
    const STRING_BLOCK: u32 = 0x7800_0000;
    const STRING_HANDLE: u32 = STRING_BLOCK + 8;
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const BASE_LOAD_BINARY: u32 = 0x00a8_0fd0;
    const STREAM_FINISH_BINARY: u32 = 0x00a6_45b0;
    fn collision_object(e: &mut Engine) -> Ptr<BhkNiCollisionObject> {
        e.new_object::<BhkNiCollisionObject>()
    }
    fn stream_fixture(e: &mut Engine) -> (u32, u32) {
        let stream = object_with_slots(e, 0x300, &[(0x30, 0x7000_0030)]);
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u32(io + 4, 10);
        e.mem.set_u32(io + 8, 0x7000_0008);
        e.mem.set_u32(io + 0xc, 0x7000_000c);
        (stream, io)
    }
    #[test]
    fn bhk_ni_collision_object_get_face_up() {
        Diff::new(entry!(0x00c6_b7b0, state_ops::bhknicollisionobject::bhk_ni_collision_object_get_face_up(Ptr, u32) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(OBJECT_COUNT, 0x20);
                e.map(EMPTY_FIXED_STRING, 4);
                e.map(ROTATION_EPSILON, 4);
                e.map(TRANSLATION_EPSILON, 4);
                e.register(INTERLOCKED_INCREMENT, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_add(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });
                e.register(INTERLOCKED_DECREMENT, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_sub(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });

                e.map(STRING_BLOCK, 0x20);
                e.mem.set_u32(STRING_BLOCK, 5);
                e.mem.set_u32(EMPTY_FIXED_STRING, 0x9000);
                e.register(FIXED_STRING_CREATE, |_, _| ret(STRING_HANDLE));

                e.register(0x7000_009c, |e, a| {
                    assert_eq!(e.mem.u32(a[1]), STRING_HANDLE);
                    ret(e.mem.u32(a[0] + 0x24))
                });
                let node = object_with_slots(e, 0x100, &[(0x9c, 0x7000_009c)]);
                let named = e.mem.alloc(0x100);
                e.mem.set_f32(named + 0x84, 2.0);
                e.mem.set_f32(node + 0x84, -1.0);
                args![node, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_ni_collision_object_load_binary() {
        Diff::new(entry!(
            0x00c6_c330,
            state_ops::bhknicollisionobject::bhk_ni_collision_object_load_binary(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(OBJECT_COUNT, 0x20);
            e.map(EMPTY_FIXED_STRING, 4);
            e.map(ROTATION_EPSILON, 4);
            e.map(TRANSLATION_EPSILON, 4);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(BASE_LOAD_BINARY, |_, _| ret(0));
            e.register(STREAM_FINISH_BINARY, |_, _| ret(0));
            e.register(0x7000_0008, |e, a| {
                assert_eq!((a[2], a[4]), (2, 1));
                assert_eq!(e.mem.u32(a[3]), 2);
                e.mem.set_u16(a[1], 0x1234);
                ret(2)
            });
            let (stream, _io) = stream_fixture(e);
            let this = collision_object(e);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkragdollcontroller {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ANGLE_LIMIT_HARD: u32 = 0x0126_7d30;
    const ANGLE_LIMIT_SOFT: u32 = 0x0126_7d24;
    const ARC_COSINE_ONE: u32 = 0x0101_2068;
    const ARC_COSINE_PI: u32 = 0x0102_b3c8;
    const CRT_ARC_COSINE: u32 = 0x00ec_a1d0;
    const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
    const NORMALISE_VECTOR: u32 = 0x0056_11c0;
    const POSE_BONE_TRANSFORM: u32 = 0x00cd_a8e0;
    const QUATERNION_ABS_MASK: u32 = 0x0101_7d10;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const QUATERNION_TOLERANCE: u32 = 0x0101_7d00;
    const ROOT_HALF: u32 = 0x0101_6248;
    const ROOT_THREE: u32 = 0x0101_7718;
    const SET_AXIS_ANGLE: u32 = 0x00cb_2450;
    const SIGN_LANES: u32 = 0x010c_44d0;
    const VECTOR_FILL: u32 = 0x0101_1d78;
    fn load4(e: &Engine, address: u32) -> [f32; 4] {
        [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
    }
    fn store4(e: &mut Engine, address: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }
    const BONE_OBJECT: u32 = 0x0f00_0000;
    type Seen = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn vec4(e: &mut Engine, lanes: [f32; 4]) -> u32 {
        let address = e.mem.alloc(0x10);
        store4(e, address, lanes);
        address
    }
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const VCALL_THIS: u32 = 0x7777_0000;
    fn calls_to(log: &CallLog, address: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == address)
            .map(|c| c.1.clone())
            .collect()
    }
    fn recorder(e: &mut Engine, log: &CallLog, address: u32, eax: u32) {
        let kept = Rc::clone(log);
        e.register_double(address, move |_, a| {
            kept.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn a_target_close_to_the_current_quaternion_changes_nothing() {
        Diff::new(entry!(0x00c7_55e0, state_ops::bhkragdollcontroller::a_target_close_to_the_current_quaternion_changes_nothing(Ptr, u32, Ptr) -> f32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let index: u32 = 1;

                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ARC_COSINE_ONE, 1.0f32);
                e.set_global(ARC_COSINE_PI, std::f32::consts::PI);
                e.set_global(QUATERNION_TOLERANCE, 0.001f32);
                e.set_global(ROOT_THREE, 3.0f32);
                e.set_global(ROOT_HALF, 0.5f32);
                e.set_global(VECTOR_FILL, 0.0f32);
                e.set_global(DEGREES_TO_RADIANS, 0.017453292519943295f64);
                e.set_global(ANGLE_LIMIT_SOFT, 10.0f32);
                e.set_global(ANGLE_LIMIT_HARD, 90.0f32);
                for lane in 0..4 {
                    e.mem.set_u32(QUATERNION_ABS_MASK + 4 * lane, 0x7fff_ffff);
                    e.mem.set_u32(SIGN_LANES + 4 * lane, 0x8000_0000);
                }
                for (lane, value) in [0.0f32, 0.0, 0.0, 1.0].into_iter().enumerate() {
                    e.mem.set_f32(0x010c_71b0 + 4 * lane as u32, value);
                }
                e.register(CRT_ARC_COSINE, |_, a| Ret {
                    st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).acos(),
                    ..Ret::default()
                });

                let seen: Seen = Rc::new(RefCell::new(Vec::new()));
                let this = e.mem.alloc(0x400);
                let entry = this + index * 0x50;
                store4(e, entry + 0x120, [0.0, 0.0, 0.0, 1.0]);
                e.mem.set_u32(entry + 0xf0, BONE_OBJECT);
                e.mem.set_u16(entry + 0xf4, 0xfffe);
                let transform = e.mem.alloc(0x40);
                let log = Rc::clone(&seen);
                e.register_double(POSE_BONE_TRANSFORM, move |_, a| {
                    log.borrow_mut().push((POSE_BONE_TRANSFORM, a.to_vec()));
                    transform.into_ret()
                });
                for address in [SET_AXIS_ANGLE, NORMALISE_VECTOR] {
                    let log = Rc::clone(&seen);
                    e.register_double(address, move |e, a| {
                        let mut words = a.to_vec();
                        words.extend((0..4).map(|lane| {
                            e.mem
                                .u32(a[1 - (address == NORMALISE_VECTOR) as usize] + 4 * lane)
                        }));
                        log.borrow_mut().push((address, words));
                        Ret::default()
                    });
                }

                let log = Rc::clone(&seen);
                e.register_double(QUATERNION_SET_MUL, move |e, a| {
                    log.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                    let lanes = load4(e, a[1]);
                    store4(e, a[0], lanes);
                    Ret::default()
                });
                let (_seen, this, _) = (seen, this, transform);
                let target = vec4(e, [0.0005, 0.0, 0.0, 1.0]);
                args![this, 1u32, target].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn small_stdcall_helpers_store_and_allocate() {
        Diff::new(entry!(
            0x00c7_6010,
            state_ops::bhkragdollcontroller::small_stdcall_helpers_store_and_allocate(u32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            recorder(e, &log, MEMORY_ALLOCATE, 0x3333);
            recorder(e, &log, MEMORY_DEALLOCATE, 0);
            assert_eq!(e.call(0x00c7_5f40, &args![0x5555u32, 5u32]).u32(), 0x3333);
            assert_eq!(
                calls_to(&log, MEMORY_ALLOCATE),
                vec![vec![MEMORY_MANAGER, 20]]
            );
            let item = e.mem.alloc(0x10);
            e.call(
                0x00c7_5f60,
                &args![VCALL_THIS, item, 0xaabbu32, 0x1_2345u32],
            );
            assert_eq!((e.mem.u32(item + 4), e.mem.u16(item + 8)), (0xaabb, 0x2345));
            args![VCALL_THIS, item].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bs_simple_array_bone_transf_reallocate() {
        Diff::new(entry!(0x00c7_a600, state_ops::bhkragdollcontroller::bs_simple_array_bone_transf_reallocate(Ptr, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log = CallLog::default();
                recorder(e, &log, MEMORY_ALLOCATE, 0x5555);
                recorder(e, &log, 0x00aa_4150, 0x6666);
                assert_eq!(e.call(0x00c7_a5d0, &args![0x7777u32, 3u32]).u32(), 0x5555);
                assert_eq!(
                    calls_to(&log, MEMORY_ALLOCATE),
                    vec![vec![MEMORY_MANAGER, 0xa8]]
                );
                args![0x5555u32, 0x1234u32, 2u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const COPY_VERTEX: u32 = 0x0045_8620;
    const CREATE_NORMALS: u32 = 0x00a6_69f0;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERN_STRING: u32 = 0x00a5_b690;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    const PREPARE_DEBUG_GEOM: u32 = 0x00c8_11f0;
    const SCOPE_WORD: u32 = 0x2b4;
    const SET_INTERNED_NAME: u32 = 0x00a5_b950;
    const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4410;
    fn geometry(e: &mut Engine) -> u32 {
        let vertices = e.mem.alloc(0x30);
        for n in 0..3u32 {
            e.mem.set_f32(vertices + 16 * n, (n + 1) as f32);
            e.mem.set_f32(vertices + 16 * n + 4, 10.0);
            e.mem.set_f32(vertices + 16 * n + 8, 20.0);
        }
        let triangles = e.mem.alloc(0x20);
        for (n, indices) in [[0u32, 1, 2], [2, 1, 0x1_0003]].into_iter().enumerate() {
            for (corner, index) in indices.into_iter().enumerate() {
                e.mem
                    .set_u32(triangles + 16 * n as u32 + 4 * corner as u32, index);
            }
        }
        let geometry = e.mem.alloc(0x20);
        e.mem.set_u32(geometry, vertices);
        e.mem.set_u32(geometry + 4, 3);
        e.mem.set_u32(geometry + 0xc, triangles);
        e.mem.set_u32(geometry + 0x10, 2);
        geometry
    }
    #[test]
    fn bhk_shape_build_display_from_hk_geometry() {
        Diff::new(entry!(
            0x00c8_4fa0,
            state_ops::bhkshape::bhk_shape_build_display_from_hk_geometry(Ptr, u32, Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c8_11f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register_double(MEMORY_ALLOCATE, |e, a| {
                let thread = e.tls();
                assert_eq!(e.mem.u32(thread + SCOPE_WORD), 0x10);
                e.mem.alloc(a[1]).into_ret()
            });
            e.register(COPY_VERTEX, |e, a| {
                for word in 0..3 {
                    let value = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, value);
                }
                Ret::default()
            });
            e.register(HEAP_ALLOCATE, |e, _| e.mem.alloc(0xc4).into_ret());
            e.register(TRI_SHAPE_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 0xb8, 0x7777);
                a[0].into_ret()
            });
            e.register(INTERN_STRING, |_, _| 0x5000_0100u32.into_ret());
            e.register(SET_INTERNED_NAME, |_, _| Ret::default());
            e.register(INTERLOCKED_DECREMENT, |_, _| Ret::default());
            e.register(CREATE_NORMALS, |_, _| Ret::default());
            e.register(PREPARE_DEBUG_GEOM, |_, _| Ret::default());

            let geometry = geometry(e);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, 0xffff_ffe9);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            args![this, 0x1111u32, geometry, 0x3333u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmemoryrouter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    fn heap_router(e: &mut Engine) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0x4500_0000, 0x4500_0001]);
        let router = e.mem.alloc(8);
        e.mem.set_u32(router, 0x4400_0000);
        e.register(0x4500_0000, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(0x4500_0001, |_, _| Ret::default());
        router
    }
    #[test]
    fn hk_memory_router_aligned_free() {
        Diff::new(entry!(
            0x00c8_5660,
            state_ops::hkmemoryrouter::hk_memory_router_aligned_free(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let router = heap_router(e);
            let aligned = e.call(0x00c8_5620, &args![router, 0x30u32, 0x40u32]).u32();
            let _block = aligned - e.mem.u32(aligned - 8);

            args![router, aligned].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};

    #[test]
    fn hkp_motion_set_mass_inv() {
        Diff::new(entry!(
            0x00c8_6480,
            state_ops::hkpmotion::hkp_motion_set_mass_inv(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let motion = e.mem.alloc(0x130);
            e.call(0x00c8_6420, &args![motion, 7u8]);
            assert_eq!(e.mem.u8(motion + 0xbe), 7);
            args![motion, 0.5f32.to_bits()].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkmousespringaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;
    const UNARY_SAVE_BINARY: u32 = 0x00c8_68b0;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn calls_to(log: &Calls, addr: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == addr)
            .map(|c| c.1.clone())
            .collect()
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
    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    #[test]
    fn bhk_mouse_spring_action_save_binary() {
        Diff::new(entry!(
            0x00c8_6f10,
            state_ops::bhkmousespringaction::bhk_mouse_spring_action_save_binary(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, UNARY_LOAD_BINARY, 0, &log);
            record(e, UNARY_SAVE_BINARY, 0, &log);
            let info = e.mem.alloc(0x50);
            e.register_double(0x0900_0080, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_0080)]);
            let stream = e.mem.alloc(0x300);
            for index in 0..12 {
                e.mem.set_u32(info + 0x10 + 4 * index, 0x0102_0304);
            }
            e.mem.set_u32(info + 0xc, 0x0102_0304);
            e.mem.set_u32(info + 0x40, 0x0102_0304);

            e.mem.set_u8(stream + 0x1e5, 1);
            e.call(0x00c8_6e80, &args![this, stream]);
            assert_eq!(e.mem.u32(info + 0x10), 0x0102_0304);
            assert_eq!(calls_to(&log, UNARY_LOAD_BINARY), [[this, stream]]);

            e.mem.set_u8(stream + 0x1e5, 0);
            e.call(0x00c8_6e80, &args![this, stream]);
            for index in 0..12 {
                assert_eq!(e.mem.u32(info + 0x10 + 4 * index), 0x0403_0201);
            }
            assert_eq!(e.mem.u32(info + 0xc), 0x0102_0304);
            assert_eq!(e.mem.u32(info + 0x40), 0x0102_0304);

            e.mem.set_u8(stream + 0x1e4, 0);
            e.register_double(UNARY_SAVE_BINARY, move |e, _| {
                assert_eq!(e.mem.u32(info + 0x3c), 0x0102_0304);
                Ret::default()
            });
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkserializable {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const NI_STREAM_OBJECT: u32 = 0x00a8_9af0;
    const WRITE_FILE: u32 = 0x7000_1004;
    fn object(e: &mut Engine) -> u32 {
        e.put_vtable(
            OBJECT_VTABLE,
            &(0..0x30)
                .map(|slot| match slot * 4 {
                    0x8c => SET_HK_OBJECT_SLOT,
                    0x94 => GET_WORLD_SLOT,
                    0xa0 => REMOVE_SLOT,
                    0xa4 => POST_INIT_SLOT,
                    0xa8 => CINFO_SIZE_SLOT,
                    0xac => LOAD_CINFO_SLOT,
                    0xb0 => SET_CINFO_SLOT,
                    0xb4 => CREATE_CINFO_SLOT,
                    _ => 0,
                })
                .collect::<Vec<u32>>(),
        );
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, OBJECT_VTABLE);
        this
    }
    fn virtual_doubles(e: &mut Engine, cinfo: u32, size: u32) {
        e.register_double(CREATE_CINFO_SLOT, move |e, a| {
            e.mem.set_u8(a[1], 1);
            cinfo.into_ret()
        });
        e.register_double(CINFO_SIZE_SLOT, move |_, _| size.into_ret());
        for slot in [
            SET_HK_OBJECT_SLOT,
            REMOVE_SLOT,
            POST_INIT_SLOT,
            LOAD_CINFO_SLOT,
            SET_CINFO_SLOT,
        ] {
            e.register(slot, |_, _| Ret::default());
        }
    }
    const CINFO_SIZE_SLOT: u32 = 0x7000_00a8;
    const CREATE_CINFO_SLOT: u32 = 0x7000_00b4;
    const GET_WORLD_SLOT: u32 = 0x7000_0094;
    const LOAD_CINFO_SLOT: u32 = 0x7000_00ac;
    const OBJECT_VTABLE: u32 = 0x7001_1000;
    const POST_INIT_SLOT: u32 = 0x7000_00a4;
    const REMOVE_SLOT: u32 = 0x7000_00a0;
    const SET_CINFO_SLOT: u32 = 0x7000_00b0;
    const SET_HK_OBJECT_SLOT: u32 = 0x7000_008c;
    #[test]
    fn bhk_serializable_save_binary() {
        Diff::new(entry!(
            0x00c8_7850,
            state_ops::bhkserializable::bhk_serializable_save_binary(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(NI_STREAM_OBJECT, |_, _| Ret::default());
            virtual_doubles(e, 0x5000, 0x30);
            e.register_double(WRITE_FILE, |e, a| {
                assert_eq!(e.mem.u32(a[3]), 1);
                0x30u32.into_ret()
            });
            let this = object(e);
            let file = e.mem.alloc(0x10);
            e.mem.set_u32(file + 4, 8);
            e.mem.set_u32(file + 0xc, WRITE_FILE);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u32(stream + 0x250, file);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod weaponobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const BLEND_UPDATE_WORLD_DATA: u32 = 0x00c8_17d0;
    const ROTATION_EQUAL: u32 = 0x004d_9ae0;
    const ROTATION_SOURCE: u32 = 0x011a_9448;
    const TRANSLATION_DIFFERS: u32 = 0x0043_9090;
    const TRANSLATION_SOURCE: u32 = 0x011f_426c;
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn weapon_object_update_world_data() {
        Diff::new(entry!(
            0x00c8_8450,
            state_ops::weaponobject::weapon_object_update_world_data(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(TRANSLATION_DIFFERS, |_, _| Ret::default());
            e.register(ROTATION_EQUAL, |_, _| ret(1));
            e.register(BLEND_UPDATE_WORLD_DATA, nothing);
            e.map(ROTATION_SOURCE, 36);
            e.map(TRANSLATION_SOURCE, 12);
            for word in 0..9 {
                e.mem.set_u32(ROTATION_SOURCE + 4 * word, 0x100 + word);
            }
            for word in 0..3 {
                e.mem.set_u32(TRANSLATION_SOURCE + 4 * word, 0x200 + word);
            }
            let node = e.mem.alloc(0x80);
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 8, node);
            let (this, _node) = (this, node);
            args![this, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpentity {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn make_small_array(e: &mut Engine, array: u32, items: &[u32], capacity: u16) {
        let data = e.mem.alloc(0x40);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + index as u32 * 4, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u16(array + 4, items.len() as u16);
        e.mem.set_u16(array + 6, capacity);
    }
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SMALL_ARRAY_GROW: u32 = 0x00d0_6cb0;
    fn router_with_frees(e: &mut Engine) -> FreeLog {
        let frees: FreeLog = Rc::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATOR_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 8, SMALL_FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, BIG_FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_SLOT_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        for (address, slot) in [(SMALL_FREE_DOUBLE, 8), (BIG_FREE_DOUBLE, 0x10)] {
            let sink = Rc::clone(&frees);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((slot, a[1], a[2]));
                Ret::default()
            });
        }
        frees
    }
    const ALLOCATOR_SLOT_DOUBLE: u32 = 0x0900_0030;
    const BIG_FREE_DOUBLE: u32 = 0x0900_0050;
    type FreeLog = Rc<RefCell<Vec<(u32, u32, u32)>>>;
    const SMALL_FREE_DOUBLE: u32 = 0x0900_0040;
    #[test]
    fn listener_removal_nulls_the_first_match_or_the_element_before_the_data() {
        Diff::new(entry!(0x00c9_c0f0, state_ops::hkpentity::listener_removal_nulls_the_first_match_or_the_element_before_the_data(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let entity = e.mem.alloc(0x220);
                make_small_array(e, entity + 0x200, &[5, 6, 6], 4);
                e.call(0x00c9_c140, &args![entity, 6u32]);
                let data = e.mem.u32(entity + 0x200);
                assert_eq!(
                    [e.mem.u32(data), e.mem.u32(data + 4), e.mem.u32(data + 8)],
                    [5, 0, 6]
                );
                e.mem.set_u32(data - 4, 0x77);
                e.call(0x00c9_c140, &args![entity, 9u32]);
                assert_eq!(e.mem.u32(data - 4), 0);
                let block = e.mem.alloc(0x10);
                make_small_array(e, block, &[1, 2], 4);
                e.mem.set_u32(entity + 0x214, block);
                args![entity, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn listener_arrays_reuse_null_entries_and_grow_when_full() {
        Diff::new(entry!(
            0x00c9_c700,
            state_ops::hkpentity::listener_arrays_reuse_null_entries_and_grow_when_full(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _frees = router_with_frees(e);
            e.register_double(SMALL_ARRAY_GROW, |e, a| {
                let room = e.mem.alloc(0x40);
                e.mem.set_u32(a[0], room);
                e.mem.set_u16(a[0] + 6, 8);
                Ret::default()
            });
            let entity = e.mem.alloc(0x220);
            make_small_array(e, entity + 0x200, &[7, 0, 9], 3);
            e.call(0x00c9_c540, &args![entity, 0x55u32]);
            let data = e.mem.u32(entity + 0x200);
            assert_eq!(e.mem.u32(data + 4), 0x55);
            assert_eq!(e.mem.u16(entity + 0x204), 3);

            e.mem.set_u32(data + 4, 8);
            e.call(0x00c9_c540, &args![entity, 0x66u32]);
            let grown = e.mem.u32(entity + 0x200);
            assert_ne!(grown, data);
            assert_eq!(e.mem.u32(grown), 0);
            assert_eq!(e.mem.u32(grown + 12), 0x66);
            assert_eq!(e.mem.u16(entity + 0x204), 4);
            args![entity, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hknitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const FREE_BUFFER: u32 = 0x00aa_10f0;
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    const RAW_ALLOCATE: u32 = 0x00aa_1070;
    const DELETE_SLOT: u32 = 0x0900_0004;
    pub(crate) fn interlocked_doubles(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    #[test]
    fn hkp_shape_container_scalar_deleting_destructor() {
        Diff::new(entry!(0x00c9_d890, state_ops::hknitristripsshape::hkp_shape_container_scalar_deleting_destructor(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                e.register(DELETE_SLOT, nothing);
                e.register(RAW_ALLOCATE, |e, a| {
                    let block = e.mem.alloc(a[0]);
                    for offset in (0..a[0]).step_by(4) {
                        e.mem.set_u32(block + offset, 0);
                    }
                    Ret {
                        eax: block,
                        ..Ret::default()
                    }
                });
                e.register(FREE_BUFFER, nothing);
                e.register(MEMORY_DEALLOCATE, nothing);
                e.register(OPERATOR_DELETE, nothing);

                let this = e.mem.alloc(0x10);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhksphereshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const AT_EXIT: u32 = 0x00ec_658f;
    const CREATE_SPHERE: u32 = 0x00c5_6680;
    const DEFAULT_RADIUS: u32 = 0x010c_72bc;
    const DISPLAY_SCALE: u32 = 0x011b_15c8;
    const INTERN_STRING: u32 = 0x00a5_b690;
    const SET_NAME: u32 = 0x00a5_b950;
    const NODE_ATTACH_SLOT: u32 = 0x7000_00dc;
    const NODE_TABLE: u32 = 0x7001_3000;
    #[test]
    fn bhk_sphere_shape_build_display_geometry() {
        Diff::new(entry!(
            0x00ca_09e0,
            state_ops::bhksphereshape::bhk_sphere_shape_build_display_geometry(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let sphere: u32 = 0x6600;

            e.map(0x0100_0000, 0x0030_0000);

            e.register_double(CREATE_SPHERE, move |_, _| sphere.into_ret());
            e.register(INTERN_STRING, |_, _| 0x7ee0u32.into_ret());
            e.register(SET_NAME, |_, _| Ret::default());
            e.register(AT_EXIT, |_, _| Ret::default());
            e.register(NODE_ATTACH_SLOT, |_, _| Ret::default());
            let mut slots = vec![0u32; 0x38];
            slots[0xdc / 4] = NODE_ATTACH_SLOT;
            e.put_vtable(NODE_TABLE, &slots);
            let node = e.mem.alloc(0x10);
            e.mem.set_u32(node, NODE_TABLE);
            e.mem.set_f32(DISPLAY_SCALE, 0.5);
            e.mem.set_f32(DEFAULT_RADIUS, 3.0);
            let this = e.mem.alloc(0x14);
            let havok = e.mem.alloc(0x20);
            e.mem.set_f32(havok + 0x10, 2.0);
            e.mem.set_u32(this + 8, havok);
            args![this, node, 0xdead_beefu32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_without_nodes_the_attempt_flag_is_raised_and_given_up_after_five {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const ARRAY_APPEND: u32 = 0x00b5_c360;
    const BUDGET_SECONDS: u32 = 0x0126_82b4;
    const COLLECT_EXTRAS: u32 = 0x00ca_1080;
    const COLLECT_NODES: u32 = 0x00ca_0f00;
    const COPY_SYSTEMS: u32 = 0x00ca_0e60;
    const CREATE_RAGDOLL_INSTANCE: u32 = 0x00ce_a810;
    const CREATE_SKELETON: u32 = 0x00ca_21c0;
    const DESTROY_SYSTEM: u32 = 0x00ca_2020;
    const DETECTOR_CONSTRUCT: u32 = 0x00d1_fa50;
    const DETECTOR_RESET: u32 = 0x00d1_fa20;
    const EXTRAS_VTABLE: u32 = 0x0104_e190;
    const FLOAT_TO_INT64: u32 = 0x00ec_62f6;
    const GATHER_BODIES: u32 = 0x00ca_1f00;
    const GET_TIMER: u32 = 0x00aa_4d80;
    const KEPT_VTABLE: u32 = 0x010c_7310;
    const LOWER_START: u32 = 0x0104_da48;
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    const MILLISECONDS: u32 = 0x0101_7b70;
    const NODES_VTABLE: u32 = 0x0107_1aec;
    const NO_OP: u32 = 0x00a2_9680;
    const PHANTOM_CONSTRUCT: u32 = 0x0056_e550;
    const REORDER_FOR_RAGDOLL: u32 = 0x00ce_a030;
    const TICK_SCALE: u32 = 0x011a_c39c;
    const UPPER_START: u32 = 0x0104_e148;
    const ALLOCATE_SLOT: u32 = 0x0900_0004;
    const ALLOCATOR_OBJECT: u32 = 0x0900_3100;
    const ALLOCATOR_VTABLE: u32 = 0x0900_3200;
    const DETECTOR_RECORD: u32 = RECORD + 0x80;
    const EXTRAS_FREE: u32 = 0x0900_0c08;
    const FREE_SLOT: u32 = 0x0900_0010;
    const INSTANCE_RESULT: u32 = RECORD + 8;
    const KEPT_ALLOCATE: u32 = 0x0900_0b04;
    const KEPT_FREE: u32 = 0x0900_0b08;
    const MARK_SLOT: u32 = 0x0900_00c4;
    const NODES_FREE: u32 = 0x0900_0a08;
    const PHANTOM_RECORD: u32 = RECORD + 0x40;
    const PHANTOM_SLOT: u32 = 0x0900_009c;
    const PHANTOM_VTABLE: u32 = 0x0900_5000;
    const RECORD: u32 = 0x0900_1000;
    const REORDER_RESULT: u32 = RECORD;
    const ROOT_COUNT: u32 = RECORD + 0x10;
    const ROUTER_CURSOR: u32 = 0x0800_0000;
    const ROUTER_OBJECT: u32 = 0x0900_3000;
    const SHAPE_SLOT: u32 = 0x0900_003c;
    const SKELETON_RESULT: u32 = RECORD + 4;
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn roots(e: &mut Engine, nodes: &[u32]) {
        e.mem.set_u32(ROOT_COUNT, nodes.len() as u32);
        for (index, root) in nodes.iter().enumerate() {
            e.mem.set_u32(ROOT_COUNT + 4 + 4 * index as u32, *root);
        }
    }
    fn util(e: &mut Engine, systems: &[u32]) -> u32 {
        let this = e.mem.alloc(0x40);
        let data = e.mem.alloc(4 * systems.len().max(1) as u32);
        for (index, system) in systems.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *system);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, systems.len() as u32);
        this
    }
    fn word(e: &Engine, address: u32) -> Ret {
        ret(e.mem.u32(address))
    }

    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn without_nodes_the_attempt_flag_is_raised_and_given_up_after_five() {
        Diff::new(entry!(0x00ca_2ad0, state_ops::support_21_without_nodes_the_attempt_flag_is_raised_and_given_up_after_five::without_nodes_the_attempt_flag_is_raised_and_given_up_after_five(u32, u32, u32) -> bool))

            .goes_by_address(&[0x00ca_0e60]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                for (address, len) in [
                    (RECORD, 0x100),
                    (ROUTER_OBJECT, 0x40),
                    (ALLOCATOR_OBJECT, 0x20),
                    (ALLOCATOR_VTABLE, 0x40),
                    (PHANTOM_VTABLE, 0x100),
                    (BUDGET_SECONDS, 4),
                    (MILLISECONDS, 8),
                    (TICK_SCALE, 4),
                    (LOWER_START, 4),
                    (UPPER_START, 4),
                ] {
                    e.map(address, len);
                }
                e.mem.set_u32(ROUTER_OBJECT, ROUTER_CURSOR);
                e.mem.set_u32(ROUTER_OBJECT + 0x10, ALLOCATOR_OBJECT);
                e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 4, ALLOCATE_SLOT);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_SLOT);
                e.mem.set_u32(PHANTOM_VTABLE + 0x9c, PHANTOM_SLOT);
                e.mem.set_f32(BUDGET_SECONDS, 0.5);
                e.mem.set_f64(MILLISECONDS, 1000.0);
                e.mem.set_f32(TICK_SCALE, 2.0);
                e.mem.set_f32(LOWER_START, 1.0e30);
                e.mem.set_f32(UPPER_START, -1.0e30);
                e.put_vtable(NODES_VTABLE, &[0, 0, NODES_FREE]);
                e.put_vtable(KEPT_VTABLE, &[0, KEPT_ALLOCATE, KEPT_FREE]);
                e.put_vtable(EXTRAS_VTABLE, &[0, 0, EXTRAS_FREE]);
                e.register(MEMORY_ROUTER, |_, _| ret(ROUTER_OBJECT));
                e.register(ALLOCATE_SLOT, |e, a| {
                    let block = e.mem.alloc(a[1]);
                    ret(block)
                });
                e.register(KEPT_ALLOCATE, |e, a| {
                    let block = e.mem.alloc(4 * a[1]);
                    ret(block)
                });
                for slot in [
                    FREE_SLOT,
                    PHANTOM_SLOT,
                    MARK_SLOT,
                    NODES_FREE,
                    KEPT_FREE,
                    EXTRAS_FREE,
                ] {
                    e.register(slot, nothing);
                }
                e.register(SHAPE_SLOT, |e, a| {
                    for lane in 0..8 {
                        let value = e.mem.u32(a[1] + 4 * lane);
                        e.mem.set_u32(a[2] + 4 * lane, value);
                    }
                    Ret::default()
                });
                e.register(COLLECT_NODES, |e, a| {
                    let count = e.mem.u32(ROOT_COUNT);
                    if count == 0 {
                        return Ret::default();
                    }
                    let data = e.mem.alloc(4 * count.max(1));
                    for index in 0..count {
                        let root = e.mem.u32(ROOT_COUNT + 4 + 4 * index);
                        e.mem.set_u32(data + 4 * index, root);
                    }
                    e.mem.set_u32(a[2] + 4, data);
                    e.mem.set_u32(a[2] + 8, count);
                    e.mem.set_u32(a[2] + 0xc, count);
                    Ret::default()
                });
                e.register(GATHER_BODIES, |e, a| {
                    let data = e.mem.u32(a[1] + 0x30);
                    let count = e.mem.u32(a[1] + 0x34);
                    let parents = e.mem.u32(a[1] + 0x38);
                    e.mem.set_u32(a[2], data);
                    e.mem.set_u32(a[2] + 4, count);
                    e.mem.set_u32(a[3] + 4, parents);
                    Ret::default()
                });
                e.register(COLLECT_EXTRAS, nothing);
                e.register(REORDER_FOR_RAGDOLL, |e, _| word(e, REORDER_RESULT));
                e.register(CREATE_SKELETON, |e, _| word(e, SKELETON_RESULT));
                e.register(CREATE_RAGDOLL_INSTANCE, |e, _| word(e, INSTANCE_RESULT));
                e.register(PHANTOM_CONSTRUCT, |e, a| {
                    let filter = e.mem.u32(a[1]);
                    e.mem.set_u32(PHANTOM_RECORD, filter);
                    for lane in 0..8 {
                        let value = e.mem.u32(a[1] + 0x20 + 4 * lane);
                        e.mem.set_u32(PHANTOM_RECORD + 4 + 4 * lane, value);
                    }
                    e.mem.set_u32(a[0], PHANTOM_VTABLE);
                    ret(a[0])
                });
                e.register(DETECTOR_CONSTRUCT, |e, a| {
                    for index in 0..3 {
                        let value = e.mem.u32(a[1] + 4 * index);
                        e.mem.set_u32(DETECTOR_RECORD + 4 * index, value);
                    }
                    ret(a[0])
                });
                e.register(DETECTOR_RESET, nothing);
                e.register(ARRAY_APPEND, |e, a| {
                    if e.mem.u32(a[0] + 4) == 0 {
                        let data = e.mem.alloc(64);
                        e.mem.set_u32(a[0] + 4, data);
                        e.mem.set_u32(a[0] + 0xc, 16);
                    }
                    let size = e.mem.u32(a[0] + 8);
                    e.mem.set_u32(a[0] + 8, size + 1);
                    ret(size)
                });
                e.register(COPY_SYSTEMS, |e, a| {
                    let data = e.mem.u32(a[0] + 4);
                    let size = e.mem.u32(a[0] + 8);
                    e.mem.set_u32(a[1] + 4, data);
                    e.mem.set_u32(a[1] + 8, size);
                    Ret::default()
                });
                e.register(DESTROY_SYSTEM, nothing);
                e.register(MEMORY_DEALLOCATE, nothing);
                e.register(NO_OP, nothing);
                e.register(GET_TIMER, |_, _| Ret {
                    eax: 100,
                    edx: 1,
                    ..Ret::default()
                });
                e.register(FLOAT_TO_INT64, |_, _| Ret {
                    eax: 0x55,
                    edx: 0x66,
                    ..Ret::default()
                });
                e.register(HEAP_ALLOCATE, |e, a| {
                    let block = e.mem.alloc(a[0]);
                    ret(block)
                });
                e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
                    let block = e.mem.alloc(a[1]);
                    ret(block)
                });

                roots(e, &[]);
                let this = util(e, &[]);
                args![this, 0x77u32, 3u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpackednitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const DATA_BASE_CONSTRUCT: u32 = 0x00a5_d3a0;
    const DATA_BASE_DESTRUCT: u32 = 0x00a5_d3d0;
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    const DELETE_SLOT: u32 = 0x0900_0004;
    pub(crate) fn interlocked_doubles(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const EMPTY_MAX_FILL: u32 = 0x0104_e148;
    const EMPTY_MIN_FILL: u32 = 0x0104_da48;
    const EMPTY_W_FILL: u32 = 0x0101_1d78;
    const SCALE: u32 = 0x90;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    fn box_constants(e: &mut Engine) {
        for (address, value) in [
            (EMPTY_MIN_FILL, 100.0f32),
            (EMPTY_MAX_FILL, -100.0),
            (EMPTY_W_FILL, 0.0),
        ] {
            e.map(address, 4);
            e.mem.set_f32(address, value);
        }
    }
    fn word(value: u32) -> Vec<u8> {
        value.to_le_bytes().to_vec()
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const SHAPE_COLLECTION_CONSTRUCT: u32 = 0x00d2_1410;
    pub(crate) fn ni_object(e: &mut Engine, ref_count: u32, delete_slot: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 4, ref_count);
        e.mem.set_u32(vtable + 4, delete_slot);
        object
    }
    const READER_FUNCTION: u32 = 8;
    const READER_OBJECT: u32 = 0x24c;
    const WRITER_FUNCTION: u32 = 0xc;
    const WRITER_OBJECT: u32 = 0x250;
    fn capture(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u8>>>> {
        let written = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&written);
        e.register_double(TRANSFER_DOUBLE, move |e, a| {
            let bytes = (0..a[2]).map(|i| e.mem.u8(a[1] + i)).collect();
            sink.borrow_mut().push(bytes);
            Ret {
                eax: a[2],
                ..Ret::default()
            }
        });
        written
    }
    fn data_object(e: &mut Engine, compressed: bool) -> u32 {
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 8, 2);
        e.mem.set_u32(this + 0xc, 3);
        e.mem.set_u16(this + 0x10, 2);
        let triangles = e.mem.alloc(16);
        let vertices = e.mem.alloc(36);
        let parts = e.mem.alloc(24);
        e.mem.set_u32(this + 0x14, triangles);
        e.mem.set_u32(this + 0x18, vertices);
        e.mem.set_u32(this + 0x24, parts);
        e.mem.set_u8(triangles, 0x11);
        e.mem.set_u8(vertices, 0x22);
        e.mem.set_u8(parts, 0x33);
        if compressed {
            let packed = e.mem.alloc(18);
            e.mem.set_u8(packed, 0x44);
            e.mem.set_u32(this + 0x20, packed);
        }
        this
    }
    fn stream(e: &mut Engine, version: u32) -> (u32, u32) {
        let stream = e.mem.alloc(0x300);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object + READER_FUNCTION, TRANSFER_DOUBLE);
        e.mem.set_u32(object + WRITER_FUNCTION, TRANSFER_DOUBLE);
        e.mem.set_u32(stream + 4, version);
        e.mem.set_u32(stream + READER_OBJECT, object);
        e.mem.set_u32(stream + WRITER_OBJECT, object);
        (stream, object)
    }
    const TRANSFER_DOUBLE: u32 = 0x0900_0c00;
    fn feed(e: &mut Engine, chunks: Vec<Vec<u8>>) {
        let queue = Rc::new(RefCell::new(VecDeque::from(chunks)));
        e.register_double(TRANSFER_DOUBLE, move |e, a| {
            let chunk = queue.borrow_mut().pop_front().unwrap_or_default();
            for (i, byte) in chunk.iter().enumerate().take(a[2] as usize) {
                e.mem.set_u8(a[1] + i as u32, *byte);
            }
            Ret {
                eax: a[2],
                ..Ret::default()
            }
        });
    }
    fn old_record(first: u32, second: u32) -> Vec<u8> {
        let mut bytes = word(first);
        bytes.extend(word(second));
        bytes.extend([0xee; 12]);
        bytes
    }
    #[test]
    fn the_factory_builds_a_cleared_data_object() {
        Diff::new(entry!(0x00ca_34c0, state_ops::hkpackednitristripsshape::the_factory_builds_a_cleared_data_object() -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                e.register(DELETE_SLOT, nothing);
                e.register(MEMORY_DEALLOCATE, nothing);
                e.register(DATA_BASE_CONSTRUCT, nothing);
                e.register(DATA_BASE_DESTRUCT, nothing);
                e.register(HEAP_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[0]),
                    ..Ret::default()
                });
                e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1].max(1)),
                    ..Ret::default()
                });

                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_transform_setter_copies_the_transform_and_grows_the_box_over_the_vertices() {
        Diff::new(entry!(0x00ca_36a0, state_ops::hkpackednitristripsshape::the_transform_setter_copies_the_transform_and_grows_the_box_over_the_vertices(u32, u32)))

            .goes_by_address(&[0x00c7_f640]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                e.register(DELETE_SLOT, nothing);
                e.register(MEMORY_DEALLOCATE, nothing);
                e.register(DATA_BASE_CONSTRUCT, nothing);
                e.register(DATA_BASE_DESTRUCT, nothing);
                e.register(HEAP_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[0]),
                    ..Ret::default()
                });
                e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1].max(1)),
                    ..Ret::default()
                });

                box_constants(e);
                e.register(SET_TRANSFORMED_POS, |e, a| {
                    let x = e.mem.f32(a[2]) + 1.0;
                    e.mem.set_f32(a[0], x);
                    for lane in 1..4 {
                        let value = e.mem.f32(a[2] + 4 * lane);
                        e.mem.set_f32(a[0] + 4 * lane, value);
                    }
                    Ret::default()
                });
                let this = e.mem.alloc(0xb0);
                let data = e.mem.alloc(0x30);
                let vertices = e.mem.alloc(36);
                e.mem.set_u32(this + 0x84, data);
                e.mem.set_u32(data + 0xc, 3);
                e.mem.set_u32(data + 0x18, vertices);
                let points = [[0.0f32, 1.0, 2.0], [-3.0, 4.0, 0.5], [2.0, -1.0, 8.0]];
                for (i, point) in points.iter().enumerate() {
                    for (lane, value) in point.iter().enumerate() {
                        e.mem
                            .set_f32(vertices + 12 * i as u32 + 4 * lane as u32, *value);
                    }
                }
                store_vec(e, this + SCALE, [2.0, 1.0, 1.0, 5.0]);
                let transform = e.mem.alloc(0x40);
                for word in 0..16 {
                    e.mem.set_f32(transform + 4 * word, word as f32);
                }
                args![this, transform].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_packed_ni_tri_strips_shape_hk_packed_ni_tri_strips_shape() {
        Diff::new(entry!(0x00ca_39f0, state_ops::hkpackednitristripsshape::hk_packed_ni_tri_strips_shape_hk_packed_ni_tri_strips_shape(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                e.register(DELETE_SLOT, nothing);
                e.register(MEMORY_DEALLOCATE, nothing);
                e.register(DATA_BASE_CONSTRUCT, nothing);
                e.register(DATA_BASE_DESTRUCT, nothing);
                e.register(HEAP_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[0]),
                    ..Ret::default()
                });
                e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1].max(1)),
                    ..Ret::default()
                });

                box_constants(e);
                e.register(SHAPE_COLLECTION_CONSTRUCT, nothing);
                let data = ni_object(e, 1, DELETE_SLOT);
                let info = e.mem.alloc(0x30);
                e.mem.set_u32(info + 4, data);
                e.mem.set_u32(info + 8, 0x7f80_0001);
                for lane in 0..4 {
                    e.mem.set_f32(info + 0x10 + 4 * lane, 1.0 + lane as f32);
                }
                let this = e.mem.alloc(0xb0);
                e.mem.set_u32(this + 0x84, 0x1234);
                args![this, info].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_thunk_moves_this_back_to_the_shape() {
        Diff::new(entry!(0x00ca_3b00, state_ops::hkpackednitristripsshape::the_thunk_moves_this_back_to_the_shape(u32, u32) -> u32))

            .goes_by_address(&[0x00ca_40f0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                e.register(DELETE_SLOT, nothing);
                e.register(MEMORY_DEALLOCATE, nothing);
                e.register(DATA_BASE_CONSTRUCT, nothing);
                e.register(DATA_BASE_DESTRUCT, nothing);
                e.register(HEAP_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[0]),
                    ..Ret::default()
                });
                e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1].max(1)),
                    ..Ret::default()
                });

                e.register(0x00ca_40f0, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
                args![0x5010u32, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_packed_ni_tri_strips_shape_copy_cinfo() {
        Diff::new(entry!(
            0x00ca_3b20,
            state_ops::hkpackednitristripsshape::hk_packed_ni_tri_strips_shape_copy_cinfo(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            e.register(DELETE_SLOT, nothing);
            e.register(MEMORY_DEALLOCATE, nothing);
            e.register(DATA_BASE_CONSTRUCT, nothing);
            e.register(DATA_BASE_DESTRUCT, nothing);
            e.register(HEAP_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
            e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1].max(1)),
                ..Ret::default()
            });

            let shape_data = ni_object(e, 3, DELETE_SLOT);
            let info_data = ni_object(e, 1, DELETE_SLOT);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x84, shape_data);
            e.mem.set_f32(this + 0xa0, 0.25);
            for lane in 0..4 {
                e.mem.set_f32(this + 0x90 + 4 * lane, 5.0 + lane as f32);
            }
            let info = e.mem.alloc(0x30);
            e.mem.set_u32(info + 4, info_data);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_packed_ni_tri_strips_data_save_binary() {
        Diff::new(entry!(
            0x00ca_3dc0,
            state_ops::hkpackednitristripsshape::hk_packed_ni_tri_strips_data_save_binary(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            e.register(DELETE_SLOT, nothing);
            e.register(MEMORY_DEALLOCATE, nothing);
            e.register(DATA_BASE_CONSTRUCT, nothing);
            e.register(DATA_BASE_DESTRUCT, nothing);
            e.register(HEAP_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
            e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1].max(1)),
                ..Ret::default()
            });

            let _written = capture(e);
            let (stream, _object) = stream(e, 0x22);
            let this = data_object(e, false);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_packed_ni_tri_strips_data_load_binary() {
        Diff::new(entry!(
            0x00ca_3f10,
            state_ops::hkpackednitristripsshape::hk_packed_ni_tri_strips_data_load_binary(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            e.register(DELETE_SLOT, nothing);
            e.register(MEMORY_DEALLOCATE, nothing);
            e.register(DATA_BASE_CONSTRUCT, nothing);
            e.register(DATA_BASE_DESTRUCT, nothing);
            e.register(HEAP_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
            e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1].max(1)),
                ..Ret::default()
            });

            feed(
                e,
                vec![
                    word(2),
                    old_record(0xa1, 0xa2),
                    old_record(0xb1, 0xb2),
                    word(3),
                    vec![0x55; 36],
                    vec![2, 0],
                    vec![0x66; 24],
                ],
            );
            let (stream, _object) = stream(e, 0x20);
            let this = e.mem.alloc(0x30);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_folds_the_transformed_points_and_grows_the_box {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const BOX_FOURTH_LANE: u32 = 0x0101_1d78;
    const BOX_START_HIGH: u32 = 0x0104_e148;
    const BOX_START_LOW: u32 = 0x0104_da48;
    const FLOAT_MAX_DOUBLE: u32 = 0x0104_e138;
    const NEARLY_EQUAL: u32 = 0x00cb_2160;
    const TRANSFORM_POINT: u32 = 0x00c7_f640;
    const VERTEX_SCALE: u32 = 0x0126_82c8;
    fn read_lanes(e: &Engine, address: u32) -> [f32; 4] {
        [0, 1, 2, 3].map(|lane| e.mem.f32(address + 4 * lane))
    }
    fn write_lanes(e: &mut Engine, address: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *value);
        }
    }
    #[test]
    fn folds_the_transformed_points_and_grows_the_box() {
        Diff::new(entry!(0x00ca_4280, state_ops::support_21_folds_the_transformed_points_and_grows_the_box::folds_the_transformed_points_and_grows_the_box(Ptr, u32, f32, Ptr)))

            .goes_by_address(&[0x00cb_2160,0x00c7_f640]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let equal: u8 = 0;

                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.mem.set_f32(BOX_START_LOW, 3.0e38);
                e.mem.set_f32(BOX_START_HIGH, -3.0e38);
                e.mem.set_f32(BOX_FOURTH_LANE, 0.0);
                e.mem.set_f32(VERTEX_SCALE, 2.0);
                e.mem.set_f64(FLOAT_MAX_DOUBLE, f64::from(f32::MAX));
                e.register_double(NEARLY_EQUAL, move |e, a| {
                    e.mem.set_u8(a[1], equal);
                    Ret {
                        eax: a[1],
                        ..Ret::default()
                    }
                });
                e.register_double(TRANSFORM_POINT, |e, a| {
                    let v = read_lanes(e, a[2]);
                    write_lanes(e, a[0], v.map(|lane| lane + 10.0));
                    Ret::default()
                });
                let this = e.mem.alloc(0x100);
                e.mem.set_f32(this + 0x60, 1.0);
                write_lanes(e, this + 0x60, [1.0, 2.0, 3.0, 4.0]);
                write_lanes(e, this + 0x70, [5.0, 6.0, 7.0, 8.0]);
                write_lanes(e, this + 0x80, [1.0, 1.0, 1.0, 1.0]);
                e.mem.set_f32(this + 0x90, 0.5);
                let points = e.mem.alloc(0x40);
                for (i, v) in [1.0f32, 2.0, 3.0, -1.0, 0.0, 5.0].into_iter().enumerate() {
                    e.mem.set_f32(points + 4 * i as u32, v);
                }
                let record = e.mem.alloc(0x40);
                e.mem.set_u32(record + 0x20, points);
                e.mem.set_u16(record + 8, 2);
                let list = e.mem.alloc(0x10);
                e.mem.set_u32(list, record);
                e.mem.set_u32(this + 0x98, list);
                e.mem.set_u32(this + 0xa0, 1);
                let bounds = e.mem.alloc(0x20);

                args![this, 0x1000u32, 0.25f32, bounds].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_21_copies_the_float_and_clears_the_array_even_without_entries {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const ARRAY_REMOVE_ALL: u32 = 0x00ca_4b20;
    const ARRAY_SET_AT: u32 = 0x00ca_49a0;
    const ARRAY_SET_SIZE: u32 = 0x00ca_47f0;
    const COPY_VECTOR_IN: u32 = 0x004b_4db0;
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    #[test]
    fn copies_the_float_and_clears_the_array_even_without_entries() {
        Diff::new(entry!(0x00ca_4d20, state_ops::support_21_copies_the_float_and_clears_the_array_even_without_entries::copies_the_float_and_clears_the_array_even_without_entries(u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let count: i32 = 0;
                let capacity: u32 = 4;
                let step: u32 = 2;

                e.register(ARRAY_REMOVE_ALL, nothing);
                e.register(COPY_VECTOR_IN, nothing);
                e.register(ARRAY_SET_SIZE, |e, a| {
                    e.mem.set_u32(a[0] + 8, a[1]);
                    Ret::default()
                });
                e.register(ARRAY_SET_AT, |e, a| {
                    e.mem.set_u32(a[0] + 0xc, a[1] + 1);
                    Ret::default()
                });
                let this = e.mem.alloc(0xb0);
                e.mem.set_u32(this + 0x98, 0x5000);
                e.mem.set_i32(this + 0xa0, count);
                let out = e.mem.alloc(0x40);
                e.mem.set_u32(out + 8 + 8, capacity);
                e.mem.set_u32(out + 8 + 0x14, step);

                e.mem.set_u32(this + 0x90, 0x7f80_0001);
                args![this, out].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkpackednitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use engine_typed::havok::state_ops::layouts::BhkPackedNiTriStripsShape;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DISPLAY_SCALE: u32 = 0x011b_1864;
    const HAVOK_CONSTRUCT: u32 = 0x00ca_39f0;
    const HAVOK_RELEASE: u32 = 0x00c9_05b0;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const OBJECT_COUNT: u32 = 0x0126_82d8;
    const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;
    const SHAPE_COUNT: u32 = 0x0126_86d0;
    const UNIT_SCALE: u32 = 0x0101_2068;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn shape_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkPackedNiTriStripsShape> {
        Ptr::new(object_with_slots(e, 0x14, slots))
    }
    #[test]
    fn bhk_packed_ni_tri_strips_shape_init() {
        Diff::new(entry!(
            0x00ca_5870,
            state_ops::bhkpackednitristripsshape::bhk_packed_ni_tri_strips_shape_init(
                Ptr<BhkPackedNiTriStripsShape>,
                u32,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00ca_39f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(UNIT_SCALE, 4);
            e.map(DISPLAY_SCALE, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_f32(UNIT_SCALE, 1.0);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x33);
            let block = e.mem.alloc(0xb0);
            e.register_double(0x7000_0004, move |_, a| {
                assert_eq!(a[1..], [0xb0]);
                ret(block)
            });
            let allocator = object_with_slots(e, 0x10, &[(4, 0x7000_0004)]);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register(HAVOK_CONSTRUCT, |_, _| ret(0x7777));
            e.register(0x7000_008c, |_, _| ret(0));
            e.register(HAVOK_RELEASE, |_, _| ret(0));
            let seen = Rc::new(RefCell::new(0));
            let during = seen.clone();
            e.register_double(0x7000_00bc, move |e, _| {
                *during.borrow_mut() = e.mem.u32(word);
                ret(0)
            });
            let this = shape_with_slots(e, &[(0x8c, 0x7000_008c), (0xbc, 0x7000_00bc)]);
            args![this, 0x4242u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkextendedmeshshape {
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const BASE_LOAD_BINARY: u32 = 0x00c8_4d00;
    const COUNT_BASE_A: u32 = 0x0126_80f8;
    const COUNT_BASE_B: u32 = 0x0126_86d0;
    const COUNT_SHAPE: u32 = 0x0126_8678;
    const STREAM_AFTER_LOAD: u32 = 0x00a6_45b0;
    const SLOT_A: u32 = 0x0900_1000;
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
    pub(crate) fn interlocked_doubles(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }
    fn noop(e: &mut Engine, addrs: &[u32]) {
        for &addr in addrs {
            e.register(addr, |_, _| Ret::default());
        }
    }
    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        for &(slot, function) in slots {
            e.mem.set_u32(vtable + slot, function);
        }
        object
    }
    fn test_stream(e: &mut Engine, input: Vec<Vec<u8>>) -> TestStream {
        let stream = e.mem.alloc(0x260);
        let reader = e.mem.alloc(0x20);
        let writer = e.mem.alloc(0x20);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(stream, vtable);
        e.mem.set_u32(stream + 0x24c, reader);
        e.mem.set_u32(stream + 0x250, writer);
        e.mem.set_u32(reader + 8, FAKE_READER);
        e.mem.set_u32(writer + 0xc, FAKE_WRITER);
        let input: Chunks = Rc::new(RefCell::new(input));
        let written = Chunks::default();
        let transfers = Transfers::default();
        let (reader_log, reader_input) = (transfers.clone(), input);
        e.register_double(FAKE_READER, move |e, a| {
            let cell = if a[3] != 0 { e.mem.u32(a[3]) } else { 0 };
            reader_log.borrow_mut().push((a[1], a[2], cell));
            let chunk = reader_input.borrow_mut().remove(0);
            e.mem.write(a[1], &chunk[..chunk.len().min(a[2] as usize)]);
            Ret {
                eax: a[2],
                ..Ret::default()
            }
        });
        let (writer_log, writer_out) = (transfers.clone(), written.clone());
        e.register_double(FAKE_WRITER, move |e, a| {
            let cell = if a[3] != 0 { e.mem.u32(a[3]) } else { 0 };
            writer_log.borrow_mut().push((a[1], a[2], cell));
            let bytes = e.mem.bytes(a[1], a[2]);
            writer_out.borrow_mut().push(bytes);
            Ret {
                eax: a[2],
                ..Ret::default()
            }
        });
        TestStream { stream }
    }
    pub(crate) fn viewer_doubles(e: &mut Engine) {
        e.register(NI_GET_VIEWER_STRING, |_, a| Ret {
            eax: 0x7000 + a[0],
            ..Ret::default()
        });
        e.register(STRINGS_GROW, |_, _| Ret::default());
        e.register(STRINGS_SET_AT, |e, a| {
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(a[0] + 0x20 + 4 * a[1], text);
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size + 1);
            Ret::default()
        });
    }
    fn words(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }
    type Chunks = Rc<RefCell<Vec<Vec<u8>>>>;
    const FAKE_READER: u32 = 0x0900_0e08;
    const FAKE_WRITER: u32 = 0x0900_0e0c;
    const ROUTER_CELL: u32 = 0x0900_0f00;
    struct TestStream {
        stream: u32,
    }
    type Transfers = Rc<RefCell<Vec<(u32, u32, u32)>>>;
    pub(crate) const CLONE_LOCK: u32 = 0x00c8_76f0;
    pub(crate) const CLONE_UNLOCK: u32 = 0x00c8_7700;
    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    pub(crate) const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const BASE_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
    fn log_slots(e: &mut Engine, fakes: &[u32]) -> SlotLog {
        let log = SlotLog::default();
        for &fake in fakes {
            let log = log.clone();
            e.register_double(fake, move |_, a| {
                log.borrow_mut().push((fake, a.to_vec()));
                Ret::default()
            });
        }
        log
    }
    type SlotLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const BASE_IS_EQUAL: u32 = 0x00c8_4dc0;
    const SUB_MATERIAL_LOOKUP: u32 = 0x00d5_5530;
    pub(crate) fn ni_object(e: &mut Engine, ref_count: u32, delete_slot: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 4, ref_count);
        e.mem.set_u32(vtable + 4, delete_slot);
        object
    }
    const BASE_COPY_CINFO: u32 = 0x00c8_4e20;
    const DELETE_SLOT: u32 = 0x0900_1100;
    const BASE_CONSTRUCT: u32 = 0x00c8_7c30;
    fn scope_word(e: &mut Engine) -> u32 {
        e.tls() + SCOPE_WORD
    }
    pub(crate) const SCOPE_WORD: u32 = 0x2b4;
    const BASE_COPY_MEMBERS: u32 = 0x00c8_4df0;
    const CINFO_VECTOR_CONSTANT: u32 = 0x0101_2068;
    const COPY_CINFO: u32 = 0x00cc_bce0;
    const HK_SHAPE_CONSTRUCT: u32 = 0x00d5_69c0;
    const HK_SHAPE_FLOAT: u32 = 0x011b_153c;
    const HK_SHAPE_SET_VECTOR: u32 = 0x00d5_54c0;
    const SLOT_B: u32 = 0x0900_1004;
    fn init_cinfo(e: &mut Engine, parts: &[[u32; 5]]) -> (u32, u32) {
        let cinfo = e.mem.alloc(0x40);
        let data = ni_object(e, 1, 0);
        let array = e.mem.alloc(0x14 * parts.len() as u32 + 0x14);
        for (index, part) in parts.iter().enumerate() {
            for (word, value) in part.iter().enumerate() {
                e.mem
                    .set_u32(array + 0x14 * index as u32 + 4 * word as u32, *value);
            }
        }
        e.mem.set_u32(data + 8, parts.len() as u32);
        e.mem.set_u32(data + 0xc, array);
        e.mem.set_u32(cinfo + 4, data);
        e.mem.set_u32(cinfo + 8, 0x4000_0000);
        for lane in 0..4 {
            e.mem.set_u32(cinfo + 0x10 + 4 * lane, 0x10 + lane);
        }
        (cinfo, data)
    }
    fn init_doubles(e: &mut Engine, records: &Chunks, log: &SlotLog) {
        e.map(HK_SHAPE_FLOAT, 4);
        e.mem.set_u32(HK_SHAPE_FLOAT, 0x3f00_0000);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(vtable + 0x34, SLOT_C);
        e.register_double(HK_SHAPE_CONSTRUCT, move |e, a| {
            e.mem.set_u32(a[0], vtable);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        noop(e, &[HK_SHAPE_SET_VECTOR, REMOVE_REFERENCE]);
        let (records, log) = (records.clone(), log.clone());
        e.register_double(SLOT_C, move |e, a| {
            records.borrow_mut().push(e.mem.bytes(a[1], 0x54));
            log.borrow_mut().push((SLOT_C, a.to_vec()));
            Ret::default()
        });
    }
    const SLOT_C: u32 = 0x0900_1008;
    pub(crate) const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SUBPART_LOAD: u32 = 0x00cc_c440;
    const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
    const SUBPART_SAVE: u32 = 0x00cc_c620;
    const BASE_SAVE_BINARY: u32 = 0x00c8_4d50;
    const BASE_GET_VIEWER_STRINGS: u32 = 0x00cd_2fd0;
    const SHAPE_RTTI: u32 = 0x0126_867c;
    pub(crate) fn strings_header(e: &mut Engine, size: u16, capacity: u16, step: u16) -> u32 {
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, step);
        strings
    }
    #[test]
    fn bhk_extended_mesh_shape_load_binary() {
        Diff::new(entry!(
            0x00ca_5940,
            state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_load_binary(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            allocator_doubles(e);
            viewer_doubles(e);
            for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                e.map(counter, 4);
            }

            noop(e, &[BASE_LOAD_BINARY, STREAM_AFTER_LOAD]);
            let cinfo = e.mem.alloc(0x40);
            e.register_double(SLOT_A, move |e, a| {
                e.mem.set_u8(a[1], 0);
                Ret {
                    eax: cinfo,
                    ..Ret::default()
                }
            });
            let this = object_with_slots(e, &[(0xb4, SLOT_A)]);
            let s = test_stream(e, vec![words(&[0x1122_3344]), words(&[1, 2, 3, 4])]);
            args![this, s.stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_extended_mesh_shape_register_streamables() {
        Diff::new(entry!(0x00cc_ba30, state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_register_streamables(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                allocator_doubles(e);
                viewer_doubles(e);
                for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                    e.map(counter, 4);
                }

                let _log = log_slots(e, &[SLOT_A]);
                e.register(BASE_REGISTER_STREAMABLES, |_, _| Ret {
                    eax: 0x77,
                    ..Ret::default()
                });
                let data = object_with_slots(e, &[(0x54, SLOT_A)]);
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x14, data);
                args![this, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_extended_mesh_shape_is_equal() {
        Diff::new(entry!(0x00cc_ba50, state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_is_equal(Ptr, Ptr) -> bool))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                allocator_doubles(e);
                viewer_doubles(e);
                for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                    e.map(counter, 4);
                }

                let this = e.mem.alloc(0x20);
                let other = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x14, 0x1234);
                e.mem.set_u32(other + 0x14, 0x1234);
                e.register(BASE_IS_EQUAL, |_, _| Ret {
                    eax: 0xffff_ff00,
                    ..Ret::default()
                });
                args![this, other].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_extended_mesh_shape_q_sub_material() {
        Diff::new(entry!(0x00cc_ba70, state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_q_sub_material(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                allocator_doubles(e);
                viewer_doubles(e);
                for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                    e.map(counter, 4);
                }

                e.register(SUB_MATERIAL_LOOKUP, |e, a| {
                    let record = e.mem.alloc(8);
                    e.mem.set_u32(record + 4, 0x55 + a[1]);
                    Ret {
                        eax: record,
                        ..Ret::default()
                    }
                });
                let shape = e.mem.alloc(0x10);
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, shape);
                args![this, 0xffff_ffffu32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn pointer_wrapper_holds_a_counted_reference() {
        Diff::new(entry!(0x00cc_baa0, state_ops::bhkextendedmeshshape::pointer_wrapper_holds_a_counted_reference(Ptr, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                allocator_doubles(e);
                viewer_doubles(e);
                for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                    e.map(counter, 4);
                }

                let object = ni_object(e, 1, 0);
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this, 0x99);
                e.mem.set_u32(this + 4, 0x99);
                args![this, object].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_extended_mesh_shape_copy_cinfo() {
        Diff::new(entry!(
            0x00cc_bce0,
            state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_copy_cinfo(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_4e20])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            allocator_doubles(e);
            viewer_doubles(e);
            for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                e.map(counter, 4);
            }

            noop(e, &[BASE_COPY_CINFO]);
            let _deletes = log_slots(e, &[DELETE_SLOT]);
            let shape = e.mem.alloc(0x100);
            e.mem.set_u32(shape + 0xe4, 0x7fa0_0000);
            for lane in 0..4 {
                e.mem.set_u32(shape + 0x80 + 4 * lane, lane + 1);
            }
            let data = ni_object(e, 1, 0);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, shape);
            e.mem.set_u32(this + 0x14, data);
            let old = ni_object(e, 1, DELETE_SLOT);
            let cinfo = e.mem.alloc(0x30);
            e.mem.set_u32(cinfo + 4, old);
            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn factory_builds_a_shape_or_nothing() {
        Diff::new(entry!(0x00cc_bd70, state_ops::bhkextendedmeshshape::factory_builds_a_shape_or_nothing() -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                allocator_doubles(e);
                viewer_doubles(e);
                for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                    e.map(counter, 4);
                }

                noop(e, &[BASE_CONSTRUCT]);
                e.register(HEAP_ALLOCATE, |e, a| {
                    let block = e.mem.alloc(a[0]);
                    for offset in [0xc, 0x10, 0x14] {
                        e.mem.set_u32(block + offset, 0xdead_beef);
                    }
                    Ret {
                        eax: block,
                        ..Ret::default()
                    }
                });
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_extended_mesh_shape_create_clone() {
        Diff::new(entry!(0x00cc_be10, state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                allocator_doubles(e);
                viewer_doubles(e);
                for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                    e.map(counter, 4);
                }

                noop(e, &[BASE_CONSTRUCT]);
                let word = scope_word(e);
                e.mem.set_u32(word, 0x33);
                let seen = Rc::new(Cell::new(0u32));
                let log = SlotLog::default();
                let (scope_seen, slot_log) = (seen.clone(), log.clone());
                e.register_double(SLOT_A, move |e, a| {
                    let word = e.tls() + SCOPE_WORD;
                    scope_seen.set(e.mem.u32(word));
                    slot_log.borrow_mut().push((SLOT_A, a.to_vec()));
                    Ret::default()
                });
                let this = object_with_slots(e, &[(0xc4, SLOT_A)]);
                args![this, 0x7000u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_extended_mesh_shape_copy_members() {
        Diff::new(entry!(
            0x00cc_bf00,
            state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_copy_members(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            allocator_doubles(e);
            viewer_doubles(e);
            for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                e.map(counter, 4);
            }

            noop(e, &[BASE_COPY_MEMBERS]);
            let cinfo = e.mem.alloc(0x30);
            let lanes = [
                2.0f32.to_bits(),
                0x7fa0_0001,
                3.0f32.to_bits(),
                0.5f32.to_bits(),
            ];
            for (lane, word) in lanes.iter().enumerate() {
                e.mem.set_u32(cinfo + 0x10 + 4 * lane as u32, *word);
            }
            e.register_double(SLOT_A, move |e, a| {
                e.mem.set_u8(a[1], 1);
                Ret {
                    eax: cinfo,
                    ..Ret::default()
                }
            });
            let data = ni_object(e, 1, 0);
            let this = object_with_slots(e, &[(0xb4, SLOT_A)]);
            e.mem.set_u32(this + 0x14, data);
            let clone = e.mem.alloc(0x20);
            let context = e.mem.alloc(0x20);
            e.mem.set_u32(context + 0x10, 4.0f32.to_bits());
            args![this, clone, context].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_extended_mesh_shape_create_cinfo() {
        Diff::new(entry!(0x00cc_bfa0, state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_create_cinfo(Ptr, u32) -> u32))

            .goes_by_address(&[0x00cc_bce0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                allocator_doubles(e);
                viewer_doubles(e);
                for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                    e.map(counter, 4);
                }

                noop(e, &[COPY_CINFO]);
                e.map(CINFO_VECTOR_CONSTANT, 4);
                e.mem.set_u32(CINFO_VECTOR_CONSTANT, 0x3f80_0000);
                let word = scope_word(e);
                e.mem.set_u32(word, 0x33);
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, 0x4000);
                let created = e.mem.alloc(4);
                e.mem.set_u8(created, 9);
                args![this, created].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_extended_mesh_shape_init() {
        Diff::new(entry!(
            0x00cc_c080,
            state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_init(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d5_54c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            allocator_doubles(e);
            viewer_doubles(e);
            for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                e.map(counter, 4);
            }

            let records = Chunks::default();
            let log = log_slots(e, &[SLOT_A, SLOT_B]);
            init_doubles(e, &records, &log);
            let (cinfo, _data) = init_cinfo(
                e,
                &[
                    [3, 0xaaa0, 1, 0xbbb0, 0xccc0],
                    [4, 0xaaa1, 2, 0xbbb1, 0xccc1],
                ],
            );
            let this = object_with_slots(e, &[(0x8c, SLOT_A), (0xbc, SLOT_B)]);
            let word = scope_word(e);
            e.mem.set_u32(word, 0x33);
            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sub_part_load_reads_the_arrays_and_the_block() {
        Diff::new(entry!(
            0x00cc_c440,
            state_ops::bhkextendedmeshshape::sub_part_load_reads_the_arrays_and_the_block(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            allocator_doubles(e);
            viewer_doubles(e);
            for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                e.map(counter, 4);
            }

            let vertices: Vec<u32> = (1..=6).collect();
            let s = test_stream(
                e,
                vec![
                    words(&[2]),
                    words(&vertices),
                    words(&[1]),
                    vec![1, 0, 2, 0, 3, 0],
                    words(&[0xa1]),
                    words(&[0xb2]),
                ],
            );
            let word = scope_word(e);
            e.mem.set_u32(word, 0x33);
            let this = e.mem.alloc(0x20);
            args![this, s.stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sub_part_save_writes_what_load_reads() {
        Diff::new(entry!(
            0x00cc_c620,
            state_ops::bhkextendedmeshshape::sub_part_save_writes_what_load_reads(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            allocator_doubles(e);
            viewer_doubles(e);
            for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                e.map(counter, 4);
            }

            let s = test_stream(e, vec![]);
            let this = e.mem.alloc(0x20);
            let vertices = e.mem.alloc(0x20);
            let indices = e.mem.alloc(0x10);
            let block = e.mem.alloc(0x20);
            e.mem.write(vertices, &words(&[1, 2, 3, 4, 5, 6]));
            e.mem.write(indices, &[1, 0, 2, 0, 3, 0]);
            e.mem.set_u32(block, 0xa1);
            e.mem.set_u32(block + 4, 0xb2);
            e.mem.set_u32(this, 2);
            e.mem.set_u32(this + 4, vertices);
            e.mem.set_u32(this + 8, 1);
            e.mem.set_u32(this + 0xc, indices);
            e.mem.set_u32(this + 0x10, block);
            args![this, s.stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_extended_mesh_shape_data_load_binary() {
        Diff::new(entry!(
            0x00cc_c7e0,
            state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_data_load_binary(Ptr, u32)
        ))
        .goes_by_address(&[0x00cc_c440])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            allocator_doubles(e);
            viewer_doubles(e);
            for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                e.map(counter, 4);
            }

            noop(e, &[VECTOR_CONSTRUCTOR_ITERATOR, SUBPART_LOAD]);
            let s = test_stream(e, vec![words(&[2])]);
            let word = scope_word(e);
            e.mem.set_u32(word, 0x33);
            let this = e.mem.alloc(0x10);
            args![this, s.stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_extended_mesh_shape_data_save_binary() {
        Diff::new(entry!(
            0x00cc_c920,
            state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_data_save_binary(Ptr, u32)
        ))
        .goes_by_address(&[0x00cc_c620])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            allocator_doubles(e);
            viewer_doubles(e);
            for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                e.map(counter, 4);
            }

            noop(e, &[SUBPART_SAVE]);
            let s = test_stream(e, vec![]);
            let this = e.mem.alloc(0x10);
            let array = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, 2);
            e.mem.set_u32(this + 0xc, array);
            args![this, s.stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_extended_mesh_shape_save_binary() {
        Diff::new(entry!(
            0x00cc_cf00,
            state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_save_binary(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            allocator_doubles(e);
            viewer_doubles(e);
            for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                e.map(counter, 4);
            }

            noop(e, &[BASE_SAVE_BINARY]);
            let _log = log_slots(e, &[SLOT_B, SLOT_C]);
            e.register_double(SLOT_A, move |e, a| {
                e.mem.set_u8(a[1], 1);
                Ret::default()
            });
            let s = test_stream(e, vec![]);
            let stream_vtable = e.mem.u32(s.stream);
            e.mem.set_u32(stream_vtable + 0x30, SLOT_C);
            let shape = e.mem.alloc(0x100);
            e.mem.set_u32(shape + 0xe4, 0x7fa0_0000);
            for lane in 0..4 {
                e.mem.set_u32(shape + 0x80 + 4 * lane, lane + 1);
            }
            let data = e.mem.alloc(0x10);
            let this = object_with_slots(e, &[(0xb4, SLOT_A), (0xa4, SLOT_B)]);
            e.mem.set_u32(this + 8, shape);
            e.mem.set_u32(this + 0x14, data);
            args![this, s.stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_extended_mesh_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_cfd0,
            state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_get_viewer_strings(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            interlocked_doubles(e);
            allocator_doubles(e);
            viewer_doubles(e);
            for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                e.map(counter, 4);
            }

            noop(e, &[BASE_GET_VIEWER_STRINGS]);
            e.map(SHAPE_RTTI, 4);
            e.mem.set_u32(SHAPE_RTTI, 0x1234);
            let word = scope_word(e);
            e.mem.set_u32(word, 0x33);
            let strings = strings_header(e, 0, 4, 2);
            let this = e.mem.alloc(0x20);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhknitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops::layouts::BhkNiTriStripsShape;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CINFO_FLOAT: u32 = 0x010c_72c0;
    const HAVOK_RELEASE: u32 = 0x00c9_05b0;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const LOGGER: u32 = 0x0126_8360;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const MESH_SHAPE_CONSTRUCT: u32 = 0x00ca_4bc0;
    const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;
    const SHAPE_COUNT: u32 = 0x0126_86d0;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn shape_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkNiTriStripsShape> {
        Ptr::new(object_with_slots(e, 0x14, slots))
    }
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    #[test]
    fn bhk_ni_tri_strips_shape_init() {
        Diff::new(entry!(
            0x00ca_6a80,
            state_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_init(
                Ptr<BhkNiTriStripsShape>,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x33);
            let raw = e.mem.alloc(0xe0) + 3;
            e.register_double(MEMORY_MANAGER_ALLOCATE, move |_, a| {
                assert_eq!(a, [MEMORY_MANAGER, 0xc0]);
                ret(raw)
            });
            e.register(MESH_SHAPE_CONSTRUCT, |_, _| ret(0x7777));
            e.register(0x7000_008c, |_, _| ret(0));
            e.register(HAVOK_RELEASE, |_, _| ret(0));
            let seen = Rc::new(RefCell::new(0));
            let during = seen.clone();
            e.register_double(0x7000_00bc, move |e, _| {
                *during.borrow_mut() = e.mem.u32(word);
                ret(0)
            });
            let this = shape_with_slots(e, &[(0x8c, 0x7000_008c), (0xbc, 0x7000_00bc)]);
            args![this, 0x4242u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmonitorstream {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MONITOR_STREAM_TLS_INDEX: u32 = 0x0126_835c;
    const TLS_SET_VALUE: u32 = 0x00fd_f04c;
    #[test]
    fn hk_monitor_stream_init() {
        Diff::new(entry!(
            0x00cb_0db0,
            state_ops::hkmonitorstream::hk_monitor_stream_init()
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(MONITOR_STREAM_TLS_INDEX, 9u32);
            let router = e.mem.alloc(0x24);
            let allocator = e.mem.alloc(8);
            let block = e.mem.alloc(0x14);
            for offset in 0..5 {
                e.mem.set_u32(block + 4 * offset, 0xdead_beef);
            }
            e.put_vtable(0x4400_0000, &[0, 0x4500_0000]);
            e.mem.set_u32(allocator, 0x4400_0000);
            e.mem.set_u32(router + 0x14, allocator);
            e.register_double(GET_MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x4500_0000, move |_, a| {
                assert_eq!(a, [allocator, 0x14]);
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            e.register(TLS_SET_VALUE, |_, _| Ret::default());

            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hktransform {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    type Lanes = [f32; 4];
    const MATRIX3_SET_TRANSPOSE: u32 = 0x00cd_4ba0;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TRANSFORM_SIZE: u32 = 0x40;
    fn load_lanes(e: &Engine, addr: u32) -> Lanes {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    const SHIFTED: [Lanes; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];
    const TURNED: [Lanes; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [1.0, 2.0, 3.0, 1.0],
    ];
    fn install_transpose(e: &mut Engine) {
        e.register(MATRIX3_SET_TRANSPOSE, |e, a| {
            for column in 0..3u32 {
                for row in 0..3u32 {
                    let word = e.mem.u32(a[1] + 0x10 * row + 4 * column);
                    e.mem.set_u32(a[0] + 0x10 * column + 4 * row, word);
                }
            }
            Ret::default()
        });
    }
    fn product(e: &mut Engine, a: u32, b: u32) -> [Lanes; 4] {
        let out = e.mem.alloc(TRANSFORM_SIZE);
        e.call(0x00cb_2240, &args![out, a, b]);
        columns_of(e, out)
    }
    fn transform(e: &mut Engine, columns: [Lanes; 4]) -> u32 {
        let at = e.mem.alloc(TRANSFORM_SIZE);
        for (index, column) in columns.iter().enumerate() {
            store_lanes(e, at + 0x10 * index as u32, *column);
        }
        at
    }
    fn columns_of(e: &Engine, at: u32) -> [Lanes; 4] {
        std::array::from_fn(|index| load_lanes(e, at + 0x10 * index as u32))
    }
    #[test]
    fn hk_transform_set_mul_mul_inverse() {
        Diff::new(entry!(
            0x00cb_2420,
            state_ops::hktransform::hk_transform_set_mul_mul_inverse(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_21e0, 0x00cb_2240])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install_transpose(e);
            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            let a = transform(e, SHIFTED);
            let b = transform(e, TURNED);
            let this = e.mem.alloc(TRANSFORM_SIZE);

            let inverse = e.mem.alloc(TRANSFORM_SIZE);
            e.call(0x00cb_21e0, &args![inverse, b]);
            let _want = product(e, a, inverse);
            args![this, a, b].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkrotation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const ABSOLUTE_VALUE_MASK_01017D10: u32 = 0x0101_7d10;
    const SIGN_LANES_0_2_3_010C8770: u32 = 0x010c_8770;
    const SIGN_LANES_1_TO_3_010C8780: u32 = 0x010c_8780;
    const UNIT_FIRST_LANE_010C7180: u32 = 0x010c_7180;
    #[test]
    fn hk_rotation_is_orthonormal() {
        Diff::new(entry!(0x00cb_2e70, state_ops::hkrotation::hk_rotation_is_orthonormal(Ptr, u32, f32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let identity = [
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                ];
                let columns: [[f32; 4]; 3] = identity;

                e.map(0x010c_7000, 0x2000);
                e.mem.set_f32(UNIT_FIRST_LANE_010C7180, 1.0);
                for lane in 1..4 {
                    e.mem
                        .set_u32(SIGN_LANES_1_TO_3_010C8780 + 4 * lane, 0x8000_0000);
                }
                for lane in [0, 2, 3] {
                    e.mem
                        .set_u32(SIGN_LANES_0_2_3_010C8770 + 4 * lane, 0x8000_0000);
                }

                e.map(0x0101_7000, 0x1000);
                for lane in 0..4 {
                    e.mem
                        .set_u32(ABSOLUTE_VALUE_MASK_01017D10 + 4 * lane, 0x7fff_ffff);
                }
                let matrix = e.mem.alloc(0x30);
                for (column, lanes) in columns.iter().enumerate() {
                    for (lane, value) in lanes.iter().enumerate() {
                        e.mem
                            .set_f32(matrix + 0x10 * column as u32 + 4 * lane as u32, *value);
                    }
                }
                let result = e.mem.alloc(4);

                args![matrix, result, 0.01f32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpworldoperationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FIRE_CONSTRAINT_ADDED: u32 = 0x00d0_0960;
    const FIRE_CONSTRAINT_REMOVED: u32 = 0x00d0_0a00;
    const WORLD_CONSTRAINT_UTIL_ADD: u32 = 0x00d2_7ac0;
    const WORLD_CONSTRAINT_UTIL_REMOVE: u32 = 0x00d2_7820;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn calls(log: &Log, address: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|(a, _)| *a == address)
            .map(|(_, args)| args.clone())
            .collect()
    }
    fn log_double(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    #[test]
    fn hkp_world_operation_util_remove_constraint_from_critical_locked_island() {
        Diff::new(entry!(0x00cb_3da0, state_ops::hkpworldoperationutil::hkp_world_operation_util_remove_constraint_from_critical_locked_island(Ptr, Ptr)))

            .goes_by_address(&[0x00d2_7820]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let log: Log = Rc::default();
                for address in [
                    WORLD_CONSTRAINT_UTIL_ADD,
                    FIRE_CONSTRAINT_ADDED,
                    FIRE_CONSTRAINT_REMOVED,
                    WORLD_CONSTRAINT_UTIL_REMOVE,
                ] {
                    log_double(e, &log, address);
                }
                e.call(0x00cb_3c80, &args![0x1000u32, 0x2000u32]);
                let order: Vec<u32> = log.borrow().iter().map(|(a, _)| *a).collect();
                assert_eq!(
                    order,
                    vec![WORLD_CONSTRAINT_UTIL_ADD, FIRE_CONSTRAINT_ADDED]
                );
                assert_eq!(
                    calls(&log, WORLD_CONSTRAINT_UTIL_ADD),
                    vec![vec![0x1000, 0x2000]]
                );
                assert_eq!(
                    calls(&log, FIRE_CONSTRAINT_ADDED),
                    vec![vec![0x1000, 0x2000]]
                );

                log.borrow_mut().clear();
                let world = e.mem.alloc(0x200);
                args![world, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpallcdbodypaircollector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const ARRAY_GROW_ONE: u32 = 0x00c9_0940;
    fn body(e: &mut Engine, depth: u32, marker: u32) -> (u32, u32) {
        let bottom = e.mem.alloc(0x20);
        e.mem.set_u32(bottom + 4, marker);
        let mut top = bottom;
        for _ in 0..depth {
            let parent = e.mem.alloc(0x20);
            e.mem.set_u32(top + 0xc, parent);
            top = parent;
        }
        (bottom, top)
    }
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn hkp_all_cd_body_pair_collector_add_cd_body_pair() {
        Diff::new(entry!(
            0x00cb_7550,
            state_ops::hkpallcdbodypaircollector::hkp_all_cd_body_pair_collector_add_cd_body_pair(
                u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let size: u32 = 1;
            let capacity: u32 = 4;

            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, 0xa110c);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ARRAY_GROW_ONE, |e, a| {
                let old = e.mem.u32(a[1]);
                let size = e.mem.u32(a[1] + 4);
                let fresh = e.mem.alloc(16 * (size + 4));
                for word in 0..size * 4 {
                    let value = e.mem.u32(old + 4 * word);
                    e.mem.set_u32(fresh + 4 * word, value);
                }
                e.mem.set_u32(a[1], fresh);
                e.mem.set_u32(a[1] + 8, size + 4);
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            let data = e.mem.alloc(16 * capacity.max(1));
            e.mem.set_u32(this + 8, data);
            e.mem.set_u32(this + 0xc, size);

            e.mem.set_u32(this + 0x10, capacity | 0x8000_0000);
            let (this, _) = (this, router);
            let (first, _first_root) = body(e, 2, 0x11);
            let (second, _second_root) = body(e, 0, 0x22);
            args![this, first, second].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkspcollisionobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const COLLISION_OBJECT_LINK_OBJECT: u32 = 0x00c8_7f80;
    const COLLISION_OBJECT_LOAD_BINARY: u32 = 0x00c8_7f60;
    const COLLISION_OBJECT_SAVE_BINARY: u32 = 0x00c6_5820;
    #[test]
    fn bhk_sp_collision_object_link_object() {
        Diff::new(entry!(
            0x00cb_7600,
            state_ops::bhkspcollisionobject::bhk_sp_collision_object_link_object(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(COLLISION_OBJECT_LOAD_BINARY, |_, _| Ret::default());
            e.register(COLLISION_OBJECT_LINK_OBJECT, |_, _| Ret::default());
            e.register(COLLISION_OBJECT_SAVE_BINARY, |_, _| Ret::default());
            e.call(0x00cb_75f0, &args![0x10u32, 0x20u32]);
            args![0x11u32, 0x21u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_sp_collision_object_save_binary() {
        Diff::new(entry!(
            0x00cb_7620,
            state_ops::bhkspcollisionobject::bhk_sp_collision_object_save_binary(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(COLLISION_OBJECT_LOAD_BINARY, |_, _| Ret::default());
            e.register(COLLISION_OBJECT_LINK_OBJECT, |_, _| Ret::default());
            e.register(COLLISION_OBJECT_SAVE_BINARY, |_, _| Ret::default());
            e.call(0x00cb_75f0, &args![0x10u32, 0x20u32]);
            e.call(0x00cb_7600, &args![0x11u32, 0x21u32]);
            args![0x12u32, 0x22u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkmultisphereshape {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const FORMAT: u32 = 0x0040_6d00;
    const MULTI_SPHERE_RTTI: u32 = 0x0126_83e0;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
    const POSITION_SCALE: u32 = 0x011b_1cd4;
    const SPHERE_REP_GET_VIEWER_STRINGS: u32 = 0x00ca_05b0;
    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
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
    fn wrapper(e: &mut Engine, spheres: &[[f32; 4]], slots: &[(u32, u32)]) -> (u32, u32) {
        let this = vobject(e, 0x14, slots);
        let havok = e.mem.alloc(0x30 + 0x10 * spheres.len() as u32);
        e.mem.set_u32(havok + 0x10, spheres.len() as u32);
        for (index, sphere) in spheres.iter().enumerate() {
            for (lane, value) in sphere.iter().enumerate() {
                let at = havok + 0x20 + 0x10 * index as u32 + 4 * lane as u32;
                e.mem.set_f32(at, *value);
            }
        }
        e.mem.set_u32(this + 8, havok);
        (this, havok)
    }
    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    #[test]
    fn bhk_multi_sphere_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00cb_7d80,
            state_ops::bhkmultisphereshape::bhk_multi_sphere_shape_get_viewer_strings(Ptr, u32)
        ))
        .goes_by_address(&[0x00ca_05b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(MULTI_SPHERE_RTTI, 0x1234u32);
            e.set_global(POSITION_SCALE, 2.0f32);
            let log: Calls = Rc::default();
            record(e, SPHERE_REP_GET_VIEWER_STRINGS, 0, &log);
            record(e, NI_GET_VIEWER_STRING, 0x3000, &log);
            record(e, VIEWER_STRING_INT, 0x3001, &log);
            record(e, STRINGS_GROW, 0, &log);
            let formats: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
            let seen = Rc::clone(&formats);
            e.register_double(FORMAT, move |_, a| {
                assert_eq!(a[1], 0x20);
                seen.borrow_mut().push((a[2], a[3]));
                Ret::default()
            });
            let points: Rc<RefCell<Vec<[f32; 3]>>> = Rc::default();
            let named = Rc::clone(&points);
            e.register_double(POINT_GET_VIEWER_STRING, move |e, a| {
                named
                    .borrow_mut()
                    .push([0, 4, 8].map(|offset| e.mem.f32(a[0] + offset)));
                ret(0x4000 + named.borrow().len() as u32)
            });
            let radii: Rc<RefCell<Vec<u32>>> = Rc::default();
            let radius_log = Rc::clone(&radii);
            e.register_double(VIEWER_STRING_FLOAT, move |_, a| {
                radius_log.borrow_mut().push(a[1]);
                ret(0x5000 + radius_log.borrow().len() as u32)
            });
            let pushed: Rc<RefCell<Vec<u32>>> = Rc::default();
            let stored = Rc::clone(&pushed);
            e.register_double(STRINGS_SET_AT, move |e, a| {
                let text = e.mem.u32(a[2]);
                assert_eq!(a[1], stored.borrow().len() as u32);
                stored.borrow_mut().push(text);
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            let (this, havok) = wrapper(e, &[[1.0, 2.0, 3.0, 0.5], [4.0, 5.0, 6.0, 0.0]], &[]);

            e.mem.set_u32(havok + 0x20 + 0x10 + 0xc, 0x7fa0_0000);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 32);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_a_known_body_is_not_added {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const ADD_BODY_PAIR: u32 = 0x00cb_7550;
    pub(crate) const SCOPE_WORD: u32 = 0x2b4;
    #[test]
    fn a_known_body_is_not_added() {
        Diff::new(entry!(
            0x00cb_9810,
            state_ops::support_21_a_known_body_is_not_added::a_known_body_is_not_added(
                u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let count: i32 = 3;
            let slot: u32 = 2;
            let matching: bool = true;

            e.register_double(ADD_BODY_PAIR, |e, _| {
                let word = e.tls() + SCOPE_WORD;
                assert_eq!(e.mem.u32(word), 0x10);
                Ret::default()
            });
            let end = e.mem.alloc(0x20);
            let second = e.mem.alloc(0x20);
            e.mem.set_u32(second + 0xc, end);
            let this = e.mem.alloc(0x20);
            let records = e.mem.alloc(16 * count.max(1) as u32);
            e.mem.set_u32(this + 8, records);
            e.mem.set_i32(this + 0xc, count);
            if matching {
                e.mem.set_u32(records + 16 * slot + 8, end);
            }

            args![this, 0x11u32, second].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkliquidaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops::layouts::BhkLiquidAction;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;
    const UNARY_SAVE_BINARY: u32 = 0x00c8_68b0;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn action_with_cinfo(e: &mut Engine, cinfo: u32) -> u32 {
        let this = e.mem.alloc(0x40);
        let table = e.mem.alloc(0xc0);
        e.mem.set_u32(this, table);
        e.mem.set_u32(table + 0xb4, 0x0900_00b4);
        e.register_double(0x0900_00b4, move |e, a| {
            e.mem.set_u8(a[1], 1);
            ret(cinfo)
        });
        this
    }
    pub(crate) fn calls_to(log: &Calls, addr: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == addr)
            .map(|c| c.1.clone())
            .collect()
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
    fn bhk_liquid_action_save_binary() {
        Diff::new(entry!(
            0x00cb_c6a0,
            state_ops::bhkliquidaction::bhk_liquid_action_save_binary(Ptr<BhkLiquidAction>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            record(e, UNARY_LOAD_BINARY, 0, &log);
            record(e, UNARY_SAVE_BINARY, 0, &log);
            let cinfo = e.mem.alloc(0x20);
            let this = action_with_cinfo(e, cinfo);
            let stream = e.mem.alloc(0x300);
            for offset in [8, 0xc, 0x10, 0x14] {
                e.mem.set_u32(cinfo + offset, 0x0102_0304);
            }

            e.mem.set_u8(stream + 0x1e5, 1);
            e.call(0x00cb_c650, &args![this, stream]);
            assert_eq!(e.mem.u32(cinfo + 8), 0x0102_0304);
            assert_eq!(calls_to(&log, UNARY_LOAD_BINARY), [[this, stream]]);

            e.mem.set_u8(stream + 0x1e5, 0);
            e.call(0x00cb_c650, &args![this, stream]);
            for offset in [8, 0xc, 0x10, 0x14] {
                assert_eq!(e.mem.u32(cinfo + offset), 0x0403_0201);
            }
            assert_eq!(e.mem.u32(cinfo + 0x18), 0);

            e.mem.set_u8(stream + 0x1e4, 0);
            e.register_double(UNARY_SAVE_BINARY, {
                move |e, _| {
                    assert_eq!(e.mem.u32(cinfo + 8), 0x0102_0304);
                    Ret::default()
                }
            });
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkextradata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const BASE_SAVE_BINARY: u32 = 0x00a7_b2c0;
    const RAW_ALLOCATE: u32 = 0x00aa_1070;
    const RAW_FREE: u32 = 0x00aa_10f0;
    fn extra_data(e: &mut Engine, entries: &[u32], capacity: u32) -> u32 {
        let this = e.mem.alloc(0x30);
        let data = e.mem.alloc(4 * capacity.max(1));
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        e.mem.set_u32(this + 0x10, data);
        e.mem.set_u32(this + 0x14, capacity);
        e.mem.set_u32(this + 0x18, entries.len() as u32);
        e.mem.set_u32(this + 0x1c, entries.len() as u32);
        e.mem.set_u32(this + 0x20, 1);
        this
    }
    fn object(e: &mut Engine, ref_count: u32) -> u32 {
        let object = ni_object(e, ref_count, 0x0900_0004);
        let vtable = e.mem.u32(object);
        e.mem.set_u32(vtable + 0x54, 0x0900_0054);
        e.mem.set_u32(vtable + 0x60, 0x0900_0060);
        e.mem.set_u32(vtable + 0x48, 0x0900_0048);
        object
    }
    fn object_doubles(e: &mut Engine) {
        interlocked_doubles(e);
        for slot in [0x0900_0004, 0x0900_0054, 0x0900_0060] {
            e.register(slot, |_, _| Ret::default());
        }
        e.register(0x0900_0048, |e, a| Ret {
            eax: a[0] + 0x1000 + e.mem.u32(a[1]),
            ..Ret::default()
        });
        e.register(RAW_FREE, |_, _| Ret::default());
        e.register(RAW_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
    }
    pub(crate) fn interlocked_doubles(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn ni_object(e: &mut Engine, ref_count: u32, delete_slot: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 4, ref_count);
        e.mem.set_u32(vtable + 4, delete_slot);
        object
    }
    pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    #[test]
    fn bhk_extra_data_save_binary() {
        Diff::new(entry!(
            0x00cc_1ad0,
            state_ops::bhkextradata::bhk_extra_data_save_binary(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            object_doubles(e);
            e.register(BASE_SAVE_BINARY, |_, _| Ret::default());
            e.register(0x0900_0f10, |e, a| {
                assert_eq!(e.mem.u32(a[3]), 4);
                assert_eq!((a[2], a[4]), (4, 1));
                e.mem.set_u32(0x0900_4000, e.mem.u32(a[1]));
                Ret {
                    eax: 4,
                    ..Ret::default()
                }
            });
            e.map(0x0900_4000, 4);
            e.register(0x0900_0030, |_, _| Ret::default());
            let stream = e.mem.alloc(0x300);
            let stream_vtable = e.mem.alloc(0x100);
            e.mem.set_u32(stream, stream_vtable);
            e.mem.set_u32(stream_vtable + 0x30, 0x0900_0030);
            let writer = e.mem.alloc(0x20);
            e.mem.set_u32(writer + 4, 100);
            e.mem.set_u32(writer + 0xc, 0x0900_0f10);
            e.mem.set_u32(stream + 0x250, writer);
            let a = object(e, 1);
            let b = object(e, 1);
            let this = extra_data(e, &[a, 0, b], 4);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_creates_the_block_and_tells_the_parent {
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ATTACH_BLOCK: u32 = 0x00c9_ecb0;
    const BLOCK_CONSTRUCT: u32 = 0x0056_e0b0;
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
    const ROUTER_CELL: u32 = 0x0900_0f00;
    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    pub(crate) const SCOPE_WORD: u32 = 0x2b4;
    #[test]
    fn creates_the_block_and_tells_the_parent() {
        Diff::new(entry!(0x00cc_2a00, state_ops::support_21_creates_the_block_and_tells_the_parent::creates_the_block_and_tells_the_parent(u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                allocator_doubles(e);
                e.register_double(BLOCK_CONSTRUCT, |e, _| {
                    let word = e.tls() + SCOPE_WORD;
                    assert_eq!(e.mem.u32(word), 0x10);
                    Ret::default()
                });
                e.register_double(ATTACH_BLOCK, |_, _| Ret::default());
                let this = e.mem.alloc(0x20);
                let flag = e.mem.alloc(4);

                e.mem.set_u32(this + 8, 0x4444);
                args![this, flag].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkspringaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BINARY_LOAD_BINARY: u32 = 0x00c8_a7a0;
    const BINARY_SAVE_BINARY: u32 = 0x00c8_aac0;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn calls_to(log: &Calls, addr: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == addr)
            .map(|c| c.1.clone())
            .collect()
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
    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    #[test]
    fn bhk_spring_action_save_binary() {
        Diff::new(entry!(
            0x00cc_2e50,
            state_ops::bhkspringaction::bhk_spring_action_save_binary(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, BINARY_LOAD_BINARY, 0, &log);
            record(e, BINARY_SAVE_BINARY, 0, &log);
            let info = e.mem.alloc(0x50);
            e.register_double(0x0900_0080, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_0080)]);
            let stream = e.mem.alloc(0x300);
            for index in 0..11 {
                e.mem.set_u32(info + 0x10 + 4 * index, 0x0102_0304);
            }
            e.mem.set_u32(info + 0xc, 0x0102_0304);
            e.mem.set_u32(info + 0x3c, 0x0102_0304);

            e.mem.set_u8(stream + 0x1e5, 1);
            e.call(0x00cc_2dc0, &args![this, stream]);
            assert_eq!(e.mem.u32(info + 0x10), 0x0102_0304);
            assert_eq!(calls_to(&log, BINARY_LOAD_BINARY), [[this, stream]]);

            e.mem.set_u8(stream + 0x1e5, 0);
            e.call(0x00cc_2dc0, &args![this, stream]);
            for index in 0..11 {
                assert_eq!(e.mem.u32(info + 0x10 + 4 * index), 0x0403_0201);
            }
            assert_eq!(e.mem.u32(info + 0xc), 0x0102_0304);
            assert_eq!(e.mem.u32(info + 0x3c), 0x0102_0304);

            e.mem.set_u8(stream + 0x1e4, 0);
            e.register_double(BINARY_SAVE_BINARY, move |e, _| {
                assert_eq!(e.mem.u32(info + 0x38), 0x0102_0304);
                Ret::default()
            });
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkmotoraction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;
    const UNARY_SAVE_BINARY: u32 = 0x00c8_68b0;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn calls_to(log: &Calls, addr: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == addr)
            .map(|c| c.1.clone())
            .collect()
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
    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    #[test]
    fn bhk_motor_action_save_binary() {
        Diff::new(entry!(
            0x00cc_34a0,
            state_ops::bhkmotoraction::bhk_motor_action_save_binary(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, UNARY_LOAD_BINARY, 0, &log);
            record(e, UNARY_SAVE_BINARY, 0, &log);
            let info = e.mem.alloc(0x40);
            e.register_double(0x0900_0080, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_0080)]);
            let stream = e.mem.alloc(0x300);
            for offset in [0x10, 0x14, 0x18, 0x1c, 0x20, 0x24] {
                e.mem.set_u32(info + offset, 0x0102_0304);
            }
            e.mem.set_u32(info + 0xc, 0x0102_0304);

            e.mem.set_u8(stream + 0x1e5, 1);
            e.call(0x00cc_3440, &args![this, stream]);
            assert_eq!(e.mem.u32(info + 0x10), 0x0102_0304);
            assert_eq!(calls_to(&log, UNARY_LOAD_BINARY), [[this, stream]]);

            e.mem.set_u8(stream + 0x1e5, 0);
            e.call(0x00cc_3440, &args![this, stream]);
            for offset in [0x10, 0x14, 0x18, 0x1c, 0x20, 0x24] {
                assert_eq!(e.mem.u32(info + offset), 0x0403_0201);
            }
            assert_eq!(e.mem.u32(info + 0xc), 0x0102_0304);

            e.mem.set_u8(stream + 0x1e4, 0);
            e.register_double(UNARY_SAVE_BINARY, move |e, _| {
                assert_eq!(e.mem.u32(info + 0x24), 0x0102_0304);
                Ret::default()
            });
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkstiffspringconstraint {
    const SCOPE_WORD: u32 = 0x02b4;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
    const DATA_CONSTRUCT: u32 = 0x00cb_9090;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;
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
    const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
    const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
    pub(crate) fn calls_to(log: &Calls, addr: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == addr)
            .map(|c| c.1.clone())
            .collect()
    }
    pub(crate) fn stream_fixture(e: &mut Engine, log: &Calls) -> u32 {
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(io + 8, 0x0900_0008);
        e.mem.set_u32(io + 0xc, 0x0900_000c);
        let reader = Rc::clone(log);
        e.register_double(0x0900_0008, move |e, a| {
            reader.borrow_mut().push((0x0900_0008, a.to_vec()));
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, 0x10 + i as u8);
            }
            ret(a[2])
        });
        let writer = Rc::clone(log);
        e.register_double(0x0900_000c, move |_, a| {
            writer.borrow_mut().push((0x0900_000c, a.to_vec()));
            ret(a[2])
        });
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u8(stream + 0x1e4, 1);
        e.mem.set_u8(stream + 0x1e5, 1);
        stream
    }
    #[test]
    fn hk_stiff_spring_constraint_cinfo_clone_data() {
        Diff::new(entry!(
            0x00cc_59c0,
            state_ops::bhkstiffspringconstraint::hk_stiff_spring_constraint_cinfo_clone_data(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d4_f0f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);

            e.map(0x0100_0000, 0x0030_0000);
            let log: Calls = Rc::default();
            record(e, CINFO_CLONE_DATA, 0, &log);
            let built = e.mem.alloc(0x50);
            e.register_double(DATA_CONSTRUCT, move |_, a| {
                assert_eq!(a[0], block);
                ret(built)
            });
            let data = e.mem.alloc(0x50);
            for lane in 0..8 {
                e.mem.set_f32(data + 0x20 + 4 * lane, 1.0 + lane as f32);
            }

            e.mem.set_u32(data + 0x44, 0x7fa0_0000);
            let cinfo = e.mem.alloc(0x10);
            e.mem.set_u32(cinfo + 4, data);
            let info = e.mem.alloc(0x20);
            e.mem.set_f32(info + 0x10, 1.0);
            args![cinfo, 0u32, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_stiff_spring_constraint_cinfo_create_data() {
        Diff::new(entry!(0x00cc_5ae0, state_ops::bhkstiffspringconstraint::hk_stiff_spring_constraint_cinfo_create_data(Ptr) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00d4_f0f0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);

                let built = e.mem.alloc(0x50);
                e.register_double(DATA_CONSTRUCT, move |_, a| {
                    assert_eq!(a[0], block);
                    ret(built)
                });
                let cinfo = e.mem.alloc(0x10);
                args![cinfo].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_stiff_spring_constraint_cinfo_save_binary() {
        Diff::new(entry!(
            0x00cc_5dd0,
            state_ops::bhkstiffspringconstraint::hk_stiff_spring_constraint_cinfo_save_binary(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, CINFO_LOAD_BINARY, 0, &log);
            record(e, CINFO_SAVE_BINARY, 0, &log);
            let stream = stream_fixture(e, &log);
            let io = e.mem.u32(stream + 0x24c);
            let data = e.mem.alloc(0x50);
            let cinfo = e.mem.alloc(0x10);
            e.mem.set_u32(cinfo + 4, data);
            e.call(0x00cc_5d40, &args![cinfo, stream]);
            assert_eq!(calls_to(&log, CINFO_LOAD_BINARY), [[cinfo, stream]]);
            let reads = calls_to(&log, 0x0900_0008);
            let wanted = [(0x20, 0x10), (0x30, 0x10), (0x44, 4)];
            assert_eq!(reads.len(), 3);
            for (read, (offset, size)) in reads.iter().zip(wanted) {
                assert_eq!(read[0], io);
                assert_eq!(read[1], data + offset);
                assert_eq!(read[2], size);
                assert_eq!(read[4], 1);
            }
            assert_eq!(e.mem.u8(data + 0x20), 0x10);
            assert_eq!(e.mem.u8(data + 0x44 + 3), 0x13);
            assert_eq!(e.mem.u32(io + 4), 0x24);
            args![cinfo, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkragdollconstraint {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CONSTRAINT_SET_CINFO: u32 = 0x00c8_9c80;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const SCOPE_WORD: u32 = 0x2b4;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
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
    #[test]
    fn bhk_ragdoll_constraint_create_cinfo() {
        Diff::new(entry!(0x00cc_6ab0, state_ops::bhkragdollconstraint::bhk_ragdoll_constraint_create_cinfo(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let quiet: &[u32] = &[CONSTRAINT_SET_CINFO];

                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                for &address in quiet {
                    returning(e, &log, address, 0);
                }
                let _log = log;
                let block = e.mem.alloc(0x14);
                e.register_double(MEMORY_ALLOCATE, move |e, a| {
                    let word = e.tls() + SCOPE_WORD;
                    assert_eq!(e.mem.u32(word), 0x10);
                    assert_eq!(a, [MEMORY_MANAGER, 0x14]);
                    Ret {
                        eax: block,
                        ..Ret::default()
                    }
                });
                let this = e.mem.alloc(0x10);
                e.mem.set_u32(this + 8, 0x1234);
                let flag = e.mem.alloc(4);
                e.mem.set_u8(flag, 0x99);
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 3);
                args![this, flag].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkfixedconstraint {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const GENERIC_LOAD_BINARY: u32 = 0x00d5_0000;
    const GENERIC_SAVE_BINARY: u32 = 0x00d5_0010;
    #[test]
    fn hk_fixed_constraint_cinfo_save_binary() {
        Diff::new(entry!(0x00cc_7cf0, state_ops::bhkfixedconstraint::hk_fixed_constraint_cinfo_save_binary(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(GENERIC_LOAD_BINARY, |_, _| Ret {
                    eax: 0x11,
                    ..Ret::default()
                });
                e.register(GENERIC_SAVE_BINARY, |_, _| Ret {
                    eax: 0x22,
                    ..Ret::default()
                });
                assert_eq!(
                    e.call(0x00cc_7ce0, &args![0x1000u32, 0x2000u32]).u32(),
                    0x11
                );
                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkmoppbvtreeshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BV_TREE_LINK_OBJECT: u32 = 0x00ca_4f00;
    const BV_TREE_REGISTER_STREAMABLES: u32 = 0x00ca_4f40;
    const SHAPE_IS_EQUAL: u32 = 0x00c8_bf40;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn calls_to(log: &Calls, addr: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == addr)
            .map(|c| c.1.clone())
            .collect()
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
    const BV_TREE_LOAD_BINARY: u32 = 0x00ca_4ec0;
    const STREAM_LOAD_WORD: u32 = 0x00cf_1270;
    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    #[test]
    fn bhk_mopp_bv_tree_shape_is_equal() {
        Diff::new(entry!(0x00cc_9cf0, state_ops::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_is_equal(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                record(e, BV_TREE_LINK_OBJECT, 0, &log);
                record(e, BV_TREE_REGISTER_STREAMABLES, 0, &log);
                record(e, SHAPE_IS_EQUAL, 0x1_0001, &log);
                e.call(0x00cc_9cd0, &args![0x10u32, 0x20u32]);
                e.call(0x00cc_9ce0, &args![0x11u32, 0x21u32]);
                assert_eq!(calls_to(&log, BV_TREE_LINK_OBJECT), [[0x10, 0x20]]);
                assert_eq!(calls_to(&log, BV_TREE_REGISTER_STREAMABLES), [[0x11, 0x21]]);
                args![0x12u32, 0x22u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_load_binary() {
        Diff::new(entry!(
            0x00cc_a0e0,
            state_ops::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_load_binary(Ptr, u32)
        ))
        .goes_by_address(&[0x00cf_1270])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            record(e, BV_TREE_LOAD_BINARY, 0, &log);
            let info = e.mem.alloc(0x10);
            e.register_double(0x0900_0048, move |_, _| ret(info));
            let this = vobject(e, 0x14, &[(0xb4, 0x0900_0048)]);
            e.register_double(STREAM_LOAD_WORD, |e, a| {
                assert_eq!(e.mem.u32(a[1]), 0);
                e.mem.set_u32(a[1], 0x6600);
                Ret::default()
            });
            args![this, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_frees_the_three_blocks_in_order {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    pub(crate) const SCOPE_WORD: u32 = 0x2b4;
    #[test]
    fn frees_the_three_blocks_in_order() {
        Diff::new(entry!(
            0x00cc_bb50,
            state_ops::support_21_frees_the_three_blocks_in_order::frees_the_three_blocks_in_order(
                u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register_double(MEMORY_DEALLOCATE, |e, _| {
                let word = e.tls() + SCOPE_WORD;
                assert_eq!(e.mem.u32(word), 0x10);
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            let aligned = e.mem.alloc(0x40) + 0x10;
            e.mem.set_u8(aligned - 1, 5);
            e.mem.set_u32(this + 4, 0x1000);
            e.mem.set_u32(this + 0xc, 0x2000);
            e.mem.set_u32(this + 0x10, aligned);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 3);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_reads_the_data_size_into_a_temporary_buffer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    const READ_FUNCTION: u32 = 8;
    const SIZE_SLOT: u32 = 0xa8;
    const STREAM_READER: u32 = 0x24c;
    const READ_DOUBLE: u32 = 0x0900_1000;
    const SIZE_DOUBLE: u32 = 0x0900_00a8;
    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    pub(crate) const SCOPE_WORD: u32 = 0x2b4;
    #[test]
    fn reads_the_data_size_into_a_temporary_buffer() {
        Diff::new(entry!(0x00cc_c2f0, state_ops::support_21_reads_the_data_size_into_a_temporary_buffer::reads_the_data_size_into_a_temporary_buffer(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register_double(SIZE_DOUBLE, |e, _| {
                    let word = e.tls() + SCOPE_WORD;
                    assert_eq!(e.mem.u32(word), 0x10);
                    Ret {
                        eax: 0x30,
                        ..Ret::default()
                    }
                });
                e.register_double(MEMORY_MANAGER_ALLOCATE, |_, _| Ret {
                    eax: 0x6000,
                    ..Ret::default()
                });
                e.register_double(READ_DOUBLE, |_, _| Ret {
                    eax: 0x28,
                    ..Ret::default()
                });
                e.register_double(MEMORY_DEALLOCATE, |_, _| Ret::default());
                let this = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x200);
                e.mem.set_u32(this, table);
                e.mem.set_u32(table + SIZE_SLOT, SIZE_DOUBLE);
                let stream = e.mem.alloc(0x260);
                let reader = e.mem.alloc(0x20);
                e.mem.set_u32(stream + STREAM_READER, reader);
                e.mem.set_u32(reader + READ_FUNCTION, READ_DOUBLE);
                e.mem.set_u32(reader + 4, 100);
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 9);
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkfreelistmemorysystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const LIST_VTABLE: u32 = 0x4400_1200;
    const TARGET_A: u32 = 0x4400_0101;
    const TARGET_B: u32 = 0x4400_0102;
    fn vtable_with(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
        e.map(address, 0x80);
        for (offset, target) in slots {
            e.mem.set_u32(address + offset, *target);
        }
    }
    fn zeroed_system(e: &mut Engine) -> u32 {
        e.mem.alloc(0x3400)
    }
    #[test]
    fn hk_free_list_memory_system_garbage_collect() {
        Diff::new(entry!(
            0x00cd_06e0,
            state_ops::hkfreelistmemorysystem::hk_free_list_memory_system_garbage_collect(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let system = zeroed_system(e);
            e.mem.set_u32(system + 0x1c, LIST_VTABLE);
            vtable_with(e, LIST_VTABLE, &[(0x5c, TARGET_A), (0x40, TARGET_B)]);
            e.register(TARGET_A, |_, _| Ret {
                eax: 7,
                ..Ret::default()
            });
            e.register(TARGET_B, |_, _| Ret::default());

            assert_eq!(
                e.call(0x00cd_06d0, &args![system, 0x7000u32, 0x1234u32])
                    .u32(),
                7
            );
            args![system].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmatrix3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    fn load_lanes(e: &Engine, addr: u32) -> Lanes {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    type Lanes = [f32; 4];
    const IDENTITY: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    const SAMPLE: [[f32; 3]; 3] = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
    fn elements(e: &Engine, m: u32) -> [[f32; 3]; 3] {
        std::array::from_fn(|c| {
            let lanes = load_lanes(e, m + 16 * c as u32);
            [lanes[0], lanes[1], lanes[2]]
        })
    }
    fn matrix(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let m = e.mem.alloc(0x30);
        for (i, c) in columns.iter().enumerate() {
            store_lanes(e, m + 16 * i as u32, [c[0], c[1], c[2], 9.0]);
        }
        m
    }
    #[test]
    fn hk_matrix3_sub() {
        Diff::new(entry!(
            0x00cd_5180,
            state_ops::hkmatrix3::hk_matrix3_sub(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let a = matrix(e, SAMPLE);
            let b = matrix(e, IDENTITY);
            e.call(0x00cd_5140, &args![a, b]);
            assert_eq!(
                elements(e, a),
                [[2.0, 2.0, 3.0], [4.0, 6.0, 6.0], [7.0, 8.0, 10.0]]
            );
            assert_eq!(e.mem.f32(a + 0xc), 18.0);
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkapose {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const BOX_MAXIMUM_START: u32 = 0x0104_e148;
    const BOX_MINIMUM_START: u32 = 0x0104_da48;
    const MASK_XYZ: u32 = 0x010c_4c10;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const NEG_HALF_LANES: u32 = 0x010c_71e0;
    const ONE_LANES: u32 = 0x010c_7170;
    const POSE_MODEL_SPACE_CHANGED: u32 = 0x00cd_9fe0;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const SIGN_BITS: u32 = 0x010c_44d0;
    const SIGN_BITS_XYZ: u32 = 0x010c_4c00;

    const ALLOCATOR: u32 = 0x00a1_10c0;
    const CHANGED_ANSWER: u32 = 0x5555_0000;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const NO_PARENT: u16 = 0xffff;
    fn flags_of(e: &Engine, rig: &Rig, count: u32) -> Vec<u32> {
        (0..count).map(|k| e.mem.u32(rig.flags + 4 * k)).collect()
    }
    fn make_rig(
        e: &mut Engine,
        parents: &[u16],
        marked: &[u8],
        slots: u32,
        synced: [u8; 2],
    ) -> Rig {
        let count = parents.len() as u32;
        let skeleton = e.mem.alloc(0x40);
        let pose = e.mem.alloc(0x40);
        let parent_array = e.mem.alloc(2 * count);
        let records = e.mem.alloc(8 * count);
        for (k, parent) in parents.iter().enumerate() {
            e.mem.set_u16(parent_array + 2 * k as u32, *parent);
            e.mem.set_u8(records + 8 * k as u32 + 4, marked[k]);
        }
        let reference = e.mem.alloc(0x30 * count);
        e.mem.set_u32(skeleton + 0xc, parent_array);
        e.mem.set_u32(skeleton + 0x18, records);
        e.mem.set_u32(skeleton + 0x1c, count);
        e.mem.set_u32(skeleton + 0x24, reference);
        e.mem.set_u32(skeleton + 0x34, slots);
        let local = e.mem.alloc(0x30 * count);
        let model = e.mem.alloc(0x30 * count);
        let flags = e.mem.alloc(4 * count);
        let floats = e.mem.alloc(4 * slots + 16);
        e.mem.set_u32(pose, skeleton);
        for (array, data) in [(0x4, local), (0x10, model), (0x1c, flags)] {
            e.mem.set_u32(pose + array, data);
            e.mem.set_u32(pose + array + 4, count);
            e.mem.set_u32(pose + array + 8, count);
        }
        e.mem.set_u32(pose + 0x2c, floats);
        e.mem.set_u32(pose + 0x30, slots);
        e.mem.set_u32(pose + 0x34, slots);
        e.mem.set_u8(pose + 0x28, synced[0]);
        e.mem.set_u8(pose + 0x29, synced[1]);
        Rig {
            pose,

            local,
            model,
            flags,
        }
    }
    fn regrow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let data = e.mem.alloc(capacity * element);
        let size = e.mem.u32(array + 4);
        if size > 0 {
            let old = e.mem.bytes(e.mem.u32(array), size * element);
            e.mem.write(data, &old);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    fn set_flags_of(e: &mut Engine, rig: &Rig, flags: &[u32]) {
        for (k, word) in flags.iter().enumerate() {
            e.mem.set_u32(rig.flags + 4 * k as u32, *word);
        }
    }
    struct Rig {
        pose: u32,

        local: u32,
        model: u32,
        flags: u32,
    }
    pub(crate) fn add4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }
    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn local_rig(e: &mut Engine, root_flags: u32) -> Rig {
        let rig = make_rig(e, &[NO_PARENT, 0], &[0; 2], 0, [1, 0]);
        put_transform(
            e,
            rig.model,
            [1.0, 2.0, 3.0, 0.0],
            IDENTITY,
            [2.0, 4.0, 8.0, 1.0],
        );
        put_transform(
            e,
            rig.model + 0x30,
            [11.0, 22.0, 33.0, 5.0],
            [0.5, 0.25, 0.0, 0.0],
            [6.0, 8.0, 16.0, 3.0],
        );
        put_transform(e, rig.local, [-1.0; 4], [-2.0; 4], [-3.0; 4]);
        put_transform(e, rig.local + 0x30, [-1.0; 4], [-2.0; 4], [-3.0; 4]);
        set_flags_of(e, &rig, &[root_flags, 1]);
        rig
    }
    const IDENTITY: Vec4 = [0.0, 0.0, 0.0, 1.0];
    fn put_transform(e: &mut Engine, base: u32, translation: Vec4, rotation: Vec4, scale: Vec4) {
        store_vec(e, base, translation);
        store_vec(e, base + 0x10, rotation);
        store_vec(e, base + 0x20, scale);
    }
    #[test]
    fn copying_transforms_in_marks_the_other_space_stale() {
        Diff::new(entry!(
            0x00cd_9f60,
            state_ops::hkapose::copying_transforms_in_marks_the_other_space_stale(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
            e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log: Log = Rc::default();
            let l = Rc::clone(&log);
            e.register_double(QUATERNION_SET_MUL, move |e, a| {
                l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                store_vec(e, a[0], add4(p, q));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                Ret {
                    eax: CHANGED_ANSWER,
                    ..Ret::default()
                }
            });
            let _log = log;
            let rig = make_rig(e, &[NO_PARENT, 0, 1], &[0; 3], 0, [1, 0]);
            let data = e.mem.alloc(0x90);
            for k in 0..0x24u32 {
                e.mem.set_u32(data + 4 * k, 0x100 + k);
            }
            let source = e.mem.alloc(4);
            e.mem.set_u32(source, data);
            set_flags_of(e, &rig, &[7, 7, 7]);
            e.call(0x00cd_9f10, &args![rig.pose, source]);
            assert_eq!(e.mem.bytes(rig.local, 0x90), e.mem.bytes(data, 0x90));
            assert_eq!(flags_of(e, &rig, 3), [2, 2, 2]);
            assert_eq!(
                (e.mem.u8(rig.pose + 0x28), e.mem.u8(rig.pose + 0x29)),
                (0, 1)
            );
            args![rig.pose, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_local_space_accessors_sync_first() {
        Diff::new(entry!(0x00cd_b0a0, state_ops::hkapose::the_local_space_accessors_sync_first(Ptr) -> u32))

            .goes_by_address(&[0x00cd_a690,0x00cd_9fb0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
                store_vec(e, ONE_LANES, [1.0; 4]);
                store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
                store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
                e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
                e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, ALLOCATOR);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                let l = Rc::clone(&log);
                e.register_double(QUATERNION_SET_MUL, move |e, a| {
                    l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                    let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                    store_vec(e, a[0], add4(p, q));
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(MEM_COPY, move |e, a| {
                    l.borrow_mut().push((MEM_COPY, a.to_vec()));
                    let data = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &data);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    regrow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                    l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                    Ret {
                        eax: CHANGED_ANSWER,
                        ..Ret::default()
                    }
                });
                let _ = log;
                let rig = local_rig(e, 1);
                let answer = e.call(0x00cd_b290, &args![rig.pose]).u32();
                assert_eq!(answer, rig.pose + 4);
                assert_eq!(flags_of(e, &rig, 2), [0, 0]);
                assert_eq!(e.mem.u8(rig.pose + 0x29), 1);

                e.map(0x0100_0000, 0x0030_0000);
                store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
                store_vec(e, ONE_LANES, [1.0; 4]);
                store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
                store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
                e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
                e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, ALLOCATOR);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                let l = Rc::clone(&log);
                e.register_double(QUATERNION_SET_MUL, move |e, a| {
                    l.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
                    let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
                    store_vec(e, a[0], add4(p, q));
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(MEM_COPY, move |e, a| {
                    l.borrow_mut().push((MEM_COPY, a.to_vec()));
                    let data = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &data);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    regrow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
                    l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
                    Ret {
                        eax: CHANGED_ANSWER,
                        ..Ret::default()
                    }
                });
                let _ = log;
                let rig = local_rig(e, 1);
                args![rig.pose].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmalleableconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    const SLOT_DOUBLE: u32 = 0x0900_0011;
    fn log_calls(e: &mut Engine, addr: u32, log: &Log, tag: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            sink.borrow_mut().push(row);
            Ret::default()
        });
    }
    fn malleable(e: &mut Engine, wrapped: u32) -> u32 {
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, wrapped);
        this
    }
    fn wrapped_with_slot(e: &mut Engine, slot: u32) -> u32 {
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + slot, SLOT_DOUBLE);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }
    #[test]
    fn hkp_malleable_constraint_data_is_valid() {
        Diff::new(entry!(0x00cd_f690, state_ops::hkpmalleableconstraintdata::hkp_malleable_constraint_data_is_valid(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Log = Rc::default();
                log_calls(e, SLOT_DOUBLE, &log, 0);
                let wrapped = wrapped_with_slot(e, 0x24);
                let vtable = e.mem.u32(wrapped);
                e.mem.set_u32(vtable + 0x1c, SLOT_DOUBLE);
                let this = malleable(e, wrapped);
                e.call(0x00cdf650, &args![this, 7u32, 8u32]);
                args![this, 0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkaragdollinstance {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const POSE_FROM_CURRENT_BODIES: u32 = 0x00ce_18d0;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    fn bits(v: Vec4) -> Vec<u32> {
        v.iter().map(|lane| lane.to_bits()).collect()
    }
    fn exe_constants(e: &mut Engine) {
        store_vec(e, 0x010c_71e0, [-0.5; 4]);
        store_vec(e, 0x010c_71b0, [0.0, 0.0, 0.0, 1.0]);
        e.mem.set_f32(0x0101_2068, 0.5);
        store_vec(e, 0x010c_7170, [1.0; 4]);
        store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
        store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
        store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
        e.mem.set_f32(0x0101_7d00, 0.001);
        store_bits(e, 0x0101_7d10, [0x7fff_ffff; 4]);
        store_vec(e, 0x0126_7e30, [0.0; 4]);
        e.mem.set_f32(0x0104_da4c, 0.0001);
    }
    fn make_rig(e: &mut Engine, bones: &[(u16, i32)], entity_count: u32, motion: u32) -> Rig {
        let count = bones.len() as u32;
        let instance = e.mem.alloc(0x40);
        let skeleton = e.mem.alloc(0x40);
        let parents = e.mem.alloc(2 * count);
        let indices = e.mem.alloc(4 * count);
        let reference = e.mem.alloc(0x30 * count);
        for (k, (parent, body)) in bones.iter().enumerate() {
            let k = k as u32;
            e.mem.set_u16(parents + 2 * k, *parent);
            e.mem.set_i32(indices + 4 * k, *body);
            let unit = 10f32.powi(k as i32);
            let at = reference + 0x30 * k;
            store_vec(e, at, [unit, 2.0 * unit, 3.0 * unit, 0.0]);
            store_vec(e, at + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, at + 0x20, [k as f32 + 1.0; 4]);
        }
        let data = e.mem.alloc(4 * entity_count.max(1));

        for k in 0..entity_count {
            let entity = e.mem.alloc(0x200);
            e.mem.set_u32(entity + 0xe0, motion);
            e.mem.set_u32(data + 4 * k, entity);
        }
        e.mem.set_u32(skeleton + 0xc, parents);
        e.mem.set_u32(skeleton + 0x1c, count);
        e.mem.set_u32(skeleton + 0x24, reference);
        e.mem.set_u32(instance + 8, data);
        e.mem.set_u32(instance + 0xc, entity_count);
        e.mem.set_u32(instance + 0x20, indices);
        e.mem.set_u32(instance + 0x24, count);
        e.mem.set_u32(instance + 0x2c, skeleton);
        Rig { instance }
    }
    fn put_transform(e: &mut Engine, at: u32, t: Vec4, q: Vec4, s: Vec4) {
        store_vec(e, at, t);
        store_vec(e, at + 0x10, q);
        store_vec(e, at + 0x20, s);
    }
    struct Rig {
        instance: u32,
    }
    pub(crate) fn add4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }
    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hka_ragdoll_instance_get_pose_model_space() {
        Diff::new(entry!(
            0x00ce_18f0,
            state_ops::hkaragdollinstance::hka_ragdoll_instance_get_pose_model_space(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00ce_18d0, 0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            exe_constants(e);
            let rig = make_rig(e, &[(0xffff, -1), (0, -1)], 0, 0);
            let out = e.mem.alloc(0x60);
            e.register_double(POSE_FROM_CURRENT_BODIES, move |e, a| {
                assert_eq!(a[1], out);
                put_transform(
                    e,
                    out,
                    [1.0, 2.0, 3.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [2.0, 2.0, 2.0, 1.0],
                );
                put_transform(
                    e,
                    out + 0x30,
                    [4.0, 5.0, 6.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [4.0, 4.0, 4.0, 1.0],
                );
                Ret::default()
            });
            type TransformCalls = Rc<RefCell<Vec<(Vec<u32>, Vec<u32>)>>>;
            let seen: TransformCalls = Rc::default();
            let s = Rc::clone(&seen);
            e.register_double(QUATERNION_SET_MUL, move |e, a| {
                s.borrow_mut().push((a.to_vec(), bits(load_vec(e, a[1]))));
                let sum = add4(load_vec(e, a[1]), load_vec(e, a[2]));
                store_vec(e, a[0], sum);
                Ret::default()
            });
            let transform = e.mem.alloc(0x30);
            put_transform(
                e,
                transform,
                [10.0, 20.0, 30.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
                [2.0, 4.0, 8.0, 1.0],
            );
            args![rig.instance, out, transform].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkaskeletonmapper {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const ALIGNED_TOLERANCE: u32 = 0x0101_3ea4;
    const HALF_LANES: u32 = 0x010c_71d0;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const THREE_LANES: u32 = 0x010c_71c0;

    fn add_quaternions(e: &mut Engine) {
        e.register_double(QUATERNION_SET_MUL, |e, a| {
            let sum = add4(load_vec(e, a[1]), load_vec(e, a[2]));
            store_vec(e, a[0], sum);
            Ret::default()
        });
    }
    fn pose(e: &mut Engine, transforms: &[Transform]) -> u32 {
        let at = e.mem.alloc(0x30 * transforms.len().max(1) as u32);
        for (k, transform) in transforms.iter().enumerate() {
            put_transform(e, at + 0x30 * k as u32, *transform);
        }
        at
    }
    type Transform = [Vec4; 3];
    fn at(translation: Vec4, scale: f32) -> Transform {
        [translation, IDENTITY, [scale; 4]]
    }
    fn put_transform(e: &mut Engine, at: u32, transform: Transform) {
        for (k, v) in transform.into_iter().enumerate() {
            store_vec(e, at + 0x10 * k as u32, v);
        }
    }
    const IDENTITY: Vec4 = [0.0, 0.0, 0.0, 1.0];
    pub(crate) fn add4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }
    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const PLACE_POSE: u32 = 0x00ce_2d10;
    fn log_calls(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn get_transform(e: &Engine, at: u32) -> Transform {
        std::array::from_fn(|k| load_vec(e, at + 0x10 * k as u32))
    }
    fn heap(e: &mut Engine, log: &Log) -> (u32, u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SIZED_ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let arena = e.mem.alloc(0x1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, arena);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(SIZED_ALLOCATE_DOUBLE, move |e, a| {
            let size = e.mem.u32(a[1]);
            l.borrow_mut()
                .push((SIZED_ALLOCATE_DOUBLE, vec![a[0], size]));
            let rounded = (size + 15) & !15;
            e.mem.set_u32(a[1], rounded);
            Ret {
                eax: e.mem.alloc(rounded),
                ..Ret::default()
            }
        });
        log_calls(e, log, FREE_DOUBLE);
        (router, arena)
    }
    const FREE_DOUBLE: u32 = 0x0900_0010;
    const SIZED_ALLOCATE_DOUBLE: u32 = 0x0900_000c;
    const NOT_OWNED: u32 = 0x8000_0000;
    const PLACE_BONE: u32 = 0x00ce_2ca0;
    fn mapper(e: &mut Engine, skeleton_a: u32, skeleton_b: u32) -> u32 {
        let me = e.mem.alloc(0x80);
        e.mem.set_u32(me + 0x10, skeleton_a);
        e.mem.set_u32(me + 0x14, skeleton_b);
        for field in [0x20, 0x2c, 0x38] {
            e.mem.set_u32(me + field, NOT_OWNED);
        }
        e.mem.set_u32(me + 0x74, 0x1234);
        me
    }
    fn profile_stream(e: &mut Engine) -> (u32, u32) {
        let buffer = e.mem.alloc(0x400);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 4, buffer);
        e.mem.set_u32(stream + 0xc, buffer);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (buffer, stream)
    }
    fn put_simple(e: &mut Engine, me: u32, entries: &[(i16, i16, Transform)]) {
        let data = e.mem.alloc(0x40 * entries.len().max(1) as u32);
        for (k, (a, b, transform)) in entries.iter().enumerate() {
            let at = data + 0x40 * k as u32;
            e.mem.set_u16(at, *a as u16);
            e.mem.set_u16(at + 2, *b as u16);
            put_transform(e, at + 0x10, *transform);
        }
        e.mem.set_u32(me + 0x18, data);
        e.mem.set_u32(me + 0x1c, entries.len() as u32);
        e.mem.set_u32(me + 0x20, entries.len() as u32);
    }
    fn skeleton(e: &mut Engine, parents: &[u16], locked: &[u8]) -> u32 {
        let at = e.mem.alloc(0x30);
        let list = words16(e, parents);
        e.mem.set_u32(at + 0xc, list);
        let bones = e.mem.alloc(8 * parents.len().max(1) as u32);
        for (k, flag) in locked.iter().enumerate() {
            e.mem.set_u8(bones + 8 * k as u32 + 4, *flag);
        }
        e.mem.set_u32(at + 0x18, bones);
        e.mem.set_u32(at + 0x1c, parents.len() as u32);
        at
    }
    fn words16(e: &mut Engine, values: &[u16]) -> u32 {
        let at = e.mem.alloc(2 * values.len().max(1) as u32);
        for (k, value) in values.iter().enumerate() {
            e.mem.set_u16(at + 2 * k as u32, *value);
        }
        at
    }
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const GET_BONE_CHAIN: u32 = 0x00cd_e3d0;
    fn array_doubles(e: &mut Engine, log: &Log) {
        let l = Rc::clone(log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            grow(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
    }
    fn chain_double(e: &mut Engine, log: &Log) {
        let l = Rc::clone(log);
        e.register_double(GET_BONE_CHAIN, move |e, a| {
            let (flag, skeleton, first, last, array) = (a[0], a[1], a[2] as u16, a[3] as u16, a[4]);
            l.borrow_mut().push((
                GET_BONE_CHAIN,
                vec![skeleton, a[2], a[3], e.mem.u32(array), e.mem.u32(array + 8)],
            ));
            let parents = e.mem.u32(skeleton + 0xc);
            let mut chain = Vec::new();
            let mut current = last;
            while (current as i16) > 0 && current != first {
                chain.insert(0, current);
                current = e.mem.u16(parents + 2 * u32::from(current));
            }
            chain.insert(0, first);
            let count = chain.len() as u32;
            if e.mem.u32(array + 8) & CAPACITY_MASK < count {
                let data = e.mem.alloc(2 * count);
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, count);
            }
            let data = e.mem.u32(array);
            for (k, bone) in chain.iter().enumerate() {
                e.mem.set_u16(data + 2 * k as u32, *bone);
            }
            e.mem.set_u32(array + 4, count);
            e.mem.set_u8(flag, u8::from((current as i16) >= 0));
            Ret {
                eax: flag,
                ..Ret::default()
            }
        });
    }
    fn empty_array(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 8, NOT_OWNED);
        array
    }
    fn put_chains(e: &mut Engine, me: u32, entries: &[([u16; 4], Transform, Transform)]) {
        let data = e.mem.alloc(0x70 * entries.len().max(1) as u32);
        for (k, (bones, start, end)) in entries.iter().enumerate() {
            let at = data + 0x70 * k as u32;
            for (n, bone) in bones.iter().enumerate() {
                e.mem.set_u16(at + 2 * n as u32, *bone);
            }
            put_transform(e, at + 0x10, *start);
            put_transform(e, at + 0x40, *end);
        }
        e.mem.set_u32(me + 0x24, data);
        e.mem.set_u32(me + 0x28, entries.len() as u32);
        e.mem.set_u32(me + 0x2c, entries.len() as u32);
    }
    fn grow(e: &mut Engine, array: u32, capacity: u32, size: u32) {
        let new = e.mem.alloc(capacity * size);
        let old = e.mem.u32(array);
        for k in 0..e.mem.u32(array + 4) * size {
            let byte = e.mem.u8(old + k);
            e.mem.set_u8(new + k, byte);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }
    const ASSIGN_DATA: u32 = 0x00ce_4ae0;
    const DATA_CONSTRUCTOR: u32 = 0x00ce_5310;
    #[test]
    fn a_bone_is_placed_on_the_translation_of_the_other_with_the_scale_of_the_other() {
        Diff::new(entry!(0x00ce_2ca0, state_ops::hkaskeletonmapper::a_bone_is_placed_on_the_translation_of_the_other_with_the_scale_of_the_other(u32, Ptr, Ptr, Ptr)))

            .goes_by_address(&[0x00c6_6320]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                store_vec(e, 0x010c_71e0, [-0.5; 4]);
                store_vec(e, THREE_LANES, [3.0; 4]);
                store_vec(e, HALF_LANES, [0.5; 4]);
                store_vec(e, 0x010c_7170, [1.0; 4]);
                store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
                store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
                e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

                add_quaternions(e);
                let a = pose(
                    e,
                    &[[
                        [10.0, 20.0, 30.0, 40.0],
                        [1.0, 2.0, 3.0, 4.0],
                        [2.0, 3.0, 4.0, 1.0],
                    ]],
                );
                let b = pose(
                    e,
                    &[[
                        [1.0, 2.0, 3.0, 4.0],
                        [5.0, 6.0, 7.0, 8.0],
                        [9.0, 9.0, 9.0, 9.0],
                    ]],
                );
                let out = pose(e, &[[[0.0; 4]; 3]]);
                args![0xdead_beefu32, out, a, b].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn without_parents_every_transform_is_put_on_the_one_of_the_same_index() {
        Diff::new(entry!(0x00ce_2d10, state_ops::hkaskeletonmapper::without_parents_every_transform_is_put_on_the_one_of_the_same_index(Ptr, Ptr, Ptr, i32, Ptr)))

            .goes_by_address(&[0x00c6_6320]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                store_vec(e, 0x010c_71e0, [-0.5; 4]);
                store_vec(e, THREE_LANES, [3.0; 4]);
                store_vec(e, HALF_LANES, [0.5; 4]);
                store_vec(e, 0x010c_7170, [1.0; 4]);
                store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
                store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
                e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

                add_quaternions(e);
                let a = pose(
                    e,
                    &[
                        at([1.0, 2.0, 3.0, 4.0], 2.0),
                        at([10.0, 20.0, 30.0, 40.0], 3.0),
                    ],
                );
                let b = pose(
                    e,
                    &[at([5.0, 6.0, 7.0, 8.0], 4.0), at([1.0, 1.0, 1.0, 1.0], 2.0)],
                );
                let out = pose(e, &[[[0.0; 4]; 3]; 2]);
                args![a, b, 0u32, 2i32, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_thunk_calls_the_placing_routine_with_the_same_arguments() {
        Diff::new(entry!(0x00ce_2f30, state_ops::hkaskeletonmapper::the_thunk_calls_the_placing_routine_with_the_same_arguments(Ptr, Ptr, Ptr, i32, Ptr)))

            .goes_by_address(&[0x00ce_2d10]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                store_vec(e, 0x010c_71e0, [-0.5; 4]);
                store_vec(e, THREE_LANES, [3.0; 4]);
                store_vec(e, HALF_LANES, [0.5; 4]);
                store_vec(e, 0x010c_7170, [1.0; 4]);
                store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
                store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
                e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

                let log = new_log();
                log_calls(e, &log, PLACE_POSE);
                args![1u32, 2u32, 3u32, 4i32, 5u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_inverse_variant_builds_the_inverses_in_the_arena_and_gives_it_back() {
        Diff::new(entry!(0x00ce_2f40, state_ops::hkaskeletonmapper::the_inverse_variant_builds_the_inverses_in_the_arena_and_gives_it_back(Ptr, Ptr, Ptr, i32, Ptr)))

            .goes_by_address(&[0x00c8_5750,0x00ce_2d10]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                store_vec(e, 0x010c_71e0, [-0.5; 4]);
                store_vec(e, THREE_LANES, [3.0; 4]);
                store_vec(e, HALF_LANES, [0.5; 4]);
                store_vec(e, 0x010c_7170, [1.0; 4]);
                store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
                store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
                e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

                let log = new_log();
                let (router, _arena) = heap(e, &log);
                let calls = Rc::new(RefCell::new(Vec::new()));
                let cursors = Rc::new(RefCell::new(Vec::new()));
                let inverses = Rc::new(RefCell::new(Vec::new()));
                let (c, k, i) = (Rc::clone(&calls), Rc::clone(&cursors), Rc::clone(&inverses));
                e.register_double(PLACE_POSE, move |e, a| {
                    c.borrow_mut().push(a.to_vec());
                    k.borrow_mut().push(e.mem.u32(router));
                    for index in 0..2 {
                        i.borrow_mut().push(get_transform(e, a[1] + 0x30 * index));
                    }
                    Ret::default()
                });
                let b = pose(
                    e,
                    &[
                        [[1.0, 2.0, 3.0, 4.0], IDENTITY, [2.0, 4.0, 8.0, 3.0]],
                        at([0.0; 4], 1.0),
                    ],
                );
                args![0x111u32, b, 0x222u32, 2i32, 0x333u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_skeleton_mapper_map_pose_local_space() {
        Diff::new(entry!(
            0x00ce_3090,
            state_ops::hkaskeletonmapper::hka_skeleton_mapper_map_pose_local_space(
                Ptr, Ptr, Ptr, Ptr, Ptr, u8
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00ce_2ca0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            store_vec(e, 0x010c_71e0, [-0.5; 4]);
            store_vec(e, THREE_LANES, [3.0; 4]);
            store_vec(e, HALF_LANES, [0.5; 4]);
            store_vec(e, 0x010c_7170, [1.0; 4]);
            store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
            store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
            e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

            let log = new_log();
            let (_router, _arena) = heap(e, &log);
            let (_buffer, _stream) = profile_stream(e);
            log_calls(e, &log, PLACE_BONE);
            let a = skeleton(e, &[0xffff, 0], &[0, 0]);
            let b = skeleton(e, &[0xffff, 0], &[0, 0]);
            let me = mapper(e, a, b);
            put_simple(
                e,
                me,
                &[(0, 1, at([1.0; 4], 1.0)), (1, 0, at([2.0; 4], 1.0))],
            );
            let pose_a = pose(e, &[at([0.0; 4], 1.0); 2]);
            let pose_b = pose(e, &[at([0.0; 4], 1.0); 2]);
            args![me, pose_a, pose_b, 0u32, 0u32, 0u8].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_skeleton_mapper_initialize_binding_maps() {
        Diff::new(entry!(
            0x00ce_35f0,
            state_ops::hkaskeletonmapper::hka_skeleton_mapper_initialize_binding_maps(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00c9_0940, 0x00cd_e3d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            store_vec(e, 0x010c_71e0, [-0.5; 4]);
            store_vec(e, THREE_LANES, [3.0; 4]);
            store_vec(e, HALF_LANES, [0.5; 4]);
            store_vec(e, 0x010c_7170, [1.0; 4]);
            store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
            store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
            e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

            let log = new_log();
            let (router, _) = heap(e, &log);
            let _allocator = e.mem.u32(router + 0x10);
            array_doubles(e, &log);
            chain_double(e, &log);
            let a = skeleton(e, &[0xffff, 0, 1, 2], &[0; 4]);
            let b = skeleton(e, &[0xffff, 0, 1], &[0; 3]);
            let me = mapper(e, a, b);
            put_simple(
                e,
                me,
                &[
                    (1, 1, at([0.0; 4], 1.0)),
                    (3, 2, at([0.0; 4], 1.0)),
                    (0, 0, at([0.0; 4], 1.0)),
                ],
            );
            put_chains(
                e,
                me,
                &[
                    ([0, 2, 0, 2], at([0.0; 4], 1.0), at([0.0; 4], 1.0)),
                    ([1, 3, 1, 2], at([0.0; 4], 1.0), at([0.0; 4], 1.0)),
                ],
            );

            let list = e.mem.alloc(0x20);
            let bones = words16(e, &[0, 1, 2]);
            e.mem.set_u32(list + 0x10, bones);
            e.mem.set_u32(list + 0x14, 3);
            let (slots_a, slots_b, bones_b) = (empty_array(e), empty_array(e), empty_array(e));
            args![me, list, slots_a, slots_b, bones_b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_constructor_sets_the_count_the_vtable_and_assigns_the_data() {
        Diff::new(entry!(0x00ce_4a20, state_ops::hkaskeletonmapper::the_constructor_sets_the_count_the_vtable_and_assigns_the_data(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00ce_5310]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                store_vec(e, 0x010c_71e0, [-0.5; 4]);
                store_vec(e, THREE_LANES, [3.0; 4]);
                store_vec(e, HALF_LANES, [0.5; 4]);
                store_vec(e, 0x010c_7170, [1.0; 4]);
                store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
                store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
                e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

                let log = new_log();
                log_calls(e, &log, DATA_CONSTRUCTOR);
                log_calls(e, &log, ASSIGN_DATA);
                let this = e.mem.alloc(0x80);
                let source = e.mem.alloc(0x70);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn a_chain_mapping_is_copied_except_the_dwords_at_eight() {
        Diff::new(entry!(0x00ce_4a50, state_ops::hkaskeletonmapper::a_chain_mapping_is_copied_except_the_dwords_at_eight(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                store_vec(e, 0x010c_71e0, [-0.5; 4]);
                store_vec(e, THREE_LANES, [3.0; 4]);
                store_vec(e, HALF_LANES, [0.5; 4]);
                store_vec(e, 0x010c_7170, [1.0; 4]);
                store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
                store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
                e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

                let to = e.mem.alloc(0x80);
                let from = e.mem.alloc(0x80);
                for k in 0..0x80 {
                    e.mem.set_u8(to + k, 0xaa);
                    e.mem.set_u8(from + k, k as u8);
                }
                args![to, from].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkpositionconstraintmotor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use engine_typed::havok::state_ops::layouts::BhkPositionConstraintMotor;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_READ: u32 = 0x00d8_6100;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn stream_fixture(e: &mut Engine, read: u32, write: u32) -> (u32, u32) {
        let stream = e.mem.alloc(0x260);
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u32(io + 4, 10);
        e.mem.set_u32(io + 8, read);
        e.mem.set_u32(io + 0xc, write);
        (stream, io)
    }
    const BASE_WRITE: u32 = 0x00d8_6160;
    #[test]
    fn the_reader_reads_the_four_words_through_the_input_object() {
        Diff::new(entry!(0x00cf_41c0, state_ops::bhkpositionconstraintmotor::the_reader_reads_the_four_words_through_the_input_object(Ptr<BhkPositionConstraintMotor>, Ptr)))

            .goes_by_address(&[0x00d8_6100]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(BASE_READ, |_, _| Ret::default());

                let counter = Rc::new(RefCell::new(0u32));
                let calls = counter.clone();
                e.register_double(0x7000_0008, move |e, a| {
                    let mut count = calls.borrow_mut();
                    *count += 1;

                    assert_eq!(e.mem.u32(a[3]), 4);
                    e.mem.set_u32(a[1], 0x1000 + *count);
                    ret(4)
                });
                let (stream, _io) = stream_fixture(e, 0x7000_0008, 0x7000_000c);
                let this = e.new_object::<BhkPositionConstraintMotor>();
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_writer_writes_the_four_words_through_the_output_object() {
        Diff::new(entry!(0x00cf_4260, state_ops::bhkpositionconstraintmotor::the_writer_writes_the_four_words_through_the_output_object(Ptr<BhkPositionConstraintMotor>, Ptr)))

            .goes_by_address(&[0x00d8_6160]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(BASE_WRITE, |_, _| Ret::default());
                let written = Rc::new(RefCell::new(Vec::new()));
                let sink = written.clone();
                e.register_double(0x7000_000c, move |e, a| {
                    assert_eq!(e.mem.u32(a[3]), 4);
                    sink.borrow_mut().push(e.mem.u32(a[1]));

                    ret(if sink.borrow().len() == 3 { 2 } else { 4 })
                });
                let (stream, _io) = stream_fixture(e, 0x7000_0008, 0x7000_000c);
                let this = e.new_object::<BhkPositionConstraintMotor>();
                e.set(this, BhkPositionConstraintMotor::firstWord, 11);
                e.set(this, BhkPositionConstraintMotor::secondWord, 22);
                e.set(this, BhkPositionConstraintMotor::thirdWord, 33);
                e.set(this, BhkPositionConstraintMotor::fourthWord, 44);
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkspringdamperconstraintmotor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use engine_typed::havok::state_ops::layouts::BhkSpringDamperConstraintMotor;
    const BASE_READ: u32 = 0x00d8_6100;
    const READ_FILE: u32 = 0x7000_0008;
    fn stream_fixture(e: &mut Engine) -> (u32, u32) {
        let stream = e.mem.alloc(0x260);
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u32(io + 4, 10);
        e.mem.set_u32(io + 8, READ_FILE);
        e.mem.set_u32(io + 0xc, WRITE_FILE);
        (stream, io)
    }
    const WRITE_FILE: u32 = 0x7000_000c;
    const BASE_WRITE: u32 = 0x00d8_6160;
    #[test]
    fn reads_the_two_words_through_the_input_object() {
        Diff::new(entry!(0x00cf_4600, state_ops::bhkspringdamperconstraintmotor::reads_the_two_words_through_the_input_object(Ptr<BhkSpringDamperConstraintMotor>, Ptr)))

            .goes_by_address(&[0x00d8_6100]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(BASE_READ, |_, _| Ret::default());
                let mut reads_so_far = 0u32;
                e.register_double(READ_FILE, move |e, a| {
                    assert_eq!(e.mem.u32(a[3]), 4);
                    reads_so_far += 1;
                    e.mem.set_u32(a[1], 0x1000 + reads_so_far);
                    4u32.into_ret()
                });
                let (stream, _io) = stream_fixture(e);
                let this = e.new_object::<BhkSpringDamperConstraintMotor>();
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn writes_the_two_words_through_the_output_object() {
        Diff::new(entry!(0x00cf_4670, state_ops::bhkspringdamperconstraintmotor::writes_the_two_words_through_the_output_object(Ptr<BhkSpringDamperConstraintMotor>, Ptr)))

            .goes_by_address(&[0x00d8_6160]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(BASE_WRITE, |_, _| Ret::default());
                let mut writes_so_far = 0u32;
                e.register_double(WRITE_FILE, move |e, a| {
                    assert_eq!(e.mem.u32(a[3]), 4);
                    writes_so_far += 1;

                    (if writes_so_far == 2 { 2u32 } else { 4 }).into_ret()
                });
                let (stream, _io) = stream_fixture(e);
                let this = e.new_object::<BhkSpringDamperConstraintMotor>();
                e.set(this, BhkSpringDamperConstraintMotor::firstWord, 11);
                e.set(this, BhkSpringDamperConstraintMotor::secondWord, 22);
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_90_cast_ray_with_collector_builds_the_body_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const CHILD_DOUBLE: u32 = 0x0900_0200;
    fn list_shape(e: &mut Engine, count: u32, slot: u32) -> (u32, Vec<u32>) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + slot, CHILD_DOUBLE);
        let data = e.mem.alloc(16 * count.max(1));
        let shape = e.mem.alloc(0x80);
        e.mem.set_u32(shape + 0x18, data);
        e.mem.set_u32(shape + 0x1c, count);
        let mut children = Vec::new();
        for i in 0..count {
            let child = e.mem.alloc(0x10);
            e.mem.set_u32(child, vtable);
            e.mem.set_u32(data + 16 * i, child);
            e.mem.set_u32(data + 16 * i + 4, 0x100 + i);
            children.push(child);
        }
        (shape, children)
    }
    #[test]
    fn cast_ray_with_collector_builds_the_body_record() {
        Diff::new(entry!(0x00cf_52c0, state_ops::support_90_cast_ray_with_collector_builds_the_body_record::cast_ray_with_collector_builds_the_body_record(Ptr, Ptr, Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                let stream = e.mem.alloc(0x100);

                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x20);
                e.mem.set_u32(PROFILE_SLOT, 2);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });

                let (shape, _children) = list_shape(e, 3, 0x24);
                e.mem.set_u32(shape + 0x50, 0b110);
                let records = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&records);
                e.register_double(CHILD_DOUBLE, move |e, a| {
                    let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
                    log.borrow_mut().push((a[0], a[1], a[3], record));
                    Ret::default()
                });
                let input = e.mem.alloc(0x30);
                let body = e.mem.alloc(0x10);
                e.mem.set_u32(body + 8, 0x77);

                let frame = e.next_stack_local(0x34);
                let seen = Rc::clone(&records);
                e.register_double(CHILD_DOUBLE, move |e, a| {
                    assert_eq!(a[2], frame + 0x14);
                    let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
                    seen.borrow_mut().push((a[0], a[1], a[3], record));
                    Ret::default()
                });
                args![shape, input, body, 0x5555u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpcollidable {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    type Log = Rc<RefCell<Vec<(&'static str, u32, u32)>>>;
    #[test]
    fn hkp_collidable_bounding_volume_data_allocate() {
        Diff::new(entry!(
            0x00d0_1ae0,
            state_ops::hkpcollidable::hkp_collidable_bounding_volume_data_allocate(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(0x0900_0004, move |e, a| {
                sink.borrow_mut().push(("allocate", a[1], 0));
                Ret {
                    eax: e.mem.alloc(a[1].max(1)),
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(0x0900_0008, move |_, a| {
                sink.borrow_mut().push(("free", a[1], a[2]));
                Ret::default()
            });
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, 0x0900_0004);
            e.mem.set_u32(vtable + 8, 0x0900_0008);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let _log = log;
            let this = e.mem.alloc(0x40);
            args![this, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmultithreadedsimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const SIM_CONFIG: u32 = 0xb4;
    #[test]
    fn get_multithread_config() {
        Diff::new(entry!(
            0x00d0_21e0,
            state_ops::hkpmultithreadedsimulation::get_multithread_config(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let sim = e.mem.alloc(0x100);
            let config = e.mem.alloc(4);
            e.mem.set_u32(config, 0x1234_5678);
            e.call(0x00d0_21f0, &args![sim, config, 0xdeadu32]);
            assert_eq!(e.mem.u32(sim + SIM_CONFIG), 0x1234_5678);
            let out = e.mem.alloc(4);
            e.mem.set_u32(sim + SIM_CONFIG, 0x9abc_def0);
            args![sim, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_91_grow_moves_the_elements_and_frees_an_owned_block {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00ec_44d0;
    type Frees = Rc<RefCell<Vec<(u32, u32)>>>;
    fn array(e: &mut Engine, size: u16, capacity_word: u16, element: u32) -> (u32, u32) {
        let header = e.mem.alloc(8);
        let data = e.mem.alloc(0x40 * element);
        for i in 0..u32::from(size) * element {
            e.mem.set_u8(data + i, (i % 251) as u8 + 1);
        }
        e.mem.set_u32(header, data);
        e.mem.set_u16(header + 4, size);
        e.mem.set_u16(header + 6, capacity_word);
        (header, data)
    }
    #[test]
    fn grow_moves_the_elements_and_frees_an_owned_block() {
        Diff::new(entry!(0x00d0_6c30, state_ops::support_91_grow_moves_the_elements_and_frees_an_owned_block::grow_moves_the_elements_and_frees_an_owned_block(Ptr, u32, u32)))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let frees: Frees = Rc::new(RefCell::new(Vec::new()));
                let allocations = Rc::new(RefCell::new(Vec::new()));
                let sizes = Rc::clone(&allocations);
                e.register_double(0x0900_0004, move |e, a| {
                    sizes.borrow_mut().push(a[1]);
                    Ret {
                        eax: e.mem.alloc(a[1].max(4)),
                        ..Ret::default()
                    }
                });
                let freed = Rc::clone(&frees);
                e.register_double(0x0900_0008, move |_, a| {
                    freed.borrow_mut().push((a[1], a[2]));
                    Ret::default()
                });
                e.register(MEM_COPY, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, 0x0900_0004);
                e.mem.set_u32(vtable + 8, 0x0900_0008);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let (_frees, _allocations) = (frees, allocations);
                let (header, data) = array(e, 3, 0x4005, 0x30);
                let _before = e.mem.bytes(data, 3 * 0x30);
                args![header, 10u32, 0x30u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpsimulationisland {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_CONSTRAINT_TO_CRITICAL_LOCKED_ISLAND: u32 = 0x00cb_3c80;
    const REMOVE_CONSTRAINT_FROM_CRITICAL_LOCKED_ISLAND: u32 = 0x00cb_3da0;
    fn log_calls(e: &mut Engine, address: u32, log: &EventLog) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret::default()
        });
    }
    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hkp_simulation_island_remove_constraint_from_critical_locked_island() {
        Diff::new(entry!(0x00d0_70e0, state_ops::hkpsimulationisland::hkp_simulation_island_remove_constraint_from_critical_locked_island(Ptr, Ptr)))

            .goes_by_address(&[0x00cb_3da0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log = new_log();
                log_calls(e, ADD_CONSTRAINT_TO_CRITICAL_LOCKED_ISLAND, &log);
                log_calls(e, REMOVE_CONSTRAINT_FROM_CRITICAL_LOCKED_ISLAND, &log);
                let constraint = e.mem.alloc(0x40);
                let owner = e.mem.alloc(0x10);
                e.mem.set_u32(constraint + 0x14, owner);
                e.mem.set_u32(owner + 8, 0x7700);
                e.call(0x00d0_70c0, &args![0x1234u32, constraint]);
                args![0x1234u32, constraint].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpcharactermotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops::layouts::HkpCharacterMotion;
    use engine_typed::havok::{state_ops, HAVOK};
    const ANGULAR_VELOCITY: u32 = 0xe0;
    const CENTER_OF_MASS: u32 = 0x60;
    const INERTIA_AND_MASS_INV: u32 = 0xc0;
    const LINEAR_VELOCITY: u32 = 0xd0;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    fn diagonal_matrix(value: f32) -> [f32; 12] {
        let mut expected = [0.0; 12];
        for index in [0, 5, 10] {
            expected[index] = value;
        }
        expected
    }
    fn motion(e: &mut Engine) -> Ptr<HkpCharacterMotion> {
        let this = e.new_object::<HkpCharacterMotion>();
        let me = this.addr();
        store_vec(e, me + CENTER_OF_MASS, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, me + INERTIA_AND_MASS_INV, [0.5, 0.25, 0.125, 2.0]);
        store_vec(e, me + LINEAR_VELOCITY, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, me + ANGULAR_VELOCITY, [0.5, 0.5, 0.5, 0.5]);
        this
    }
    fn read_matrix(e: &Engine, address: u32) -> [f32; 12] {
        std::array::from_fn(|index| e.mem.f32(address + 4 * index as u32))
    }
    #[test]
    fn hkp_character_motion_get_inertia_inv_local() {
        Diff::new(entry!(
            0x00d1_ee40,
            state_ops::hkpcharactermotion::hkp_character_motion_get_inertia_inv_local(
                Ptr<HkpCharacterMotion>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = motion(e);
            for address in [0x00d1ee40u32, 0x00d1ee80] {
                let out = e.mem.alloc(0x30);
                for index in 0..12 {
                    e.mem.set_f32(out + 4 * index, 9.0);
                }
                e.call(address, &args![this, out]);
                assert_eq!(read_matrix(e, out), diagonal_matrix(0.5));
            }

            e.mem
                .set_u32(this.addr() + INERTIA_AND_MASS_INV, 0x7f80_0001);
            let out = e.mem.alloc(0x30);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpsimpleshapephantom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const CAST_RECORD_EPSILON: u32 = 0x0104_da4c;
    const TOLERANCE_SCALE: u32 = 0x0101_1588;
    const FUNCTIONS: u32 = 0x0900_4000;
    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn phantom_scene(e: &mut Engine, log: &EventLog) -> (u32, u32, u32, [u32; 2]) {
        e.set_global(TOLERANCE_SCALE, 0.5f64);
        e.set_global(CAST_RECORD_EPSILON, 1.0e-7f32);
        let this = e.mem.alloc(0x180);
        let world = e.mem.alloc(0x100);
        let collision_input = e.mem.alloc(0x80);
        let dispatcher = e.mem.alloc(0xa00);
        e.mem.set_u32(this + 8, world);
        e.mem.set_u32(world + 0x78, collision_input);
        e.mem.set_u32(world + 0x80, dispatcher);
        e.mem.set_u32(collision_input, dispatcher);
        for (offset, word) in [
            (4u32, 0x11u32),
            (0xc, 0x13),
            (0x10, 0x14),
            (0x14, 0x15),
            (0x70, 0x77),
        ] {
            e.mem.set_u32(collision_input + offset, word);
        }
        e.mem.set_f32(collision_input + 8, 4.0);
        for lane in 0..4u32 {
            e.mem
                .set_f32(collision_input + 0x20 + 4 * lane, 1.0 + lane as f32);
            e.mem
                .set_f32(collision_input + 0x30 + 4 * lane, 5.0 + lane as f32);
            e.mem
                .set_f32(collision_input + 0x40 + 4 * lane, 9.0 + lane as f32);
        }

        let shape = e.mem.alloc(0x20);
        e.put_vtable(SHAPE_VTABLE, &[0, 0, 0, 0, 0, 0, 0, GET_AABB_DOUBLE]);
        e.mem.set_u32(shape, SHAPE_VTABLE);
        e.mem.set_u32(shape + 0xc, 1);
        e.mem.set_u32(this + 0x10, shape);
        let get_aabb_log = Rc::clone(log);
        e.register_double(GET_AABB_DOUBLE, move |e, a| {
            get_aabb_log
                .borrow_mut()
                .push(vec![GET_AABB_DOUBLE, a[0], a[1], a[2]]);
            store_vec(e, a[3], [-1.0, -1.0, -1.0, 0.0]);
            store_vec(e, a[3] + 0x10, [1.0, 1.0, 1.0, 0.0]);
            Ret::default()
        });

        let mut others = [0u32; 2];
        for (index, shape_type) in [2u32, 3].into_iter().enumerate() {
            let other_shape = e.mem.alloc(0x20);
            e.mem.set_u32(other_shape + 0xc, shape_type);
            let other = e.mem.alloc(0x20);
            e.mem.set_u32(other, other_shape);
            others[index] = other;
        }
        let array = pointer_array(e, &others);
        e.mem.set_u32(this + 0x160, array);
        e.mem.set_u32(this + 0x164, 2);

        e.mem.set_u8(dispatcher + 450, 1);
        e.mem.set_u8(dispatcher + 451, 2);
        for kind in 1..3u32 {
            for (slot, offset) in [(0u32, 0x9a4u32), (1, 0x9a8), (2, 0x9ac)] {
                let function = FUNCTIONS + kind * 0x10 + slot;
                e.mem.set_u32(dispatcher + kind * 20 + offset, function);
                log_calls(e, function, log, 0);
            }
        }
        (this, collision_input, dispatcher, others)
    }
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    const GET_AABB_DOUBLE: u32 = 0x0900_311c;
    const SHAPE_VTABLE: u32 = 0x0900_3100;
    fn log_calls(e: &mut Engine, address: u32, log: &EventLog, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let array = e.mem.alloc(4 * items.len() as u32 + 4);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *item);
        }
        array
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hkp_simple_shape_phantom_get_penetrations() {
        Diff::new(entry!(
            0x00d1_f520,
            state_ops::hkpsimpleshapephantom::hkp_simple_shape_phantom_get_penetrations(
                Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let (this, collision_input, _, others) = phantom_scene(e, &log);

            e.call(0x00d1_f4a0, &args![this, 0xc011u32, 0u32]);
            assert_eq!(
                *log.borrow(),
                vec![
                    vec![
                        FUNCTIONS + 0x21,
                        this + 0x10,
                        others[1],
                        collision_input,
                        0xc011
                    ],
                    vec![
                        FUNCTIONS + 0x11,
                        this + 0x10,
                        others[0],
                        collision_input,
                        0xc011
                    ],
                ]
            );
            log.borrow_mut().clear();

            let collector = e.mem.alloc(0x10);
            let stop = Rc::new(std::cell::Cell::new(1u8));
            for kind in 1..3u32 {
                let function = FUNCTIONS + kind * 0x10;
                let function_log = Rc::clone(&log);
                let stop = Rc::clone(&stop);
                e.register_double(function, move |e, a| {
                    function_log
                        .borrow_mut()
                        .push(vec![function, a[0], a[1], a[2], a[3]]);
                    e.mem.set_u8(a[3] + 4, stop.get());
                    Ret::default()
                });
            }
            args![this, collector, collision_input].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_inserts_in_the_middle_without_growing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BLOCK_COPY: u32 = 0x00d2_cb70;
    const SMALL_ARRAY_GROW: u32 = 0x00d0_6c30;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn inserts_in_the_middle_without_growing() {
        Diff::new(entry!(0x00d2_7ec0, state_ops::support_92_inserts_in_the_middle_without_growing::inserts_in_the_middle_without_growing(Ptr, u32, Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let size: u16 = 3;
                let capacity: u16 = 8;

                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let array = e.mem.alloc(8);
                let data = e.mem.alloc(u32::from(capacity) * 0x30);
                for i in 0..u32::from(size) {
                    e.mem.write(data + i * 0x30, &[i as u8 + 1; 0x30]);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u16(array + 4, size);
                e.mem.set_u16(array + 6, 0x8000 | capacity);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let grows = Rc::clone(&log);
                e.register_double(SMALL_ARRAY_GROW, move |e, a| {
                    grows.borrow_mut().push((SMALL_ARRAY_GROW, a.to_vec()));
                    let old = e.mem.u32(a[0]);
                    let used = u32::from(e.mem.u16(a[0] + 4)) * 0x30;
                    let block = e.mem.alloc(a[1] * 0x30);
                    let bytes = e.mem.bytes(old, used);
                    e.mem.write(block, &bytes);
                    e.mem.set_u32(a[0], block);
                    e.mem.set_u16(a[0] + 6, a[1] as u16);
                    Ret::default()
                });
                let copies = Rc::clone(&log);
                e.register_double(BLOCK_COPY, move |e, a| {
                    copies.borrow_mut().push((BLOCK_COPY, a.to_vec()));
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                let (array, _log) = (array, log);
                let source = e.mem.alloc(0x30);
                e.mem.write(source, &[9; 0x30]);
                args![array, 1u32, source, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkliquidaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const APPLY_SLOT: u32 = 0x58;
    const PREPARE_BODY: u32 = 0x00c9_c1d0;
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    #[test]
    fn hk_liquid_action_apply_action() {
        Diff::new(entry!(
            0x00d2_c960,
            state_ops::hkliquidaction::hk_liquid_action_apply_action(u32, u32)
        ))
        .goes_by_address(&[0x00c9_c1d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(PREPARE_BODY, nothing);
            e.register_double(0x0900_0058, |e, a| {
                let copy = a[3];
                assert_eq!(e.mem.f32(copy), 1.5);
                assert_eq!(e.mem.f32(copy + 12), 4.5);
                Ret::default()
            });
            let this = e.mem.alloc(0x40);
            let body = e.mem.alloc(0x200);
            let table = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x18, body);
            e.mem.set_u32(body + 0xe0, table);
            e.mem.set_u32(table + APPLY_SLOT, 0x0900_0058);
            e.mem.set_f32(body + 0x120, 1.5);
            e.mem.set_f32(body + 0x12c, 4.5);
            let info = e.mem.alloc(0x10);
            e.mem.set_u32(info + 8, 0x7f80_0001);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmoppagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BV_TREE_PROCESS_COLLISION: u32 = 0x00d3_02d0;
    const NORMAL_SIGN_MASK: u32 = 0x010c_4c00;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    const VCALL_THIS: u32 = 0x7777_0000;
    fn install_mask(e: &mut Engine) {
        for (lane, word) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(NORMAL_SIGN_MASK + 4 * lane as u32, word);
        }
    }
    #[test]
    fn hkp_symmetric_agent_linear_cast_mopp_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_1610,
            state_ops::hkpmoppagent::hkp_symmetric_agent_linear_cast_mopp_agent_process_collision(
                u32, u32, u32, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let before: f32 = 0.25;
            let after: f32 = 0.25;
            let counts: (u8, u8) = (2, 2);

            e.map(0x0100_0000, 0x0030_0000);

            install_mask(e);
            let log: Log = Rc::default();
            let output = e.mem.alloc(0x3100);
            let points = e.mem.alloc(0x100);
            e.mem.set_u32(output, points);
            e.mem.set_f32(output + 0x3030, before);
            for (lane, v) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                e.mem.set_f32(output + 0x3020 + 4 * lane as u32, v);
            }
            e.mem.set_u8(output + 0x304a, 0x12);
            e.mem.set_u8(output + 0x3048, counts.0);
            e.mem.set_u8(output + 0x3049, counts.1);
            for (i, word) in [0x1111u16, 0x2222, 0x3333, 0x4444].into_iter().enumerate() {
                e.mem.set_u16(output + 0x3040 + 2 * i as u32, word);
            }
            let sink = Rc::clone(&log);
            e.register_double(BV_TREE_PROCESS_COLLISION, move |e, a| {
                sink.borrow_mut().push(a.to_vec());
                let cursor = e.mem.u32(a[4]);
                for (lane, v) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                    e.mem.set_f32(cursor + 4 * lane as u32, v);
                }
                for (lane, v) in [0.5f32, 0.0, 0.0, 2.0].into_iter().enumerate() {
                    e.mem.set_f32(cursor + 0x10 + 4 * lane as u32, v);
                }
                for (lane, v) in [5.0f32, 5.0, 5.0, 5.0].into_iter().enumerate() {
                    e.mem.set_f32(cursor + 0x30 + 4 * lane as u32, v);
                }
                for (lane, v) in [0.0f32, 1.0, 0.0, -1.0].into_iter().enumerate() {
                    e.mem.set_f32(cursor + 0x40 + 4 * lane as u32, v);
                }
                e.mem.set_u32(a[4], cursor + 0x60);
                e.mem.set_f32(a[4] + 0x3030, after);
                Ret::default()
            });
            let (output, _points, _log) = (output, points, log);
            args![VCALL_THIS, 0xaau32, 0xbbu32, 0xccu32, output].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconvexlistagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn log_doubles(e: &mut Engine, doubles: &[(u32, u32)]) -> Calls {
        let log: Calls = Rc::new(RefCell::new(Vec::new()));
        for &(address, answer) in doubles {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: answer,
                    ..Ret::default()
                }
            });
        }
        log
    }
    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x40);
        for &(offset, target) in slots {
            e.mem.set_u32(table + offset, target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn cleanup() {
        Diff::new(entry!(0x00d3_3210, state_ops::hkpconvexlistagent3::cleanup(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let _log = log_doubles(
                    e,
                    &[
                        (0x0900_0010, 11),
                        (0x0900_0014, 12),
                        (0x0900_0018, 13),
                        (0x0900_0020, 14),
                        (0x0900_0024, 15),
                    ],
                );
                let inner = object_with(
                    e,
                    &[
                        (0x10, 0x0900_0010),
                        (0x14, 0x0900_0014),
                        (0x18, 0x0900_0018),
                        (0x20, 0x0900_0020),
                        (0x24, 0x0900_0024),
                    ],
                );
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0xc, inner);
                assert_eq!(e.call(0x00d3_3220, &args![this, 7u32]).u32(), 11);
                assert_eq!(e.call(0x00d3_3230, &args![this, 8u32, 9u32]).u32(), 12);
                assert_eq!(
                    e.call(0x00d3_3240, &args![this, 1u32, 2u32, 3u32, 4u32])
                        .u32(),
                    13
                );
                assert_eq!(e.call(0x00d3_3250, &args![this, 5u32, 6u32]).u32(), 14);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn remove_contact_point() {
        Diff::new(entry!(0x00d3_3230, state_ops::hkpconvexlistagent3::remove_contact_point(Ptr, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let _log = log_doubles(
                    e,
                    &[
                        (0x0900_0010, 11),
                        (0x0900_0014, 12),
                        (0x0900_0018, 13),
                        (0x0900_0020, 14),
                        (0x0900_0024, 15),
                    ],
                );
                let inner = object_with(
                    e,
                    &[
                        (0x10, 0x0900_0010),
                        (0x14, 0x0900_0014),
                        (0x18, 0x0900_0018),
                        (0x20, 0x0900_0020),
                        (0x24, 0x0900_0024),
                    ],
                );
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0xc, inner);
                assert_eq!(e.call(0x00d3_3220, &args![this, 7u32]).u32(), 11);
                args![this, 8u32, 9u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn remove_toi() {
        Diff::new(
            entry!(0x00d3_3250, state_ops::hkpconvexlistagent3::remove_toi(Ptr, u32, u32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _log = log_doubles(
                e,
                &[
                    (0x0900_0010, 11),
                    (0x0900_0014, 12),
                    (0x0900_0018, 13),
                    (0x0900_0020, 14),
                    (0x0900_0024, 15),
                ],
            );
            let inner = object_with(
                e,
                &[
                    (0x10, 0x0900_0010),
                    (0x14, 0x0900_0014),
                    (0x18, 0x0900_0018),
                    (0x20, 0x0900_0020),
                    (0x24, 0x0900_0024),
                ],
            );
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0xc, inner);
            assert_eq!(e.call(0x00d3_3220, &args![this, 7u32]).u32(), 11);
            assert_eq!(e.call(0x00d3_3230, &args![this, 8u32, 9u32]).u32(), 12);
            assert_eq!(
                e.call(0x00d3_3240, &args![this, 1u32, 2u32, 3u32, 4u32])
                    .u32(),
                13
            );
            args![this, 5u32, 6u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkplistagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CALC_STATISTICS: u32 = 0x00d9_7250;
    const INVALIDATE_ENTRIES: u32 = 0x00da_3510;
    fn record(e: &mut Engine, addr: u32) -> Calls {
        let calls: Calls = Rc::default();
        let sink = Rc::clone(&calls);
        e.register_double(addr, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        calls
    }
    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hkp_list_agent_calc_content_statistics() {
        Diff::new(entry!(
            0x00d3_68a0,
            state_ops::hkplistagent::hkp_list_agent_calc_content_statistics(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00d9_7250])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let invalidate = record(e, INVALIDATE_ENTRIES);
            let _statistics = record(e, CALC_STATISTICS);
            e.call(0x00d36850, &args![0x1000u32, 7u32]);
            assert_eq!(*invalidate.borrow(), vec![vec![0x1010, 7]]);
            let collector = e.mem.alloc(0x10);
            e.mem.set_u32(collector + 8, 0x44);
            args![0x2000u32, collector, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkppredgskcylinderagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    fn pair_of_shapes(e: &mut Engine, first_type: u32, second_type: u32) -> u32 {
        let pair = e.mem.alloc(8);
        for (slot, type_word) in [(0, first_type), (4, second_type)] {
            let body = e.mem.alloc(0x20);
            let shape = e.mem.alloc(0x20);
            e.mem.set_u32(shape + 0xc, type_word);
            e.mem.set_u32(body, shape);
            e.mem.set_u32(pair + slot, body);
        }
        pair
    }
    #[test]
    fn calls_the_helper_with_its_words_before_masking() {
        Diff::new(entry!(0x00d4_0b90, state_ops::hkppredgskcylinderagent3::calls_the_helper_with_its_words_before_masking(u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register_double(0x00d4_18d0, |e, a| {
                    e.mem.set_u8(a[2] + 0xb, 0xff);
                    assert_eq!(a[1], 0x77);
                    Ret::default()
                });
                let pair = pair_of_shapes(e, 3, 3);
                let result = e.mem.alloc(0x20);
                args![pair, 0x77u32, result].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkarraystreamwriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const MEM_SET: u32 = 0x00ec_61c0;
    const ALLOCATED_SIZE: u32 = 0x77;
    const ALLOCATE_SLOT: u32 = 0x0900_0021;
    const FREE_ARRAY_SLOT: u32 = 0x0900_0023;
    const FREE_BLOCK_SLOT: u32 = 0x0900_0022;
    type Log = Rc<RefCell<Vec<(u32, Words)>>>;
    const STATISTICS_SLOT: u32 = 0x0900_0024;
    fn byte_array(e: &mut Engine, contents: &[u8], size: u32, flags: u32) -> u32 {
        let array = e.mem.alloc(0x10);
        let data = e.mem.alloc(contents.len() as u32 + 1);
        e.mem.write(data, contents);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, flags);
        array
    }
    fn regrow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let old = e.mem.u32(array);
        let used = e.mem.u32(array + 4) * element;
        let fresh = e.mem.alloc(capacity * element);
        let kept = e.mem.bytes(old, used);
        e.mem.write(fresh, &kept);
        e.mem.set_u32(array, fresh);
        e.mem.set_u32(array + 8, capacity);
    }
    fn stream(e: &mut Engine, target: u32, position: u32) -> u32 {
        let object = e.mem.alloc(0x14);
        e.mem.set_u32(object + 8, target);
        e.mem.set_u32(object + 0xc, position);
        object
    }
    type Words = Vec<u32>;
    #[test]
    fn array_stream_writer_calc_content_statistics() {
        Diff::new(entry!(
            0x00d4_6770,
            state_ops::hkarraystreamwriter::array_stream_writer_calc_content_statistics(
                Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 8, FREE_BLOCK_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                l.borrow_mut().push((4, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                l.borrow_mut().push((8, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                l.borrow_mut().push((0x10, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_SET, move |e, a| {
                l.borrow_mut().push((MEM_SET, a.to_vec()));
                for offset in 0..a[2] {
                    e.mem.set_u8(a[0] + offset, a[1] as u8);
                }
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let doubled = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
                regrow(e, a[1], doubled, a[2]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(GET_ALLOCATED_SIZE, move |_, a| {
                l.borrow_mut().push((GET_ALLOCATED_SIZE, a.to_vec()));
                Ret {
                    eax: ALLOCATED_SIZE,
                    ..Ret::default()
                }
            });
            let (_log, _) = (log, allocator);
            let reports = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&reports);
            e.register_double(STATISTICS_SLOT, move |_, a| {
                sink.borrow_mut().push(a[1..].to_vec());
                Ret::default()
            });
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x14, STATISTICS_SLOT);
            let collector = e.mem.alloc(0x20);
            e.mem.set_u32(collector, vtable);
            let array = byte_array(e, &[1, 2, 3, 4, 5], 5, 8);
            let _data = e.mem.u32(array);
            let writer = stream(e, array, 0);
            args![writer, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn array_stream_writer_clear() {
        Diff::new(entry!(
            0x00d4_68c0,
            state_ops::hkarraystreamwriter::array_stream_writer_clear(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 8, FREE_BLOCK_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                l.borrow_mut().push((4, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                l.borrow_mut().push((8, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                l.borrow_mut().push((0x10, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_SET, move |e, a| {
                l.borrow_mut().push((MEM_SET, a.to_vec()));
                for offset in 0..a[2] {
                    e.mem.set_u8(a[0] + offset, a[1] as u8);
                }
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let doubled = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
                regrow(e, a[1], doubled, a[2]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(GET_ALLOCATED_SIZE, move |_, a| {
                l.borrow_mut().push((GET_ALLOCATED_SIZE, a.to_vec()));
                Ret {
                    eax: ALLOCATED_SIZE,
                    ..Ret::default()
                }
            });
            let (_log, _allocator) = (log, allocator);
            let array = byte_array(e, &[9, 9, 9, 9], 4, 2);
            let writer = stream(e, array, 3);
            args![writer].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn array_stream_writer_write() {
        Diff::new(entry!(0x00d4_6920, state_ops::hkarraystreamwriter::array_stream_writer_write(Ptr, u32, i32) -> i32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log: Log = Rc::default();
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
                e.mem.set_u32(vtable + 8, FREE_BLOCK_SLOT);
                e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    l.borrow_mut().push((4, a[1..].to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let l = Rc::clone(&log);
                e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                    l.borrow_mut().push((8, a[1..].to_vec()));
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                    l.borrow_mut().push((0x10, a[1..].to_vec()));
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(MEM_COPY, move |e, a| {
                    l.borrow_mut().push((MEM_COPY, a.to_vec()));
                    let data = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &data);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(MEM_SET, move |e, a| {
                    l.borrow_mut().push((MEM_SET, a.to_vec()));
                    for offset in 0..a[2] {
                        e.mem.set_u8(a[0] + offset, a[1] as u8);
                    }
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    regrow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let doubled = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
                    regrow(e, a[1], doubled, a[2]);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(GET_ALLOCATED_SIZE, move |_, a| {
                    l.borrow_mut().push((GET_ALLOCATED_SIZE, a.to_vec()));
                    Ret {
                        eax: ALLOCATED_SIZE,
                        ..Ret::default()
                    }
                });
                let (_log, _allocator) = (log, allocator);
                let source = e.mem.alloc(16);
                e.mem.write(source, b"XYZUVW");

                let array = byte_array(e, b"abcd\x55", 4, 8);
                let writer = stream(e, array, 2);
                args![writer, source, 2i32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn array_stream_writer_seek() {
        Diff::new(entry!(0x00d4_6b30, state_ops::hkarraystreamwriter::array_stream_writer_seek(Ptr, i32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log: Log = Rc::default();
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
                e.mem.set_u32(vtable + 8, FREE_BLOCK_SLOT);
                e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    l.borrow_mut().push((4, a[1..].to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let l = Rc::clone(&log);
                e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                    l.borrow_mut().push((8, a[1..].to_vec()));
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                    l.borrow_mut().push((0x10, a[1..].to_vec()));
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(MEM_COPY, move |e, a| {
                    l.borrow_mut().push((MEM_COPY, a.to_vec()));
                    let data = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &data);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(MEM_SET, move |e, a| {
                    l.borrow_mut().push((MEM_SET, a.to_vec()));
                    for offset in 0..a[2] {
                        e.mem.set_u8(a[0] + offset, a[1] as u8);
                    }
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    regrow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let doubled = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
                    regrow(e, a[1], doubled, a[2]);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(GET_ALLOCATED_SIZE, move |_, a| {
                    l.borrow_mut().push((GET_ALLOCATED_SIZE, a.to_vec()));
                    Ret {
                        eax: ALLOCATED_SIZE,
                        ..Ret::default()
                    }
                });
                let (_log, _allocator) = (log, allocator);
                let array = byte_array(e, b"abcd", 4, 8);
                let writer = stream(e, array, 2);
                args![writer, 3i32, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkbuiltintyperegistry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const CLASS_NAME_REGISTRY: u32 = 0x0126_9b14;
    const TYPE_INFO_REGISTRY: u32 = 0x0126_9b18;
    const VTABLE_CLASS_REGISTRY: u32 = 0x0126_9b10;
    #[test]
    fn hk_default_builtin_type_registry_get_class_name_registry() {
        Diff::new(entry!(0x00d4_7a10, state_ops::hkbuiltintyperegistry::hk_default_builtin_type_registry_get_class_name_registry() -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.mem.set_u32(TYPE_INFO_REGISTRY, 0x11);
                e.mem.set_u32(CLASS_NAME_REGISTRY, 0x22);
                e.mem.set_u32(VTABLE_CLASS_REGISTRY, 0x33);
                assert_eq!(e.call(0x00d4_7a00, &args![]).u32(), 0x11);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_default_builtin_type_registry_get_vtable_class_registry() {
        Diff::new(entry!(0x00d4_7a20, state_ops::hkbuiltintyperegistry::hk_default_builtin_type_registry_get_vtable_class_registry() -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.mem.set_u32(TYPE_INFO_REGISTRY, 0x11);
                e.mem.set_u32(CLASS_NAME_REGISTRY, 0x22);
                e.mem.set_u32(VTABLE_CLASS_REGISTRY, 0x33);
                assert_eq!(e.call(0x00d4_7a00, &args![]).u32(), 0x11);
                assert_eq!(e.call(0x00d4_7a10, &args![]).u32(), 0x22);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_93_and_copy_the_vectors_out {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};

    #[test]
    fn and_copy_the_vectors_out() {
        Diff::new(entry!(
            0x00d4_f820,
            state_ops::support_93_and_copy_the_vectors_out::and_copy_the_vectors_out(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x100);
            for word in 0..0x20u32 {
                e.mem.set_u32(this + 0x20 + word * 4, 0x100 + word);
            }
            let out = e.mem.alloc(0x40);
            e.call(0x00d4_f7f0, &args![this, out]);
            for word in 0..12u32 {
                assert_eq!(e.mem.u32(out + word * 4), 0x100 + word);
            }
            assert_eq!(e.mem.u32(out + 0x30), 0);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpgenericconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const EPSILON: u32 = 0x0104_da4c;
    const HALF: u32 = 0x0101_6248;
    const MINUS_PI: u32 = 0x0101_ff58;
    const ONE: u32 = 0x0101_2070;
    const PI: u32 = 0x0101_ff40;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TABLE_A: u32 = 0x011b_5a90;
    const TWO_PI: u32 = 0x0101_ff48;
    fn put_words(e: &mut Engine, address: u32, values: &[u32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_u32(address + 4 * n as u32, *value);
        }
    }
    const BRIDGE_ATOM_INIT: u32 = 0x00d2_1ce0;
    fn new_log() -> Log {
        Rc::default()
    }
    fn watch(e: &mut Engine, log: &Log, address: u32, words: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let block = (0..words).map(|n| e.mem.u32(a[0] + 4 * n)).collect();
            log.borrow_mut().push((address, a.to_vec(), block));

            Ret::default()
        });
    }
    type Call = (u32, Vec<u32>, Vec<u32>);

    type Log = Rc<RefCell<Vec<Call>>>;
    #[test]
    fn get_constraint_info() {
        Diff::new(entry!(
            0x00d5_0520,
            state_ops::hkpgenericconstraintdata::get_constraint_info(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let this = e.mem.alloc(0x60);
            put_words(e, this + 0x18, &[1, 2, 3, 4]);
            let info = e.mem.alloc(0x20);
            put_words(e, info, &[0xaaaa; 8]);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copies_vectors_into_the_slots_from_start() {
        Diff::new(entry!(
            0x00d5_0570,
            state_ops::hkpgenericconstraintdata::copies_vectors_into_the_slots_from_start(
                Ptr, i32, i32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let this = e.mem.alloc(0x60);
            let array = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0x28, array);
            let source = e.mem.alloc(0x40);
            put_words(e, source, &(1..=8).collect::<Vec<u32>>());
            args![this, 1i32, 2i32, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_generic_constraint_data() {
        Diff::new(entry!(0x00d5_0c90, state_ops::hkpgenericconstraintdata::hkp_generic_constraint_data(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.mem.set_f32(HALF, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                e.mem.set_f32(EPSILON, 1.192_092_9e-7);
                put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
                e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
                e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
                e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
                e.mem.set_f64(ONE, 1.0);
                e.mem.set_u32(TABLE_A + 4, 1);
                e.mem.set_u32(TABLE_A + 8, 2);

                let log = new_log();
                watch(e, &log, BRIDGE_ATOM_INIT, 0);
                let this = e.mem.alloc(0x60);
                put_words(e, this, &[0xdead_beef; 22]);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpextendedmeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;
    const DEGENERACY_TOLERANCE: u32 = 0x011b_2e90;
    const EMPTY_BOX_FILL: u32 = 0x0104_da48;
    const HALF_FACTORS: u32 = 0x010c_71d0;
    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
    const INITIAL_HALF_EXTENTS: u32 = 0x0104_e148;
    const INITIAL_SCALING: u32 = 0x0101_2068;
    const LANE_MASK: u32 = 0x010c_4c10;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TOLERANCE: u32 = 0x0101_7d00;
    const TRIANGLE_RADIUS: u32 = 0x011b_153c;
    fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    fn move_double(e: &mut Engine, log: &CallLog) {
        let log = Rc::clone(log);
        e.register_double(SET_TRANSFORMED_POS, move |e, a| {
            let (out, transform, vector) = (a[0], a[1], a[2]);
            let mut words = vec![transform];
            words.extend((0..4).map(|lane| e.mem.u32(vector + 4 * lane)));
            log.borrow_mut().push((SET_TRANSFORMED_POS, words));
            for lane in 0..4 {
                let moved = e.mem.f32(vector + 4 * lane) + e.mem.f32(transform + 0x30 + 4 * lane);
                e.mem.set_f32(out + 4 * lane, moved);
            }
            Ret::default()
        });
    }
    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const ARRAY_UTIL_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REFERENCED_OBJECT_ADD: u32 = 0x00c9_0510;
    const REFERENCED_OBJECT_RELEASE: u32 = 0x00c9_05b0;
    fn record(e: &mut Engine, log: &CallLog, address: u32, result: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }
    fn reserve_double(e: &mut Engine, log: &CallLog) {
        let log = Rc::clone(log);
        e.register_double(ARRAY_UTIL_RESERVE, move |e, a| {
            log.borrow_mut().push((ARRAY_UTIL_RESERVE, a.to_vec()));
            let (array, capacity, element) = (a[1], a[2], a[3]);
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            let block = e.mem.alloc(capacity * element);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }
    fn router(e: &mut Engine, log: &CallLog) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SIZED_ALLOC_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(SIZED_ALLOC_DOUBLE, move |e, a| {
            let wanted = e.mem.u32(a[1]);
            sink.borrow_mut().push((SIZED_ALLOC_DOUBLE, vec![wanted]));
            e.mem.set_u32(a[1], wanted + 4);
            Ret {
                eax: e.mem.alloc(wanted + 4),
                ..Ret::default()
            }
        });
        record(e, log, FREE_DOUBLE, 0);
        allocator
    }
    fn shape_list(e: &mut Engine, children: &[u32]) -> u32 {
        let list = e.mem.alloc(4 * children.len() as u32 + 4);
        for (index, child) in children.iter().enumerate() {
            e.mem.set_u32(list + 4 * index as u32, *child);
        }
        list
    }
    const FREE_DOUBLE: u32 = 0x0900_0510;
    const SIZED_ALLOC_DOUBLE: u32 = 0x0900_0500;
    #[test]
    fn grows_the_box_by_the_moved_product() {
        Diff::new(entry!(
            0x00d5_5600,
            state_ops::hkpextendedmeshshape::grows_the_box_by_the_moved_product(u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
            e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
            for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
                e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
            }

            e.mem.set_f32(EMPTY_BOX_FILL, 1.0e30);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_f32(HALF_FACTORS + 4 * lane, 0.5);
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f32(TOLERANCE, 0.001);
            store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
            e.mem.set_f32(INITIAL_SCALING, 1.0);
            e.mem.set_f32(INITIAL_HALF_EXTENTS, 0.25);

            let log = new_log();
            move_double(e, &log);
            let first = e.mem.alloc(0x10);
            store_vec(e, first, [1.0, 2.0, 3.0, 9.0]);
            let second = e.mem.alloc(0x10);
            store_vec(e, second, [4.0, 5.0, 6.0, 9.0]);
            let transform = e.mem.alloc(0x40);
            store_vec(e, transform + 0x30, [10.0, 20.0, 30.0, 0.0]);
            let aabb = e.mem.alloc(0x20);
            store_vec(e, aabb, [100.0; 4]);
            store_vec(e, aabb + 0x10, [-100.0; 4]);
            args![first, second, aabb, transform].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn builds_a_translated_convex_subpart() {
        Diff::new(entry!(0x00d5_6500, state_ops::hkpextendedmeshshape::builds_a_translated_convex_subpart(Ptr, u32, i32, u32) -> Ptr))

            .goes_by_address(&[0x00c8_5750,0x00c9_08c0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
                e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
                for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
                    e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
                }

                e.mem.set_f32(EMPTY_BOX_FILL, 1.0e30);
                for lane in 0..4 {
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                    e.mem.set_f32(HALF_FACTORS + 4 * lane, 0.5);
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                }
                e.mem.set_f32(TOLERANCE, 0.001);
                store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
                e.mem.set_f32(INITIAL_SCALING, 1.0);
                e.mem.set_f32(INITIAL_HALF_EXTENTS, 0.25);

                let log = new_log();
                let _allocator = router(e, &log);
                reserve_double(e, &log);
                record(e, &log, REFERENCED_OBJECT_ADD, 0);
                record(e, &log, REFERENCED_OBJECT_RELEASE, 0);
                let (first, second) = (e.mem.alloc(0x10), e.mem.alloc(0x10));
                let shapes = shape_list(e, &[first, 0, second]);
                let translation = e.mem.alloc(0x10);
                store_vec(e, translation, [1.0, 0.0, 0.0, 0.0]);
                let this = e.mem.alloc(0x40);
                args![this, shapes, 3i32, translation].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copy_functions_copy_the_subpart_words() {
        Diff::new(entry!(
            0x00d5_70d0,
            state_ops::hkpextendedmeshshape::copy_functions_copy_the_subpart_words(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
            e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
            for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
                e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
            }

            let source = e.mem.alloc(0x60);
            for i in 0..24 {
                e.mem.set_u32(source + 4 * i, 0x1000 + i);
            }
            let dest = e.mem.alloc(0x70);
            e.call(0x00d5_7090, &args![dest, source]);
            assert_eq!(e.mem.bytes(dest, 0x60), e.mem.bytes(source, 0x60));
            assert_eq!(e.mem.u32(dest + 0x60), 0);
            let dest = e.mem.alloc(0x50);
            args![dest, source].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkdisplaycylinder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    type Vec4 = [f32; 4];
    const FULL_TURN: u32 = 0x0101_ff48;
    const QUATERNION_MULTIPLY: u32 = 0x00c6_6320;
    const QUATERNION_SET_AXIS_ANGLE: u32 = 0x00cb_2450;
    const UNIT_X: u32 = 0x010c_7180;
    const UNIT_Y: u32 = 0x010c_7190;
    const UNIT_Z: u32 = 0x010c_71a0;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0031;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ROTATION_BIAS: u32 = 0x010c_71e0;
    const THREE_F32: u32 = 0x0101_7718;
    const ZERO_F32: u32 = 0x0101_1d78;
    fn cylinder(e: &mut Engine, end_a: Vec4, end_b: Vec4, sides: i32, segments: i32) -> u32 {
        let this = e.mem.alloc(0x90);
        let a = e.mem.alloc(0x10);
        let b = e.mem.alloc(0x10);
        store_vec(e, a, end_a);
        store_vec(e, b, end_b);
        e.call(0x00d5_8510, &args![this, a, b, 1.0f32, sides, segments]);
        this
    }
    fn multiply(a: Vec4, b: Vec4) -> Vec4 {
        let cross = [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ];
        let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        [
            a[3] * b[0] + b[3] * a[0] + cross[0],
            a[3] * b[1] + b[3] * a[1] + cross[1],
            a[3] * b[2] + b[3] * a[2] + cross[2],
            a[3] * b[3] - dot,
        ]
    }
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hk_display_cylinder_build_geometry() {
        Diff::new(entry!(
            0x00d5_8590,
            state_ops::hkdisplaycylinder::hk_display_cylinder_build_geometry(Ptr)
        ))
        .goes_by_address(&[0x00cb_2450, 0x00c8_5750, 0x00c9_08c0, 0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(FULL_TURN, std::f64::consts::TAU);
            for lane in 0..4 {
                e.mem.set_f32(ROTATION_BIAS + 4 * lane, -0.5);
            }
            store_vec(e, UNIT_X, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, UNIT_Y, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, UNIT_Z, [0.0, 0.0, 1.0, 0.0]);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATE_SLOT_DOUBLE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register_double(ARRAY_RESERVE, |e, a| {
                let old = e.mem.u32(a[1]);
                let size = e.mem.u32(a[1] + 4);
                let fresh = e.mem.alloc(a[2] * a[3]);
                if size > 0 {
                    let bytes = e.mem.bytes(old, size * a[3]);
                    e.mem.write(fresh, &bytes);
                }
                e.mem.set_u32(a[1], fresh);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            e.register_double(QUATERNION_SET_AXIS_ANGLE, |e, a| {
                let axis = load_vec(e, a[1]);
                let (sin, cos) = (f64::from(f32::from_bits(a[2])) / 2.0).sin_cos();
                let sin = sin as f32;
                store_vec(
                    e,
                    a[0],
                    [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos as f32],
                );
                Ret::default()
            });
            e.register_double(QUATERNION_MULTIPLY, |e, a| {
                let product = multiply(load_vec(e, a[1]), load_vec(e, a[2]));
                store_vec(e, a[0], product);
                Ret::default()
            });

            let this = cylinder(e, [0.0, 2.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0], 3, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_94_convert_vertex_ids_asks_the_child_named_by_the_high_byte {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops::layouts::ConvexListShape;
    use engine_typed::havok::{state_ops, HAVOK};
    const SLOT_CONVERT_VERTEX_IDS: u32 = 0x3c;
    const SUPPORT_START: u32 = 0x0104_e148;
    type Seen = std::rc::Rc<std::cell::RefCell<Vec<(u32, u32, u32)>>>;
    fn child_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }
    fn list_of(e: &mut Engine, children: &[u32]) -> Ptr<ConvexListShape> {
        let this = e.new_object::<ConvexListShape>();
        let array = e.mem.alloc(4 * children.len().max(1) as u32);
        for (i, c) in children.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, *c);
        }
        e.set(this, ConvexListShape::children, array);
        e.set(this, ConvexListShape::child_count, children.len() as i32);
        this
    }
    const SLOT_FIRST_VERTEX: u32 = 0x34;
    #[test]
    fn convert_vertex_ids_asks_the_child_named_by_the_high_byte() {
        Diff::new(entry!(0x00d5_e100, state_ops::support_94_convert_vertex_ids_asks_the_child_named_by_the_high_byte::convert_vertex_ids_asks_the_child_named_by_the_high_byte(Ptr<ConvexListShape>, Ptr, i32, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(SUPPORT_START, f32::from_bits(0xff7f_ffee));

                let conv0 = 0x00bb_0000u32;
                let conv1 = 0x00bb_0001u32;
                let child0 = child_with(e, &[(SLOT_CONVERT_VERTEX_IDS, conv0)]);
                let child1 = child_with(e, &[(SLOT_CONVERT_VERTEX_IDS, conv1)]);
                let this = list_of(e, &[child0, child1]);
                let seen: Seen = Default::default();
                for (address, owner) in [(conv0, child0), (conv1, child1)] {
                    let log = seen.clone();
                    e.register_double(address, move |e, a| {
                        assert_eq!(a[0], owner);
                        assert_eq!(a[2], 1);
                        let low = e.mem.u32(a[1]);
                        log.borrow_mut().push((owner, low, a[3]));

                        e.mem.set_f32(a[3], low as f32);
                        e.mem.set_u32(a[3] + 0xc, 0xffff_ffff);
                        Ret::default()
                    });
                }
                let ids = e.mem.alloc(8);
                e.mem.set_u16(ids, 0x0107);
                e.mem.set_u16(ids + 2, 0x0003);
                let out = e.mem.alloc(0x20);
                args![this, ids, 2i32, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn first_vertex_is_the_first_childs() {
        Diff::new(entry!(0x00d5_e180, state_ops::support_94_convert_vertex_ids_asks_the_child_named_by_the_high_byte::first_vertex_is_the_first_childs(Ptr<ConvexListShape>, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(SUPPORT_START, f32::from_bits(0xff7f_ffee));

                let handler = 0x00bb_0010u32;
                let child0 = child_with(e, &[(SLOT_FIRST_VERTEX, handler)]);
                let this = list_of(e, &[child0]);
                e.register_double(handler, move |_, a| {
                    assert_eq!(a, [child0, 0x4242]);
                    Ret::default()
                });

                args![this, 0x4242u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_94_hands_each_child_a_body_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const PROFILE_SLOT_0126835C: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn hands_each_child_a_body_record() {
        Diff::new(entry!(
            0x00d5_e600,
            state_ops::support_94_hands_each_child_a_body_record::hands_each_child_a_body_record(
                Ptr, u32, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x40);
            let records = e.mem.alloc(0x30);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.set_global(PROFILE_SLOT_0126835C, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let mut slots = vec![0u32; 8];
            slots[2] = 0x0090_5000;
            slots[3] = 0x0090_5100;
            slots[5] = 0x0090_5200;
            e.put_vtable(0x0090_2000, &slots);
            let mut child_slots = vec![0u32; 10];
            child_slots[9] = 0x0090_5300;
            e.put_vtable(0x0090_3000, &child_slots);
            let child = e.mem.alloc(8);
            e.mem.set_u32(child, 0x0090_3000);

            e.register(0x0090_5000, |_, _| Ret {
                eax: 7,
                ..Ret::default()
            });
            e.register(0x0090_5100, |_, a| Ret {
                eax: if a[1] == 7 { 9 } else { u32::MAX },
                ..Ret::default()
            });

            let frame = e.next_stack_local(0x220);
            e.register_double(0x0090_5200, move |_, a| {
                assert_eq!(a[2], frame + 0x20);
                Ret {
                    eax: child,
                    ..Ret::default()
                }
            });
            let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let seen_log = std::rc::Rc::clone(&seen);
            e.register_double(0x0090_5300, move |e, a| {
                let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
                seen_log.borrow_mut().push((a.to_vec(), record));
                Ret::default()
            });
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x14, 0x0090_2000);
            let parent = e.mem.alloc(0x20);
            e.mem.set_u32(parent + 8, 0xcafe);
            args![
                Ptr::<()>::new(this),
                0x11u32,
                Ptr::<()>::new(parent),
                0x33u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkleakdetectallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EMPTY: u32 = 0xffff_ffff;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const GET_CALL_STACK: u32 = 0x00da_2b50;
    const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;
    const GET_STACK_TRACE: u32 = 0x00da_2b20;
    const HK_SNPRINTF: u32 = 0x00cb_0f60;
    const INSERT_CALL_STACK: u32 = 0x00da_2bd0;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const MAP_INSERT: u32 = 0x00d5_f480;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00d2_caa0;
    const MEM_SET: u32 = 0x00d2_cab0;
    const SNAPSHOT_CLEAR: u32 = 0x00dd_6ec0;
    const STRING_MEM_COPY: u32 = 0x00cb_1260;
    const UNKNOWN_NAME: u32 = 0x010d_4e08;
    const WIN_MAIN: u32 = 0x010d_4e00;
    const CHILD_ALLOC: u32 = 0x0900_7001;
    const CHILD_FREE: u32 = 0x0900_7002;
    const CHILD_SIZE: u32 = 0x0900_7004;
    const CHILD_STATS: u32 = 0x0900_7003;
    const CHILD_VTABLE: u32 = 0x0128_6000;
    const COUNT_CELL: u32 = 0x0127_0804;
    const ERROR_FUNCTION: u32 = 0x0900_7007;
    const FIRST_SIZE: u32 = 0x0900_7005;
    const FIRST_VTABLE: u32 = 0x0128_6100;
    const ROUTER_CELL: u32 = 0x0127_0800;
    const SECOND_ALLOC: u32 = 0x0900_7006;
    const SECOND_VTABLE: u32 = 0x0128_6200;
    type Texts = Rc<RefCell<Vec<(String, u32)>>>;
    fn allocator(e: &mut Engine, with_tracer: bool) -> (u32, u32) {
        let object = e.mem.alloc(0x50);
        let child = e.mem.alloc(8);
        e.mem.set_u32(child, CHILD_VTABLE);
        let map = new_map(e);
        if with_tracer {
            e.mem.set_u32(object + 4, 0x1234);
        }
        e.mem.set_u32(object + 0x30, child);
        e.mem.set_u32(object + 0x34, 0x5678);
        e.mem.set_u32(object + 0x38, ERROR_FUNCTION);
        e.mem.set_u32(object + 0x3c, 0x9abc);
        e.mem.set_u32(object + 0x40, map);
        (object, map)
    }
    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn put_entry(e: &mut Engine, map: u32, key: u32, entry: u32, size: u32, flag: u32) {
        let slots = e.mem.u32(map);
        let mask = e.mem.u32(map + 8);
        let mut slot = (key >> 4).wrapping_mul(0x9e37_79b1) & mask;
        while e.mem.u32(slots + 16 * slot) != EMPTY {
            slot = (slot + 1) & mask;
        }
        let at = slots + 16 * slot;
        e.mem.set_u32(at, key);
        e.mem.set_u32(at + 4, entry);
        e.mem.set_u32(at + 8, size);
        e.mem.set_u32(at + 0xc, flag);
        let count = e.mem.u32(map + 4);
        e.mem.set_u32(map + 4, count + 1);
    }
    fn new_map(e: &mut Engine) -> u32 {
        let map = e.mem.alloc(0xc);
        let slots = e.mem.alloc(8 * 16);
        for slot in 0..8 {
            e.mem.set_u32(slots + 16 * slot, EMPTY);
        }
        e.mem.set_u32(map, slots);
        e.mem.set_u32(map + 8, 7);
        map
    }
    #[test]
    fn hk_leak_detect_allocator_get_allocated_size() {
        Diff::new(entry!(0x00d5_ee70, state_ops::hkleakdetectallocator::hk_leak_detect_allocator_get_allocated_size(Ptr, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0127_0000, 0x1000);
                e.map(0x0126_9000, 0x1000);
                e.map(0x010d_1000, 0x1000);
                e.map(0x010d_4000, 0x2000);
                e.mem.set_cstr(WIN_MAIN, b"WinMain");
                e.mem.set_cstr(UNKNOWN_NAME, b"(unknown)");
                e.put_vtable(
                    CHILD_VTABLE,
                    &[
                        0,
                        CHILD_ALLOC,
                        CHILD_FREE,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        CHILD_STATS,
                        CHILD_SIZE,
                    ],
                );
                e.put_vtable(FIRST_VTABLE, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, FIRST_SIZE]);
                e.put_vtable(SECOND_VTABLE, &[0, SECOND_ALLOC]);
                let first = e.mem.alloc(8);
                e.mem.set_u32(first, FIRST_VTABLE);
                let second = e.mem.alloc(8);
                e.mem.set_u32(second, SECOND_VTABLE);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, first);
                e.mem.set_u32(router + 0x14, second);
                e.mem.set_u32(ROUTER_CELL, router);
                e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
                e.register(CHILD_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
                e.register(CHILD_FREE, |e, a| {
                    e.mem.free(a[1]);
                    Ret::default()
                });
                e.register(CHILD_STATS, |_, _| 0x5151u32.into_ret());
                e.register(CHILD_SIZE, |_, a| (a[2] + 0x10).into_ret());
                e.register(FIRST_SIZE, noop);
                e.register(SECOND_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
                for address in [
                    ENTER_CRITICAL_SECTION,
                    LEAVE_CRITICAL_SECTION,
                    SNAPSHOT_CLEAR,
                    HK_SNPRINTF,
                ] {
                    e.register(address, noop);
                }
                e.register(GET_CURRENT_PROCESS, |_, _| 0x4242u32.into_ret());
                e.register(MEM_SET, |e, a| {
                    let bytes = vec![a[1] as u8; a[2] as usize];
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                for address in [MEM_COPY, STRING_MEM_COPY] {
                    e.register(address, |e, a| {
                        let bytes = e.mem.bytes(a[1], a[2]);
                        e.mem.write(a[0], &bytes);
                        Ret::default()
                    });
                }
                e.register(GET_STACK_TRACE, |e, a| {
                    for (i, word) in [0x31u32, 0x32, 0x33].into_iter().enumerate() {
                        e.mem.set_u32(a[1] + 4 * i as u32, word);
                    }
                    3u32.into_ret()
                });
                e.register(INSERT_CALL_STACK, |_, _| 0x77u32.into_ret());
                e.register(GET_CALL_STACK, |e, a| {
                    let count = e.mem.u32(COUNT_CELL).min(a[3]);
                    for i in 0..count {
                        e.mem.set_u32(a[2] + 4 * i, 0xa1 + i);
                    }
                    count.into_ret()
                });
                e.register(MAP_INSERT, |e, a| {
                    put_entry(e, a[0], a[2], a[3], a[4], a[5]);
                    Ret::default()
                });
                let texts: Texts = Rc::default();
                let log = Rc::clone(&texts);
                e.register_double(ERROR_FUNCTION, move |e, a| {
                    let text = String::from_utf8_lossy(&e.mem.cstr(a[0])).into_owned();
                    log.borrow_mut().push((text, a[1]));
                    Ret::default()
                });

                let _ = texts;
                let (object, _) = allocator(e, false);
                assert_eq!(e.call(0x00d5_ee60, &args![object, 0x44u32]).u32(), 0x5151);
                args![object, 0x9000u32, 0x20u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkfreelistallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const OWN_VTABLE: u32 = 0x0900_2200;
    const SLOT_TARGET_A: u32 = 0x0900_0101;
    fn vtable_at(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
        e.map(address, 0x80);
        for (offset, target) in slots {
            e.mem.set_u32(address + offset, *target);
        }
    }
    fn zeroed_allocator(e: &mut Engine) -> u32 {
        e.mem.alloc(0xaa8)
    }
    #[test]
    fn hk_free_list_allocator_reset_peak_memory_statistics() {
        Diff::new(entry!(
            0x00d5_f850,
            state_ops::hkfreelistallocator::hk_free_list_allocator_reset_peak_memory_statistics(
                Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            let allocator = zeroed_allocator(e);
            e.mem.set_u32(allocator, OWN_VTABLE);
            vtable_at(e, OWN_VTABLE, &[(0x28, SLOT_TARGET_A)]);
            e.register(SLOT_TARGET_A, |e, a| {
                for i in 0..6 {
                    assert_eq!(e.mem.u32(a[1] + 4 * i), 0);
                }
                e.mem.set_u32(a[1], 0x11);
                e.mem.set_u32(a[1] + 4, 0x55);
                Ret::default()
            });
            e.mem.set_u32(allocator + 0x20, 0x9999);
            args![allocator].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hksystemmemoryblockserver {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops::layouts::HkSystemMemoryBlockServer;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn server(e: &mut Engine, recommended: u32, used: u32, limit: u32) -> (u32, Calls) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this + 4, recommended);
        e.mem.set_u32(this + 8, used);
        e.mem.set_u32(this + 0xc, limit);
        e.mem.set_u32(this + 0x10, allocator);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for (slot, answer) in [(ALLOCATE_SLOT, 0x7000u32), (FREE_SLOT, 0x7100)] {
            let log = Rc::clone(&calls);
            e.register_double(slot, move |_, a| {
                log.borrow_mut().push((slot, a.to_vec()));
                Ret {
                    eax: answer,
                    ..Ret::default()
                }
            });
        }
        (this, calls)
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0080;
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const FREE_SLOT: u32 = 0x0900_0081;
    #[test]
    fn hk_system_memory_block_server_get_memory_limit() {
        Diff::new(entry!(0x00d6_0490, state_ops::hksystemmemoryblockserver::hk_system_memory_block_server_get_memory_limit(Ptr<HkSystemMemoryBlockServer>) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (unlimited, _) = server(e, 0, 0x300, 0);
                assert_eq!(e.call(0x00d6_0480, &args![unlimited]).i32(), -1);
                args![unlimited].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_system_memory_block_server_critical_free() {
        Diff::new(entry!(0x00d6_04f0, state_ops::hksystemmemoryblockserver::hk_system_memory_block_server_critical_free(Ptr<HkSystemMemoryBlockServer>, Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _calls) = server(e, 0x10000, 0x300, 0x400);
                assert_eq!(e.call(0x00d6_04e0, &args![this, 0x40u32]).u32(), 0x7000);
                args![this, 0x5000u32, 0x40u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkoarchive {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const FILE_SYSTEM_GLOBAL: u32 = 0x0126_8364;
    const MEMORY_COPY: u32 = 0x00cb_1260;
    const OPEN_DOUBLE: u32 = 0x0900_0040;
    const BUFFERED_STREAM_WRITER_CONSTRUCTOR: u32 = 0x00d2_74c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ALLOCATE_DOUBLE: u32 = 0x0900_0030;
    #[test]
    fn opens_its_writer_through_the_file_system_object() {
        Diff::new(entry!(0x00d6_0860, state_ops::hkoarchive::opens_its_writer_through_the_file_system_object(Ptr, u32, u8) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.register(MEMORY_COPY, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });

                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, OPEN_DOUBLE);
                let file_system = e.mem.alloc(0x10);
                e.mem.set_u32(file_system, vtable);
                e.mem.set_u32(FILE_SYSTEM_GLOBAL, file_system);
                e.register_double(OPEN_DOUBLE, move |_, a| {
                    assert_eq!(a, [file_system, 0x7700]);
                    Ret {
                        eax: 0x5555,
                        ..Ret::default()
                    }
                });
                let this = e.mem.alloc(0x20);
                args![this, 0x7700u32, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn builds_its_own_buffered_writer() {
        Diff::new(entry!(0x00d6_08a0, state_ops::hkoarchive::builds_its_own_buffered_writer(Ptr, u32, u32, u8) -> Ptr))

            .goes_by_address(&[0x00c8_5750,0x00d2_74c0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.register(MEMORY_COPY, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });

                let block = e.mem.alloc(0x40);
                e.register_double(ALLOCATE_DOUBLE, move |_, a| {
                    assert_eq!(a[1], 0x1c);
                    Ret {
                        eax: block,
                        ..Ret::default()
                    }
                });
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let built = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&built);
                e.register_double(BUFFERED_STREAM_WRITER_CONSTRUCTOR, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                let this = e.mem.alloc(0x20);
                args![this, 0xaaaau32, 0xbbbbu32, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_95_registers_the_phantoms_process_and_keeps_its_id {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const PHANTOMS_PROCESS_ID: u32 = 0x0126_8ff0;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn registers_the_phantoms_process_and_keeps_its_id() {
        Diff::new(entry!(0x00d6_6b10, state_ops::support_95_registers_the_phantoms_process_and_keeps_its_id::registers_the_phantoms_process_and_keeps_its_id() -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x2000);
                e.map(0x0100_0000, 0x0030_0000);

                e.set_global(PROCESS_FACTORY, 0x1111u32);
                let seen: Seen = Rc::default();
                let log = Rc::clone(&seen);
                e.register_double(REGISTER_PROCESS, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    Ret {
                        eax: 7,
                        ..Ret::default()
                    }
                });
                e.call(0x00d6_6af0, &args![]);
                assert_eq!(*seen.borrow(), vec![vec![0x1111, 0x010c_41a4, 0x00d6_6770]]);
                assert_eq!(e.global::<u32>(PHANTOMS_PROCESS_ID), 7);
                args![0x55u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_96_listener_thunks_pass_this_plus_8_or_null {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const WORLD_REMOVE_LISTENER_SECOND: u32 = 0x00c9_18e0;
    #[test]
    fn listener_thunks_pass_this_plus_8_or_null() {
        Diff::new(entry!(0x00d6_9230, state_ops::support_96_listener_thunks_pass_this_plus_8_or_null::listener_thunks_pass_this_plus_8_or_null(Ptr, u32)))

            .goes_by_address(&[0x00c9_18e0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(WORLD_ADD_POST_SIMULATION_LISTENER, |_, _| Ret::default());
                e.register(WORLD_REMOVE_LISTENER_SECOND, |_, _| Ret::default());

                e.call(0x00d6_9200, &args![0x2000u32, 0x77u32]);
                e.call(0x00d6_9200, &args![0x20u32, 0x78u32]);
                args![0x2000u32, 0x79u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmidphaseviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const PROCESS_ID: u32 = 0x0126_9024;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    const VIEWER_CREATOR: u32 = 0x00d6_a810;
    const VIEWER_NAME: u32 = 0x010d_22e0;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }
    #[test]
    fn register_viewer_keeps_the_process_id_the_factory_returns() {
        Diff::new(entry!(0x00d6_a870, state_ops::hkpmidphaseviewer::register_viewer_keeps_the_process_id_the_factory_returns() -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.set_global(PROCESS_FACTORY, 0x1234u32);
                let log: Log = Rc::default();
                let sink = Rc::clone(&log);
                e.register_double(REGISTER_PROCESS, move |_, a| {
                    push(&sink, a.to_vec());
                    Ret {
                        eax: 77,
                        ..Ret::default()
                    }
                });
                e.call(0x00d6a850, &args![]);
                assert_eq!(
                    *log.borrow(),
                    vec![vec![0x1234, VIEWER_NAME, VIEWER_CREATOR]]
                );
                assert_eq!(e.global::<u32>(PROCESS_ID), 77);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpbroadphaseviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const PROCESS_ID: u32 = 0x0126_9028;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn register_viewer_stores_the_process_id_and_it_can_be_read_back() {
        Diff::new(entry!(0x00d6_ad60, state_ops::hkpbroadphaseviewer::register_viewer_stores_the_process_id_and_it_can_be_read_back() -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::default();
                let sink = Rc::clone(&log);
                e.register_double(REGISTER_PROCESS, move |_, a| {
                    sink.borrow_mut().push((REGISTER_PROCESS, a.to_vec()));
                    Ret {
                        eax: 0x4321,
                        ..Ret::default()
                    }
                });
                e.set_global(PROCESS_FACTORY, 0x5555u32);
                e.call(0x00d6_ad40, &args![]);
                assert_eq!(
                    *log.borrow(),
                    vec![(REGISTER_PROCESS, vec![0x5555, 0x010c_65b0, 0x00d6_ad00])]
                );
                assert_eq!(e.global::<u32>(PROCESS_ID), 0x4321);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_96_locators_follow_both_kinds_of_wrapper {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const GET_WRAPPED_DATA_TWIN: u32 = 0x00cd_f6d0;
    const TYPE_SLOT: u32 = 0x0900_0020;
    fn data(e: &mut Engine, ty: u32) -> u32 {
        let data = e.mem.alloc(0x200);
        e.mem.set_u32(data, 0x0900_0000);
        e.mem.set_u32(data + 0x1c, ty);
        data
    }
    #[test]
    fn locators_follow_both_kinds_of_wrapper() {
        Diff::new(entry!(0x00d8_4d30, state_ops::support_96_locators_follow_both_kinds_of_wrapper::locators_follow_both_kinds_of_wrapper(u32) -> u32))

            .goes_by_address(&[0x00cd_f6d0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.put_vtable(0x0900_0000, &[0; 9]);
                e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
                e.register(TYPE_SLOT, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 0x1c),
                    ..Ret::default()
                });

                e.register(GET_WRAPPED_DATA_TWIN, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 0xc),
                    ..Ret::default()
                });
                let inner = data(e, 1);
                let wrapper = data(e, 12);
                e.mem.set_u32(wrapper + 0x18, inner);
                assert_eq!(e.call(0x00d8_4ca0, &args![wrapper]).u32(), inner + 0x50);
                let malleable = data(e, 13);
                e.mem.set_u32(malleable + 0xc, wrapper);
                args![malleable].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpspringdamperconstraintmotor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SLOT_ALLOCATE: u32 = 0x0900_0301;
    #[test]
    fn hkp_spring_damper_constraint_motor_clone() {
        Diff::new(entry!(0x00d8_62a0, state_ops::hkpspringdamperconstraintmotor::hkp_spring_damper_constraint_motor_clone(Ptr) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let table = e.mem.alloc(0x40);
                e.mem.set_u32(table + 4, SLOT_ALLOCATE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, table);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(SLOT_ALLOCATE, |e, a| {
                    assert_eq!(a[1], 0x1c);
                    Ret {
                        eax: e.mem.alloc(0x1c),
                        ..Ret::default()
                    }
                });
                let motor = e.mem.alloc(0x1c);
                e.mem.set_u8(motor + 8, 1);
                let values: [u32; 4] =
                    [1.5f32.to_bits(), 0x7f80_0001, 0xff80_1234, 0.0f32.to_bits()];
                for (index, value) in values.iter().enumerate() {
                    e.mem.set_u32(motor + 0xc + 4 * index as u32, *value);
                }
                args![motor].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkstringmap {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use engine_typed::havok::state_ops::layouts::HkCachedHashMap;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00cb_1280;
    const STR_CMP: u32 = 0x00cb_0fa0;

    fn find(e: &mut Engine, map: u32, key: u32) -> i32 {
        e.call(0x00d8_7580, &args![map, key]).i32()
    }
    fn insert(e: &mut Engine, map: u32, key: u32, value: u32) {
        e.call(0x00d8_74d0, &args![map, key, value]);
    }
    fn install(e: &mut Engine) -> Blocks {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(GET_MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE_SLOT, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        let freed: Blocks = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&freed);
        e.register_double(FREE_SLOT, move |_, a| {
            seen.borrow_mut().push((a[1], a[2] as i32));
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let left = e.mem.cstr(a[0]);
            let right = e.mem.cstr(a[1]);
            Ret {
                eax: match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(MEM_SET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        freed
    }
    fn new_map(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x10);
        assert_eq!(e.call(0x00d8_7790, &args![this, 0u32]).u32(), this);
        this
    }
    fn put_string(e: &mut Engine, text: &[u8]) -> u32 {
        let address = e.mem.alloc(text.len() as u32 + 4);
        e.mem.write(address, text);
        e.mem.set_u8(address + text.len() as u32, 0);
        address
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0050;
    type Blocks = Rc<RefCell<Vec<(u32, i32)>>>;
    const FREE_SLOT: u32 = 0x0900_0051;
    #[test]
    fn hk_cached_hash_map_get_key() {
        Diff::new(entry!(
            0x00d8_7430,
            state_ops::hkstringmap::hk_cached_hash_map_get_key(Ptr<HkCachedHashMap>, i32) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install(e);
            let map = new_map(e);
            let one = put_string(e, b"alpha");
            let two = put_string(e, b"beta");
            insert(e, map, one, 111);
            insert(e, map, two, 222);
            assert_eq!(e.mem.i32(map + 4), 2);
            let slot = find(e, map, one);
            assert!((0..=15).contains(&slot));
            assert_eq!(e.call(0x00d8_7440, &args![map, slot]).u32(), 111);
            args![map, slot].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_96_queued_operation_or_direct_notification_depends_on_the_worlds_word {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const NOTIFY_OBJECT: u32 = 0x00d8_7c20;
    const WORLD_QUEUE_OPERATION: u32 = 0x00c9_1160;
    const THIS: u32 = 0x0001_0040;
    fn make_world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0xb0);
        e.mem.set_u32(world + 0x94, 0);
        world
    }
    fn pair(e: &mut Engine, world: u32, word: u32) -> u32 {
        let pair = e.mem.alloc(8);
        e.mem.set_u32(pair, world);
        e.mem.set_u32(pair + 4, word);
        pair
    }
    fn record(e: &mut Engine, addresses: &[u32]) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let calls = Rc::clone(&log);
            let address = *address;
            e.register_double(address, move |_, a| {
                calls.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn queued_operation_or_direct_notification_depends_on_the_worlds_word() {
        Diff::new(entry!(0x00d8_7f60, state_ops::support_96_queued_operation_or_direct_notification_depends_on_the_worlds_word::queued_operation_or_direct_notification_depends_on_the_worlds_word(Ptr, u32)))

            .goes_by_address(&[0x00c9_1160]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let calls = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&calls);
                e.register_double(WORLD_QUEUE_OPERATION, move |e, a| {
                    let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                    log.borrow_mut().push((a[0], record));
                    Ret::default()
                });
                let _notified = record(e, &[NOTIFY_OBJECT]);
                let busy = make_world(e);
                e.mem.set_u32(busy + 0x94, 2);
                let idle = make_world(e);
                let busy_pair = pair(e, busy, 0x77);
                let _idle_pair = pair(e, idle, 0x88);
                e.call(0x00d8_7f00, &args![THIS, busy_pair]);
                args![THIS, busy_pair].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpbroadphase {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    #[test]
    fn hkp_broad_phase_unlock_implementation() {
        Diff::new(entry!(
            0x00d9_7060,
            state_ops::hkpbroadphase::hkp_broad_phase_unlock_implementation(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            for slot in [ENTER_CRITICAL_SECTION, LEAVE_CRITICAL_SECTION] {
                e.register(slot, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, 0x1234_0000);
            e.call(0x00d9_7050, &args![this]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkkdtreebuildingutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const BOUNDS_CONSTANT: u32 = 0x0126_84d0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WRITER_CONSTRUCT: u32 = 0x00df_3110;
    const WRITER_FLUSH: u32 = 0x00df_3160;
    const ALLOCATOR_VTABLE: u32 = 0x0128_0000;
    const ROUTER_CELL: u32 = 0x0127_0800;
    #[test]
    fn hk_kd_tree_building_utils_deallocate_buffers() {
        Diff::new(entry!(
            0x00d9_d840,
            state_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_deallocate_buffers(
                Ptr, i32
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(0x0127_0000, 0x1000);
            for (i, word) in [0x1111_1111u32, 0x2222_2222, 0x3333_3333, 0x4444_4444]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(BOUNDS_CONSTANT + 4 * i as u32, word);
            }
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
            );
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x0900_0002, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(0x0900_0003, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.alloc(bytes).into_ret()
            });
            e.register(0x0900_0004, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(WRITER_CONSTRUCT, |_, _| Ret::default());
            e.register(WRITER_FLUSH, |_, _| Ret::default());

            let buffers = e.mem.alloc(8);
            e.call(0x00d9_d800, &args![buffers, 4u32]);
            let (_first, _second) = (e.mem.u32(buffers), e.mem.u32(buffers + 4));

            args![buffers, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_97_the_listener_functions_pass_this_plus_8_or_null {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
    #[test]
    fn the_listener_functions_pass_this_plus_8_or_null() {
        Diff::new(entry!(0x00d9_e280, state_ops::support_97_the_listener_functions_pass_this_plus_8_or_null::the_listener_functions_pass_this_plus_8_or_null(Ptr, u32)))

            .goes_by_address(&[0x00c9_18e0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(WORLD_ADD_POST_SIMULATION_LISTENER, |_, _| Ret::default());
                e.register(WORLD_REMOVE_POST_SIMULATION_LISTENER, |_, _| Ret::default());

                e.call(0x00d9_e250, &args![0x3000u32, 0x41u32]);
                e.call(0x00d9_e250, &args![0u32, 0x42u32]);
                args![0x4000u32, 0x43u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_97_reorders_its_words {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};

    #[test]
    fn reorders_its_words() {
        Diff::new(entry!(0x00da_6dc0, state_ops::support_97_reorders_its_words::reorders_its_words(u32, u32, u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register_double(0x00da_42b0, |_, a| {
                    assert_eq!(a, [2, 5, 3, 4]);
                    Ret {
                        eax: 0x77,
                        ..Ret::default()
                    }
                });
                args![1u32, 2u32, 3u32, 4u32, 5u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_98_builds_the_object_and_constructs_its_member {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    fn install_allocator(
        e: &mut Engine,
        block: u32,
    ) -> (std::rc::Rc<std::cell::RefCell<Vec<u32>>>, u32) {
        let sizes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let seen = std::rc::Rc::clone(&sizes);
        e.map(block, 0x100);
        e.put_vtable(0x0900_0000, &[0, 0x0900_0100]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x0900_0000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(0x0900_0100, move |_, a| {
            seen.borrow_mut().push(a[1]);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        (sizes, allocator)
    }
    #[test]
    fn builds_the_object_and_constructs_its_member() {
        Diff::new(entry!(0x00db_79c0, state_ops::support_98_builds_the_object_and_constructs_its_member::builds_the_object_and_constructs_its_member() -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (_sizes, _) = install_allocator(e, 0x0800_0000);

                e.register(0x00d8_7790, |e, a| {
                    let object = a[0] - 0xc;
                    assert_eq!(e.mem.u32(object), 0x010c_f7d4);
                    assert_eq!(e.mem.u32(object + 8), 0x010c_f830);
                    Ret::default()
                });

                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdataobjectnative {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops::layouts::{
        HkDataArrayNative, HkDataClassNative, HkDataObjectNative, HkDataWorldNative,
    };
    use engine_typed::havok::{state_ops, HAVOK};
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const MAP_CONSTRUCT: u32 = 0x00d8_7790;
    const REGISTRY_SINGLETON: u32 = 0x0126_8b08;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const OTHER_SLOT_DOUBLE: u32 = 0x0910_0007;
    const SLOT_DOUBLE: u32 = 0x0910_0006;
    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    fn stub(e: &mut Engine, address: u32, eax: u32) {
        e.register_double(address, move |_, _| answer(eax));
    }
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    const MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
    const MAP_INSERT: u32 = 0x00d8_74d0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_allocator(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_SIZED_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        stub(e, MEMORY_ROUTER, router);
        e.register(ALLOCATE_DOUBLE, |e, a| {
            answer(if a[1] == 0xdead { 0 } else { e.mem.alloc(a[1]) })
        });
        stub(e, FREE_SLOT_DOUBLE, 0);
        stub(e, FREE_SIZED_DOUBLE, 0);
        allocator
    }
    const ALLOCATE_DOUBLE: u32 = 0x0910_0001;
    const FREE_SIZED_DOUBLE: u32 = 0x0910_0003;
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    const CLASS_ACCESSOR_INIT_PAIR: u32 = 0x00d8_73b0;
    const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;
    const CLASS_ACCESSOR_COPY: u32 = 0x00d8_73d0;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;
    const CLASS_HAS_VTABLE: u32 = 0x00d4_70f0;
    const ERROR_OBJECT: u32 = 0x0126_8360;
    const STREAM_CONSTRUCT: u32 = 0x00cb_1600;
    const STREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const STREAM_WRITE_POINTER: u32 = 0x00cc_0120;
    const STREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
    fn install_class_names(e: &mut Engine) {
        e.register(CLASS_GET_NAME, |_, a| answer(a[0] + 0x5000));
    }
    fn install_has_vtable(e: &mut Engine, with_vtable: &'static [u32]) {
        e.register_double(CLASS_HAS_VTABLE, move |e, a| {
            e.mem.set_u8(a[1], u8::from(with_vtable.contains(&a[0])));
            answer(a[1])
        });
    }
    fn install_reporting(e: &mut Engine) -> u32 {
        stub(e, STREAM_CONSTRUCT, 0);
        e.register(STREAM_WRITE_TEXT, |_, a| answer(a[0]));
        e.register(STREAM_WRITE_POINTER, |_, a| answer(a[0]));
        stub(e, STREAM_DESTRUCT, 0);
        let error_object = object_with(e, &[(0xc, REPORT_DOUBLE)]);
        e.mem.set_u32(ERROR_OBJECT, error_object);
        stub(e, REPORT_DOUBLE, 0);
        error_object
    }
    const REPORT_DOUBLE: u32 = 0x0910_0004;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const CLASS_GET_FLAGS: u32 = 0x00d4_7280;
    const FIND_CLASS_DOUBLE: u32 = 0x0910_0005;
    fn class_native(e: &mut Engine, hk_class: u32, world: u32) -> u32 {
        let class = e.mem.alloc(0x14);
        e.mem.set_u32(class + 0xc, hk_class);
        e.mem.set_u32(class + 0x10, world);
        class
    }
    const CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;
    const CLASS_GET_PARENT: u32 = 0x00d4_6d50;
    fn finding_world(e: &mut Engine) -> u32 {
        e.register(FIND_CLASS_DOUBLE, |_, a| answer(a[1] + 0x100));
        object_with(e, &[(0x24, FIND_CLASS_DOUBLE)])
    }
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    fn named_object(e: &mut Engine, name: u32, parent: u32) -> u32 {
        let object = object_with(e, &[(8, SLOT_DOUBLE), (0x10, OTHER_SLOT_DOUBLE)]);
        e.mem.set_u32(object + 0x20, name);
        e.mem.set_u32(object + 0x24, parent);
        object
    }
    const CLASS_GET_DECLARED_MEMBER_INDEX_BY_NAME: u32 = 0x00d4_7080;
    const CLASS_GET_MEMBER_INDEX_BY_NAME: u32 = 0x00d4_7030;
    const CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00d4_6f70;
    const CLASS_GET_NUM_MEMBERS: u32 = 0x00d4_6f00;
    fn object_native(e: &mut Engine, object: u32, class: u32, world: u32) -> u32 {
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 0xc, object);
        e.mem.set_u32(this + 0x10, class);
        e.mem.set_u32(this + 0x14, world);
        this
    }
    #[allow(clippy::too_many_arguments)] // Fields of the native array fixture.
    fn array_native(
        e: &mut Engine,
        world: u32,
        data: u32,
        count: u32,
        stride: u32,
        member_type: u32,
        class: u32,
        tuple_size: u32,
    ) -> u32 {
        let this = e.mem.alloc(0x2c);
        for (offset, value) in [
            (0xc, world),
            (0x10, data),
            (0x14, count),
            (0x18, stride),
            (0x1c, member_type),
            (0x20, class),
            (0x28, tuple_size),
        ] {
            e.mem.set_u32(this + offset, value);
        }
        this
    }
    const CLASS_GET_MEMBER: u32 = 0x00d4_6f20;
    fn member_record(e: &mut Engine, name: u32, member_type: u8, subtype: u8, flags: u16) -> u32 {
        let member = e.mem.alloc(0x20);
        e.mem.set_u32(member, name);
        e.mem.set_u8(member + 0xc, member_type);
        e.mem.set_u8(member + 0xd, subtype);
        e.mem.set_u16(member + 0x10, flags);
        member
    }
    #[test]
    fn hk_data_world_native_constructor() {
        Diff::new(entry!(
            0x00db_b360,
            state_ops::hkdataobjectnative::hk_data_world_native_constructor(
                Ptr<HkDataWorldNative>,
            ) -> Ptr<
                HkDataWorldNative,
            >
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            stub(e, MAP_CONSTRUCT, 0);
            stub(e, ADD_REFERENCE, 0);
            stub(e, REMOVE_REFERENCE, 0);
            let singleton = object_with(e, &[(0x10, SLOT_DOUBLE), (0x14, OTHER_SLOT_DOUBLE)]);
            e.mem.set_u32(REGISTRY_SINGLETON, singleton);
            stub(e, SLOT_DOUBLE, 0xaaa0);
            stub(e, OTHER_SLOT_DOUBLE, 0xbbb0);
            let this = e.mem.alloc(0x28);
            e.mem.set_u32(this + 8, 0x1111);
            e.mem.set_u32(this + 0xc, 0x2222);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_native_set_class_registry() {
        Diff::new(entry!(
            0x00db_b490,
            state_ops::hkdataobjectnative::hk_data_world_native_set_class_registry(
                Ptr<HkDataWorldNative>,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            stub(e, ADD_REFERENCE, 0);
            stub(e, REMOVE_REFERENCE, 0);
            let this = e.mem.alloc(0x28);
            args![this, 0x3333u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_native_find_class() {
        Diff::new(entry!(
            0x00db_b520,
            state_ops::hkdataobjectnative::hk_data_world_native_find_class(
                Ptr<HkDataWorldNative>,
                u32,
            ) -> Ptr<
                HkDataClassNative,
            >
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_allocator(e);
            stub(e, MAP_GET_WITH_DEFAULT, 0x4444);
            stub(e, MAP_INSERT, 0);
            let registry = object_with(e, &[(0x10, SLOT_DOUBLE)]);
            stub(e, SLOT_DOUBLE, 0x7000);
            let this = e.mem.alloc(0x28);
            e.mem.set_u32(this + 8, registry);
            args![this, 0x5555u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_native_find_object() {
        Diff::new(entry!(
            0x00db_b5a0,
            state_ops::hkdataobjectnative::hk_data_world_native_find_object(
                Ptr<HkDataWorldNative>,
                Ptr,
                u32,
            ) -> Ptr
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d8_73b0, 0x00db_a760])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_allocator(e);
            stub(e, CLASS_ACCESSOR_INIT_PAIR, 0);
            stub(e, DATA_OBJECT_CONSTRUCT, 0);
            let registry = object_with(e, &[(0x10, SLOT_DOUBLE)]);
            stub(e, SLOT_DOUBLE, 0x6000);
            let this = e.mem.alloc(0x28);
            e.mem.set_u32(this + 0xc, registry);
            let handle = e.mem.alloc(8);
            e.mem.set_u32(handle, 0x7000);
            let out = e.mem.alloc(8);
            args![this, out, handle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_native_get_contents() {
        Diff::new(entry!(
            0x00db_b620,
            state_ops::hkdataobjectnative::hk_data_world_native_get_contents(
                Ptr<HkDataWorldNative>,
                Ptr,
            ) -> Ptr
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d8_73d0, 0x00db_a760])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_allocator(e);
            stub(e, CLASS_ACCESSOR_COPY, 0);
            stub(e, DATA_OBJECT_CONSTRUCT, 0);
            let this = e.mem.alloc(0x28);
            let out = e.mem.alloc(8);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_native_set_contents() {
        Diff::new(entry!(
            0x00db_b730,
            state_ops::hkdataobjectnative::hk_data_world_native_set_contents(
                Ptr<HkDataWorldNative>,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00d4_70f0, 0x00d4_6d40])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_reporting(e);
            install_class_names(e);
            install_has_vtable(e, &[0x2000]);
            let instance_registry = object_with(e, &[(0x10, SLOT_DOUBLE)]);
            let class_registry = object_with(e, &[(0x10, OTHER_SLOT_DOUBLE)]);
            e.register(SLOT_DOUBLE, |_, a| {
                answer(if a[1] == 0x7001 { 0 } else { 0x3000 })
            });
            e.register(OTHER_SLOT_DOUBLE, |_, a| answer(a[1] + 1));
            let this = e.mem.alloc(0x28);
            e.mem.set_u32(this + 8, class_registry);
            e.mem.set_u32(this + 0xc, instance_registry);
            args![this, 0x7000u32, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_world_native_find_all_classes() {
        Diff::new(entry!(
            0x00db_b840,
            state_ops::hkdataobjectnative::hk_data_world_native_find_all_classes(
                Ptr<HkDataWorldNative>,
                u32,
            )
        ))
        .goes_by_address(&[0x00d4_7280, 0x00d4_6d40, 0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _allocator = install_allocator(e);
            install_class_names(e);
            let registry = object_with(e, &[(0x14, SLOT_DOUBLE)]);

            e.register(SLOT_DOUBLE, |e, a| {
                let data = e.mem.alloc(16);
                for (i, class) in [0x1000u32, 0x1001, 0x1002].into_iter().enumerate() {
                    e.mem.set_u32(data + 4 * i as u32, class);
                }
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 4, 3);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });

            e.register_double(CLASS_GET_FLAGS, |e, a| {
                let flags = e.mem.alloc(4);
                e.mem.set_u8(flags, u8::from(a[0] == 0x1001));
                answer(flags)
            });
            let world = object_with(e, &[(0x24, FIND_CLASS_DOUBLE)]);
            e.register(FIND_CLASS_DOUBLE, |_, a| answer(a[1] + 0x100));
            e.mem.set_u32(world + 8, registry);

            let out = e.mem.alloc(12);
            e.register_double(ARRAY_GROW, |e, a| {
                let data = e.mem.alloc(32);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });
            args![world, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_class_native_get_name() {
        Diff::new(entry!(
            0x00db_b920,
            state_ops::hkdataobjectnative::hk_data_class_native_get_name(
                Ptr<HkDataClassNative>,
            ) -> u32
        ))
        .goes_by_address(&[0x00d4_6d40])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register(CLASS_GET_NAME, |_, a| answer(a[0] + 1));
            let this = class_native(e, 0x6000, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_class_native_get_version() {
        Diff::new(entry!(
            0x00db_b930,
            state_ops::hkdataobjectnative::hk_data_class_native_get_version(
                Ptr<HkDataClassNative>,
            ) -> u32
        ))
        .goes_by_address(&[0x00d4_7120])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register(CLASS_GET_DESCRIBED_VERSION, |_, a| answer(a[0] + 2));
            let this = class_native(e, 0x6000, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_class_native_get_parent() {
        Diff::new(entry!(
            0x00db_b940,
            state_ops::hkdataobjectnative::hk_data_class_native_get_parent(
                Ptr<HkDataClassNative>,
            ) -> u32
        ))
        .goes_by_address(&[0x00d4_6d50, 0x00d4_6d40])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_class_names(e);
            let world = finding_world(e);
            e.register(CLASS_GET_PARENT, |_, a| {
                answer(if a[0] == 0x6000 { 0x6100 } else { 0 })
            });
            let this = class_native(e, 0x6000, world);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_class_native_is_super_class() {
        Diff::new(entry!(
            0x00db_b970,
            state_ops::hkdataobjectnative::hk_data_class_native_is_super_class(
                Ptr<HkDataClassNative>,
                Ptr,
                u32,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register(SLOT_DOUBLE, |e, a| answer(e.mem.u32(a[0] + 0x20)));
            e.register(OTHER_SLOT_DOUBLE, |e, a| answer(e.mem.u32(a[0] + 0x24)));
            e.register(STRING_COMPARE, |_, a| answer(u32::from(a[0] != a[1])));
            let this = named_object(e, 2, 0);
            let grandparent = named_object(e, 2, 0);
            let parent = named_object(e, 3, grandparent);
            let child = named_object(e, 4, parent);
            let out = e.mem.alloc(4);
            e.mem.set_u8(out, 0xff);
            args![this, out, child].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_class_native_get_num_declared_members() {
        Diff::new(entry!(
            0x00db_b9d0,
            state_ops::hkdataobjectnative::hk_data_class_native_get_num_declared_members(
                Ptr<HkDataClassNative>,
            )
                -> i32
        ))
        .goes_by_address(&[0x00d4_6f70])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |_, a| answer(a[0] + 3));
            e.register(CLASS_GET_NUM_MEMBERS, |_, a| answer(a[0] + 4));
            e.register(CLASS_GET_DECLARED_MEMBER_INDEX_BY_NAME, |_, a| {
                answer(a[0] + a[1])
            });
            e.register(CLASS_GET_MEMBER_INDEX_BY_NAME, |_, a| answer(a[0] ^ a[1]));
            let this = class_native(e, 0x6000, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_class_native_get_declared_member_index_by_name() {
        Diff::new(entry!(0x00db_b9e0, state_ops::hkdataobjectnative::hk_data_class_native_get_declared_member_index_by_name(Ptr<HkDataClassNative>, u32) -> i32))

            .goes_by_address(&[0x00d4_7080]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |_, a| answer(a[0] + 3));
                e.register(CLASS_GET_NUM_MEMBERS, |_, a| answer(a[0] + 4));
                e.register(CLASS_GET_DECLARED_MEMBER_INDEX_BY_NAME, |_, a| {
                    answer(a[0] + a[1])
                });
                e.register(CLASS_GET_MEMBER_INDEX_BY_NAME, |_, a| answer(a[0] ^ a[1]));
                let this = class_native(e, 0x6000, 0);
                assert_eq!(e.call(0x00db_b9d0, &args![this]).u32(), 0x6003);
                assert_eq!(e.call(0x00db_b9f0, &args![this]).u32(), 0x6004);
                args![this, 0x10u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_data_class_native_get_num_members() {
        Diff::new(entry!(
            0x00db_b9f0,
            state_ops::hkdataobjectnative::hk_data_class_native_get_num_members(
                Ptr<HkDataClassNative>,
            ) -> i32
        ))
        .goes_by_address(&[0x00d4_6f00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |_, a| answer(a[0] + 3));
            e.register(CLASS_GET_NUM_MEMBERS, |_, a| answer(a[0] + 4));
            e.register(CLASS_GET_DECLARED_MEMBER_INDEX_BY_NAME, |_, a| {
                answer(a[0] + a[1])
            });
            e.register(CLASS_GET_MEMBER_INDEX_BY_NAME, |_, a| answer(a[0] ^ a[1]));
            let this = class_native(e, 0x6000, 0);
            assert_eq!(e.call(0x00db_b9d0, &args![this]).u32(), 0x6003);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_class_native_get_member_index_by_name() {
        Diff::new(entry!(
            0x00db_ba00,
            state_ops::hkdataobjectnative::hk_data_class_native_get_member_index_by_name(
                Ptr<HkDataClassNative>,
                u32,
            )
                -> i32
        ))
        .goes_by_address(&[0x00d4_7030])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |_, a| answer(a[0] + 3));
            e.register(CLASS_GET_NUM_MEMBERS, |_, a| answer(a[0] + 4));
            e.register(CLASS_GET_DECLARED_MEMBER_INDEX_BY_NAME, |_, a| {
                answer(a[0] + a[1])
            });
            e.register(CLASS_GET_MEMBER_INDEX_BY_NAME, |_, a| answer(a[0] ^ a[1]));
            let this = class_native(e, 0x6000, 0);
            assert_eq!(e.call(0x00db_b9d0, &args![this]).u32(), 0x6003);
            assert_eq!(e.call(0x00db_b9f0, &args![this]).u32(), 0x6004);
            assert_eq!(e.call(0x00db_b9e0, &args![this, 0x10u32]).u32(), 0x6010);
            args![this, 0x0fu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_get_handle() {
        Diff::new(entry!(
            0x00db_ba50,
            state_ops::hkdataobjectnative::hk_data_object_native_get_handle(
                Ptr<HkDataObjectNative>,
                Ptr,
            ) -> Ptr
        ))
        .goes_by_address(&[0x00d4_70f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_has_vtable(e, &[0x6100]);
            let plain = object_native(e, 0x7000, 0x6000, 0);
            let _virtual_object = object_native(e, 0x7001, 0x6100, 0);
            let out = e.mem.alloc(8);
            args![plain, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_get_class() {
        Diff::new(entry!(
            0x00db_ba80,
            state_ops::hkdataobjectnative::hk_data_object_native_get_class(
                Ptr<HkDataObjectNative>,
            ) -> u32
        ))
        .goes_by_address(&[0x00d4_6d40])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_class_names(e);
            let world = finding_world(e);
            let this = object_native(e, 0x7000, 0x6000, world);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_is_valid() {
        Diff::new(entry!(
            0x00db_bb20,
            state_ops::hkdataobjectnative::hk_data_object_native_is_valid(
                Ptr<HkDataObjectNative>,
                i32,
            ) -> bool
        ))
        .goes_by_address(&[0x00d4_6f00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            stub(e, CLASS_GET_NUM_MEMBERS, 3);
            let this = object_native(e, 0x7000, 0x6000, 0);
            args![this, 2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_get_member_value() {
        Diff::new(entry!(
            0x00db_bb40,
            state_ops::hkdataobjectnative::hk_data_object_native_get_member_value(
                Ptr<HkDataObjectNative>,
                Ptr,
                u32,
            )
                -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register(SLOT_DOUBLE, |_, a| answer(a[1] + 0x10));
            let this = object_with(e, &[(0x20, SLOT_DOUBLE)]);
            let out = e.mem.alloc(8);
            args![this, out, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn two_shared_getters_read_the_fields() {
        Diff::new(entry!(
            0x00db_bc10,
            state_ops::hkdataobjectnative::two_shared_getters_read_the_fields(
                Ptr<HkDataArrayNative>,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = e.mem.alloc(0x2c);
            e.mem.set_u32(this + 0x14, 0x1414);
            e.mem.set_u32(this + 0x24, 0x2424);
            assert_eq!(e.call(0x00db_bc00, &args![this]).u32(), 0x2424);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_array_native_get_class() {
        Diff::new(entry!(
            0x00db_bc20,
            state_ops::hkdataobjectnative::hk_data_array_native_get_class(
                Ptr<HkDataArrayNative>,
            ) -> u32
        ))
        .goes_by_address(&[0x00d4_6d40])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_class_names(e);
            let world = finding_world(e);
            let array = array_native(e, world, 0, 0, 0, 0, 0x6000, 0);
            args![array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_get_member_name() {
        Diff::new(entry!(
            0x00db_be30,
            state_ops::hkdataobjectnative::hk_data_object_native_get_member_name(
                Ptr<HkDataObjectNative>,
                u32,
            )
                -> u32
        ))
        .goes_by_address(&[0x00d4_6f20])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let member = member_record(e, 0x9100, 0, 0, 0);
            e.register_double(CLASS_GET_MEMBER, move |_, a| {
                answer(if a[1] == 2 { member } else { 0 })
            });
            let this = object_native(e, 0x7000, 0x6000, 0);
            args![this, 2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_ref_counted_scalar_deleting_destructor() {
        Diff::new(entry!(0x00db_be50, state_ops::hkdataobjectnative::hk_data_ref_counted_scalar_deleting_destructor(Ptr, u8) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let _allocator = install_allocator(e);
                let this = e.mem.alloc(0x20);
                e.mem.set_u16(this + 4, 0x18);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpackfilewriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    const SNPRINTF: u32 = 0x00cb_0f60;
    const SOURCE_OBJECT_GLOBAL: u32 = 0x0126_8b08;
    const SETTER_DOUBLE: u32 = 0x0900_0023;
    const SOURCE_DOUBLE: u32 = 0x0900_0022;
    const MAP_FIND_KEY: u32 = 0x00cb_18f0;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
    const STRING_MAP_LOOKUP: u32 = 0x00d8_7650;
    fn install_allocator(e: &mut Engine) -> u32 {
        e.register_double(FREE_BLOCK_DOUBLE, |_, _| Ret::default());
        e.register_double(FREE_DATA_DOUBLE, |_, _| Ret::default());
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 8, FREE_BLOCK_DOUBLE);
        e.mem.set_u32(table + 0x10, FREE_DATA_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        allocator
    }
    fn install_maps(e: &mut Engine) -> Store {
        let store: Store = Rc::default();
        let inserts = Rc::clone(&store);
        e.register_double(MAP_INSERT, move |_, a| {
            inserts.borrow_mut().insert((a[0], a[2]), a[3]);
            Ret::default()
        });
        let gets = Rc::clone(&store);
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: gets.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
            ..Ret::default()
        });
        let finds = Rc::clone(&store);
        e.register_double(MAP_FIND_KEY, move |e, a| {
            let present = finds.borrow().contains_key(&(a[0], a[1]));
            Ret {
                eax: if present { 0 } else { e.mem.u32(a[0] + 8) + 1 },
                ..Ret::default()
            }
        });
        let string_inserts = Rc::clone(&store);
        e.register_double(STRING_MAP_INSERT, move |_, a| {
            string_inserts.borrow_mut().insert((a[0], a[1]), a[2]);
            Ret::default()
        });
        let string_gets = Rc::clone(&store);
        e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: string_gets
                .borrow()
                .get(&(a[0], a[1]))
                .copied()
                .unwrap_or(a[2]),
            ..Ret::default()
        });
        let lookups = Rc::clone(&store);
        e.register_double(STRING_MAP_LOOKUP, move |e, a| {
            let value = lookups.borrow().get(&(a[0], a[1])).copied();
            if let Some(value) = value {
                e.mem.set_u32(a[2], value);
            }
            Ret {
                eax: u32::from(value.is_none()),
                ..Ret::default()
            }
        });
        store
    }
    fn writer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0xd0);
        e.mem.set_u32(this + 0x1c, 7);
        e.mem.set_u32(this + 0xa4, 7);
        this
    }
    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0012;
    const FREE_DATA_DOUBLE: u32 = 0x0900_0013;
    type Store = Rc<RefCell<HashMap<(u32, u32), u32>>>;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MULTI_MAP_CONSTRUCT: u32 = 0x00dc_9e70;
    const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
    fn install_construct_doubles(e: &mut Engine) {
        for address in [
            MAP_RESERVE,
            STRING_MAP_CONSTRUCT,
            MULTI_MAP_CONSTRUCT,
            MAP_INSERT,
        ] {
            e.register_double(address, |_, _| Ret::default());
        }
    }
    #[test]
    fn hkp_packfile_writer_get_current_version() {
        Diff::new(entry!(0x00db_da20, state_ops::hkpackfilewriter::hkp_packfile_writer_get_current_version(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.register_double(SNPRINTF, |_, _| Ret {
                    eax: 21,
                    ..Ret::default()
                });
                args![0x4000u32, 64u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_packfile_writer_set_contents() {
        Diff::new(entry!(
            0x00db_da50,
            state_ops::hkpackfilewriter::hkp_packfile_writer_set_contents(Ptr, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register_double(SETTER_DOUBLE, |_, _| Ret::default());
            e.register_double(SOURCE_DOUBLE, |_, _| Ret {
                eax: 0x5555,
                ..Ret::default()
            });
            let source_table = e.mem.alloc(0x20);
            e.mem.set_u32(source_table + 0x14, SOURCE_DOUBLE);
            let source = e.mem.alloc(0x10);
            e.mem.set_u32(source, source_table);
            e.mem.set_u32(SOURCE_OBJECT_GLOBAL, source);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(table + 0xc, SETTER_DOUBLE);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this, table);
            args![this, 0x11u32, 0x22u32, 0x33u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_packfile_writer_add_import() {
        Diff::new(entry!(
            0x00db_da80,
            state_ops::hkpackfilewriter::hkp_packfile_writer_add_import(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_allocator(e);
            let store = install_maps(e);
            let this = writer(e);
            let writes = e.mem.alloc(0x18 * 3);
            e.mem.set_u32(this + 8, writes);
            store.borrow_mut().insert((this + 0x14, 0x500), 2);
            args![this, 0x500u32, 0x600u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_packfile_writer_add_export() {
        Diff::new(entry!(
            0x00db_dae0,
            state_ops::hkpackfilewriter::hkp_packfile_writer_add_export(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _allocator = install_allocator(e);
            let _store = install_maps(e);
            let this = writer(e);
            args![this, 0x500u32, 0x600u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_packfile_writer_construct() {
        Diff::new(entry!(0x00db_e4d0, state_ops::hkpackfilewriter::hkp_packfile_writer_construct(Ptr) -> Ptr))

            .goes_by_address(&[0x00c8_5750,0x00dc_9e70]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let _allocator = install_allocator(e);
                install_construct_doubles(e);
                let this = e.mem.alloc(0xd0);
                for offset in (0..0xd0).step_by(4) {
                    e.mem.set_u32(this + offset, 0xdead_beef);
                }
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkp1dbilateralconstraintbuildjacobian {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const AXES: u32 = 0x0126_8370;
    const HEADER_ADDEND: u32 = 0x010c_9300;
    const ONES: u32 = 0x010e_c7f0;
    fn store(e: &mut Engine, address: u32, lanes: Lanes) {
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *value);
        }
    }
    type Lanes = [f32; 4];
    fn cursor(e: &mut Engine) -> (u32, u32) {
        let buffer = e.mem.alloc(0x100);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, buffer);
        (cursor, buffer)
    }
    fn load(e: &Engine, address: u32) -> Lanes {
        [0, 1, 2, 3].map(|lane| e.mem.f32(address + 4 * lane))
    }
    fn atoms(e: &mut Engine, rows: [Lanes; 3]) -> u32 {
        let atoms = e.mem.alloc(0x40);
        for (i, row) in rows.iter().enumerate() {
            store(e, atoms + 0x10 * i as u32, *row);
        }
        atoms
    }
    fn data(e: &mut Engine, at_20: f32, at_24: f32) -> u32 {
        let first = body(e, [1.0, 0.0, 0.0], [1.0, 1.0, 1.0, 2.0]);
        let second = body(e, [0.0, 2.0, 0.0], [1.0, 1.0, 1.0, 3.0]);
        let data = e.mem.alloc(0x40);
        e.mem.set_f32(data + 0x20, at_20);
        e.mem.set_f32(data + 0x24, at_24);
        e.mem.set_u32(data + 0x30, first);
        e.mem.set_u32(data + 0x34, second);
        data
    }
    fn body(e: &mut Engine, position: [f32; 3], mass: Lanes) -> u32 {
        let body = e.mem.alloc(0x80);
        store(e, body + 0x30, mass);
        store(e, body + 0x40, [position[0], position[1], position[2], 0.0]);
        store(e, body + 0x50, [1.0, 0.0, 0.0, 0.0]);
        store(e, body + 0x60, [0.0, 1.0, 0.0, 0.0]);
        store(e, body + 0x70, [0.0, 0.0, 1.0, 0.0]);
        body
    }
    #[test]
    fn hk_add_velocity_build_jacobian() {
        Diff::new(entry!(
            0x00dc_edd0,
            state_ops::hkp1dbilateralconstraintbuildjacobian::hk_add_velocity_build_jacobian(
                u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(HEADER_ADDEND, 8);
            e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
            e.map(ONES, 16);
            store(e, ONES, [1.0; 4]);
            e.map(AXES, 48);
            store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
            store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

            let (cursor, _buffer) = cursor(e);
            let vector = e.mem.alloc(0x10);
            store(e, vector, [2.0, 3.0, 4.0, 5.0]);
            args![vector, 0x1234u32, cursor].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_set_center_of_mass_build_jacobian() {
        Diff::new(entry!(
            0x00dc_ee10,
            state_ops::hkp1dbilateralconstraintbuildjacobian::hk_set_center_of_mass_build_jacobian(
                u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(HEADER_ADDEND, 8);
            e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
            e.map(ONES, 16);
            store(e, ONES, [1.0; 4]);
            e.map(AXES, 48);
            store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
            store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

            let (cursor, _buffer) = cursor(e);
            let first = e.mem.alloc(0x30);
            let second = e.mem.alloc(0x30);
            for row in 0..3u32 {
                store(e, first + 0x10 * row, [row as f32 + 1.0; 4]);
                store(e, second + 0x10 * row, [row as f32 + 10.0; 4]);
            }
            args![first, second, cursor].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn scaled_records_agree_and_differ_in_the_header_and_cursor() {
        Diff::new(entry!(0x00dc_f460, state_ops::hkp1dbilateralconstraintbuildjacobian::scaled_records_agree_and_differ_in_the_header_and_cursor(u32, u32, u32, f32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(HEADER_ADDEND, 8);
                e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
                e.map(ONES, 16);
                store(e, ONES, [1.0; 4]);
                e.map(AXES, 48);
                store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
                store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

                let data = data(e, 0.5, 4.0);
                let atoms = atoms(e, [[0.0; 4], [0.0; 4], [0.0, 0.0, 1.0, 0.0]]);
                let plain = e.mem.alloc(0x100);
                e.call(0x00dc_f720, &args![atoms, data, plain, 3.0f32]);
                assert_eq!(load(e, plain + 0x10)[..3], [0.0, 1.0, 0.0]);
                assert_eq!(load(e, plain + 0x20)[..3], [2.0, 0.0, 0.0]);
                assert_eq!(e.mem.f32(plain + 0x2c), 10.0);
                assert_eq!(e.mem.f32(plain + 0x1c), 0.4);
                assert_eq!(e.mem.f32(plain + 0xc), 1.5);

                assert_eq!(e.mem.f32(plain), 0.0);

                let orphan = e.mem.alloc(0x100);
                args![atoms, data, orphan, 3.0f32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn scaled_records_agree_and_differ_in_the_header_and_cursor_ov2() {
        Diff::new(entry!(0x00dc_f5b0, state_ops::hkp1dbilateralconstraintbuildjacobian::scaled_records_agree_and_differ_in_the_header_and_cursor_ov2(u32, u32, u32, f32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(HEADER_ADDEND, 8);
                e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
                e.map(ONES, 16);
                store(e, ONES, [1.0; 4]);
                e.map(AXES, 48);
                store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
                store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

                let data = data(e, 0.5, 4.0);
                let atoms = atoms(e, [[0.0; 4], [0.0; 4], [0.0, 0.0, 1.0, 0.0]]);
                let plain = e.mem.alloc(0x100);
                e.call(0x00dc_f720, &args![atoms, data, plain, 3.0f32]);
                assert_eq!(load(e, plain + 0x10)[..3], [0.0, 1.0, 0.0]);
                assert_eq!(load(e, plain + 0x20)[..3], [2.0, 0.0, 0.0]);
                assert_eq!(e.mem.f32(plain + 0x2c), 10.0);
                assert_eq!(e.mem.f32(plain + 0x1c), 0.4);
                assert_eq!(e.mem.f32(plain + 0xc), 1.5);

                assert_eq!(e.mem.f32(plain), 0.0);

                let orphan = e.mem.alloc(0x100);
                e.call(0x00dc_f460, &args![atoms, data, orphan, 3.0f32]);
                for offset in [0x0c, 0x1c, 0x2c, 0x10, 0x20] {
                    assert_eq!(e.mem.u32(orphan + offset), e.mem.u32(plain + offset));
                }

                let (cursor, _buffer) = cursor(e);
                args![atoms, data, cursor, 3.0f32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn scaled_records_agree_and_differ_in_the_header_and_cursor_ov3() {
        Diff::new(entry!(0x00dc_f720, state_ops::hkp1dbilateralconstraintbuildjacobian::scaled_records_agree_and_differ_in_the_header_and_cursor_ov3(u32, u32, u32, f32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(HEADER_ADDEND, 8);
                e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
                e.map(ONES, 16);
                store(e, ONES, [1.0; 4]);
                e.map(AXES, 48);
                store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
                store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

                let data = data(e, 0.5, 4.0);
                let atoms = atoms(e, [[0.0; 4], [0.0; 4], [0.0, 0.0, 1.0, 0.0]]);
                let plain = e.mem.alloc(0x100);
                args![atoms, data, plain, 3.0f32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk1d_linear_bilateral_constraint_user_tau_build_jacobian() {
        Diff::new(entry!(0x00dc_f880, state_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_linear_bilateral_constraint_user_tau_build_jacobian(u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(HEADER_ADDEND, 8);
                e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
                e.map(ONES, 16);
                store(e, ONES, [1.0; 4]);
                e.map(AXES, 48);
                store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
                store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

                let (cursor, _buffer) = cursor(e);
                let data = data(e, 0.5, 4.0);
                let atoms = atoms(e, [[0.0; 4], [0.0, 0.0, 2.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);
                e.mem.set_f32(atoms + 0x30, 7.0);
                e.mem.set_u32(atoms + 0x34, 0x7f80_0001);
                args![atoms, data, cursor].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk1d_linear_limit_build_jacobian() {
        Diff::new(entry!(
            0x00dc_fa30,
            state_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_linear_limit_build_jacobian(
                u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(HEADER_ADDEND, 8);
            e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
            e.map(ONES, 16);
            store(e, ONES, [1.0; 4]);
            e.map(AXES, 48);
            store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
            store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

            let (cursor, _buffer) = cursor(e);
            let data = data(e, 0.5, 4.0);
            let atoms = atoms(e, [[0.0; 4], [0.0, 0.0, 2.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);
            e.mem.set_f32(atoms + 0x30, 8.0);
            e.mem.set_f32(atoms + 0x34, 6.0);
            args![atoms, data, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmoppraybundlevirtualmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const ALL_BITS: u32 = 0x010c_e1c0;
    const FLOAT_16: u32 = 0x0101_e57c;
    const FLOAT_2: u32 = 0x0101_62c0;
    const FLOAT_255: u32 = 0x0102_3cd8;
    const FLOAT_4: u32 = 0x0101_e570;
    const FLOAT_510: u32 = 0x010d_7ba0;
    const FLOAT_8: u32 = 0x0102_918c;
    const INIT_FLAG: u32 = 0x0126_9cbe;
    const ONES: u32 = 0x010c_7170;
    const ONE_FLOAT: u32 = 0x0101_2068;
    const RAY_LANE_MASKS: u32 = 0x010c_92e0;
    const SCALE_DOUBLE: u32 = 0x010d_5198;
    const SIGN_BITS: u32 = 0x010c_44d0;
    fn splat(word: u32) -> Lanes {
        [word; 4]
    }
    fn st(e: &mut Engine, address: u32, v: Lanes) {
        for (lane, word) in v.iter().enumerate() {
            e.mem.set_u32(address.wrapping_add(4 * lane as u32), *word);
        }
    }
    type Lanes = [u32; 4];
    #[test]
    fn copies_of_the_state_and_the_block() {
        Diff::new(entry!(
            0x00dd_4a90,
            state_ops::hkpmoppraybundlevirtualmachine::copies_of_the_state_and_the_block(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (address, value) in [
                (ONE_FLOAT, 1.0),
                (FLOAT_255, 255.0),
                (FLOAT_510, 510.0),
                (FLOAT_2, 2.0),
                (FLOAT_4, 4.0),
                (FLOAT_8, 8.0),
                (FLOAT_16, 16.0),
            ] {
                e.mem.set_f32(address, value);
            }
            e.mem.set_f64(SCALE_DOUBLE, 1.0 / 65536.0);
            st(e, ALL_BITS, splat(u32::MAX));
            st(e, ONES, splat(1.0f32.to_bits()));
            st(e, SIGN_BITS, splat(0x8000_0000));
            for (lane, bit) in [1u32, 2, 4, 8].into_iter().enumerate() {
                e.mem.set_u32(RAY_LANE_MASKS + 4 * lane as u32, bit);
            }
            e.mem.set_u8(INIT_FLAG, 1);

            let (source, dest) = (0x0100_2000, 0x0100_2100);
            for i in 0..0x70 {
                e.mem.set_u8(source + i, i as u8 + 1);
            }
            e.call(0x00dd_4a50, &args![dest, source]);
            for i in 0..0x38 {
                let expected = if (0x14..0x20).contains(&i) {
                    0
                } else {
                    i as u8 + 1
                };
                assert_eq!(e.mem.u8(dest + i), expected, "state byte {i:#x}");
            }
            let block_dest = 0x0100_2200;
            args![block_dest, source].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_six_words_are_copied_to_the_two_offsets {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    fn source(e: &mut Engine) -> u32 {
        let at = e.mem.alloc(0x20);
        for i in 0..8 {
            e.mem.set_u32(at + 4 * i, 0x10 + i);
        }
        at
    }
    #[test]
    fn six_words_are_copied_to_the_two_offsets() {
        Diff::new(entry!(0x00dd_4b40, state_ops::support_98_six_words_are_copied_to_the_two_offsets::six_words_are_copied_to_the_two_offsets(u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let src = source(e);
                let this = e.mem.alloc(0x60);
                e.call(0x00dd_4b10, &args![this, src]);
                args![this, src].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmoppcompiler {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ASSEMBLER_CONSTRUCTOR: u32 = 0x00e0_90c0;
    const ASSEMBLER_DESTRUCTOR: u32 = 0x00e0_9450;
    const EASY_ALLOC: u32 = 0x00c8_5690;
    const EASY_FREE: u32 = 0x00c8_56c0;
    const GENERATOR_CONSTRUCTOR: u32 = 0x00e0_65f0;
    const GENERATOR_DESTRUCTOR: u32 = 0x00e0_6650;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const MEM_SET: u32 = 0x00ec_61c0;
    const SETTINGS_COPY: u32 = 0x00dd_5170;
    const SETTINGS_RESET: u32 = 0x00dd_5150;
    const SPLITTER_CONSTRUCTOR: u32 = 0x00e0_9ba0;
    const SPLITTER_DESTRUCTOR: u32 = 0x00e0_9bd0;
    const ALLOCATE_SLOT: u32 = 0x0900_0601;
    const ASSEMBLER_BLOCK: u32 = 0x0900_0607;
    const ASSEMBLER_FINISH: u32 = 0x0900_0608;
    const ASSEMBLER_KIND: u32 = 0x0900_0606;
    const DIRECTIONS: u32 = 0x0abc_0040;
    const FREE_SLOT: u32 = 0x0900_0602;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }
    #[test]
    fn the_command_word_reads_and_writes_big_endian_at_one_to_four() {
        Diff::new(entry!(
            0x00dd_4bd0,
            state_ops::hkpmoppcompiler::the_command_word_reads_and_writes_big_endian_at_one_to_four(
                Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                push(&sink, vec![1, a[1]]);
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(FREE_SLOT, move |_, a| {
                push(&sink, vec![2, a[1], a[2]]);
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(EASY_ALLOC, move |e, a| {
                push(&sink, vec![3, a[0], a[1]]);
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(EASY_FREE, move |_, a| {
                push(&sink, vec![4, a[0], a[1]]);
                Ret::default()
            });
            e.register_double(MEM_SET, move |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, a[1] as u8);
                }
                Ret::default()
            });
            e.register_double(MEM_COPY, move |e, a| {
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                Ret::default()
            });
            e.register_double(ARRAY_RESERVE, move |e, a| {
                let data = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(GENERATOR_CONSTRUCTOR, move |_, a| {
                push(&sink, vec![5, a[1]]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(SETTINGS_RESET, |_, _| Ret::default());
            let sink = Rc::clone(&log);
            e.register_double(SETTINGS_COPY, move |_, a| {
                push(&sink, vec![6, a[1]]);
                Ret::default()
            });
            let assembler_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(assembler_vtable + 0xc, ASSEMBLER_KIND);
            e.mem.set_u32(assembler_vtable + 0x10, ASSEMBLER_BLOCK);
            e.mem.set_u32(assembler_vtable + 0x18, ASSEMBLER_FINISH);
            e.register_double(ASSEMBLER_CONSTRUCTOR, move |e, a| {
                e.mem.set_u32(a[0], assembler_vtable);
                e.mem.set_u32(a[0] + 0x40, DIRECTIONS);
                Ret::default()
            });

            let sink = Rc::clone(&log);
            e.register_double(ASSEMBLER_KIND, move |_, a| {
                push(&sink, vec![17, a.len() as u32]);
                Ret {
                    eax: 0xd,
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(ASSEMBLER_BLOCK, move |e, a| {
                push(&sink, vec![18, a.len() as u32]);
                Ret {
                    eax: e.mem.u32(a[0] + 0x40),
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(ASSEMBLER_FINISH, move |_, a| {
                push(&sink, vec![7, a[1], a[2]]);
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(ASSEMBLER_DESTRUCTOR, move |_, _| {
                push(&sink, vec![8]);
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(GENERATOR_DESTRUCTOR, move |_, _| {
                push(&sink, vec![9]);
                Ret::default()
            });
            e.register_double(SPLITTER_CONSTRUCTOR, |_, _| Ret::default());
            let sink = Rc::clone(&log);
            e.register_double(SPLITTER_DESTRUCTOR, move |_, _| {
                push(&sink, vec![10]);
                Ret::default()
            });
            let (_log, _allocator) = (log, allocator);
            let at = e.mem.alloc(8);
            for (i, byte) in [0xaau8, 0x12, 0x34, 0x56, 0x78, 0xbb].iter().enumerate() {
                e.mem.set_u8(at + i as u32, *byte);
            }
            assert_eq!(e.call(0x00dd4bb0, &args![at]).u32(), 0x1234_5678);
            args![at, 0xdead_beefu32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_the_unit_defaults_and_the_word_copy {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const DEFAULT_VALUE: u32 = 0x0101_e2bc;
    const HALF: u32 = 0x0101_6248;
    const MODE_0_VALUE: u32 = 0x0101_df44;
    const MODE_1_VALUE: u32 = 0x0101_81bc;
    #[test]
    fn the_unit_defaults_and_the_word_copy() {
        Diff::new(entry!(0x00dd_5170, state_ops::support_98_the_unit_defaults_and_the_word_copy::the_unit_defaults_and_the_word_copy(u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                for page in [0x0101_e000, 0x0101_d000, 0x0101_8000, 0x0101_6000] {
                    e.map(page, 0x1000);
                }
                e.mem.set_f32(DEFAULT_VALUE, 0.1);
                e.mem.set_f32(MODE_0_VALUE, 0.2);
                e.mem.set_f32(MODE_1_VALUE, 0.05);
                e.mem.set_f32(HALF, 0.5);

                let this = e.mem.alloc(0x30);
                e.call(0x00dd_5150, &args![this, 0xdeadu32]);
                let floats: Vec<f32> = (0..6).map(|i| e.mem.f32(this + 4 * i)).collect();
                assert_eq!(floats, vec![1.0, 1.0, 1.0, 1.0, 1.0, 0.5]);
                let source = e.mem.alloc(0x20);
                for i in 0..6 {
                    e.mem.set_u32(source + 4 * i, 0x30 + i);
                }
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hklargeblockallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    const VTABLE: u32 = 0x010d_7c34;
    const FALLBACK_GIVE_UP: u32 = 0x0900_3009;
    const FALLBACK_ROOM: u32 = 0x0900_3008;
    const FALLBACK_VTABLE: u32 = 0x0128_2100;
    const SERVER_ALLOC: u32 = 0x0900_3003;
    const SERVER_CRITICAL_ALLOC: u32 = 0x0900_3006;
    const SERVER_CRITICAL_FREE: u32 = 0x0900_3007;
    const SERVER_FLAG: u32 = 0x0900_3001;
    const SERVER_FREE: u32 = 0x0900_3004;
    const SERVER_RESIZE: u32 = 0x0900_3005;
    const SERVER_ROUND: u32 = 0x0900_3002;
    const SERVER_VTABLE: u32 = 0x0128_2000;
    const SWITCHES: u32 = 0x0127_0900;
    fn alloc(e: &mut Engine, allocator: u32, size: u32) -> u32 {
        e.call(0x00dd_84c0, &args![allocator, size]).u32()
    }
    fn heap(e: &mut Engine) -> (u32, u32) {
        let allocator = e.mem.alloc(0xd0);
        let server = e.mem.alloc(8);
        e.mem.set_u32(server, SERVER_VTABLE);
        e.call(0x00dd_8d40, &args![allocator, server]);
        (allocator, server)
    }
    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn set_switches(e: &mut Engine, flag: u32, resize_ok: u32, alloc_fails: u32) {
        e.mem.set_u32(SWITCHES, flag);
        e.mem.set_u32(SWITCHES + 4, resize_ok);
        e.mem.set_u32(SWITCHES + 8, alloc_fails);
    }
    #[test]
    fn hk_large_block_allocator_critical_free() {
        Diff::new(entry!(
            0x00dd_8750,
            state_ops::hklargeblockallocator::hk_large_block_allocator_critical_free(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0x00dd_8df0,
                    0x00dd_84c0,
                    0x00dd_89b0,
                    0x00dd_8910,
                    0x00dd_8a80,
                    0x00dd_8a90,
                    0x00dd_8700,
                    0x00dd_8750,
                ],
            );
            e.put_vtable(
                SERVER_VTABLE,
                &[
                    0,
                    SERVER_FLAG,
                    SERVER_ROUND,
                    SERVER_ALLOC,
                    SERVER_FREE,
                    SERVER_RESIZE,
                    0,
                    0,
                    0,
                    SERVER_CRITICAL_ALLOC,
                    SERVER_CRITICAL_FREE,
                ],
            );
            e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
            e.register(SERVER_FLAG, |e, a| {
                let flag = e.mem.u32(SWITCHES);
                e.mem.set_u8(a[1], flag as u8);
                a[1].into_ret()
            });
            e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
            e.register(SERVER_ALLOC, |e, a| {
                if e.mem.u32(SWITCHES + 8) != 0 {
                    return 0u32.into_ret();
                }

                let block = e.mem.alloc(a[1] + 0x2_0000);
                e.mem.set_u32(a[2], a[1]);
                block.into_ret()
            });
            e.register(SERVER_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(SERVER_RESIZE, |e, a| {
                let ok = e.mem.u32(SWITCHES + 4);
                e.mem.set_u8(a[1], ok as u8);
                if ok != 0 {
                    e.mem.set_u32(a[5], a[4]);
                }
                a[1].into_ret()
            });
            e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(SERVER_CRITICAL_FREE, noop);
            e.register(FALLBACK_ROOM, noop);
            e.register(FALLBACK_GIVE_UP, noop);
            e.register(OPERATOR_DELETE, noop);

            let (allocator, _) = heap(e);
            set_switches(e, 0, 0, 0);

            let block = e.call(0x00dd_8700, &args![allocator, 100u32]).u32();
            let chunk_user = block - 0x10;
            assert_eq!(e.mem.u32(chunk_user), 1);
            assert_eq!(e.mem.u32(allocator + 0xbc), 0x100);
            args![allocator, block, 100u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_large_block_allocator_get_allocated_size_with_overhead() {
        Diff::new(entry!(0x00dd_8a90, state_ops::hklargeblockallocator::hk_large_block_allocator_get_allocated_size_with_overhead(Ptr, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0127_0000, 0x1000);
                e.put_vtable(
                    VTABLE,
                    &[
                        0x00dd_8df0,
                        0x00dd_84c0,
                        0x00dd_89b0,
                        0x00dd_8910,
                        0x00dd_8a80,
                        0x00dd_8a90,
                        0x00dd_8700,
                        0x00dd_8750,
                    ],
                );
                e.put_vtable(
                    SERVER_VTABLE,
                    &[
                        0,
                        SERVER_FLAG,
                        SERVER_ROUND,
                        SERVER_ALLOC,
                        SERVER_FREE,
                        SERVER_RESIZE,
                        0,
                        0,
                        0,
                        SERVER_CRITICAL_ALLOC,
                        SERVER_CRITICAL_FREE,
                    ],
                );
                e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
                e.register(SERVER_FLAG, |e, a| {
                    let flag = e.mem.u32(SWITCHES);
                    e.mem.set_u8(a[1], flag as u8);
                    a[1].into_ret()
                });
                e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
                e.register(SERVER_ALLOC, |e, a| {
                    if e.mem.u32(SWITCHES + 8) != 0 {
                        return 0u32.into_ret();
                    }

                    let block = e.mem.alloc(a[1] + 0x2_0000);
                    e.mem.set_u32(a[2], a[1]);
                    block.into_ret()
                });
                e.register(SERVER_FREE, |e, a| {
                    e.mem.free(a[1]);
                    Ret::default()
                });
                e.register(SERVER_RESIZE, |e, a| {
                    let ok = e.mem.u32(SWITCHES + 4);
                    e.mem.set_u8(a[1], ok as u8);
                    if ok != 0 {
                        e.mem.set_u32(a[5], a[4]);
                    }
                    a[1].into_ret()
                });
                e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
                e.register(SERVER_CRITICAL_FREE, noop);
                e.register(FALLBACK_ROOM, noop);
                e.register(FALLBACK_GIVE_UP, noop);
                e.register(OPERATOR_DELETE, noop);

                let block = e.mem.alloc(0x40) + 0x10;
                e.mem.set_u32(block - 0xc, 0x103);
                assert_eq!(e.call(0x00dd_8a80, &args![0u32, block, 0u32]).u32(), 0xf0);
                args![0u32, block, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_heap_walk_visits_every_chunk_and_the_statistics_add_up() {
        Diff::new(entry!(0x00dd_8b60, state_ops::hklargeblockallocator::the_heap_walk_visits_every_chunk_and_the_statistics_add_up(Ptr, Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0127_0000, 0x1000);
                e.put_vtable(
                    VTABLE,
                    &[
                        0x00dd_8df0,
                        0x00dd_84c0,
                        0x00dd_89b0,
                        0x00dd_8910,
                        0x00dd_8a80,
                        0x00dd_8a90,
                        0x00dd_8700,
                        0x00dd_8750,
                    ],
                );
                e.put_vtable(
                    SERVER_VTABLE,
                    &[
                        0,
                        SERVER_FLAG,
                        SERVER_ROUND,
                        SERVER_ALLOC,
                        SERVER_FREE,
                        SERVER_RESIZE,
                        0,
                        0,
                        0,
                        SERVER_CRITICAL_ALLOC,
                        SERVER_CRITICAL_FREE,
                    ],
                );
                e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
                e.register(SERVER_FLAG, |e, a| {
                    let flag = e.mem.u32(SWITCHES);
                    e.mem.set_u8(a[1], flag as u8);
                    a[1].into_ret()
                });
                e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
                e.register(SERVER_ALLOC, |e, a| {
                    if e.mem.u32(SWITCHES + 8) != 0 {
                        return 0u32.into_ret();
                    }

                    let block = e.mem.alloc(a[1] + 0x2_0000);
                    e.mem.set_u32(a[2], a[1]);
                    block.into_ret()
                });
                e.register(SERVER_FREE, |e, a| {
                    e.mem.free(a[1]);
                    Ret::default()
                });
                e.register(SERVER_RESIZE, |e, a| {
                    let ok = e.mem.u32(SWITCHES + 4);
                    e.mem.set_u8(a[1], ok as u8);
                    if ok != 0 {
                        e.mem.set_u32(a[5], a[4]);
                    }
                    a[1].into_ret()
                });
                e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
                e.register(SERVER_CRITICAL_FREE, noop);
                e.register(FALLBACK_ROOM, noop);
                e.register(FALLBACK_GIVE_UP, noop);
                e.register(OPERATOR_DELETE, noop);

                let (allocator, _) = heap(e);
                set_switches(e, 0, 0, 0);
                alloc(e, allocator, 100);
                let segment = e.mem.u32(allocator + 0xa8);
                let first = e.mem.u32(segment + 0x10);
                let _top = e.mem.u32(allocator + 0x10);
                let fence = e.mem.u32(segment + 0x14) - 0x10;
                let walk = e.mem.alloc(16);
                e.call(0x00dd_8b20, &args![allocator, walk]);
                assert_eq!(
                    [e.mem.u32(walk), e.mem.u32(walk + 4), e.mem.u32(walk + 8)],
                    [first, segment, fence]
                );
                let out = e.mem.alloc(8);
                args![allocator, out, walk].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkstatisticsprocess {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ARRAY_STREAM_WRITER_CONSTRUCTOR: u32 = 0x00cc_06f0;
    const ARRAY_STREAM_WRITER_DESTRUCTOR: u32 = 0x00cc_0780;
    const FRAME_INFO_CONSTRUCTOR: u32 = 0x00e0_c320;
    const GET_TICKS_PER_SECOND: u32 = 0x00d6_0580;
    const LAYOUT_RULES_COPY: u32 = 0x00dc_1680;
    const MAP_CLEANUP: u32 = 0x00a2_9680;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;
    const OARCHIVE_WRITE_32U: u32 = 0x00d6_0960;
    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;
    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
    const PROCESS_FACTORY_REGISTER: u32 = 0x00dd_9380;
    const PROCESS_FACTORY_REGISTRY: u32 = 0x0126_9cd0;
    const READ_MONITOR_RANGE: u32 = 0x00e0_cd20;
    const REGISTERED_PROCESS_TAG: u32 = 0x0126_9cd8;
    const STATISTICS_NAME: u32 = 0x010d_7e18;
    const STATISTICS_PROCESS_FACTORY: u32 = 0x00dd_c160;
    const STRING_MAP_ARRAY_CONSTRUCTOR: u32 = 0x00e0_f6e0;
    const STRING_MAP_DESTRUCTOR: u32 = 0x00dd_c870;
    const STRING_MAP_ELEMENT_CONSTRUCTOR: u32 = 0x00e0_bf20;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;
    const THOUSAND: u32 = 0x0101_7b70;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const WRITE_OBJECT: u32 = 0x00e0_bd40;
    const ALLOCATE_SLOT: u32 = 0x0f00_000c;
    const FREE_SLOT: u32 = 0x0f00_0010;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn calls(log: &Log, address: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == address)
            .map(|c| c.1.clone())
            .collect()
    }
    fn logging(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let l = Rc::clone(log);
        e.register_double(address, move |_, a| {
            l.borrow_mut().push((address, a.to_vec()));
            answer(result)
        });
    }
    #[test]
    fn register_process_keeps_the_factory_answer_and_the_tag_getter_returns_it() {
        Diff::new(entry!(0x00dd_c820, state_ops::hkstatisticsprocess::register_process_keeps_the_factory_answer_and_the_tag_getter_returns_it() -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0101_7000, 0x1000);
                e.map(0x0126_8000, 0x2000);
                e.mem.set_f64(THOUSAND, 1000.0);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let l = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    let requested = e.mem.u32(a[1]);
                    l.borrow_mut().push((ALLOCATE_SLOT, vec![requested]));
                    e.mem.set_u32(a[1], requested + 4);
                    answer(e.mem.alloc(requested + 4))
                });
                let l = Rc::clone(&log);
                e.register_double(FREE_SLOT, move |_, a| {
                    l.borrow_mut().push((FREE_SLOT, a[1..].to_vec()));
                    Ret::default()
                });
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SLOT);
                e.mem.set_u32(vtable + 0x10, FREE_SLOT);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| answer(router));

                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let (array, element_size) = (a[1], a[2]);
                    let size = e.mem.u32(array + 4);
                    let capacity = (size * 2).max(1);
                    let data = e.mem.alloc(capacity * element_size);
                    if size > 0 {
                        let old = e.mem.u32(array);
                        let kept = e.mem.bytes(old, size * element_size);
                        e.mem.write(data, &kept);
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, capacity);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(STRING_MAP_ARRAY_CONSTRUCTOR, move |e, a| {
                    l.borrow_mut()
                        .push((STRING_MAP_ARRAY_CONSTRUCTOR, a.to_vec()));
                    e.mem.set_u32(a[0], 0);
                    e.mem.set_u32(a[0] + 4, 0);
                    e.mem.set_u32(a[0] + 8, 0x8000_0000);
                    answer(a[0])
                });
                for address in [
                    FRAME_INFO_CONSTRUCTOR,
                    GET_TICKS_PER_SECOND,
                    ARRAY_STREAM_WRITER_CONSTRUCTOR,
                    ARRAY_STREAM_WRITER_DESTRUCTOR,
                    LAYOUT_RULES_COPY,
                    WRITE_OBJECT,
                    ARRAY_RESERVE,
                    MAP_RESERVE,
                    MAP_CLEAR_AND_DEALLOCATE,
                    MAP_CLEANUP,
                    STRING_MAP_ELEMENT_CONSTRUCTOR,
                    READ_MONITOR_RANGE,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCTOR,
                    STRING_MAP_DESTRUCTOR,
                    OARCHIVE_WRITE_32U,
                    OARCHIVE_WRITE_32,
                    OARCHIVE_WRITE_RAW,
                    OARCHIVE_WRITE_BYTE,
                    PROCESS_FACTORY_REGISTER,
                    TLS_GET_VALUE,
                ] {
                    logging(e, &log, address, 0);
                }
                e.mem.set_u32(PROCESS_FACTORY_REGISTRY, 0x4a4a);
                logging(e, &log, PROCESS_FACTORY_REGISTER, 0x77);
                e.call(0x00dd_c1a0, &args![]);
                assert_eq!(
                    calls(&log, PROCESS_FACTORY_REGISTER),
                    vec![vec![0x4a4a, STATISTICS_NAME, STATISTICS_PROCESS_FACTORY]]
                );
                assert_eq!(e.mem.u32(REGISTERED_PROCESS_TAG), 0x77);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkgeometryprocessing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    const ABS_MASK: u32 = 0x0101_7d10;
    const BLEND_SCALAR: u32 = 0x0101_6248;
    const HALVES: u32 = 0x010c_71d0;
    pub(crate) const ONES: u32 = 0x010e_c7f0;
    const QUARTER_SCALAR: u32 = 0x0101_622c;
    const THIRD_SCALAR: u32 = 0x0106_c2e0;
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn load_vec4(e: &Engine, at: u32) -> Vec4 {
        [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
    }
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
    fn the_blend_and_the_averages_use_their_scalars() {
        Diff::new(entry!(
            0x00de_9b50,
            state_ops::hkgeometryprocessing::the_blend_and_the_averages_use_their_scalars(
                u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            constants(e);
            let a = vector(e, [4.0, 8.0, 0.0, 1.0]);
            let b = vector(e, [8.0, 0.0, 4.0, 1.0]);
            let c = vector(e, [2.0, 2.0, 2.0, 2.0]);
            let _d = vector(e, [6.0, 6.0, 6.0, 6.0]);
            let out = e.mem.alloc(16);
            e.call(0x00de_9b10, &args![out, a, b]);
            assert_eq!(load_vec4(e, out), [5.0, 6.0, 1.0, 1.0]);
            args![out, a, b, c].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_blend_and_the_averages_use_their_scalars_ov2() {
        Diff::new(entry!(
            0x00de_9b90,
            state_ops::hkgeometryprocessing::the_blend_and_the_averages_use_their_scalars_ov2(
                u32, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            constants(e);
            let a = vector(e, [4.0, 8.0, 0.0, 1.0]);
            let b = vector(e, [8.0, 0.0, 4.0, 1.0]);
            let c = vector(e, [2.0, 2.0, 2.0, 2.0]);
            let d = vector(e, [6.0, 6.0, 6.0, 6.0]);
            let out = e.mem.alloc(16);
            e.call(0x00de_9b10, &args![out, a, b]);
            assert_eq!(load_vec4(e, out), [5.0, 6.0, 1.0, 1.0]);
            e.call(0x00de_9b50, &args![out, a, b, c]);
            assert_eq!(load_vec4(e, out), [7.0, 5.0, 3.0, 2.0]);
            args![out, a, b, c, d].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hklocalframe {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    const ALLOCATOR_VTABLE: u32 = 0x0128_4000;
    const COLLECT: u32 = 0x0900_5006;
    const COLLECTOR_VTABLE: u32 = 0x0128_4200;
    const FRAME_VTABLE: u32 = 0x0128_4100;
    const FREE_BUFFER: u32 = 0x0900_5001;
    const GET_LOCAL_POSITION: u32 = 0x0900_5003;
    const GET_LOCAL_TRANSFORM: u32 = 0x0900_5002;
    const GET_NEARBY_FRAMES: u32 = 0x0900_5004;
    const GET_PARENT: u32 = 0x0900_5005;
    const ROUTER_CELL: u32 = 0x0127_0800;

    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    #[test]
    fn hk_simple_localframe_get_local_position() {
        Diff::new(entry!(
            0x00df_65b0,
            state_ops::hklocalframe::hk_simple_localframe_get_local_position(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_BUFFER]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(FREE_BUFFER, noop);

            e.put_vtable(
                FRAME_VTABLE,
                &[
                    0,
                    0,
                    0,
                    GET_LOCAL_TRANSFORM,
                    0,
                    GET_LOCAL_POSITION,
                    GET_NEARBY_FRAMES,
                    0,
                    GET_PARENT,
                ],
            );
            e.register(GET_LOCAL_TRANSFORM, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                for (lane, value) in [id, 1, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 0x30 + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register(GET_LOCAL_POSITION, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                Ret::default()
            });
            e.register(GET_NEARBY_FRAMES, noop);
            e.register(GET_PARENT, |e, a| e.mem.u32(a[0] + 0x80).into_ret());
            e.put_vtable(COLLECTOR_VTABLE, &[0, 0, 0, COLLECT]);
            e.register(COLLECT, noop);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                STRING_PTR_DESTRUCT,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, noop);
            }

            let frame = e.mem.alloc(0x100);
            let source = e.mem.alloc(0x40);
            for word in 0..16 {
                e.mem.set_u32(source + 4 * word, 100 + word);
            }
            e.call(0x00df_6580, &args![frame, source]);
            for word in 0..16 {
                assert_eq!(e.mem.u32(frame + 0x10 + 4 * word), 100 + word);
            }

            assert_eq!(e.mem.u32(frame + 0x0c), 0);
            assert_eq!(e.mem.u32(frame + 0x50), 0);
            let out = e.mem.alloc(0x40);
            e.call(0x00df_67a0, &args![frame, out]);
            for word in 0..16 {
                assert_eq!(e.mem.u32(out + 4 * word), 100 + word);
            }
            let position = e.mem.alloc(0x10);
            args![frame, position].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_simple_localframe_get_local_transform() {
        Diff::new(entry!(
            0x00df_67a0,
            state_ops::hklocalframe::hk_simple_localframe_get_local_transform(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_BUFFER]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(FREE_BUFFER, noop);

            e.put_vtable(
                FRAME_VTABLE,
                &[
                    0,
                    0,
                    0,
                    GET_LOCAL_TRANSFORM,
                    0,
                    GET_LOCAL_POSITION,
                    GET_NEARBY_FRAMES,
                    0,
                    GET_PARENT,
                ],
            );
            e.register(GET_LOCAL_TRANSFORM, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                for (lane, value) in [id, 1, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 0x30 + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register(GET_LOCAL_POSITION, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                Ret::default()
            });
            e.register(GET_NEARBY_FRAMES, noop);
            e.register(GET_PARENT, |e, a| e.mem.u32(a[0] + 0x80).into_ret());
            e.put_vtable(COLLECTOR_VTABLE, &[0, 0, 0, COLLECT]);
            e.register(COLLECT, noop);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                STRING_PTR_DESTRUCT,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, noop);
            }

            let frame = e.mem.alloc(0x100);
            let source = e.mem.alloc(0x40);
            for word in 0..16 {
                e.mem.set_u32(source + 4 * word, 100 + word);
            }
            e.call(0x00df_6580, &args![frame, source]);
            for word in 0..16 {
                assert_eq!(e.mem.u32(frame + 0x10 + 4 * word), 100 + word);
            }

            assert_eq!(e.mem.u32(frame + 0x0c), 0);
            assert_eq!(e.mem.u32(frame + 0x50), 0);
            let out = e.mem.alloc(0x40);
            args![frame, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_the_thunks_forward_to_the_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const QUERY: u32 = 0x00df_6a60;
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn the_thunks_forward_to_the_query() {
        Diff::new(entry!(0x00df_6b10, state_ops::support_101_the_thunks_forward_to_the_query::the_thunks_forward_to_the_query(Ptr, Ptr) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: CallLog = Rc::default();
                {
                    let log = log.clone();
                    e.register_double(QUERY, move |_, a| {
                        log.borrow_mut().push(a.to_vec());
                        Ret {
                            eax: 0x77,
                            st0: 4.5,
                            ..Ret::default()
                        }
                    });
                }
                let object = e.mem.alloc(0x20);
                e.mem.set_u8(object + 5, 0xfc);
                e.mem.set_u32(object + 0xc, 0x4321);
                let out = e.mem.alloc(4);
                e.mem.set_u32(out, 0x1122_3344);
                let first = e.call(0x00df_6af0, &args![0x1000u32, object, 0u32]).f32();
                assert_eq!(first, 4.5);
                args![0x2000u32, object].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_thunks_forward_to_the_query_ov2() {
        Diff::new(entry!(0x00df_6b30, state_ops::support_101_the_thunks_forward_to_the_query::the_thunks_forward_to_the_query_ov2(Ptr, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: CallLog = Rc::default();
                {
                    let log = log.clone();
                    e.register_double(QUERY, move |_, a| {
                        log.borrow_mut().push(a.to_vec());
                        Ret {
                            eax: 0x77,
                            st0: 4.5,
                            ..Ret::default()
                        }
                    });
                }
                let object = e.mem.alloc(0x20);
                e.mem.set_u8(object + 5, 0xfc);
                e.mem.set_u32(object + 0xc, 0x4321);
                let out = e.mem.alloc(4);
                e.mem.set_u32(out, 0x1122_3344);
                let first = e.call(0x00df_6af0, &args![0x1000u32, object, 0u32]).f32();
                assert_eq!(first, 4.5);
                assert_eq!(e.call(0x00df_6b10, &args![0x2000u32, object]).f32(), 4.5);
                args![0x3000u32, out, 0x5555u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkmemorystreamreader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};
    fn reader(e: &mut Engine, bytes: &[u8]) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0, 0, 0x00e0_59a0]);
        let buffer = e.mem.alloc(bytes.len() as u32);
        e.mem.write(buffer, bytes);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, 0x4400_0000);
        e.mem.set_u32(this + 8, buffer);
        e.mem.set_u32(this + 0x10, bytes.len() as u32);
        e.mem.set_u32(this + 0x14, 0xffff_ffff);
        this
    }
    #[test]
    fn hk_memory_stream_reader_set_mark() {
        Diff::new(entry!(0x00e0_59d0, state_ops::hkmemorystreamreader::hk_memory_stream_reader_set_mark(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = reader(e, &[0; 10]);

                e.mem.set_u32(this + 0xc, 4);
                assert_eq!(e.call(0x00e0_59e0, &args![this]).u32(), 1);
                assert_eq!(e.mem.u32(this + 0xc), 4);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_memory_stream_reader_tell() {
        Diff::new(entry!(0x00e0_5a70, state_ops::hkmemorystreamreader::hk_memory_stream_reader_tell(Ptr) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = reader(e, &[0; 10]);
                let out = e.mem.alloc(4);
                assert_eq!(e.call(0x00e0_5a00, &args![this, out]).u32(), out);
                assert_eq!(e.mem.u8(out), 1);
                e.mem.set_u32(this + 0xc, 7);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpconstraintchaininstanceaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};

    #[test]
    fn hkp_constraint_chain_instance_action_clone() {
        Diff::new(entry!(0x00e0_63d0, state_ops::hkpconstraintchaininstanceaction::hkp_constraint_chain_instance_action_clone(Ptr, u32, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let ret = e.call(0x00e0_63c0, &args![0x1000u32, 7u32]);
                assert_eq!(ret.u32(), 0);
                args![0x1000u32, 7u32, 8u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_113_sets_up_the_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;

    #[test]
    fn sets_up_the_object() {
        Diff::new(entry!(0x00e3_47c0, state_ops::support_113_sets_up_the_object::sets_up_the_object(Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = e.mem.alloc(0x40);
                e.mem.write(this, &[0x77; 0x40]);
                e.register_double(0x00cb_0a60, move |e, a| {
                    assert_eq!(a, [this + 0xc]);
                    assert_eq!(e.mem.u32(this), 0x010e_b770);
                    assert_eq!(e.mem.u32(this + 0x10), 0x7777_7777);
                    Ret::default()
                });
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_113_sets_the_identity_then_calls {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;

    #[test]
    fn sets_the_identity_then_calls() {
        Diff::new(entry!(
            0x00e3_b630,
            state_ops::support_113_sets_the_identity_then_calls::sets_the_identity_then_calls(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00cb_2d90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x60);
            e.mem.write(this, &[0x66; 0x60]);
            e.register_double(0x00cb_2d90, move |e, a| {
                assert_eq!(a, [this + 0x50, 7]);
                assert_eq!(e.mem.f32(this + 0x34), 1.0);
                Ret::default()
            });
            args![this, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_constructs_the_collection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{state_ops, HAVOK};

    #[test]
    fn constructs_the_collection() {
        Diff::new(entry!(0x00e3_dae0, state_ops::support_113_constructs_the_collection::constructs_the_collection(Ptr, f32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(0x0101_2068, 0x3f80_0000u32);
                let this = e.mem.alloc(0x100);
                e.mem.write(this, &[0x55; 0x100]);
                e.register_double(0x00d2_1410, move |e, a| {
                    assert_eq!(a, [this, 0x10, 6]);
                    assert_eq!(e.mem.u32(this + 0x28), 0x5555_5555);
                    Ret::default()
                });
                args![this, f32::from_bits(0x7f80_0001)].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmountedballgun {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BALL_GUN_CONSTRUCT: u32 = 0x00e4_6f90;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_ASSIGN: u32 = 0x00cb_0c10;
    const VECTOR_FIRST_CONSTANT: u32 = 0x0101_1d78;
    const VECTOR_SECOND_CONSTANT: u32 = 0x0101_6410;
    const ALLOC_DOUBLE: u32 = 0x0900_0012;
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    #[test]
    fn hkp_mounted_ball_gun_hkp_mounted_ball_gun() {
        Diff::new(entry!(0x00e4_5150, state_ops::hkpmountedballgun::hkp_mounted_ball_gun_hkp_mounted_ball_gun(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00e4_6f90]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOC_DOUBLE);
                e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOC_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOC_DOUBLE, a[1..].to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                log_callees(e, &log, &[FREE_SLOT_DOUBLE]);
                log_callees(e, &log, &[BALL_GUN_CONSTRUCT, STRING_ASSIGN]);
                e.mem.set_f32(VECTOR_FIRST_CONSTANT, 0.0);
                e.mem.set_f32(VECTOR_SECOND_CONSTANT, 100.0);
                let gun = e.mem.alloc(0x70);
                for offset in (0..0x70).step_by(4) {
                    e.mem.set_u32(gun + offset, 0xdead_beef);
                }
                args![gun, 7u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_116_wider_acceptors_pass_all_their_words {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RANGE_DIVISOR: u32 = 0x0102_17d0;
    const RANGE_MAXIMUM_START: u32 = 0x0104_e148;
    const RANGE_MINIMUM_START: u32 = 0x0104_da48;
    type AcceptorCalls = Rc<RefCell<Vec<(Vec<u32>, u32)>>>;
    fn acceptors(
        e: &mut Engine,
        offsets: [u32; 4],
        answers: &[u8],
    ) -> (u32, Vec<u32>, AcceptorCalls) {
        let [array_offset, count_offset, interface_offset, slot_offset] = offsets;
        let calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_0200, move |e, a| {
            let answer = e.mem.u8(a[0] - interface_offset + 0x60);
            log.borrow_mut().push((a.to_vec(), e.mem.u32(a[1])));
            e.mem.set_u8(a[1], answer);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let mut slots = vec![0u32; slot_offset as usize / 4 + 1];
        slots[slot_offset as usize / 4] = 0x0ff0_0200;
        e.put_vtable(0x0126_0900, &slots);
        let this = e.mem.alloc(0x80);
        let list = e.mem.alloc(4 * answers.len() as u32 + 4);
        let mut objects = Vec::new();
        for (index, answer) in answers.iter().enumerate() {
            let object = e.mem.alloc(0x80);
            e.mem.set_u32(object + interface_offset, 0x0126_0900);
            e.mem.set_u8(object + 0x60, *answer);
            e.mem.set_u32(list + 4 * index as u32, object);
            objects.push(object);
        }
        e.mem.set_u32(this + array_offset, list);
        e.mem.set_u32(this + count_offset, answers.len() as u32);
        (this, objects, calls)
    }
    fn out_byte(e: &mut Engine) -> u32 {
        let out = e.mem.alloc(8);
        e.mem.set_u8(out, 0xee);
        out
    }
    #[test]
    fn wider_acceptors_pass_all_their_words() {
        Diff::new(entry!(0x00e4_9c90, state_ops::support_116_wider_acceptors_pass_all_their_words::wider_acceptors_pass_all_their_words(Ptr, u32, u32, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
                e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
                e.mem.set_f64(RANGE_DIVISOR, 65535.0);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let out = out_byte(e);
                let (this, objects, calls) = acceptors(e, [0x24, 0x28, 0xc, 4], &[1, 1]);
                e.call(0x00e4_9c20, &args![this, out, 2u32, 3u32, 4u32, 5u32, 6u32]);
                assert_eq!(e.mem.u8(out), 1);
                assert_eq!(&calls.borrow()[0].0[2..], &[2, 3, 4, 5, 6]);
                assert_eq!(calls.borrow()[0].0[0], objects[1] + 0xc);
                assert_eq!(calls.borrow()[0].1, 6);
                let (this2, _, _calls) = acceptors(e, [0x20, 0x24, 0x10, 0], &[1, 0]);
                args![this2, out, 2u32, 3u32, 4u32, 5u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn wider_acceptors_pass_all_their_words_ov2() {
        Diff::new(entry!(0x00e4_9cf0, state_ops::support_116_wider_acceptors_pass_all_their_words::wider_acceptors_pass_all_their_words_ov2(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
                e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
                e.mem.set_f64(RANGE_DIVISOR, 65535.0);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let out = out_byte(e);
                let (this, objects, calls) = acceptors(e, [0x24, 0x28, 0xc, 4], &[1, 1]);
                e.call(0x00e4_9c20, &args![this, out, 2u32, 3u32, 4u32, 5u32, 6u32]);
                assert_eq!(e.mem.u8(out), 1);
                assert_eq!(&calls.borrow()[0].0[2..], &[2, 3, 4, 5, 6]);
                assert_eq!(calls.borrow()[0].0[0], objects[1] + 0xc);
                assert_eq!(calls.borrow()[0].1, 6);
                let (this2, _, calls) = acceptors(e, [0x20, 0x24, 0x10, 0], &[1, 0]);
                e.call(0x00e4_9c90, &args![this2, out, 2u32, 3u32, 4u32, 5u32]);
                assert_eq!(e.mem.u8(out), 0);
                assert_eq!(calls.borrow().len(), 1);
                assert_eq!(&calls.borrow()[0].0[2..], &[2, 3, 4, 5]);
                assert_eq!(calls.borrow()[0].1, 5);
                let (this3, _, _calls) = acceptors(e, [0x24, 0x28, 0xc, 0], &[1, 1, 1]);
                args![this3, out, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32, 8u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn wider_acceptors_pass_all_their_words_ov3() {
        Diff::new(entry!(0x00e4_9d60, state_ops::support_116_wider_acceptors_pass_all_their_words::wider_acceptors_pass_all_their_words_ov3(Ptr, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
                e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
                e.mem.set_f64(RANGE_DIVISOR, 65535.0);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let out = out_byte(e);
                let (this, objects, calls) = acceptors(e, [0x24, 0x28, 0xc, 4], &[1, 1]);
                e.call(0x00e4_9c20, &args![this, out, 2u32, 3u32, 4u32, 5u32, 6u32]);
                assert_eq!(e.mem.u8(out), 1);
                assert_eq!(&calls.borrow()[0].0[2..], &[2, 3, 4, 5, 6]);
                assert_eq!(calls.borrow()[0].0[0], objects[1] + 0xc);
                assert_eq!(calls.borrow()[0].1, 6);
                let (this2, _, calls) = acceptors(e, [0x20, 0x24, 0x10, 0], &[1, 0]);
                e.call(0x00e4_9c90, &args![this2, out, 2u32, 3u32, 4u32, 5u32]);
                assert_eq!(e.mem.u8(out), 0);
                assert_eq!(calls.borrow().len(), 1);
                assert_eq!(&calls.borrow()[0].0[2..], &[2, 3, 4, 5]);
                assert_eq!(calls.borrow()[0].1, 5);
                let (this3, _, calls) = acceptors(e, [0x24, 0x28, 0xc, 0], &[1, 1, 1]);
                e.call(
                    0x00e4_9cf0,
                    &args![this3, out, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32, 8u32],
                );
                assert_eq!(e.mem.u8(out), 1);
                assert_eq!(calls.borrow().len(), 3);
                assert_eq!(&calls.borrow()[0].0[2..], &[2, 3, 4, 5, 6, 7, 8]);
                assert_eq!(calls.borrow()[0].1, 8);
                let (this4, _, _calls) = acceptors(e, [0x1c, 0x20, 0x14, 4], &[1, 0]);
                args![this4, out, 9u32, 10u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpconstraintutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::state_ops;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const CONSTRAINT_INSTANCE_CONSTRUCT: u32 = 0x00cf_3ea0;
    const FLOAT_EPSILON: u32 = 0x0104_da4c;
    const HINGE_LIMITS_CONSTRUCT: u32 = 0x00d5_2fc0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PIVOT_TOLERANCE: u32 = 0x0109_59f4;
    const RAGDOLL_LIMITS_CONSTRUCT: u32 = 0x00d4_f2a0;
    const RAGDOLL_LIMITS_SET_FLAG: u32 = 0x00d4_f270;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const VECTOR_ONES: u32 = 0x010e_c7f0;
    fn constraint(e: &mut Engine, data: u32) -> (u32, u32, u32) {
        let body_a = e.mem.alloc(0x1d0);
        let body_b = e.mem.alloc(0x1d0);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x14, body_a);
        e.mem.set_u32(this + 0x18, body_b);
        e.mem.set_u8(this + 0x1c, 5);
        (this, body_a, body_b)
    }
    fn data_object(e: &mut Engine, kind: u32, slot: u32, size: u32) -> u32 {
        let block = e.mem.alloc(size);
        for word in 0..size / 4 {
            e.mem.set_u32(block + 4 * word, 0x1000 + word);
        }
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, slot);
        e.mem.set_u32(block, vtable);
        e.register_double(slot, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        block
    }
    fn install_allocator(e: &mut Engine, blocks: Vec<u32>, log: &Calls) {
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
        let queue = Rc::new(RefCell::new(VecDeque::from(blocks)));
        let sink = Rc::clone(log);
        e.register_double(0x0900_0004, move |_, a| {
            sink.borrow_mut().push((4, a[1..].to_vec()));
            Ret {
                eax: queue.borrow_mut().pop_front().unwrap(),
                ..Ret::default()
            }
        });
    }
    fn log_calls(e: &mut Engine, addresses: &[u32]) -> Calls {
        let log: Calls = Rc::new(RefCell::new(Vec::new()));
        for &address in addresses {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn convert_to_limits() {
        Diff::new(
            entry!(0x00e5_aac0, state_ops::hkpconstraintutils::convert_to_limits(Ptr) -> Ptr),
        )
        .goes_by_address(&[0x00c8_5750, 0x00d5_2fc0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let kind: u32 = 2;

            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(FLOAT_EPSILON, 1.192_092_9e-7);
            e.mem.set_f32(PIVOT_TOLERANCE, 1e-6);
            for lane in 0..4 {
                e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
            }

            let data = data_object(e, kind, 0x0900_0100, 0x140);
            let (this, _, _) = constraint(e, data);
            let blocks = [e.mem.alloc(0xc0), e.mem.alloc(0x38)];
            let log = log_calls(
                e,
                &[RAGDOLL_LIMITS_SET_FLAG, REMOVE_REFERENCE, ADD_REFERENCE],
            );
            install_allocator(e, blocks.to_vec(), &log);

            for address in [
                HINGE_LIMITS_CONSTRUCT,
                RAGDOLL_LIMITS_CONSTRUCT,
                CONSTRAINT_INSTANCE_CONSTRUCT,
            ] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
            }
            let (this, _data, _log, _blocks) = (this, data, log, blocks);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
