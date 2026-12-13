//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpconstraintinstance {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_frames_ops;

    #[test]
    fn transform_instance() {
        Diff::new(entry!(
            0x00cf_30f0,
            constraint_frames_ops::hkpconstraintinstance::transform_instance(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let chain = e.mem.alloc(128);
            let data = e.mem.alloc(256);
            let vt = e.mem.alloc(64);
            e.mem.set_u32(chain + 12, data);
            e.mem.set_u32(data, vt);
            e.mem.set_u32(vt + 32, 0x0200_0100);
            let transform = e.mem.alloc(64);
            e.register_double(0x00cf_2fb0, |e, a| {
                e.mem.set_u8(a[1], 1);
                a[1].into_ret()
            });
            e.register_double(0x0200_0100, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c7_f640, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00d5_41b0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![chain, transform].to_vec()
        })
        .goes_by_address(&[0x00cf_2fb0, 0x00c7_f640, 0x00d5_41b0])
        .run()
        .assert_same();
    }
}

mod hkpconstraintsolversetup {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_frames_ops;

    #[test]
    fn hkp_constraint_solver_setup_solve() {
        Diff::new(entry!(0x00d8_8b50, constraint_frames_ops::hkpconstraintsolversetup::hkp_constraint_solver_setup_solve(u32, u32, Ptr, Ptr, u32, u32, Ptr, i32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let router = e.mem.alloc(32);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                let context = e.mem.alloc(512);
                let info = e.mem.alloc(128);
                let buffer = e.mem.alloc(0x4000);
                let entities = e.mem.alloc(4);
                let entity = e.mem.alloc(0x200);
                e.mem.set_u32(entities, entity);
                let step = e.mem.alloc(256);
                e.mem.set_u32(info + 12, 0x300);
                e.register_double(0x00d2_9830, move |_, _| (buffer + 0x100).into_ret());
                e.register_double(0x00d8_d030, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![0u32, step, context, info, buffer, 0x4000u32, entities, 1i32].to_vec()
            })
            .goes_by_address(&[0x00d2_9830,0x00c8_5750,0x00d8_d030]).run()
            .assert_same();
    }
}

mod hkpconstraintchaindrawer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_frames_ops;

    #[test]
    fn hkp_constraint_chain_drawer_draw_constraint() {
        Diff::new(entry!(0x00de_6390, constraint_frames_ops::hkpconstraintchaindrawer::hkp_constraint_chain_drawer_draw_constraint(Ptr, Ptr, Ptr, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let chain = e.mem.alloc(128);
                let data = e.mem.alloc(256);
                let vt = e.mem.alloc(64);
                e.mem.set_u32(chain + 12, data);
                e.mem.set_u32(data, vt);
                e.mem.set_u32(vt + 32, 0x0200_0100);
                let drawer = e.mem.alloc(256);
                let bodies = e.mem.alloc(8);
                let points = e.mem.alloc(128);
                e.mem.set_u32(data + 24, points);
                e.mem.set_u32(chain + 56, bodies);
                e.mem.set_u32(chain + 60, 2);
                for i in 0..2 {
                    let body = e.mem.alloc(0x140);
                    e.mem.set_u32(bodies + 4 * i, body);
                    e.mem.set_f32(body + 0x120, 2.0);
                }
                let handler = e.mem.alloc(16);
                e.mem.set_u32(handler, vt);
                e.mem.set_u32(vt + 36, 0x0200_0120);
                e.register_double(0x0200_0100, |_, _| Ret {
                    eax: 0x64,
                    ..Ret::default()
                });
                e.register_double(0x0200_0120, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00e1_0a10, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00c7_f640, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00de_44c0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00de_4530, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![drawer, chain, handler, 3u32, 5u32].to_vec()
            })
            .goes_by_address(&[0x00e1_0a10,0x00c7_f640,0x00de_44c0,0x00de_4530]).run()
            .assert_same();
    }
}
