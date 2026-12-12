//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkalookatiksolver {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::look_at_ops;
    const ABSOLUTE_MASK: u32 = 0x0101_7d10;
    const COMPARE_TOLERANCE: u32 = 0x0101_7d00;
    const CRT_ARC_COSINE: u32 = 0x00ec_a1d0;
    const CRT_FIRST_TRIG: u32 = 0x00ec_9f70;
    const CRT_SECOND_TRIG: u32 = 0x00ec_a0a0;
    const CRT_SQUARE_ROOT: u32 = 0x00ec_6040;
    const HK_ARC_COSINE: u32 = 0x00c7_4a70;
    const MATRIX_TRANSPOSE: u32 = 0x00cd_4ba0;
    const MINIMUM_LENGTH: u32 = 0x0103_2980;
    const NEGATIVE_HALVES: u32 = 0x010c_71e0;
    const OPEN_LOWER_BOUND: u32 = 0x0104_e148;
    const OPEN_UPPER_BOUND: u32 = 0x0104_da48;
    const PAIR_ANGLE: u32 = 0x00ce_00f0;
    const PI_FLOAT: u32 = 0x0102_b3c8;
    const QUATERNION_ROLL: u32 = 0x00ce_0ca0;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const RATIO_ANGLE: u32 = 0x00ce_0c40;
    const ROLL_FIRST_FACTOR: u32 = 0x0101_1590;
    const ROLL_SECOND_FACTOR: u32 = 0x0101_1588;
    const ROOT_HALF: u32 = 0x0101_6248;
    const ROOT_THREE: u32 = 0x0101_7718;
    const SET_AXIS_ANGLE: u32 = 0x00cb_2450;
    const UNIT_FLOAT: u32 = 0x0101_2068;
    const VECTOR_SET_MUL3: u32 = 0x00c7_f750;
    fn get(e: &Engine, address: u32) -> [f32; 4] {
        [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
    }
    fn put(e: &mut Engine, address: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }
    fn wide(a: &[u32]) -> f64 {
        f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32))
    }
    fn words(hex: &str) -> Vec<u32> {
        (0..hex.len() / 8)
            .map(|i| {
                u32::from_be_bytes(
                    u32::from_str_radix(&hex[i * 8..i * 8 + 8], 16)
                        .unwrap()
                        .to_le_bytes(),
                )
            })
            .collect()
    }
    #[test]
    fn hka_look_at_ik_solver_solve() {
        Diff::new(entry!(
            0x00ce_0290,
            look_at_ops::hkalookatiksolver::hka_look_at_ik_solver_solve(Ptr, Ptr, Ptr, f32, Ptr, Ptr) -> Ptr
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| head_turn(e))
        .goes_by_address(&[0x00cb_2450,0x00c7_4a70,0x00ce_0ca0,0x00c6_6320])
        .run()
        .assert_same();
    }
    fn head_turn(e: &mut Engine) -> Vec<u32> {
        e.map(0x0100_0000, 0x0030_0000);

        for lane in 0..4 {
            e.mem.set_f32(NEGATIVE_HALVES + 4 * lane, -0.5);
            e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.set_global(ROOT_THREE, 3.0f32);
        e.set_global(ROOT_HALF, 0.5f32);
        e.set_global(UNIT_FLOAT, 1.0f32);
        e.set_global(PI_FLOAT, std::f32::consts::PI);
        e.set_global(OPEN_UPPER_BOUND, f32::MAX);
        e.set_global(OPEN_LOWER_BOUND, -f32::MAX);
        e.set_global(ROLL_FIRST_FACTOR, 0.0f64);
        e.set_global(ROLL_SECOND_FACTOR, 1.0f64);
        e.set_global(COMPARE_TOLERANCE, 0.001f32);
        e.mem.set_f64(MINIMUM_LENGTH, f64::from(0.0001f32));
        for address in [
            CRT_FIRST_TRIG,
            CRT_SECOND_TRIG,
            CRT_ARC_COSINE,
            CRT_SQUARE_ROOT,
        ] {
            e.register_double(address, move |_, a| {
                let value = wide(a);
                let answer = match address {
                    CRT_FIRST_TRIG => value.cos(),
                    CRT_SECOND_TRIG => value.sin(),
                    CRT_ARC_COSINE => value.acos(),
                    _ => value.sqrt(),
                };
                Ret {
                    st0: answer,
                    ..Ret::default()
                }
            });
        }
        e.register_double(RATIO_ANGLE, move |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])).asin(),
            ..Ret::default()
        });
        e.register_double(PAIR_ANGLE, move |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))),
            ..Ret::default()
        });
        e.register_double(HK_ARC_COSINE, move |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])).acos(),
            ..Ret::default()
        });
        e.register_double(SET_AXIS_ANGLE, move |e, a| {
            let axis = get(e, a[1]);
            let half = f32::from_bits(a[2]) / 2.0;
            let (sine, cosine) = (half.sin(), half.cos());
            put(
                e,
                a[0],
                [axis[0] * sine, axis[1] * sine, axis[2] * sine, cosine],
            );
            Ret::default()
        });
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            let (p, q) = (get(e, a[1]), get(e, a[2]));
            put(
                e,
                a[0],
                [
                    p[3] * q[0] + p[0] * q[3] + p[1] * q[2] - p[2] * q[1],
                    p[3] * q[1] - p[0] * q[2] + p[1] * q[3] + p[2] * q[0],
                    p[3] * q[2] + p[0] * q[1] - p[1] * q[0] + p[2] * q[3],
                    p[3] * q[3] - p[0] * q[0] - p[1] * q[1] - p[2] * q[2],
                ],
            );
            Ret::default()
        });
        e.register_double(MATRIX_TRANSPOSE, move |e, a| {
            let columns = [0, 0x10, 0x20].map(|offset| get(e, a[1] + offset));
            for (row, offset) in [0u32, 0x10, 0x20].into_iter().enumerate() {
                put(
                    e,
                    a[0] + offset,
                    [columns[0][row], columns[1][row], columns[2][row], 0.0],
                );
            }
            Ret::default()
        });
        e.register_double(VECTOR_SET_MUL3, move |e, a| {
            let columns = [0, 0x10, 0x20].map(|offset| get(e, a[1] + offset));
            let v = get(e, a[2]);
            let lane =
                |i: usize| columns[0][i] * v[0] + columns[1][i] * v[1] + columns[2][i] * v[2];
            put(e, a[0], [lane(0), lane(1), lane(2), 0.0]);
            Ret::default()
        });
        e.register_double(QUATERNION_ROLL, |_, _| Ret::default());
        let setup = e.mem.alloc(0x40);
        let target = e.mem.alloc(0x10);
        let bone = e.mem.alloc(0x20);
        let result = e.mem.alloc(4);
        for (at, hex) in [
            (setup, "1f8b3a3bbcff7f3f031cc335e0ff7fbf8c97a43fbb745b3f00000000000000006d8a413d0b5e733f3aff9cbef3c562bf920a863fe07ccd1a80fe9812d0fd9812"),
            (target, "44a20e3f25a0cb40804434410d961fc0"),
            (bone, "4ff51c3eb02f0a3f3ae23641304d5e3e90182bbd547736bf94465b3daeb7323f"),
        ] {
            for (i, w) in words(hex).into_iter().enumerate() {
                e.mem.set_u32(at + 4 * i as u32, w);
            }
        }

        args![result, setup, target, 1.0f32, bone, 0u32].to_vec()
    }
}
