//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod weaponobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strip_transforms_ops;

    #[test]
    fn weapon_object_init() {
        Diff::new(entry!(
            0x00c8_92c0,
            strip_transforms_ops::weaponobject::weapon_object_init(u32, u32, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let object = e.mem.alloc(0x80);
            let collision = e.mem.alloc(64);
            let node = e.mem.alloc(80);
            let controller = e.mem.alloc(32);
            let table = e.mem.alloc(0xa0);
            e.mem.set_u32(collision + 8, node);
            e.mem.set_u32(controller, table);
            e.mem.set_u32(table + 0x98, 0x0300_0014);
            e.mem.set_u16(controller + 8, 16);
            e.register_double(0x00a5_c570, move |_, _| controller.into_ret());
            e.register_double(0x0065_3290, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c6_b980, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x0062_bc90, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c8_9050, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x0300_0014, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![object, 1u32, 2u32, 3u32, collision, 5u32].to_vec()
        })
        .goes_by_address(&[0x00c6_b980, 0x00c8_9050])
        .run()
        .assert_same();
    }
}

mod hkpackednitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strip_transforms_ops::layouts::HkPackedNiTriStripsData;
    use engine_typed::havok::{strip_transforms_ops, HAVOK};

    #[test]
    fn advance_strip_part() {
        Diff::new(entry!(
            0x00ca_35f5,
            strip_transforms_ops::hkpackednitristripsshape::advance_strip_part(
                Ptr<HkPackedNiTriStripsData>,
                u32,
                u32,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let data = e.mem.alloc(64);
            let parts = e.mem.alloc(48);
            let triangles = e.mem.alloc(32);
            e.mem.set_u32(data + 0x14, triangles);
            e.mem.set_u32(data + 0x24, parts);
            for i in 0..3 {
                e.mem.set_u32(parts + 4 + i * 12, 4);
            }
            e.mem.set_u16(triangles + 8, 12);
            args![data, 2u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_transform_strip_bounds {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{strip_transforms_ops, HAVOK};

    #[test]
    fn transform_strip_bounds() {
        Diff::new(entry!(
            0x00ca_4120,
            strip_transforms_ops::support_21_transform_strip_bounds::transform_strip_bounds(
                u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let shape = e.mem.alloc(0xb0);
            let matrix = e.mem.alloc(64);
            let entries = e.mem.alloc(8);
            let entry = e.mem.alloc(48);
            let vertices = e.mem.alloc(24);
            e.mem.set_u32(shape + 0xa0, 1);
            e.mem.set_u32(shape + 0x98, entries);
            e.mem.set_u32(entries, entry);
            e.mem.set_u32(entry + 32, vertices);
            e.mem.set_u16(entry + 8, 2);
            e.mem.set_f32(0x0126_82c8, 0.5);
            e.mem.set_f32(0x0104_da48, 1.0e20);
            e.mem.set_f32(0x0104_e148, -1.0e20);
            for i in 0..3 {
                e.mem.set_f32(matrix + i * 20, 1.0);
                e.mem.set_f32(shape + 0x80 + 4 * i, 2.0);
            }
            e.mem.set_f32(vertices, -3.0);
            e.mem.set_f32(vertices + 16, 4.0);
            args![shape, matrix].to_vec()
        })
        .run()
        .assert_same();
    }
}
