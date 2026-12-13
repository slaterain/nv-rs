//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpgskbaseagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_queries_ops;

    #[test]
    fn hkp_gsk_base_agent_get_closest_point() {
        Diff::new(entry!(
            0x00da_c7f0,
            contact_queries_ops::hkpgskbaseagent::hkp_gsk_base_agent_get_closest_point(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let a = e.mem.alloc(32);
            let b = e.mem.alloc(32);
            let input = e.mem.alloc(128);
            let out = e.mem.alloc(0x3100);
            let vt = e.mem.alloc(128);
            let motion = e.mem.alloc(0x100);
            for i in 0..4 {
                e.mem.set_f32(motion + 20 * i, 1.0);
            }
            for body in [a, b] {
                let shape = e.mem.alloc(64);
                e.mem.set_u32(shape, vt);
                e.mem.set_f32(shape + 16, 0.125);
                e.mem.set_u32(body, shape);
                e.mem.set_u32(body + 8, motion);
            }
            e.mem.set_f32(input + 8, 0.5);
            let agent = e.mem.alloc(96);
            let found = e.mem.alloc(4);
            e.mem.set_u8(agent + 20, 1);
            e.mem.set_u8(agent + 21, 1);
            e.mem.set_u32(vt + 0x3c, 0x0200_0100);
            e.register_double(0x00da_9880, |e, a| {
                e.mem.set_f32(a[2] + 8, 1.0);
                e.mem.set_f32(a[2] + 0x20, 0.5);
                Ret::default()
            });
            e.register_double(0x0200_0100, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00cb_22f0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00da_ad40, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00da_9790, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![agent, found, a, b, input, out].to_vec()
        })
        .goes_by_address(&[0x00cb_22f0, 0x00da_ad40, 0x00da_9880])
        .run()
        .assert_same();
    }
}

mod hkpgskagentutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_queries_ops;

    #[test]
    fn hkgsk_agent_util_process_collision_no_tim() {
        Diff::new(entry!(
            0x00db_4180,
            contact_queries_ops::hkpgskagentutil::hkgsk_agent_util_process_collision_no_tim(
                Ptr, u32, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let a = e.mem.alloc(32);
            let b = e.mem.alloc(32);
            let input = e.mem.alloc(128);
            let out = e.mem.alloc(0x3100);
            let vt = e.mem.alloc(128);
            let motion = e.mem.alloc(0x100);
            for i in 0..4 {
                e.mem.set_f32(motion + 20 * i, 1.0);
            }
            for body in [a, b] {
                let shape = e.mem.alloc(64);
                e.mem.set_u32(shape, vt);
                e.mem.set_f32(shape + 16, 0.125);
                e.mem.set_u32(body, shape);
                e.mem.set_u32(body + 8, motion);
            }
            e.mem.set_f32(input + 8, 0.5);
            let collision = e.mem.alloc(128);
            let contact = e.mem.alloc(64);
            let simplex = e.mem.alloc(64);
            let manifold = e.mem.alloc(128);
            let closest = e.mem.alloc(64);
            e.mem.set_u32(collision, a);
            e.mem.set_u32(collision + 4, b);
            e.mem.set_u32(collision + 12, input);
            e.mem.set_u8(contact + 11, 0x1f);
            e.mem.set_u8(manifold + 2, 1);
            e.register_double(0x00da_bca0, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });
            e.register_double(0x00da_d640, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![collision, 0u32, contact, simplex, manifold, closest, out].to_vec()
        })
        .goes_by_address(&[0x00da_bca0, 0x00da_d640])
        .run()
        .assert_same();
    }
}

mod support_101_check_winding {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_queries_ops;

    #[test]
    fn check_winding() {
        Diff::new(entry!(0x00dd_e4c0, contact_queries_ops::support_101_check_winding::check_winding(Ptr, u32, u32, i32, u32, Ptr) -> bool))
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let router=e.mem.alloc(32);e.register_double(0x00c8_5750,move|_,_|router.into_ret());
                let object = e.mem.alloc(32);
                let triangle = e.mem.alloc(128);
                let flags = e.mem.alloc(4);
                let vt = e.mem.alloc(64);
                e.mem.set_u32(object, vt);
                e.mem.set_u32(vt + 48, 0x0200_0100);
                e.mem.set_f32(triangle + 0x30, 1.0);
                e.mem.set_f32(0x0101_41cc, 0.0001);
                e.register_double(0x0200_0100, |e, a| {
                    let data = e.mem.u32(a[2]);
                    e.mem.set_u32(data, 17);
                    e.mem.set_u32(a[2] + 4, 1);
                    Ret::default()
                });
                args![object, triangle, 17u32, 1i32, 1u32, flags].to_vec()
            })
            .goes_by_address(&[0x00c8_5750]).run()
            .assert_same();
    }
}
