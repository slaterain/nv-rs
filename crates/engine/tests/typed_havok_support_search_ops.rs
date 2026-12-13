//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod support_113_transpose_vertex_pairs {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{support_search_ops, HAVOK};

    #[test]
    fn transpose_vertex_pairs() {
        Diff::new(entry!(
            0x00e2_baf0,
            support_search_ops::support_113_transpose_vertex_pairs::transpose_vertex_pairs(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let data = e.mem.alloc(128);
            let out = e.mem.alloc(128);
            for i in 0..32 {
                e.mem.set_u32(data + i * 4, i + 1);
            }
            args![
                out,
                data,
                data + 16,
                data + 32,
                data + 48,
                data + 64,
                data + 80,
                data + 96,
                data + 112,
                0u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn walk_support_faces() {
        Diff::new(entry!(0x00e2_d550, support_search_ops::support_113_transpose_vertex_pairs::walk_support_faces(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f64(0x010e_b190, -1e-6);
                e.mem.set_f64(0x0106_b9e8, 0.9);
                let object = e.mem.alloc(64);
                let face = e.mem.alloc(0x50);
                let point = e.mem.alloc(16);
                let link = e.mem.alloc(4);
                e.mem.set_u32(link, point);
                for i in 0..3 {
                    e.mem.set_u32(face + 16 + i * 16, point);
                    e.mem.set_u32(face + 20 + i * 16, link);
                }
                e.register_double(0x00e6_7fd0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![object, face].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn update_best_support() {
        Diff::new(entry!(
            0x00e2_da40,
            support_search_ops::support_113_transpose_vertex_pairs::update_best_support(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let a = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            let table = e.mem.alloc(64);
            let matrix = e.mem.alloc(64);
            let record = e.mem.alloc(64);
            e.mem.set_u32(a, table);
            e.mem.set_u32(b, table);
            e.mem.set_u32(table + 56, 0x0300_0010);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                e.mem.set_f32(matrix + 20 * i, 1.0);
                e.mem.set_f32(0x0126_8370 + 20 * i, 1.0);
            }
            e.register_double(0x0300_0010, move |e, x| {
                e.mem.set_f32(x[2], if x[0] == a { 3.0 } else { 1.0 });
                Ret::default()
            });
            let direction = e.mem.alloc(16);
            e.mem.set_f32(direction, 1.0);
            args![a, matrix, direction, b, record].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn refine_support_direction() {
        Diff::new(entry!(
            0x00e2_db70,
            support_search_ops::support_113_transpose_vertex_pairs::refine_support_direction(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let a = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            let table = e.mem.alloc(64);
            let matrix = e.mem.alloc(64);
            let record = e.mem.alloc(64);
            e.mem.set_u32(a, table);
            e.mem.set_u32(b, table);
            e.mem.set_u32(table + 56, 0x0300_0010);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                e.mem.set_f32(matrix + 20 * i, 1.0);
                e.mem.set_f32(0x0126_8370 + 20 * i, 1.0);
            }
            e.register_double(0x0300_0010, move |e, x| {
                e.mem.set_f32(x[2], if x[0] == a { 3.0 } else { 1.0 });
                Ret::default()
            });
            let x = e.mem.alloc(16);
            let y = e.mem.alloc(16);
            e.mem.set_f32(0x0104_e148, -1e20);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_7d00, 0.1);
            e.mem.set_f64(0x0106_d508, 0.75);
            e.mem.set_f64(0x0101_1588, 0.5);
            args![a, b, matrix, x, y, record].to_vec()
        })
        .run()
        .assert_same();
    }
}
