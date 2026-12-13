//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpiterativelinearcastagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{linear_queries_ops, HAVOK};

    #[test]
    fn hkp_iterative_linear_cast_agent_linear_cast() {
        Diff::new(entry!(0x00da_f540, linear_queries_ops::hkpiterativelinearcastagent::hkp_iterative_linear_cast_agent_linear_cast(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x0104_da48, f32::MAX);
                let body = e.mem.alloc(32);
                let other = e.mem.alloc(32);
                let input = e.mem.alloc(128);
                let output = e.mem.alloc(64);
                e.mem.set_f32(input + 8, 1.5);
                e.mem.set_f32(input + 0x64, 2.25);
                e.register_double(0x0200_0140, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                let agent = e.mem.alloc(32);
                let vt = e.mem.alloc(32);
                e.mem.set_u32(agent, vt);
                e.mem.set_u32(vt + 16, 0x0200_0140);
                args![agent, body, other, input, output, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_iterative_linear_cast_agent_static_linear_cast() {
        Diff::new(entry!(0x00da_f8e0, linear_queries_ops::hkpiterativelinearcastagent::hkp_iterative_linear_cast_agent_static_linear_cast(Ptr, Ptr, Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x0104_da48, f32::MAX);
                let body = e.mem.alloc(32);
                let other = e.mem.alloc(32);
                let input = e.mem.alloc(128);
                let output = e.mem.alloc(64);
                e.mem.set_f32(input + 8, 1.5);
                e.mem.set_f32(input + 0x64, 2.25);
                e.register_double(0x0200_0140, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                let dispatcher = e.mem.alloc(0x1000);
                let shape = e.mem.alloc(32);
                e.mem.set_u32(body, shape);
                e.mem.set_u32(other, shape);
                e.mem.set_u32(input, dispatcher);
                e.mem.set_u32(dispatcher + 0x9a8, 0x0200_0140);
                args![body, other, input, output, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
