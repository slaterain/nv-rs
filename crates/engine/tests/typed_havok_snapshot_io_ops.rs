//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkphavoksnapshot {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::snapshot_io_ops;

    #[test]
    fn write_tag_file() {
        Diff::new(entry!(0x00cc_0b50, snapshot_io_ops::hkphavoksnapshot::write_tag_file(Ptr, u32, u32, u32, u8, u32, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let out = e.mem.alloc(4);
                e.mem.set_u32(out, 0x5555_5555);
                e.register_double(0x00d4_85a0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00cc_0ae0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![out, 0x10u32, 0x20u32, 0x30u32, 1u32, 0x99u32, 0u32].to_vec()
            })
            .goes_by_address(&[0x00d4_85a0,0x00cc_0ae0]).run()
            .assert_same();
    }

    #[test]
    fn hkp_havok_snapshot_save() {
        Diff::new(entry!(0x00cc_0d60, snapshot_io_ops::hkphavoksnapshot::hkp_havok_snapshot_save(Ptr, u32, u32, u32, u32, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let out = e.mem.alloc(4);
                e.mem.set_u32(out, 0x5555_5555);
                e.register_double(0x00d4_c220, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d4_c2d0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d4_c250, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00cc_0d30, |e, a| {
                    e.mem.set_u8(a[0], 1);
                    a[0].into_ret()
                });
                args![out, 0x7000u32, 0x11u32, 5u32, 0x22u32, 0x33u32].to_vec()
            })
            .goes_by_address(&[0x00d4_c220,0x00d4_c2d0,0x00cc_0d30,0x00d4_c250]).run()
            .assert_same();
    }
}
