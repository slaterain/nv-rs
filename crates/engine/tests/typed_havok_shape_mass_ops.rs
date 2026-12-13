//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpinertiatensorcomputer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_mass_ops;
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
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    #[test]
    fn hkp_inertia_tensor_computer_compute_capsule_volume_mass_properties() {
        Diff::new(entry!(0x00ce_eca0, shape_mass_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_capsule_volume_mass_properties(Ptr, Ptr, f32, f32, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let router = e.mem.alloc(32);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                for (address, bits) in [
                    (0x0101_1d78, 0),
                    (0x0101_7718, 3.0f32.to_bits()),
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
                let ends = e.mem.alloc(32);
                e.mem.set_f32(ends + 8, -1.0);
                e.mem.set_f32(ends + 24, 1.0);
                let out = e.mem.alloc(0x50);
                args![ends, ends + 16, 1.0f32, 10.0f32, out].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00cd_4c70,0x00c7_f700,0x00ce_ba60,0x00ce_be80,0x00ce_d090]).run()
            .assert_same();
    }

    #[test]
    fn hkp_inertia_tensor_computer_compute_cylinder_volume_mass_properties() {
        Diff::new(entry!(0x00ce_f6d0, shape_mass_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_cylinder_volume_mass_properties(Ptr, Ptr, f32, f32, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let router = e.mem.alloc(32);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                for (address, bits) in [
                    (0x0101_1d78, 0),
                    (0x0101_7718, 3.0f32.to_bits()),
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
                let ends = e.mem.alloc(32);
                e.mem.set_f32(ends + 8, -1.0);
                e.mem.set_f32(ends + 24, 1.0);
                let out = e.mem.alloc(0x50);
                args![ends, ends + 16, 1.0f32, 10.0f32, out].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00cd_4c70,0x00ce_d090]).run()
            .assert_same();
    }

    #[test]
    fn compute_recursive_shape_volume_mass_properties() {
        Diff::new(entry!(0x00ce_ff00, shape_mass_ops::hkpinertiatensorcomputer::compute_recursive_shape_volume_mass_properties(Ptr, Ptr, f32, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let router = e.mem.alloc(32);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                for (address, bits) in [
                    (0x0101_1d78, 0),
                    (0x0101_7718, 3.0f32.to_bits()),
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
                let sphere = e.mem.alloc(0x80);
                e.mem.set_u32(sphere + 12, 1);
                e.mem.set_f32(sphere + 16, 2.0);
                let out = e.mem.alloc(0xa0);
                let transform = e.mem.alloc(64);
                for i in 0..3 {
                    e.mem.set_f32(transform + i * 20, 1.0);
                }
                e.mem.set_f32(transform + 56, 5.0);
                args![sphere, transform, 0.0f32, out].to_vec()
            })
            .goes_by_address(&[0x00ce_ba60,0x00ce_bfd0,0x00c8_5750,0x00cf_0820,0x00ce_d090]).run()
            .assert_same();
    }

    #[test]
    fn hkp_inertia_tensor_computer_compute_shape_volume_mass_properties() {
        Diff::new(entry!(0x00cf_0690, shape_mass_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_compute_shape_volume_mass_properties(Ptr, f32, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let router = e.mem.alloc(32);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                for (address, bits) in [
                    (0x0101_1d78, 0),
                    (0x0101_7718, 3.0f32.to_bits()),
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
                let sphere = e.mem.alloc(0x80);
                e.mem.set_u32(sphere + 12, 1);
                e.mem.set_f32(sphere + 16, 2.0);
                let out = e.mem.alloc(0xa0);
                args![sphere, 3.0f32, out].to_vec()
            })
            .goes_by_address(&[0x00ce_ff00,0x00ce_bfd0,0x00cf_0820]).run()
            .assert_same();
    }

    #[test]
    fn hkp_inertia_tensor_computer_set_shape_volume_mass_properties() {
        Diff::new(entry!(0x00cf_07a0, shape_mass_ops::hkpinertiatensorcomputer::hkp_inertia_tensor_computer_set_shape_volume_mass_properties(Ptr, f32, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let router = e.mem.alloc(32);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                for (address, bits) in [
                    (0x0101_1d78, 0),
                    (0x0101_7718, 3.0f32.to_bits()),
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
                let sphere = e.mem.alloc(0x80);
                e.mem.set_u32(sphere + 12, 1);
                e.mem.set_f32(sphere + 16, 2.0);
                let out = e.mem.alloc(0xa0);
                args![sphere, 3.0f32, out].to_vec()
            })
            .goes_by_address(&[0x00cf_0690]).run()
            .assert_same();
    }
}
