//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkvector4 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{map_storage_ops, HAVOK};

    #[test]
    fn hk_vector4_is_normalized3() {
        Diff::new(entry!(0x00c7_f520, map_storage_ops::hkvector4::hk_vector4_is_normalized3(Ptr, Ptr, f32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0101_2000, 0x1000);
                e.mem.set_f64(0x0101_2070, 1.0);
                let v = e.mem.alloc(16);
                let out = e.mem.alloc(4);
                for (i, x) in (0u32..).zip([0.6f32, 0.8, 0.0, 2.0]) {
                    e.mem.set_f32(v + i * 4, x);
                }
                args![v, out, 0.01f32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn check_unit_vector() {
        Diff::new(entry!(0x00c7_f5b0, map_storage_ops::hkvector4::check_unit_vector(Ptr, Ptr, f32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0101_2000, 0x1000);
                e.mem.set_f64(0x0101_2070, 1.0);
                let v = e.mem.alloc(16);
                let out = e.mem.alloc(4);
                for (i, x) in (0u32..).zip([0.5f32, 0.5, 0.5, 0.5]) {
                    e.mem.set_f32(v + i * 4, x);
                }
                args![v, out, 0.01f32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkmap {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::map_storage_ops::layouts::HkMapBase;
    use engine_typed::havok::{map_storage_ops, HAVOK};

    #[test]
    fn hk_map_base_u32_insert() {
        Diff::new(entry!(
            0x00cb_1870,
            map_storage_ops::hkmap::hk_map_base_u32_insert(Ptr<HkMapBase>, Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let map = e.mem.alloc(12);
            let slots = e.mem.alloc(128);
            e.mem.set_u32(map, slots);
            e.mem.set_u32(map + 4, 0x8000_0001);
            e.mem.set_u32(map + 8, 7);
            for i in 0..32u32 {
                e.mem.set_u32(slots + 4 * i, u32::MAX);
            }
            e.mem.set_u32(slots, 1);
            e.mem.set_u32(slots + 4, 0x1234);
            let allocator = e.mem.alloc(4);
            let table = e.mem.alloc(16);
            e.mem.set_u32(allocator, table);
            e.mem.set_u32(table + 4, 0x0800_0010);
            e.register_double(0x0800_0010, |e, a| e.mem.alloc(a[1]).into_ret());
            args![map, allocator, 2u32, 0x3456u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_resize_table() {
        Diff::new(entry!(
            0x00cb_1ac0,
            map_storage_ops::hkmap::hk_map_base_u32_resize_table(Ptr<HkMapBase>, Ptr, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let map = e.mem.alloc(12);
            let slots = e.mem.alloc(128);
            e.mem.set_u32(map, slots);
            e.mem.set_u32(map + 4, 0x8000_0001);
            e.mem.set_u32(map + 8, 7);
            for i in 0..32u32 {
                e.mem.set_u32(slots + 4 * i, u32::MAX);
            }
            e.mem.set_u32(slots, 1);
            e.mem.set_u32(slots + 4, 0x1234);
            let allocator = e.mem.alloc(4);
            let table = e.mem.alloc(16);
            e.mem.set_u32(allocator, table);
            e.mem.set_u32(table + 4, 0x0800_0010);
            e.register_double(0x0800_0010, |e, a| e.mem.alloc(a[1]).into_ret());
            args![map, allocator, 16i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_find_key() {
        Diff::new(entry!(
            0x00cb_1c60,
            map_storage_ops::hkmap::hk_map_base_find_key(Ptr<HkMapBase>, u32, u32) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let map = e.mem.alloc(12);
            let slots = e.mem.alloc(128);
            e.mem.set_u32(map, slots);
            e.mem.set_u32(map + 4, 0x8000_0001);
            e.mem.set_u32(map + 8, 7);
            for i in 0..32u32 {
                e.mem.set_u32(slots + 4 * i, u32::MAX);
            }
            e.mem.set_u32(slots, 1);
            e.mem.set_u32(slots + 4, 0x1234);
            args![map, 1u32, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
