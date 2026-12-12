//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod hkpmousespringaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::numeric_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CI_SQRT: u32 = 0x00ec_6040;
    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;
    const ENTITY_GET_MOTION: u32 = 0x00ca_86c0;
    const ENTITY_POINT_QUERY: u32 = 0x00ca_0c40;
    const INVERT_EPSILON: u32 = 0x0106_c288;
    const MATRIX_INVERT: u32 = 0x00cd_4f10;
    const MATRIX_SET_CROSS_SKEW_SYMMETRIC: u32 = 0x00cd_4cc0;
    const MATRIX_SET_MUL: u32 = 0x00cd_55b0;
    const MATRIX_SUB: u32 = 0x00cd_5180;
    const MOTION_GET_MASS: u32 = 0x00c8_6430;
    const NEGATION_MASK: u32 = 0x010c_44d0;
    const RIGID_BODY_SET_ANGULAR_VELOCITY: u32 = 0x0056_1800;
    const RIGID_BODY_SET_LINEAR_VELOCITY: u32 = 0x0056_16d0;
    const VECTOR_SET_MUL3: u32 = 0x00c7_f750;
    const VECTOR_SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const CALLBACK: u32 = 0x0c00_0200;
    const MOTION_IMPULSE: u32 = 0x0c00_0110;
    const MOTION_INERTIA: u32 = 0x0c00_0100;
    const MOTION_VTABLE: u32 = 0x0c00_0000;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Scene {
        seen: Seen,
        action: u32,
        entity: u32,
        step: u32,
    }
    type Seen = crate::Observations<(u32, Vec<u32>, Vec<f32>)>;
    fn watch(e: &mut Engine, seen: &Seen, address: u32, at: Option<usize>, answer: Ret) {
        let seen = Rc::clone(seen);
        e.register_double(address, move |e, a| {
            let floats = at
                .map(|i| (0..4).map(|lane| e.mem.f32(a[i] + 4 * lane)).collect())
                .unwrap_or_default();
            seen.borrow_mut().push((address, a.to_vec(), floats));
            answer
        });
    }
    #[test]
    fn hkp_mouse_spring_action_apply_action() {
        Diff::new(entry!(
            0x00cb_b1e0,
            numeric_ops::hkpmousespringaction::hkp_mouse_spring_action_apply_action(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let invert_answer: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);
            let seen: Seen = Rc::new(RefCell::new(Vec::new()));
            let entity = e.mem.alloc(0x300);
            let action = e.mem.alloc(0x80);
            let step = e.mem.alloc(0x20);
            e.mem.set_u32(action + 0x18, entity);
            e.mem.set_f32(action + 0x40, 2.0);
            e.mem.set_f32(action + 0x44, 0.5);
            e.mem.set_f32(action + 0x48, 1.0);
            e.mem.set_f32(action + 0x4c, 0.5);
            for (lane, value) in [0.5f32, 0.5, 0.5, 0.0].into_iter().enumerate() {
                e.mem.set_f32(action + 0x30 + 4 * lane as u32, value);
            }
            e.mem.set_f32(step + 8, 0.5);
            e.mem.set_f32(step + 0xc, 2.0);
            for (lane, value) in [1.0f32, 2.0, 3.0, 0.0].into_iter().enumerate() {
                e.mem.set_f32(entity + 0x1b0 + 4 * lane as u32, value);
            }
            e.mem.set_f32(entity + 0xe0 + 0xcc, 0.5);
            e.mem.set_u32(entity + 0xe0, MOTION_VTABLE);
            e.put_vtable(MOTION_VTABLE, &[0; 0x15]);
            e.mem.set_u32(MOTION_VTABLE + 0x28, MOTION_INERTIA);
            e.mem.set_u32(MOTION_VTABLE + 0x50, MOTION_IMPULSE);
            e.mem.set_u32(INVERT_EPSILON, 0x33d6_bf95);
            for lane in 0..4 {
                e.mem.set_u32(NEGATION_MASK + 4 * lane, 0x8000_0000);
            }
            watch(e, &seen, MOTION_INERTIA, None, Ret::default());
            watch(e, &seen, MOTION_IMPULSE, Some(1), Ret::default());
            watch(e, &seen, ENTITY_GET_MOTION, None, Ret::default());
            watch(
                e,
                &seen,
                MATRIX_SET_CROSS_SKEW_SYMMETRIC,
                None,
                Ret::default(),
            );
            watch(e, &seen, MATRIX_SET_MUL, None, Ret::default());
            watch(e, &seen, MATRIX_SUB, Some(0), Ret::default());
            watch(
                e,
                &seen,
                MATRIX_INVERT,
                None,
                Ret {
                    eax: invert_answer,
                    ..Ret::default()
                },
            );
            watch(
                e,
                &seen,
                RIGID_BODY_SET_LINEAR_VELOCITY,
                Some(1),
                Ret::default(),
            );
            watch(
                e,
                &seen,
                RIGID_BODY_SET_ANGULAR_VELOCITY,
                Some(1),
                Ret::default(),
            );
            watch(e, &seen, ENTITY_ACTIVATE, None, Ret::default());
            watch(
                e,
                &seen,
                MOTION_GET_MASS,
                None,
                Ret {
                    st0: 2.0,
                    ..Ret::default()
                },
            );
            let sqrt_seen = Rc::clone(&seen);
            e.register_double(CI_SQRT, move |_, a| {
                sqrt_seen
                    .borrow_mut()
                    .push((CI_SQRT, a.to_vec(), Vec::new()));
                Ret {
                    st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
                    ..Ret::default()
                }
            });
            e.register_double(VECTOR_SET_TRANSFORMED_POS, |e, a| {
                for (lane, value) in [1.0f32, 2.0, 3.0, 0.0].into_iter().enumerate() {
                    e.mem.set_f32(a[0] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register_double(ENTITY_POINT_QUERY, |e, a| {
                for lane in 0..3 {
                    e.mem.set_f32(a[2] + 4 * lane, 9.0);
                }
                e.mem.set_f32(a[2] + 12, 0.0);
                Ret::default()
            });
            let direction_seen = Rc::clone(&seen);
            e.register_double(VECTOR_SET_MUL3, move |e, a| {
                let floats = (0..4).map(|lane| e.mem.f32(a[2] + 4 * lane)).collect();
                direction_seen
                    .borrow_mut()
                    .push((VECTOR_SET_MUL3, a.to_vec(), floats));

                for (lane, value) in [3.0f32, 4.0, 0.0, 0.0].into_iter().enumerate() {
                    e.mem.set_f32(a[0] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            let s = Scene {
                seen,
                action,
                entity,
                step,
            };
            let callbacks = e.mem.alloc(8);
            e.mem.set_u32(callbacks, CALLBACK);
            e.mem.set_u32(s.action + 0x54, callbacks);
            e.mem.set_u32(s.action + 0x58, 1);
            let callback_seen = Rc::clone(&s.seen);
            e.register_double(CALLBACK, move |e, a| {
                let floats = (0..4).map(|lane| e.mem.f32(a[2] + 4 * lane)).collect();
                callback_seen
                    .borrow_mut()
                    .push((CALLBACK, a.to_vec(), floats));
                Ret::default()
            });
            args![s.action, s.step].to_vec()
        })
        .goes_by_address(&[
            0x00c7_f640,
            0x00ca_86c0,
            0x00cd_4cc0,
            0x00cd_55b0,
            0x00cd_5180,
            0x00cd_4f10,
            0x0056_16d0,
            0x0056_1800,
            0x00ca_0c40,
            0x00c7_f750,
            0x00c8_6430,
            0x00c9_c1d0,
        ])
        .run()
        .assert_same();
    }
}

mod hkmatrix3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{numeric_ops, HAVOK};
    fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    type Lanes = [f32; 4];
    fn matrix(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let m = e.mem.alloc(0x30);
        for (i, c) in columns.iter().enumerate() {
            store_lanes(e, m + 16 * i as u32, [c[0], c[1], c[2], 9.0]);
        }
        m
    }
    #[test]
    fn largest_element_above_the_diagonal() {
        Diff::new(entry!(
            0x00cd_5400,
            numeric_ops::hkmatrix3::largest_element_above_the_diagonal(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let m = matrix(e, [[0.0, 100.0, 0.0], [1.0, 0.0, 0.0], [-5.0, 2.0, 0.0]]);
            let (column, row) = (e.mem.alloc(4), e.mem.alloc(4));
            e.mem.set_u32(column, 0xaaaa);
            e.mem.set_u32(row, 0xbbbb);
            args![m, column, row].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_90_weights {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{numeric_ops, HAVOK};
    fn vector(e: &mut Engine, v: [f32; 3]) -> Ptr {
        let at = e.mem.alloc(0x40);
        for (i, c) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, c);
        }
        e.mem.set_f32(at + 12, 1.0);
        Ptr::new(at)
    }
    #[test]
    fn weights() {
        Diff::new(entry!(
            0x00cd_7530,
            numeric_ops::support_90_weights::weights(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let [p, a, b, c] = [
                [0.25, 0.25, 0.0],
                [0.0; 3],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
            ]
            .map(|v| vector(e, v));
            let out = e.mem.alloc(0x10);
            for i in 0..3 {
                e.mem.set_f32(out + 4 * i, 9.0);
            }
            args![p, a, b, c, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkaskeletonmapper {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::numeric_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALIGNED_TOLERANCE: u32 = 0x0101_3ea4;
    const HALF_LANES: u32 = 0x010c_71d0;
    const REPORTER: u32 = 0x0126_8360;
    const STREAM_CONSTRUCTOR: u32 = 0x00cb_1600;
    const STREAM_DESTRUCTOR: u32 = 0x00cc_00e0;
    const STREAM_FLOAT: u32 = 0x00cc_0320;
    const STREAM_POINTER: u32 = 0x00cc_05a0;
    const STREAM_TEXT: u32 = 0x00cc_01c0;
    const THREE_LANES: u32 = 0x010c_71c0;
    fn check_data(
        e: &mut Engine,
        skeletons: (u32, u32),
        entries: &[(i16, i16, Vec4)],
        kind: u32,
    ) -> u32 {
        let data = e.mem.alloc(0x70);
        let records = e.mem.alloc(0x40 * entries.len().max(1) as u32);
        for (k, (a, b, translation)) in entries.iter().enumerate() {
            let at = records + 0x40 * k as u32;
            e.mem.set_u16(at, *a as u16);
            e.mem.set_u16(at + 2, *b as u16);
            crate::store_vec(e, at + 0x10, *translation);
        }
        e.mem.set_u32(data, skeletons.0);
        e.mem.set_u32(data + 4, skeletons.1);
        e.mem.set_u32(data + 8, records);
        e.mem.set_u32(data + 0xc, entries.len() as u32);
        e.mem.set_u32(data + 0x64, kind);
        data
    }
    fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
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
    fn stream_doubles(e: &mut Engine, log: &Log) {
        let l = Rc::clone(log);
        e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
            l.borrow_mut().push((STREAM_CONSTRUCTOR, vec![a[2]]));
            Ret::default()
        });
        for address in [STREAM_TEXT, STREAM_POINTER, STREAM_FLOAT] {
            let l = Rc::clone(log);
            e.register_double(address, move |_, a| {
                l.borrow_mut().push((address, vec![a[1]]));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        let l = Rc::clone(log);
        e.register_double(STREAM_DESTRUCTOR, move |_, _| {
            l.borrow_mut().push((STREAM_DESTRUCTOR, vec![]));
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, REPORT_DOUBLE);
        let reporter = e.mem.alloc(0x10);
        e.mem.set_u32(reporter, vtable);
        e.set_global(REPORTER, reporter);
        let l = Rc::clone(log);
        e.register_double(REPORT_DOUBLE, move |_, a| {
            l.borrow_mut()
                .push((REPORT_DOUBLE, vec![a[1], a[2], a[4], a[5]]));
            Ret::default()
        });
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const REPORT_DOUBLE: u32 = 0x0900_0030;
    fn at(translation: Vec4, scale: f32) -> Transform {
        [translation, IDENTITY, [scale; 4]]
    }
    fn words16(e: &mut Engine, values: &[u16]) -> u32 {
        let at = e.mem.alloc(2 * values.len().max(1) as u32);
        for (k, value) in values.iter().enumerate() {
            e.mem.set_u16(at + 2 * k as u32, *value);
        }
        at
    }
    const IDENTITY: Vec4 = [0.0, 0.0, 0.0, 1.0];
    type Transform = [Vec4; 3];

    pub(crate) type Vec4 = [f32; 4];
    const LOCK_TRANSLATIONS: u32 = 0x00cd_e1d0;
    const LOCK_TRANSLATIONS_FROM_REFERENCE: u32 = 0x00cd_e2d0;
    const NOT_OWNED: u32 = 0x8000_0000;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    fn log_calls(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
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
    fn pose(e: &mut Engine, transforms: &[Transform]) -> u32 {
        let at = e.mem.alloc(0x30 * transforms.len().max(1) as u32);
        for (k, transform) in transforms.iter().enumerate() {
            put_transform(e, at + 0x30 * k as u32, *transform);
        }
        at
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
    fn put_transform(e: &mut Engine, at: u32, transform: Transform) {
        for (k, v) in transform.into_iter().enumerate() {
            crate::store_vec(e, at + 0x10 * k as u32, v);
        }
    }
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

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
    fn new_data(e: &mut Engine) -> u32 {
        let data = e.mem.alloc(0x70);
        for field in [0x10, 0x1c, 0x28] {
            e.mem.set_u32(data + field, NOT_OWNED);
        }
        data
    }
    fn source_data(e: &mut Engine) -> (u32, u32, u32) {
        let data = new_data(e);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        e.mem.set_u32(data, first);
        e.mem.set_u32(data + 4, second);
        fill_array(e, data + 8, 0x40, 2, 2, 1);
        fill_array(e, data + 0x14, 0x70, 1, 1, 50);
        let words = words16(e, &[7, 8, 9]);
        e.mem.set_u32(data + 0x20, words);
        e.mem.set_u32(data + 0x24, 3);
        e.mem.set_u32(data + 0x28, 3);
        crate::store_vec(e, data + 0x30, [1.0, 2.0, 3.0, 4.0]);
        crate::store_vec(e, data + 0x40, [5.0, 6.0, 7.0, 8.0]);
        crate::store_vec(e, data + 0x50, [9.0, 10.0, 11.0, 12.0]);
        e.mem.set_u8(data + 0x60, 1);
        e.mem.set_u32(data + 0x64, 0x77);
        (data, first, second)
    }
    const FREE_DOUBLE: u32 = 0x0900_0010;
    const SIZED_ALLOCATE_DOUBLE: u32 = 0x0900_000c;
    fn fill_array(e: &mut Engine, array: u32, size: u32, count: u32, capacity: u32, seed: u8) {
        let data = e.mem.alloc(capacity.max(1) * size);
        for k in 0..count * size {
            e.mem.set_u8(data + k, seed.wrapping_add(k as u8));
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, count);
        e.mem.set_u32(array + 8, capacity);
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
    #[test]
    fn hka_skeleton_mapper_check_mapping() {
        Diff::new(entry!(
            0x00ce_2ae0,
            numeric_ops::hkaskeletonmapper::hka_skeleton_mapper_check_mapping(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            crate::store_vec(e, 0x010c_71e0, [-0.5; 4]);
            crate::store_vec(e, THREE_LANES, [3.0; 4]);
            crate::store_vec(e, HALF_LANES, [0.5; 4]);
            crate::store_vec(e, 0x010c_7170, [1.0; 4]);
            crate::store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
            crate::store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            crate::store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
            e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

            let log = new_log();
            stream_doubles(e, &log);
            let a = skeleton(e, &[0xffff, 0], &[0, 0]);
            let b = skeleton(e, &[0xffff, 0], &[1, 0]);
            let entries = [
                (0, 0, [3.0, 4.0, 0.0, 9.0]),
                (1, 1, [30.0, 0.0, 0.0, 0.0]),
                (1, 0, [0.001, 0.0, 0.0, 0.0]),
            ];
            let data = check_data(e, (a, b), &entries, 0);
            args![data].to_vec()
        })
        .goes_by_address(&[0x00cb_1600, 0x00cc_01c0, 0x00cc_05a0, 0x00cc_00e0])
        .run()
        .assert_same();
    }

    #[test]
    fn hka_skeleton_mapper_map_pose() {
        Diff::new(entry!(
            0x00ce_3a00,
            numeric_ops::hkaskeletonmapper::hka_skeleton_mapper_map_pose(Ptr, Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let mode = [0u32, 1, 2, 3][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            crate::store_vec(e, 0x010c_71e0, [-0.5; 4]);
            crate::store_vec(e, THREE_LANES, [3.0; 4]);
            crate::store_vec(e, HALF_LANES, [0.5; 4]);
            crate::store_vec(e, 0x010c_7170, [1.0; 4]);
            crate::store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
            crate::store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            crate::store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
            e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

            let log = new_log();
            let (_buffer, _stream) = profile_stream(e);
            log_calls(e, &log, QUATERNION_SET_MUL);
            log_calls(e, &log, LOCK_TRANSLATIONS);
            log_calls(e, &log, LOCK_TRANSLATIONS_FROM_REFERENCE);
            let a = skeleton(e, &[0xffff], &[0]);
            let b = skeleton(e, &[0xffff, 0, 0xffff], &[0; 3]);
            let me = mapper(e, a, b);
            put_simple(e, me, &[(0, 1, at([1.0, 0.0, 0.0, 0.0], 3.0))]);
            let unmapped = words16(e, &[2]);
            e.mem.set_u32(me + 0x30, unmapped);
            e.mem.set_u32(me + 0x34, 1);
            e.mem.set_u8(me + 0x70, 1);
            let pose_a = pose(e, &[at([10.0, 0.0, 0.0, 0.0], 2.0)]);
            let local_pose_b = pose(
                e,
                &[
                    at([0.0; 4], 1.0),
                    at([0.0; 4], 1.0),
                    at([7.0, 8.0, 9.0, 0.0], 5.0),
                ],
            );
            let pose_b = pose(e, &[at([0.0; 4], 1.0); 3]);
            args![me, pose_a, local_pose_b, pose_b, mode].to_vec()
        })
        .goes_by_address(&[0x00c6_6320])
        .run()
        .assert_same();
    }

    #[test]
    fn assigning_to_empty_data_takes_the_skeletons_makes_room_and_copies_everything() {
        Diff::new(
            entry!(0x00ce_4ae0, numeric_ops::hkaskeletonmapper::assigning_to_empty_data_takes_the_skeletons_makes_room_and_copies_everything(Ptr, Ptr) -> Ptr),
        )
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                crate::store_vec(e, 0x010c_71e0, [-0.5; 4]);
                crate::store_vec(e, THREE_LANES, [3.0; 4]);
                crate::store_vec(e, HALF_LANES, [0.5; 4]);
                crate::store_vec(e, 0x010c_7170, [1.0; 4]);
                crate::store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
                crate::store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                crate::store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
                e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

                let log = new_log();
                let (router, _) = heap(e, &log);
                let _allocator = e.mem.u32(router + 0x10);
                array_doubles(e, &log);
                log_calls(e, &log, ADD_REFERENCE);
                log_calls(e, &log, REMOVE_REFERENCE);
                let (source, _first, _second) = source_data(e);
                let dest = new_data(e);
                let (old_first, old_second) = (e.mem.alloc(0x10), e.mem.alloc(0x10));
                e.mem.set_u32(dest, old_first);
                e.mem.set_u32(dest + 4, old_second);
                args![dest, source].to_vec()
            })
            .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
            .run()
            .assert_same();
    }
}

mod hkpinertiatensorcomputer {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{numeric_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const AABB_ONES: u32 = 0x010e_c7f0;
    const ABS_MASK: u32 = 0x0101_7d10;
    const CYLINDER_UP: u32 = 0x0126_8390;
    const EIGHT: u32 = 0x0102_40b0;
    const FIVE_D: u32 = 0x0102_0998;
    const FLAT_LIMIT: u32 = 0x0107_18c0;
    const FOUR_D: u32 = 0x0101_db80;
    const FOUR_PI_D: u32 = 0x010c_bf50;
    const HALF_D: u32 = 0x0101_1588;
    const JACOBI_THRESHOLD: u32 = 0x010c_b428;
    const LARGE_FLOAT: u32 = 0x0104_da48;
    const MARGIN_SEED: u32 = 0x011b_153c;
    const MINIMUM_VOLUME_D: u32 = 0x010c_bf48;
    const MINUS_ONE_F32: u32 = 0x0101_2054;
    const MINUS_THREE_EIGHTHS_D: u32 = 0x010c_bf60;
    const NEARLY_ONE_D: u32 = 0x010c_bf70;
    const NINE_D: u32 = 0x0102_e438;
    const ONE_D: u32 = 0x0101_2070;
    const PI_D: u32 = 0x0101_ff40;
    const PROJECTION_DIVISORS: [(u32, u32); 9] = [
        (0x10, 0x0103_4208),
        (0x18, 0x0103_5710),
        (0x24, 0x0102_fc70),
        (0x14, 0x010a_57b8),
        (0x20, 0x010a_57b0),
        (0x30, 0x0107_4f30),
        (0x1c, 0x0103_56d8),
        (0x28, 0x0101_2638),
        (0x2c, 0x010c_bf58),
    ];
    const QUARTER_D: u32 = 0x0102_90b0;
    const RETRY_PARAMETER: u32 = 0x0101_3ea4;
    const SPHERE_MOMENT_FACTOR: u32 = 0x0102_90c0;
    const SPHERE_VOLUME_FACTOR: u32 = 0x010c_bf40;
    const TENTH_D: u32 = 0x0101_ffa0;
    const THIRD: u32 = 0x0109_9ee0;
    const THIRD_F32: u32 = 0x0106_c2e0;
    const THREE_D: u32 = 0x0102_1928;
    const THREE_EIGHTHS_D: u32 = 0x010c_bf68;
    const TINY_AREA: u32 = 0x010c_bf78;
    const TWELVE_D: u32 = 0x0103_5710;
    const TWO_D: u32 = 0x0101_1590;
    fn exe_data(e: &mut Engine) {
        for (address, bits) in [
            (ZERO_F32, 0),
            (THREE_F32, 3.0f32.to_bits()),
            (HALF_F32, 0.5f32.to_bits()),
            (MINUS_ONE_F32, (-1.0f32).to_bits()),
            (LARGE_FLOAT, 0x7f7f_ffee),
            (JACOBI_THRESHOLD, 1.4210855e-14f32.to_bits()),
            (THIRD_F32, 0x3eaa_aaab),
            (FLAT_LIMIT, 0x3727_c5ac),
            (TINY_AREA, 0x36a7_c5ac),
            (RETRY_PARAMETER, 0x3c23_d70a),
            (MARGIN_SEED, 0.05f32.to_bits()),
        ] {
            e.mem.set_u32(address, bits);
        }
        for (address, words) in [
            (SIGN_MASK, [0x8000_0000; 4]),
            (ABS_MASK, [0x7fff_ffff; 4]),
            (AABB_ONES, [1.0f32.to_bits(); 4]),
            (CYLINDER_UP, [0, 0, 1.0f32.to_bits(), 0]),
        ] {
            for (lane, word) in words.into_iter().enumerate() {
                e.mem.set_u32(address + 4 * lane as u32, word);
            }
        }
        for (address, value) in [
            (SPHERE_MOMENT_FACTOR, 0.4),
            (SPHERE_VOLUME_FACTOR, f64::from(4.1887903f32)),
            (THIRD, f64::from(0.33333334f32)),
            (EIGHT, 8.0),
            (ONE_D, 1.0),
            (TWO_D, 2.0),
            (THREE_D, 3.0),
            (FOUR_D, 4.0),
            (HALF_D, 0.5),
            (FIVE_D, 5.0),
            (FOUR_PI_D, f64::from(12.566371f32)),
            (MINIMUM_VOLUME_D, 1.1920928955078125e-5),
            (NINE_D, 9.0),
            (TWELVE_D, 12.0),
            (TENTH_D, 0.1),
            (PI_D, f64::from(std::f32::consts::PI)),
            (QUARTER_D, 0.25),
            (THREE_EIGHTHS_D, 0.375),
            (MINUS_THREE_EIGHTHS_D, -0.375),
            (NEARLY_ONE_D, f64::from(0.99999f32)),
        ] {
            e.mem.set_f64(address, value);
        }
        let divisors = [6.0, 12.0, 20.0, -6.0, -12.0, -20.0, 24.0, 60.0, -60.0];
        for ((_, address), value) in PROJECTION_DIVISORS.into_iter().zip(divisors) {
            e.mem.set_f64(address, value);
        }
    }
    fn put_vec(e: &mut Engine, v: Vec4) -> u32 {
        let at = e.mem.alloc(0x10);
        crate::store_vec(e, at, v);
        at
    }

    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    const CHANGE_BASIS: u32 = 0x00cd_5880;
    const HULL_BUILD: u32 = 0x00d7_7200;
    const HULL_BUILD_MASS: u32 = 0x00d7_62f0;
    const HULL_CENTRE: u32 = 0x00d7_5600;
    const HULL_CONFIG_CONSTRUCT: u32 = 0x00d7_4d40;
    const HULL_CONSTRUCT: u32 = 0x00d7_6ca0;
    const HULL_DESTRUCT: u32 = 0x00d7_6940;
    const HULL_DIMENSIONS: u32 = 0x00d7_4e10;
    const HULL_EXPAND: u32 = 0x00d7_7be0;
    const HULL_ROWS: u32 = 0x00d7_5560;
    const HULL_SURFACE_AREA: u32 = 0x00d7_5390;
    const HULL_VOLUME: u32 = 0x00d7_52e0;
    const MATRIX_ADD: u32 = 0x00cd_5140;
    const MATRIX_SCALE: u32 = 0x00cd_4c70;
    const MATRIX_SUB: u32 = 0x00cd_5180;
    fn hull_doubles(e: &mut Engine, log: &Log, centre: u32, rows: u32) {
        for address in [
            HULL_CONSTRUCT,
            HULL_CONFIG_CONSTRUCT,
            HULL_BUILD_MASS,
            HULL_EXPAND,
            HULL_DESTRUCT,
        ] {
            log_double(e, log, address, 0);
        }
        let sink = Rc::clone(log);
        e.register_double(HULL_BUILD, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..3).map(|word| e.mem.u32(a[1] + 4 * word)));
            sink.borrow_mut().push((HULL_BUILD, words));
            Ret::default()
        });
        log_double(e, log, HULL_DIMENSIONS, 3);
        log_double(e, log, HULL_CENTRE, centre);
        log_double(e, log, HULL_ROWS, rows);
        e.register_double(HULL_SURFACE_AREA, |_, _| Ret {
            st0: 10.0,
            ..Ret::default()
        });
        let mut volumes = 0;
        e.register_double(HULL_VOLUME, move |_, _| {
            volumes += 1;
            Ret {
                st0: if volumes == 1 { 1e-6 } else { 2.0 },
                ..Ret::default()
            }
        });
    }
    fn matrix_doubles(e: &mut Engine, log: &Log) {
        e.register_double(MATRIX_SCALE, |e, a| {
            let factor = e.mem.f32(a[1]);
            for lane in 0..12 {
                let at = a[0] + 0x10 * (lane / 4) + 4 * (lane % 4);
                e.mem.set_f32(at, e.mem.f32(at) * factor);
            }
            Ret::default()
        });
        for (address, combine) in [
            (MATRIX_SUB, (|a, b| a - b) as fn(f32, f32) -> f32),
            (MATRIX_ADD, |a, b| a + b),
        ] {
            e.register_double(address, move |e, a| {
                for lane in 0..12 {
                    let offset = 0x10 * (lane / 4) + 4 * (lane % 4);
                    let value = combine(e.mem.f32(a[0] + offset), e.mem.f32(a[1] + offset));
                    e.mem.set_f32(a[0] + offset, value);
                }
                Ret::default()
            });
        }
        log_double(e, log, CHANGE_BASIS, 0);
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn put_rows(e: &mut Engine, rows: [Vec4; 3]) -> u32 {
        put_vecs(e, &rows)
    }
    fn tensor(diagonal: [f32; 3], pairs: [f32; 3]) -> [Vec4; 3] {
        let [xx, yy, zz] = diagonal;
        let [xy, yz, zx] = pairs;
        [[xx, xy, zx, 0.0], [xy, yy, yz, 0.0], [zx, yz, zz, 0.0]]
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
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
    fn put_vecs(e: &mut Engine, vectors: &[Vec4]) -> u32 {
        let at = e.mem.alloc(0x10 * vectors.len() as u32);
        for (index, v) in vectors.iter().enumerate() {
            crate::store_vec(e, at + 0x10 * index as u32, *v);
        }
        at
    }
    const CENTRE: u32 = 0x10;
    const INERTIA: u32 = 0x20;
    const MASS: u32 = 4;
    const VOLUME: u32 = 0;
    fn put_record(e: &mut Engine, volume: f32, mass: f32, centre: Vec4, rows: [Vec4; 3]) -> u32 {
        let at = e.mem.alloc(0x50);
        e.mem.set_f32(at + VOLUME, volume);
        e.mem.set_f32(at + MASS, mass);
        crate::store_vec(e, at + CENTRE, centre);
        for (index, row) in rows.into_iter().enumerate() {
            crate::store_vec(e, at + INERTIA + 0x10 * index as u32, row);
        }
        at
    }
    const IDENTITY_ROWS: [Vec4; 3] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ];
    fn element_list(e: &mut Engine, translations: &[Vec4]) -> u32 {
        let data = e.mem.alloc(0x90 * translations.len() as u32);
        for (index, translation) in translations.iter().enumerate() {
            let element = data + 0x90 * index as u32;
            e.mem.set_f32(element + VOLUME, 1.0);
            e.mem.set_f32(element + MASS, 1.0);
            for (row, vector) in IDENTITY_ROWS.into_iter().enumerate() {
                crate::store_vec(
                    e,
                    element + INERTIA + 0x10 * row as u32,
                    tensor([0.4; 3], [0.0; 3])[row],
                );
                crate::store_vec(e, element + 0x50 + 0x10 * row as u32, vector);
            }
            crate::store_vec(e, element + 0x80, *translation);
        }
        let list = e.mem.alloc(0x10);
        e.mem.set_u32(list, data);
        e.mem.set_u32(list + 4, translations.len() as u32);
        list
    }
    fn heap(e: &mut Engine, log: &Log) -> (u32, u32) {
        let stack = e.mem.alloc(0x1000);
        let allocator = logging_object(e, log, ALLOCATOR);
        e.register_double(ALLOCATOR + 0xc, |e, a| {
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for (address, grow) in [(ARRAY_RESERVE, false), (ARRAY_GROW, true)] {
            let log = Rc::clone(log);
            e.register_double(address, move |e, a| {
                log.borrow_mut().push((address, a.to_vec()));
                let array = a[1];
                let (data, size) = (e.mem.u32(array), e.mem.u32(array + 4));
                let (capacity, element) = if grow {
                    ((e.mem.u32(array + 8) & 0x3fff_ffff).max(1) * 2, a[2])
                } else {
                    (a[2], a[3])
                };
                let moved = if size > 0 {
                    e.mem.bytes(data, size * element)
                } else {
                    Vec::new()
                };
                let buffer = e.mem.alloc(capacity * element);
                e.mem.write(buffer, &moved);
                e.mem.set_u32(array, buffer);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
        }
        (router, stack)
    }
    fn mesh(e: &mut Engine, corners: &[Vec4], faces: &[[u32; 3]]) -> u32 {
        let vertices = put_vecs(e, corners);
        let triangles = e.mem.alloc(0x10 * faces.len().max(1) as u32);
        for (index, face) in faces.iter().enumerate() {
            for (corner, vertex) in face.iter().enumerate() {
                e.mem
                    .set_u32(triangles + 0x10 * index as u32 + 4 * corner as u32, *vertex);
            }
        }
        let mesh = e.mem.alloc(0x20);
        e.mem.set_u32(mesh, vertices);
        e.mem.set_u32(mesh + 4, corners.len() as u32);
        e.mem.set_u32(mesh + 0xc, triangles);
        e.mem.set_u32(mesh + 0x10, faces.len() as u32);
        mesh
    }
    const ALLOCATOR: u32 = 0x0900_0000;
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
    pub(crate) const ARRAY_GROW: u32 = 0x00c9_0940;
    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn hkp_inertia_tensor_computer_compute_box_volume_mass_properties() {
        Diff::new(
            entry!(0x00ce_baf0, numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_box_volume_mass_properties(Ptr, f32, Ptr) -> u32),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                exe_data(e);

                let half = put_vec(e, [1.0, 2.0, 3.0, 0.0]);
                let out = e.mem.alloc(0x50);
                args![half, 6.0f32, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_inertia_tensor_computer_compute_convex_hull_mass_properties() {
        Diff::new(
            entry!(0x00ce_bbb0, numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_convex_hull_mass_properties(Ptr, f32, Ptr) -> u32),
        )
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                exe_data(e);

                let log = new_log();
                matrix_doubles(e, &log);
                let centre = put_vec(e, [1.0, 2.0, 3.0, 0.0]);
                let hull_rows = put_rows(e, tensor([1.0, 2.0, 3.0], [0.0; 3]));
                hull_doubles(e, &log, centre, hull_rows);
                let source = e.mem.alloc(0x10);
                let out = e.mem.alloc(0x50);
                args![source, 0.0f32, out].to_vec()
            })
            .goes_by_address(&[
                0x00d7_4d40,
                0x00d7_7200,
                0x00d7_4e10,
                0x00d7_62f0,
                0x00d7_52e0,
                0x00d7_7be0,
                0x00d7_5600,
                0x00d7_5560,
                0x00d7_6940,
            ])
            .run()
            .assert_same();
    }

    #[test]
    fn rows_are_copied_and_scaled_by_the_mass_ratio() {
        Diff::new(entry!(
            0x00ce_bdf0,
            numeric_ops::hkpinertiatensorcomputer::rows_are_copied_and_scaled_by_the_mass_ratio(
                Ptr, f32, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            exe_data(e);

            let log = new_log();
            matrix_doubles(e, &log);
            let rows = tensor([1.0, 2.0, 3.0], [0.5, 0.25, 0.125]);
            let source = put_record(e, 1.0, 2.0, [4.0, 5.0, 6.0, 7.0], rows);
            let block = e.mem.alloc(0xa0);
            args![source, 6.0f32, block].to_vec()
        })
        .goes_by_address(&[0x00cd_4c70])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_inertia_tensor_computer_shift_inertia_to_com() {
        Diff::new(entry!(
            0x00ce_be80,
            numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_shift_inertia_to_com(
                Ptr, f32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            exe_data(e);

            let offset = put_vec(e, [1.0, 2.0, 3.0, 0.0]);
            let inertia = put_rows(e, tensor([10.0, 20.0, 30.0], [0.0; 3]));
            args![offset, 2.0f32, inertia].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_opposite_shift_adds_the_parallel_axis_terms() {
        Diff::new(entry!(
            0x00ce_bf30,
            numeric_ops::hkpinertiatensorcomputer::the_opposite_shift_adds_the_parallel_axis_terms(
                Ptr, f32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            exe_data(e);

            let offset = put_vec(e, [1.0, 2.0, 3.0, 0.0]);
            let inertia = put_rows(e, tensor([10.0, 20.0, 30.0], [0.0; 3]));
            args![offset, 2.0f32, inertia].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn scaling_a_record_scales_its_mass_and_rows() {
        Diff::new(entry!(
            0x00ce_bfd0,
            numeric_ops::hkpinertiatensorcomputer::scaling_a_record_scales_its_mass_and_rows(
                Ptr, f32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            exe_data(e);

            let log = new_log();
            matrix_doubles(e, &log);
            let rows = tensor([1.0, 2.0, 3.0], [0.5, 0.25, 0.125]);
            let record = put_record(e, 1.0, 3.0, [0.0; 4], rows);
            args![record, 2.0f32].to_vec()
        })
        .goes_by_address(&[0x00cd_4c70])
        .run()
        .assert_same();
    }

    #[test]
    fn internal_inertia_tensor_computer_compute_inertial_tensor_internal() {
        Diff::new(entry!(0x00ce_c6b0, numeric_ops::hkpinertiatensorcomputer::internal_inertia_tensor_computer_compute_inertial_tensor_internal(Ptr, f32, f32, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                exe_data(e);

                let this = e.mem.alloc(0x90);
                e.mem.set_f32(this + 0x64, 1.0);
                for (offset, value) in [
                    (0x68, 0.5),
                    (0x6c, 0.5),
                    (0x70, 0.5),
                    (0x74, 1.0 / 3.0),
                    (0x78, 1.0 / 3.0),
                    (0x7c, 1.0 / 3.0),
                    (0x80, 0.25),
                    (0x84, 0.25),
                    (0x88, 0.25),
                ] {
                    e.mem.set_f32(this + offset, value);
                }
                let centre = e.mem.alloc(0x10);
                let inertia = e.mem.alloc(0x30);
                args![this, 2.0f32, 2.0f32, centre, inertia].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn a_record_is_given_a_new_mass_and_its_rows() {
        Diff::new(entry!(
            0x00ce_cc90,
            numeric_ops::hkpinertiatensorcomputer::a_record_is_given_a_new_mass_and_its_rows(
                Ptr, f32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            exe_data(e);

            let log = new_log();
            matrix_doubles(e, &log);
            let rows = tensor([1.0, 2.0, 3.0], [0.5, 0.25, 0.125]);
            let record = put_record(e, 1.0, 2.0, [0.0; 4], rows);
            args![record, 6.0f32].to_vec()
        })
        .goes_by_address(&[0x00cd_4c70])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_inertia_tensor_computer_compute_sphere_surface_mass_properties() {
        Diff::new(
            entry!(0x00ce_ccf0, numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_sphere_surface_mass_properties(f32, f32, f32, Ptr) -> u32),
        )
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                exe_data(e);

                let log = new_log();
                matrix_doubles(e, &log);
                let out = e.mem.alloc(0x50);
                args![2.0f32, 10.0f32, 0.5f32, out].to_vec()
            })
            .goes_by_address(&[0x00ce_ba60, 0x00cd_5180, 0x00ce_bfd0])
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_inertia_tensor_computer_compute_box_surface_mass_properties() {
        Diff::new(
            entry!(0x00ce_ce50, numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_box_surface_mass_properties(Ptr, f32, f32, Ptr) -> u32),
        )
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                exe_data(e);

                let log = new_log();
                matrix_doubles(e, &log);
                let half = put_vec(e, [1.0, 2.0, 3.0, 0.0]);
                let out = e.mem.alloc(0x50);
                args![half, 12.0f32, 0.5f32, out].to_vec()
            })
            .goes_by_address(&[0x00ce_baf0, 0x00cd_5180, 0x00ce_bfd0])
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_inertia_tensor_computer_combine_mass_properties() {
        Diff::new(
            entry!(0x00ce_d090, numeric_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_combine_mass_properties(Ptr, Ptr) -> u32),
        )
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                exe_data(e);

                let log = new_log();
                matrix_doubles(e, &log);
                let list = element_list(e, &[[1.0, 0.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0]]);
                let out = e.mem.alloc(0x50);
                args![list, out].to_vec()
            })
            .goes_by_address(&[0x00c7_f640, 0x00cd_5880, 0x00ce_bf30, 0x00cd_5140])
            .run()
            .assert_same();
    }

    #[test]
    fn the_faces_of_a_plate_share_the_mass_by_area() {
        Diff::new(
            entry!(0x00ce_fb90, numeric_ops::hkpinertiatensorcomputer::the_faces_of_a_plate_share_the_mass_by_area(Ptr, f32, u8, f32, Ptr) -> u32),
        )
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                exe_data(e);

                let log = new_log();
                matrix_doubles(e, &log);
                let (router, _) = heap(e, &log);
                let _allocator = e.mem.u32(router + 0x10);
                let square = mesh(
                    e,
                    &[
                        [0.0; 4],
                        [1.0, 0.0, 0.0, 0.0],
                        [1.0, 1.0, 0.0, 0.0],
                        [0.0, 1.0, 0.0, 0.0],
                    ],
                    &[[0, 1, 2], [0, 2, 3]],
                );
                let out = put_record(e, 7.0, 7.0, [7.0; 4], [[7.0; 4]; 3]);
                args![square, 1e-6f32, 1u8, 12.0f32, out].to_vec()
            })
            .goes_by_address(&[
                0x00c8_5750,
                0x00c9_08c0,
                0x00ce_e290,
                0x00ce_bf30,
                0x00cd_5140,
                0x00ce_be80,
            ])
            .run()
            .assert_same();
    }
}

mod hkpkdtreeworldmanager {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::numeric_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_BUFFERS: u32 = 0x00d9_d800;
    const BUILD_TREE: u32 = 0x00d9_db30;
    const CINFO_CONSTRUCT: u32 = 0x00d9_76d0;
    const COMPLETE_DISTRIBUTED_BUILD: u32 = 0x00d9_d950;
    const DEALLOCATE_BUFFERS: u32 = 0x00d9_d840;
    const JOB_QUEUE_PROCESS_ALL: u32 = 0x00d0_51b0;
    const MEDIATOR_CONSTRUCT: u32 = 0x00d9_df50;
    const MEDIATOR_NUM_PRIMITIVES: u32 = 0x00d9_e000;
    const PROJECT_PRIMITIVES: u32 = 0x00d9_dab0;
    const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;
    const SEMAPHORE_CONSTRUCT: u32 = 0x00d0_4350;
    const SEMAPHORE_DESTRUCT: u32 = 0x00d0_4370;
    const TREE_CONSTRUCT: u32 = 0x00d9_7970;
    const TREE_DESTRUCT: u32 = 0x00d9_7850;
    fn manager(
        e: &mut Engine,
        log: &Log,
        old_tree: u32,
        blocks: Vec<u32>,
        grants: Vec<(u32, i32)>,
    ) -> Manager {
        let heap = heap_allocator(e, log, blocks);
        let stack = stack_allocator(e, log, grants);
        install_router(e, heap, stack);
        for address in [
            MEDIATOR_CONSTRUCT,
            CINFO_CONSTRUCT,
            TREE_DESTRUCT,
            PROJECT_PRIMITIVES,
            BUILD_TREE,
            DEALLOCATE_BUFFERS,
            COMPLETE_DISTRIBUTED_BUILD,
            SEMAPHORE_DESTRUCT,
            SEMAPHORE_ACQUIRE,
            JOB_QUEUE_PROCESS_ALL,
        ] {
            log_double(e, log, address, 0);
        }
        log_double(e, log, MEDIATOR_NUM_PRIMITIVES, 7);
        for address in [TREE_CONSTRUCT, SEMAPHORE_CONSTRUCT] {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        let sink = Rc::clone(log);
        e.register_double(ALLOCATE_BUFFERS, move |e, a| {
            sink.borrow_mut().push((ALLOCATE_BUFFERS, a.to_vec()));
            e.mem.set_u32(a[0], 0x5000);
            e.mem.set_u32(a[0] + 4, 0x6000);
            Ret::default()
        });
        let broad_phase = broad_phase_object(e, log);
        let sink = Rc::clone(log);
        e.register_double(BROAD_PHASE + 0x40, move |e, a| {
            sink.borrow_mut().push((BROAD_PHASE + 0x40, a.to_vec()));
            crate::store_vec(e, a[1], [1.0, 2.0, 3.0, 0.0]);
            crate::store_vec(e, a[2], [4.0, 5.0, 6.0, 0.0]);
            Ret::default()
        });
        let (stream, records) = monitor(e, 0x100);
        let world = e.mem.alloc(0x200);
        e.mem.set_u32(world + 0x58, broad_phase);
        e.mem.set_u32(world + 0x78, 0x7878);
        let fixed = e.mem.alloc(0x60);
        e.mem.set_u32(world + 0x20, fixed);
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x1c, world);
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, old_tree);
        let collidables = e.mem.alloc(0x10);
        e.mem.set_u32(collidables, 0x1234_5000);
        e.mem.set_u32(collidables + 4, 5);
        Manager {
            this,
            world,
            slot,
            collidables,
            heap,
            stream,
            records,
        }
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn tree(e: &mut Engine) -> u32 {
        let tree = e.mem.alloc(0x50);
        e.mem.set_u32(tree, 0x1111);
        e.mem.set_u32(tree + 0x10, 0x2222);
        e.mem.set_u32(tree + 0x14, 5);
        e.mem.set_u32(tree + 0x18, 7);
        e.mem.set_u32(tree + 0x1c, 0x3333);
        tree
    }
    const BROAD_PHASE: u32 = 0x0900_0000;
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Manager {
        this: u32,
        world: u32,
        slot: u32,
        collidables: u32,
        heap: u32,
        stream: u32,
        records: u32,
    }
    fn broad_phase_object(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x48);
        for slot in (0..0x48).step_by(4) {
            log_double(e, log, BROAD_PHASE + slot, 0);
            e.mem.set_u32(vtable + slot, BROAD_PHASE + slot);
        }
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }
    fn heap_allocator(e: &mut Engine, log: &Log, blocks: Vec<u32>) -> u32 {
        let object = logging_object(e, log, HEAP);
        let sink = Rc::clone(log);
        let mut next = blocks.into_iter();
        e.register_double(HEAP + 4, move |_, a| {
            sink.borrow_mut().push((HEAP + 4, a.to_vec()));
            Ret {
                eax: next.next().unwrap_or(0),
                ..Ret::default()
            }
        });
        object
    }
    fn install_router(e: &mut Engine, heap: u32, stack: u32) {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, stack);
        e.mem.set_u32(router + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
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
    fn stack_allocator(e: &mut Engine, log: &Log, grants: Vec<(u32, i32)>) -> u32 {
        let object = logging_object(e, log, STACK);
        let sink = Rc::clone(log);
        let mut next = grants.into_iter();
        e.register_double(STACK + 0xc, move |e, a| {
            sink.borrow_mut().push((STACK + 0xc, a.to_vec()));
            let (block, bytes) = next.next().unwrap();
            e.mem.set_i32(a[1], bytes);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        object
    }
    const HEAP: u32 = 0x0900_1000;
    const STACK: u32 = 0x0900_2000;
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
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn pointer_array(e: &mut Engine, capacity: u32) -> u32 {
        let array = e.mem.alloc(0xc);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, 9);
        e.mem.set_u32(array + 8, capacity);
        array
    }
    fn populate_world(e: &mut Engine, world: u32) -> Vec<u32> {
        let list_of = |e: &mut Engine, items: &[u32]| {
            let list = e.mem.alloc(0x20);
            for (n, item) in items.iter().enumerate() {
                e.mem.set_u32(list + 4 * n as u32, *item);
            }
            list
        };
        let island = |e: &mut Engine, entities: &[u32]| {
            let list = list_of(e, entities);
            let island = e.mem.alloc(0x60);
            e.mem.set_u32(island + 0x48, list);
            e.mem.set_u32(island + 0x4c, entities.len() as u32);
            island
        };
        let array_at = |e: &mut Engine, at: u32, items: &[u32]| {
            let list = list_of(e, items);
            e.mem.set_u32(at, list);
            e.mem.set_u32(at + 4, items.len() as u32);
        };
        let entities: Vec<u32> = (0..7).map(|_| e.mem.alloc(0x30)).collect();
        let first = island(e, &entities[0..2]);
        let second = island(e, &entities[2..3]);
        let third = island(e, &entities[3..4]);
        array_at(e, world + 0x28, &[first, second]);
        array_at(e, world + 0x34, &[third]);
        let counted = e.mem.alloc(0x20);
        e.mem.set_u32(counted + 0x10, SHAPE);
        let ignored = e.mem.alloc(0x20);
        array_at(e, world + 0x110, &[counted, ignored]);
        let fixed = island(e, &entities[4..7]);
        e.mem.set_u32(world + 0x20, fixed);
        e.mem.set_u32(world + 0x24, entities[5]);
        vec![
            entities[0] + 0x10,
            entities[1] + 0x10,
            entities[2] + 0x10,
            entities[3] + 0x10,
            counted + 0x10,
            entities[4] + 0x10,
            entities[6] + 0x10,
        ]
    }
    const SHAPE: u32 = 0x5555;
    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const JOB_QUEUE_ADD_JOB: u32 = 0x00d0_4b50;
    fn distributed(
        e: &mut Engine,
        log: &Log,
        blocks: [u32; 3],
    ) -> (Manager, u32, Rc<RefCell<Vec<u8>>>) {
        let m = manager(
            e,
            log,
            0,
            blocks.to_vec(),
            vec![(0xa000, 0x20), (0xb000, 0)],
        );
        let snapshot = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&snapshot);
        let queue_log = Rc::clone(log);
        e.register_double(JOB_QUEUE_ADD_JOB, move |e, a| {
            queue_log.borrow_mut().push((JOB_QUEUE_ADD_JOB, a.to_vec()));
            *sink.borrow_mut() = e.mem.bytes(a[1], 0x60);
            Ret::default()
        });
        let workers = logging_object(e, log, WORKERS);
        (m, workers, snapshot)
    }
    const WORKERS: u32 = 0x0900_3000;
    #[test]
    fn build_tree_single_threaded() {
        Diff::new(entry!(
            0x00d0_a560,
            numeric_ops::hkpkdtreeworldmanager::build_tree_single_threaded(Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let new_block = tree(e);
            let m = manager(e, &log, 0x4444, vec![new_block], Vec::new());
            args![m.this, m.slot, m.collidables].to_vec()
        })
        .goes_by_address(&[
            0x00d9_df50,
            0x00d9_7850,
            0x00c8_5750,
            0x00d9_e000,
            0x00d9_76d0,
            0x00d9_7970,
            0x00d9_d800,
            0x00d9_dab0,
            0x00d9_d840,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn gather_collidables_from_world() {
        Diff::new(entry!(
            0x00d0_a6a0,
            numeric_ops::hkpkdtreeworldmanager::gather_collidables_from_world(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let m = manager(e, &log, 0, Vec::new(), Vec::new());
            log_double(e, &log, BROAD_PHASE + 0x24, 4);
            log_double(e, &log, ARRAY_RESERVE, 0);
            let _expected = populate_world(e, m.world);
            let array = pointer_array(e, 0x10);
            args![m.this, array].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn runs_a_job_on_the_queue_and_waits() {
        Diff::new(entry!(
            0x00d0_a810,
            numeric_ops::hkpkdtreeworldmanager::runs_a_job_on_the_queue_and_waits(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let new_block = tree(e);
            let job_block = e.mem.alloc(0x10);
            let semaphore = e.mem.alloc(4);
            let (m, workers, _snapshot) = distributed(e, &log, [new_block, job_block, semaphore]);
            args![m.this, m.slot, m.collidables, 0x7100u32, workers].to_vec()
        })
        .goes_by_address(&[
            0x00d9_76d0,
            0x00c8_5750,
            0x00d9_7970,
            0x00d9_d800,
            0x00d0_4350,
            0x00d0_4b50,
            0x00d0_51b0,
            0x00d0_4380,
            0x00d9_d950,
            0x00d9_d840,
            0x00d0_4370,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn picks_the_distributed_build_only_with_both_words() {
        Diff::new(entry!(
            0x00d0_ac40,
            numeric_ops::hkpkdtreeworldmanager::picks_the_distributed_build_only_with_both_words(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (queue, with_workers, _distributed_build) = [
                (0x7100u32, true, true),
                (0, true, false),
                (0x7100, false, false),
            ][0];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let new_block = tree(e);
            let job_block = e.mem.alloc(0x10);
            let semaphore = e.mem.alloc(4);
            let (m, object, _) = distributed(e, &log, [new_block, job_block, semaphore]);
            let workers = if with_workers { object } else { 0 };
            args![m.this, m.slot, m.collidables, queue, workers].to_vec()
        })
        .goes_by_address(&[0x00d0_a810])
        .run()
        .assert_same();
    }

    #[test]
    fn update_from_world() {
        Diff::new(entry!(
            0x00d0_ac70,
            numeric_ops::hkpkdtreeworldmanager::update_from_world(Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let new_block = tree(e);
            let m = manager(e, &log, 0, vec![new_block], Vec::new());
            log_double(e, &log, BROAD_PHASE + 0x24, 3);

            let data = Rc::new(RefCell::new(0u32));
            let sink = Rc::clone(&log);
            let kept = Rc::clone(&data);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                let block = e.mem.alloc(0x10);
                *kept.borrow_mut() = block;
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            e.mem.set_u8(m.this + 0x20, 1);
            args![m.this, 0u32, 0u32].to_vec()
        })
        .goes_by_address(&[0x00d0_a6a0, 0x00d0_ac40, 0x00c8_5750])
        .run()
        .assert_same();
    }
}

mod hkptrisampledheightfieldbvtreeshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::numeric_ops;
    use engine_typed::havok::numeric_ops::layouts::HkpTriSampledHeightFieldBvTreeShape;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const GET_EXTENTS_FOR_QUERY_AABB: u32 = 0x00d2_6940;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct ArrayRig {
        shape: u32,
        array: u32,
        reserve_more: Rc<RefCell<Vec<Vec<u32>>>>,
        reserve: Rc<RefCell<Vec<Vec<u32>>>>,
        allocator: u32,
    }
    fn extents_double(e: &mut Engine, cells: Option<[u32; 4]>, min_y: f32, max_y: f32) {
        e.register_double(GET_EXTENTS_FOR_QUERY_AABB, move |e, a| {
            e.mem.set_f32(a[1] + 4, min_y);
            e.mem.set_f32(a[1] + 0x14, max_y);
            match cells {
                None => e.mem.set_u8(a[0], 0),
                Some(cells) => {
                    e.mem.set_u8(a[0], 1);
                    for (i, cell) in cells.into_iter().enumerate() {
                        e.mem.set_u32(a[3 + i], cell);
                    }
                }
            }
            Ret::default()
        });
    }
    fn shape(e: &mut Engine, rejection_test: u8) -> (u32, u32, u32) {
        let hf_vtable = e.mem.alloc(0x40);
        for slot in [0x1c, 0x20, 0x24, 0x34] {
            e.mem.set_u32(hf_vtable + slot, 0x0900_0000 + slot);
        }
        let height_field = e.mem.alloc(0x60);
        e.mem.set_u32(height_field, hf_vtable);
        e.mem.set_u32(height_field + 0x10, 12);
        e.mem.set_u32(height_field + 0x14, 14);
        e.mem.set_f32(height_field + 0x24, 1.0);
        for (lane, value) in [2.0f32, 1.0, 2.0, 1.0].into_iter().enumerate() {
            e.mem.set_f32(height_field + 0x30 + 4 * lane as u32, value);
        }
        for (lane, value) in [1.0f32, 0.0, 1.0, 0.0].into_iter().enumerate() {
            e.mem.set_f32(height_field + 0x40 + 4 * lane as u32, value);
        }
        let collection_vtable = e.mem.alloc(0x40);
        e.mem
            .set_u32(collection_vtable + 0x18, COLLECTION_SIZE_SLOT);
        e.mem.set_u32(collection_vtable + 0x1c, AABB_SLOT + 0x100);
        let collection = e.mem.alloc(0x40);
        e.mem.set_u32(collection, collection_vtable);
        e.mem.set_u32(collection + 0x18, height_field);
        let shape = e.mem.alloc(0x30);
        e.mem.set_u32(shape + 0x18, collection);
        e.mem.set_u8(shape + 0x20, rejection_test);
        (shape, collection, height_field)
    }
    const AABB_SLOT: u32 = 0x0900_001c;
    const COLLECTION_SIZE_SLOT: u32 = 0x0900_0118;
    #[test]
    fn query_aabb() {
        Diff::new(entry!(
            0x00d2_6e50,
            numeric_ops::hkptrisampledheightfieldbvtreeshape::query_aabb(
                Ptr<HkpTriSampledHeightFieldBvTreeShape>,
                Ptr,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let rejection_test: u8 = 0;
            let size: u32 = 1;
            let capacity: u32 = 2;

            e.map(0x0100_0000, 0x0030_0000);

            let (shape, _, _) = shape(e, rejection_test);
            let router = e.mem.alloc(0x20);
            let allocator = 0x7777_0000;
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let array = e.mem.alloc(0x10);
            let data = e.mem.alloc(0x400);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, size);
            e.mem.set_u32(array + 8, capacity | 0x8000_0000);
            let reserve_more = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&reserve_more);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                sink.borrow_mut().push(a.to_vec());
                let old = e.mem.u32(a[1]);
                let capacity = e.mem.u32(a[1] + 8) & 0x3fff_ffff;
                let block = e.mem.alloc(0x400);
                let bytes = e.mem.bytes(old, 4 * capacity);
                e.mem.write(block, &bytes);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity * 2);
                Ret::default()
            });
            let reserve = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&reserve);
            e.register_double(ARRAY_RESERVE, move |_, a| {
                sink.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let rig = ArrayRig {
                shape,
                array,
                reserve_more,
                reserve,
                allocator,
            };
            let data = e.mem.u32(rig.array);
            e.mem.set_u32(data, 0xfeed);
            extents_double(e, Some([1, 2, 3, 4]), 0.0, 10.0);
            let aabb = e.mem.alloc(0x20);
            args![rig.shape, aabb, rig.array].to_vec()
        })
        .goes_by_address(&[0x00d2_6940, 0x00d2_6450, 0x00c8_5750, 0x00c9_0940])
        .run()
        .assert_same();
    }
}

mod hkpcollectioncollectionagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{numeric_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOX_UPPER: u32 = 0x011b_6d70;
    const HALF: u32 = 0x0101_6248;
    const ONES: u32 = 0x010e_c7f0;
    const ZEROS: u32 = 0x0126_7e30;
    type Boxes = Rc<RefCell<Vec<[Vec4; 2]>>>;
    const CONTAINER: u32 = 0x0950_0000;
    const SHAPE: u32 = 0x0960_0000;
    const SIGNALLING_NAN: u32 = 0x7fa0_0001;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Scene {
        log: Log,
        input: u32,
        shape: u32,
        container: u32,
    }
    fn agent_of(e: &mut Engine, s: &Scene) -> u32 {
        let agent = e.mem.alloc(0x20);
        e.mem.set_u32(agent + 0xc, s.input);
        agent
    }

    fn constants(e: &mut Engine) {
        e.mem.set_f32(HALF, 0.5);
        crate::store_vec(e, ONES, [1.0; 4]);
        crate::store_vec(e, BOX_UPPER, [f32::from_bits(0x4eff_fc00); 4]);
        crate::store_vec(e, ZEROS, [0.0; 4]);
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
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn writes_scaled_rounded_and_clamped_boxes() {
        Diff::new(entry!(
            0x00d3_4e10,
            numeric_ops::hkpcollectioncollectionagent3::writes_scaled_rounded_and_clamped_boxes(
                Ptr, Ptr, Ptr, Ptr, i32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let answers = vec![
                [[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]],
                [[-100.0, f32::NAN, 1e30, 0.0], [0.1, -5.0, 1e30, f32::NAN]],
                [[0.75, -0.625, -2.4375, 0.0], [-9.25, -19.375, 0.0, 0.0]],
            ];
            let tolerance_bits: u32 = SIGNALLING_NAN;
            let sweep: u32 = 0;
            let answers: Vec<[Vec4; 2]> = answers;

            e.map(0x0100_0000, 0x0030_0000);

            constants(e);
            let log = new_log();
            let input = e.mem.alloc(0x100);
            e.mem.set_u32(input + 8, tolerance_bits);
            crate::store_vec(e, input + 0x20, [0.5, 1.5, 2.5, 3.5]);
            crate::store_vec(e, input + 0x30, [10.0, 20.0, 30.0, 40.0]);
            crate::store_vec(e, input + 0x40, [2.0, 4.0, 8.0, 16.0]);
            let block = e.mem.alloc(0x20);
            e.mem.set_u32(block + 0x10, sweep);
            e.mem.set_u32(input + 0x60, block);
            let shape = logging_object(e, &log, SHAPE);
            let container = logging_object(e, &log, CONTAINER);
            log_double(e, &log, CONTAINER + 0x14, shape);
            let queue: Boxes = Rc::new(RefCell::new(answers));
            let notes = Rc::clone(&log);
            e.register_double(SHAPE + 0x1c, move |e, a| {
                notes.borrow_mut().push((SHAPE + 0x1c, a.to_vec()));
                let [min, max] = queue.borrow_mut().remove(0);
                crate::store_vec(e, a[3], min);
                crate::store_vec(e, a[3] + 0x10, max);
                Ret::default()
            });
            let s = Scene {
                log,
                input,
                shape,
                container,
            };
            let agent = agent_of(e, &s);
            let body = e.mem.alloc(0x20);
            e.mem.set_u32(body + 8, 0x7777);
            let keys = e.mem.alloc(0x10);
            for (n, key) in [7u32, 9, 11].into_iter().enumerate() {
                e.mem.set_u32(keys + 4 * n as u32, key);
            }
            let out = e.mem.alloc(0x60);
            e.mem.write(out, &[0xaa; 0x60]);
            args![agent, s.container, body, keys, 3, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpwheelconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::numeric_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ROTATE_INVERSE: u32 = 0x004b_4ab0;
    fn put(e: &mut Engine, vector: [f32; 4]) -> u32 {
        let address = e.mem.alloc(0x10);
        crate::store_vec(e, address, vector);
        address
    }
    fn rotate_double(e: &mut Engine, log: &Log) {
        let sink = Rc::clone(log);
        e.register_double(ROTATE_INVERSE, move |e, a| {
            let mut logged = a.to_vec();
            logged.extend(crate::load_bits(e, a[2]));
            sink.borrow_mut().push((ROTATE_INVERSE, logged));
            copy_vec(e, a[2], a[0]);
            Ret::default()
        });
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) fn copy_vec(e: &mut Engine, from: u32, to: u32) {
        for lane in 0..4 {
            let word = e.mem.u32(from + 4 * lane);
            e.mem.set_u32(to + 4 * lane, word);
        }
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    #[test]
    fn sets_up_the_world_space_data() {
        Diff::new(entry!(
            0x00d4_e5c0,
            numeric_ops::hkpwheelconstraintdata::sets_up_the_world_space_data(
                Ptr, u32, u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            let log = Rc::new(RefCell::new(Vec::new()));
            rotate_double(e, &log);
            let this = e.mem.alloc(0x180);
            let transform_a = e.mem.alloc(0x40);
            let transform_b = e.mem.alloc(0x40);
            crate::store_vec(e, transform_a + 0x30, [1.0, 2.0, 3.0, 0.0]);
            crate::store_vec(e, transform_b + 0x30, [2.0, 4.0, 6.0, 0.0]);
            let pivot = put(e, [10.0, 20.0, 30.0, 0.0]);
            let first = put(e, [0.0, 0.0, 2.0, 0.0]);
            let axle = put(e, [1.0, 2.0, -3.0, 0.0]);
            let second = put(e, [3.0, 0.0, 0.0, 0.0]);
            args![this, transform_a, transform_b, pivot, first, axle, second].to_vec()
        })
        .goes_by_address(&[0x004b_4ab0])
        .run()
        .assert_same();
    }
}

mod hkpvehicleviewer {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::numeric_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CIRCLE_ANGLE: u32 = 0x0107_8a5c;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NEGATIVE_HALVES: u32 = 0x010c_71e0;
    const PROCESS_ID: u32 = 0x0126_8fcc;
    const SET_AXIS_ANGLE: u32 = 0x00cb_2450;
    fn viewer_fixture(e: &mut Engine, log: &Log) -> (u32, u32, u32, u32) {
        e.set_global(PROCESS_ID, 7u32);
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        e.mem.set_f32(CIRCLE_ANGLE, 0.5);
        crate::store_vec(e, NEGATIVE_HALVES, [-0.5; 4]);
        let block = e.mem.alloc(0x80);
        let this = block + 0x20;
        let display = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(display, table);
        e.mem.set_u32(table + 0x24, SLOT_BASE + 0x24);
        e.mem.set_u32(this - 0x14, display);
        let sink = Rc::clone(log);
        e.register_double(SLOT_BASE + 0x24, move |e, a| {
            let mut logged = a.to_vec();
            for pointer in [a[1], a[2]] {
                logged.extend(crate::load_bits(e, pointer));
            }
            sink.borrow_mut().push((SLOT_BASE + 0x24, logged));
            Ret::default()
        });
        let vehicles = e.mem.alloc(8);
        let vehicle = e.mem.alloc(0x80);
        e.mem.set_u32(vehicles, vehicle);
        e.mem.set_u32(this + 4, vehicles);
        e.mem.set_u32(this + 8, 1);
        e.mem.set_u32(vehicle + 0x4c, 2);
        let infos = e.mem.alloc(0x400);
        e.mem.set_u32(vehicle + 0x48, infos);
        let data = e.mem.alloc(0xc0);
        e.mem.set_u32(vehicle + 0x1c, data);
        let parameters = e.mem.alloc(0x80);
        e.mem.set_u32(data + 0x8c, parameters);
        let axles = e.mem.alloc(8);
        e.mem.set_u8(axles, 2);
        e.mem.set_u32(data + 0x98, axles);
        e.mem.set_u32(data + 0x9c, 1);
        for wheel in 0..2u32 {
            let info = infos + 0xe0 * wheel;
            crate::store_vec(e, info, [1.0 + wheel as f32, 2.0, 3.0, 1.0]);
            crate::store_vec(e, info + 0x80, [0.0, -1.0, 0.0, 0.0]);
            e.mem.set_f32(info + 0xc4, 0.5);
            e.mem.set_f32(parameters + 0x28 * wheel, 2.0);
        }
        e.mem.set_u32(infos + 0xe0 + 0x24, 0x9000);
        let sink = Rc::clone(log);
        e.register_double(SET_AXIS_ANGLE, move |e, a| {
            sink.borrow_mut().push((SET_AXIS_ANGLE, a.to_vec()));
            let q = if a[2] == 0.5f32.to_bits() {
                [0.0, 0.0, 1.0, 0.0]
            } else {
                [0.0, 0.0, 0.0, 1.0]
            };
            crate::store_vec(e, a[0], q);
            Ret::default()
        });
        let top = e.mem.alloc(0x100);
        let (router, _) = memory(e, log, top);
        (this, infos, top, router)
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const SLOT_BASE: u32 = 0x0900_0000;
    fn memory(e: &mut Engine, log: &Log, top: u32) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, top);
        let allocator = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(allocator, table);
        e.mem.set_u32(table + 0x10, SLOT_BASE + 0x10);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        log_callees(e, log, &[SLOT_BASE + 0x10]);
        (router, allocator)
    }
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    #[test]
    fn hkp_vehicle_viewer_post_simulation_callback() {
        Diff::new(entry!(
            0x00d6_3680,
            numeric_ops::hkpvehicleviewer::hkp_vehicle_viewer_post_simulation_callback(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _infos, _top, _router) = viewer_fixture(e, &log);
            args![this, 0u32].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00cb_2450])
        .run()
        .assert_same();
    }
}

mod support_97_the_second_bisection_compares_the_rounded_middle_with_the_step_limit {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{numeric_ops, HAVOK};
    const HALF: u32 = 0x0101_1588;
    const LOWER_START: u32 = 0x0101_7b78;
    const OFFSET: u32 = 0x0103_5718;
    const ONE: u32 = 0x0101_2068;
    const SECOND_ADDEND: u32 = 0x011b_1bd0;
    const UPPER_START: u32 = 0x0105_0cb0;
    #[test]
    fn the_second_bisection_compares_the_rounded_middle_with_the_step_limit() {
        Diff::new(
            entry!(0x00d9_74f0, numeric_ops::support_97_the_second_bisection_compares_the_rounded_middle_with_the_step_limit::the_second_bisection_compares_the_rounded_middle_with_the_step_limit() -> f32),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let second_addend: f32 = 0.0;

                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(LOWER_START, 10.0f32);
                e.set_global(UPPER_START, 11.0f32);
                e.set_global(ONE, 1.0f32);
                e.set_global(HALF, 0.5f64);
                e.set_global(OFFSET, 11.0f64);
                for lane in 0..4 {
                    e.set_global(SECOND_ADDEND + 4 * lane, second_addend);
                }

                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_97_the_loop_walk_finds_what_the_recursive_walk_finds {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::numeric_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const AXIS_MASKS: u32 = 0x010c_92e0;
    const FLOAT_MAX: u32 = 0x00c9_8210;
    const FLOAT_MIN: u32 = 0x00c9_e0f0;
    const MARGIN: u32 = 0x0102_90b0;
    const SIXTEEN_BIT_RANGE: u32 = 0x0102_17d0;
    fn collector(e: &mut Engine, length: f32) -> (u32, Log) {
        e.put_vtable(0x0900_0000, &[0, ID_SLOT, FINISH_SLOT, LENGTH_SLOT]);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, 0x0900_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let hits = Rc::clone(&log);
        e.register_double(ID_SLOT, move |_, a| {
            hits.borrow_mut().push(vec![4, a[1], a[2]]);
            Ret::default()
        });
        let finishes = Rc::clone(&log);
        e.register_double(FINISH_SLOT, move |_, a| {
            finishes.borrow_mut().push(vec![8, a[1]]);
            Ret::default()
        });
        e.register_double(LENGTH_SLOT, move |_, _| Ret {
            st0: f64::from(length),
            ..Ret::default()
        });
        (object, log)
    }
    fn constants(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(0x0101_1d78u32, 0.0f32);
        e.set_global(0x0101_7718u32, 3.0f32);
        e.set_global(0x0101_6248u32, 0.5f32);
        e.set_global(0x0101_2068u32, 1.0f32);
        e.set_global(0x0107_18c0u32, f32::from_bits(0x3727_c5ac));
        e.set_global(SIXTEEN_BIT_RANGE, 65535.0f64);
        e.set_global(0x0103_2980u32, f64::from_bits(0x3f1a_36e2_e000_0000));
        e.set_global(0x010c_d644u32, f32::from_bits(0x5a0e_1bca));
        e.set_global(0x0104_e148u32, 0xff7f_ffeeu32);
        e.set_global(0x0104_da48u32, 0x7f7f_ffeeu32);
        e.set_global(0x010d_4080u32, f32::from_bits(0x3780_0080));
        for (lane, mask) in [1u32, 2, 4, 8].iter().enumerate() {
            e.set_global(AXIS_MASKS + 4 * lane as u32, *mask);
        }
        for lane in 0..4u32 {
            e.set_global(0x010c_7170 + 4 * lane, 1.0f32);
            e.set_global(0x011b_6de0 + 4 * lane, f32::from_bits(0x3780_0080));
            e.set_global(0x010c_71c0 + 4 * lane, 3.0f32);
            e.set_global(0x010c_71d0 + 4 * lane, 0.5f32);
            e.set_global(
                0x010c_4c10 + 4 * lane,
                if lane < 3 { 0xffff_ffffu32 } else { 0 },
            );
        }
    }
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (self.0 >> 33) as u32
        }

        fn below(&mut self, limit: u32) -> u32 {
            self.next() % limit
        }
    }
    fn random_tree(e: &mut Engine, rng: &mut Lcg) -> (u32, u32) {
        let axis = rng.below(3) as usize;
        let low = 20000 + rng.below(10000);
        let high = low + rng.below(20000);
        let base = e.mem.alloc(0x100);
        for i in 0..8u32 {
            let mut min = [rng.below(50000), rng.below(50000), rng.below(50000)];
            let mut max = [0, 1, 2].map(|k| (min[k] + 100 + rng.below(15000)).min(65535));

            if i < 4 {
                min[axis] = rng.below(low - 300);
                max[axis] = (min[axis] + 100 + rng.below(low - 200 - min[axis])).min(low - 100);
            } else {
                min[axis] = high + 200 + rng.below(65000 - high - 200);
                max[axis] = (min[axis] + 100 + rng.below(65535 - min[axis] - 100)).min(65535);
            }
            entry(
                e,
                base + 16 * i,
                min.map(|w| w as u16),
                max.map(|w| w as u16),
                i + 1,
            );
        }
        let nodes = e.mem.alloc(0x20);
        e.mem.set_u32(nodes, 0x8000_0008 | axis as u32);
        e.mem.set_u32(nodes + 4, low | (high << 16));
        for (i, first) in [0u32, 4].iter().enumerate() {
            e.mem.set_u32(nodes + 8 + 8 * i as u32, *first);
            e.mem.set_u32(nodes + 12 + 8 * i as u32, 4);
        }
        (nodes, base)
    }
    fn router(e: &mut Engine) -> (u32, u32) {
        let region = e.mem.alloc(0x4000);
        let router = e.mem.alloc(8);
        e.mem.set_u32(router, region);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        (router, region)
    }
    fn vector(e: &mut Engine, lanes: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        crate::store_vec(e, at, lanes);
        at
    }
    const FINISH_SLOT: u32 = 0x0900_0008;
    const ID_SLOT: u32 = 0x0900_0004;
    const LENGTH_SLOT: u32 = 0x0900_000c;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn entry(e: &mut Engine, address: u32, min: [u16; 3], max: [u16; 3], id: u32) {
        for lane in 0..3u32 {
            e.mem.set_u16(address + 2 * lane, min[lane as usize]);
            e.mem.set_u16(address + 8 + 2 * lane, max[lane as usize]);
        }
        e.mem.set_u16(address + 6, id as u16);
        e.mem.set_u16(address + 14, (id >> 16) as u16);
    }
    #[test]
    fn the_loop_walk_finds_what_the_recursive_walk_finds() {
        Diff::new(entry!(0x00d9_86c0, numeric_ops::support_97_the_loop_walk_finds_what_the_recursive_walk_finds::the_loop_walk_finds_what_the_recursive_walk_finds(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, u32)))
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let mut rng = Lcg(0x1234_5678_9abc_def0);

                constants(e);
                e.set_global(MARGIN, 0.25f64);
                e.register_double(FLOAT_MAX, |_, a| {
                    let (first, second) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
                    Ret {
                        st0: f64::from(if second < first { first } else { second }),
                        ..Ret::default()
                    }
                });
                e.register_double(FLOAT_MIN, |_, a| {
                    let (first, second) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
                    Ret {
                        st0: f64::from(if second <= first { second } else { first }),
                        ..Ret::default()
                    }
                });
                router(e);
                let (root, base) = random_tree(e, &mut rng);
                let from = [0, 1, 2].map(|_| rng.below(70000) as f32 - 3000.0);
                let to = [0, 1, 2].map(|_| rng.below(70000) as f32 - 3000.0);
                let delta = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
                let length =
                    (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
                let direction = [delta[0] / length, delta[1] / length, delta[2] / length, 0.0];
                let (object, _log) = collector(e, 1000.0);
                let scale = vector(e, [65535.0, 65535.0, 65535.0, 0.0]);
                let offset = vector(e, [0.0; 4]);
                let origin = vector(e, [from[0], from[1], from[2], 0.0]);
                let aim = vector(e, direction);
                args![0u32, root, base, scale, offset, origin, aim, 0.0f32, length, length, object]
                    .to_vec()
            })
            .goes_by_address(&[0x00c9_e0f0])
            .run()
            .assert_same();
    }
}

mod hkpgsk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{numeric_ops, HAVOK};
    const ABS_MASK: u32 = 0x0101_7d10;
    const BIG_FLOAT: u32 = 0x0104_da48;
    const FEATURE_TOLERANCE: u32 = 0x010d_51c4;
    const HALF: u32 = 0x0101_6248;
    const MASK_TABLE: u32 = 0x010c_b438;
    const MINUS_ONE: u32 = 0x0101_2054;
    const ONES: u32 = 0x010e_c7f0;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREE: u32 = 0x0101_7718;
    type Vec4 = [f32; 4];
    const ZERO: u32 = 0x0101_1d78;
    fn st(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }
    const BASE: Vec4 = [0.0, 0.0, 0.0, 0.0];
    fn feature_setup(e: &mut Engine) -> (u32, u32) {
        constants(e);
        e.mem.set_f32(FEATURE_TOLERANCE, 1e-6);
        let this = e.mem.alloc(0x200);
        e.mem.set_u32(this + 8, 4);
        e.mem.set_u32(this + 0xc, 4);
        let m = e.mem.alloc(0x40);
        identity_rows(e, m, BASE);
        (this, m)
    }
    fn shapes(e: &mut Engine, support_a: Vec4, support_b: Vec4) -> (u32, u32) {
        let mut make = |address: u32, vertex: Vec4| {
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0x38, address);
            let shape = e.mem.alloc(0x10);
            e.mem.set_u32(shape, table);
            e.register_double(address, move |e, a| {
                st(e, a[2], vertex);
                Ret::default()
            });
            shape
        };
        let a = make(0x00ee_0001, support_a);
        let b = make(0x00ee_0002, support_b);
        (a, b)
    }
    fn constants(e: &mut Engine) {
        e.mem.write(
            MASK_TABLE,
            &[0xff, 0, 1, 0xfa, 2, 0xf9, 0xf8, 0xff, 2, 0, 1, 2, 0],
        );
        for i in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
            e.mem.set_u32(ABS_MASK + 4 * i, 0x7fff_ffff);
            e.mem.set_f32(ONES + 4 * i, 1.0);
        }
        e.mem.set_f32(MINUS_ONE, -1.0);
        e.mem.set_f32(BIG_FLOAT, f32::from_bits(0x7f7f_ffee));
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
    }
    fn identity_rows(e: &mut Engine, at: u32, translation: Vec4) {
        st(e, at, [1.0, 0.0, 0.0, 0.0]);
        st(e, at + 0x10, [0.0, 1.0, 0.0, 0.0]);
        st(e, at + 0x20, [0.0, 0.0, 1.0, 0.0]);
        st(e, at + 0x30, translation);
    }
    #[test]
    fn hkp_gsk_get_closest_feature() {
        Diff::new(
            entry!(0x00da_ad40, numeric_ops::hkpgsk::hkp_gsk_get_closest_feature(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (this, m) = feature_setup(e);
                let (shape_a, shape_b) = shapes(e, BASE, BASE);
                let result = e.mem.alloc(0x10);
                e.mem.set_u32(this, 1);
                e.mem.set_u32(this + 4, 1);
                e.mem.set_u32(this + 0x10, 1);
                args![this, shape_a, shape_b, m, result].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkbinarytagfilereader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::numeric_ops;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;
    const ARCHIVE_CONSTRUCT: u32 = 0x00dd_9130;
    const ARCHIVE_DESTRUCT: u32 = 0x00dd_91f0;
    const ARRAY_ELEMENT: u32 = 0x00db_ab90;
    const ARRAY_GET_CLASS: u32 = 0x00db_ac20;
    const ARRAY_GET_TYPE: u32 = 0x00db_ac10;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ARRAY_SET_BYTES: u32 = 0x00db_ae10;
    const ARRAY_SET_FLOATS: u32 = 0x00db_ae80;
    const ARRAY_SET_SIZE: u32 = 0x00db_abe0;
    const ARRAY_SWIZZLE_MEMBER: u32 = 0x00db_aea0;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const DATA_CLASS_ALL_MEMBER_INFO: u32 = 0x00db_aed0;
    const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;
    const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;
    const DATA_CLASS_NUM_MEMBERS: u32 = 0x00db_a730;
    const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;
    const DATA_OBJECT_COPY: u32 = 0x00db_a780;
    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;
    const DATA_OBJECT_INDEX: u32 = 0x00db_a870;
    const EASY_ALLOC: u32 = 0x00c8_5690;
    const EASY_FREE: u32 = 0x00c8_56c0;
    const ELEMENT_AS_ARRAY: u32 = 0x00db_acd0;
    const ELEMENT_SET_INT: u32 = 0x00db_ada0;
    const ELEMENT_SET_OBJECT: u32 = 0x00db_ad00;
    const ELEMENT_SET_STRING: u32 = 0x00db_adc0;
    const ELEMENT_SET_VECTOR: u32 = 0x00db_ad60;
    const ERROR_BUILDER_APPEND: u32 = 0x00cc_01c0;
    const ERROR_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;
    const ERROR_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;
    const ERROR_SINK: u32 = 0x0126_8360;
    const HANDLE_RELEASE: u32 = 0x00db_ab70;
    const HANDLE_SET: u32 = 0x00db_ab50;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NOT_OWNED: u32 = 0x8000_0000;
    const READ_ARRAY: u32 = 0x00dd_8fe0;
    const READ_RAW: u32 = 0x00dd_90d0;
    const VALUE_GET_TYPE: u32 = 0x00db_a920;
    const VALUE_SET_BYTE: u32 = 0x00db_aa30;
    const VALUE_SET_FLOAT: u32 = 0x00db_aab0;
    const VALUE_SET_INT_64: u32 = 0x00db_aa90;
    const VALUE_SET_OBJECT: u32 = 0x00db_aa50;
    const VALUE_SET_STRING: u32 = 0x00db_ab30;
    const VALUE_SET_VECTOR: u32 = 0x00db_ab10;
    fn externals(e: &mut Engine) -> Router {
        let heap = object_with_slots(e, &[(0x10, HEAP_FREE)]);
        let temporary = object_with_slots(e, &[(0xc, TEMP_ALLOC), (0x10, TEMP_FREE)]);
        let pool = e.mem.alloc(0x4000);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, pool);
        e.mem.set_u32(block + 0xc, temporary);
        e.mem.set_u32(block + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: block,
            ..Ret::default()
        });
        e.register_double(TEMP_ALLOC, |e, a| {
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size.max(4)),
                ..Ret::default()
            }
        });
        e.register_double(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
            let block = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for i in 0..e.mem.u32(array + 4) * element {
                let byte = e.mem.u8(old + i);
                e.mem.set_u8(block + i, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
        }
        e.register_double(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) + 4;
            grow(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for address in [ARRAY_ELEMENT, DATA_OBJECT_INDEX, ARRAY_SWIZZLE_MEMBER] {
            e.register_double(address, |_, a| Ret {
                eax: a[1],
                ..Ret::default()
            });
        }
        let go_on = e.mem.alloc(4);
        e.mem.set_u32(go_on, 1);
        answer(e, CHECK_STATUS, go_on);
        answer(e, BUILD_CLASS, 0x0c1a_5500);
        answer(e, CREATE_OBJECT, 0x0b0b_0001);
        answer(e, MAKE_ARRAY, 0x0a0a_0001);
        let sink = object_with_slots(e, &[(0xc, SINK)]);
        e.mem.set_u32(ERROR_SINK, sink);
        nothing(
            e,
            &[
                TEMP_FREE,
                HEAP_FREE,
                ADD_MEMBER,
                SINK,
                EASY_FREE,
                ARCHIVE_CONSTRUCT,
                ARCHIVE_DESTRUCT,
                DATA_CLASS_CONSTRUCT,
                DATA_CLASS_DESTRUCT,
                DATA_CLASS_NUM_MEMBERS,
                DATA_CLASS_ALL_MEMBER_INFO,
                DATA_OBJECT_CONSTRUCT,
                DATA_OBJECT_COPY,
                DATA_OBJECT_DESTRUCT,
                VALUE_GET_TYPE,
                VALUE_SET_BYTE,
                VALUE_SET_INT_64,
                VALUE_SET_FLOAT,
                VALUE_SET_VECTOR,
                VALUE_SET_OBJECT,
                VALUE_SET_STRING,
                HANDLE_SET,
                HANDLE_RELEASE,
                ARRAY_GET_TYPE,
                ARRAY_SET_SIZE,
                ARRAY_GET_CLASS,
                ARRAY_SET_BYTES,
                ARRAY_SET_FLOATS,
                ELEMENT_SET_INT,
                ELEMENT_SET_VECTOR,
                ELEMENT_SET_OBJECT,
                ELEMENT_SET_STRING,
                ELEMENT_AS_ARRAY,
                ERROR_BUILDER_CONSTRUCT,
                ERROR_BUILDER_APPEND,
                ERROR_BUILDER_DESTRUCT,
            ],
        );
        Router {
            block,
            pool,
            heap,
            temporary,
        }
    }
    fn feed(e: &mut Engine, stream: [u8; 8]) -> Input {
        let input: Input = Rc::new(RefCell::new(stream.into_iter().collect()));
        let reads = Rc::clone(&input);
        e.register_double(READ_ARRAY, move |e, a| {
            for i in 0..a[2].wrapping_mul(a[3]) {
                let byte = reads.borrow_mut().pop_front().expect("the input is empty");
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        let raw = Rc::clone(&input);
        e.register_double(READ_RAW, move |e, a| {
            for i in 0..a[2] {
                let byte = raw.borrow_mut().pop_front().expect("the input is empty");
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        input
    }
    fn reader(e: &mut Engine) -> (u32, u32) {
        let builder = object_with_slots(
            e,
            &[
                (0xc, BUILD_CLASS),
                (0x10, CREATE_OBJECT),
                (0x14, MAKE_ARRAY),
                (0x18, CHECK_STATUS),
                (0x24, ADD_MEMBER),
            ],
        );
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x10, builder);
        for array in [0x18u32, 0x24, 0x30] {
            set_array(e, this + array, 0, 0, NOT_OWNED);
        }
        (this, builder)
    }
    const ADD_MEMBER: u32 = 0x0900_0224;
    const BUILD_CLASS: u32 = 0x0900_020c;
    const CHECK_STATUS: u32 = 0x0900_0218;
    const CREATE_OBJECT: u32 = 0x0900_0210;
    const HEAP_FREE: u32 = 0x0900_0110;
    type Input = Rc<RefCell<VecDeque<u8>>>;
    const MAKE_ARRAY: u32 = 0x0900_0214;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Router {
        block: u32,
        pool: u32,
        heap: u32,
        temporary: u32,
    }
    const SINK: u32 = 0x0900_030c;
    const TEMP_ALLOC: u32 = 0x0900_000c;
    const TEMP_FREE: u32 = 0x0900_0010;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn nothing(e: &mut Engine, addresses: &[u32]) {
        for address in addresses {
            e.register_double(*address, |_, _| Ret::default());
        }
    }
    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    fn set_array(e: &mut Engine, array: u32, data: u32, size: u32, capacity: u32) {
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
    }
    #[test]
    fn read_object_tree() {
        Diff::new(
            entry!(0x00dc_6e50, numeric_ops::hkbinarytagfilereader::read_object_tree(u32, u32) -> u32),
        )
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                externals(e);
                let (this, _) = reader(e);

                let _input = feed(e, 0xd011_face_0000_0000u64.to_le_bytes());
                let out = e.mem.alloc(8);
                args![this, out].to_vec()
            })
            .goes_by_address(&[
                0x00dd_8fe0,
                0x00cb_1600,
                0x00cc_01c0,
                0x00cc_00e0,
                0x00db_a760,
            ])
            .run()
            .assert_same();
    }
}

mod support_99_run {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{numeric_ops, HAVOK};
    const FAR_LIMIT: u32 = 0x0101_8a90;
    const LARGEST_FLOAT: u32 = 0x0104_da48;
    const NEAR_LIMIT: u32 = 0x0101_3ea4;
    const SMALLEST_FLOAT: u32 = 0x0104_e148;
    fn triangle(e: &mut Engine, x: [f32; 3], y: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x60);
        for k in 0..3 {
            crate::store_vec(e, at + 0x20 + 0x10 * k as u32, [x[k], y[k], 0.0, 0.0]);
        }
        at
    }
    fn vector(e: &mut Engine, lanes: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        crate::store_vec(e, at, lanes);
        at
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn run() {
        Diff::new(
            entry!(0x00dd_d2c0, numeric_ops::support_99_run::run(u32, u32, u32, u32, u32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for page in [0x0104_e000, 0x0104_d000, 0x0101_3000, 0x0101_8000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
            e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
            e.mem.set_f32(NEAR_LIMIT, 0.01);
            e.mem.set_f64(FAR_LIMIT, 0.2);

            let origin = vector(e, [0.0; 4]);
            let first = vector(e, [1.0, 0.0, 0.0, 0.0]);
            let second = vector(e, [0.0, 1.0, 0.0, 0.0]);
            let tri = triangle(e, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
            let d = vector(e, [0.0, 0.0, 1.0, 0.0]);
            args![origin, first, second, tri, d].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkaanimation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::numeric_ops;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const NO_WRAP: u32 = 0x0104_e140;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_ASSIGN: u32 = 0x00cb_0c30;
    const STRING_COPY_CONSTRUCT: u32 = 0x00cb_0bd0;
    const STRING_DESTRUCT: u32 = 0x00cb_0c00;
    const TRACK_COPY_CONSTRUCT: u32 = 0x00e4_e420;
    const TRACK_DESTRUCT: u32 = 0x00df_b5a0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Setup {
        log: Log,
        alloc: u32,
    }
    fn animation(e: &mut Engine, duration: f32, tracks: &[&[f32]]) -> u32 {
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x10 * tracks.len() as u32 + 0x10);
        for (index, times) in tracks.iter().enumerate() {
            fill_track(e, array + 0x10 * index as u32, times);
        }
        e.mem.set_f32(this + 0xc, duration);
        e.mem.set_u32(this + 0x1c, array);
        e.mem.set_u32(this + 0x20, tracks.len() as u32);
        this
    }
    fn p(address: u32) -> Ptr {
        Ptr::new(address)
    }
    fn fill_track(e: &mut Engine, track: u32, times: &[f32]) {
        let data = e.mem.alloc(8 * times.len() as u32 + 8);
        for (index, time) in times.iter().enumerate() {
            e.mem.set_f32(data + 8 * index as u32, *time);
            e.mem
                .set_u32(data + 8 * index as u32 + 4, 0x7000 + index as u32);
        }
        e.mem.set_u32(track + 4, data);
        e.mem.set_u32(track + 8, times.len() as u32);
        e.mem.set_u32(track + 0xc, times.len() as u32);
    }
    #[test]
    fn hka_animation_get_num_annotations() {
        Diff::new(
            entry!(0x00e2_f280, numeric_ops::hkaanimation::hka_animation_get_num_annotations(Ptr, f32, f32) -> i32),
        )
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f64(NO_WRAP, -3.0e38);
                let log: Log = Rc::default();
                let alloc = e.mem.alloc(0x10);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, alloc);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    TRACK_DESTRUCT,
                    TRACK_COPY_CONSTRUCT,
                    STRING_ASSIGN,
                    STRING_DESTRUCT,
                    STRING_COPY_CONSTRUCT,
                ] {
                    let log = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let reserve_log = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));

                    let (array, capacity, element) = (a[1], a[2], a[3]);
                    let data = e.mem.alloc(capacity * element);
                    let old = e.mem.u32(array);
                    let size = e.mem.u32(array + 4);
                    if old != 0 {
                        for at in 0..size * element {
                            let byte = e.mem.u8(old + at);
                            e.mem.set_u8(data + at, byte);
                        }
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, capacity);
                    Ret::default()
                });
                let _s = Setup { log, alloc };

                let this = animation(
                    e,
                    10.0,
                    &[&[0.5, 1.0, 2.5, 3.0, 5.0, f32::NAN], &[2.0, 9.0]],
                );
                args![p(this), 1.0f32, 2.0f32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_animation_get_annotations() {
        Diff::new(
            entry!(0x00e2_f3e0, numeric_ops::hkaanimation::hka_animation_get_annotations(Ptr, f32, f32, Ptr, u32) -> u32),
        )
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f64(NO_WRAP, -3.0e38);
                let log: Log = Rc::default();
                let alloc = e.mem.alloc(0x10);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, alloc);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    TRACK_DESTRUCT,
                    TRACK_COPY_CONSTRUCT,
                    STRING_ASSIGN,
                    STRING_DESTRUCT,
                    STRING_COPY_CONSTRUCT,
                ] {
                    let log = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let reserve_log = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));

                    let (array, capacity, element) = (a[1], a[2], a[3]);
                    let data = e.mem.alloc(capacity * element);
                    let old = e.mem.u32(array);
                    let size = e.mem.u32(array + 4);
                    if old != 0 {
                        for at in 0..size * element {
                            let byte = e.mem.u8(old + at);
                            e.mem.set_u8(data + at, byte);
                        }
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, capacity);
                    Ret::default()
                });
                let _s = Setup { log, alloc };
                let this = animation(e, 10.0, &[&[0.5, 1.5], &[2.0, 4.0], &[2.5]]);
                let out = e.mem.alloc(12 * 8);
                args![p(this), 1.0f32, 2.0f32, p(out), 8].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkawaveletcompressedanimation {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{numeric_ops, HAVOK};
    const CACHE_KEY_SLOT: u32 = 0x0900_0040;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn cache_doubles(e: &mut Engine, answers: &[(u32, u32)]) -> (u32, u32) {
        let (animation, _cache, holder) = cache_setup(e);
        for (slot, value) in answers {
            answer(e, 0x0900_0500 + slot, *value);
        }
        (animation, holder)
    }
    fn install_big_stream(e: &mut Engine) -> u32 {
        let records = e.mem.alloc(0xc0);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        stream
    }
    fn cache_setup(e: &mut Engine) -> (u32, u32, u32) {
        let animation = fake_object(e, &[(0x20, FRAME_COUNT_SLOT), (0x40, CACHE_KEY_SLOT)]);
        e.mem.set_u32(animation + 0x2c, 4);
        let slots: Vec<(u32, u32)> = (0x0c..=0x30)
            .step_by(4)
            .map(|slot| (slot, 0x0900_0500 + slot))
            .collect();
        let cache = fake_object(e, &slots);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, cache);
        for (_, target) in slots {
            answer(e, target, 0);
        }
        (animation, cache, holder)
    }
    const FRAME_COUNT_SLOT: u32 = 0x0900_0020;
    fn fake_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x80);
        e.mem.set_u32(object, vtable);
        object
    }
    #[test]
    fn retrieve_from_cache() {
        Diff::new(
            entry!(0x00e3_07b0, numeric_ops::hkawaveletcompressedanimation::retrieve_from_cache(u32, u32, u32, u32) -> u32),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let _stream = install_big_stream(e);
                let flag = e.mem.alloc(4);
                e.mem.set_u8(flag, 1);
                let (animation, holder) = cache_doubles(e, &[(0x28, flag)]);
                answer(e, CACHE_KEY_SLOT, 9);
                args![holder, animation, 5u32, 3u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpvehicleinstance {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{numeric_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const SLOT_BASE: u32 = 0x0900_0000;
    fn install_vtable(e: &mut Engine, log: &Log, at: u32, slots: &[u32]) {
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(at, vtable);
        for &slot in slots {
            e.mem.set_u32(vtable + slot, SLOT_BASE + slot);
            slot_double(e, log, slot, 0);
        }
    }
    fn vector_double(e: &mut Engine, log: &Log, address: u32, index: usize) {
        let sink = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let mut logged = a[..index].to_vec();
            logged.extend(crate::load_bits(e, a[index]));
            logged.extend_from_slice(&a[index + 1..]);
            sink.borrow_mut().push((address, logged));
            Ret::default()
        });
    }
    fn vehicle(e: &mut Engine, wheels: u8) -> (u32, u32) {
        let this = e.mem.alloc(0x100);
        let data = e.mem.alloc(0x1a0);
        let body = e.mem.alloc(0x200);
        e.mem.set_u32(this + 0x18, body);
        e.mem.set_u32(this + 0x1c, data);
        e.mem.set_u8(data + 0x20, wheels);
        (this, data)
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn slot_double(e: &mut Engine, log: &Log, slot: u32, eax: u32) {
        let sink = Rc::clone(log);
        let address = SLOT_BASE + slot;
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    const ABS_MASK: u32 = 0x0101_7d10;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const BODY_SET_INERTIA: u32 = 0x00ca_8920;
    const BODY_SET_MASS: u32 = 0x00ca_88c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MOTION_GET_MASS: u32 = 0x00c8_6430;
    fn array_reserve(e: &mut Engine, log: &Log) {
        let sink = Rc::clone(log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            let buffer = e.mem.alloc(a[2].max(1) * a[3]);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    fn memory(e: &mut Engine, log: &Log) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        e.put_vtable(
            0x0920_0000,
            &[0, ALLOCATOR_TAKE, 0, ALLOCATOR_EXACT, ALLOCATOR_FREE],
        );
        e.mem.set_u32(allocator, 0x0920_0000);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_TAKE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_EXACT, |e, a| {
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        log_callees(e, log, &[ALLOCATOR_FREE]);
        (router, allocator)
    }
    fn object_with_slots(e: &mut Engine, log: &Log, slots: &[u32]) -> u32 {
        let object = e.mem.alloc(0x40);
        install_vtable(e, log, object, slots);
        object
    }
    const ALLOCATOR_EXACT: u32 = 0x0910_000c;
    const ALLOCATOR_FREE: u32 = 0x0910_0010;
    const ALLOCATOR_TAKE: u32 = 0x0910_0004;
    #[test]
    fn clamps_the_velocities_to_the_limit() {
        Diff::new(entry!(
            0x00e3_8140,
            numeric_ops::hkpvehicleinstance::clamps_the_velocities_to_the_limit(Ptr, f32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, data) = vehicle(e, 0);
            e.mem.set_i32(data + 0x9c, 1);
            e.mem.set_f64(0x0102_0758, 10.0);
            crate::store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            let ground = e.mem.alloc(0x200);
            install_vtable(e, &log, ground + 0xe0, &[0x44, 0x40]);
            vector_double(e, &log, SLOT_BASE + 0x44, 1);
            vector_double(e, &log, SLOT_BASE + 0x40, 1);
            let bodies = e.mem.alloc(8);
            e.mem.set_u32(bodies, ground);
            let accumulator = e.mem.alloc(0x80);
            crate::store_vec(e, accumulator + 0x50, [1.0, 0.0, 0.0, 0.0]);
            crate::store_vec(e, accumulator + 0x60, [0.0, 1.0, 0.0, 0.0]);
            crate::store_vec(e, accumulator + 0x70, [0.0, 0.0, 1.0, 0.0]);
            crate::store_vec(e, accumulator + 0x20, [1.0, 2.0, 3.0, 0.0]);
            crate::store_vec(e, accumulator + 0x10, [100.0, -100.0, 1.0, 0.0]);
            let records = e.mem.alloc(0x60);
            e.mem.set_u32(records + 0x30, accumulator);
            args![this, 0.5f32, records, bodies].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_init() {
        Diff::new(entry!(
            0x00e3_87e0,
            numeric_ops::hkpvehicleinstance::hkp_vehicle_instance_init(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, data) = vehicle(e, 2);
            let _body = e.mem.u32(this + 0x18);
            let (_, _allocator) = memory(e, &log);
            array_reserve(e, &log);
            install_vtable(e, &log, data, &[0xc]);
            let wheel_collide = object_with_slots(e, &log, &[0xc]);
            e.mem.set_u32(this + 0x3c, wheel_collide);
            e.mem.set_u32(this + 0x34, 0x4000);
            crate::store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            crate::store_vec(e, data + 0x30, [-1.0, 2.0, -3.0, 0.0]);
            for offset in [0x74, 0x78, 0x7c] {
                e.mem.set_f32(data + offset, 1.0);
            }
            e.register_double(MOTION_GET_MASS, |_, _| Ret {
                st0: 2.0,
                ..Ret::default()
            });
            log_callees(e, &log, &[BODY_SET_MASS]);
            let sink = Rc::clone(&log);
            e.register_double(BODY_SET_INERTIA, move |e, a| {
                let mut logged = a.to_vec();
                logged.extend((0..12).map(|k| e.mem.u32(a[1] + 4 * k)));
                sink.borrow_mut().push((BODY_SET_INERTIA, logged));
                Ret::default()
            });
            for offset in [0xac, 0xb4, 0xb8, 0xbc, 0xd0] {
                e.mem.set_f32(this + offset, 5.0);
            }
            e.mem.write(this + 0xcc, &[9, 9, 9]);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00c8_6430, 0x00c8_5750, 0x00c9_08c0, 0x00e3_70b0])
        .run()
        .assert_same();
    }
}

mod hkpvehicledefaultengine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::numeric_ops::layouts::HkpVehicleDefaultEngine;
    use engine_typed::havok::{numeric_ops, HAVOK};

    #[test]
    fn calc_engine_info() {
        Diff::new(entry!(
            0x00e4_40a0,
            numeric_ops::hkpvehicledefaultengine::calc_engine_info(
                Ptr<HkpVehicleDefaultEngine>,
                u32,
                u32,
                Ptr,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = e.mem.alloc(0x30);
            for (offset, value) in [
                (0x08, 8.0f32),
                (0x0c, 16.0),
                (0x10, 32.0),
                (0x14, 2.0),
                (0x18, 3.0),
                (0x1c, 0.5),
                (0x20, 2.5),
                (0x24, 0.5),
                (0x28, 1.5),
                (0x2c, 0.5),
            ] {
                e.mem.set_f32(this + offset, value);
            }
            let throttle_at = e.mem.alloc(4);
            e.mem.set_f32(throttle_at, 0.75);
            let rpm_at = e.mem.alloc(4);
            e.mem.set_f32(rpm_at, 2400.0);
            let output = e.mem.alloc(8);
            args![this, 1u32, 2u32, throttle_at, rpm_at, output].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_115_axes_are_quantised_relative_to_the_origin_and_the_radius_is_scaled {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::numeric_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const QUERY_SPHERE_ON_TREE: u32 = 0x00e6_4870;
    fn point(e: &mut Engine, v: [f32; 4]) -> u32 {
        let at = e.mem.alloc(16);
        for (index, value) in v.iter().enumerate() {
            e.mem.set_f32(at + 4 * index as u32, *value);
        }
        at
    }
    fn query_double(e: &mut Engine) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(QUERY_SPHERE_ON_TREE, move |e, a| {
            let block = (0..10).map(|index| e.mem.i32(a[1] + 4 * index)).collect();
            log.borrow_mut().push((a.to_vec(), block));
            Ret::default()
        });
        seen
    }
    fn source(e: &mut Engine, origin: [f32; 3], scale: f32) -> u32 {
        let source = e.mem.alloc(0x30);
        for (index, value) in origin.iter().enumerate() {
            e.mem.set_f32(source + 0x10 + 4 * index as u32, *value);
        }
        e.mem.set_f32(source + 0x1c, scale);
        e.mem.set_u32(source + 0x20, 0x7777);
        source
    }
    type Seen = crate::Observations<(Vec<u32>, Vec<i32>)>;
    #[test]
    fn axes_are_quantised_relative_to_the_origin_and_the_radius_is_scaled() {
        Diff::new(entry!(0x00e6_4f00, numeric_ops::support_115_axes_are_quantised_relative_to_the_origin_and_the_radius_is_scaled::axes_are_quantised_relative_to_the_origin_and_the_radius_is_scaled(Ptr, u32, u32, u32)))
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let _seen = query_double(e);
                let source = source(e, [1.0, 2.0, 3.0], 4.0);

                let at = point(e, [2.5, 2.125, -1.0, 1.5]);
                let this = e.mem.alloc(0x40);
                args![this, source, at, 0x1234u32].to_vec()
            })
            .goes_by_address(&[0x00e6_4870])
            .run()
            .assert_same();
    }
}
fn store_bits(e: &mut engine_core::prelude::Engine, at: u32, v: [u32; 4]) {
    for (i, value) in v.into_iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, value);
    }
}
fn store_vec(e: &mut engine_core::prelude::Engine, at: u32, v: [f32; 4]) {
    store_bits(e, at, v.map(f32::to_bits));
}
fn load_bits(e: &engine_core::prelude::Engine, at: u32) -> [u32; 4] {
    std::array::from_fn(|i| e.mem.u32(at + 4 * i as u32))
}
