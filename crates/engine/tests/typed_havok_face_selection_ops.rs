//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkgeometryprocessing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::{face_selection_ops, HAVOK};

    #[test]
    fn square_to_direction() {
        Diff::new(entry!(
            0x00de_9650,
            face_selection_ops::hkgeometryprocessing::square_to_direction(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let input = e.mem.alloc(8);
            let out = e.mem.alloc(16);
            e.mem.set_f64(0x0101_1590, 2.0);
            e.mem.set_f64(0x0102_1928, 3.0);
            e.mem
                .set_f64(0x0103_0f38, f64::from_bits(0x3ff9_21fb_6000_0000));
            e.mem.set_f32(0x0101_2054, -1.0);
            e.mem.set_f32(
                input,
                [0.125, 0.375, 0.5, 0.625, 0.875][case.word(0) as usize],
            );
            e.mem.set_f32(
                input + 4,
                [0.125, 0.375, 0.5, 0.625, 0.875][case.word(1) as usize],
            );
            for (address, function) in [
                (0x00ec_6040, f64::sqrt as fn(f64) -> f64),
                (0x00ec_9f70, f64::cos),
                (0x00ec_a0a0, f64::sin),
            ] {
                e.register_double(address, move |_, a| Ret {
                    st0: function(f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32))),
                    ..Ret::default()
                });
            }
            args![input, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn direction_to_square() {
        Diff::new(entry!(
            0x00de_98c0,
            face_selection_ops::hkgeometryprocessing::direction_to_square(u32, u32)
        ))
        .goes_by_address(&[0x00cb_ff80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let input = e.mem.alloc(16);
            let out = e.mem.alloc(16);
            let divisor = f64::from_bits(0x4009_21fb_6000_0000);
            e.mem.set_f64(0x0101_ff40, divisor);
            e.mem.set_f64(0x0101_2070, 1.0);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f64(0x0101_1590, 2.0);
            e.mem.set_f32(0x0101_2054, -1.0);
            e.mem.set_f32(input, 0.3);
            e.mem.set_f32(input + 4, 0.4);
            e.mem
                .set_f32(input + 8, [-0.75, 0.36][case.word(0) as usize]);
            let fraction = [0.25, 0.75, -0.25, -0.75][case.word(1) as usize];
            e.register_double(0x00cb_ff80, move |_, _| Ret {
                st0: fraction * divisor,
                ..Ret::default()
            });
            e.register_double(0x00ec_6040, |_, a| Ret {
                st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
                ..Ret::default()
            });
            args![input, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_geometry_processing_squared_distance_from_point_to_triangle() {
        Diff::new(entry!(0x00de_9f10, face_selection_ops::hkgeometryprocessing::hk_geometry_processing_squared_distance_from_point_to_triangle(u32, u32, u32, u32, u32, u32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[Input::Of(&[0,1])]).setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                e.mem.set_f32(0x0101_2068, 1.0);
                e.mem.set_f32(0x0101_2054, -1.0);
                e.mem.set_f32(0x0104_da4c, 1e-6);
                let a = e.mem.alloc(16);
                let b = e.mem.alloc(16);
                let c = e.mem.alloc(16);
                let point = e.mem.alloc(16);
                let out = e.mem.alloc(16);
                let bary = e.mem.alloc(16);
                e.mem.set_f32(b, 4.0);
                e.mem.set_f32(c + 4, 4.0);
                e.mem.set_f32(point, 1.0);
                e.mem.set_f32(point + 4, 1.0);
                e.mem.set_f32(point + 8, [-3.0,3.0][case.word(0) as usize]);
                args![point, a, b, c, out, bary].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn segment_distance() {
        Diff::new(entry!(0x00de_a450, face_selection_ops::hkgeometryprocessing::segment_distance(u32, u32, u32, u32, u32, u32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[Input::Of(&[0,1,2]),Input::Of(&[0,1,2])]).setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x0104_da4c, 1e-6);
                e.mem.set_f32(0x0104_da48, 1e30);
                let a = e.mem.alloc(16);
                let b = e.mem.alloc(16);
                let c = e.mem.alloc(16);
                let d = e.mem.alloc(16);
                let along_ab = e.mem.alloc(4);
                let along_cd = e.mem.alloc(4);
                e.mem.set_f32(b, 2.0);
                for v in [c, d] {
                    e.mem.set_f32(v, [-3.0,1.0,5.0][case.word(0) as usize]);
                    e.mem.set_f32(v + 4, 1.0);
                }
                e.mem.set_f32(c + 8, [-3.0,-1.0,1.0][case.word(1) as usize]);
                e.mem.set_f32(d + 8, [-1.0,1.0,3.0][case.word(1) as usize]);
                args![a, b, c, d, along_ab, along_cd].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkgsk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::{face_selection_ops, HAVOK};

    #[test]
    fn find_closest_triangle_ov2() {
        Diff::new(entry!(0x00e4_b810, face_selection_ops::hkgsk::find_closest_triangle_ov2(u32, u32, f32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[Input::Of(&[0,1,2]),Input::Of(&[0,1,2])]).setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                for i in 0..4 {
                    e.mem.set_u32(0x0101_7d10 + 4 * i, 0x7fff_ffff);
                }
                e.mem.set_f32(0x0104_da48, f32::MAX);
                e.mem.set_f32(0x010c_6090, 0.000001);
                e.mem.set_f64(0x0102_90f8, f64::from(1.1f32));
                e.mem.set_f32(0x0101_2054, -1.0);
                let t = e.mem.alloc(64);
                for i in 0..3 {
                    e.mem.set_f32(t + 16 + 20 * i, 1.0);
                }
                let point = e.mem.alloc(16);
                e.mem.set_f32(point, [-1.0,0.0,1.0][case.word(0) as usize]);
                e.mem.set_f32(point + 4, [-1.0,0.0,1.0][case.word(1) as usize]);
                e.mem.set_f32(point + 8, 1.0);
                args![point, t, 1.0f32].to_vec()
            })
            .run()
            .assert_same();
    }
}
