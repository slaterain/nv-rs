//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkleakdetectallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::allocation_checks_ops;

    #[test]
    fn hk_leak_detect_allocator_checked_alloc() {
        Diff::new(entry!(0x00d5_f0a0, allocation_checks_ops::hkleakdetectallocator::hk_leak_detect_allocator_checked_alloc(Ptr, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let allocator = e.mem.alloc(128);
                let child = e.mem.alloc(8);
                let table = e.mem.alloc(48);
                let block = e.mem.alloc(32);
                let map = e.mem.alloc(16);
                let slots = e.mem.alloc(32);
                e.mem.set_u32(map, slots);
                e.mem.set_u32(map + 8, 1);
                e.mem.set_u32(slots + 8, 24);
                e.mem.set_u32(allocator + 0x40, map);
                e.mem.set_u32(allocator + 0x30, child);
                e.mem.set_u32(child, table);
                e.mem.set_u32(table + 4, 0x0300_0010);
                e.mem.set_u32(table + 8, 0x0300_0014);
                e.mem.set_u32(table + 44, 0x0300_0018);
                e.register_double(0x0300_0010, move |_, _| block.into_ret());
                e.register_double(0x0300_0018, |_, _| Ret {
                    eax: 32,
                    ..Ret::default()
                });
                e.register_double(0x00fd_f05c, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00fd_f100, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d5_f480, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![allocator, 1u32, 24u32].to_vec()
            })
            .goes_by_address(&[0x00d5_f480]).run()
            .assert_same();
    }

    #[test]
    fn hk_leak_detect_allocator_checked_free() {
        Diff::new(entry!(
            0x00d5_f150,
            allocation_checks_ops::hkleakdetectallocator::hk_leak_detect_allocator_checked_free(
                Ptr, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let allocator = e.mem.alloc(128);
            let child = e.mem.alloc(8);
            let table = e.mem.alloc(48);
            let block = e.mem.alloc(32);
            let map = e.mem.alloc(16);
            let slots = e.mem.alloc(32);
            e.mem.set_u32(map, slots);
            e.mem.set_u32(map + 8, 1);
            e.mem.set_u32(slots + 8, 24);
            e.mem.set_u32(allocator + 0x40, map);
            e.mem.set_u32(allocator + 0x30, child);
            e.mem.set_u32(child, table);
            e.mem.set_u32(table + 4, 0x0300_0010);
            e.mem.set_u32(table + 8, 0x0300_0014);
            e.mem.set_u32(table + 44, 0x0300_0018);
            e.register_double(0x0300_0010, move |_, _| block.into_ret());
            e.register_double(0x0300_0018, |_, _| Ret {
                eax: 32,
                ..Ret::default()
            });
            e.register_double(0x00fd_f05c, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00fd_f100, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.mem.set_u32(allocator + 0x44, 32);
            e.register_double(0x0300_0014, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00d5_f520, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00d5_f570, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![allocator, 1u32, block, 24u32].to_vec()
        })
        .goes_by_address(&[0x00d5_f520, 0x00d5_f570])
        .run()
        .assert_same();
    }
}

mod hklargeblockallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{allocation_checks_ops, HAVOK};

    #[test]
    fn hk_large_block_allocator_alloc() {
        Diff::new(entry!(0x00dd_84c0, allocation_checks_ops::hklargeblockallocator::hk_large_block_allocator_alloc(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let allocator = e.mem.alloc(256);
                let block = e.mem.alloc(512);
                e.register_double(0x00dd_8480, move |_, a| {
                    if a[1] == 0x120 { block } else { 0u32 }.into_ret()
                });
                args![allocator, 257u32].to_vec()
            })
            .goes_by_address(&[0x00dd_8480]).run()
            .assert_same();
    }

    #[test]
    fn hk_large_block_allocator_is_valid_alloc() {
        Diff::new(entry!(0x00dd_8910, allocation_checks_ops::hklargeblockallocator::hk_large_block_allocator_is_valid_alloc(Ptr, Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let allocator = e.mem.alloc(256);
                let segment = e.mem.alloc(32);
                let data = e.mem.alloc(0x240);
                let start = (data + 15) & !15;
                let block = start + 0x110;
                e.mem.set_u32(allocator + 0xa8, segment);
                e.mem.set_u32(segment + 4, allocator + 0xa4);
                e.mem.set_u32(segment + 16, start);
                e.mem.set_u32(segment + 20, start + 0x210);
                e.mem.set_u32(start + 4, 0x102);
                e.mem.set_u32(start + 0x104, 0x102);
                let result = e.mem.alloc(4);
                args![allocator, result, block].to_vec()
            })
            .run()
            .assert_same();
    }
}
