//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod support_101_select_limit_axis {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::chain_limits_ops;

    #[test]
    fn select_limit_axis() {
        Diff::new(entry!(
            0x00df_1260,
            chain_limits_ops::support_101_select_limit_axis::select_limit_axis(Ptr, Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let count = 1u32;
            let info = e.mem.alloc(0x80);
            let ctx = e.mem.alloc(0x30);
            let links = e.mem.alloc(0x90 * count);
            let seconds = e.mem.alloc(0x60 * count);
            let table = e.mem.alloc(4 * (count + 1));
            let bodies = e.mem.alloc(0x100 * (count + 1));
            let matrices = e.mem.alloc(0x3c0 * count);
            let flags = e.mem.alloc(0x40 * count);
            let vectors = e.mem.alloc(0x20 * (count + 1));
            let rows = e.mem.alloc(0x20 * count);
            e.mem.set_f32(info + 0x40, 2.0);
            for index in 0..=count {
                e.mem.set_u32(table + 4 * index, 0x100 * index);
            }
            for word in 0..0x20 / 4 * count {
                e.mem.set_f32(rows + 4 * word, 99.0);
            }
            for (word, value) in [
                (0, info),
                (1, count),
                (2, 3.0f32.to_bits()),
                (3, 2.0f32.to_bits()),
                (4, links),
                (5, seconds),
                (6, table),
                (7, bodies),
                (8, matrices),
                (9, flags),
                (10, vectors),
                (11, rows),
            ] {
                e.mem.set_u32(ctx + 4 * word, value);
            }
            let link = e.mem.alloc(4);
            let axis = e.mem.alloc(4);
            e.mem.set_u32(link, 0xdead);
            e.mem.set_u32(axis, 0xbeef);
            e.register_double(0x00e2_9510, |e, a| {
                for i in 0..8 {
                    e.mem.set_u32(a[0] + 4 * i, 0);
                }
                Ret::default()
            });
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(0x010d_5288, 2.0);
            let value = e.mem.alloc(4);
            for lane in 0..3 {
                e.mem
                    .set_f32(vectors + 0x30 + lane * 4, [1.0, 2.0, 3.0][lane as usize]);
            }
            e.mem.set_f32(flags + 8, 0.25);
            e.mem.set_f32(flags + 0x18, 0.5);
            e.mem.set_f32(flags + 0x2c, 0.25);
            args![ctx, link, axis, value].to_vec()
        })
        .goes_by_address(&[0x00e2_9510])
        .run()
        .assert_same();
    }

    #[test]
    fn select_error_axis() {
        Diff::new(entry!(
            0x00df_1430,
            chain_limits_ops::support_101_select_limit_axis::select_error_axis(Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let count = 1u32;
            let info = e.mem.alloc(0x80);
            let ctx = e.mem.alloc(0x30);
            let links = e.mem.alloc(0x90 * count);
            let seconds = e.mem.alloc(0x60 * count);
            let table = e.mem.alloc(4 * (count + 1));
            let bodies = e.mem.alloc(0x100 * (count + 1));
            let matrices = e.mem.alloc(0x3c0 * count);
            let flags = e.mem.alloc(0x40 * count);
            let vectors = e.mem.alloc(0x20 * (count + 1));
            let rows = e.mem.alloc(0x20 * count);
            e.mem.set_f32(info + 0x40, 2.0);
            for index in 0..=count {
                e.mem.set_u32(table + 4 * index, 0x100 * index);
            }
            for word in 0..0x20 / 4 * count {
                e.mem.set_f32(rows + 4 * word, 99.0);
            }
            for (word, value) in [
                (0, info),
                (1, count),
                (2, 3.0f32.to_bits()),
                (3, 2.0f32.to_bits()),
                (4, links),
                (5, seconds),
                (6, table),
                (7, bodies),
                (8, matrices),
                (9, flags),
                (10, vectors),
                (11, rows),
            ] {
                e.mem.set_u32(ctx + 4 * word, value);
            }
            let link = e.mem.alloc(4);
            let axis = e.mem.alloc(4);
            e.mem.set_u32(link, 0xdead);
            e.mem.set_u32(axis, 0xbeef);
            e.register_double(0x00e2_9510, |e, a| {
                for i in 0..8 {
                    e.mem.set_u32(a[0] + 4 * i, 0);
                }
                Ret::default()
            });
            e.mem.set_u8(flags, 0x37);
            for (lane, error) in [(0u32, 2.0f32), (1, -3.0), (2, 5.0)] {
                e.mem.set_f32(seconds + 0x20 * lane + 0x1c, error);
                e.mem.set_f32(flags + 0x14 * lane + 0x10, 1.0);
            }
            e.register_double(0x00e2_9250, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![ctx, link, axis].to_vec()
        })
        .goes_by_address(&[0x00e2_9510])
        .run()
        .assert_same();
    }

    #[test]
    fn prepare_link_matrices() {
        Diff::new(entry!(
            0x00df_19e0,
            chain_limits_ops::support_101_select_limit_axis::prepare_link_matrices(
                i32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let count = 1u32;
            let floats = e.mem.alloc(0x10);
            let flags = e.mem.alloc(0x40 * count);
            let links = e.mem.alloc(0x90 * count);
            let seconds = e.mem.alloc(0x60 * count);
            let table = e.mem.alloc(4 * (count + 1));
            let bodies = e.mem.alloc(0x100 * (count + 1));
            let matrices = e.mem.alloc(0x3c0 * count);
            for (word, value) in [0.5f32, 2.0, 1.5, 4.0].iter().enumerate() {
                e.mem.set_f32(floats + 4 * word as u32, *value);
            }
            for word in 0..0x3c0 / 4 * count {
                e.mem.set_f32(matrices + 4 * word, 9.0);
            }
            e.mem.set_u32(table + 4, 0x100);
            e.mem.set_f32(links, 1.0);
            e.mem.set_f32(seconds + 4, 2.0);
            e.register_double(0x00df_0870, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![1i32, floats, flags, links, seconds, table, bodies, matrices, 0xabcdu32].to_vec()
        })
        .goes_by_address(&[0x00df_0870])
        .run()
        .assert_same();
    }
}
