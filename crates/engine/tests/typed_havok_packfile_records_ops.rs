//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod support_96_prepare_simulation_records {
    fn cell(e: &mut Engine, value: u32) -> u32 {
        let cell = e.mem.alloc(8);
        e.mem.set_u32(cell, value);
        cell
    }
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::packfile_records_ops;

    #[test]
    fn prepare_simulation_records() {
        Diff::new(entry!(
            0x00d9_4ec0,
            packfile_records_ops::support_96_prepare_simulation_records::prepare_simulation_records(
                u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u8, u8, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable + 4, 0x0900_0001);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x0900_0001, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            let flags = &[0u8, 2];
            let header = e.mem.alloc(8);
            let a0 = e.mem.alloc(0x40);
            e.mem.set_u32(a0 + 0x30, 0x3030);
            let a2 = cell(e, 0);
            let a3 = cell(e, 0);
            let a4 = cell(e, 0);
            let a5 = cell(e, 0);
            let a6 = cell(e, 0x100);
            let a7 = cell(e, 0x201);
            let a8 = e.mem.alloc(8);
            let entries = e.mem.alloc(8 * flags.len() as u32 + 8);

            for (i, flag) in flags.iter().enumerate() {
                let q = e.mem.alloc(0x40);
                e.mem.set_u8(q + 0x12, *flag);
                e.mem.set_u32(q + 0xc, 0x1000 + i as u32);
                e.mem.set_u16(q + 0x10, 0x20 + i as u16);
                e.mem.set_u32(q, 0x2000 + i as u32);
                e.mem.set_u32(q + 0x1c, 0x3000 + i as u32);
                e.mem.set_u16(q + 0x20, 0x40 + i as u16);
                e.mem.set_u32(q + 4, 0x10 + i as u32);
                e.mem.set_u32(q + 8, 0x20 + i as u32);
                e.mem.set_u16(q + 0x14, 3);
                e.mem.set_u16(q + 0x18, 5);
                e.mem.set_u32(entries + 8 * i as u32, q);
                e.mem.set_u16(entries + 8 * i as u32 + 4, 10 + i as u16);
                e.mem.set_u16(entries + 8 * i as u32 + 6, 20 + i as u16);
            }
            e.mem.set_u32(a8, entries);
            e.mem.set_u32(a8 + 4, flags.len() as u32);
            let a9 = cell(e, 0);
            let a11_counter = cell(e, 0);
            let a11 = cell(e, a11_counter);
            let a14 = e.mem.alloc(8);
            let a14_data = e.mem.alloc(0x40);
            e.mem.set_u32(a14, a14_data);
            let a1 = cell(e, 0);

            args![header, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, 0u32, a11, 0u32, 0u32, a14]
                .to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}

mod hknativepackfileutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::packfile_records_ops;

    #[test]
    fn measure_packfile_sections() {
        Diff::new(entry!(0x00dc_07d0, packfile_records_ops::hknativepackfileutils::measure_packfile_sections(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let count = 3u32;
                e.register_double(0x00cb_17f0, |_, a| Ret {
                    eax: a[0] * 16 + 1,
                    ..Ret::default()
                });
                let data = e.mem.alloc(0x40 + 0x30 * count.max(1));
                e.mem.set_u32(data + 0x14, count);
                for i in 0..count {
                    let section = data + 0x40 + 0x30 * i;
                    let virtual_fixups = 0x100 * i + 5;
                    let exports = virtual_fixups + 12 * (i + 1) + 7;
                    let imports = exports + 8;
                    let end = imports + 4 * i;
                    e.mem.set_u32(section + 0x18, 0x20 + 4 * i);
                    e.mem.set_u32(section + 0x20, virtual_fixups);
                    e.mem.set_u32(section + 0x24, exports);
                    e.mem.set_u32(section + 0x28, imports);
                    e.mem.set_u32(section + 0x2c, end);
                }
                args![data, 0u32].to_vec()
            })
            .goes_by_address(&[0x00cb_17f0]).run()
            .assert_same();
    }
}

mod hkcommandrouter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::packfile_records_ops;

    #[test]
    fn hk_command_router_consume_commands() {
        Diff::new(entry!(
            0x00dd_9660,
            packfile_records_ops::hkcommandrouter::hk_command_router_consume_commands(
                Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let router = e.mem.alloc(32);
            let output = e.mem.alloc(16);
            let archive = e.mem.alloc(16);
            e.register_double(0x00dd_90e0, |e, a| {
                e.mem.set_u8(a[1], 1);
                a[1].into_ret()
            });
            e.register_double(0x00dd_8fe0, |e, a| {
                e.mem.set_u8(a[1], 0xf0);
                0u32.into_ret()
            });
            args![router, output, archive].to_vec()
        })
        .goes_by_address(&[0x00dd_8fe0, 0x00dd_90e0])
        .run()
        .assert_same();
    }
}
