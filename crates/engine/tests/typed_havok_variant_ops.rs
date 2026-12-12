//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkphavoksnapshot {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{variant_ops, HAVOK};

    #[test]
    fn save_physics_data_snapshot() {
        Diff::new(entry!(0x00cc_0d30, variant_ops::hkphavoksnapshot::save_physics_data_snapshot(Ptr, u32, u32, u32, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let out = e.mem.alloc(4);
                e.register_double(0x00cc_0bc0, |e, a| {
                    e.mem.set_u32(a[0], a[2]);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                args![out, 0x8000u32, 0x9000u32, 1u32, 0xaaaau32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkplistshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::variant_ops::layouts::HkpListShape;
    use engine_typed::havok::{variant_ops, HAVOK};

    #[test]
    fn hkp_list_shape_recalc_aabb_extents() {
        Diff::new(entry!(
            0x00cf_5420,
            variant_ops::hkplistshape::hkp_list_shape_recalc_aabb_extents(Ptr<HkpListShape>)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x100);
            e.register_double(0x00cf_4fb0, |e, a| {
                e.mem.set_u32(a[1], 0x1234);
                e.mem.set_u32(a[0] + 0x30, 0x42);
                Ret::default()
            });
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconvexlistagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::variant_ops;

    #[test]
    fn warp_active_agent_time() {
        Diff::new(entry!(0x00d3_2b40, variant_ops::hkpconvexlistagent3::warp_active_agent_time(u32, Ptr, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let entry = e.mem.alloc(0x30);
                e.mem.set_u8(entry + 11, 0);
                e.register_double(0x00da_35f0, |_, _| Ret {
                    eax: 0xa000,
                    ..Ret::default()
                });

                args![0u32, entry, 1.5f32.to_bits(), 2.0f32.to_bits(), 0x8000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpconvexlistagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::variant_ops;

    #[test]
    fn hkp_convex_list_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d3_3b70,
            variant_ops::hkpconvexlistagent::hkp_convex_list_agent_get_closest_points(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register_double(0x00d3_39d0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![0x7000u32, 0x7100u32, 0x7200u32, 0x7300u32, 0x7400u32].to_vec()
        })
        .goes_by_address(&[0x00d3_39d0])
        .run()
        .assert_same();
    }
}

mod hkpmultirayconvexagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::variant_ops;

    #[test]
    fn reverse_penetration_bodies() {
        Diff::new(entry!(
            0x00d3_7860,
            variant_ops::hkpmultirayconvexagent::reverse_penetration_bodies(Ptr, Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register_double(0x00d3_74f0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![0x7000u32, 0x7100u32, 0x7200u32, 0x7300u32].to_vec()
        })
        .goes_by_address(&[0x00d3_74f0])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_closest_points() {
        Diff::new(entry!(0x00d3_7b90, variant_ops::hkpmultirayconvexagent::hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_closest_points(u32, Ptr, Ptr, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0104_d000, 0x1000);
                e.mem.set_u32(0x0104_da48, 0x7f7f_ffff);
                e.register_double(0x00d3_7010, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![0x6900u32, 0x7000u32, 0x7100u32, 0x7200u32, 0x7300u32].to_vec()
            })
            .goes_by_address(&[0x00d3_7010]).run()
            .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_penetrations() {
        Diff::new(entry!(0x00d3_7bd0, variant_ops::hkpmultirayconvexagent::hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_penetrations(u32, Ptr, Ptr, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register_double(0x00d3_7690, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![0x6900u32, 0x7000u32, 0x7100u32, 0x7200u32, 0x7300u32].to_vec()
            })
            .goes_by_address(&[0x00d3_7690]).run()
            .assert_same();
    }
}

mod hkdataobjectnative {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::variant_ops;
    use engine_typed::havok::variant_ops::layouts::{HkDataArrayNative, HkDataObjectNative};

    #[test]
    fn hk_data_array_native_as_object() {
        Diff::new(entry!(
            0x00db_c000,
            variant_ops::hkdataobjectnative::hk_data_array_native_as_object(
                Ptr<HkDataArrayNative>,
                u32,
            ) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let pair = e.mem.alloc(8);
            e.mem.set_u32(pair, 0x9100);
            e.mem.set_u32(pair + 4, 0x9200);
            e.register_double(0x00db_b260, |e, a| Ret {
                eax: e.mem.u32(a[1]),
                ..Ret::default()
            });
            let array = e.mem.alloc(0x2c);
            e.mem.set_u32(array + 12, 0x8000);
            e.mem.set_u32(array + 16, pair);
            e.mem.set_u32(array + 20, 1);
            e.mem.set_u32(array + 24, 8);
            e.mem.set_u32(array + 28, 28);
            args![array, 0u32].to_vec()
        })
        .goes_by_address(&[0x00db_b260])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_as_array() {
        Diff::new(entry!(
            0x00db_c150,
            variant_ops::hkdataobjectnative::hk_data_object_native_as_array(
                Ptr<HkDataObjectNative>,
                u32,
            ) -> Ptr<
                HkDataArrayNative,
            >
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 12, 0x7000);
            e.mem.set_u32(this + 16, 0x6000);
            e.mem.set_u32(this + 20, 0x8000);
            let member = e.mem.alloc(32);
            e.mem.set_u32(member, 0x9100);
            e.register_double(0x00d8_71a0, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(0x00d8_7370, move |_, _| Ret {
                eax: member,
                ..Ret::default()
            });
            e.mem.set_u8(member + 12, 0x1b);
            let header = e.mem.alloc(12);
            e.mem.set_u32(header + 4, 0x3000);
            e.mem.set_u32(header + 8, 3);
            e.register_double(0x00d8_7200, move |_, _| Ret {
                eax: header,
                ..Ret::default()
            });
            let vt = e.mem.alloc(8);
            e.mem.set_u32(vt + 4, 0x0900_0004);
            let allocator = e.mem.alloc(4);
            e.mem.set_u32(allocator, vt);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 16, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x0900_0004, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register_double(0x00db_bb90, |e, a| {
                e.mem.set_u32(a[0] + 16, a[2]);
                e.mem.set_u32(a[0] + 20, a[3]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            args![this, 0x1234u32].to_vec()
        })
        .goes_by_address(&[0x00d8_71a0, 0x00d8_7370, 0x00d8_7200, 0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_as_object() {
        Diff::new(entry!(
            0x00db_c4d0,
            variant_ops::hkdataobjectnative::hk_data_object_native_as_object(
                Ptr<HkDataObjectNative>,
                u32,
            ) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 12, 0x7000);
            e.mem.set_u32(this + 16, 0x6000);
            e.mem.set_u32(this + 20, 0x8000);
            let member = e.mem.alloc(32);
            e.mem.set_u32(member, 0x9100);
            e.register_double(0x00d8_71a0, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(0x00d8_7370, move |_, _| Ret {
                eax: member,
                ..Ret::default()
            });
            let pair = e.mem.alloc(8);
            e.mem.set_u32(pair, 0x9100);
            e.mem.set_u32(pair + 4, 0x9200);
            e.register_double(0x00db_b260, |e, a| Ret {
                eax: e.mem.u32(a[1]),
                ..Ret::default()
            });
            e.mem.set_u8(member + 12, 28);
            e.register_double(0x00d8_7360, move |_, _| Ret {
                eax: pair,
                ..Ret::default()
            });
            args![this, 0x1234u32].to_vec()
        })
        .goes_by_address(&[0x00d8_71a0, 0x00d8_7370, 0x00d8_7360, 0x00db_b260])
        .run()
        .assert_same();
    }
}
