//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkadetectragdollpenetration {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_contacts_ops;

    #[test]
    fn hka_detect_ragdoll_penetration_detect_penetration() {
        Diff::new(entry!(0x00d1_fb00, animation_contacts_ops::hkadetectragdollpenetration::hka_detect_ragdoll_penetration_detect_penetration(Ptr, Ptr, Ptr, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x0104_da48, 1.0e20);
                e.mem.set_f32(0x0104_e148, -1.0e20);
                let detector = e.mem.alloc(48);
                let found = e.mem.alloc(4);
                let pose = e.mem.alloc(48);
                let hits = e.mem.alloc(16);
                let skeleton = e.mem.alloc(32);
                let parents = e.mem.alloc(8);
                let states = e.mem.alloc(8);
                let flags = e.mem.alloc(8);
                let vectors = e.mem.alloc(96);
                let caster = e.mem.alloc(8);
                let table = e.mem.alloc(8);
                e.mem.set_u32(caster, table);
                e.mem.set_u32(table + 4, 0x0300_0014);
                e.mem.set_u32(detector + 12, caster);
                e.mem.set_u32(detector + 8, skeleton);
                e.mem.set_u32(skeleton + 12, parents);
                e.mem.set_u32(detector + 20, 2);
                e.mem.set_u32(detector + 24, states);
                e.mem.set_u32(detector + 28, 2);
                e.mem.set_u32(states, 1);
                e.mem.set_u32(pose + 16, vectors);
                e.mem.set_f32(vectors + 48, 5.0);
                e.mem.set_u32(pose + 28, flags);
                e.mem.set_u32(hits + 4, 1);
                e.mem.set_u8(found, 1);
                e.register_double(0x00da_0b30, |e, a| {
                    e.mem.set_u8(a[1], 1);
                    a[1].into_ret()
                });
                e.register_double(0x0300_0014, |e, a| {
                    e.mem.set_u8(a[1], 0);
                    Ret::default()
                });
                e.register_double(0x00cf_24a0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![detector, found, pose, hits].to_vec()
            })
            .goes_by_address(&[0x00da_0b30,0x00cf_24a0]).run()
            .assert_same();
    }
}

mod hkafootstepanalysisinfo {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_contacts_ops;

    #[test]
    fn append_footstep_analysis() {
        Diff::new(entry!(0x00e4_0ec0, animation_contacts_ops::hkafootstepanalysisinfo::append_footstep_analysis(Ptr, u32, f32, f32, f32, u32, u32, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let owner = e.mem.alloc(32);
                let data = e.mem.alloc(16);
                e.mem.set_u32(owner + 8, data);
                e.mem.set_u32(owner + 16, 4);
                let router = e.mem.alloc(32);
                let heap = e.mem.alloc(8);
                let table = e.mem.alloc(8);
                let block = e.mem.alloc(0x98);
                e.mem.set_u32(router + 16, heap);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0300_0014);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                e.register_double(0x0300_0014, move |_, _| block.into_ret());
                e.register_double(0x00e4_0800, |_, a| a[0].into_ret());
                e.register_double(0x00c9_0510, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00c9_05b0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![owner, 2u32, 0.5f32, 1.0f32, 2.0f32, 1u32, 2u32, 3u32, 4u32, 5u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00e4_0800]).run()
            .assert_same();
    }
}
