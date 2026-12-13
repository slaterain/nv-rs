//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpmultirayconvexagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{ray_contacts_ops, HAVOK};

    #[test]
    fn hkp_multi_ray_convex_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_78e0,
            ray_contacts_ops::hkpmultirayconvexagent::hkp_multi_ray_convex_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(32);
            e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
            let agent = e.mem.alloc(0x200);
            let a = e.mem.alloc(32);
            let b = e.mem.alloc(32);
            let input = e.mem.alloc(0x100);
            let output = e.mem.alloc(0x3100);
            let first = e.mem.alloc(0x200);
            let second = e.mem.alloc(0x100);
            let transform = e.mem.alloc(64);
            for i in 0..3 {
                e.mem.set_f32(transform + i * 20, 1.0);
            }
            e.mem.set_u32(a, first);
            e.mem.set_u32(b, second);
            e.mem.set_u32(a + 8, transform);
            e.mem.set_u32(b + 8, transform);
            let rays = e.mem.alloc(32);
            let ids = e.mem.alloc(4);
            let table = e.mem.alloc(48);
            let owner = e.mem.alloc(8);
            e.mem.set_u32(owner, table);
            e.mem.set_u32(agent + 8, owner);
            e.mem.set_u32(agent + 12, ids);
            e.mem.set_u16(ids, 7);
            e.mem.set_u32(first + 16, rays);
            e.mem.set_u32(first + 20, 1);
            e.mem.set_f32(rays + 16, 4.0);
            e.mem.set_u32(second, table);
            e.mem.set_u32(table + 32, 0x0300_0010);
            e.mem.set_u32(table + 20, 0x0300_0014);
            e.register_double(0x0300_0010, |e, a| {
                e.mem.set_u8(a[1], 0);
                Ret::default()
            });
            e.register_double(0x0300_0014, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![agent, a, b, input, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_process_collision() {
        Diff::new(entry!(0x00d3_7c10, ray_contacts_ops::hkpmultirayconvexagent::hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let agent = e.mem.alloc(0x200);
                let a = e.mem.alloc(32);
                let b = e.mem.alloc(32);
                let input = e.mem.alloc(0x100);
                let output = e.mem.alloc(0x3100);
                let first = e.mem.alloc(0x200);
                let second = e.mem.alloc(0x100);
                let transform = e.mem.alloc(64);
                for i in 0..3 {
                    e.mem.set_f32(transform + i * 20, 1.0);
                }
                e.mem.set_u32(a, first);
                e.mem.set_u32(b, second);
                e.mem.set_u32(a + 8, transform);
                e.mem.set_u32(b + 8, transform);
                let rays = e.mem.alloc(32);
                let ids = e.mem.alloc(4);
                let table = e.mem.alloc(48);
                let owner = e.mem.alloc(8);
                e.mem.set_u32(owner, table);
                e.mem.set_u32(agent + 8, owner);
                e.mem.set_u32(agent + 12, ids);
                e.mem.set_u16(ids, 7);
                e.mem.set_u32(first + 16, rays);
                e.mem.set_u32(first + 20, 1);
                e.mem.set_f32(rays + 16, 4.0);
                e.mem.set_u32(second, table);
                e.mem.set_u32(table + 32, 0x0300_0010);
                e.mem.set_u32(table + 20, 0x0300_0014);
                e.register_double(0x0300_0010, |e, a| {
                    e.mem.set_u8(a[1], 0);
                    Ret::default()
                });
                e.register_double(0x0300_0014, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![agent, b, a, input, output].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmultispheretriangleagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{ray_contacts_ops, HAVOK};

    #[test]
    fn hkp_multi_sphere_triangle_agent_process_collision() {
        Diff::new(entry!(0x00d3_8b00, ray_contacts_ops::hkpmultispheretriangleagent::hkp_multi_sphere_triangle_agent_process_collision(Ptr, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let agent = e.mem.alloc(0x200);
                let a = e.mem.alloc(32);
                let b = e.mem.alloc(32);
                let input = e.mem.alloc(0x100);
                let output = e.mem.alloc(0x3100);
                let first = e.mem.alloc(0x200);
                let second = e.mem.alloc(0x100);
                let transform = e.mem.alloc(64);
                for i in 0..3 {
                    e.mem.set_f32(transform + i * 20, 1.0);
                }
                e.mem.set_u32(a, first);
                e.mem.set_u32(b, second);
                e.mem.set_u32(a + 8, transform);
                e.mem.set_u32(b + 8, transform);
                args![agent, a, b, input, output].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmultirayshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::ray_contacts_ops;

    #[test]
    fn initialize_ray_shape() {
        Diff::new(entry!(0x00e3_c680, ray_contacts_ops::hkpmultirayshape::initialize_ray_shape(Ptr, Ptr, i32, f32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let shape = e.mem.alloc(48);
                let rays = e.mem.alloc(32);
                e.mem.set_f32(rays + 16, 4.0);
                let router = e.mem.alloc(32);
                let data = e.mem.alloc(64);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                e.register_double(0x00c9_08c0, move |e, a| {
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, 2);
                    Ret::default()
                });
                args![shape, rays, 1i32, 0.5f32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00c9_08c0]).run()
            .assert_same();
    }
}
