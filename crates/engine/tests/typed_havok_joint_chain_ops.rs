//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkatwojointsiksolver {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::joint_chain_ops;
    const ACCESS_BONE_MODEL_SPACE: u32 = 0x00cd_ad80;
    const ACOS: u32 = 0x00c7_4a70;
    const CALCULATE_BONE_MODEL_SPACE: u32 = 0x00cd_a180;
    const COPY_TRANSFORM: u32 = 0x00c6_cd30;
    const HALF_F64: u32 = 0x0101_1588;
    const IDENTITY_ROTATION: u32 = 0x010c_71b0;
    const LOWER_BOUND: u32 = 0x010c_b650;
    const MASK_XYZ: u32 = 0x010c_4c10;
    const MINUS_HALF_LANES: u32 = 0x010c_71e0;
    const MINUS_TWO_F64: u32 = 0x0106_d4c8;
    const ONE_F32: u32 = 0x0101_2068;
    const ONE_LANES: u32 = 0x010c_7170;
    const OPPOSITE_DIRECTIONS: u32 = 0x00cb_2700;
    const QUATERNION_PRODUCT: u32 = 0x00c7_4ac0;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const SCALE_QUATERNION: u32 = 0x0056_11c0;
    const SET_AXIS_ANGLE: u32 = 0x00cb_2450;
    const SET_SLERP: u32 = 0x00cb_2850;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f7a0;
    const SIGN_BITS: u32 = 0x010c_44d0;
    const SIGN_BITS_XYZ: u32 = 0x010c_4c00;
    const UPPER_BOUND: u32 = 0x0109_deb0;
    const X87_SQRT: u32 = 0x00ec_6040;
    pub(crate) fn add4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }
    pub(crate) fn copy_vec(e: &mut Engine, from: u32, to: u32) {
        for lane in 0..4 {
            let word = e.mem.u32(from + 4 * lane);
            e.mem.set_u32(to + 4 * lane, word);
        }
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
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
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }
    fn hamilton(a: Vec4, b: Vec4) -> Vec4 {
        [
            a[3] * b[0] + b[3] * a[0] + (a[1] * b[2] - a[2] * b[1]),
            a[3] * b[1] + b[3] * a[1] + (a[2] * b[0] - a[0] * b[2]),
            a[3] * b[2] + b[3] * a[2] + (a[0] * b[1] - a[1] * b[0]),
            a[3] * b[3] - (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]),
        ]
    }

    #[test]
    fn hka_two_joints_ik_solver_solve() {
        Diff::new(entry!(0x00cd_bae0, joint_chain_ops::hkatwojointsiksolver::hka_two_joints_ik_solver_solve(u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f64(HALF_F64, 0.5);
                e.mem.set_f64(LOWER_BOUND, -0.999999);
                e.mem.set_f64(UPPER_BOUND, 0.999999);
                e.mem.set_f32(ZERO_F32, 0.0);
                e.mem.set_f32(THREE_F32, 3.0);
                e.mem.set_f32(HALF_F32, 0.5);
                for (lane, value) in [0.0f32, 0.0, 0.0, 1.0].into_iter().enumerate() {
                    e.mem.set_f32(IDENTITY_ROTATION + 4 * lane as u32, value);
                }
                e.register_double(X87_SQRT, |_, a| {
                    let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                    Ret {
                        st0: value.sqrt(),
                        ..Ret::default()
                    }
                });
                e.register_double(OPPOSITE_DIRECTIONS, |_, _| Ret::default());
                const CHAIN: [Vec4; 6] = [
                    [0.0; 4],
                    [0.0; 4],
                    [1.0, 0.0, 0.0, 0.0],
                    [2.0, 0.0, 0.0, 0.0],
                    [3.0, 0.0, 0.0, 0.0],
                    [0.0, 5.0, 0.0, 0.0],
                ];
                let positions = CHAIN;
                store_vec(e, MINUS_HALF_LANES, [-0.5; 4]);
                store_vec(e, ONE_LANES, [1.0; 4]);
                store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
                store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
                e.mem.set_f32(ONE_F32, 1.0);
                e.mem.set_f64(MINUS_TWO_F64, -2.0);
                let skeleton = e.mem.alloc(0x20);
                let parents = e.mem.alloc(12);
                for (bone, parent) in [-1i16, 0, 1, 2, 3, 0].into_iter().enumerate() {
                    e.mem.set_i16(parents + 2 * bone as u32, parent);
                }
                e.mem.set_u32(skeleton + 0xc, parents);
                e.mem.set_u32(skeleton + 0x1c, 6);
                let local = e.mem.alloc(6 * 0x30);
                let models = e.mem.alloc(6 * 0x30);
                let flags = e.mem.alloc(6 * 4);
                for (bone, position) in positions.into_iter().enumerate() {
                    let at = models + 0x30 * bone as u32;
                    store_vec(e, at, position);
                    store_vec(e, at + 0x10, [0.0, 0.0, 0.0, 1.0]);
                    store_vec(e, at + 0x20, [1.0; 4]);
                }
                let pose = e.mem.alloc(0x38);
                e.mem.set_u32(pose, skeleton);
                e.mem.set_u32(pose + 4, local);
                e.mem.set_u32(pose + 0x10, models);
                e.mem.set_u32(pose + 0x1c, flags);
                e.mem.set_u8(pose + 0x28, 1);
                e.mem.set_u8(pose + 0x29, 1);
                let setup = e.mem.alloc(0x90);
                for (offset, bone) in [(0, 1i16), (2, 2), (4, 3), (6, -1), (8, -1)] {
                    e.mem.set_i16(setup + offset, bone);
                }
                store_vec(e, setup + 0x10, [0.0, 0.0, 1.0, 0.0]);
                for (offset, value) in [
                    (0x20, -1.0f32),
                    (0x24, 1.0),
                    (0x28, 1.0),
                    (0x2c, 1.0),
                    (0x30, 0.25),
                ] {
                    e.mem.set_f32(setup + offset, value);
                }
                store_vec(e, setup + 0x40, [1.0, 1.0, 0.0, 0.0]);
                store_vec(e, setup + 0x50, [0.0, 0.0, 0.0, 1.0]);
                store_vec(e, setup + 0x70, [0.0, 0.0, 0.0, 1.0]);
                let stream = e.mem.alloc(0x10);
                let records = e.mem.alloc(0x100);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records);
                e.set_global(PROFILE_SLOT, 7u32);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });

                for address in [CALCULATE_BONE_MODEL_SPACE, ACCESS_BONE_MODEL_SPACE] {
                    e.register_double(address, |e, a| Ret {
                        eax: e.mem.u32(a[0] + 0x10) + a[1] * 0x30,
                        ..Ret::default()
                    });
                }
                e.register_double(QUATERNION_SET_MUL, |e, a| {
                    let product = hamilton(load_vec(e, a[1]), load_vec(e, a[2]));
                    store_vec(e, a[0], product);
                    Ret::default()
                });

                e.register_double(SET_TRANSFORMED_POS, |e, a| {
                    let moved = add4(load_vec(e, a[1]), load_vec(e, a[2]));
                    store_vec(e, a[0], moved);
                    Ret::default()
                });
                e.register_double(SCALE_QUATERNION, |_, _| Ret::default());
                e.register_double(ACOS, |_, a| Ret {
                    st0: f64::from(f32::from_bits(a[0]).acos()),
                    ..Ret::default()
                });
                e.register_double(SET_AXIS_ANGLE, |e, a| {
                    let half = f64::from(f32::from_bits(a[2])) / 2.0;
                    let axis = load_vec(e, a[1]);
                    let sine = half.sin() as f32;
                    let turn = [
                        axis[0] * sine,
                        axis[1] * sine,
                        axis[2] * sine,
                        half.cos() as f32,
                    ];
                    store_vec(e, a[0], turn);
                    Ret::default()
                });
                e.register_double(SET_SLERP, |e, a| {
                    copy_vec(e, a[2], a[0]);
                    Ret::default()
                });
                e.register_double(QUATERNION_PRODUCT, |e, a| {
                    store_vec(e, a[0], [0.0, 0.0, 0.6, 0.8]);
                    Ret::default()
                });
                e.register_double(COPY_TRANSFORM, |_, _| Ret::default());
                let result = e.mem.alloc(4);
                e.mem.set_u8(setup + 0x80, 1);
                e.mem.set_f32(setup + 0x24, -0.5);
                args![result, setup, pose].to_vec()
            })
            .goes_by_address(&[0x00c7_f7a0,0x0056_11c0,0x00cd_ad80,0x00c7_4a70,0x00cb_2450,0x00c6_6320,0x00cd_b910]).run()
            .assert_same();
    }
}
