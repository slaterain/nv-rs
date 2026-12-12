//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod support_98_closest_segment_points {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vertex_match_ops, HAVOK};

    #[test]
    fn closest_segment_points() {
        Diff::new(entry!(0x00da_d340, vertex_match_ops::support_98_closest_segment_points::closest_segment_points(u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x100000);
                e.mem.set_f32(0x0101_7718, 3.0);
                e.mem.set_f32(0x0101_6248, 0.5);
                let base = e.mem.alloc(64);
                let record = e.mem.alloc(16);
                let out = e.mem.alloc(0x100);
                for i in 0..4u32 {
                    e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
                    e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                    e.mem.set_u8(record + 4 + i, (16 * i) as u8);
                }
                e.mem.set_f32(base + 16, 2.0);
                for offset in [32u32, 48] {
                    e.mem.set_f32(base + offset, 1.0);
                    e.mem.set_f32(base + offset + 8, 1.0);
                }
                e.mem.set_f32(base + 36, -1.0);
                e.mem.set_f32(base + 52, 1.0);
                args![base, record, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn match_vertex_key() {
        Diff::new(entry!(0x00da_d4d0, vertex_match_ops::support_98_closest_segment_points::match_vertex_key(u32, u32) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let record = e.mem.alloc(32);
                let key = e.mem.alloc(16);
                e.mem.set_u8(record + 2, 1);
                e.mem.set_u16(record + 4, 0x202);
                e.mem.set_u16(key + 8, 0x202);
                for i in 0..4u32 {
                    e.mem.set_u8(record + 8 + i, (16 * i) as u8);
                    let value = 0x1111 * (i + 1) as u16;
                    e.mem.set_u16(record + 12 + 2 * i, value);
                    e.mem.set_u16(key + 2 * i, value);
                }
                args![record, key].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkversionutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vertex_match_ops;

    #[test]
    fn packfile_object_copier_are_members_compatible() {
        Diff::new(entry!(0x00dc_1100, vertex_match_ops::hkversionutil::packfile_object_copier_are_members_compatible(Ptr, Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let copier = e.mem.alloc(32);
                let a = e.mem.alloc(24);
                let b = e.mem.alloc(24);
                e.mem.set_u8(a + 12, 0x1a);
                e.mem.set_u8(b + 12, 0x16);
                e.mem.set_u8(a + 13, 0x1d);
                e.mem.set_u8(b + 13, 0x21);
                e.register_double(0x00e0_32d0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![copier, a, b].to_vec()
            })
            .goes_by_address(&[0x00e0_32d0]).run()
            .assert_same();
    }
}

mod hkxvertexdescription {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vertex_match_ops, HAVOK};

    #[test]
    fn hkx_vertex_description_operator_eq() {
        Diff::new(entry!(0x00e3_dee0, vertex_match_ops::hkxvertexdescription::hkx_vertex_description_operator_eq(Ptr, Ptr) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let a = e.mem.alloc(8);
                let b = e.mem.alloc(8);
                for hdr in [a, b] {
                    let entries = e.mem.alloc(24);
                    e.mem.set_u32(hdr, entries);
                    e.mem.set_u32(hdr + 4, 2);
                    e.mem.set_u32(entries, 0x1234);
                    e.mem.set_u32(entries + 20, hdr);
                }
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }
}
