//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpcollectioncollectionagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::collection_pairs_ops;

    #[test]
    fn hkp_collection_collection_agent3_process() {
        Diff::new(entry!(0x00d3_5770, collection_pairs_ops::hkpcollectioncollectionagent3::hkp_collection_collection_agent3_process(Ptr, u32, Ptr, u32, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let router = e.mem.alloc(32);
                let arena = e.mem.alloc(0x10000);
                e.mem.set_u32(router, arena);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                let agent = e.mem.alloc(256);
                let input = e.mem.alloc(128);
                let dispatcher = e.mem.alloc(512);
                e.mem.set_u32(input, dispatcher);
                e.mem.set_u32(agent + 12, input);
                let source = e.mem.alloc(32);
                let vt = e.mem.alloc(32);
                e.mem.set_u32(source, vt);
                e.mem.set_u32(vt + 4, 0x0200_0100);
                for off in [0, 4] {
                    let body = e.mem.alloc(128);
                    let shape = e.mem.alloc(64);
                    e.mem.set_u32(body, shape);
                    e.mem.set_u32(agent + off, body);
                }
                let result = e.mem.alloc(64);
                e.register_double(0x00d2_d4b0, move |_, _| source.into_ret());
                e.register_double(0x0200_0100, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d3_51c0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00db_00f0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00da_5b80, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![agent, 0u32, result, 0u32, 5u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00d3_51c0,0x00db_00f0,0x00da_5b80]).run()
            .assert_same();
    }
}
