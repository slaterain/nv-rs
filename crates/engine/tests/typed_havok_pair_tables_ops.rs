//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpcollisiondispatcher {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_tables_ops::layouts::HkpCollisionDispatcher;
    use engine_typed::havok::{pair_tables_ops, HAVOK};

    #[test]
    fn register_pair_tables() {
        Diff::new(entry!(
            0x00cf_bbe0,
            pair_tables_ops::hkpcollisiondispatcher::register_pair_tables(
                Ptr<HkpCollisionDispatcher>,
                Ptr,
                i32,
                i32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let dispatcher = e.mem.alloc(0x1e50);
            e.mem.set_u32(dispatcher + 0x190, 3);
            e.mem.set_u32(dispatcher + 0xea0, 1);
            let funcs = e.mem.alloc(0x40);
            e.mem.set_u32(funcs, 0x1111);
            e.mem.set_u32(funcs + 4, 0x2222);
            e.mem.set_u8(funcs + 0x11, 1);
            e.mem.set_u8(funcs + 0x30, 1);
            args![dispatcher, funcs, 2i32, 3i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn register_legacy_pair() {
        Diff::new(entry!(
            0x00cf_bcc0,
            pair_tables_ops::hkpcollisiondispatcher::register_legacy_pair(
                Ptr<HkpCollisionDispatcher>,
                Ptr,
                i32,
                i32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let dispatcher = e.mem.alloc(0x1e50);
            e.mem.set_u32(dispatcher + 0x190, 3);
            e.mem.set_u32(dispatcher + 0xea0, 1);
            let funcs = e.mem.alloc(0x40);
            e.mem.set_u32(funcs, 0x1111);
            e.mem.set_u32(funcs + 4, 0x2222);
            e.mem.set_u8(funcs + 0x11, 1);
            e.mem.set_u8(funcs + 0x30, 1);
            args![dispatcher, funcs, 2i32, 3i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn register_symmetric_pair() {
        Diff::new(entry!(
            0x00cf_bd60,
            pair_tables_ops::hkpcollisiondispatcher::register_symmetric_pair(
                Ptr<HkpCollisionDispatcher>,
                Ptr,
                i32,
                i32,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let dispatcher = e.mem.alloc(0x1e50);
            e.mem.set_u32(dispatcher + 0x190, 3);
            e.mem.set_u32(dispatcher + 0xea0, 1);
            let funcs = e.mem.alloc(0x40);
            e.mem.set_u32(funcs, 0x1111);
            e.mem.set_u32(funcs + 4, 0x2222);
            e.mem.set_u8(funcs + 0x11, 1);
            e.mem.set_u8(funcs + 0x30, 1);
            args![dispatcher, funcs, 2i32, 3i32].to_vec()
        })
        .run()
        .assert_same();
    }
}
