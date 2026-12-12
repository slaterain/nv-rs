//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpboxboxcollisiondetection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{box_query_ops, HAVOK};
    fn new_manifold(e: &mut Engine, entries: &[[u8; 2]]) -> u32 {
        let manifold = e.mem.alloc(0x30);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u8(manifold + 4 * index as u32, entry[0]);
            e.mem.set_u8(manifold + 4 * index as u32 + 1, entry[1]);
        }
        e.mem.set_u8(manifold + 0x21, entries.len() as u8);
        e.mem.set_u8(manifold + 0x22, 0xaa);
        manifold
    }
    #[test]
    fn check_completeness() {
        Diff::new(entry!(
            0x00db_0b00,
            box_query_ops::hkpboxboxcollisiondetection::check_completeness(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let m = new_manifold(e, &[[0, 0], [1, 1], [2, 2]]);
            e.mem.set_u8(m + 0x20, 4);
            args![m, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkawaveletcompressedanimationclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::box_query_ops;

    #[test]
    fn hka_animation_sample_partial_tracks() {
        Diff::new(entry!(
            0x00df_b610,
            box_query_ops::hkawaveletcompressedanimationclass::hka_animation_sample_partial_tracks(
                Ptr, u32, u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let vt = e.mem.alloc(16);
            e.mem.set_u32(vt + 12, 0x0900_000c);
            let sink = e.mem.alloc(4);
            e.mem.set_u32(sink, vt);
            e.mem.set_u32(0x0126_8360, sink);
            e.register_double(0x00cb_1600, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00cc_01c0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00cc_00e0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x0900_000c, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![0x8000u32, 1u32, 2u32, 3u32, 4u32, 5u32, 6u32].to_vec()
        })
        .goes_by_address(&[0x00cb_1600, 0x00cc_01c0, 0x00cc_00e0])
        .run()
        .assert_same();
    }

    #[test]
    fn hka_animation_get_data_chunks() {
        Diff::new(entry!(
            0x00df_b670,
            box_query_ops::hkawaveletcompressedanimationclass::hka_animation_get_data_chunks(
                Ptr, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let vt = e.mem.alloc(16);
            e.mem.set_u32(vt + 12, 0x0900_000c);
            let sink = e.mem.alloc(4);
            e.mem.set_u32(sink, vt);
            e.mem.set_u32(0x0126_8360, sink);
            e.register_double(0x00cb_1600, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00cc_01c0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00cc_00e0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x0900_000c, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![0x8000u32, 1u32, 2u32, 3u32, 4u32].to_vec()
        })
        .goes_by_address(&[0x00cb_1600, 0x00cc_01c0, 0x00cc_00e0])
        .run()
        .assert_same();
    }
}
