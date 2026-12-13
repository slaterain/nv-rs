//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod hkpmotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::traversal_ops;
    const SET_CENTRE_OF_ROTATION_LOCAL: u32 = 0x00cf_14a0;
    const WARP_TO: u32 = 0x00cf_1f80;
    const WARP_TO_POSITION: u32 = 0x00cf_20d0;
    const WARP_TO_ROTATION: u32 = 0x00cf_2160;
    const WARP_TO_TRANSFORM: u32 = 0x00cf_2020;
    fn record_calls(e: &mut Engine, addresses: &[u32]) {
        for &address in addresses {
            e.register_double(address, |_, _| Ret::default());
        }
        e.call_log = Some(vec![]);
    }
    const APPROX_TRANSFORM_AT: u32 = 0x00cf_22d0;
    #[test]
    fn hkp_motion_set_center_of_mass_in_local() {
        Diff::new(entry!(
            0x00c8_6380,
            traversal_ops::hkpmotion::hkp_motion_set_center_of_mass_in_local(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            record_calls(
                e,
                &[
                    SET_CENTRE_OF_ROTATION_LOCAL,
                    WARP_TO_POSITION,
                    WARP_TO_ROTATION,
                    WARP_TO,
                    WARP_TO_TRANSFORM,
                ],
            );
            let motion = e.mem.alloc(0x130);
            args![motion, 0x11u32].to_vec()
        })
        .goes_by_address(&[0x00cf_14a0])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_motion_set_position() {
        Diff::new(entry!(
            0x00c8_63a0,
            traversal_ops::hkpmotion::hkp_motion_set_position(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            record_calls(
                e,
                &[
                    SET_CENTRE_OF_ROTATION_LOCAL,
                    WARP_TO_POSITION,
                    WARP_TO_ROTATION,
                    WARP_TO,
                    WARP_TO_TRANSFORM,
                ],
            );
            let motion = e.mem.alloc(0x130);
            e.call(0x00c8_6380, &args![motion, 0x11u32]);
            args![motion, 0x22u32].to_vec()
        })
        .goes_by_address(&[0x00cf_20d0])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_motion_set_rotation() {
        Diff::new(entry!(
            0x00c8_63c0,
            traversal_ops::hkpmotion::hkp_motion_set_rotation(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            record_calls(
                e,
                &[
                    SET_CENTRE_OF_ROTATION_LOCAL,
                    WARP_TO_POSITION,
                    WARP_TO_ROTATION,
                    WARP_TO,
                    WARP_TO_TRANSFORM,
                ],
            );
            let motion = e.mem.alloc(0x130);
            e.call(0x00c8_6380, &args![motion, 0x11u32]);
            e.call(0x00c8_63a0, &args![motion, 0x22u32]);
            args![motion, 0x33u32].to_vec()
        })
        .goes_by_address(&[0x00cf_2160])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_motion_set_transform() {
        Diff::new(entry!(
            0x00c8_6400,
            traversal_ops::hkpmotion::hkp_motion_set_transform(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            record_calls(
                e,
                &[
                    SET_CENTRE_OF_ROTATION_LOCAL,
                    WARP_TO_POSITION,
                    WARP_TO_ROTATION,
                    WARP_TO,
                    WARP_TO_TRANSFORM,
                ],
            );
            let motion = e.mem.alloc(0x130);
            e.call(0x00c8_6380, &args![motion, 0x11u32]);
            e.call(0x00c8_63a0, &args![motion, 0x22u32]);
            e.call(0x00c8_63c0, &args![motion, 0x33u32]);
            e.call(0x00c8_63e0, &args![motion, 0x44u32, 0x55u32]);
            args![motion, 0x66u32].to_vec()
        })
        .goes_by_address(&[0x00cf_2020])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_motion_approx_transform_at() {
        Diff::new(entry!(
            0x00c8_6490,
            traversal_ops::hkpmotion::hkp_motion_approx_transform_at(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            record_calls(e, &[APPROX_TRANSFORM_AT]);
            let motion = e.mem.alloc(0x130);
            args![motion, 1.5f32.to_bits(), 0x77u32].to_vec()
        })
        .goes_by_address(&[0x00cf_22d0])
        .run()
        .assert_same();
    }
}

mod support_90_without_the_lock_the_objects_are_released_directly {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::traversal_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const LOCK_STRUCTURE: u32 = 0x0126_81d4;
    const LOCK_TLS_INDEX: u32 = 0x0126_81d8;
    const REMOVE_REFERENCE_UNCHECKED: u32 = 0x00c9_03b0;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TLS_SET_VALUE: u32 = 0x00fd_f04c;
    type Log = crate::Observations<(&'static str, u32, u32)>;
    #[test]
    fn without_the_lock_the_objects_are_released_directly() {
        Diff::new(entry!(0x00c9_0740, traversal_ops::support_90_without_the_lock_the_objects_are_released_directly::without_the_lock_the_objects_are_released_directly(Ptr, i32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let lock_on: bool = false;
                let tls: u32 = 0;

                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let lock = e.mem.alloc(0x40);
                e.map(LOCK_STRUCTURE, 8);
                e.set_global(LOCK_STRUCTURE, lock);
                e.set_global(LOCK_TLS_INDEX, 5u32);
                e.mem.set_u32(lock + 8, u32::from(lock_on));
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let slot = Rc::new(RefCell::new(tls));
                let reads = Rc::clone(&slot);
                e.register_double(TLS_GET_VALUE, move |_, a| {
                    assert_eq!(a[0], 5);
                    Ret {
                        eax: *reads.borrow(),
                        ..Ret::default()
                    }
                });
                let writes = Rc::clone(&slot);
                let sink = Rc::clone(&log);
                e.register_double(TLS_SET_VALUE, move |_, a| {
                    sink.borrow_mut().push(("set", a[0], a[1]));
                    *writes.borrow_mut() = a[1];
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
                    sink.borrow_mut().push(("enter", a[0], 0));
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
                    sink.borrow_mut().push(("leave", a[0], 0));
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(REMOVE_REFERENCE_UNCHECKED, move |_, a| {
                    sink.borrow_mut().push(("release", a[0], 0));
                    Ret::default()
                });
                let objects = e.mem.alloc(0x20);
                for i in 0..3 {
                    e.mem.set_u32(objects + 8 * i, 0x100 + i);
                }
                let (_log, _, objects) = (log, lock, objects);
                args![objects, 3u32, 8u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmultispheretriangleagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::traversal_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_TRIANGLE_CACHE: u32 = 0x00cd_7160;
    const CLOSEST_POINT_TRIANGLE: u32 = 0x00cd_7850;
    const IDS: u32 = 0x1c;
    const IDS_COUNT: u32 = 8;
    const MANAGER: u32 = 0x08;
    const NO_ID: u16 = 0xffff;
    const RESULT_DISTANCE: u32 = 0x10;
    const SPHERES: u32 = 0x20;
    const SPHERE_COUNT: u32 = 0x10;
    const TRIANGLE_RADIUS: u32 = 0x10;
    const TRIANGLE_VERTICES: u32 = 0x20;
    const AGENT_VTABLE: u32 = 0x0030_0100;
    const COLLECTOR: u32 = 0x0030_0400;
    const COLLECTOR_VTABLE: u32 = 0x0030_0500;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Closest {
        sphere: Vec4,
        vertices: [Vec4; 3],
        cache: u32,
        feature: u32,
    }
    const FAKE_ADD_POINT: u32 = 0x7000_0200;
    const FAKE_COLLECT: u32 = 0x7000_0300;
    const FAKE_DESTRUCTOR: u32 = 0x7000_0100;
    const FAKE_REMOVE_POINT: u32 = 0x7000_0204;
    const MANAGER_OBJECT: u32 = 0x0030_0200;
    const MANAGER_VTABLE: u32 = 0x0030_0300;
    type Shared<T> = Rc<RefCell<Vec<T>>>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct World {
        agent: u32,
        multi: u32,
        triangle: u32,
        body_a: u32,
        body_b: u32,
        input: u32,
        output: u32,
        closest: Shared<Closest>,
    }
    fn collector_log(e: &mut Engine, addr: u32) -> Shared<Hit> {
        let seen: Shared<Hit> = Rc::default();
        let log = Rc::clone(&seen);
        e.register_double(addr, move |e, a| {
            let record = if a.len() == 2 {
                [load_vec(e, a[1]), load_vec(e, a[1] + 16)]
            } else {
                [[0.0; 4]; 2]
            };
            log.borrow_mut().push((a.to_vec(), record));
            Ret::default()
        });
        seen
    }
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.map(0x0126_835cu32 & !0xfff, 0x1000);
        e.set_global(0x0126_835cu32, 3u32);
        e.register_double(0x00fd_f044, move |_, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }
    type Hit = (Vec<u32>, [Vec4; 2]);
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn flipped_vtables(e: &mut Engine) -> Shared<FlippedHit> {
        e.put_vtable(FLIPPED_PENETRATIONS_VTABLE, &[0, FAKE_FLIPPED_COLLECT]);
        e.put_vtable(FLIPPED_CLOSEST_VTABLE, &[0, FAKE_FLIPPED_COLLECT]);
        e.map(0x0104_da48u32 & !0xfff, 0x1000);
        e.mem.set_f32(0x0104_da48u32, f32::from_bits(0x7f7f_ffee));
        let seen: Shared<FlippedHit> = Rc::default();
        let log = Rc::clone(&seen);
        e.register_double(FAKE_FLIPPED_COLLECT, move |e, a| {
            let at = a[0];
            let record = [e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8)];
            log.borrow_mut().push((a.to_vec(), record));
            Ret::default()
        });
        seen
    }
    const FAKE_FLIPPED_COLLECT: u32 = 0x7000_0304;
    type FlippedHit = (Vec<u32>, [u32; 3]);
    pub(crate) const FLIPPED_CLOSEST_VTABLE: u32 = 0x010c_e7fc;
    pub(crate) const FLIPPED_PENETRATIONS_VTABLE: u32 = 0x010c_e81c;
    #[test]
    fn hkp_multi_sphere_triangle_agent_get_closest_points() {
        Diff::new(entry!(0x00d3_8390, traversal_ops::hkpmultispheretriangleagent::hkp_multi_sphere_triangle_agent_get_closest_points(Ptr, u32, u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.put_vtable(AGENT_VTABLE, &[FAKE_DESTRUCTOR]);
                e.put_vtable(
                    MANAGER_VTABLE,
                    &[0, 0, 0, FAKE_ADD_POINT, 0, FAKE_REMOVE_POINT],
                );
                e.mem.set_u32(MANAGER_OBJECT, MANAGER_VTABLE);
                e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
                e.map(COLLECTOR, 8);
                e.mem.set_u32(COLLECTOR, COLLECTOR_VTABLE);
                e.register(FAKE_DESTRUCTOR, |_, _| Ret::default());
                e.register(FAKE_REMOVE_POINT, |_, _| Ret::default());
                e.register(FAKE_COLLECT, |_, _| Ret::default());
                e.register(FAKE_ADD_POINT, |_, _| Ret {
                    eax: 0xffff,
                    ..Ret::default()
                });
                let closest: Shared<Closest> = Rc::default();
                let seen = Rc::clone(&closest);
                e.register_double(CLOSEST_POINT_TRIANGLE, move |e, a| {
                    let sphere = load_vec(e, a[0]);
                    seen.borrow_mut().push(Closest {
                        sphere,
                        vertices: [
                            load_vec(e, a[1]),
                            load_vec(e, a[1] + 16),
                            load_vec(e, a[1] + 32),
                        ],
                        cache: a[2],
                        feature: a[4],
                    });
                    store_vec(e, a[3], [0.0, 0.0, 1.0, 5.0]);
                    e.mem.set_f32(a[3] + RESULT_DISTANCE, sphere[0]);
                    Ret::default()
                });
                e.register(BUILD_TRIANGLE_CACHE, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    Ret::default()
                });

                let multi = e.mem.alloc(0x60);
                e.mem.set_u32(multi + SPHERE_COUNT, 2);
                store_vec(e, multi + SPHERES, [0.0, -1.5, 0.0, 0.25]);
                store_vec(e, multi + SPHERES + 16, [0.0, 0.0, 0.0, 0.5]);
                let transform_a = e.mem.alloc(0x40);
                store_vec(e, transform_a, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_a + 0x30, [0.5, 0.0, 0.0, 0.0]);
                let body_a = e.mem.alloc(0x10);
                e.mem.set_u32(body_a, multi);
                e.mem.set_u32(body_a + 8, transform_a);

                let triangle = e.mem.alloc(0x60);
                e.mem.set_f32(triangle + TRIANGLE_RADIUS, 0.75);
                store_vec(e, triangle + TRIANGLE_VERTICES, [0.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 16, [1.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 32, [0.0, 1.0, 0.0, 7.0]);
                let transform_b = e.mem.alloc(0x40);
                store_vec(e, transform_b, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_b + 0x30, [10.0, 20.0, 30.0, 1.0]);
                let body_b = e.mem.alloc(0x10);
                e.mem.set_u32(body_b, triangle);
                e.mem.set_u32(body_b + 8, transform_b);

                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, 1.0);
                let output = e.mem.alloc(0x3100);
                e.mem.set_u32(output, output + 0x100);
                e.mem.set_u32(output + 4, 0x1234);
                let agent = e.mem.alloc(0x40);
                e.mem.set_u32(agent, AGENT_VTABLE);
                e.mem.set_u32(agent + MANAGER, MANAGER_OBJECT);
                for slot in 0..IDS_COUNT {
                    e.mem.set_u16(agent + IDS + 2 * slot, NO_ID);
                }
                let w = World {
                    agent,
                    multi,
                    triangle,
                    body_a,
                    body_b,
                    input,
                    output,
                    closest,
                };
                let _stream = profile_stream(e);
                let _records = collector_log(e, FAKE_COLLECT);
                args![w.agent, w.body_a, w.body_b, w.input, COLLECTOR].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn static_get_closest_points_does_the_same_with_its_own_cache() {
        Diff::new(entry!(0x00d3_86c0, traversal_ops::hkpmultispheretriangleagent::static_get_closest_points_does_the_same_with_its_own_cache(u32, u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.put_vtable(AGENT_VTABLE, &[FAKE_DESTRUCTOR]);
                e.put_vtable(
                    MANAGER_VTABLE,
                    &[0, 0, 0, FAKE_ADD_POINT, 0, FAKE_REMOVE_POINT],
                );
                e.mem.set_u32(MANAGER_OBJECT, MANAGER_VTABLE);
                e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
                e.map(COLLECTOR, 8);
                e.mem.set_u32(COLLECTOR, COLLECTOR_VTABLE);
                e.register(FAKE_DESTRUCTOR, |_, _| Ret::default());
                e.register(FAKE_REMOVE_POINT, |_, _| Ret::default());
                e.register(FAKE_COLLECT, |_, _| Ret::default());
                e.register(FAKE_ADD_POINT, |_, _| Ret {
                    eax: 0xffff,
                    ..Ret::default()
                });
                let closest: Shared<Closest> = Rc::default();
                let seen = Rc::clone(&closest);
                e.register_double(CLOSEST_POINT_TRIANGLE, move |e, a| {
                    let sphere = load_vec(e, a[0]);
                    seen.borrow_mut().push(Closest {
                        sphere,
                        vertices: [
                            load_vec(e, a[1]),
                            load_vec(e, a[1] + 16),
                            load_vec(e, a[1] + 32),
                        ],
                        cache: a[2],
                        feature: a[4],
                    });
                    store_vec(e, a[3], [0.0, 0.0, 1.0, 5.0]);
                    e.mem.set_f32(a[3] + RESULT_DISTANCE, sphere[0]);
                    Ret::default()
                });
                e.register(BUILD_TRIANGLE_CACHE, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    Ret::default()
                });

                let multi = e.mem.alloc(0x60);
                e.mem.set_u32(multi + SPHERE_COUNT, 2);
                store_vec(e, multi + SPHERES, [0.0, -1.5, 0.0, 0.25]);
                store_vec(e, multi + SPHERES + 16, [0.0, 0.0, 0.0, 0.5]);
                let transform_a = e.mem.alloc(0x40);
                store_vec(e, transform_a, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_a + 0x30, [0.5, 0.0, 0.0, 0.0]);
                let body_a = e.mem.alloc(0x10);
                e.mem.set_u32(body_a, multi);
                e.mem.set_u32(body_a + 8, transform_a);

                let triangle = e.mem.alloc(0x60);
                e.mem.set_f32(triangle + TRIANGLE_RADIUS, 0.75);
                store_vec(e, triangle + TRIANGLE_VERTICES, [0.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 16, [1.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 32, [0.0, 1.0, 0.0, 7.0]);
                let transform_b = e.mem.alloc(0x40);
                store_vec(e, transform_b, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_b + 0x30, [10.0, 20.0, 30.0, 1.0]);
                let body_b = e.mem.alloc(0x10);
                e.mem.set_u32(body_b, triangle);
                e.mem.set_u32(body_b + 8, transform_b);

                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, 1.0);
                let output = e.mem.alloc(0x3100);
                e.mem.set_u32(output, output + 0x100);
                e.mem.set_u32(output + 4, 0x1234);
                let agent = e.mem.alloc(0x40);
                e.mem.set_u32(agent, AGENT_VTABLE);
                e.mem.set_u32(agent + MANAGER, MANAGER_OBJECT);
                for slot in 0..IDS_COUNT {
                    e.mem.set_u16(agent + IDS + 2 * slot, NO_ID);
                }
                let w = World {
                    agent,
                    multi,
                    triangle,
                    body_a,
                    body_b,
                    input,
                    output,
                    closest,
                };
                profile_stream(e);
                let _records = collector_log(e, FAKE_COLLECT);
                args![w.body_a, w.body_b, w.input, COLLECTOR].to_vec()
            })
            .goes_by_address(&[0x00cd_7160]).run()
            .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_multi_sphere_triangle_get_penetrations() {
        Diff::new(entry!(0x00d3_8a80, traversal_ops::hkpmultispheretriangleagent::hkp_symmetric_agent_linear_cast_multi_sphere_triangle_get_penetrations(Ptr, u32, u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.put_vtable(AGENT_VTABLE, &[FAKE_DESTRUCTOR]);
                e.put_vtable(
                    MANAGER_VTABLE,
                    &[0, 0, 0, FAKE_ADD_POINT, 0, FAKE_REMOVE_POINT],
                );
                e.mem.set_u32(MANAGER_OBJECT, MANAGER_VTABLE);
                e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
                e.map(COLLECTOR, 8);
                e.mem.set_u32(COLLECTOR, COLLECTOR_VTABLE);
                e.register(FAKE_DESTRUCTOR, |_, _| Ret::default());
                e.register(FAKE_REMOVE_POINT, |_, _| Ret::default());
                e.register(FAKE_COLLECT, |_, _| Ret::default());
                e.register(FAKE_ADD_POINT, |_, _| Ret {
                    eax: 0xffff,
                    ..Ret::default()
                });
                let closest: Shared<Closest> = Rc::default();
                let seen = Rc::clone(&closest);
                e.register_double(CLOSEST_POINT_TRIANGLE, move |e, a| {
                    let sphere = load_vec(e, a[0]);
                    seen.borrow_mut().push(Closest {
                        sphere,
                        vertices: [
                            load_vec(e, a[1]),
                            load_vec(e, a[1] + 16),
                            load_vec(e, a[1] + 32),
                        ],
                        cache: a[2],
                        feature: a[4],
                    });
                    store_vec(e, a[3], [0.0, 0.0, 1.0, 5.0]);
                    e.mem.set_f32(a[3] + RESULT_DISTANCE, sphere[0]);
                    Ret::default()
                });
                e.register(BUILD_TRIANGLE_CACHE, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    Ret::default()
                });

                let multi = e.mem.alloc(0x60);
                e.mem.set_u32(multi + SPHERE_COUNT, 2);
                store_vec(e, multi + SPHERES, [0.0, -1.5, 0.0, 0.25]);
                store_vec(e, multi + SPHERES + 16, [0.0, 0.0, 0.0, 0.5]);
                let transform_a = e.mem.alloc(0x40);
                store_vec(e, transform_a, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_a + 0x30, [0.5, 0.0, 0.0, 0.0]);
                let body_a = e.mem.alloc(0x10);
                e.mem.set_u32(body_a, multi);
                e.mem.set_u32(body_a + 8, transform_a);

                let triangle = e.mem.alloc(0x60);
                e.mem.set_f32(triangle + TRIANGLE_RADIUS, 0.75);
                store_vec(e, triangle + TRIANGLE_VERTICES, [0.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 16, [1.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 32, [0.0, 1.0, 0.0, 7.0]);
                let transform_b = e.mem.alloc(0x40);
                store_vec(e, transform_b, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_b + 0x30, [10.0, 20.0, 30.0, 1.0]);
                let body_b = e.mem.alloc(0x10);
                e.mem.set_u32(body_b, triangle);
                e.mem.set_u32(body_b + 8, transform_b);

                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, 1.0);
                let output = e.mem.alloc(0x3100);
                e.mem.set_u32(output, output + 0x100);
                e.mem.set_u32(output + 4, 0x1234);
                let agent = e.mem.alloc(0x40);
                e.mem.set_u32(agent, AGENT_VTABLE);
                e.mem.set_u32(agent + MANAGER, MANAGER_OBJECT);
                for slot in 0..IDS_COUNT {
                    e.mem.set_u16(agent + IDS + 2 * slot, NO_ID);
                }
                let w = World {
                    agent,
                    multi,
                    triangle,
                    body_a,
                    body_b,
                    input,
                    output,
                    closest,
                };
                let _seen = flipped_vtables(e);

                e.mem.set_f32(w.triangle + TRIANGLE_RADIUS, 2.5);
                let (first, second) = (w.body_b, w.body_a);
                args![w.agent, first, second, w.input, COLLECTOR].to_vec()
            })
            .goes_by_address(&[0x00d3_7ed0]).run()
            .assert_same();
    }

    #[test]
    fn flipped_get_penetrations_swap_the_bodies_and_wrap_the_collector() {
        Diff::new(entry!(0x00d3_8ac0, traversal_ops::hkpmultispheretriangleagent::flipped_get_penetrations_swap_the_bodies_and_wrap_the_collector(u32, u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.put_vtable(AGENT_VTABLE, &[FAKE_DESTRUCTOR]);
                e.put_vtable(
                    MANAGER_VTABLE,
                    &[0, 0, 0, FAKE_ADD_POINT, 0, FAKE_REMOVE_POINT],
                );
                e.mem.set_u32(MANAGER_OBJECT, MANAGER_VTABLE);
                e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
                e.map(COLLECTOR, 8);
                e.mem.set_u32(COLLECTOR, COLLECTOR_VTABLE);
                e.register(FAKE_DESTRUCTOR, |_, _| Ret::default());
                e.register(FAKE_REMOVE_POINT, |_, _| Ret::default());
                e.register(FAKE_COLLECT, |_, _| Ret::default());
                e.register(FAKE_ADD_POINT, |_, _| Ret {
                    eax: 0xffff,
                    ..Ret::default()
                });
                let closest: Shared<Closest> = Rc::default();
                let seen = Rc::clone(&closest);
                e.register_double(CLOSEST_POINT_TRIANGLE, move |e, a| {
                    let sphere = load_vec(e, a[0]);
                    seen.borrow_mut().push(Closest {
                        sphere,
                        vertices: [
                            load_vec(e, a[1]),
                            load_vec(e, a[1] + 16),
                            load_vec(e, a[1] + 32),
                        ],
                        cache: a[2],
                        feature: a[4],
                    });
                    store_vec(e, a[3], [0.0, 0.0, 1.0, 5.0]);
                    e.mem.set_f32(a[3] + RESULT_DISTANCE, sphere[0]);
                    Ret::default()
                });
                e.register(BUILD_TRIANGLE_CACHE, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    Ret::default()
                });

                let multi = e.mem.alloc(0x60);
                e.mem.set_u32(multi + SPHERE_COUNT, 2);
                store_vec(e, multi + SPHERES, [0.0, -1.5, 0.0, 0.25]);
                store_vec(e, multi + SPHERES + 16, [0.0, 0.0, 0.0, 0.5]);
                let transform_a = e.mem.alloc(0x40);
                store_vec(e, transform_a, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_a + 0x30, [0.5, 0.0, 0.0, 0.0]);
                let body_a = e.mem.alloc(0x10);
                e.mem.set_u32(body_a, multi);
                e.mem.set_u32(body_a + 8, transform_a);

                let triangle = e.mem.alloc(0x60);
                e.mem.set_f32(triangle + TRIANGLE_RADIUS, 0.75);
                store_vec(e, triangle + TRIANGLE_VERTICES, [0.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 16, [1.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 32, [0.0, 1.0, 0.0, 7.0]);
                let transform_b = e.mem.alloc(0x40);
                store_vec(e, transform_b, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_b + 0x30, [10.0, 20.0, 30.0, 1.0]);
                let body_b = e.mem.alloc(0x10);
                e.mem.set_u32(body_b, triangle);
                e.mem.set_u32(body_b + 8, transform_b);

                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, 1.0);
                let output = e.mem.alloc(0x3100);
                e.mem.set_u32(output, output + 0x100);
                e.mem.set_u32(output + 4, 0x1234);
                let agent = e.mem.alloc(0x40);
                e.mem.set_u32(agent, AGENT_VTABLE);
                e.mem.set_u32(agent + MANAGER, MANAGER_OBJECT);
                for slot in 0..IDS_COUNT {
                    e.mem.set_u16(agent + IDS + 2 * slot, NO_ID);
                }
                let w = World {
                    agent,
                    multi,
                    triangle,
                    body_a,
                    body_b,
                    input,
                    output,
                    closest,
                };
                let seen = flipped_vtables(e);

                e.mem.set_f32(w.triangle + TRIANGLE_RADIUS, 2.5);
                let (first, second) = (w.body_b, w.body_a);
                e.call(
                    0x00d3_8a80,
                    &args![w.agent, first, second, w.input, COLLECTOR],
                );
                {
                    let _seen = seen.borrow();
                }
                args![first, second, w.input, COLLECTOR].to_vec()
            })
            .goes_by_address(&[0x00d3_8130]).run()
            .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_multi_sphere_triangle_get_closest_points() {
        Diff::new(entry!(0x00d3_8e90, traversal_ops::hkpmultispheretriangleagent::hkp_symmetric_agent_linear_cast_multi_sphere_triangle_get_closest_points(Ptr, u32, u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.put_vtable(AGENT_VTABLE, &[FAKE_DESTRUCTOR]);
                e.put_vtable(
                    MANAGER_VTABLE,
                    &[0, 0, 0, FAKE_ADD_POINT, 0, FAKE_REMOVE_POINT],
                );
                e.mem.set_u32(MANAGER_OBJECT, MANAGER_VTABLE);
                e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
                e.map(COLLECTOR, 8);
                e.mem.set_u32(COLLECTOR, COLLECTOR_VTABLE);
                e.register(FAKE_DESTRUCTOR, |_, _| Ret::default());
                e.register(FAKE_REMOVE_POINT, |_, _| Ret::default());
                e.register(FAKE_COLLECT, |_, _| Ret::default());
                e.register(FAKE_ADD_POINT, |_, _| Ret {
                    eax: 0xffff,
                    ..Ret::default()
                });
                let closest: Shared<Closest> = Rc::default();
                let seen = Rc::clone(&closest);
                e.register_double(CLOSEST_POINT_TRIANGLE, move |e, a| {
                    let sphere = load_vec(e, a[0]);
                    seen.borrow_mut().push(Closest {
                        sphere,
                        vertices: [
                            load_vec(e, a[1]),
                            load_vec(e, a[1] + 16),
                            load_vec(e, a[1] + 32),
                        ],
                        cache: a[2],
                        feature: a[4],
                    });
                    store_vec(e, a[3], [0.0, 0.0, 1.0, 5.0]);
                    e.mem.set_f32(a[3] + RESULT_DISTANCE, sphere[0]);
                    Ret::default()
                });
                e.register(BUILD_TRIANGLE_CACHE, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    Ret::default()
                });

                let multi = e.mem.alloc(0x60);
                e.mem.set_u32(multi + SPHERE_COUNT, 2);
                store_vec(e, multi + SPHERES, [0.0, -1.5, 0.0, 0.25]);
                store_vec(e, multi + SPHERES + 16, [0.0, 0.0, 0.0, 0.5]);
                let transform_a = e.mem.alloc(0x40);
                store_vec(e, transform_a, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_a + 0x30, [0.5, 0.0, 0.0, 0.0]);
                let body_a = e.mem.alloc(0x10);
                e.mem.set_u32(body_a, multi);
                e.mem.set_u32(body_a + 8, transform_a);

                let triangle = e.mem.alloc(0x60);
                e.mem.set_f32(triangle + TRIANGLE_RADIUS, 0.75);
                store_vec(e, triangle + TRIANGLE_VERTICES, [0.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 16, [1.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 32, [0.0, 1.0, 0.0, 7.0]);
                let transform_b = e.mem.alloc(0x40);
                store_vec(e, transform_b, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_b + 0x30, [10.0, 20.0, 30.0, 1.0]);
                let body_b = e.mem.alloc(0x10);
                e.mem.set_u32(body_b, triangle);
                e.mem.set_u32(body_b + 8, transform_b);

                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, 1.0);
                let output = e.mem.alloc(0x3100);
                e.mem.set_u32(output, output + 0x100);
                e.mem.set_u32(output + 4, 0x1234);
                let agent = e.mem.alloc(0x40);
                e.mem.set_u32(agent, AGENT_VTABLE);
                e.mem.set_u32(agent + MANAGER, MANAGER_OBJECT);
                for slot in 0..IDS_COUNT {
                    e.mem.set_u16(agent + IDS + 2 * slot, NO_ID);
                }
                let w = World {
                    agent,
                    multi,
                    triangle,
                    body_a,
                    body_b,
                    input,
                    output,
                    closest,
                };
                let _seen = flipped_vtables(e);
                profile_stream(e);
                let (first, second) = (w.body_b, w.body_a);
                args![w.agent, first, second, w.input, COLLECTOR].to_vec()
            })
            .goes_by_address(&[0x00d3_8390]).run()
            .assert_same();
    }

    #[test]
    fn flipped_get_closest_points_wrap_the_collector_with_the_maximum_float() {
        Diff::new(entry!(0x00d3_8ed0, traversal_ops::hkpmultispheretriangleagent::flipped_get_closest_points_wrap_the_collector_with_the_maximum_float(u32, u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.put_vtable(AGENT_VTABLE, &[FAKE_DESTRUCTOR]);
                e.put_vtable(
                    MANAGER_VTABLE,
                    &[0, 0, 0, FAKE_ADD_POINT, 0, FAKE_REMOVE_POINT],
                );
                e.mem.set_u32(MANAGER_OBJECT, MANAGER_VTABLE);
                e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
                e.map(COLLECTOR, 8);
                e.mem.set_u32(COLLECTOR, COLLECTOR_VTABLE);
                e.register(FAKE_DESTRUCTOR, |_, _| Ret::default());
                e.register(FAKE_REMOVE_POINT, |_, _| Ret::default());
                e.register(FAKE_COLLECT, |_, _| Ret::default());
                e.register(FAKE_ADD_POINT, |_, _| Ret {
                    eax: 0xffff,
                    ..Ret::default()
                });
                let closest: Shared<Closest> = Rc::default();
                let seen = Rc::clone(&closest);
                e.register_double(CLOSEST_POINT_TRIANGLE, move |e, a| {
                    let sphere = load_vec(e, a[0]);
                    seen.borrow_mut().push(Closest {
                        sphere,
                        vertices: [
                            load_vec(e, a[1]),
                            load_vec(e, a[1] + 16),
                            load_vec(e, a[1] + 32),
                        ],
                        cache: a[2],
                        feature: a[4],
                    });
                    store_vec(e, a[3], [0.0, 0.0, 1.0, 5.0]);
                    e.mem.set_f32(a[3] + RESULT_DISTANCE, sphere[0]);
                    Ret::default()
                });
                e.register(BUILD_TRIANGLE_CACHE, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    Ret::default()
                });

                let multi = e.mem.alloc(0x60);
                e.mem.set_u32(multi + SPHERE_COUNT, 2);
                store_vec(e, multi + SPHERES, [0.0, -1.5, 0.0, 0.25]);
                store_vec(e, multi + SPHERES + 16, [0.0, 0.0, 0.0, 0.5]);
                let transform_a = e.mem.alloc(0x40);
                store_vec(e, transform_a, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_a + 0x30, [0.5, 0.0, 0.0, 0.0]);
                let body_a = e.mem.alloc(0x10);
                e.mem.set_u32(body_a, multi);
                e.mem.set_u32(body_a + 8, transform_a);

                let triangle = e.mem.alloc(0x60);
                e.mem.set_f32(triangle + TRIANGLE_RADIUS, 0.75);
                store_vec(e, triangle + TRIANGLE_VERTICES, [0.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 16, [1.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 32, [0.0, 1.0, 0.0, 7.0]);
                let transform_b = e.mem.alloc(0x40);
                store_vec(e, transform_b, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_b + 0x30, [10.0, 20.0, 30.0, 1.0]);
                let body_b = e.mem.alloc(0x10);
                e.mem.set_u32(body_b, triangle);
                e.mem.set_u32(body_b + 8, transform_b);

                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, 1.0);
                let output = e.mem.alloc(0x3100);
                e.mem.set_u32(output, output + 0x100);
                e.mem.set_u32(output + 4, 0x1234);
                let agent = e.mem.alloc(0x40);
                e.mem.set_u32(agent, AGENT_VTABLE);
                e.mem.set_u32(agent + MANAGER, MANAGER_OBJECT);
                for slot in 0..IDS_COUNT {
                    e.mem.set_u16(agent + IDS + 2 * slot, NO_ID);
                }
                let w = World {
                    agent,
                    multi,
                    triangle,
                    body_a,
                    body_b,
                    input,
                    output,
                    closest,
                };
                let _seen = flipped_vtables(e);
                profile_stream(e);
                let (first, second) = (w.body_b, w.body_a);
                e.call(
                    0x00d3_8e90,
                    &args![w.agent, first, second, w.input, COLLECTOR],
                );
                args![first, second, w.input, COLLECTOR].to_vec()
            })
            .goes_by_address(&[0x00d3_86c0]).run()
            .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_multi_sphere_triangle_process_collision() {
        Diff::new(entry!(0x00d3_8f10, traversal_ops::hkpmultispheretriangleagent::hkp_symmetric_agent_linear_cast_multi_sphere_triangle_process_collision(Ptr, u32, u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.put_vtable(AGENT_VTABLE, &[FAKE_DESTRUCTOR]);
                e.put_vtable(
                    MANAGER_VTABLE,
                    &[0, 0, 0, FAKE_ADD_POINT, 0, FAKE_REMOVE_POINT],
                );
                e.mem.set_u32(MANAGER_OBJECT, MANAGER_VTABLE);
                e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
                e.map(COLLECTOR, 8);
                e.mem.set_u32(COLLECTOR, COLLECTOR_VTABLE);
                e.register(FAKE_DESTRUCTOR, |_, _| Ret::default());
                e.register(FAKE_REMOVE_POINT, |_, _| Ret::default());
                e.register(FAKE_COLLECT, |_, _| Ret::default());
                e.register(FAKE_ADD_POINT, |_, _| Ret {
                    eax: 0xffff,
                    ..Ret::default()
                });
                let closest: Shared<Closest> = Rc::default();
                let seen = Rc::clone(&closest);
                e.register_double(CLOSEST_POINT_TRIANGLE, move |e, a| {
                    let sphere = load_vec(e, a[0]);
                    seen.borrow_mut().push(Closest {
                        sphere,
                        vertices: [
                            load_vec(e, a[1]),
                            load_vec(e, a[1] + 16),
                            load_vec(e, a[1] + 32),
                        ],
                        cache: a[2],
                        feature: a[4],
                    });
                    store_vec(e, a[3], [0.0, 0.0, 1.0, 5.0]);
                    e.mem.set_f32(a[3] + RESULT_DISTANCE, sphere[0]);
                    Ret::default()
                });
                e.register(BUILD_TRIANGLE_CACHE, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    Ret::default()
                });

                let multi = e.mem.alloc(0x60);
                e.mem.set_u32(multi + SPHERE_COUNT, 2);
                store_vec(e, multi + SPHERES, [0.0, -1.5, 0.0, 0.25]);
                store_vec(e, multi + SPHERES + 16, [0.0, 0.0, 0.0, 0.5]);
                let transform_a = e.mem.alloc(0x40);
                store_vec(e, transform_a, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_a + 0x30, [0.5, 0.0, 0.0, 0.0]);
                let body_a = e.mem.alloc(0x10);
                e.mem.set_u32(body_a, multi);
                e.mem.set_u32(body_a + 8, transform_a);

                let triangle = e.mem.alloc(0x60);
                e.mem.set_f32(triangle + TRIANGLE_RADIUS, 0.75);
                store_vec(e, triangle + TRIANGLE_VERTICES, [0.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 16, [1.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 32, [0.0, 1.0, 0.0, 7.0]);
                let transform_b = e.mem.alloc(0x40);
                store_vec(e, transform_b, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_b + 0x30, [10.0, 20.0, 30.0, 1.0]);
                let body_b = e.mem.alloc(0x10);
                e.mem.set_u32(body_b, triangle);
                e.mem.set_u32(body_b + 8, transform_b);

                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, 1.0);
                let output = e.mem.alloc(0x3100);
                e.mem.set_u32(output, output + 0x100);
                e.mem.set_u32(output + 4, 0x1234);
                let agent = e.mem.alloc(0x40);
                e.mem.set_u32(agent, AGENT_VTABLE);
                e.mem.set_u32(agent + MANAGER, MANAGER_OBJECT);
                for slot in 0..IDS_COUNT {
                    e.mem.set_u16(agent + IDS + 2 * slot, NO_ID);
                }
                let w = World {
                    agent,
                    multi,
                    triangle,
                    body_a,
                    body_b,
                    input,
                    output,
                    closest,
                };
                let mask = 0x010c_4c00u32;
                e.map(mask & !0xfff, 0x1000);
                for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                    .into_iter()
                    .enumerate()
                {
                    e.mem.set_u32(mask + 4 * lane as u32, bits);
                }
                profile_stream(e);
                e.register(FAKE_ADD_POINT, |_, _| Ret {
                    eax: 2,
                    ..Ret::default()
                });

                let (first, second) = (w.body_b, w.body_a);
                args![w.agent, first, second, w.input, w.output].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpkdtreeworldlinearcaster {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{traversal_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn add_hit_setup(e: &mut Engine, log: &Log, verdict: u8, held: u32) -> (u32, u32, u32) {
        let filter = logging_object(e, log, FILTER);
        let byte = e.mem.alloc(4);
        e.mem.set_u8(byte, verdict);
        log_double(e, log, FILTER + 4, byte);
        log_double(e, log, HANDLER, 0);
        let dispatcher = e.mem.alloc(0xa40);
        e.mem.set_u8(dispatcher + (0xf << 5) + 3, 2);
        e.mem.set_u32(dispatcher + 0x9ac + 2 * 20, HANDLER);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object + 0xc, 3);
        let candidate = e.mem.alloc(0x10);
        e.mem.set_u32(candidate, object);
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 8, filter);
        e.mem.set_u32(this + 0xc, 0x1111);
        e.mem.set_u32(this + 0x10, 0x2222);
        e.mem.set_u32(this + 0x14, held);
        e.mem.set_u32(this + 0x18, 2);
        e.mem.set_u32(this + 0x20, dispatcher);
        (this, candidate, filter)
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    const FILTER: u32 = 0x0900_1000;
    const HANDLER: u32 = 0x0900_3000;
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
    #[test]
    fn hkp_kd_tree_world_linear_caster_add_mid_phase_hit() {
        Diff::new(
            entry!(0x00d9_8430, traversal_ops::hkpkdtreeworldlinearcaster::hkp_kd_tree_world_linear_caster_add_mid_phase_hit(Ptr, Ptr, Ptr) -> Ptr),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let log = new_log();
                let (this, candidate, _filter) = add_hit_setup(e, &log, 1, 0x5000);
                let result = e.mem.alloc(4);
                e.mem.set_u8(result, 0xee);
                args![this, result, candidate].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkkdtreebuildingutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::traversal_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOUNDS_CONSTANT: u32 = 0x0126_84d0;
    const BUILD_TREE_RECURSIVE: u32 = 0x00df_56a0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WRITER_CONSTRUCT: u32 = 0x00df_3110;
    const WRITER_FLUSH: u32 = 0x00df_3160;
    const ALLOCATOR_VTABLE: u32 = 0x0128_0000;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    const ROUTER_CELL: u32 = 0x0127_0800;
    fn recorder(e: &mut Engine, log: &Log, answer: u32) {
        let log = Rc::clone(log);
        let mut calls = 0;
        e.register_double(BUILD_TREE_RECURSIVE, move |e, a| {
            let mut words: Vec<u32> = a.to_vec();
            words.extend((0..0x14).map(|i| e.mem.u32(a[0] + 4 * i)));
            let node = e.mem.u32(a[0]);
            words.extend([e.mem.u32(node), e.mem.u32(node + 4)]);
            words.extend([e.mem.u32(a[1]), e.mem.u32(a[3]), e.mem.u32(a[4])]);
            log.borrow_mut().push(words);
            calls += 1;
            (answer + calls - 1).into_ret()
        });
    }

    fn source(e: &mut Engine, primitives: u32) -> u32 {
        e.put_vtable(
            SOURCE_VTABLE,
            &[0, 0, 0, 0x0900_0010, 0x0900_0011, 0x0900_0012],
        );
        e.mem.set_u32(SOURCE_VTABLE + 0x40, primitives);
        e.register(0x0900_0010, |e, _| {
            e.mem.u32(SOURCE_VTABLE + 0x40).into_ret()
        });
        e.register(0x0900_0011, |_, a| (0x0003_0000 + 2 * a[1]).into_ret());
        e.register(0x0900_0012, |e, a| {
            e.mem.set_u16(a[2], a[1] as u16);
            e.mem.set_u16(a[2] + 2, 0x11);
            Ret::default()
        });
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, SOURCE_VTABLE);
        object
    }
    const SOURCE_VTABLE: u32 = 0x0128_1000;
    #[test]
    fn hk_kd_tree_building_utils_build_tree() {
        Diff::new(entry!(
            0x00d9_d880,
            traversal_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_build_tree(
                Ptr, u32, u32, u32, u32, u32, Ptr
            )
        ))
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

            let log: Log = Rc::default();
            recorder(e, &log, 40);
            let buffers = e.mem.alloc(8);
            let result = e.mem.alloc(4);
            let nodes = e.mem.alloc(16);
            args![buffers, nodes, 0xaaa0u32, 0xbbb0u32, 9u32, 0xccc0u32, result].to_vec()
        })
        .goes_by_address(&[0x00df_3110, 0x00df_3160])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_kd_tree_building_utils_build_tree_ov2() {
        Diff::new(entry!(
            0x00d9_db30,
            traversal_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_build_tree_ov2(
                Ptr, Ptr
            )
        ))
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

            let log: Log = Rc::default();
            recorder(e, &log, 5);
            let job = e.mem.alloc(0x20);
            let nodes = e.mem.alloc(16);
            let buffers = e.mem.alloc(8);
            e.mem.set_u32(job, nodes);
            e.mem.set_u32(job + 4, 0xb4);
            e.mem.set_u32(job + 0x10, 0);
            args![buffers, job].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_kd_tree_building_utils_build_tree_distributed() {
        Diff::new(entry!(
            0x00d9_db60,
            traversal_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_build_tree_distributed(
                Ptr, Ptr
            )
        ))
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

            let log: Log = Rc::default();
            recorder(e, &log, 77);
            let object = source(e, 3);
            let tree = e.mem.alloc(0x20);
            let nodes = e.mem.alloc(0x40);
            e.mem.set_u32(tree, nodes);
            e.mem.set_u32(tree + 4, 0x44);
            e.mem.set_u32(tree + 0x18, 0x66);
            e.mem.set_u32(tree + 0x1c, 0x88);
            args![object, tree].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00d9_dab0, 0x00d9_d880])
        .run()
        .assert_same();
    }
}

mod support_98_lists_the_indices_whose_bits_are_set {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::traversal_ops;
    use std::rc::Rc;
    type Calls = crate::Observations<(u32, Vec<u32>)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Setup00da6eb0 {
        calls: Calls,
        stream: u32,
        records: u32,
        router: u32,
        scratch: u32,
        input: u32,
        object: u32,
    }
    #[test]
    fn lists_the_indices_whose_bits_are_set() {
        Diff::new(
            entry!(0x00da_6eb0, traversal_ops::support_98_lists_the_indices_whose_bits_are_set::lists_the_indices_whose_bits_are_set(Ptr, u32, u32, u32, u32) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let count: u32 = 5;

                e.map(0x0126_8000, 0x1000);
                e.set_global(0x0126_835c, 3u32);
                let stream = e.mem.alloc(0x20);
                let records = e.mem.alloc(0x40);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records);
                e.register_double(0x00fd_f044, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let scratch = e.mem.alloc(0x800);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router, scratch);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let object = e.mem.alloc(0x200);
                e.mem.set_u32(object + 0x1c, count);
                let holder = e.mem.alloc(8);
                e.mem.set_u32(holder, object);
                let input = e.mem.alloc(0x10);
                e.mem.set_u32(input + 4, holder);
                let calls: Calls = Rc::default();

                let seen = Rc::clone(&calls);
                e.register_double(0x00da_4aa0, move |e, a| {
                    let mut words = a.to_vec();
                    let mut at = a[3];
                    loop {
                        let value = e.mem.u32(at);
                        words.push(value);
                        if value == 0xffff_ffff {
                            break;
                        }
                        at += 4;
                    }
                    words.push(e.mem.u32(router));
                    seen.borrow_mut().push((0x00da_4aa0, words));
                    Ret::default()
                });
                let s = Setup00da6eb0 {
                    calls,
                    stream,
                    records,
                    router,
                    scratch,
                    input,
                    object,
                };
                e.mem.set_u32(s.object + 0x50, 0b10110);
                let (input, data) = (s.input, 0x3000u32);
                args![input, 1u32, data, 2u32, 0x77u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750]).run()
            .assert_same();
    }
}

mod hkpcontinuousgsk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::traversal_ops;
    const HALF: u32 = 0x0101_1588;
    const INTERPOLATE_TRANSFORM: u32 = 0x00cf_1710;
    const LOWER_FRACTION: u32 = 0x0101_ffa0;
    const LOWER_FRACTION_FLOAT: u32 = 0x0101_e2bc;
    const QUARTER: u32 = 0x0102_90b0;
    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TRANSFORM_UNNAMED_004B4AB0: u32 = 0x004b_4ab0;
    const TWO: u32 = 0x0101_1590;
    const UPPER_FRACTION: u32 = 0x0106_b9e8;
    const UPPER_FRACTION_FLOAT: u32 = 0x0101_77e8;
    const VECTOR_ONES: u32 = 0x010e_c7f0;
    const VELOCITY_DIVISOR: u32 = 0x0102_90f0;
    fn collision_state(e: &mut Engine) -> State {
        let state = e.mem.alloc(0x80);
        let first_body = e.mem.alloc(0x90);
        let second_body = e.mem.alloc(0x90);
        let times = e.mem.alloc(0x10);
        e.mem.set_u32(state, first_body);
        e.mem.set_u32(state + 4, second_body);
        e.mem.set_u32(state + 0x40, times);
        put(e, times, [0.25, 0.0, 4.0, 0.0]);
        put(e, state + 0x14, [3.5, 0.0, 0.0, 0.0]);
        put(e, state + 0x60, [1.0, 2.0, 3.0, 0.0]);
        put(e, state + 0x70, [0.0, 1.0, 0.0, 0.0]);
        put(e, first_body + 0x80, [9.0, 8.0, 7.0, 6.0]);
        State {
            state,
            first_body,
            second_body,
            times,
        }
    }
    fn plain_callees(e: &mut Engine) {
        e.call_log = Some(Vec::new());
        for address in [
            INTERPOLATE_TRANSFORM,
            SET_MUL_INVERSE_MUL,
            SET_ROTATED_DIR,
            SET_TRANSFORMED_POS,
            TRANSFORM_UNNAMED_004B4AB0,
        ] {
            e.register(address, |_, _| Ret::default());
        }
    }
    fn put(e: &mut Engine, at: u32, values: [f32; 4]) {
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct State {
        state: u32,
        first_body: u32,
        second_body: u32,
        times: u32,
    }
    #[test]
    fn collide_init_matrices() {
        Diff::new(entry!(
            0x00db_4b50,
            traversal_ops::hkpcontinuousgsk::collide_init_matrices(Ptr, u32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4 {
                e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.mem.set_f64(VELOCITY_DIVISOR, f64::from(1.2f32));
            e.mem.set_f64(QUARTER, 0.25);
            e.mem.set_f64(HALF, 0.5);
            e.mem.set_f64(TWO, 2.0);
            e.mem.set_f64(LOWER_FRACTION, f64::from(0.1f32));
            e.mem.set_f64(UPPER_FRACTION, f64::from(0.9f32));
            e.mem.set_f32(LOWER_FRACTION_FLOAT, 0.1);
            e.mem.set_f32(UPPER_FRACTION_FLOAT, 0.9);

            plain_callees(e);
            let s = collision_state(e);
            let out = e.mem.alloc(0x130);
            put(e, out, [1.0, 2.0, 3.0, 4.0]);
            put(e, out + 0x10, [5.0, 6.0, 7.0, 8.0]);
            put(e, out + 0x20, [9.0, 10.0, 11.0, 12.0]);
            args![s.state, 0.5f32.to_bits(), out].to_vec()
        })
        .goes_by_address(&[0x00cb_22f0, 0x00c7_f700, 0x00c7_f640, 0x004b_4ab0])
        .run()
        .assert_same();
    }
}

mod hkbinarytagfilewriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::traversal_ops;
    use engine_typed::havok::traversal_ops::layouts::ListenerCache;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const DATA_OBJECT_ACCEPTED: u32 = 0x00db_af90;
    const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;
    const DATA_OBJECT_CONSTRUCT_COPY: u32 = 0x00db_a780;
    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;
    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;
    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00ec_61c0;
    fn calls(e: &Engine, address: u32) -> Vec<Vec<u32>> {
        e.call_log
            .as_ref()
            .map(|log| {
                log.iter()
                    .filter(|(a, _)| *a == address)
                    .map(|(_, words)| words.clone())
                    .collect()
            })
            .unwrap_or_default()
    }
    fn empty_cache(e: &mut Engine, listener: u32) -> u32 {
        let cache = e.mem.alloc(0x1c);
        e.call(0x00dc_0380, &args![cache, listener]);
        cache
    }
    fn install_arrays(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            reallocate(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_GROW, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
            reallocate(e, a[1], capacity.max(4), a[2]);
            Ret::default()
        });
        e.register(MEM_SET, |e, a| {
            let zeroes = vec![a[1] as u8; a[2] as usize];
            e.mem.write(a[0], &zeroes);
            Ret::default()
        });
    }
    fn install_listener(e: &mut Engine, accepted: bool) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0900_0300);
        e.register(0x0900_0300, |e, a| {
            e.mem.set_u32(a[1], 0x99);
            Ret::default()
        });
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, vtable);
        e.register_double(DATA_OBJECT_ACCEPTED, move |_, _| ret(u32::from(accepted)));
        listener
    }
    fn install_object_handles(e: &mut Engine) {
        e.register(DATA_OBJECT_IS_NULL, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0))
        });
        e.register(DATA_OBJECT_GET_HANDLE, |e, a| {
            let implementation = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], implementation);
            e.mem.set_u32(a[1] + 4, 0);
            ret(a[1])
        });
        e.register(DATA_OBJECT_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_OBJECT_CONSTRUCT_COPY, |e, a| {
            let implementation = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], implementation);
            ret(a[0])
        });
        e.register(DATA_OBJECT_DESTRUCT, |_, _| Ret::default());
    }
    fn install_router(e: &mut Engine) -> (u32, u32) {
        let mut objects = [0u32; 2];
        for (n, base) in [ALLOCATOR_GROWTH, ALLOCATOR_BLOCKS].into_iter().enumerate() {
            let vtable = e.mem.alloc(0x20);
            for slot in [4u32, 8, 0xc, 0x10] {
                e.mem.set_u32(vtable + slot, base + slot);
            }
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            objects[n] = object;
            e.register(base + 4, |e, a| ret(e.mem.alloc(a[1])));
            e.register(base + 8, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(base + 0xc, |e, a| {
                let size = e.mem.u32(a[1]);
                ret(e.mem.alloc(size))
            });
            e.register(base + 0x10, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
        }
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, objects[0]);
        e.mem.set_u32(router + 0x10, objects[1]);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        (objects[0], objects[1])
    }
    const ALLOCATOR_BLOCKS: u32 = 0x0900_0200;
    const ALLOCATOR_GROWTH: u32 = 0x0900_0100;
    fn reallocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let data = e.mem.alloc(capacity * element_size);
        if old != 0 {
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(data, &bytes);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    #[test]
    fn writer_listener_cache_destructor() {
        Diff::new(entry!(
            0x00dc_03d0,
            traversal_ops::hkbinarytagfilewriter::writer_listener_cache_destructor(
                Ptr<ListenerCache>,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            let (_growth, _blocks) = install_router(e);
            install_arrays(e);
            install_object_handles(e);
            let listener = install_listener(e, true);
            let cache = empty_cache(e, listener);
            let out = e.mem.alloc(4);
            for handle in [0x42u32, 0x43] {
                let object = e.mem.alloc(4);
                e.mem.set_u32(object, handle);
                e.call(0x00db_edd0, &args![cache, out, object]);
            }

            let data = e.mem.u32(cache + 0x10);
            let _capacity = e.mem.u32(cache + 0x18);
            let _elements = [e.mem.u32(data), e.mem.u32(data + 4)];
            let _table = e.mem.u32(cache + 4);
            let _destructs = calls(e, DATA_OBJECT_DESTRUCT).len();
            args![cache].to_vec()
        })
        .goes_by_address(&[0x00db_a7f0, 0x00c8_5750, 0x00db_e950])
        .run()
        .assert_same();
    }
}

mod hkdataobjectutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::traversal_ops;
    use engine_typed::havok::traversal_ops::layouts::Cloner;
    #[test]
    fn cloner_copy_simple_value_array_value() {
        Diff::new(entry!(
            0x00dc_37f0,
            traversal_ops::hkdataobjectutil::cloner_copy_simple_value_array_value(
                Ptr<Cloner>,
                u32,
                u32,
                Ptr,
            )
        ))
        .setup(|e, _| {
            let cloner = e.mem.alloc(0x20);
            let destination = e.mem.alloc(12);
            let source = e.mem.alloc(8);
            e.mem.set_u32(source, 2);
            e.mem.set_u32(source + 4, (-3i32) as u32);
            e.register_double(0x00db_ac40, |e, a| Ret {
                eax: e.mem.u32(a[0]),
                ..Ret::default()
            });
            e.register_double(0x00db_ac90, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(0x00db_ada0, |e, a| {
                let at = e.mem.u32(a[0]) + 4 * e.mem.u32(a[0] + 4);
                e.mem.set_u32(at, a[1]);
                Ret::default()
            });
            args![cloner, destination, 1u32, source].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_walks_the_entries_and_accumulates {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::traversal_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn job_with_entries(e: &mut Engine, budgets: &[u32], words: [u32; 3]) -> (u32, u32, CalleeLog) {
        let job = e.mem.alloc(0x40);
        let entries = e.mem.alloc(0x30 * budgets.len().max(1) as u32);
        e.mem.set_u32(job + 0x2c, entries);
        e.mem.set_u32(job + 0x30, budgets.len() as u32);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(job + 0x20 + 4 * i as u32, *word);
        }
        for (i, budget) in budgets.iter().enumerate() {
            let entry = entries + 0x30 * i as u32;
            e.mem.set_u32(entry + 0x20, *budget);
            e.mem.set_u32(entry + 0x24, 0x500 + i as u32);
            e.mem.set_u32(entry + 0x28, 0xdead);
        }
        let log: CalleeLog = Rc::new(RefCell::new(Vec::new()));
        for (address, used) in [(0x00d1_d540u32, 3u32), (0x00d1_d4d0, 4), (0x00d1_b930, 5)] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                sink.borrow_mut()
                    .push((address, vec![a[0], a[1], a[3], e.mem.u32(a[2])]));
                Ret {
                    eax: used,
                    ..Ret::default()
                }
            });
        }
        (job, entries, log)
    }
    type CalleeLog = crate::Observations<(u32, Vec<u32>)>;
    fn pointer_job(
        e: &mut Engine,
        budgets: &[u32],
        pointers: &[u32],
    ) -> (u32, u32, Rc<RefCell<Vec<Vec<u32>>>>) {
        let job = e.mem.alloc(0x40 + 4 * pointers.len() as u32);
        let entries = e.mem.alloc(0x30 * budgets.len().max(1) as u32);
        e.mem.set_u32(job + 0x24, entries);
        e.mem.set_u32(job + 0x28, budgets.len() as u32);
        e.mem.set_u32(job + 0x2c, pointers.len() as u32);
        for (i, pointer) in pointers.iter().enumerate() {
            e.mem.set_u32(job + 0x30 + 4 * i as u32, *pointer);
        }
        for (i, budget) in budgets.iter().enumerate() {
            let entry = entries + 0x30 * i as u32;
            e.mem.set_u32(entry + 0x20, *budget);
            e.mem.set_u32(entry + 0x24, 0x500 + i as u32);
            e.mem.set_u32(entry + 0x28, 0xdead);
        }
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(0x00d1_b930, move |e, a| {
            sink.borrow_mut()
                .push(vec![a[0], a[1], a[3], e.mem.u32(a[2])]);
            Ret {
                eax: 5,
                ..Ret::default()
            }
        });
        e.register_double(0x00d0_4e80, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        (job, entries, log)
    }
    #[test]
    fn walks_the_entries_and_accumulates() {
        Diff::new(
            entry!(0x00df_6850, traversal_ops::support_101_walks_the_entries_and_accumulates::walks_the_entries_and_accumulates(u32, u32) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let records = 0u32;

                e.map(0x0126_8000, 0x1000);
                e.set_global(PROFILE_SLOT, 3u32);
                let stream = e.mem.alloc(0x20);
                let area = e.mem.alloc(12 * records.max(1));
                e.mem.set_u32(stream + 4, area);
                e.mem.set_u32(stream + 0xc, area + 12 * records);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let (_stream, _area) = (stream, area);
                let (job, _entries, _log) = job_with_entries(e, &[100, 50], [0x11, 0x22, 0x33]);
                e.register_double(0x00d0_4e80, |_, a| Ret {
                    eax: a[1] + a[2] + a[3],
                    ..Ret::default()
                });
                args![0x4000u32, job].to_vec()
            })
            .goes_by_address(&[0x00d1_d540,0x00d1_d4d0,0x00d1_b930,0x00d0_4e80]).run()
            .assert_same();
    }

    #[test]
    fn calls_the_helper_for_each_pointer_of_each_entry() {
        Diff::new(
            entry!(0x00df_6950, traversal_ops::support_101_walks_the_entries_and_accumulates::calls_the_helper_for_each_pointer_of_each_entry(u32, u32) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let records = 0u32;

                e.map(0x0126_8000, 0x1000);
                e.set_global(PROFILE_SLOT, 3u32);
                let stream = e.mem.alloc(0x20);
                let area = e.mem.alloc(12 * records.max(1));
                e.mem.set_u32(stream + 4, area);
                e.mem.set_u32(stream + 0xc, area + 12 * records);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let (_stream, _area) = (stream, area);
                let (job, _entries, _log) = pointer_job(e, &[100, 7], &[0x11, 0, 0x33]);
                args![0x4000u32, job].to_vec()
            })
            .goes_by_address(&[0x00d1_b930,0x00d0_4e80]).run()
            .assert_same();
    }
}

mod support_102_wraps_the_worker_call_in_timer_records {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::traversal_ops;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn wraps_the_worker_call_in_timer_records() {
        Diff::new(
            entry!(0x00df_6f80, traversal_ops::support_102_wraps_the_worker_call_in_timer_records::wraps_the_worker_call_in_timer_records(u32, u32) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let records = 0u32;

                e.map(0x0126_8000, 0x1000);
                e.set_global(PROFILE_SLOT, 3u32);
                let stream = e.mem.alloc(0x20);
                let area = e.mem.alloc(12 * records.max(1));
                e.mem.set_u32(stream + 4, area);
                e.mem.set_u32(stream + 0xc, area + 12 * records);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let (_stream, _area) = (stream, area);
                let job = e.mem.alloc(0x40);
                e.mem.set_u32(job + 0x18, 0x11);
                e.mem.set_u32(job + 0x28, 0x22);
                e.mem.set_u32(job + 0x2c, 0x33);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00df_6e00, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    Ret::default()
                });
                e.register_double(0x00d0_4e80, |_, a| Ret {
                    eax: a[0] + 1,
                    ..Ret::default()
                });
                args![0x4000u32, job].to_vec()
            })
            .goes_by_address(&[0x00df_6e00,0x00d0_4e80]).run()
            .assert_same();
    }
}

mod support_102_runs_the_sweep_between_two_records_and_asks_for_the_next_job {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::traversal_ops;
    fn job_00df79d0(e: &mut Engine, floats: (u32, u32)) -> u32 {
        let job = e.mem.alloc(0x100);
        for n in 0..16u32 {
            e.mem.set_u32(job + 0x20 + 4 * n, 0x100 + n);
        }
        e.mem.set_u32(job + 0x38, floats.0);
        e.mem.set_u32(job + 0x3c, floats.1);
        job
    }
    #[test]
    fn runs_the_sweep_between_two_records_and_asks_for_the_next_job() {
        Diff::new(
            entry!(0x00df_79d0, traversal_ops::support_102_runs_the_sweep_between_two_records_and_asks_for_the_next_job::runs_the_sweep_between_two_records_and_asks_for_the_next_job(Ptr, Ptr) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.set_global(0x0126_835c, 3u32);
                let stream = e.mem.alloc(0x20);
                let records = e.mem.alloc(0x40);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records);
                e.register_double(0x00fd_f044, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                e.register(0x00d0_4e80, |_, _| Ret {
                    eax: 7,
                    ..Ret::default()
                });

                let (_stream, _records) = (stream, records);
                e.map(0x0104_d000, 0x1000);
                let job = job_00df79d0(e, (0, 0));

                let first = e.mem.alloc(0x20);
                let second = e.mem.alloc(0x20);
                e.mem.set_u32(job + 0x18, first);
                e.mem.set_u32(job + 0x34, second);
                args![0x1234u32, job].to_vec()
            })
            .goes_by_address(&[0x00df_7760,0x00d0_4e80]).run()
            .assert_same();
    }

    #[test]
    fn with_a_selector_calls_with_twelve_words() {
        Diff::new(
            entry!(0x00df_7c00, traversal_ops::support_102_runs_the_sweep_between_two_records_and_asks_for_the_next_job::with_a_selector_calls_with_twelve_words(Ptr, Ptr) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.set_global(0x0126_835c, 3u32);
                let stream = e.mem.alloc(0x20);
                let records = e.mem.alloc(0x40);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records);
                e.register_double(0x00fd_f044, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                e.register(0x00d0_4e80, |_, _| Ret {
                    eax: 7,
                    ..Ret::default()
                });

                let (_stream, _records) = (stream, records);
                e.register(0x00e2_9cd0, |_, _| Ret::default());
                e.register(0x00e2_a010, |_, _| Ret::default());
                let job = job_00df79d0(e, (0x3f80_0000, 0x7fa0_0001));
                e.mem.set_u32(job + 0x48, 0x99);
                e.mem.set_u32(job + 0x50, 0x98);
                args![0x1234u32, job].to_vec()
            })
            .goes_by_address(&[0x00d0_4e80]).run()
            .assert_same();
    }

    #[test]
    fn stores_the_helpers_first_output_where_the_job_says() {
        Diff::new(
            entry!(0x00df_7d60, traversal_ops::support_102_runs_the_sweep_between_two_records_and_asks_for_the_next_job::stores_the_helpers_first_output_where_the_job_says(Ptr, Ptr) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.set_global(0x0126_835c, 3u32);
                let stream = e.mem.alloc(0x20);
                let records = e.mem.alloc(0x40);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records);
                e.register_double(0x00fd_f044, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                e.register(0x00d0_4e80, |_, _| Ret {
                    eax: 7,
                    ..Ret::default()
                });

                let (_stream, _records) = (stream, records);
                let job = job_00df79d0(e, (0x38, 0x3c));
                let target = e.mem.alloc(8);
                e.mem.set_u32(job + 0x2c, target);

                e.register_double(0x00d9_d880, |e, a| {
                    e.mem.set_u32(a[6], 0xcafe);
                    Ret::default()
                });

                args![0x1234u32, job].to_vec()
            })
            .goes_by_address(&[0x00d0_4e80]).run()
            .assert_same();
    }
}

mod hkgpmesh {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::traversal_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const CHECK_POINT_INSIDE_TRIANGLE: u32 = 0x00de_a6b0;
    const CRT_SQRT: u32 = 0x00ec_6040;
    const IS_NORMALIZED_3: u32 = 0x00c7_f520;
    const MATH_ACOS: u32 = 0x00c7_4a70;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ONES: u32 = 0x010e_c7f0;
    const POINT_TO_LINE_DISTANCE: u32 = 0x00de_94b0;
    const SEGMENT_DISTANCE: u32 = 0x00de_a450;
    const STRING_BUFFER_APPEND_FLOAT: u32 = 0x00cc_0320;
    fn install_clip_doubles(
        e: &mut Engine,
        segments: f64,
        lines: f64,
        inside: [f32; 3],
    ) -> Rc<RefCell<Vec<Vec<u32>>>> {
        install_vector_math(e);
        let reports = install_reporter(e, 0);
        e.call_log = Some(vec![]);
        e.register(STRING_BUFFER_APPEND_FLOAT, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        put_vec(e, ONES, [1.0; 4]);
        e.register_double(SEGMENT_DISTANCE, move |e, a| {
            e.mem.set_f32(a[4], 0.5);
            e.mem.set_f32(a[5], 0.5);
            Ret {
                st0: segments,
                ..Ret::default()
            }
        });
        e.register_double(POINT_TO_LINE_DISTANCE, move |_, _| Ret {
            st0: lines,
            ..Ret::default()
        });
        e.register_double(CHECK_POINT_INSIDE_TRIANGLE, move |e, a| {
            let point = vec_at(e, a[0]);
            Ret {
                eax: u32::from(point[..3] == inside),
                ..Ret::default()
            }
        });
        reports
    }
    fn install_heap(e: &mut Engine) -> HeapLog {
        let log: HeapLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        e.mem.set_u32(vtable + 0x0c, 0x0900_000c);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let allocations = Rc::clone(&log);
        e.register_double(0x0900_0004, move |e, a| {
            allocations.borrow_mut().push((4, a[1], 0));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let frees = Rc::clone(&log);
        e.register_double(0x0900_0008, move |e, a| {
            frees.borrow_mut().push((8, a[1], a[2]));
            e.mem.free(a[1]);
            Ret::default()
        });
        let array_allocations = Rc::clone(&log);
        e.register_double(0x0900_000c, move |e, a| {
            let bytes = e.mem.u32(a[1]);
            array_allocations.borrow_mut().push((0x0c, bytes, 0));
            Ret {
                eax: e.mem.alloc(bytes),
                ..Ret::default()
            }
        });
        let storage_frees = Rc::clone(&log);
        e.register_double(0x0900_0010, move |e, a| {
            storage_frees.borrow_mut().push((0x10, a[1], a[2]));
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE, array_reserve_double);
        e.register(ARRAY_GROW, array_grow_double);
        log
    }
    fn single_triangle_mesh(e: &mut Engine, positions: [[f32; 4]; 3]) -> (u32, u32) {
        let (mesh, _, triangles) = pooled_mesh(e, &positions, &[[0, 1, 2]]);
        (mesh, triangles[0])
    }
    type HeapLog = crate::Observations<(u32, u32, u32)>;
    fn array_grow_double(e: &mut Engine, a: &[u32]) -> Ret {
        let (array, element) = (a[1], a[2]);
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        let wanted = if capacity < 2 { 4 } else { capacity * 2 };
        array_reserve_double(e, &[a[0], array, wanted, element])
    }
    fn array_reserve_double(e: &mut Engine, a: &[u32]) -> Ret {
        let (array, wanted, element) = (a[1], a[2], a[3]);
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let capacity = e.mem.u32(array + 8);
        let storage = e.mem.alloc(wanted * element);
        for byte in 0..size * element {
            let value = e.mem.u8(old + byte);
            e.mem.set_u8(storage + byte, value);
        }
        if (capacity as i32) >= 0 {
            e.mem.free(old);
        }
        e.mem.set_u32(array, storage);
        e.mem.set_u32(array + 8, wanted);
        Ret::default()
    }
    fn install_reporter(e: &mut Engine, answer: u32) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let reports: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0900_0030);
        let reporter = e.mem.alloc(0x10);
        e.mem.set_u32(reporter, vtable);
        e.mem.set_u32(0x0126_8360, reporter);
        let log = Rc::clone(&reports);
        e.register_double(0x0900_0030, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        e.register(0x00cb_1600, |_, _| Ret::default());
        e.register(0x00cc_01c0, |_, _| Ret::default());
        e.register(0x00cc_00e0, |_, _| Ret::default());
        reports
    }
    fn install_vector_math(e: &mut Engine) {
        e.register(IS_NORMALIZED_3, |e, a| {
            let unit = (0..3).any(|lane| (e.mem.f32(a[0] + 4 * lane).abs() - 1.0).abs() < 1e-3);
            e.mem.set_u8(a[1], u8::from(unit));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(CRT_SQRT, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
            ..Ret::default()
        });
        e.register(MATH_ACOS, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])).acos(),
            ..Ret::default()
        });
        e.mem.set_f32(0x0101_7718, 3.0);
        e.mem.set_f32(0x0101_6248, 0.5);
        e.mem.set_f32(0x0101_41cc, 0.001);
    }
    fn pooled_mesh(
        e: &mut Engine,
        positions: &[[f32; 4]],
        corners: &[[usize; 3]],
    ) -> (u32, Vec<u32>, Vec<u32>) {
        let mesh = new_mesh(e);
        let source = e.mem.alloc(0x50);
        let vertices: Vec<u32> = positions
            .iter()
            .map(|position| {
                let vertex = e.call(0x00e2_4140, &args![mesh + 0x08, source]).u32();
                put_vec(e, vertex + 0x10, *position);
                vertex
            })
            .collect();
        let triangles: Vec<u32> = corners
            .iter()
            .map(|corner| {
                let triangle = e.call(0x00e2_41a0, &args![mesh + 0x20, source]).u32();
                for (slot, index) in corner.iter().enumerate() {
                    e.mem
                        .set_u32(triangle + 8 + 4 * slot as u32, vertices[*index]);
                }
                triangle
            })
            .collect();
        (mesh, vertices, triangles)
    }
    fn put_vec(e: &mut Engine, address: u32, value: [f32; 4]) {
        for (lane, word) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *word);
        }
    }
    fn vec_at(e: &Engine, address: u32) -> [f32; 4] {
        std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
    }
    fn new_mesh(e: &mut Engine) -> u32 {
        e.mem.alloc(0x260)
    }
    #[test]
    fn mesh_clip_triangles() {
        Diff::new(
            entry!(0x00e1_9d60, traversal_ops::hkgpmesh::mesh_clip_triangles(Ptr, u32, Ptr, u32, f32) -> u8),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let tolerance = 0.1f32;

                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                install_heap(e);
                let _reports = install_clip_doubles(e, 0.0, 10.0, [9.0; 3]);
                let (mesh_a, a) = single_triangle_mesh(
                    e,
                    [
                        [0.0, 0.0, 0.0, 1.0],
                        [2.0, 0.0, 0.0, 1.0],
                        [0.0, 2.0, 0.0, 1.0],
                    ],
                );
                let (mesh_b, b) = single_triangle_mesh(
                    e,
                    [
                        [1.0, -1.0, 0.0, 1.0],
                        [1.0, 1.0, 0.0, 1.0],
                        [5.0, 5.0, 5.0, 1.0],
                    ],
                );
                args![mesh_a, a, mesh_b, b, tolerance].to_vec()
            })
            .goes_by_address(&[0x00e1_91a0,0x00cb_1600,0x00cc_01c0,0x00cc_00e0]).run()
            .assert_same();
    }
}
