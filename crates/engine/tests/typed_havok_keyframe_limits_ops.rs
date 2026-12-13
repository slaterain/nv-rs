//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkakeyframehierarchyutility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{keyframe_limits_ops, HAVOK};
    const ABS_MASK: u32 = 0x0101_7d10;
    const ELEMENT_FILL: u32 = 0x0126_7e30;
    const NEG_HALF_LANES: u32 = 0x010c_71e0;
    const ONE_LANES: u32 = 0x010e_c7f0;
    const SIGN_BITS: u32 = 0x010c_44d0;
    const TOLERANCE: u32 = 0x0101_7d00;
    const X87_SQRT: u32 = 0x00ec_6040;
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
    fn read_vector(e: &Engine, at: u32) -> Vec4 {
        std::array::from_fn(|i| e.mem.f32(at + 4 * i as u32))
    }
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const QUATERNION_SET_SLERP: u32 = 0x00cb_2850;
    struct Rig {
        list: u32,
        cursor: u32,
        weights: u32,
        parent: u32,
        out: u32,
        bones: Vec<u32>,
    }

    /// A list of bones with the given 16-bit parent indices (and optional bone indices and
    /// factors), local transforms, a weights table (floats 0x30 bytes apart), a default parent
    /// block and room for the elements; `setMul` and `setSlerp` doubles record the results
    /// (and write `a + 2 * b` with `a.w * b.w`, and the linear interpolation from `a` to `b`).
    fn rig(
        e: &mut Engine,
        parents: &[i16],
        indices: Option<&[i32]>,
        factors: Option<&[f32]>,
        weights: &[f32],
    ) -> Rig {
        let count = parents.len() as u32;
        let list = e.mem.alloc(0x20);
        let bones_array = e.mem.alloc(4 * count);
        let parent_array = e.mem.alloc(2 * count + 2);
        e.mem.set_u32(list, count);
        e.mem.set_u32(list + 4, bones_array);
        e.mem.set_u32(list + 8, parent_array);
        let mut bones = Vec::new();
        for (k, parent) in parents.iter().enumerate() {
            let bone = e.mem.alloc(0x200);
            e.mem.set_u32(bones_array + 4 * k as u32, bone);
            e.mem.set_u16(parent_array + 2 * k as u32, *parent as u16);
            bones.push(bone);
        }
        if let Some(indices) = indices {
            let array = e.mem.alloc(4 * count);
            for (k, index) in indices.iter().enumerate() {
                e.mem.set_u32(array + 4 * k as u32, *index as u32);
            }
            e.mem.set_u32(list + 0xc, array);
        }
        if let Some(factors) = factors {
            let array = e.mem.alloc(4 * count);
            for (k, factor) in factors.iter().enumerate() {
                e.mem.set_f32(array + 4 * k as u32, *factor);
            }
            e.mem.set_u32(list + 0x10, array);
        }
        let weights_base = e.mem.alloc(0x30 * weights.len() as u32);
        for (k, weight) in weights.iter().enumerate() {
            e.mem.set_f32(weights_base + 0x30 * k as u32, *weight);
        }
        let cursor = e.mem.alloc(0x30 * count);
        let parent = e.mem.alloc(0x30);
        store_vec(e, parent, [10.0, 0.0, 0.0, 1.0]);
        store_vec(e, parent + 0x10, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, parent + 0x20, [2.0, 2.0, 2.0, 1.0]);
        let out = e.mem.alloc(0x60 * count + 0x40);
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            let (p, q) = (read_vector(e, a[1]), read_vector(e, a[2]));
            store_vec(
                e,
                a[0],
                [
                    p[0] + 2.0 * q[0],
                    p[1] + 2.0 * q[1],
                    p[2] + 2.0 * q[2],
                    p[3] * q[3],
                ],
            );
            Ret::default()
        });
        e.register_double(QUATERNION_SET_SLERP, move |e, a| {
            let (p, q, t) = (
                read_vector(e, a[1]),
                read_vector(e, a[2]),
                f32::from_bits(a[3]),
            );
            store_vec(
                e,
                a[0],
                std::array::from_fn(|lane| p[lane] + t * (q[lane] - p[lane])),
            );
            Ret::default()
        });
        Rig {
            list,
            cursor,
            weights: weights_base,
            parent,
            out,
            bones,
        }
    }
    fn two_bones(e: &mut Engine, weights: &[f32], factors: Option<&[f32]>) -> Rig {
        let rig = rig(e, &[-1, 0], None, factors, weights);
        store_vec(e, rig.cursor, [1.0, 2.0, 3.0, 0.0]);
        store_vec(e, rig.cursor + 0x10, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, rig.cursor + 0x20, [1.0, 1.0, 1.0, 1.0]);
        store_vec(e, rig.cursor + 0x30, [0.0, 0.0, 5.0, 0.0]);
        store_vec(e, rig.cursor + 0x40, [0.5, 0.0, 0.0, 1.0]);
        store_vec(e, rig.cursor + 0x50, [3.0, 3.0, 3.0, 1.0]);
        store_vec(e, rig.bones[0] + 0x170, [7.0, 8.0, 9.0, 0.0]);
        store_vec(e, rig.bones[1] + 0x170, [0.0, 0.0, 1.0, 0.0]);
        rig
    }
    #[test]
    fn limit_vector_length() {
        Diff::new(entry!(
            0x00d6_b330,
            keyframe_limits_ops::hkakeyframehierarchyutility::limit_vector_length(Ptr, f32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register_double(X87_SQRT, |_, a| {
                let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                Ret {
                    st0: value.sqrt(),
                    ..Ret::default()
                }
            });
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000, 0, 0x8000_0000, 0]);
            store_vec(e, ELEMENT_FILL, [9.0, 8.0, 7.0, 6.0]);
            e.mem.set_f32(TOLERANCE, 0.001);
            store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            let v = e.mem.alloc(16);
            store_vec(e, v, [3.0, 4.0, 0.0, 0.0]);
            args![v, 2.0f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calculate_limit_ratio() {
        Diff::new(entry!(0x00d6_b3c0, keyframe_limits_ops::hkakeyframehierarchyutility::calculate_limit_ratio(Ptr, f32, f32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.register_double(X87_SQRT, |_, a| {
                    let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                    Ret {
                        st0: value.sqrt(),
                        ..Ret::default()
                    }
                });
                store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
                store_vec(e, ONE_LANES, [1.0; 4]);
                store_bits(e, SIGN_BITS, [0x8000_0000, 0, 0x8000_0000, 0]);
                store_vec(e, ELEMENT_FILL, [9.0, 8.0, 7.0, 6.0]);
                e.mem.set_f32(TOLERANCE, 0.001);
                store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
                let v = e.mem.alloc(16);
                store_vec(e, v, [3.0, 4.0, 0.0, 0.0]);
                args![v, 2.0f32, 8.0f32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn build_bone_transforms() {
        Diff::new(entry!(
            0x00d6_b510,
            keyframe_limits_ops::hkakeyframehierarchyutility::build_bone_transforms(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register_double(X87_SQRT, |_, a| {
                let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                Ret {
                    st0: value.sqrt(),
                    ..Ret::default()
                }
            });
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000, 0, 0x8000_0000, 0]);
            store_vec(e, ELEMENT_FILL, [9.0, 8.0, 7.0, 6.0]);
            e.mem.set_f32(TOLERANCE, 0.001);
            store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            let rig = two_bones(e, &[1.0, 1.0], None);
            args![rig.cursor, rig.list, rig.weights, rig.parent, rig.out].to_vec()
        })
        .goes_by_address(&[0x00c6_6320, 0x00cb_2850])
        .run()
        .assert_same();
    }

    #[test]
    fn calculate_rotation_difference() {
        Diff::new(entry!(
            0x00d6_bec0,
            keyframe_limits_ops::hkakeyframehierarchyutility::calculate_rotation_difference(
                Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register_double(X87_SQRT, |_, a| {
                let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                Ret {
                    st0: value.sqrt(),
                    ..Ret::default()
                }
            });
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000, 0, 0x8000_0000, 0]);
            store_vec(e, ELEMENT_FILL, [9.0, 8.0, 7.0, 6.0]);
            e.mem.set_f32(TOLERANCE, 0.001);
            store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            let a = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            let out = e.mem.alloc(16);
            store_vec(e, a, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, b, [0.5, 0.0, 0.0, 1.0]);
            args![a, b, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
