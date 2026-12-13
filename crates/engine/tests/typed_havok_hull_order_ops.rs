//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkgpconvexhull {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::hull_order_ops::layouts::HkgpConvexHullImpl;
    use engine_typed::havok::{hull_order_ops, HAVOK};

    #[test]
    fn sort_node_pointers() {
        Diff::new(entry!(
            0x00d7_a420,
            hull_order_ops::hkgpconvexhull::sort_node_pointers(u32, i32, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(0x0101_a6b0, -1.0);
            let data = e.mem.alloc(320);
            let centre = e.mem.alloc(16);
            for (i, k) in (0u32..).zip([4i32, -2, 7, 4, 0]) {
                let node = e.mem.alloc(64);
                e.mem.set_u32(data + i * 4, node);
                e.mem.set_u32(node + 56, k as u32);
            }
            args![data, 0i32, 4i32, centre].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sort_by_distance() {
        Diff::new(entry!(
            0x00d7_aaf0,
            hull_order_ops::hkgpconvexhull::sort_by_distance(u32, i32, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(0x0101_a6b0, -1.0);
            let data = e.mem.alloc(320);
            let centre = e.mem.alloc(16);
            for (i, k) in (0u32..).zip([4i32, -2, 7, 4, 0]) {
                e.mem.set_f32(data + i * 16, k as f32);
            }
            args![data, 0i32, 4i32, centre].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sort_grid_records() {
        Diff::new(entry!(
            0x00d7_af90,
            hull_order_ops::hkgpconvexhull::sort_grid_records(u32, i32, i32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(0x0101_a6b0, -1.0);
            let data = e.mem.alloc(320);
            let centre = e.mem.alloc(16);
            for (i, k) in (0u32..).zip([4i32, -2, 7, 4, 0]) {
                e.mem.set_u32(data + i * 64 + 32, k as u32);
                e.mem.set_u32(data + i * 64 + 36, i);
                e.mem.set_f32(data + i * 64 + 44, i as f32);
            }
            args![data, 0i32, 4i32, centre].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sort_weights() {
        Diff::new(entry!(
            0x00d7_b160,
            hull_order_ops::hkgpconvexhull::sort_weights(u32, i32, i32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(0x0101_a6b0, -1.0);
            let data = e.mem.alloc(320);
            let centre = e.mem.alloc(16);
            for (i, k) in (0u32..).zip([4i32, -2, 7, 4, 0]) {
                e.mem.set_u32(data + i * 12, i);
                e.mem.set_f32(data + i * 12 + 8, k as f32);
            }
            args![data, 0i32, 4i32, centre].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sort_scores() {
        Diff::new(entry!(
            0x00d7_b270,
            hull_order_ops::hkgpconvexhull::sort_scores(u32, i32, i32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(0x0101_a6b0, -1.0);
            let data = e.mem.alloc(320);
            let centre = e.mem.alloc(16);
            for (i, k) in (0u32..).zip([4i32, -2, 7, 4, 0]) {
                e.mem.set_u32(data + i * 8, i);
                e.mem.set_f32(data + i * 8 + 4, k as f32);
            }
            args![data, 0i32, 4i32, centre].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn contains_hull_point() {
        Diff::new(entry!(
            0x00d7_b330,
            hull_order_ops::hkgpconvexhull::contains_hull_point(
                Ptr<HkgpConvexHullImpl>,
                Ptr,
                u8,
                f32,
            ) -> bool
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let hull = e.mem.alloc(0x200);
            let point = e.mem.alloc(16);
            let planes = e.mem.alloc(32);
            e.mem.set_u8(hull + 0x1b5, 1);
            e.mem.set_u32(hull + 0x54, planes);
            e.mem.set_u32(hull + 0x58, 2);
            e.mem.set_f32(planes, -1.0);
            e.mem.set_f32(planes + 16, 1.0);
            e.mem.set_f32(point, 3.0);
            args![hull, point, 1u8, 0.5f32].to_vec()
        })
        .run()
        .assert_same();
    }
}
