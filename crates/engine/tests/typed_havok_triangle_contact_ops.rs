//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpheightfieldagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_contact_ops;

    #[test]
    fn hkp_symmetric_agent_height_field_agent_linear_cast() {
        Diff::new(entry!(0x00d3_29f0, triangle_contact_ops::hkpheightfieldagent::hkp_symmetric_agent_height_field_agent_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let input = e.mem.alloc(0x70);
                for i in 0..4u32 {
                    e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                    e.mem.set_f32(input + 0x50 + 4 * i, 1.0);
                }
                let first = e.mem.alloc(0x40);
                let second = e.mem.alloc(0x40);
                e.register_double(0x00d3_2030, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![0x1000u32, 0x2000u32, 0x3000u32, input, first, second].to_vec()
            })
            .goes_by_address(&[0x00d3_2030]).run()
            .assert_same();
    }
}

mod hkpspheretriangleagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{triangle_contact_ops, HAVOK};

    #[test]
    fn find_triangle_contact() {
        Diff::new(entry!(0x00d3_d520, triangle_contact_ops::hkpspheretriangleagent::find_triangle_contact(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let a = e.mem.alloc(16);
                let b = e.mem.alloc(16);
                for body in [a, b] {
                    let shape = e.mem.alloc(0x60);
                    let matrix = e.mem.alloc(0x40);
                    e.mem.set_u32(body, shape);
                    e.mem.set_u32(body + 8, matrix);
                    e.mem
                        .set_f32(shape + 0x10, if body == a { 1.0 } else { 0.5 });
                    for i in 0..3u32 {
                        e.mem.set_f32(matrix + 20 * i, 1.0);
                        e.mem.set_f32(shape + 0x20 + 20 * i, 1.0);
                    }
                }
                let input = e.mem.alloc(16);
                e.mem.set_f32(input + 8, 0.1);
                let out = e.mem.alloc(32);
                e.register_double(0x00cd_7850, |e, a| {
                    e.mem.set_f32(a[3] + 4, 0.6);
                    e.mem.set_f32(a[3] + 8, 0.8);
                    e.mem.set_f32(a[3] + 16, 1.0);
                    0u32.into_ret()
                });
                args![a, b, input, 0x5555u32, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
