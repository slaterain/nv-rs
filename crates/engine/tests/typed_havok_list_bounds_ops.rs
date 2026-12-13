//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkplistshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::list_bounds_ops::layouts::HkpListShape;
    use engine_typed::havok::{list_bounds_ops, HAVOK};

    #[test]
    fn merge_child_bounds() {
        Diff::new(entry!(
            0x00cf_4fb0,
            list_bounds_ops::hkplistshape::merge_child_bounds(Ptr<HkpListShape>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let list = e.mem.alloc(0x80);
            let children = e.mem.alloc(32);
            let table = e.mem.alloc(32);
            let out = e.mem.alloc(32);
            e.mem.set_u32(list + 0x18, children);
            e.mem.set_u32(list + 0x1c, 2);
            e.mem.set_u32(table + 0x1c, 0x0300_001c);
            for i in 0..2 {
                let child = e.mem.alloc(8);
                e.mem.set_u32(child, table);
                e.mem.set_f32(child + 4, 3.0 * i as f32);
                e.mem.set_u32(children + 16 * i, child);
            }
            for i in 0..4 {
                e.mem.set_f32(0x010c_71d0 + i * 4, 0.5);
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
            }
            e.mem.set_f32(0x010c_c3b0, 1.0e20);
            e.register_double(0x0300_001c, |e, a| {
                let v = e.mem.f32(a[0] + 4);
                let r = f32::from_bits(a[2]);
                for i in 0..4 {
                    e.mem.set_f32(a[3] + i * 4, v - r);
                    e.mem.set_f32(a[3] + 16 + i * 4, v + 1.0 + r);
                }
                Ret::default()
            });

            args![list, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_list_shape_get_aabb_impl() {
        Diff::new(entry!(
            0x00cf_5590,
            list_bounds_ops::hkplistshape::hkp_list_shape_get_aabb_impl(
                Ptr<HkpListShape>,
                Ptr,
                f32,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let list = e.mem.alloc(0x80);
            let children = e.mem.alloc(32);
            let table = e.mem.alloc(32);
            let out = e.mem.alloc(32);
            e.mem.set_u32(list + 0x18, children);
            e.mem.set_u32(list + 0x1c, 2);
            e.mem.set_u32(table + 0x1c, 0x0300_001c);
            for i in 0..2 {
                let child = e.mem.alloc(8);
                e.mem.set_u32(child, table);
                e.mem.set_f32(child + 4, 3.0 * i as f32);
                e.mem.set_u32(children + 16 * i, child);
            }
            for i in 0..4 {
                e.mem.set_f32(0x010c_71d0 + i * 4, 0.5);
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
            }
            e.mem.set_f32(0x010c_c3b0, 1.0e20);
            e.register_double(0x0300_001c, |e, a| {
                let v = e.mem.f32(a[0] + 4);
                let r = f32::from_bits(a[2]);
                for i in 0..4 {
                    e.mem.set_f32(a[3] + i * 4, v - r);
                    e.mem.set_f32(a[3] + 16 + i * 4, v + 1.0 + r);
                }
                Ret::default()
            });
            let transform = e.mem.alloc(64);
            args![list, transform, 0.25f32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
