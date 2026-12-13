//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpconvexlistagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_pairs_ops;

    #[test]
    fn process() {
        Diff::new(entry!(0x00d3_2cd0, convex_pairs_ops::hkpconvexlistagent3::process(Ptr, u32, Ptr, Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let arena = e.mem.alloc(0x8000);
                let cursor = e.mem.alloc(32);
                e.mem.set_u32(cursor, arena);
                e.register_double(0x00c8_5750, move |_, _| cursor.into_ret());
                let pair = e.mem.alloc(64);
                let agent = e.mem.alloc(64);
                let query = e.mem.alloc(256);
                let context = e.mem.alloc(0x3100);
                let body = e.mem.alloc(64);
                let owner = e.mem.alloc(128);
                e.mem.set_u32(body, owner);
                e.mem.set_u32(owner + 0x48, 3);
                e.mem.set_u32(pair + 4, body);
                e.mem.set_u16(agent + 12, 3);
                e.mem.set_f32(0x010c_eb6c, 100.0);
                e.register_double(0x00d3_3670, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00da_4aa0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![pair, 0u32, agent, query, context].to_vec()
            })
            .goes_by_address(&[0x00d3_3670,0x00c8_5750,0x00da_4aa0]).run()
            .assert_same();
    }
}

mod hkpmeshweldingutility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{convex_pairs_ops, HAVOK};

    #[test]
    fn hkp_mesh_welding_utility_compute_welding_info_multi_shape() {
        Diff::new(entry!(0x00dd_dcd0, convex_pairs_ops::hkpmeshweldingutility::hkp_mesh_welding_utility_compute_welding_info_multi_shape(Ptr, Ptr, u32, Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let collection = e.mem.alloc(64);
                let vt = e.mem.alloc(64);
                let container = e.mem.alloc(32);
                e.mem.set_u32(collection, vt);
                e.mem.set_u32(collection + 16, container);
                e.mem.set_u8(collection + 21, 2);
                e.mem.set_u32(vt + 44, 0x0200_0100);
                e.mem.set_u32(container + 8, 0x0200_0110);
                e.register_double(0x0200_0100, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x0200_0110, |_, _| Ret {
                    eax: u32::MAX,
                    ..Ret::default()
                });

                args![0u32, collection, 1u32, 0u32, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn default_welding_angle() {
        Diff::new(entry!(0x00dd_ed60, convex_pairs_ops::hkpmeshweldingutility::default_welding_angle(Ptr) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let records = e.mem.alloc(32);
                e.mem.set_f32(records, 2.5);
                args![records].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpconvexpenetrationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_pairs_ops;

    #[test]
    fn hk_calc_multi_penetration_depth() {
        Diff::new(entry!(0x00df_aba0, convex_pairs_ops::hkpconvexpenetrationutil::hk_calc_multi_penetration_depth(Ptr, Ptr, Ptr, i32, Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let arena = e.mem.alloc(0x8000);
                let cursor = e.mem.alloc(32);
                e.mem.set_u32(cursor, arena);
                e.register_double(0x00c8_5750, move |_, _| cursor.into_ret());
                let matrix = e.mem.alloc(64);
                for i in 0..4 {
                    e.mem.set_f32(matrix + i * 20, 1.0);
                }
                let reference = e.mem.alloc(32);
                e.mem.set_f32(reference + 16, 0.5);
                let shapes = e.mem.alloc(16);
                let outputs = e.mem.alloc(16);
                let shape = e.mem.alloc(32);
                e.mem.set_f32(shape + 16, 0.25);
                let output = e.mem.alloc(48);
                e.mem.set_u32(outputs, output);
                e.mem.set_u32(shapes, shape);
                let transform = e.mem.alloc(64);
                e.mem.set_u32(0x0101_41cc, 0x38d1_b717);
                e.mem.set_u32(0x010d_bb58, 0x322b_cc76);
                for i in 0..4 {
                    e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                }
                e.register_double(0x00df_9fe0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00df_af80, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00df_9b50, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00e2_d6c0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00df_9d90, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00df_9c90, |_, _| Ret {
                    eax: 1,
                    ..Ret::default()
                });

                args![matrix, reference, shapes, 1i32, transform, outputs].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00df_9fe0,0x00df_af80]).run()
            .assert_same();
    }
}
