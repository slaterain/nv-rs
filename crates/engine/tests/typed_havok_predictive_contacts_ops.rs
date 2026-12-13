//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkppredgskcylinderagent3 {
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::predictive_contacts_ops;
    const CAPSULE_CONSTRUCT: u32 = 0x00d2_2590;
    const CAPSULE_MARGIN: u32 = 0x010c_f218;
    const CHECK_AGAIN_LIMIT: u32 = 0x0101_ffa0;
    const CYLINDER_RADIUS: u32 = 0x00d5_71a0;
    const MANIFOLD_CLEANUP: u32 = 0x00da_d640;
    const MANIFOLD_FINISH: u32 = 0x00da_e3a0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PROCESS_NO_TIME_OF_IMPACT: u32 = 0x00db_4180;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SELECT_DISTANCE: u32 = 0x0101_3ea4;
    const SELECT_LIMIT: u32 = 0x0103_c7c8;
    const SEPARATING_NORMAL: u32 = 0x00d4_1930;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const TIME_OF_IMPACT: u32 = 0x00db_60c0;
    const ALLOCATE: u32 = 0x0900_0100;
    const POINTS_A: u32 = 0x0900_0200;
    const POINTS_B: u32 = 0x0900_0210;
    fn body(e: &mut Engine, shape: u32, word2: u32) -> u32 {
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, word2);
        body
    }
    fn shape(e: &mut Engine, radius: f32) -> u32 {
        let shape = e.mem.alloc(0x60);
        e.mem.set_f32(shape + 0x10, radius);
        store_vec(e, shape + 0x30, [0.0, 0.0, 2.0, 0.0]);
        shape
    }
    pub(crate) fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
        std::array::from_fn(|lane| e.mem.u32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    #[test]
    fn pred_gsk_cylinder_agent3_process() {
        Diff::new(entry!(0x00d4_0d80, predictive_contacts_ops::hkppredgskcylinderagent3::pred_gsk_cylinder_agent3_process(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                for page in [
                    0x0101_1000,
                    0x0101_3000,
                    0x0101_6000,
                    0x0101_7000,
                    0x0101_f000,
                    0x0103_c000,
                    0x010c_f000,
                    0x0126_8000,
                ] {
                    e.map(page, 0x1000);
                }
                e.mem.set_f32(ZERO_F32, 0.0);
                e.mem.set_f32(THREE_F32, 3.0);
                e.mem.set_f32(HALF_F32, 0.5);
                e.mem.set_f32(SELECT_DISTANCE, 0.01);
                e.mem.set_f64(CHECK_AGAIN_LIMIT, 0.1);
                e.mem.set_f64(SELECT_LIMIT, 0.05);
                e.mem.set_f64(CAPSULE_MARGIN, f64::from(0.002f32));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register_double(CYLINDER_RADIUS, |_, _| Ret {
                    st0: 0.25,
                    ..Ret::default()
                });
                e.register_double(CAPSULE_CONSTRUCT, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
                e.register_double(REMOVE_REFERENCE, |_, _| Ret::default());
                let stream = e.mem.alloc(0x100);
                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x20);
                e.mem.set_u32(PROFILE_SLOT, 3);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let rows_a = [
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [10.0, 20.0, 30.0, 0.0],
                ];
                let rows_b = [
                    [2.0, 0.0, 0.0, 0.0],
                    [0.0, 2.0, 0.0, 0.0],
                    [0.0, 0.0, 2.0, 0.0],
                    [0.0; 4],
                ];
                let mut shapes = [0; 2];
                let mut bodies = [0; 2];
                for (index, (rows, points)) in [(rows_a, POINTS_A), (rows_b, POINTS_B)]
                    .into_iter()
                    .enumerate()
                {
                    let vtable = e.mem.alloc(0x80);
                    e.mem.set_u32(vtable + 0x3c, points);
                    shapes[index] = shape(e, 0.5);
                    e.mem.set_u32(shapes[index], vtable);
                    let matrix = e.mem.alloc(0x40);
                    for (row, v) in rows.into_iter().enumerate() {
                        store_vec(e, matrix + 16 * row as u32, v);
                    }
                    bodies[index] = body(e, shapes[index], matrix);
                }
                e.register_double(POINTS_A, |e, a| {
                    for k in 0..a[2] {
                        store_vec(e, a[3] + 16 * k, [k as f32 + 1.0, 2.0, 3.0, 0.0]);
                    }
                    Ret::default()
                });
                e.register_double(POINTS_B, |e, a| {
                    for k in 0..a[2] {
                        store_vec(e, a[3] + 16 * k, [k as f32 + 10.0, 2.0, 3.0, 0.0]);
                    }
                    Ret::default()
                });
                let params = e.mem.alloc(0x40);
                e.mem.set_f32(params + 0xc, 1.0);
                e.mem.set_f32(params + 0x18, 1.0);
                e.mem.set_f32(params + 0x1c, 0.5);
                e.mem.set_f32(params + 0x28, 0.5);
                e.mem.set_f32(params + 0x2c, 2.0);
                let collision_input = e.mem.alloc(0x80);
                e.mem.set_f32(collision_input + 8, 0.1);
                e.mem.set_u32(collision_input + 0x60, params);
                let agent = e.mem.alloc(0x100);
                e.mem.set_u32(agent, bodies[0]);
                e.mem.set_u32(agent + 4, bodies[1]);
                e.mem.set_u32(agent + 0xc, collision_input);
                e.mem.set_u32(agent + 0x10, 0x7777);
                e.mem.set_f32(agent + 0x60, 0.5);
                let output = e.mem.alloc(0x3100);
                e.mem.set_u32(output, 0x1000);
                e.mem.set_u32(output + 4, 0x4444);
                let vector = e.mem.alloc(0x10);
                store_vec(e, vector, [0.0, 0.0, 1.0, 0.25]);
                let direction = e.mem.alloc(0x10);
                store_vec(e, direction, [0.0, 0.0, 1.0, 0.0]);
                let seen = e.mem.alloc(0x100);
                e.register_double(SEPARATING_NORMAL, move |e, a| {
                    let v = load_bits(e, vector);
                    store_bits(e, a[3], v);
                    Ret::default()
                });
                e.register_double(SET_ROTATED_DIR, move |e, a| {
                    let input = load_bits(e, a[2]);
                    store_bits(e, seen, input);
                    let v = load_bits(e, direction);
                    store_bits(e, a[0], v);
                    Ret::default()
                });
                e.register_double(MANIFOLD_CLEANUP, |_, _| Ret::default());
                e.register_double(TIME_OF_IMPACT, |_, _| Ret::default());
                e.register_double(MANIFOLD_FINISH, |_, _| Ret::default());
                e.register_double(PROCESS_NO_TIME_OF_IMPACT, move |e, a| {
                    for word in 0..3 {
                        e.mem
                            .set_u32(seen + 0x10 + 4 * word, e.mem.u32(a[3] + 4 * word));
                    }
                    e.mem.set_u32(seen + 0x20, e.mem.u32(a[0]));
                    e.mem.set_u32(seen + 0x24, e.mem.u32(e.mem.u32(a[0])));
                    Ret::default()
                });
                let entry=e.mem.alloc(0x10);let data=e.mem.alloc(0x40);let normal=e.mem.alloc(0x10);
                for (index, count) in [1u8, 2, 3].into_iter().enumerate() {
                    e.mem.set_u8(data + 0xc + index as u32, count);
                }

                args![agent, entry, data, normal, output].to_vec()
            })
            .goes_by_address(&[0x00d4_1930,0x00da_d640]).run()
            .assert_same();
    }
}

mod hkppredgskfagent {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::predictive_contacts_ops;
    const CALC_SEPARATING_NORMAL: u32 = 0x00da_c020;
    const COLLIDE_CALC_TOI: u32 = 0x00db_60c0;
    const EXIT_AND_EXPORT_CACHE: u32 = 0x00da_9790;
    const HALF_F64: u32 = 0x0101_1588;
    const LERP_TRANSFORM: u32 = 0x00cf_1510;
    const MANIFOLD_CLEANUP: u32 = 0x00da_d640;
    const MANIFOLD_FINISH: u32 = 0x00da_e3a0;
    const POINTS_A: u32 = 0x0900_0200;
    const POINTS_B: u32 = 0x0900_0210;
    const PROCESS_NO_TIM: u32 = 0x00da_ccd0;
    const UNQUIET_NAN: u32 = 0x7f80_0001;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn pred_gskf_agent_process_collision() {
        Diff::new(entry!(
            0x00d4_2020,
            predictive_contacts_ops::hkppredgskfagent::pred_gskf_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x0126_8000, 0x1000);
            e.mem.set_f64(HALF_F64, 0.5);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 3);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let rows_a = [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [10.0, 20.0, 30.0, 0.0],
            ];
            let rows_b = [
                [2.0, 0.0, 0.0, 0.0],
                [0.0, 2.0, 0.0, 0.0],
                [0.0, 0.0, 2.0, 0.0],
                [0.0; 4],
            ];
            let mut body = [0; 2];
            let mut shape = [0; 2];
            for index in 0..2 {
                let vtable = e.mem.alloc(0x80);
                e.mem.set_u32(vtable + 0x3c, [POINTS_A, POINTS_B][index]);
                shape[index] = e.mem.alloc(0x40);
                e.mem.set_u32(shape[index], vtable);
                let motion = e.mem.alloc(0x100);
                let rows = [rows_a, rows_b][index];
                for (row, v) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 16 * row as u32, v);
                }
                let (scale, weight, damping) = [(1.0, 2.0, 0.5), (0.5, 4.0, 0.25)][index];
                if index == 0 {
                    store_vec(e, motion + 0x50, [1.0, 0.0, 0.0, 0.0]);
                }
                e.mem.set_f32(motion + 0x5c, scale);
                e.mem.set_f32(motion + 0x9c, weight);
                e.mem.set_f32(motion + 0xa0, damping);
                body[index] = e.mem.alloc(0x20);
                e.mem.set_u32(body[index], shape[index]);
                e.mem.set_u32(body[index] + 4, 0xa4 + index as u32);
                e.mem.set_u32(body[index] + 8, motion);
            }
            e.register_double(POINTS_A, |e, a| {
                for k in 0..a[2] {
                    store_vec(e, a[3] + 16 * k, [k as f32 + 1.0, 2.0, 3.0, 0.0]);
                }
                Ret::default()
            });
            e.register_double(POINTS_B, |e, a| {
                for k in 0..a[2] {
                    store_vec(e, a[3] + 16 * k, [k as f32 + 10.0, 2.0, 3.0, 0.0]);
                }
                Ret::default()
            });
            let params = e.mem.alloc(0x40);
            e.mem.set_f32(params, 1.0);
            e.mem.set_f32(params + 0xc, 0.5);
            e.mem.set_f32(params + 0x18, 1.0);
            e.mem.set_f32(params + 0x1c, 0.5);
            e.mem.set_f32(params + 0x28, 2.0);
            e.mem.set_f32(params + 0x2c, 1.0);
            let input = e.mem.alloc(0x80);
            e.mem.set_f32(input + 8, 0.1);
            e.mem.set_f32(input + 0x50, 1.0);
            e.mem.set_f32(input + 0x54, 2.0);
            e.mem.set_f32(input + 0x58, 1.0);
            e.mem.set_u32(input + 0x60, params);
            let this = e.mem.alloc(0x80);
            e.mem.set_f32(this + 0x18, 1.0);
            e.mem.set_f32(this + 0x1c, 4.0);
            store_vec(e, this + 0x20, [2.0, 0.0, 0.0, 0.0]);
            e.mem.set_f32(this + 0x2c, 10.0);
            e.mem.set_u32(this + 8, 0x5555);
            e.mem.set_u8(this + 0x14, 2);
            e.mem.set_u8(this + 0x15, 1);
            e.mem.set_u8(this + 0x16, 0x31);
            e.mem.set_u8(this + 0x30, 2);
            e.mem.set_u8(this + 0x31, 1);
            let output = e.mem.alloc(0x40);
            e.mem.set_u32(output + 4, 0x4444);
            for address in [
                MANIFOLD_CLEANUP,
                COLLIDE_CALC_TOI,
                MANIFOLD_FINISH,
                PROCESS_NO_TIM,
                EXIT_AND_EXPORT_CACHE,
                LERP_TRANSFORM,
                CALC_SEPARATING_NORMAL,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            e.mem.set_f32(this + 0x18, 0.5);
            e.mem.set_u32(input + 0x54, UNQUIET_NAN);

            args![this, body[0], body[1], input, output].to_vec()
        })
        .goes_by_address(&[0x00da_ccd0])
        .run()
        .assert_same();
    }
}
