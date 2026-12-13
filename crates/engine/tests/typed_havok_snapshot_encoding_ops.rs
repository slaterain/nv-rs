//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkphavoksnapshot {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::snapshot_encoding_ops;

    #[test]
    fn hkp_havok_snapshot_save_under_root_level() {
        Diff::new(entry!(0x00cc_0bc0, snapshot_encoding_ops::hkphavoksnapshot::hkp_havok_snapshot_save_under_root_level(Ptr, u32, u32, u32, u32, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let router = e.mem.alloc(32);
                let data = e.mem.alloc(12);
                let out = e.mem.alloc(4);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                e.register_double(0x00c9_0940, move |e, a| {
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, 0x8000_0001);
                    Ret::default()
                });
                e.register_double(0x00cc_0b50, |e, a| {
                    e.mem.set_u8(a[0], 1);
                    a[0].into_ret()
                });
                e.register_double(0x00cb_0a60, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00cb_0c00, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00cb_0c10, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d4_6d40, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d4_7770, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d4_77a0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![out, 0x1111u32, 0x2222u32, 3u32, 1u32, 0u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00c9_0940,0x00d4_6d40,0x00d4_7770,0x00d4_77a0,0x00cc_0b50,0x00cb_0c00]).run()
            .assert_same();
    }
}

mod support_116_pack_nibbles {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{snapshot_encoding_ops, HAVOK};

    #[test]
    fn pack_nibbles() {
        Diff::new(entry!(
            0x00e5_20b0,
            snapshot_encoding_ops::support_116_pack_nibbles::pack_nibbles(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let values = e.mem.alloc(16);
            let out = e.mem.alloc(4);
            e.mem.set_f32(values, 0.25);
            e.mem.set_f32(values + 4, -0.75);
            e.mem.set_f32(values + 8, 0.125);
            e.mem.set_f32(values + 12, 0.5);
            e.mem.set_f64(0x010a_5798, -7.0);
            args![values, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pack_quaternion() {
        Diff::new(entry!(
            0x00e5_2190,
            snapshot_encoding_ops::support_116_pack_nibbles::pack_quaternion(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let values = e.mem.alloc(16);
            let out = e.mem.alloc(4);
            e.mem.set_f32(values, 0.25);
            e.mem.set_f32(values + 4, -0.75);
            e.mem.set_f32(values + 8, 0.125);
            e.mem.set_f32(values + 12, 0.5);
            e.mem.set_u32(0x0126_ef8c, 1);
            e.mem.set_f32(0x0126_ef88, 63.0);
            for i in 0..4 {
                e.mem.set_u32(0x0101_7d10 + i * 4, 0x7fff_ffff);
            }
            args![values, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
