//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpmoppshapemediator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{shape_bounds_ops, HAVOK};

    #[test]
    fn hkp_mopp_shape_mediator_get_primitives() {
        Diff::new(entry!(
            0x00dd_5210,
            shape_bounds_ops::hkpmoppshapemediator::hkp_mopp_shape_mediator_get_primitives(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let mediator = e.mem.alloc(32);
            let items = e.mem.alloc(60);
            let table = e.mem.alloc(32);
            let container = e.mem.alloc(8);
            e.mem.set_u32(container, table);
            e.mem.set_u32(mediator + 8, container);
            e.mem.set_u32(mediator + 12, 3);
            e.mem.set_u32(table + 8, 0x0300_0010);
            e.mem.set_u32(table + 12, 0x0300_0014);
            e.register_double(0x0300_0014, |_, args| args[1].wrapping_add(2).into_ret());
            e.register_double(0x0300_0010, |_, _| Ret {
                eax: 5,
                ..Ret::default()
            });

            args![mediator, items].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_mopp_shape_mediator_project_primitives() {
        Diff::new(entry!(
            0x00dd_52d0,
            shape_bounds_ops::hkpmoppshapemediator::hkp_mopp_shape_mediator_project_primitives(
                Ptr, Ptr, u32, Ptr, i32, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let mediator = e.mem.alloc(32);
            let items = e.mem.alloc(60);
            let table = e.mem.alloc(32);
            let container = e.mem.alloc(8);
            e.mem.set_u32(container, table);
            e.mem.set_u32(mediator + 8, container);
            e.mem.set_u32(mediator + 12, 3);
            let low = e.mem.alloc(4);
            let high = e.mem.alloc(4);
            e.map(0x0100_0000, 0x0030_0000);
            let direction = e.mem.alloc(16);
            e.mem.set_f32(direction, 1.0);
            let shape = e.mem.alloc(8);
            let vt = e.mem.alloc(16);
            e.mem.set_u32(shape, vt);
            e.mem.set_u32(vt + 12, 0x0300_0024);
            e.mem.set_u32(table + 20, 0x0300_0020);
            e.mem.set_u32(items + 20, 1);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
            }
            e.register_double(0x0300_0020, move |_, a| {
                if a[1] == 0 { shape } else { 0u32 }.into_ret()
            });
            e.register_double(0x0300_0024, |e, a| (2.0 * e.mem.f32(a[1]) + 3.0).into_ret());
            args![mediator, direction, 0u32, items, 2i32, low, high].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_mopp_shape_mediator_find_extents() {
        Diff::new(entry!(
            0x00dd_5440,
            shape_bounds_ops::hkpmoppshapemediator::hkp_mopp_shape_mediator_find_extents(
                Ptr, Ptr, u32, Ptr, i32, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let mediator = e.mem.alloc(32);
            let items = e.mem.alloc(60);
            let table = e.mem.alloc(32);
            let container = e.mem.alloc(8);
            e.mem.set_u32(container, table);
            e.mem.set_u32(mediator + 8, container);
            e.mem.set_u32(mediator + 12, 3);
            let low = e.mem.alloc(4);
            let high = e.mem.alloc(4);
            e.map(0x0100_0000, 0x0030_0000);
            let direction = e.mem.alloc(16);
            e.mem.set_f32(direction, 1.0);
            let shape = e.mem.alloc(8);
            let vt = e.mem.alloc(16);
            e.mem.set_u32(shape, vt);
            e.mem.set_u32(vt + 12, 0x0300_0024);
            e.mem.set_u32(table + 20, 0x0300_0020);
            e.mem.set_u32(items + 20, 1);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
            }
            e.register_double(0x0300_0020, move |_, a| {
                if a[1] == 0 { shape } else { 0u32 }.into_ret()
            });
            e.register_double(0x0300_0024, |e, a| (2.0 * e.mem.f32(a[1]) + 3.0).into_ret());
            args![mediator, direction, 0u32, items, 2i32, low, high].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmoppcachedshapemediator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{shape_bounds_ops, HAVOK};

    #[test]
    fn hkp_mopp_cached_shape_mediator_project_primitives() {
        Diff::new(entry!(0x00dd_5670, shape_bounds_ops::hkpmoppcachedshapemediator::hkp_mopp_cached_shape_mediator_project_primitives(Ptr, u32, i32, Ptr, i32, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let low = e.mem.alloc(4);
                let high = e.mem.alloc(4);
                let mediator = e.mem.alloc(32);
                let items = e.mem.alloc(60);
                let records = e.mem.alloc(0x144);
                e.mem.set_u32(mediator + 8, records);
                for (i, (a, b)) in [(-1.0, 2.0), (-5.0, 1.0), (0.0, 7.0)]
                    .into_iter()
                    .enumerate()
                {
                    let n = i as u32;
                    e.mem.set_u32(items + 4 + 20 * n, n);
                    e.mem.set_f32(records + 12 + n * 0x6c, a);
                    e.mem.set_f32(records + 16 + n * 0x6c, b);
                }
                args![mediator, 0u32, 1i32, items, 3i32, low, high].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_mopp_cached_shape_mediator_find_extents() {
        Diff::new(entry!(0x00dd_58d0, shape_bounds_ops::hkpmoppcachedshapemediator::hkp_mopp_cached_shape_mediator_find_extents(Ptr, u32, i32, Ptr, i32, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let low = e.mem.alloc(4);
                let high = e.mem.alloc(4);
                let mediator = e.mem.alloc(32);
                let items = e.mem.alloc(60);
                let records = e.mem.alloc(0x144);
                e.mem.set_u32(mediator + 8, records);
                for (i, (a, b)) in [(-1.0, 2.0), (-5.0, 1.0), (0.0, 7.0)]
                    .into_iter()
                    .enumerate()
                {
                    let n = i as u32;
                    e.mem.set_u32(items + 4 + 20 * n, n);
                    e.mem.set_f32(records + 12 + n * 0x6c, a);
                    e.mem.set_f32(records + 16 + n * 0x6c, b);
                }
                args![mediator, 0u32, 1i32, items, 3i32, low, high].to_vec()
            })
            .run()
            .assert_same();
    }
}
