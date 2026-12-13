//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpballsocketchaindata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::chain_jacobian_ops;
    const CHAIN_JACOBIAN: u32 = 0x00dd_0ad0;
    const JACOBIAN_CURSOR: u32 = 0x00dd_13c0;
    const LINK_JACOBIAN: u32 = 0x00dc_fc00;
    const LOAD_ACCUMULATORS: u32 = 0x00dc_ee70;
    const PREPARE_PASS: u32 = 0x00d6_f2b0;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn hkp_ball_socket_chain_data_build_jacobian() {
        Diff::new(entry!(
            0x00d5_3e80,
            chain_jacobian_ops::hkpballsocketchaindata::hkp_ball_socket_chain_data_build_jacobian(
                Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let router = e.mem.alloc(32);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(PREPARE_PASS, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(JACOBIAN_CURSOR, |_, _| Ret {
                eax: 0x9000,
                ..Ret::default()
            });
            e.register_double(LOAD_ACCUMULATORS, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(LINK_JACOBIAN, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(CHAIN_JACOBIAN, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            let count = 3u32;
            let this = e.mem.alloc(0x40);
            let pairs = e.mem.alloc(0x20 * count);
            for i in 0..count {
                let pair = pairs + 0x20 * i;
                store_vec(e, pair, [i as f32 + 1.0, 0.0, 1.0, 0.0]);
                store_vec(e, pair + 0x10, [0.0, i as f32 + 1.0, 2.0, 0.0]);
            }
            e.mem.set_u32(this + 0x18, pairs);
            e.mem.set_f32(this + 0x24, 0.5);
            e.mem.set_f32(this + 0x28, 0.25);
            e.mem.set_f32(this + 0x2c, 0.125);
            e.mem.set_u32(this + 0x30, 0x7f80_0001);
            let bodies: Vec<u32> = (0..count)
                .map(|i| {
                    let body = e.mem.alloc(0x130);
                    e.mem.set_u32(body + 0xa4, 100 + i);
                    for row in 0..3 {
                        let mut unit = [0.0f32; 4];
                        unit[row] = 1.0;
                        store_vec(e, body + 0xf0 + 0x10 * row as u32, unit);
                    }
                    store_vec(
                        e,
                        body + 0x120,
                        [i as f32, 2.0 * i as f32, 3.0 * i as f32, 1.0],
                    );
                    body
                })
                .collect();
            let list = e.mem.alloc(4 * count);
            for (i, body) in bodies.iter().enumerate() {
                e.mem.set_u32(list + 4 * i as u32, *body);
            }
            let instance_body = e.mem.alloc(0xb0);
            e.mem.set_u32(instance_body + 0xa4, 40);
            let instance = e.mem.alloc(0x50);
            e.mem.set_u32(instance + 0x14, instance_body);
            e.mem.set_u32(instance + 0x38, list);
            e.mem.set_u32(instance + 0x3c, count);
            let input = e.mem.alloc(0x90);
            for i in 0..0x20 {
                e.mem.set_u32(input + 4 * i, 0x1000 + i);
            }
            e.mem.set_u32(input + 0x30, 1000);
            e.mem.set_u32(input + 0x60, instance);
            e.mem.set_u32(input + 0x64, 7);
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(output, 0x5000);

            args![this, input, output].to_vec()
        })
        .goes_by_address(&[
            0x00d6_f2b0,
            0x00dd_13c0,
            0x00c8_5750,
            0x00dc_ee70,
            0x00dc_fc00,
        ])
        .run()
        .assert_same();
    }
}

mod hkpstiffspringchaindata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::chain_jacobian_ops;
    const CHAIN_JACOBIAN: u32 = 0x00dd_1180;
    const JACOBIAN_CURSOR: u32 = 0x00dd_13b0;
    const LINK_JACOBIAN: u32 = 0x00dc_f720;
    const LOAD_ACCUMULATORS: u32 = 0x00dc_ee70;
    const PREPARE_PASS: u32 = 0x00d6_f2b0;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hkp_stiff_spring_chain_data_build_jacobian() {
        Diff::new(entry!(
            0x00e3_b0f0,
            chain_jacobian_ops::hkpstiffspringchaindata::hkp_stiff_spring_chain_data_build_jacobian(
                Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let router = e.mem.alloc(32);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(PREPARE_PASS, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(JACOBIAN_CURSOR, |_, _| Ret {
                eax: 0x9000,
                ..Ret::default()
            });
            e.register_double(LOAD_ACCUMULATORS, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(LINK_JACOBIAN, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(CHAIN_JACOBIAN, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            let translations = &[[0.0f32; 4], [0.0, 3.0, 0.0, 0.5], [0.0, 3.0, 0.0, 0.5]];
            let links = &[
                ([4.0f32, 0.0, 0.0, 0.0], [0.0f32; 4], 7.0f32),
                ([1.0, 1.0, 1.0, 0.0], [1.0, 1.0, 1.0, 0.0], 2.5),
            ];
            e.register_double(SET_TRANSFORMED_POS, |e, a| {
                let p = load_vec(e, a[2]);
                let q = load_vec(e, a[1] + 0x30);
                let moved = std::array::from_fn(|i| p[i] + q[i]);
                store_vec(e, a[0], moved);
                Ret::default()
            });
            let this = e.mem.alloc(0x40);
            let array = e.mem.alloc(0x30 * links.len().max(1) as u32);
            for (i, (first, second, distance)) in links.iter().enumerate() {
                let link = array + 0x30 * i as u32;
                store_vec(e, link, *first);
                store_vec(e, link + 0x10, *second);
                e.mem.set_f32(link + 0x20, *distance);
            }
            e.mem.set_u32(this + 0x18, array);
            e.mem.set_f32(this + 0x24, 0.5);
            e.mem.set_f32(this + 0x28, 0.25);
            e.mem.set_u32(this + 0x2c, 0x7f80_0001);
            let bodies: Vec<u32> = translations
                .iter()
                .enumerate()
                .map(|(i, translation)| {
                    let body = e.mem.alloc(0x130);
                    e.mem.set_u32(body + 0xa4, 100 + i as u32);
                    store_vec(e, body + 0x120, *translation);
                    body
                })
                .collect();
            let list = e.mem.alloc(4 * bodies.len() as u32);
            for (i, body) in bodies.iter().enumerate() {
                e.mem.set_u32(list + 4 * i as u32, *body);
            }
            let instance_body = e.mem.alloc(0xb0);
            e.mem.set_u32(instance_body + 0xa4, 40);
            let instance = e.mem.alloc(0x50);
            e.mem.set_u32(instance + 0x14, instance_body);
            e.mem.set_u32(instance + 0x38, list);
            e.mem.set_u32(instance + 0x3c, bodies.len() as u32);
            let input = e.mem.alloc(0x90);
            for i in 0..0x20 {
                e.mem.set_u32(input + 4 * i, 0x1000 + i);
            }
            e.mem.set_u32(input + 0x30, 1000);
            e.mem.set_u32(input + 0x60, instance);
            e.mem.set_u32(input + 0x64, 7);
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(output, 0x5000);

            args![this, input, output].to_vec()
        })
        .goes_by_address(&[
            0x00d6_f2b0,
            0x00dd_13b0,
            0x00c8_5750,
            0x00c7_f640,
            0x00dc_ee70,
            0x00dc_f720,
            0x00dd_1180,
        ])
        .run()
        .assert_same();
    }
}
