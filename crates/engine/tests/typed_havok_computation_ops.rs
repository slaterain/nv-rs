//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkmathtypes {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{computation_ops, HAVOK};

    #[test]
    fn hk_math_hk_floor_to_int() {
        Diff::new(
            entry!(0x00cb_fe20, computation_ops::hkmathtypes::hk_math_hk_floor_to_int(f32) -> i32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|_, _| args![-3.75f32].to_vec())
        .run()
        .assert_same();
    }

    #[test]
    fn hk_math_hk_float_to_int() {
        Diff::new(
            entry!(0x00cb_fef0, computation_ops::hkmathtypes::hk_math_hk_float_to_int(f32) -> i32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|_, _| args![-3.75f32].to_vec())
        .run()
        .assert_same();
    }

    #[test]
    fn hk_math_atan2f_approximation() {
        Diff::new(entry!(0x00cb_ff80, computation_ops::hkmathtypes::hk_math_atan2f_approximation(f32, f32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(0x0103_0f38, 100.0f64);
                e.set_global(0x0101_ff40, 1000.0f64);
                args![-1.0f32, -2.0f32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpworldagentutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::computation_ops;

    #[test]
    fn hkp_world_agent_util_remove_agent() {
        Diff::new(entry!(0x00cc_10b0, computation_ops::hkpworldagentutil::hkp_world_agent_util_remove_agent(Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let entry = e.mem.alloc(0x20);
                let manager = e.mem.alloc(8);
                let table = e.mem.alloc(0x30);
                e.mem.set_u32(entry + 8, manager);
                e.mem.set_u32(manager, table);
                e.mem.set_u32(table + 0x24, 0x0900_0004);
                let island = e.mem.alloc(0x100);
                let holder = e.mem.alloc(0x90);
                e.mem.set_u32(island + 0x18, holder);
                e.mem.set_u32(holder + 0x80, 0x1111);
                e.mem.set_u8(island + 0x25, 0xfe);
                for k in [0x10, 0x14] {
                    let owner = e.mem.alloc(0x100);
                    e.mem.set_u32(entry + k, owner + 32);
                    e.mem.set_u8(owner + 48, 0xe0);
                    e.mem.set_u32(owner + 0xcc, island);
                }
                e.register_double(0x0900_0004, |_, _| Ret {
                    eax: 0xa5,
                    ..Ret::default()
                });
                e.register_double(0x00cf_ea30, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![entry].to_vec()
            })
            .goes_by_address(&[0x00cf_ea30]).run()
            .assert_same();
    }
}

mod hksolverallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{computation_ops, HAVOK};

    #[test]
    fn hk_solver_allocator_buf_free() {
        Diff::new(entry!(
            0x00d5_eb10,
            computation_ops::hksolverallocator::hk_solver_allocator_buf_free(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x180);
            let block = e.mem.alloc(80);
            e.mem.set_u32(this + 12, block + 80);
            e.mem.set_u32(this + 0x10, 2);
            let free = e.mem.alloc(8);
            e.mem.set_u32(this + 0x18, free);
            e.mem.set_u32(this + 0x1c, 1);
            e.mem.set_u32(free, block);
            e.mem.set_u32(free + 4, 32);
            e.register_double(0x00fd_f05c, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00fd_f100, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![this, block + 32, 48u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconstraintdatacloningutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::computation_ops;

    #[test]
    fn assign_extended_atoms() {
        Diff::new(entry!(0x00d8_5ba0, computation_ops::hkpconstraintdatacloningutil::assign_extended_atoms(Ptr, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let dest = e.mem.alloc(0x130);
                let source = e.mem.alloc(0x130);
                for i in 0..76 {
                    e.mem.set_u32(source + 4 * i, i + 1);
                }
                e.register_double(0x00d8_5300, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![dest, source].to_vec()
            })
            .goes_by_address(&[0x00d8_5300]).run()
            .assert_same();
    }
}

mod hkgeometryprocessing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{computation_ops, HAVOK};

    #[test]
    fn project_onto_segment() {
        Diff::new(entry!(0x00de_9e10, computation_ops::hkgeometryprocessing::project_onto_segment(u32, u32, u32, u32, u32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x0101_2054, -1.0);
                let p = e.mem.alloc(16);
                let _a = e.mem.alloc(16);
                let b = e.mem.alloc(16);
                let c = e.mem.alloc(16);
                e.mem.set_f32(b, 2.0);
                e.mem.set_f32(c + 4, 2.0);
                e.mem.set_f32(p, 0.5);
                e.mem.set_f32(p + 4, 0.5);
                let out = e.mem.alloc(16);
                let fraction = e.mem.alloc(4);
                args![p, b, c, out, fraction].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_geometry_processing_check_point_inside_triangle() {
        Diff::new(entry!(0x00de_a6b0, computation_ops::hkgeometryprocessing::hk_geometry_processing_check_point_inside_triangle(u32, u32, u32, u32, f32) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x0101_2054, -1.0);
                let p = e.mem.alloc(16);
                let a = e.mem.alloc(16);
                let b = e.mem.alloc(16);
                let c = e.mem.alloc(16);
                e.mem.set_f32(b, 2.0);
                e.mem.set_f32(c + 4, 2.0);
                e.mem.set_f32(p, 0.5);
                e.mem.set_f32(p + 4, 0.5);
                args![p, a, b, c, 0.0f32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkplinearparametriccurve {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::computation_ops;
    use engine_typed::havok::computation_ops::layouts::HkpLinearParametricCurve;
    #[test]
    fn append_point_and_accumulated_distance() {
        Diff::new(entry!(
            0x00e4_7e80,
            computation_ops::hkplinearparametriccurve::append_point_and_accumulated_distance(
                Ptr<HkpLinearParametricCurve>,
                Ptr,
            )
                -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let curve = e.mem.alloc(0x40);
            let points = e.mem.alloc(0x20);
            let distances = e.mem.alloc(8);
            let router = e.mem.alloc(0x20);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for (offset, data) in [(0x20, points), (0x2c, distances)] {
                e.mem.set_u32(curve + offset, data);
                e.mem.set_u32(curve + offset + 4, 1);
                e.mem.set_u32(curve + offset + 8, 2);
            }
            e.mem.set_f32(distances, 2.0);
            let point = e.mem.alloc(16);
            e.mem.set_f32(point, 3.0);
            e.mem.set_f32(point + 4, 4.0);
            args![curve, point].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}
