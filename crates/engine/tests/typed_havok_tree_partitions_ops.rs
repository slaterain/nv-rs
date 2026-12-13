//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkkdtreebuilder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{tree_partitions_ops, HAVOK};

    #[test]
    fn hk_kd_tree_builder_split_tree_building() {
        Diff::new(entry!(
            0x00df_37b0,
            tree_partitions_ops::hkkdtreebuilder::hk_kd_tree_builder_split_tree_building(
                u32, u32, i32, i32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(0x010c_d644, 1.0);
            e.mem.set_f32(0x0105_559c, 0.125);
            e.mem.set_f64(0x0102_40b0, 8.0);
            e.mem.set_f32(0x0104_da48, f32::MAX);
            let tree = e.mem.alloc(8);
            let first = e.mem.alloc(128);
            let second = e.mem.alloc(128);
            e.mem.set_u32(tree, first);
            e.mem.set_u32(tree + 4, second);
            let bounds = e.mem.alloc(16);
            for i in 0..8u32 {
                let at = first + 16 * i;
                let x = (i % 4 * 16384 + 4196 + i / 4 * 20) as u16;
                e.mem.set_u16(at, x);
                e.mem.set_u16(at + 8, x + 200);
                e.mem.set_u16(at + 10, 10);
                e.mem.set_u16(at + 12, 10);
            }
            e.mem.set_u16(bounds + 8, 60000);
            e.mem.set_u16(bounds + 10, 10);
            e.mem.set_u16(bounds + 12, 10);
            let nodes = e.mem.alloc(32);
            let ranges = e.mem.alloc(0x140);
            let counts = e.mem.alloc(16);
            for i in 0..4 {
                let pair = e.mem.alloc(8);
                e.mem.set_u32(ranges + 80 * i, pair);
            }
            args![tree, nodes, 100i32, 8i32, ranges, counts, bounds].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn split_tree_entries() {
        Diff::new(entry!(0x00df_4ec0, tree_partitions_ops::hkkdtreebuilder::split_tree_entries(u32, i32, i32, u32, u32, u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x010c_d644, 1.0);
                e.mem.set_f32(0x0105_559c, 0.125);
                e.mem.set_f64(0x0102_40b0, 8.0);
                e.mem.set_f32(0x0104_da48, f32::MAX);
                let tree = e.mem.alloc(8);
                let first = e.mem.alloc(128);
                let second = e.mem.alloc(128);
                e.mem.set_u32(tree, first);
                e.mem.set_u32(tree + 4, second);
                let bounds = e.mem.alloc(16);
                for i in 0..8u32 {
                    let at = first + 16 * i;
                    let x = (i % 4 * 16384 + 4196 + i / 4 * 20) as u16;
                    e.mem.set_u16(at, x);
                    e.mem.set_u16(at + 8, x + 200);
                    e.mem.set_u16(at + 10, 10);
                    e.mem.set_u16(at + 12, 10);
                }
                e.mem.set_u16(bounds + 8, 60000);
                e.mem.set_u16(bounds + 10, 10);
                e.mem.set_u16(bounds + 12, 10);
                let split = e.mem.alloc(16);
                let counter = e.mem.alloc(16);
                let buffers = e.mem.alloc(8);
                let mask = e.mem.alloc(16);
                args![tree, 0i32, 8i32, split, counter, buffers, bounds, mask].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_kd_tree_builder_build_tree_recursive() {
        Diff::new(entry!(0x00df_56a0, tree_partitions_ops::hkkdtreebuilder::hk_kd_tree_builder_build_tree_recursive(u32, u32, u32, u32, u32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x010c_d644, 1.0);
                e.mem.set_f32(0x0105_559c, 0.125);
                e.mem.set_f64(0x0102_40b0, 8.0);
                e.mem.set_f32(0x0104_da48, f32::MAX);
                let tree = e.mem.alloc(8);
                let first = e.mem.alloc(128);
                let second = e.mem.alloc(128);
                e.mem.set_u32(tree, first);
                e.mem.set_u32(tree + 4, second);
                let bounds = e.mem.alloc(16);
                for i in 0..8u32 {
                    let at = first + 16 * i;
                    let x = (i % 4 * 16384 + 4196 + i / 4 * 20) as u16;
                    e.mem.set_u16(at, x);
                    e.mem.set_u16(at + 8, x + 200);
                    e.mem.set_u16(at + 10, 10);
                    e.mem.set_u16(at + 12, 10);
                }
                e.mem.set_u16(bounds + 8, 60000);
                e.mem.set_u16(bounds + 10, 10);
                e.mem.set_u16(bounds + 12, 10);
                let range = e.mem.alloc(80);
                e.mem.set_u32(range, tree);
                e.mem.set_u32(range + 16, 4);
                for i in 0..4 {
                    let word = e.mem.u32(bounds + 4 * i);
                    e.mem.set_u32(range + 32 + 4 * i, word);
                }
                let table = e.mem.alloc(512);
                let entries = e.mem.alloc(4);
                e.mem.set_u32(entries, table);
                let dest = e.mem.alloc(144);
                let counter = e.mem.alloc(4);
                let total = e.mem.alloc(4);
                args![range, entries, dest, counter, total].to_vec()
            })
            .run()
            .assert_same();
    }
}
