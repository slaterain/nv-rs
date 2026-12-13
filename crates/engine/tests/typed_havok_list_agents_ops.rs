//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpconvexlistagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::list_agents_ops;

    #[test]
    fn create_convex_list_agent() {
        Diff::new(entry!(0x00d3_3dd0, list_agents_ops::hkpconvexlistagent::create_convex_list_agent(Ptr, Ptr, Ptr, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let first = e.mem.alloc(16);
                let second = e.mem.alloc(16);
                let third = e.mem.alloc(32);
                let router = e.mem.alloc(32);
                let heap = e.mem.alloc(8);
                let owner = e.mem.alloc(8);
                let table = e.mem.alloc(16);
                let block = e.mem.alloc(0x90);
                e.mem.set_u32(third + 16, owner);
                e.mem.set_u32(owner, table);
                e.mem.set_u32(router + 16, heap);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x00e0_1004);
                e.mem.set_u32(table + 12, 0x00e0_1008);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                e.register_double(0x00e0_1004, move |_, _| block.into_ret());
                e.register_double(0x00e0_1008, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d3_3940, |_, _| Ret {
                    eax: 0x7777,
                    ..Ret::default()
                });

                args![first, second, third, 1u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00d3_3940]).run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_list_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_3f40,
            list_agents_ops::hkpconvexlistagent::hkp_convex_list_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(16);
            e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
            let agent = e.mem.alloc(0x90);
            let a = e.mem.alloc(32);
            let b = e.mem.alloc(32);
            let info = e.mem.alloc(0x100);
            let result = e.mem.alloc(0x400);
            let ta = e.mem.alloc(0xb0);
            let tb = e.mem.alloc(0xb0);
            e.mem.set_u32(a + 8, ta);
            e.mem.set_u32(b + 8, tb);
            e.mem.set_u8(agent + 0x84, 1);
            e.mem.set_f32(agent + 0x2c, 10.0);
            e.mem.set_f32(info + 8, 1.0);
            e.register_double(0x00d3_3670, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![agent, a, b, info, result].to_vec()
        })
        .goes_by_address(&[0x00d3_3670])
        .run()
        .assert_same();
    }

    #[test]
    fn create_symmetric_list_agent() {
        Diff::new(entry!(0x00d3_43f0, list_agents_ops::hkpconvexlistagent::create_symmetric_list_agent(Ptr, Ptr, Ptr, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let first = e.mem.alloc(16);
                let second = e.mem.alloc(16);
                let third = e.mem.alloc(32);
                let router = e.mem.alloc(32);
                let heap = e.mem.alloc(8);
                let owner = e.mem.alloc(8);
                let table = e.mem.alloc(16);
                let block = e.mem.alloc(0x90);
                e.mem.set_u32(third + 16, owner);
                e.mem.set_u32(owner, table);
                e.mem.set_u32(router + 16, heap);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x00e0_1004);
                e.mem.set_u32(table + 12, 0x00e0_1008);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                e.register_double(0x00e0_1004, move |_, _| block.into_ret());
                e.register_double(0x00e0_1008, |_, _| Ret {
                    eax: 1,
                    ..Ret::default()
                });
                e.register_double(0x00d4_40f0, |_, _| Ret {
                    eax: 0x7777,
                    ..Ret::default()
                });

                args![first, second, third, 1u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00d4_40f0]).run()
            .assert_same();
    }

    #[test]
    fn select_list_agent_twice() {
        Diff::new(entry!(0x00d3_4510, list_agents_ops::hkpconvexlistagent::select_list_agent_twice(Ptr, Ptr, Ptr, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let first = e.mem.alloc(16);
                let second = e.mem.alloc(16);
                let third = e.mem.alloc(32);
                let router = e.mem.alloc(32);
                let heap = e.mem.alloc(8);
                let owner = e.mem.alloc(8);
                let table = e.mem.alloc(16);
                let block = e.mem.alloc(0x90);
                e.mem.set_u32(third + 16, owner);
                e.mem.set_u32(owner, table);
                e.mem.set_u32(router + 16, heap);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x00e0_1004);
                e.mem.set_u32(table + 12, 0x00e0_1008);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                e.register_double(0x00e0_1004, move |_, _| block.into_ret());
                e.register_double(0x00e0_1008, |_, _| Ret {
                    eax: 2,
                    ..Ret::default()
                });
                e.register_double(0x00da_cbd0, |_, _| Ret {
                    eax: 0x7777,
                    ..Ret::default()
                });

                args![first, second, third, 1u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00da_cbd0]).run()
            .assert_same();
    }
}
