//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpmoppobbvirtualmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::tree_queries_ops;

    #[test]
    fn hkp_mopp_obb_virtual_machine_query_aabb_on_tree() {
        Diff::new(entry!(0x00dd_1400, tree_queries_ops::hkpmoppobbvirtualmachine::hkp_mopp_obb_virtual_machine_query_aabb_on_tree(Ptr, Ptr, Ptr, i32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let machine = e.mem.alloc(128);
                let state = e.mem.alloc(128);
                let code = e.mem.alloc(0x400);
                e.mem.write(code, &[5u8, 2, 0xff, 0xff, 0x31]);
                e.mem.set_u8(0x0126_9cbc, 1);
                let router = e.mem.alloc(32);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                let tree = e.mem.alloc(64);
                e.mem.set_u32(tree + 32, code);
                let array = e.mem.alloc(16);
                let data = e.mem.alloc(64);
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, 4);
                e.mem.set_u32(machine, array);
                e.mem.set_u32(machine + 48, tree);
                e.mem.set_u32(machine + 52, u32::MAX);
                args![machine, state, code, 0i32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750]).run()
            .assert_same();
    }
}

mod hkpmopplongrayvirtualmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::tree_queries_ops;

    #[test]
    fn hkp_mopp_long_ray_virtual_machine_query_ray_on_tree() {
        Diff::new(entry!(0x00dd_1f30, tree_queries_ops::hkpmopplongrayvirtualmachine::hkp_mopp_long_ray_virtual_machine_query_ray_on_tree(Ptr, Ptr, u32, Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let machine = e.mem.alloc(128);
                let state = e.mem.alloc(128);
                let code = e.mem.alloc(0x400);
                e.mem.write(code, &[5u8, 2, 0xff, 0xff, 0x31]);
                e.mem.set_u8(0x0126_9cbd, 1);
                e.mem.write(code, &[1u8, 2, 3, 4, 0]);
                let segment = e.mem.alloc(64);
                e.mem.set_f32(segment, 3.0);
                e.mem.set_f32(segment + 16, 4.0);
                e.register_double(0x00dd_1f00, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![machine, state, code, segment, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmoppearlyexitobbvirtualmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{tree_queries_ops, HAVOK};

    #[test]
    fn stop_at_first_leaf() {
        Diff::new(entry!(
            0x00e6_3f10,
            tree_queries_ops::hkpmoppearlyexitobbvirtualmachine::stop_at_first_leaf(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let machine = e.mem.alloc(128);
            let state = e.mem.alloc(128);
            let code = e.mem.alloc(0x400);
            e.mem.write(code, &[5u8, 2, 0xff, 0xff, 0x31]);
            args![machine, state, code].to_vec()
        })
        .run()
        .assert_same();
    }
}
