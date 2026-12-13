//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkstructurelayout {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{class_layout_ops, HAVOK};

    #[test]
    fn compute_member_size() {
        Diff::new(entry!(0x00dc_1690, class_layout_ops::hkstructurelayout::compute_member_size(Ptr, Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let member = e.mem.alloc(32);
                e.mem.set_u8(member + 13, 0x14);
                let rules = e.mem.alloc(4);
                e.mem.set_u8(rules, 8);
                e.register_double(0x00d8_6940, |_, _| Ret {
                    eax: 3,
                    ..Ret::default()
                });

                args![member, rules, 0x13u32].to_vec()
            })
            .goes_by_address(&[0x00d8_6940]).run()
            .assert_same();
    }

    #[test]
    fn get_layout_alignment() {
        Diff::new(entry!(0x00dc_1850, class_layout_ops::hkstructurelayout::get_layout_alignment(Ptr, u32, i32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let member = e.mem.alloc(32);
                e.mem.set_u8(member + 13, 0x14);
                e.mem.set_u16(member + 14, 0x100);
                args![member, 0x13u32, 8i32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn retarget_class_inplace() {
        Diff::new(entry!(
            0x00dc_1960,
            class_layout_ops::hkstructurelayout::retarget_class_inplace(Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let class = e.mem.alloc(96);
            let rules = e.mem.alloc(4);
            let map = e.mem.alloc(32);
            let router = e.mem.alloc(32);
            let data = e.mem.alloc(4);
            e.mem.set_u8(rules, 8);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(0x00d1_0710, move |e, args| {
                e.mem.set_u32(data, class);
                e.mem.set_u32(args[0], data);
                e.mem.set_u32(args[0] + 4, 1);
                Ret::default()
            });
            e.register_double(0x00cb_1870, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00d4_6d50, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00d4_6e20, |_, _| Ret {
                eax: 2,
                ..Ret::default()
            });
            e.register_double(0x00d4_6f70, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00d4_70d0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00d4_70e0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![class, rules, map, 0u32].to_vec()
        })
        .goes_by_address(&[
            0x00c8_5750,
            0x00cb_1870,
            0x00d1_0710,
            0x00d4_6d50,
            0x00d4_6e20,
            0x00d4_6f70,
            0x00d4_70d0,
            0x00d4_70e0,
        ])
        .run()
        .assert_same();
    }
}
