//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpmultithreadedsimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::threaded_steps_ops;

    #[test]
    fn step_begin_st() {
        Diff::new(entry!(0x00d0_22b0, threaded_steps_ops::hkpmultithreadedsimulation::step_begin_st(Ptr, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let sim = e.mem.alloc(0x300);
                let world = e.mem.alloc(0x500);
                e.mem.set_u32(sim + 12, world);
                e.mem.set_f32(sim + 24, 1.5);
                e.mem.set_f32(sim + 28, 0.5);
                e.register_double(0x00c9_3570, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                let integrator = e.mem.alloc(0x80);
                let owner = e.mem.alloc(8);
                let table = e.mem.alloc(0x30);
                let router = e.mem.alloc(48);
                let guard = e.mem.alloc(16);
                e.mem.set_u32(world + 0x78, integrator);
                e.mem.set_u32(world + 0x4c, owner);
                e.mem.set_u32(owner, table);
                e.mem.set_u32(guard, table);
                e.mem.set_u32(table + 20, 0x0300_0014);
                e.mem.set_u32(table + 32, 0x0300_0020);
                e.mem.set_u32(router + 24, guard);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                e.register_double(0x00cb_55d0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00c9_2b50, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x0300_0014, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x0300_0020, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![sim, 0u32, 0.5f32.to_bits()].to_vec()
            })
            .goes_by_address(&[0x00cb_55d0,0x00c9_2b50,0x00c8_5750,0x00c9_3570]).run()
            .assert_same();
    }

    #[test]
    fn finish_mt_step() {
        Diff::new(entry!(0x00d0_3290, threaded_steps_ops::hkpmultithreadedsimulation::finish_mt_step(Ptr, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let sim = e.mem.alloc(0x300);
                let world = e.mem.alloc(0x500);
                e.mem.set_u32(sim + 12, world);
                e.mem.set_f32(sim + 24, 1.5);
                e.mem.set_f32(sim + 28, 0.5);
                e.register_double(0x00c9_3570, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                let violations = e.mem.alloc(8);
                e.mem.set_u32(world + 0x1b8, violations);
                e.mem.set_u32(world + 0x94, 1);
                e.mem.set_u32(0x0126_9200, 1);
                e.mem.set_u8(sim + 0x68, 1);
                e.register_double(0x00c9_1180, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00c9_10b0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00c9_1190, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![sim, 0u32, 0u32].to_vec()
            })
            .goes_by_address(&[0x00c9_1180,0x00c9_10b0,0x00c9_1190,0x00c9_3570]).run()
            .assert_same();
    }
}
