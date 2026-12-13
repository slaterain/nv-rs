//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkgsk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{simplex_contacts_ops, HAVOK};

    #[test]
    fn hk_gsk_process_edge_triangle() {
        Diff::new(entry!(0x00e4_bbe0, simplex_contacts_ops::hkgsk::hk_gsk_process_edge_triangle(u32, u32, u32, u32, u32, u8, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let object = e.mem.alloc(0x140);
                e.mem.set_f32(0x0101_41cc, 0.0001);
                let a = e.mem.alloc(128);
                let b = e.mem.alloc(128);
                let out_a = e.mem.alloc(4);
                let out_b = e.mem.alloc(4);
                for offset in [0, 16] {
                    e.mem.set_f32(a + offset, 0.5);
                    e.mem.set_f32(a + offset + 4, 0.5);
                }
                e.mem.set_f32(a + 8, 1.0);
                e.mem.set_f32(a + 24, -1.0);
                e.mem.set_f32(b + 16, 2.0);
                e.mem.set_f32(b + 36, 2.0);
                e.mem.set_f32(object + 0x128, 1.0);
                args![object, a, b, out_a, out_b, 0u8, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_gsk_handle_penetration() {
        Diff::new(entry!(0x00e4_c230, simplex_contacts_ops::hkgsk::hk_gsk_handle_penetration(u32, u32, u32, u32, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let object = e.mem.alloc(0x140);
                e.mem.set_f32(0x0101_41cc, 0.0001);
                let matrix = e.mem.alloc(64);
                let count_a = e.mem.alloc(4);
                let count_b = e.mem.alloc(4);
                let direction = e.mem.alloc(16);
                e.mem.set_f32(direction, 1.0);
                e.mem.set_u32(count_a, 2);
                e.mem.set_u32(count_b, 3);
                for i in 0..4 {
                    e.mem.set_f32(matrix + i * 20, 1.0);
                }
                e.register_double(0x00e6_3770, |_, _| Ret {
                    eax: 5,
                    ..Ret::default()
                });
                e.register_double(0x00e6_2740, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![object, 0x1111u32, 0x2222u32, matrix, count_a, count_b, direction].to_vec()
            })
            .goes_by_address(&[0x00e6_2740]).run()
            .assert_same();
    }
}
