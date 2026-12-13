//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpcollidetriangleutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_features_ops, HAVOK};

    #[test]
    fn hkp_collide_triangle_util_closest_point_triangle() {
        Diff::new(entry!(0x00cd_7850, contact_features_ops::hkpcollidetriangleutil::hkp_collide_triangle_util_closest_point_triangle(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f64(0x010c_b448, 1.0);
                let point = e.mem.alloc(16);
                let triangle = e.mem.alloc(48);
                let cache = e.mem.alloc(16);
                let out = e.mem.alloc(64);
                let feature = e.mem.alloc(16);
                e.mem.set_f32(point, 0.25);
                e.mem.set_f32(point + 4, 0.25);
                e.mem.set_f32(point + 8, 2.0);
                e.mem.set_f32(triangle, 1.0);
                e.mem.set_f32(triangle + 36, 1.0);
                for i in [0, 4, 12] {
                    e.mem.set_f32(cache + i, 1.0);
                }
                args![point, triangle, cache, out, feature].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpcollectioncollectionagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_features_ops, HAVOK};

    #[test]
    fn hk_collection_bv_tree_agent3_extract_cached_aabbs_or_recalculate() {
        Diff::new(entry!(0x00d3_51c0, contact_features_ops::hkpcollectioncollectionagent3::hk_collection_bv_tree_agent3_extract_cached_aabbs_or_recalculate(Ptr, u32, Ptr, Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let body = e.mem.alloc(128);
                let input = e.mem.alloc(128);
                let source = e.mem.alloc(32);
                let cache = e.mem.alloc(32);
                let keys = e.mem.alloc(4);
                let out = e.mem.alloc(64);
                e.mem.set_u32(input + 96, source);
                e.mem.set_u32(source + 16, 1);
                e.mem.set_u32(body + 68, cache);
                e.mem.set_u16(body + 64, 1);
                e.mem.set_u32(body + 72, keys);
                e.mem.set_u32(keys, 73);
                e.mem.set_u32(cache, 30);
                e.mem.set_u32(cache + 16, 50);
                args![body, 1u32, 0u32, input, out].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpgskmanifoldutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_features_ops, HAVOK};

    #[test]
    fn hkgsk_manifold_remove_point() {
        Diff::new(entry!(
            0x00da_e220,
            contact_features_ops::hkpgskmanifoldutil::hkgsk_manifold_remove_point(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let manifold = e.mem.alloc(128);
            e.mem.set_u8(manifold, 2);
            e.mem.set_u8(manifold + 1, 2);
            e.mem.set_u8(manifold + 2, 1);
            e.mem.set_u8(manifold + 4, 1);
            e.mem.set_u8(manifold + 5, 1);
            e.mem.set_u8(manifold + 8, 16);
            e.mem.set_u8(manifold + 9, 48);
            e.mem.set_u16(manifold + 14, 11);
            e.mem.set_u16(manifold + 18, 33);
            args![manifold].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconstrainedsystemfilterclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_features_ops, HAVOK};

    #[test]
    fn non_entity_collidable() {
        Diff::new(entry!(0x00e4_6bf0, contact_features_ops::hkpconstrainedsystemfilterclass::non_entity_collidable(Ptr, Ptr, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let filter = e.mem.alloc(64);
                let out = e.mem.alloc(4);
                let a = e.mem.alloc(64);
                let b = e.mem.alloc(64);
                e.mem.set_u8(b + 24, 1);
                args![filter, out, a, b].to_vec()
            })
            .run()
            .assert_same();
    }
}
