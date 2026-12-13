//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpshapedisplaybuilder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_shapes_ops;

    #[test]
    fn hkp_shape_display_builder_build_shape_display() {
        Diff::new(entry!(0x00dd_fd10, display_shapes_ops::hkpshapedisplaybuilder::hkp_shape_display_builder_build_shape_display(Ptr, Ptr, Ptr, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let builder = e.mem.alloc(64);
                let shape = e.mem.alloc(96);
                let transform = e.mem.alloc(64);
                let out = e.mem.alloc(16);
                let data = e.mem.alloc(16);
                let router = e.mem.alloc(32);
                let heap = e.mem.alloc(8);
                let vt = e.mem.alloc(8);
                let block = e.mem.alloc(0x80);
                e.mem.set_u32(router + 16, heap);
                e.mem.set_u32(heap, vt);
                e.mem.set_u32(vt + 4, 0x0300_0014);
                e.mem.set_u32(out, data);
                e.mem.set_u32(out + 8, 4);
                e.mem.set_u32(shape + 12, 4);
                e.mem.set_f32(shape + 16, 0.5);
                for i in 0..3 {
                    e.mem.set_f32(shape + 32 + 4 * i, (i + 1) as f32);
                    e.mem.set_f32(transform + 20 * i, 1.0);
                }
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                e.register_double(0x0300_0014, move |_, _| block.into_ret());
                e.register_double(0x00de_1f50, |e, a| {
                    let x = e.mem.u32(a[1]);
                    e.mem.set_u32(a[0] + 0x50, x);
                    a[0].into_ret()
                });
                e.register_double(0x00c6_cd60, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![builder, shape, transform, out].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00de_1f50]).run()
            .assert_same();
    }
}

mod hkpconvexradiusbuilder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_shapes_ops;

    #[test]
    fn hkp_convex_radius_builder_build_shape_display() {
        Diff::new(entry!(0x00de_3520, display_shapes_ops::hkpconvexradiusbuilder::hkp_convex_radius_builder_build_shape_display(Ptr, Ptr, Ptr, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let builder = e.mem.alloc(64);
                let shape = e.mem.alloc(96);
                let transform = e.mem.alloc(64);
                let out = e.mem.alloc(16);
                let data = e.mem.alloc(16);
                let router = e.mem.alloc(32);
                let heap = e.mem.alloc(8);
                let vt = e.mem.alloc(8);
                let block = e.mem.alloc(0x80);
                e.mem.set_u32(router + 16, heap);
                e.mem.set_u32(heap, vt);
                e.mem.set_u32(vt + 4, 0x0300_0014);
                e.mem.set_u32(out, data);
                e.mem.set_u32(out + 8, 4);
                e.mem.set_u32(shape + 12, 4);
                e.mem.set_f32(shape + 16, 0.5);
                for i in 0..3 {
                    e.mem.set_f32(shape + 32 + 4 * i, (i + 1) as f32);
                    e.mem.set_f32(transform + 20 * i, 1.0);
                }
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                e.register_double(0x0300_0014, move |_, _| block.into_ret());
                e.register_double(0x00de_1f50, |e, a| {
                    let x = e.mem.u32(a[1]);
                    e.mem.set_u32(a[0] + 0x50, x);
                    a[0].into_ret()
                });
                e.register_double(0x00c6_cd60, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![builder, shape, transform, out].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00de_1f50]).run()
            .assert_same();
    }
}
