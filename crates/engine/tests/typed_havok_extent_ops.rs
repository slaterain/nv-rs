//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkgeometryutility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{extent_ops, HAVOK};

    #[test]
    fn near_unit_coordinate() {
        Diff::new(entry!(0x00d5_ad90, extent_ops::hkgeometryutility::near_unit_coordinate(u32, f32) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x100000);
                e.mem.set_f64(0x0101_2070, 1.0);
                e.mem.set_f64(0x0101_1588, 0.5);
                let v = e.mem.alloc(16);
                e.mem.set_f32(v, 0.5);
                e.mem.set_f32(v + 4, -1.0);
                e.mem.set_f32(v + 8, 0.25);
                args![v, 0.001f32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn oriented_half_volume() {
        Diff::new(entry!(0x00d5_b0c0, extent_ops::hkgeometryutility::oriented_half_volume(u32, u32, u32, u32) -> f32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x100000);
                e.mem.set_f64(0x0101_2070, 1.0);
                e.mem.set_f64(0x0101_1588, 0.5);
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                e.mem.set_f32(0x0101_2054, -1.0);
                let rows = e.mem.alloc(32);
                e.mem.set_f32(rows, 0.8);
                e.mem.set_f32(rows + 4, 0.6);
                e.mem.set_f32(rows + 16, -0.6);
                e.mem.set_f32(rows + 20, 0.8);
                let points = e.mem.alloc(64);
                e.mem.set_f32(points + 16, 2.0);
                e.mem.set_f32(points + 36, 3.0);
                e.mem.set_f32(points + 56, 4.0);
                e.register_double(0x00d5_ae60, |e, a| {
                    let v = e.mem.f32(a[1]);
                    e.mem.set_f32(a[4], 1.0 + v);
                    e.mem.set_f32(a[4] + 4, 2.0);
                    e.mem.set_f32(a[4] + 8, 3.0);
                    Ret::default()
                });
                args![rows, 16u32, points, 4u32].to_vec()
            })
            .goes_by_address(&[0x00d5_ae60]).run()
            .assert_same();
    }

    #[test]
    fn volume_gradient() {
        Diff::new(entry!(
            0x00d5_b2a0,
            extent_ops::hkgeometryutility::volume_gradient(u32, u32, u32, u32, f32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x100000);
            e.mem.set_f64(0x0101_2070, 1.0);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_2054, -1.0);
            let rows = e.mem.alloc(32);
            e.mem.set_f32(rows, 0.8);
            e.mem.set_f32(rows + 4, 0.6);
            e.mem.set_f32(rows + 16, -0.6);
            e.mem.set_f32(rows + 20, 0.8);
            let points = e.mem.alloc(64);
            e.mem.set_f32(points + 16, 2.0);
            e.mem.set_f32(points + 36, 3.0);
            e.mem.set_f32(points + 56, 4.0);
            e.register_double(0x00d5_ae60, |e, a| {
                let v = e.mem.f32(a[1]);
                e.mem.set_f32(a[4], 1.0 + v);
                e.mem.set_f32(a[4] + 4, 2.0);
                e.mem.set_f32(a[4] + 8, 3.0);
                Ret::default()
            });
            let gradient = e.mem.alloc(32);
            e.register_double(0x00ec_6040, |_, a| {
                let mut n = 0;
                Ret {
                    st0: f64::take(a, &mut n).sqrt(),
                    ..Ret::default()
                }
            });
            args![rows, points, 4u32, 16u32, 0.0001f32, gradient].to_vec()
        })
        .goes_by_address(&[0x00d5_b0c0])
        .run()
        .assert_same();
    }

    #[test]
    fn four_point_circumsphere() {
        Diff::new(entry!(
            0x00d5_bce0,
            extent_ops::hkgeometryutility::four_point_circumsphere(u32, u32, u32, u32, u32, f32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x100000);
            e.mem.set_f64(0x0101_2070, 1.0);
            e.mem.set_f64(0x0101_1588, 0.5);
            let a = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            let c = e.mem.alloc(16);
            let d = e.mem.alloc(16);
            e.mem.set_f32(b, 2.0);
            e.mem.set_f32(c + 4, 2.0);
            e.mem.set_f32(d + 8, 2.0);
            let out = e.mem.alloc(16);
            args![out, a, b, c, d, 0.25f32].to_vec()
        })
        .run()
        .assert_same();
    }
}
