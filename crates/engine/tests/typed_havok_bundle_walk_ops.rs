//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpmoppraybundlevirtualmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::bundle_walk_ops::layouts::HkpMoppRayBundleVirtualMachine;
    use engine_typed::havok::{bundle_walk_ops, HAVOK};

    #[test]
    fn query_ray_on_tree() {
        Diff::new(entry!(
            0x00dd_3210,
            bundle_walk_ops::hkpmoppraybundlevirtualmachine::query_ray_on_tree(
                Ptr<HkpMoppRayBundleVirtualMachine>,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u8(0x0126_9cbe, 1);
            let machine = e.mem.alloc(0xe0);
            let state = e.mem.alloc(128);
            let code = e.mem.alloc(64);
            let block = e.mem.alloc(512);
            e.mem.write(code, &[5u8, 2, 0xff, 0xff, 9, 3, 0]);
            args![machine, state, code, block, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
