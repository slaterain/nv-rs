//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkswepttransformutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{manifold_ops, HAVOK};

    #[test]
    fn hk_swept_transform_util_lerp2_ha() {
        Diff::new(entry!(
            0x00cf_1710,
            manifold_ops::hkswepttransformutil::hk_swept_transform_util_lerp2_ha(
                Ptr, f32, f32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
            }
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f64(0x0109_24a8, 0.125);
            e.mem.set_f64(0x0101_de30, 0.75);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f64(0x0101_6ff0, 1.5);
            let swept = e.mem.alloc(0x60);
            let out = e.mem.alloc(0x40);
            e.mem.set_f32(swept + 0x1c, 1.0);
            e.mem.set_f32(swept + 0x10, 8.0);
            e.mem.set_f32(swept + 0x2c, 1.0);
            e.mem.set_f32(swept + 0x3c, 1.0);
            args![swept, 0.625f32, 0.125f32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn interpolate_by_fraction() {
        Diff::new(entry!(
            0x00cf_1920,
            manifold_ops::hkswepttransformutil::interpolate_by_fraction(Ptr, f32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
            }
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f64(0x0109_24a8, 0.125);
            e.mem.set_f64(0x0101_de30, 0.75);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f64(0x0101_6ff0, 1.5);
            let swept = e.mem.alloc(0x60);
            let out = e.mem.alloc(0x40);
            e.mem.set_f32(swept + 0x1c, 1.0);
            e.mem.set_f32(swept + 0x10, 8.0);
            e.mem.set_f32(swept + 0x2c, 1.0);
            e.mem.set_f32(swept + 0x3c, 1.0);
            args![swept, 0.25f32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkarraystreamwriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::manifold_ops;

    #[test]
    fn destructor() {
        Diff::new(entry!(
            0x00d4_6be0,
            manifold_ops::hkarraystreamwriter::destructor(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x40);
            let data = e.mem.alloc(16);
            e.mem.set_u32(this + 8, data);
            e.mem.set_u32(this + 12, 2);
            e.mem.set_u32(this + 16, 0x8000_0004);
            let router = e.mem.alloc(0x20);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x00d4_69e0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![this].to_vec()
        })
        .goes_by_address(&[0x00d4_69e0, 0x00c8_5750])
        .run()
        .assert_same();
    }
}

mod hkleakdetectallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{manifold_ops, HAVOK};

    #[test]
    fn hk_leak_detect_allocator_buf_free() {
        Diff::new(entry!(
            0x00d5_f2b0,
            manifold_ops::hkleakdetectallocator::hk_leak_detect_allocator_buf_free(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x200);
            let block = e.mem.alloc(64);
            e.register_double(0x00d5_f150, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![this, block, 64u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpbuildjacobianfromatoms {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{manifold_ops, HAVOK};

    #[test]
    fn begin_angular_motor() {
        Diff::new(entry!(
            0x00d6_cc80,
            manifold_ops::hkpbuildjacobianfromatoms::begin_angular_motor(Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
            }
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f64(0x010c_9300, 1.1920928955078125e-7);
            let info = e.mem.alloc(0x60);
            let record = e.mem.alloc(0x30);
            let axis = e.mem.alloc(16);
            let out = e.mem.alloc(4);
            e.mem.set_f32(axis, 1.0);
            for offset in [0x30, 0x34] {
                let body = e.mem.alloc(0x90);
                e.mem.set_u32(info + offset, body);
                e.mem.set_f32(body + 0x30, 2.0);
                for i in 0..3 {
                    e.mem.set_f32(body + 0x50 + i * 20, 1.0);
                }
            }
            args![info, record, axis, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk1d_angular_velocity_motor_begin_jacobian() {
        Diff::new(entry!(
            0x00d6_cd70,
            manifold_ops::hkpbuildjacobianfromatoms::hk1d_angular_velocity_motor_begin_jacobian(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
            }
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f64(0x010c_9300, 1.1920928955078125e-7);
            let info = e.mem.alloc(0x60);
            let record = e.mem.alloc(0x30);
            let axis = e.mem.alloc(16);
            let out = e.mem.alloc(4);
            e.mem.set_f32(axis, 1.0);
            for offset in [0x30, 0x34] {
                let body = e.mem.alloc(0x90);
                e.mem.set_u32(info + offset, body);
                e.mem.set_f32(body + 0x30, 2.0);
                for i in 0..3 {
                    e.mem.set_f32(body + 0x50 + i * 20, 1.0);
                }
            }
            args![axis, info, record, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn build_linear_bilateral_input() {
        Diff::new(entry!(
            0x00d6_d220,
            manifold_ops::hkpbuildjacobianfromatoms::build_linear_bilateral_input(
                Ptr, Ptr, u32, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let atom = e.mem.alloc(0x20);
            let bodies = e.mem.alloc(0x80);
            let other = e.mem.alloc(0x80);
            e.mem.set_u8(atom + 2, 1);
            e.mem.set_f32(atom + 4, 0.625);
            e.mem.set_f32(bodies + 0x14, 1.0);
            e.mem.set_f32(other + 0x30, 3.0);
            e.register_double(0x00dc_f880, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![atom, bodies, 11u32, other, 13u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn build_linear_limit_input() {
        Diff::new(entry!(
            0x00d6_d280,
            manifold_ops::hkpbuildjacobianfromatoms::build_linear_limit_input(
                Ptr, Ptr, u32, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let atom = e.mem.alloc(0x20);
            let bodies = e.mem.alloc(0x80);
            let other = e.mem.alloc(0x80);
            e.mem.set_u8(atom + 2, 1);
            e.mem.set_f32(atom + 4, 0.625);
            e.mem.set_f32(bodies + 0x14, 1.0);
            e.mem.set_f32(other + 0x30, 3.0);
            e.register_double(0x00dc_fa30, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![atom, bodies, 11u32, other, 13u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpgskmanifoldutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{manifold_ops, HAVOK};

    #[test]
    fn hkgsk_manifold_cleanup() {
        Diff::new(entry!(
            0x00da_d640,
            manifold_ops::hkpgskmanifoldutil::hkgsk_manifold_cleanup(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let manifold = e.mem.alloc(0x30);
            let owner = e.mem.alloc(8);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(owner, table);
            e.mem.set_u32(table + 0x14, 0x0900_0004);
            e.mem.set_u8(manifold + 2, 2);
            e.mem.set_u16(manifold + 6, 43);
            e.mem.set_u16(manifold + 14, 0xffff);
            e.register_double(0x0900_0004, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![manifold, owner, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn vertex_against_vertex() {
        Diff::new(entry!(0x00da_d6a0, manifold_ops::hkpgskmanifoldutil::vertex_against_vertex(Ptr, Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for i in 0..4 {
                    e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                    e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
                }
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                let simplex = e.mem.alloc(0x20);
                let base = e.mem.alloc(0x140);
                let out = e.mem.alloc(0x50);
                e.mem.set_u8(simplex, 1);
                e.mem.set_u8(simplex + 1, 1);
                e.mem.set_u8(simplex + 5, 16);
                e.mem.set_u8(simplex + 6, 32);
                e.mem.set_f32(base + 4, 0.25);
                e.mem.set_f32(base + 16, 1.0);
                e.mem.set_f32(base + 32, -1.0);
                e.mem.set_f32(base + 0x104, 1.0);
                e.mem.set_f32(base + 0x11c, 4.0);
                args![simplex, base, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn vertex_against_edge() {
        Diff::new(entry!(0x00da_d720, manifold_ops::hkpgskmanifoldutil::vertex_against_edge(Ptr, Ptr, Ptr) -> u64))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for i in 0..4 {
                    e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                    e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
                }
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                let simplex = e.mem.alloc(0x20);
                let base = e.mem.alloc(0x140);
                let out = e.mem.alloc(0x50);
                e.mem.set_u8(simplex, 1);
                e.mem.set_u8(simplex + 1, 1);
                e.mem.set_u8(simplex + 5, 16);
                e.mem.set_u8(simplex + 6, 32);
                e.mem.set_f32(base + 4, 0.25);
                e.mem.set_f32(base + 16, 1.0);
                e.mem.set_f32(base + 32, -1.0);
                e.mem.set_f32(base + 0x104, 1.0);
                e.mem.set_f32(base + 0x11c, 4.0);
                args![simplex, base, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn edge_against_vertex() {
        Diff::new(entry!(0x00da_d860, manifold_ops::hkpgskmanifoldutil::edge_against_vertex(Ptr, Ptr, Ptr) -> u64))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for i in 0..4 {
                    e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                    e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
                }
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                let simplex = e.mem.alloc(0x20);
                let base = e.mem.alloc(0x140);
                let out = e.mem.alloc(0x50);
                e.mem.set_u8(simplex, 1);
                e.mem.set_u8(simplex + 1, 1);
                e.mem.set_u8(simplex + 5, 16);
                e.mem.set_u8(simplex + 6, 32);
                e.mem.set_f32(base + 4, 0.25);
                e.mem.set_f32(base + 16, 1.0);
                e.mem.set_f32(base + 32, -1.0);
                e.mem.set_f32(base + 0x104, 1.0);
                e.mem.set_f32(base + 0x11c, 4.0);
                args![simplex, base, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn dispatch_simplex_by_vertex_counts() {
        Diff::new(entry!(0x00da_d990, manifold_ops::hkpgskmanifoldutil::dispatch_simplex_by_vertex_counts(Ptr, Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for i in 0..4 {
                    e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                    e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
                }
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                let simplex = e.mem.alloc(0x20);
                let base = e.mem.alloc(0x140);
                let out = e.mem.alloc(0x50);
                e.mem.set_u8(simplex, 1);
                e.mem.set_u8(simplex + 1, 1);
                e.mem.set_u8(simplex + 5, 16);
                e.mem.set_u8(simplex + 6, 32);
                e.mem.set_f32(base + 4, 0.25);
                e.mem.set_f32(base + 16, 1.0);
                e.mem.set_f32(base + 32, -1.0);
                e.mem.set_f32(base + 0x104, 1.0);
                e.mem.set_f32(base + 0x11c, 4.0);
                args![base, out, simplex].to_vec()
            })
            .run()
            .assert_same();
    }
}
