//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkgeometryutility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::covariance_ops;

    #[test]
    fn get_mean_and_covariance() {
        Diff::new(entry!(
            0x00d5_c1a0,
            covariance_ops::hkgeometryutility::get_mean_and_covariance(u32, i32, u32, u32, u32, u8)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x100000);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f64(0x0102_e438, 9.0);
            e.mem.set_f64(0x0103_5710, 12.0);
            e.mem.set_f32(0x0106_c2e0, 1.0 / 3.0);
            let vt = e.mem.alloc(20);
            e.mem.set_u32(vt + 16, 0x0900_0010);
            let allocator = e.mem.alloc(4);
            e.mem.set_u32(allocator, vt);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 16, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x00c9_08c0, |e, a| {
                let data = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            e.register_double(0x0900_0010, |_, _| Ret::default());
            let vertices = e.mem.alloc(48);
            e.mem.set_f32(vertices + 16, 2.0);
            e.mem.set_f32(vertices + 36, 2.0);
            let covariance = e.mem.alloc(48);
            let mean = e.mem.alloc(16);
            args![vertices, 3i32, 16u32, covariance, mean, 0u32].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .run()
        .assert_same();
    }
}
