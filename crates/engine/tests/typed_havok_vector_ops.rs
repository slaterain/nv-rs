//! Tests with doubles for other members isolate the entry under test.
//! Full profiling streams keep host timestamps out of compared memory.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod bhknicollisionobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const OBJECT_COUNT: u32 = 0x0126_7b60;
    const ROTATION_EPSILON: u32 = 0x0101_7d00;
    const TRANSLATION_EPSILON: u32 = 0x0101_3ea4;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn the_second_lookup_reads_offset_0x88() {
        Diff::new(entry!(0x00c6_b860, vector_ops::bhknicollisionobject::the_second_lookup_reads_offset_0x88(Ptr, u32) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(OBJECT_COUNT, 0x20);
                e.map(EMPTY_FIXED_STRING, 4);
                e.map(ROTATION_EPSILON, 4);
                e.map(TRANSLATION_EPSILON, 4);
                e.register(INTERLOCKED_INCREMENT, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_add(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });
                e.register(INTERLOCKED_DECREMENT, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_sub(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });

                let node = e.mem.alloc(0x100);
                e.mem.set_f32(node + 0x84, -3.0);
                e.mem.set_f32(node + 0x88, 3.0);
                args![node, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkutilfunctions {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const INIT_THREAD: u32 = 0x00cb_b930;
    const MEMORY_SYSTEM: u32 = 0x00cb_bfc0;
    const ROUTER_CONSTRUCT: u32 = 0x00c8_5770;
    const ALLOC_D: u32 = 0x0900_0100;
    const RECORD_D: u32 = 0x0900_0304;
    fn answer(e: &mut Engine, addr: u32, value: u32) {
        e.register_double(addr, move |_, _| ret(value));
    }
    fn mark_scope(e: &mut Engine) {
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x77);
    }
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x200);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x200);
        e.mem.set_u32(object, vtable);
        object
    }
    fn quiet(e: &mut Engine, addrs: &[u32]) {
        for addr in addrs {
            e.register(*addr, |_, _| Ret::default());
        }
    }
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    #[test]
    fn do_thread_setup() {
        Diff::new(entry!(
            0x00c8_0130,
            vector_ops::bhkutilfunctions::do_thread_setup(Ptr)
        ))
        .goes_by_address(&[0x00c8_5770, 0x00cb_bfc0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_2000, 0x1000);
            e.map(0x0101_7000, 0x2000);
            e.map(0x0126_7000, 0x2000);

            mark_scope(e);
            e.register(ALLOC_D, |e, _| ret(e.mem.alloc(0x6000)));
            let allocator = object(e, &[(4, ALLOC_D)]);
            e.register_double(ROUTER_CONSTRUCT, move |e, a| {
                e.mem.set_u32(a[0] + 0x10, allocator);
                ret(a[0])
            });
            e.register(POOL_ALLOCATE, |e, _| ret(e.mem.alloc(0x40)));
            let system = object(e, &[(0xc, RECORD_D)]);
            answer(e, MEMORY_SYSTEM, system);
            quiet(
                e,
                &[
                    RECORD_D,
                    IMPORT_ENTER_CRITICAL_SECTION,
                    IMPORT_LEAVE_CRITICAL_SECTION,
                    INIT_THREAD,
                ],
            );
            let slot = e.mem.alloc(0x20);
            args![slot].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkquaternion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    const DOUBLE_HALF: u32 = 0x0101_1588;
    const DOUBLE_ONE: u32 = 0x0101_2070;
    const FLOAT_HALF: u32 = 0x0101_6248;
    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
    const FLOAT_PI: u32 = 0x0102_b3c8;
    const FLOAT_THREE: u32 = 0x0101_7718;
    const FLOAT_ZERO: u32 = 0x0101_1d78;
    const IS_OK_LENGTH_TOLERANCE: u32 = 0x0101_7d00;
    const MATH_ACOS: u32 = 0x00c7_4a70;
    const REMOVE_LOWER_LIMIT: u32 = 0x010c_8760;
    const REMOVE_UPPER_LIMIT: u32 = 0x0101_6978;
    const SLERP_THRESHOLD: u32 = 0x010c_8758;
    const VECTOR_IDENTITY: u32 = 0x010c_71b0;
    const VECTOR_IS_OK4: u32 = 0x00c7_f500;
    const VECTOR_MINUS_HALF: u32 = 0x010c_71e0;
    const VECTOR_SIGN_BITS: u32 = 0x010c_4c00;
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.into_iter().enumerate() {
            e.mem.set_u32(address + 4 * lane as u32, part.to_bits());
        }
    }
    fn vec_at(e: &mut Engine, lanes: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, lanes);
        address
    }
    #[test]
    fn accepts_unit_quaternions_only() {
        Diff::new(entry!(0x00cb_24c0, vector_ops::hkquaternion::accepts_unit_quaternions_only(Ptr, Ptr) -> Ptr))
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0020_0000);
                e.mem.set_u64(DOUBLE_ONE, 1.0f64.to_bits());
                e.mem.set_u64(DOUBLE_HALF, 0.5f64.to_bits());
                e.mem.set_u64(SLERP_THRESHOLD, 0.999f64.to_bits());
                e.mem.set_u64(REMOVE_LOWER_LIMIT, (-0.001f64).to_bits());
                e.mem.set_u64(REMOVE_UPPER_LIMIT, 0.001f64.to_bits());
                e.mem.set_f32(FLOAT_ZERO, 0.0);
                e.mem.set_f32(FLOAT_THREE, 3.0);
                e.mem.set_f32(FLOAT_HALF, 0.5);
                e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);
                e.mem.set_f32(FLOAT_PI, std::f32::consts::PI);
                store_vec(e, VECTOR_MINUS_HALF, [-0.5; 4]);
                store_vec(e, VECTOR_IDENTITY, [0.0, 0.0, 0.0, 1.0]);
                for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                    .into_iter()
                    .enumerate()
                {
                    e.mem.set_u32(VECTOR_SIGN_BITS + 4 * lane as u32, bits);
                }
                e.register(MATH_ACOS, |_, a| Ret {
                    st0: f64::from(f32::from_bits(a[0])).acos(),
                    ..Ret::default()
                });

                e.register(VECTOR_IS_OK4, |e, a| {
                    e.mem.set_u8(a[1], 1);
                    Ret::default()
                });
                e.mem.map(0x0200_0000, 0x100);
                e.mem.set_f32(IS_OK_LENGTH_TOLERANCE, 0.001);
                let result: Ptr = Ptr::new(0x0200_0000);
                let unit = vec_at(e, [0.0, 0.6, 0.0, 0.8]);
                args![unit, result].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_quaternion_set_slerp() {
        Diff::new(entry!(
            0x00cb_2850,
            vector_ops::hkquaternion::hk_quaternion_set_slerp(Ptr, Ptr, Ptr, f32)
        ))
        .goes_by_address(&[
            0x00c7_4a70,
            0x00ed_2808,
            0x00ed_2795,
            0x00ed_5ae4,
            0x00ed_5abb,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0020_0000);
            e.mem.set_u64(DOUBLE_ONE, 1.0f64.to_bits());
            e.mem.set_u64(DOUBLE_HALF, 0.5f64.to_bits());
            e.mem.set_u64(SLERP_THRESHOLD, 0.999f64.to_bits());
            e.mem.set_u64(REMOVE_LOWER_LIMIT, (-0.001f64).to_bits());
            e.mem.set_u64(REMOVE_UPPER_LIMIT, 0.001f64.to_bits());
            e.mem.set_f32(FLOAT_ZERO, 0.0);
            e.mem.set_f32(FLOAT_THREE, 3.0);
            e.mem.set_f32(FLOAT_HALF, 0.5);
            e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);
            e.mem.set_f32(FLOAT_PI, std::f32::consts::PI);
            store_vec(e, VECTOR_MINUS_HALF, [-0.5; 4]);
            store_vec(e, VECTOR_IDENTITY, [0.0, 0.0, 0.0, 1.0]);
            for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(VECTOR_SIGN_BITS + 4 * lane as u32, bits);
            }
            e.register(MATH_ACOS, |_, a| Ret {
                st0: f64::from(f32::from_bits(a[0])).acos(),
                ..Ret::default()
            });

            let h = std::f32::consts::FRAC_1_SQRT_2;
            let from = vec_at(e, [0.0, 0.0, 0.0, 1.0]);
            let to = vec_at(e, [0.0, 0.0, h, h]);
            let out = vec_at(e, [9.0; 4]);
            args![out, from, to, 0.5f32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkposearray {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    const LOAD_FIXED_STRING: u32 = 0x00a6_4df0;
    const LOAD_TRANSFORM: u32 = 0x00cf_0b00;
    const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
    const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
    fn quiet_callees(e: &mut Engine) {
        e.register(NI_OBJECT_LOAD_BINARY, |_, _| Ret::default());
        e.register(VECTOR_CONSTRUCTOR_ITERATOR, |_, _| Ret::default());
        e.register(LOAD_FIXED_STRING, |_, _| Ret::default());
        e.register(LOAD_TRANSFORM, |_, _| Ret::default());
    }
    fn stream_with(e: &mut Engine, words: &[u32]) -> u32 {
        let stream = e.mem.alloc(0x300);
        let reader = e.mem.alloc(0x200);
        e.mem.set_u32(stream + 0x24c, reader);
        e.mem.set_u32(reader + 8, 0x0900_0001);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(reader + 0x20 + 4 * i as u32, *word);
        }
        e.register(0x0900_0001, |e, a| {
            let next = e.mem.u32(a[0] + 0x10);
            let word = e.mem.u32(a[0] + 0x20 + 4 * next);
            e.mem.set_u32(a[1], word);
            e.mem.set_u32(a[0] + 0x10, next + 1);
            Ret {
                eax: 4,
                ..Ret::default()
            }
        });
        stream
    }
    #[test]
    fn bhk_pose_array_load_binary() {
        Diff::new(entry!(
            0x00cc_1730,
            vector_ops::bhkposearray::bhk_pose_array_load_binary(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x55);
            let stream = stream_with(e, &[0, 0]);
            let this = e.mem.alloc(0x20);
            quiet_callees(e);
            e.register(POOL_ALLOCATE, |_, _| panic!("no allocation expected"));
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmatrix3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    type Lanes = [f32; 4];
    const IDENTITY: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    const SAMPLE: [[f32; 3]; 3] = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
    fn matrix(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let m = e.mem.alloc(0x30);
        for (i, c) in columns.iter().enumerate() {
            store_lanes(e, m + 16 * i as u32, [c[0], c[1], c[2], 9.0]);
        }
        m
    }
    #[test]
    fn matrix_transpose_times_matrix() {
        Diff::new(entry!(
            0x00cd_4bf0,
            vector_ops::hkmatrix3::matrix_transpose_times_matrix(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let a = matrix(e, SAMPLE);
            let b = matrix(e, IDENTITY);
            let this = e.mem.alloc(0x30);
            args![this, a, b].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkaskeletonutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    const HALF_VECTOR: u32 = 0x010c_71d0;
    const LENGTH_EPSILON: u32 = 0x0104_da4c;
    const MINUS_ONE: u32 = 0x0101_2054;
    const ONES_INTERPOLATE: u32 = 0x010e_c7f0;
    const SKELETON_BONES: u32 = 0x18;
    const SKELETON_BONE_COUNT: u32 = 0x1c;
    const SKELETON_PARENTS: u32 = 0xc;
    const THREE_VECTOR: u32 = 0x010c_71c0;
    fn make_skeleton(e: &mut Engine, parents: &[u16], flags: &[u8]) -> u32 {
        let skeleton = e.mem.alloc(0x30);
        let parent_array = e.mem.alloc(2 * parents.len() as u32);
        let bones = e.mem.alloc(8 * parents.len() as u32);
        for (i, parent) in parents.iter().enumerate() {
            e.mem.set_u16(parent_array + 2 * i as u32, *parent);
            e.mem.set_u8(bones + 8 * i as u32 + 4, flags[i]);
        }
        e.mem.set_u32(skeleton + SKELETON_PARENTS, parent_array);
        e.mem.set_u32(skeleton + SKELETON_BONES, bones);
        e.mem
            .set_u32(skeleton + SKELETON_BONE_COUNT, parents.len() as u32);
        skeleton
    }
    pub(crate) const CONJUGATE_MASK: u32 = 0x010c_4c00;
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
    pub(crate) const ONES: u32 = 0x010c_7170;
    pub(crate) const ROTATION_BIAS: u32 = 0x010c_71e0;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const XYZ_MASK: u32 = 0x010c_4c10;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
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
    const INTERPOLATE: u32 = 0x00cd_e740;
    fn install_interpolation_record(e: &mut Engine) {
        e.register_double(INTERPOLATE, |e, a| {
            let weight = load_bits(e, a[2]);
            assert_eq!(&weight[1..], &[0, 0, 0]);
            store_bits(e, a[3], [weight[0], a[0], a[1], 0]);
            Ret::default()
        });
    }
    pub(crate) fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
        std::array::from_fn(|lane| e.mem.u32(addr + 4 * lane as u32))
    }
    fn put_transform(e: &mut Engine, at: u32, translation: Vec4, rotation: Vec4, scale: Vec4) {
        store_vec(e, at, translation);
        store_vec(e, at + 0x10, rotation);
        store_vec(e, at + 0x20, scale);
    }
    const IDENTITY: Vec4 = [0.0, 0.0, 0.0, 1.0];
    const ROTATION: Vec4 = [0.0, 0.0, 0.6, 0.8];
    fn install_set_mul(e: &mut Engine) {
        e.register_double(QUATERNION_SET_MUL, |e, a| {
            let left = load_vec(e, a[1]);
            store_vec(e, a[0], left);
            Ret::default()
        });
    }
    pub(crate) const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    const IDENTITY_TRANSFORM: u32 = 0x0126_8700;
    const SKELETON_REFERENCE_POSE: u32 = 0x24;
    fn flagged_skeleton(e: &mut Engine) -> u32 {
        let skeleton = make_skeleton(e, &[0xffff, 0, 1, 0xffff], &[0, 1, 1, 1]);
        let reference = e.mem.alloc(0xc0);
        store_vec(e, reference + 0x30, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, reference + 0x60, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, reference + 0x90, [7.0, 8.0, 9.0, 0.0]);
        e.mem.set_u32(skeleton + SKELETON_REFERENCE_POSE, reference);
        skeleton
    }
    const ARRAY_INSERT: u32 = 0x00cd_e920;
    fn install_array_insert(e: &mut Engine) {
        e.register_double(ARRAY_INSERT, |e, a| {
            let (array, source) = (a[0], a[3]);
            assert_eq!((a[2], a[4]), (0, 1));
            let value = e.mem.u16(source);
            let data = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            e.mem.set_u16(data + 2 * size, value);
            e.mem.set_u32(array + 4, size + 1);
            Ret::default()
        });
    }
    fn install_router(e: &mut Engine, stack: u32, allocator: u32) -> u32 {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        router
    }
    fn make_array(e: &mut Engine, capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(2 * capacity);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity | 0x8000_0000);
        array
    }
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NORMALIZE: u32 = 0x0056_11c0;
    #[test]
    fn hka_skeleton_utils_find_bone_with_name() {
        Diff::new(entry!(0x00cd_d390, vector_ops::hkaskeletonutils::hka_skeleton_utils_find_bone_with_name(Ptr, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                store_vec(e, ONES, [1.0; 4]);
                store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
                e.mem.set_f32(MINUS_ONE, -1.0);
                e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
                store_vec(e, THREE_VECTOR, [3.0; 4]);
                store_vec(e, HALF_VECTOR, [0.5; 4]);
                store_vec(e, ROTATION_BIAS, [-0.5; 4]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
                e.mem.set_f32(ZERO_F32, 0.0);
                e.mem.set_f32(HALF_F32, 0.5);
                e.mem.set_f32(THREE_F32, 3.0);
                store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
                store_bits(
                    e,
                    CONJUGATE_MASK,
                    [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
                );
                store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

                let skeleton = make_skeleton(e, &[0xffff, 0, 1], &[0; 3]);
                let bones = e.mem.u32(skeleton + SKELETON_BONES);
                for (i, name) in [0x0500_0000u32, 0x0500_0100 | 1, 0x0500_0200]
                    .into_iter()
                    .enumerate()
                {
                    e.mem.set_u32(bones + 8 * i as u32, name);
                }
                let compare = 0x0900_0100;
                e.register_double(compare, |_, a| Ret {
                    eax: u32::from(a[1] != 0x0500_0100),
                    ..Ret::default()
                });
                args![skeleton, 0x0600_0000u32, compare].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn marks_the_bones_below_a_bone() {
        Diff::new(entry!(
            0x00cd_d410,
            vector_ops::hkaskeletonutils::marks_the_bones_below_a_bone(Ptr, i32, u32, u8)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            let skeleton = make_skeleton(e, &[0xffff, 0, 1, 0, 2], &[0; 5]);
            let buffer = e.mem.alloc(16);
            for i in 0..16 {
                e.mem.set_u8(buffer + i, 0xaa);
            }
            args![skeleton, 1u32, buffer, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn interpolates_each_pair_with_its_weight() {
        Diff::new(entry!(
            0x00cd_d480,
            vector_ops::hkaskeletonutils::interpolates_each_pair_with_its_weight(
                u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cd_e740])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            install_interpolation_record(e);
            let weights = e.mem.alloc(8);
            e.mem.set_f32(weights, 0.25);
            e.mem.set_f32(weights + 4, 0.75);
            let (a, b, out) = (0x0500_0000u32, 0x0500_1000u32, e.mem.alloc(0x60));
            args![2u32, a, b, weights, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn interpolates_each_pair_with_one_weight() {
        Diff::new(entry!(
            0x00cd_d4f0,
            vector_ops::hkaskeletonutils::interpolates_each_pair_with_one_weight(
                u32, u32, u32, f32, u32
            )
        ))
        .goes_by_address(&[0x00cd_e740])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            install_interpolation_record(e);
            let (a, b, out) = (0x0500_0000u32, 0x0500_1000u32, e.mem.alloc(0x60));
            args![2u32, a, b, 0.5f32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn interpolates_the_transforms_picked_by_index() {
        Diff::new(entry!(
            0x00cd_d550,
            vector_ops::hkaskeletonutils::interpolates_the_transforms_picked_by_index(
                u32, u32, u32, u32, f32, u32
            )
        ))
        .goes_by_address(&[0x00cd_e740])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            install_interpolation_record(e);
            let indices = e.mem.alloc(4);
            e.mem.set_i16(indices, 2);
            e.mem.set_i16(indices + 2, 0);
            let (a, b, out) = (0x0500_0000u32, 0x0500_1000u32, e.mem.alloc(0x90));
            args![2u32, indices, a, b, 0.125f32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn multiplies_the_scales_up_the_parents() {
        Diff::new(entry!(
            0x00cd_d600,
            vector_ops::hkaskeletonutils::multiplies_the_scales_up_the_parents(Ptr, u32, i32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            let skeleton = make_skeleton(e, &[0xffff, 0, 1], &[0; 3]);
            let transforms = e.mem.alloc(0x90);
            let scales = [
                [2.0, 3.0, 4.0, 0.0],
                [1.0, 2.0, 1.0, 5.0],
                [3.0, 3.0, 3.0, 1.0],
            ];
            for (i, scale) in scales.into_iter().enumerate() {
                store_vec(e, transforms + 0x30 * i as u32 + 0x20, scale);
            }
            let out = e.mem.alloc(16);
            args![skeleton, transforms, 2i32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn normalises_the_rotations_in_groups_of_four_and_a_tail() {
        Diff::new(entry!(
            0x00cd_d660,
            vector_ops::hkaskeletonutils::normalises_the_rotations_in_groups_of_four_and_a_tail(
                u32, i32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            let transforms = e.mem.alloc(0x30 * 6);
            let rotations = [
                [0.0, 0.0, 0.0, 2.0],
                [0.0, 3.0, 0.0, 4.0],
                [0.0, 0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0, 0.0],
                [2.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0],
            ];
            for (i, rotation) in rotations.into_iter().enumerate() {
                let at = transforms + 0x30 * i as u32;
                put_transform(e, at, [1.0, 2.0, 3.0, 4.0], rotation, [5.0; 4]);
            }
            args![transforms, 6i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_skeleton_utils_transform_local_pose_to_world_pose() {
        Diff::new(entry!(
            0x00cd_dad0,
            vector_ops::hkaskeletonutils::hka_skeleton_utils_transform_local_pose_to_world_pose(
                i32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            install_set_mul(e);
            let parents = e.mem.alloc(4);
            e.mem.set_i16(parents, -1);
            e.mem.set_i16(parents + 2, 0);
            let (root, local, out) = (e.mem.alloc(0x30), e.mem.alloc(0x60), e.mem.alloc(0x60));
            put_transform(e, root, [10.0, 0.0, 0.0, 0.0], ROTATION, [2.0; 4]);
            put_transform(
                e,
                local,
                [1.0, 2.0, 3.0, 0.0],
                IDENTITY,
                [3.0, 1.0, 1.0, 1.0],
            );
            put_transform(
                e,
                local + 0x30,
                [1.0, 0.0, 0.0, 0.0],
                IDENTITY,
                [1.0, 2.0, 3.0, 4.0],
            );
            args![2i32, parents, root, local, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn composes_a_bone_with_all_its_ancestors() {
        Diff::new(entry!(
            0x00cd_dbf0,
            vector_ops::hkaskeletonutils::composes_a_bone_with_all_its_ancestors(
                i32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            install_set_mul(e);
            let parents = e.mem.alloc(6);
            for (i, parent) in [-1i16, 0, 1].into_iter().enumerate() {
                e.mem.set_i16(parents + 2 * i as u32, parent);
            }
            let (transforms, out) = (e.mem.alloc(0x90), e.mem.alloc(0x30));
            put_transform(e, transforms, [0.0, 0.0, 3.0, 0.0], IDENTITY, [2.0; 4]);
            put_transform(
                e,
                transforms + 0x30,
                [0.0, 2.0, 0.0, 0.0],
                IDENTITY,
                [3.0; 4],
            );
            put_transform(
                e,
                transforms + 0x60,
                [1.0, 0.0, 0.0, 0.0],
                ROTATION,
                [1.0, 2.0, 3.0, 4.0],
            );
            args![2i32, parents, transforms, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_skeleton_utils_transform_local_pose_to_model_pose() {
        Diff::new(entry!(
            0x00cd_dcf0,
            vector_ops::hkaskeletonutils::hka_skeleton_utils_transform_local_pose_to_model_pose(
                i32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cd_dad0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            install_set_mul(e);
            put_transform(e, IDENTITY_TRANSFORM, [0.0; 4], IDENTITY, [1.0; 4]);
            let parents = e.mem.alloc(2);
            e.mem.set_i16(parents, -1);
            let (pose, out) = (e.mem.alloc(0x30), e.mem.alloc(0x30));
            put_transform(
                e,
                pose,
                [1.0, 2.0, 3.0, 0.0],
                IDENTITY,
                [2.0, 4.0, 8.0, 0.0],
            );
            args![1i32, parents, pose, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_skeleton_utils_transform_world_pose_to_local_pose() {
        Diff::new(entry!(
            0x00cd_dd20,
            vector_ops::hkaskeletonutils::hka_skeleton_utils_transform_world_pose_to_local_pose(
                i32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            install_set_mul(e);
            let parents = e.mem.alloc(4);
            e.mem.set_i16(parents, -1);
            e.mem.set_i16(parents + 2, 0);
            let (root, world, out) = (e.mem.alloc(0x30), e.mem.alloc(0x60), e.mem.alloc(0x60));
            put_transform(e, root, [0.0; 4], IDENTITY, [1.0; 4]);
            put_transform(
                e,
                world,
                [1.0, 2.0, 3.0, 0.0],
                IDENTITY,
                [2.0, 2.0, 2.0, 0.0],
            );
            put_transform(
                e,
                world + 0x30,
                [4.0, 6.0, 8.0, 0.0],
                IDENTITY,
                [4.0, 2.0, 8.0, 0.0],
            );
            args![2i32, parents, root, world, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn composes_one_transform_with_each_pose() {
        Diff::new(entry!(
            0x00cd_df20,
            vector_ops::hkaskeletonutils::composes_one_transform_with_each_pose(i32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            install_set_mul(e);
            let (base, poses, out) = (e.mem.alloc(0x30), e.mem.alloc(0x60), e.mem.alloc(0x60));
            put_transform(e, base, [10.0, 0.0, 0.0, 0.0], ROTATION, [2.0; 4]);
            put_transform(
                e,
                poses,
                [1.0, 0.0, 0.0, 0.0],
                IDENTITY,
                [1.0, 2.0, 3.0, 4.0],
            );
            put_transform(
                e,
                poses + 0x30,
                [0.0, 1.0, 0.0, 0.0],
                IDENTITY,
                [5.0, 6.0, 7.0, 8.0],
            );
            args![2i32, base, poses, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn removes_one_transform_from_each_pose() {
        Diff::new(entry!(
            0x00cd_e010,
            vector_ops::hkaskeletonutils::removes_one_transform_from_each_pose(i32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            install_set_mul(e);
            let (base, poses, out) = (e.mem.alloc(0x30), e.mem.alloc(0x60), e.mem.alloc(0x60));
            put_transform(e, base, [1.0, 2.0, 3.0, 0.0], IDENTITY, [2.0; 4]);
            put_transform(
                e,
                poses,
                [2.0, 2.0, 2.0, 0.0],
                IDENTITY,
                [4.0, 4.0, 4.0, 0.0],
            );
            put_transform(
                e,
                poses + 0x30,
                [5.0, 5.0, 5.0, 0.0],
                IDENTITY,
                [8.0, 6.0, 2.0, 0.0],
            );
            args![2i32, base, poses, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn places_the_flagged_bones_by_their_reference_translation() {
        Diff::new(entry!(
            0x00cd_e1d0,
            vector_ops::hkaskeletonutils::places_the_flagged_bones_by_their_reference_translation(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            let skeleton = flagged_skeleton(e);
            let poses = e.mem.alloc(0xc0);
            put_transform(e, poses, [5.0, 0.0, 0.0, 0.0], ROTATION, [1.0; 4]);
            for i in 1..4 {
                put_transform(e, poses + 0x30 * i, [9.0; 4], ROTATION, [1.0; 4]);
            }
            args![skeleton, poses].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn writes_the_flagged_bones_to_another_pose() {
        Diff::new(entry!(
            0x00cd_e2d0,
            vector_ops::hkaskeletonutils::writes_the_flagged_bones_to_another_pose(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            let skeleton = flagged_skeleton(e);
            let (poses, out) = (e.mem.alloc(0xc0), e.mem.alloc(0xc0));
            store_vec(e, poses + 0x30, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, poses + 0x60, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, poses + 0x90, [7.0, 8.0, 9.0, 0.0]);
            put_transform(e, out, [5.0, 0.0, 0.0, 0.0], ROTATION, [1.0; 4]);
            for i in 1..4 {
                put_transform(e, out + 0x30 * i, [9.0; 4], ROTATION, [1.0; 4]);
            }
            args![skeleton, poses, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_skeleton_utils_get_bone_chain() {
        Diff::new(entry!(0x00cd_e3d0, vector_ops::hkaskeletonutils::hka_skeleton_utils_get_bone_chain(u32, Ptr, u32, u32, u32) -> u32))
            .goes_by_address(&[0x00c8_5750, 0x00cd_e940])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                store_vec(e, ONES, [1.0; 4]);
                store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
                e.mem.set_f32(MINUS_ONE, -1.0);
                e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
                store_vec(e, THREE_VECTOR, [3.0; 4]);
                store_vec(e, HALF_VECTOR, [0.5; 4]);
                store_vec(e, ROTATION_BIAS, [-0.5; 4]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
                e.mem.set_f32(ZERO_F32, 0.0);
                e.mem.set_f32(HALF_F32, 0.5);
                e.mem.set_f32(THREE_F32, 3.0);
                store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
                store_bits(
                    e,
                    CONJUGATE_MASK,
                    [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
                );
                store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

                install_router(e, 0x0500_0000, 0x1234);
                install_array_insert(e);
                let skeleton = make_skeleton(e, &[0xffff, 0, 1, 2], &[0; 4]);
                let found = e.mem.alloc(4);
                let chain = make_array(e, 8);
                args![found, skeleton, 1u32, 3u32, chain].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_skeleton_utils_get_descendants() {
        Diff::new(entry!(
            0x00cd_e450,
            vector_ops::hkaskeletonutils::hka_skeleton_utils_get_descendants(Ptr, u32, u32, bool)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            let stack = e.mem.alloc(0x400);
            for i in 0..0x400 {
                e.mem.set_u8(stack + i, 0xff);
            }
            let _router = install_router(e, stack, 0x1234);
            let skeleton = make_skeleton(e, &[0xffff, 0, 0, 1, 2, 3], &[0; 6]);
            let out = make_array(e, 8);
            args![skeleton, 1u32, out, true].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn interpolates_two_transforms() {
        Diff::new(entry!(
            0x00cd_e740,
            vector_ops::hkaskeletonutils::interpolates_two_transforms(u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x0056_11c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            e.register_double(NORMALIZE, |_, _| Ret::default());
            let (from, to, out, weight) = (
                e.mem.alloc(0x30),
                e.mem.alloc(0x30),
                e.mem.alloc(0x30),
                e.mem.alloc(16),
            );
            put_transform(e, from, [0.0; 4], IDENTITY, [1.0, 2.0, 3.0, 4.0]);
            put_transform(
                e,
                to,
                [4.0, 8.0, 12.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [5.0, 6.0, 7.0, 8.0],
            );
            store_vec(e, weight, [0.25, 9.0, 9.0, 9.0]);
            args![from, to, weight, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pushes_one_element_through_the_array_insert() {
        Diff::new(entry!(
            0x00cd_e940,
            vector_ops::hkaskeletonutils::pushes_one_element_through_the_array_insert(
                Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
            store_vec(e, THREE_VECTOR, [3.0; 4]);
            store_vec(e, HALF_VECTOR, [0.5; 4]);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);

            e.register_double(ARRAY_INSERT, |_, _| Ret::default());
            args![0x0500_0000u32, 7u32, 0u32, 0x0500_0100u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkaragdollinstance {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const ADD_CONSTRAINT: u32 = 0x00c9_7d30;
    const ADD_ENTITY_BATCH: u32 = 0x00c9_4bd0;
    const UPDATE_COLLISION_FILTER: u32 = 0x00c9_46e0;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn log_calls(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    fn make_rig(e: &mut Engine, bones: &[(u16, i32)], entity_count: u32, motion: u32) -> Rig {
        let count = bones.len() as u32;
        let instance = e.mem.alloc(0x40);
        let skeleton = e.mem.alloc(0x40);
        let parents = e.mem.alloc(2 * count);
        let indices = e.mem.alloc(4 * count);
        let reference = e.mem.alloc(0x30 * count);
        for (k, (parent, body)) in bones.iter().enumerate() {
            let k = k as u32;
            e.mem.set_u16(parents + 2 * k, *parent);
            e.mem.set_i32(indices + 4 * k, *body);
            let unit = 10f32.powi(k as i32);
            let at = reference + 0x30 * k;
            store_vec(e, at, [unit, 2.0 * unit, 3.0 * unit, 0.0]);
            store_vec(e, at + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, at + 0x20, [k as f32 + 1.0; 4]);
        }
        let data = e.mem.alloc(4 * entity_count.max(1));
        let mut entities = Vec::new();
        for k in 0..entity_count {
            let entity = e.mem.alloc(0x200);
            e.mem.set_u32(entity + 0xe0, motion);
            e.mem.set_u32(data + 4 * k, entity);
            entities.push(entity);
        }
        e.mem.set_u32(skeleton + 0xc, parents);
        e.mem.set_u32(skeleton + 0x1c, count);
        e.mem.set_u32(skeleton + 0x24, reference);
        e.mem.set_u32(instance + 8, data);
        e.mem.set_u32(instance + 0xc, entity_count);
        e.mem.set_u32(instance + 0x20, indices);
        e.mem.set_u32(instance + 0x24, count);
        e.mem.set_u32(instance + 0x2c, skeleton);
        Rig { instance, entities }
    }
    struct Rig {
        instance: u32,

        entities: Vec<u32>,
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const ACCUMULATE_SCALE: u32 = 0x00cd_d600;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const SET_FROM_TRANSFORM_NO_SCALE: u32 = 0x00ce_5070;
    fn add_quaternions(e: &mut Engine) {
        e.register_double(QUATERNION_SET_MUL, |e, a| {
            let sum = add4(load_vec(e, a[1]), load_vec(e, a[2]));
            store_vec(e, a[0], sum);
            Ret::default()
        });
    }
    fn body_doubles(e: &mut Engine, log: &Log) {
        let l = Rc::clone(log);
        e.register_double(SET_FROM_TRANSFORM_NO_SCALE, move |e, a| {
            l.borrow_mut()
                .push((SET_FROM_TRANSFORM_NO_SCALE, a.to_vec()));
            put_transform(
                e,
                a[0],
                [5.0, 6.0, 7.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
                [1.0; 4],
            );
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ACCUMULATE_SCALE, move |e, a| {
            l.borrow_mut().push((ACCUMULATE_SCALE, a.to_vec()));
            store_vec(e, a[3], [3.0; 4]);
            Ret::default()
        });
    }
    fn exe_constants(e: &mut Engine) {
        store_vec(e, 0x010c_71e0, [-0.5; 4]);
        store_vec(e, 0x010c_71b0, [0.0, 0.0, 0.0, 1.0]);
        e.mem.set_f32(0x0101_2068, 0.5);
        store_vec(e, 0x010c_7170, [1.0; 4]);
        store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
        store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
        store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
        e.mem.set_f32(0x0101_7d00, 0.001);
        store_bits(e, 0x0101_7d10, [0x7fff_ffff; 4]);
        store_vec(e, 0x0126_7e30, [0.0; 4]);
        e.mem.set_f32(0x0104_da4c, 0.0001);
    }
    fn put_transform(e: &mut Engine, at: u32, t: Vec4, q: Vec4, s: Vec4) {
        store_vec(e, at, t);
        store_vec(e, at + 0x10, q);
        store_vec(e, at + 0x20, s);
    }
    pub(crate) fn add4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }
    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }
    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;
    const QUATERNION_RESCALE: u32 = 0x0056_11c0;
    const SET_POSITION_AND_ROTATION: u32 = 0x00ca_8860;
    fn motion_doubles(e: &mut Engine, log: &Log) -> u32 {
        for address in [LINEAR_DOUBLE, ANGULAR_DOUBLE] {
            let log = Rc::clone(log);
            e.register_double(address, move |e, a| {
                let mut words = vec![a[0]];
                words.extend(bits(load_vec(e, a[1])));
                log.borrow_mut().push((address, words));
                Ret::default()
            });
        }
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + 0x40, LINEAR_DOUBLE);
        e.mem.set_u32(vtable + 0x44, ANGULAR_DOUBLE);
        vtable
    }
    fn placing_doubles(e: &mut Engine, log: &Log) {
        add_quaternions(e);
        e.register_double(QUATERNION_RESCALE, |e, a| {
            let halved = mul4(load_vec(e, a[0]), [0.5; 4]);
            store_vec(e, a[0], halved);
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(SET_POSITION_AND_ROTATION, move |e, a| {
            let mut words = vec![a[0]];
            words.extend(bits(load_vec(e, a[1])));
            words.extend(bits(load_vec(e, a[2])));
            l.borrow_mut().push((SET_POSITION_AND_ROTATION, words));
            Ret::default()
        });
        log_calls(e, log, ENTITY_ACTIVATE);
    }
    const ANGULAR_DOUBLE: u32 = 0x0900_0044;
    const LINEAR_DOUBLE: u32 = 0x0900_0040;
    fn bits(v: Vec4) -> Vec<u32> {
        v.iter().map(|lane| lane.to_bits()).collect()
    }
    pub(crate) fn mul4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x * y)
    }
    const MOTION_APPROX_TRANSFORM_AT: u32 = 0x00c8_6490;
    fn single_bone_doubles(e: &mut Engine, log: &Log) {
        add_quaternions(e);
        let l = Rc::clone(log);
        e.register_double(SET_FROM_TRANSFORM_NO_SCALE, move |e, a| {
            let first = e.mem.u32(a[1]);
            l.borrow_mut()
                .push((SET_FROM_TRANSFORM_NO_SCALE, vec![a[0], a[1], first]));
            put_transform(
                e,
                a[0],
                [5.0, 6.0, 7.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
                [1.0; 4],
            );
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ACCUMULATE_SCALE, move |e, a| {
            l.borrow_mut().push((ACCUMULATE_SCALE, a.to_vec()));
            store_vec(e, a[3], [3.0; 4]);
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(MOTION_APPROX_TRANSFORM_AT, move |e, a| {
            l.borrow_mut()
                .push((MOTION_APPROX_TRANSFORM_AT, vec![a[0], a[1]]));
            e.mem.set_u32(a[2], 0x1234);
            Ret::default()
        });
    }
    const BONE_POSE_AT_TIME: u32 = 0x00ce_2150;
    const POSE_AT_TIME: u32 = 0x00ce_2430;
    const POSE_FROM_CURRENT_BODIES: u32 = 0x00ce_18d0;
    const WORLD_CURRENT_TIME: u32 = 0x00c9_1020;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const CLONE_CONSTRAINT: u32 = 0x00cf_3fa0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const CLONE_BODY_DOUBLE: u32 = 0x0900_0018;
    fn heap(e: &mut Engine, log: &Log) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0xc, SIZED_ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let arena = e.mem.alloc(0x400);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, arena);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            l.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let l = Rc::clone(log);
        e.register_double(SIZED_ALLOCATE_DOUBLE, move |e, a| {
            let size = e.mem.u32(a[1]);
            l.borrow_mut()
                .push((SIZED_ALLOCATE_DOUBLE, vec![a[0], size]));
            let rounded = (size + 15) & !15;
            e.mem.set_u32(a[1], rounded);
            Ret {
                eax: e.mem.alloc(rounded),
                ..Ret::default()
            }
        });
        log_calls(e, log, FREE_DOUBLE);
    }
    const ALLOCATE_DOUBLE: u32 = 0x0900_0004;
    const FREE_DOUBLE: u32 = 0x0900_0010;

    const SIZED_ALLOCATE_DOUBLE: u32 = 0x0900_000c;
    #[test]
    fn hka_ragdoll_instance_add_to_world() {
        Diff::new(entry!(0x00ce_1680, vector_ops::hkaragdollinstance::hka_ragdoll_instance_add_to_world(Ptr, Ptr, u8) -> u32))
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log = Log::default();
                let rig = make_rig(e, &[(0xffff, 0)], 2, 0);
                e.mem.set_u32(rig.entities[0] + 8, 0x7000);
                for address in [ADD_ENTITY_BATCH, ADD_CONSTRAINT, UPDATE_COLLISION_FILTER] {
                    log_calls(e, &log, address);
                }
                args![rig.instance, 0x5000u32, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_pose_takes_bodies_where_there_are_and_composes_the_rest_from_the_parent() {
        Diff::new(entry!(0x00ce_1760, vector_ops::hkaragdollinstance::the_pose_takes_bodies_where_there_are_and_composes_the_rest_from_the_parent(Ptr, Ptr, Ptr, Ptr)))
            .goes_by_address(&[0x00c6_6320, 0x00ce_5070, 0x00cd_d600])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                exe_constants(e);
                let log = Log::default();
                let rig = make_rig(e, &[(0xffff, -1), (0, 0), (1, -1)], 1, 0);
                add_quaternions(e);
                body_doubles(e, &log);
                let root = e.mem.alloc(0x30);
                put_transform(
                    e,
                    root,
                    [1000.0, 0.0, 0.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [2.0, 2.0, 2.0, 1.0],
                );
                let out = e.mem.alloc(0x90);
                args![rig.instance, out, root, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn placing_the_bodies_sets_their_transform_and_stops_the_ones_that_move() {
        Diff::new(entry!(0x00ce_1ad0, vector_ops::hkaragdollinstance::placing_the_bodies_sets_their_transform_and_stops_the_ones_that_move(Ptr, Ptr, Ptr)))
            .goes_by_address(&[0x00c6_6320, 0x0056_11c0, 0x00ca_8860, 0x00c9_c1d0])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                exe_constants(e);
                let log = Log::default();
                let motion = motion_doubles(e, &log);
                placing_doubles(e, &log);
                let rig = make_rig(e, &[(0xffff, 0), (0, 1), (1, -1)], 2, motion);
                let (a, b) = (rig.entities[0], rig.entities[1]);

                store_vec(e, a + 0x1c0, [f32::NAN, 0.0, 0.0, 0.0]);
                store_vec(e, b + 0x1b0, [0.0, 5.0, 0.0, 0.0]);
                store_vec(e, b + 0x1c0, [0.0005, 0.0, 0.0, 0.0]);
                let pose = e.mem.alloc(0x90);
                put_transform(
                    e,
                    pose,
                    [1.0, 2.0, 3.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [1.0; 4],
                );
                put_transform(
                    e,
                    pose + 0x30,
                    [4.0, 5.0, 6.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [3.0; 4],
                );
                let transform = e.mem.alloc(0x30);
                put_transform(
                    e,
                    transform,
                    [10.0, 0.0, 0.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [2.0; 4],
                );
                args![rig.instance, pose, transform].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn a_bone_pose_comes_from_its_body_or_from_the_parent_by_recursion() {
        Diff::new(entry!(0x00ce_2000, vector_ops::hkaragdollinstance::a_bone_pose_comes_from_its_body_or_from_the_parent_by_recursion(Ptr, i32, Ptr)))
            .goes_by_address(&[0x00c6_6320])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                exe_constants(e);
                let log = Log::default();
                single_bone_doubles(e, &log);
                let rig = make_rig(e, &[(0xffff, -1), (0, 0), (1, -1)], 1, 0);
                let _body = rig.entities[0];
                let out = e.mem.alloc(0x30);
                args![rig.instance, 0u32, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn a_bone_pose_at_a_time_asks_the_motion_for_the_transform_then() {
        Diff::new(entry!(0x00ce_2150, vector_ops::hkaragdollinstance::a_bone_pose_at_a_time_asks_the_motion_for_the_transform_then(Ptr, i32, f32, Ptr)))
            .goes_by_address(&[0x00c6_6320])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                exe_constants(e);
                let log = Log::default();
                single_bone_doubles(e, &log);
                let rig = make_rig(e, &[(0xffff, -1), (0, 0), (1, -1)], 1, 0);
                let _body = rig.entities[0];
                let out = e.mem.alloc(0x30);
                args![rig.instance, 0u32, 1.5f32, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_pose_at_a_time_asks_for_every_bone() {
        Diff::new(entry!(
            0x00ce_2430,
            vector_ops::hkaragdollinstance::the_pose_at_a_time_asks_for_every_bone(Ptr, f32, Ptr)
        ))
        .goes_by_address(&[0x00ce_2150])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = Log::default();
            log_calls(e, &log, BONE_POSE_AT_TIME);
            let rig = make_rig(e, &[(0xffff, -1), (0, -1), (1, -1)], 0, 0);
            args![rig.instance, f32::from_bits(0x7f80_0001), 0x8000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_pose_takes_the_current_time_of_the_world_the_first_body_is_in() {
        Diff::new(entry!(0x00ce_26f0, vector_ops::hkaragdollinstance::the_pose_takes_the_current_time_of_the_world_the_first_body_is_in(Ptr, Ptr)))
            .goes_by_address(&[0x00ce_18d0])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log = Log::default();
                log_calls(e, &log, POSE_FROM_CURRENT_BODIES);
                log_calls(e, &log, POSE_AT_TIME);
                let l = Rc::clone(&log);
                e.register_double(WORLD_CURRENT_TIME, move |_, a| {
                    l.borrow_mut().push((WORLD_CURRENT_TIME, a.to_vec()));
                    Ret {
                        st0: 1.5,
                        ..Ret::default()
                    }
                });

                let rig = make_rig(e, &[(0xffff, -1)], 0, 0);
                args![rig.instance, 0x9000u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_ragdoll_instance_clone() {
        Diff::new(entry!(0x00ce_2730, vector_ops::hkaragdollinstance::hka_ragdoll_instance_clone(Ptr, Ptr) -> Ptr))
            .goes_by_address(&[0x00c8_5750, 0x00ce_2510])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log = Log::default();
                heap(e, &log);
                log_calls(e, &log, ADD_REFERENCE);
                log_calls(e, &log, REMOVE_REFERENCE);
                let rig = make_rig(e, &[(0xffff, 0), (0, 1)], 2, 0);
                let (first, second) = (rig.entities[0], rig.entities[1]);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x18, CLONE_BODY_DOUBLE);
                for entity in [first, second] {
                    e.mem.set_u32(entity, vtable);
                }
                let l = Rc::clone(&log);
                let made = Rc::new(RefCell::new(0xb0));
                e.register_double(CLONE_BODY_DOUBLE, move |_, a| {
                    l.borrow_mut().push((CLONE_BODY_DOUBLE, a.to_vec()));
                    *made.borrow_mut() += 1;
                    Ret {
                        eax: *made.borrow(),
                        ..Ret::default()
                    }
                });
                let l = Rc::clone(&log);
                e.register_double(CLONE_CONSTRAINT, move |_, a| {
                    l.borrow_mut().push((CLONE_CONSTRAINT, a.to_vec()));
                    Ret {
                        eax: 0xd1,
                        ..Ret::default()
                    }
                });
                let constraints = e.mem.alloc(4);
                e.mem.set_u32(constraints, 0xc0);
                e.mem.set_u32(rig.instance + 0x14, constraints);
                e.mem.set_u32(rig.instance + 0x18, 1);
                args![rig.instance, 0x5000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkqstransform {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const ABS_MASK: u32 = 0x0101_7d10;
    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
    const ROTATION_SET: u32 = 0x00cb_2d90;
    const VECTOR_ONES: u32 = 0x010c_7170;
    fn transform(e: &mut Engine, translation: Vec4, quaternion: Vec4, scale: Vec4) -> u32 {
        let block = e.mem.alloc(0x40);
        store_vec(e, block, translation);
        store_vec(e, block + 0x10, quaternion);
        store_vec(e, block + 0x20, scale);
        block
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.into_iter().enumerate() {
            e.mem.set_u32(address + 4 * lane as u32, part.to_bits());
        }
    }
    #[test]
    fn writes_the_rotation_and_the_translation() {
        Diff::new(entry!(
            0x00ce_50b0,
            vector_ops::hkqstransform::writes_the_rotation_and_the_translation(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_2d90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0020_0000);
            store_vec(e, VECTOR_ONES, [1.0; 4]);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);

            let log = Rc::new(RefCell::new(Vec::new()));
            let seen = Rc::clone(&log);
            e.register_double(ROTATION_SET, move |_, a| {
                seen.borrow_mut().push((a[0], a[1]));
                Ret::default()
            });
            let this = transform(e, [5.0, 6.0, 7.0, 8.0], [0.0; 4], [1.0; 4]);
            let target = e.mem.alloc(0x40);
            args![this, target].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn checks_the_ten_used_lanes_for_finite_values() {
        Diff::new(entry!(0x00ce_50e0, vector_ops::hkqstransform::checks_the_ten_used_lanes_for_finite_values(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0020_0000);
                store_vec(e, VECTOR_ONES, [1.0; 4]);
                for lane in 0..4 {
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                }
                e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);

                let out = e.mem.alloc(4);
                let this = transform(e, [1.0; 4], [0.5; 4], [1.0; 4]);
                args![this, out].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_90_scales_the_named_vectors_of_both_record_arrays {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    const MAXIMUM_START: u32 = 0x0104_e148;
    const MINIMUM_START: u32 = 0x0104_da48;
    fn put(e: &mut Engine, at: u32, v: [f32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }
    #[test]
    fn scales_the_named_vectors_of_both_record_arrays() {
        Diff::new(entry!(0x00ce_54c0, vector_ops::support_90_scales_the_named_vectors_of_both_record_arrays::scales_the_named_vectors_of_both_record_arrays(Ptr, f32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(MINIMUM_START, 0x7f7f_ffee);
                e.mem.set_u32(MAXIMUM_START, 0xff7f_ffee);

                let object = e.mem.alloc(0x40);
                let first = e.mem.alloc(0x40 * 2);
                let second = e.mem.alloc(0x70 * 2);
                e.mem.set_u32(object + 0x18, first);
                e.mem.set_u32(object + 0x1c, 2);
                e.mem.set_u32(object + 0x24, second);
                e.mem.set_u32(object + 0x28, 2);
                for record in 0..2u32 {
                    put(e, first + 0x40 * record, [9.0; 4]);
                    put(e, first + 0x40 * record + 0x10, [1.0, 2.0, 3.0, 4.0]);
                    put(e, second + 0x70 * record + 0x10, [1.0, 2.0, 3.0, 4.0]);
                    put(e, second + 0x70 * record + 0x40, [5.0, 6.0, 7.0, 8.0]);
                    put(e, second + 0x70 * record + 0x20, [9.0; 4]);
                }
                args![object, 2.0f32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bounds_are_folded_lane_by_lane() {
        Diff::new(entry!(0x00ce_5560, vector_ops::support_90_scales_the_named_vectors_of_both_record_arrays::bounds_are_folded_lane_by_lane(Ptr, i32, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(MINIMUM_START, 0x7f7f_ffee);
                e.mem.set_u32(MAXIMUM_START, 0xff7f_ffee);

                let vectors = e.mem.alloc(0x30 * 3);
                put(e, vectors, [1.0, -5.0, 3.0, 0.0]);
                put(e, vectors + 0x30, [2.0, -6.0, 1.0, 0.0]);
                put(e, vectors + 0x60, [0.5, -1.0, 9.0, f32::NAN]);
                let low = e.mem.alloc(0x10);
                let high = e.mem.alloc(0x10);
                args![vectors, 3i32, low, high].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkswepttransform {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ROTATION_SET: u32 = 0x00cb_2d90;
    const VECTOR_ONES: u32 = 0x010e_c7f0;
    fn rotation_double(e: &mut Engine) -> Rc<RefCell<Vec<Vec4>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(ROTATION_SET, move |e, a| {
            seen.borrow_mut().push(load_vec(e, a[1]));
            store_vec(e, a[0], [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, a[0] + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, a[0] + 0x20, [0.0, 0.0, 1.0, 0.0]);
            Ret::default()
        });
        log
    }
    fn swept(e: &mut Engine, rotations: [Vec4; 2], offset: Vec4) -> u32 {
        let this = e.mem.alloc(0x50);
        store_vec(e, this, [1.0, 2.0, 3.0, 2.0]);
        store_vec(e, this + 0x10, [5.0, 6.0, 7.0, 0.5]);
        store_vec(e, this + 0x20, rotations[0]);
        store_vec(e, this + 0x30, rotations[1]);
        store_vec(e, this + 0x40, offset);
        this
    }
    type Vec4 = [f32; 4];
    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| f32::from_bits(e.mem.u32(address + 4 * lane as u32)))
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.into_iter().enumerate() {
            e.mem.set_u32(address + 4 * lane as u32, part.to_bits());
        }
    }
    #[test]
    fn hk_swept_transform_approx_transform_at() {
        Diff::new(entry!(
            0x00cf_22d0,
            vector_ops::hkswepttransform::hk_swept_transform_approx_transform_at(Ptr, f32, Ptr)
        ))
        .goes_by_address(&[0x00cb_2d90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0020_0000);
            store_vec(e, VECTOR_ONES, [1.0; 4]);

            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);

            let _log = rotation_double(e);
            let identity = [0.0, 0.0, 0.0, 1.0];
            let this = swept(e, [identity, identity], [1.0, 0.0, 0.0, 0.0]);
            let out = e.mem.alloc(0x40);

            args![this, 4.0f32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_90_calc_size_for_spu_fills_the_entries {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const CHILD_DOUBLE: u32 = 0x0900_0200;
    fn list_shape(e: &mut Engine, count: u32, slot: u32) -> (u32, Vec<u32>) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + slot, CHILD_DOUBLE);
        let data = e.mem.alloc(16 * count.max(1));
        let shape = e.mem.alloc(0x80);
        e.mem.set_u32(shape + 0x18, data);
        e.mem.set_u32(shape + 0x1c, count);
        let mut children = Vec::new();
        for i in 0..count {
            let child = e.mem.alloc(0x10);
            e.mem.set_u32(child, vtable);
            e.mem.set_u32(data + 16 * i, child);
            e.mem.set_u32(data + 16 * i + 4, 0x100 + i);
            children.push(child);
        }
        (shape, children)
    }
    #[test]
    fn calc_size_for_spu_fills_the_entries() {
        Diff::new(entry!(0x00cf_50c0, vector_ops::support_90_calc_size_for_spu_fills_the_entries::calc_size_for_spu_fills_the_entries(Ptr, Ptr, u32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                let stream = e.mem.alloc(0x100);

                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x20);
                e.mem.set_u32(PROFILE_SLOT, 2);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });

                let (shape, _children) = list_shape(e, 2, 0x18);
                let calls = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&calls);
                e.register_double(CHILD_DOUBLE, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    Ret {
                        eax: 0x40,
                        ..Ret::default()
                    }
                });
                let input = e.mem.alloc(8);
                args![shape, input, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn cast_ray_reports_the_last_child_that_hits() {
        Diff::new(entry!(0x00cf_5140, vector_ops::support_90_calc_size_for_spu_fills_the_entries::cast_ray_reports_the_last_child_that_hits(Ptr, Ptr, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                let stream = e.mem.alloc(0x100);

                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x20);
                e.mem.set_u32(PROFILE_SLOT, 2);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });

                let (shape, _children) = list_shape(e, 3, 0x20);

                e.mem.set_u32(shape + 0x50, 0b101);
                let order = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&order);
                e.register_double(CHILD_DOUBLE, move |e, a| {
                    log.borrow_mut().push(a[0]);
                    e.mem.set_u8(a[1], 1);
                    Ret::default()
                });
                let input = e.mem.alloc(0x30);
                let output = e.mem.alloc(0x50);
                e.mem.set_u32(output + 0x40, 1);
                let result = e.mem.alloc(4);
                args![shape, result, input, output].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpsimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_COLLISION_ENTRIES_SORTED: u32 = 0x00d0_8260;
    const INVALIDATE_TIM_IN_AGENT: u32 = 0x00cf_dbe0;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_DESTRUCTOR: u32 = 0x00a2_9680;
    const MAP_FIND_KEY: u32 = 0x00cb_18f0;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OUTPUT_INITIAL_FLOAT: u32 = 0x0104_da48;
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    const PASS_CALLBACK: u32 = 0x0900_8000;
    const PASS_THIS: u32 = 0x0900_8300;
    fn collidable(e: &mut Engine, owner_type: u8, word: u32) -> u32 {
        let block = e.mem.alloc(0x200);
        e.mem.set_u8(block + 0xe8, owner_type);
        e.mem.set_u32(block + 0xcc, word);
        block
    }
    fn collision_entry(e: &mut Engine, first: u32, second: u32) -> u32 {
        let entry = e.mem.alloc(0x20);
        e.mem.set_u32(entry + 0x10, first);
        e.mem.set_u32(entry + 0x14, second);
        entry
    }
    fn logger(e: &mut Engine, addr: u32, spans: &'static [(usize, u32)]) -> EventLog {
        let log: EventLog = Rc::new(RefCell::new(Vec::new()));
        let kept = Rc::clone(&log);
        e.register_double(addr, move |e, a| {
            let mut entry = a.to_vec();
            for &(index, count) in spans {
                entry.extend(words_at(e, a[index], count));
            }
            kept.borrow_mut().push(entry);
            Ret::default()
        });
        log
    }
    fn pass_doubles(e: &mut Engine) -> u32 {
        let allocator = e.mem.alloc(0x20);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let mut slots = [0u32; 16];
        slots[4] = ALLOCATOR_FREE;
        e.put_vtable(ALLOCATOR_VTABLE, &slots);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        for addr in [
            ALLOCATOR_FREE,
            MAP_INSERT,
            MAP_CLEAR_AND_DEALLOCATE,
            MAP_DESTRUCTOR,
            INVALIDATE_TIM_IN_AGENT,
        ] {
            noop(e, addr);
        }
        allocator
    }
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn words_at(e: &Engine, at: u32, count: u32) -> Vec<u32> {
        (0..count).map(|word| e.mem.u32(at + 4 * word)).collect()
    }
    const ALLOCATOR_FREE: u32 = 0x0900_8010;
    const ALLOCATOR_VTABLE: u32 = 0x0900_8100;
    fn noop(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }
    const COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE: u32 = 0x00cf_9c60;
    const FIRE_ISLAND_POST_COLLIDE_CALLBACK: u32 = 0x00d0_1650;
    const PROCESS_TRACK: u32 = 0x00cf_f3c0;
    const WORLD_UNLOCK_FIRST: u32 = 0x00c9_1120;
    const WORLD_UNLOCK_SECOND: u32 = 0x00c9_1140;
    fn collide_internal_world(e: &mut Engine) -> (u32, u32, u32, Vec<u32>) {
        let world = e.mem.alloc(0x400);
        let collision_input = e.mem.alloc(0x80);
        e.mem.set_u32(collision_input, 0x1000);
        e.mem.set_u32(world + 0x78, collision_input);
        e.mem.set_f32(world + 0x300, 2.0);
        e.mem.set_u32(world + 0x2f4, 3);
        let islands: Vec<u32> = (0..2)
            .map(|index| {
                let island = e.mem.alloc(0x80);
                e.mem.set_u32(island + 0x48, 0x700 + index);
                e.mem.set_u32(island + 0x4c, 5 + index);
                island
            })
            .collect();
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data, islands[0]);
        e.mem.set_u32(data + 4, islands[1]);
        e.mem.set_u32(world + 0x28, data);
        e.mem.set_u32(world + 0x2c, 2);
        let this = simulation(e, world);
        let step = e.mem.alloc(0x10);
        for (word, value) in [1.0f32, 2.0, 0.5, 2.0].into_iter().enumerate() {
            e.mem.set_f32(step + 4 * word as u32, value);
        }
        unlock_doubles(e);
        (this, step, world, islands)
    }
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| ret(stream));
        stream
    }
    fn simulation(e: &mut Engine, world: u32) -> u32 {
        let table = 0x0900_0f00;
        let slots: Vec<u32> = (0..16).map(|slot| SLOT_DOUBLES + 4 * slot).collect();
        e.put_vtable(table, &slots);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, table);
        e.mem.set_u32(this + 0xc, world);
        this
    }
    fn unlock_doubles(e: &mut Engine) {
        noop(e, WORLD_UNLOCK_FIRST);
        noop(e, WORLD_UNLOCK_SECOND);
    }
    const SLOT_DOUBLES: u32 = 0x0900_1000;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn collision_pass_calls_the_callback_for_unseen_entries_and_releases_its_storage() {
        Diff::new(entry!(0x00cf_9480, vector_ops::hkpsimulation::collision_pass_calls_the_callback_for_unseen_entries_and_releases_its_storage(u32, u32, i32, u32, u32, u32)))
            .goes_by_address(&[0x00c8_5750])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let _allocator = pass_doubles(e);
                e.mem.set_f32(OUTPUT_INITIAL_FLOAT, 1.5);
                let body_a = e.mem.alloc(0x40);
                let body_b = e.mem.alloc(0x40);
                let bodies = e.mem.alloc(8);
                e.mem.set_u32(bodies, body_a);
                e.mem.set_u32(bodies + 4, body_b);

                let plain = collidable(e, 0, 0x111);
                let other = collidable(e, 0, 0);
                let typed = collidable(e, 5, 0);
                let offset = collidable(e, 0, 0);
                e.mem.set_u8(offset + 0x10, 4);
                e.mem.set_u32(offset + 4 + 0xcc, 0x222);
                let entries = [
                    collision_entry(e, plain, other),
                    collision_entry(e, plain, other),
                    collision_entry(e, typed, offset),
                ];
                let list_a = e.mem.alloc(0x20);
                for (slot, (entry, key)) in
                    [(entries[0], 100u32), (entries[1], 101)].iter().enumerate()
                {
                    e.mem.set_u32(list_a + 8 * slot as u32, *entry);
                    e.mem.set_u32(list_a + 8 * slot as u32 + 4, *key);
                }
                let list_b = e.mem.alloc(0x20);
                e.mem.set_u32(list_b, entries[2]);
                e.mem.set_u32(list_b + 4, 102);
                e.register_double(GET_COLLISION_ENTRIES_SORTED, move |e, a| {
                    let (array, size, capacity) = if a[0] == body_a + 0x10 {
                        (list_a, 2, 0x8000_0002)
                    } else {
                        (list_b, 1, 5)
                    };
                    e.mem.set_u32(a[1], array);
                    e.mem.set_u32(a[1] + 4, size);
                    e.mem.set_u32(a[1] + 8, capacity);
                    Ret::default()
                });
                let find_count = Rc::new(Cell::new(0usize));
                let counted = Rc::clone(&find_count);

                e.register_double(MAP_FIND_KEY, move |_, _| {
                    let answer = [0i32, -1, 0][counted.get()];
                    counted.set(counted.get() + 1);
                    ret(answer as u32)
                });
                let _reserved = logger(e, MAP_RESERVE, &[(0, 3)]);
                let seen: EventLog = Rc::new(RefCell::new(Vec::new()));
                let kept = Rc::clone(&seen);
                e.register_double(PASS_CALLBACK, move |e, a| {
                    let mut entry = a.to_vec();
                    entry.extend(words_at(e, a[3] + 4, 1));
                    entry.extend(words_at(e, a[3] + 0x3030, 1));
                    entry.extend(words_at(e, a[3] + 0x3050, 2));
                    kept.borrow_mut().push(entry);
                    Ret::default()
                });
                let info = e.mem.alloc(0x80);
                args![PASS_THIS, bodies, 2i32, info, PASS_CALLBACK, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_simulation_collide_internal() {
        Diff::new(entry!(
            0x00cf_a080,
            vector_ops::hkpsimulation::hkp_simulation_collide_internal(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d0_1650])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            profile_stream(e);
            let (this, step, world, _islands) = collide_internal_world(e);
            let collision_input = e.mem.u32(world + 0x78);
            e.mem.set_u32(world + 0x198, 1);
            e.mem.set_u32(collision_input + 0x14, 99);
            noop(e, COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE);
            noop(e, FIRE_ISLAND_POST_COLLIDE_CALLBACK);
            let tracks: EventLog = Rc::new(RefCell::new(Vec::new()));
            let track_log = Rc::clone(&tracks);
            e.register_double(PROCESS_TRACK, move |e, a| {
                let mut entry = a.to_vec();
                entry.extend([e.mem.u32(a[2] + 0x60), e.mem.u32(a[2] + 0x14)]);
                track_log.borrow_mut().push(entry);
                Ret::default()
            });
            args![this, step].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpsimpleworldraycaster {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn broad_phase(e: &mut Engine, log: &EventLog, scratch_size: u32) -> u32 {
        let table = 0x0900_3000;
        e.put_vtable(
            table,
            &(0..0x1c)
                .map(|slot| 0x0900_3100 + 4 * slot)
                .collect::<Vec<u32>>(),
        );
        for slot in [0x5cu32, 0x60, 0x68] {
            let slot_log = Rc::clone(log);
            e.register_double(0x0900_3100 + slot, move |e, a| {
                let mut entry = vec![slot];
                entry.extend_from_slice(a);
                if slot == 0x5c {
                    entry.extend((0..8).map(|word| e.mem.u32(a[1] + 4 * word)));
                }
                if slot == 0x68 {
                    entry.extend(load_bits(e, a[1]));
                    entry.extend(load_bits(e, a[1] + 0x10));
                }
                slot_log.borrow_mut().push(entry);
                Ret {
                    eax: scratch_size,
                    ..Ret::default()
                }
            });
        }
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, table);
        object
    }
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        stream
    }
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    pub(crate) fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
        std::array::from_fn(|lane| e.mem.u32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hkp_simple_world_ray_caster_cast_ray() {
        Diff::new(entry!(
            0x00cf_aa40,
            vector_ops::hkpsimpleworldraycaster::hkp_simple_world_ray_caster_cast_ray(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _stream = profile_stream(e);
            let log: EventLog = Rc::new(RefCell::new(Vec::new()));
            let broad = broad_phase(e, &log, 0);
            let this = e.mem.alloc(0x40);
            let input = e.mem.alloc(0x30);
            store_vec(e, input, [1.0, 2.0, 3.0, 4.0]);
            let output = e.mem.alloc(0x60);
            let filter = 0x5000;
            args![this, broad, input, filter, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simple_world_ray_caster_cast_rays_from_single_point() {
        Diff::new(entry!(0x00cf_ad60, vector_ops::hkpsimpleworldraycaster::hkp_simple_world_ray_caster_cast_rays_from_single_point(Ptr, Ptr, Ptr, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let _stream = profile_stream(e);
                let log: EventLog = Rc::new(RefCell::new(Vec::new()));
                let broad = broad_phase(e, &log, 0);
                let this = e.mem.alloc(0x40);
                let input = e.mem.alloc(0x30);
                let output = e.mem.alloc(0x60);
                args![this, broad, input, 7u32, 0x6000u32, 0x99u32, output].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_92_transposes_and_takes_reciprocals_of_the_differences {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    fn store_lanes_00d1bad0(e: &mut Engine, at: u32, value: [f32; 4]) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(lane as u32 * 4), word.to_bits());
        }
    }
    fn vector(e: &mut Engine, lanes: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        store_lanes_00d1bad0(e, at, lanes);
        at
    }
    #[test]
    fn transposes_and_takes_reciprocals_of_the_differences() {
        Diff::new(entry!(0x00d1_bb50, vector_ops::support_92_transposes_and_takes_reciprocals_of_the_differences::transposes_and_takes_reciprocals_of_the_differences(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                store_lanes_00d1bad0(e, 0x0126_7e30, [0.0; 4]);
                store_lanes_00d1bad0(e, 0x010c_d670, [f32::from_bits(0x7f7f_ffee); 4]);
                store_lanes_00d1bad0(e, 0x010c_7170, [1.0; 4]);

                let a: Vec<[f32; 4]> = (0..4)
                    .map(|k| [1.0 + k as f32, 2.0 + k as f32, 3.0 + k as f32, 0.0])
                    .collect();
                let b: Vec<[f32; 4]> = a
                    .iter()
                    .map(|v| [v[0] + 2.0, v[1] + 4.0, v[2], 7.0])
                    .collect();
                let mut pointers = vec![];
                for k in 0..4 {
                    pointers.push(vector(e, a[k]));
                    pointers.push(vector(e, b[k]));
                }
                let out = e.mem.alloc(0x70);
                e.mem.set_u32(out + 0x60, 0x1111);
                args![
                    out,
                    pointers[0],
                    pointers[1],
                    pointers[2],
                    pointers[3],
                    pointers[4],
                    pointers[5],
                    pointers[6],
                    pointers[7],
                    0xabcdu32
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpspheremotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const ANGULAR_VELOCITY: u32 = 0xe0;
    const CENTRE_OF_MASS: u32 = 0x60;
    const INERTIA_FLOOR: u32 = 0x010c_9300;
    const INERTIA_FLOOR_REPLACEMENT: u32 = 0x0104_da4c;
    const INVERSE_INERTIA: u32 = 0xc0;
    const LINEAR_VELOCITY: u32 = 0xd0;
    fn dirty_matrix(e: &mut Engine) -> u32 {
        let out = e.mem.alloc(0x30);
        for lane in 0..12 {
            e.mem.set_u32(out + 4 * lane, 0xdead_beef);
        }
        out
    }
    fn plain_motion(e: &mut Engine, inverse: Vec4) -> u32 {
        motion(e, inverse, [0.0; 4], [0.0; 4], [0.0; 4])
    }
    fn motion(e: &mut Engine, inverse: Vec4, centre: Vec4, linear: Vec4, angular: Vec4) -> u32 {
        let this = e.mem.alloc(0x100);
        store_vec(e, this + INVERSE_INERTIA, inverse);
        store_vec(e, this + CENTRE_OF_MASS, centre);
        store_vec(e, this + LINEAR_VELOCITY, linear);
        store_vec(e, this + ANGULAR_VELOCITY, angular);
        this
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn diagonal_input(e: &mut Engine, values: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x30);
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(at + 0x14 * lane as u32, value);
        }
        at
    }
    const APPLY_FORCE_SLOT: u32 = 0x50;
    fn recording_slot(e: &mut Engine, this: u32, slot: u32) -> Seen {
        let target = 0x0900_0021;
        let mut slots = vec![0; 0x20];
        slots[(slot / 4) as usize] = target;
        e.put_vtable(0x0110_0000, &slots);
        e.mem.set_u32(this, 0x0110_0000);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(target, move |e, a| {
            let local = load_vec(e, a[1]);
            log.borrow_mut().push((a.to_vec(), local));
            Ret::default()
        });
        seen
    }
    type Seen = Rc<RefCell<Vec<(Vec<u32>, Vec4)>>>;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    const APPLY_TORQUE_SLOT: u32 = 0x54;
    #[test]
    fn hkp_sphere_motion_get_inertia_local() {
        Diff::new(entry!(
            0x00d1_e1d0,
            vector_ops::hkpspheremotion::hkp_sphere_motion_get_inertia_local(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let out = dirty_matrix(e);
            let this = plain_motion(e, [4.0, 0.0, 0.0, 0.0]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_get_inertia_world() {
        Diff::new(entry!(
            0x00d1_e230,
            vector_ops::hkpspheremotion::hkp_sphere_motion_get_inertia_world(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let out = dirty_matrix(e);
            let this = plain_motion(e, [0.5, 0.0, 0.0, 0.0]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_set_inertia_local() {
        Diff::new(entry!(
            0x00d1_e290,
            vector_ops::hkpspheremotion::hkp_sphere_motion_set_inertia_local(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let this = plain_motion(e, [9.0; 4]);
            let inertia = diagonal_input(e, [1.0, 4.0, 2.0]);
            args![this, inertia].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_get_inertia_inv_local() {
        Diff::new(entry!(
            0x00d1_e390,
            vector_ops::hkpspheremotion::hkp_sphere_motion_get_inertia_inv_local(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let out = dirty_matrix(e);
            let this = plain_motion(e, [2.5, 0.0, 0.0, 0.0]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_get_inertia_inv_world() {
        Diff::new(entry!(
            0x00d1_e3d0,
            vector_ops::hkpspheremotion::hkp_sphere_motion_get_inertia_inv_world(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let out = dirty_matrix(e);
            let this = plain_motion(e, [-3.0, 7.0, 7.0, 7.0]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_apply_point_impulse() {
        Diff::new(entry!(
            0x00d1_e410,
            vector_ops::hkpspheremotion::hkp_sphere_motion_apply_point_impulse(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let this = motion(
                e,
                [2.0, 3.0, 4.0, 0.5],
                [1.0, 2.0, 3.0, 0.0],
                [10.0, 20.0, 30.0, 40.0],
                [1.0, 1.0, 1.0, 1.0],
            );
            let impulse = e.mem.alloc(0x10);
            store_vec(e, impulse, [1.0, 2.0, 3.0, 4.0]);
            let point = e.mem.alloc(0x10);
            store_vec(e, point, [4.0, 6.0, 8.0, 9.0]);
            args![this, impulse, point].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_apply_angular_impulse() {
        Diff::new(entry!(
            0x00d1_e4a0,
            vector_ops::hkpspheremotion::hkp_sphere_motion_apply_angular_impulse(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let this = motion(
                e,
                [2.0, 3.0, 4.0, 0.5],
                [0.0; 4],
                [0.0; 4],
                [1.0, 1.0, 1.0, 1.0],
            );
            let impulse = e.mem.alloc(0x10);
            store_vec(e, impulse, [1.0, 2.0, 3.0, 4.0]);
            args![this, impulse].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_apply_force() {
        Diff::new(entry!(
            0x00d1_e4d0,
            vector_ops::hkpspheremotion::hkp_sphere_motion_apply_force(Ptr, f32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let this = motion(e, [9.0, 9.0, 9.0, 0.25], [0.0; 4], [1.0; 4], [0.0; 4]);
            let force = e.mem.alloc(0x10);
            store_vec(e, force, [2.0, 4.0, 6.0, 8.0]);
            args![this, 0.5f32, force].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_apply_force_ov2() {
        Diff::new(entry!(
            0x00d1_e520,
            vector_ops::hkpspheremotion::hkp_sphere_motion_apply_force_ov2(Ptr, f32, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let this = plain_motion(e, [1.0; 4]);
            let _seen = recording_slot(e, this, APPLY_FORCE_SLOT);
            let force = e.mem.alloc(0x10);
            store_vec(e, force, [2.0, 4.0, 6.0, 8.0]);
            let point = e.mem.alloc(0x10);
            args![this, 0.5f32, force, point].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_apply_torque() {
        Diff::new(entry!(
            0x00d1_e560,
            vector_ops::hkpspheremotion::hkp_sphere_motion_apply_torque(Ptr, f32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let this = plain_motion(e, [1.0; 4]);
            let _seen = recording_slot(e, this, APPLY_TORQUE_SLOT);
            let torque = e.mem.alloc(0x10);
            store_vec(e, torque, [1.0, -2.0, 4.0, 0.0]);
            args![this, 2.0f32, torque].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpboxmotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn motion(e: &mut Engine, log: &Log) -> u32 {
        e.map(0x0100_0000, 0x0030_0000);
        let table = e.mem.alloc(0x60);
        e.mem.set_u32(table + 0x10, SLOT_INVERSE_MASS);
        e.mem.set_u32(table + 0x50, SLOT_FORCE_AT_POINT);
        e.mem.set_u32(table + 0x54, SLOT_TORQUE);
        for address in [SLOT_INVERSE_MASS, SLOT_FORCE_AT_POINT, SLOT_TORQUE] {
            let sink = Rc::clone(log);
            e.register_double(address, move |e, a| {
                let mut words = a.to_vec();
                if address != SLOT_INVERSE_MASS {
                    words.extend(bits(load_vec(e, a[1])));
                }
                sink.borrow_mut().push((address, words));
                Ret::default()
            });
        }
        let motion = e.mem.alloc(0x100);
        e.mem.set_u32(motion, table);
        store_vec(e, motion + 0x10, [1.0, 2.0, 0.0, 1.0]);
        store_vec(e, motion + 0x20, [0.0, 1.0, 3.0, 2.0]);
        store_vec(e, motion + 0x30, [2.0, 0.0, 1.0, 3.0]);
        store_vec(e, motion + 0x60, [1.0, 1.0, 1.0, 0.0]);
        store_vec(e, motion + 0xc0, [2.0, 3.0, 4.0, 5.0]);
        store_vec(e, motion + 0xd0, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, motion + 0xe0, [5.0, 6.0, 7.0, 8.0]);
        motion
    }
    const SLOT_FORCE_AT_POINT: u32 = 0x0900_0002;
    const SLOT_INVERSE_MASS: u32 = 0x0900_0001;
    const SLOT_TORQUE: u32 = 0x0900_0003;
    fn bits(v: Vec4) -> [u32; 4] {
        v.map(f32::to_bits)
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const FLOAT_ONE: u32 = 0x0101_2068;
    const MOTION_CONSTRUCT: u32 = 0x00c8_6530;
    const LOCAL_CLAMP: u32 = 0x0104_da4c;
    const SET_MUL_INVERSE: u32 = 0x00cd_5610;
    const CHANGE_BASIS: u32 = 0x00cd_5880;
    const WORLD_CLAMP: u32 = 0x010c_7200;
    fn vector(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, v);
        address
    }
    #[test]
    fn hkp_box_motion_set_mass() {
        Diff::new(entry!(
            0x00d1_e670,
            vector_ops::hkpboxmotion::hkp_box_motion_set_mass(Ptr, f32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            args![m, 4.0f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn construct_fills_the_box_motion_fields() {
        Diff::new(entry!(0x00d1_e690, vector_ops::hkpboxmotion::construct_fills_the_box_motion_fields(Ptr, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.set_global(FLOAT_ONE, 1.0f32);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&seen);
                e.register_double(MOTION_CONSTRUCT, move |_, a| {
                    sink.borrow_mut().push(a.to_vec());
                    Ret::default()
                });
                let this = e.mem.alloc(0x100);
                args![this, 5u32, 6u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_box_motion_get_inertia_local() {
        Diff::new(entry!(
            0x00d1_e6f0,
            vector_ops::hkpboxmotion::hkp_box_motion_get_inertia_local(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            e.set_global(LOCAL_CLAMP, 0.001f32);
            store_vec(e, m + 0xc0, [0.5, 0.25, 0.0, 9.0]);
            let out = e.mem.alloc(0x30);
            for offset in 0..12 {
                e.mem.set_u32(out + 4 * offset, 0x1234_5678);
            }
            args![m, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_set_inertia_local() {
        Diff::new(entry!(
            0x00d1_e750,
            vector_ops::hkpboxmotion::hkp_box_motion_set_inertia_local(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            let inertia = e.mem.alloc(0x30);
            e.mem.set_f32(inertia, 2.0);
            e.mem.set_f32(inertia + 0x14, 4.0);
            e.mem.set_f32(inertia + 0x28, 8.0);
            e.mem.set_u32(m + 0xcc, 0x7f80_0001);
            args![m, inertia].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_get_inertia_inv_local() {
        Diff::new(entry!(
            0x00d1_e7b0,
            vector_ops::hkpboxmotion::hkp_box_motion_get_inertia_inv_local(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            e.mem.set_u32(m + 0xc4, 0x7f80_0001);
            let out = e.mem.alloc(0x30);
            for offset in 0..12 {
                e.mem.set_u32(out + 4 * offset, 0x1234_5678);
            }
            args![m, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_set_inertia_inv_local() {
        Diff::new(entry!(
            0x00d1_e810,
            vector_ops::hkpboxmotion::hkp_box_motion_set_inertia_inv_local(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            let inertia = e.mem.alloc(0x30);
            e.mem.set_u32(inertia, 0x7f80_0001);
            e.mem.set_f32(inertia + 0x14, 6.0);
            e.mem.set_f32(inertia + 0x28, 7.0);
            args![m, inertia].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_get_inertia_inv_world() {
        Diff::new(entry!(
            0x00d1_e850,
            vector_ops::hkpboxmotion::hkp_box_motion_get_inertia_inv_world(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            let sink = Rc::clone(&log);
            e.register_double(SET_MUL_INVERSE, move |e, a| {
                let mut words = a.to_vec();
                for row in 0..3 {
                    words.extend(bits(load_vec(e, a[1] + 0x10 * row)));
                }
                sink.borrow_mut().push((SET_MUL_INVERSE, words));
                Ret::default()
            });
            let out = e.mem.alloc(0x30);
            args![m, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_get_inertia_world() {
        Diff::new(entry!(
            0x00d1_e8c0,
            vector_ops::hkpboxmotion::hkp_box_motion_get_inertia_world(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            store_vec(e, WORLD_CLAMP, [0.5, 0.5, 8.0, 0.5]);
            let sink = Rc::clone(&log);
            e.register_double(CHANGE_BASIS, move |_, a| {
                sink.borrow_mut().push((CHANGE_BASIS, a.to_vec()));
                Ret::default()
            });
            let out = e.mem.alloc(0x30);
            args![m, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_apply_force() {
        Diff::new(entry!(
            0x00d1_e920,
            vector_ops::hkpboxmotion::hkp_box_motion_apply_force(Ptr, f32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            let force = vector(e, [2.0, 4.0, 6.0, 8.0]);
            args![m, 0.5f32, force].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_apply_force_ov2() {
        Diff::new(entry!(
            0x00d1_e970,
            vector_ops::hkpboxmotion::hkp_box_motion_apply_force_ov2(Ptr, f32, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            let force = vector(e, [2.0, 4.0, 6.0, 8.0]);
            args![m, 0.5f32, force, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_apply_torque() {
        Diff::new(entry!(
            0x00d1_e9b0,
            vector_ops::hkpboxmotion::hkp_box_motion_apply_torque(Ptr, f32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            let torque = vector(e, [2.0, 4.0, 6.0, 8.0]);
            args![m, 2.0f32, torque].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpsimpleshapephantom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const CAST_RECORD_EPSILON: u32 = 0x0104_da4c;
    const TOLERANCE_SCALE: u32 = 0x0101_1588;
    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn phantom_scene(e: &mut Engine, log: &EventLog) -> (u32, u32, u32, [u32; 2]) {
        e.set_global(TOLERANCE_SCALE, 0.5f64);
        e.set_global(CAST_RECORD_EPSILON, 1.0e-7f32);
        let this = e.mem.alloc(0x180);
        let world = e.mem.alloc(0x100);
        let collision_input = e.mem.alloc(0x80);
        let dispatcher = e.mem.alloc(0xa00);
        e.mem.set_u32(this + 8, world);
        e.mem.set_u32(world + 0x78, collision_input);
        e.mem.set_u32(world + 0x80, dispatcher);
        e.mem.set_u32(collision_input, dispatcher);
        for (offset, word) in [
            (4u32, 0x11u32),
            (0xc, 0x13),
            (0x10, 0x14),
            (0x14, 0x15),
            (0x70, 0x77),
        ] {
            e.mem.set_u32(collision_input + offset, word);
        }
        e.mem.set_f32(collision_input + 8, 4.0);
        for lane in 0..4u32 {
            e.mem
                .set_f32(collision_input + 0x20 + 4 * lane, 1.0 + lane as f32);
            e.mem
                .set_f32(collision_input + 0x30 + 4 * lane, 5.0 + lane as f32);
            e.mem
                .set_f32(collision_input + 0x40 + 4 * lane, 9.0 + lane as f32);
        }

        let shape = e.mem.alloc(0x20);
        e.put_vtable(SHAPE_VTABLE, &[0, 0, 0, 0, 0, 0, 0, GET_AABB_DOUBLE]);
        e.mem.set_u32(shape, SHAPE_VTABLE);
        e.mem.set_u32(shape + 0xc, 1);
        e.mem.set_u32(this + 0x10, shape);
        let get_aabb_log = Rc::clone(log);
        e.register_double(GET_AABB_DOUBLE, move |e, a| {
            get_aabb_log
                .borrow_mut()
                .push(vec![GET_AABB_DOUBLE, a[0], a[1], a[2]]);
            store_vec(e, a[3], [-1.0, -1.0, -1.0, 0.0]);
            store_vec(e, a[3] + 0x10, [1.0, 1.0, 1.0, 0.0]);
            Ret::default()
        });

        let mut others = [0u32; 2];
        for (index, shape_type) in [2u32, 3].into_iter().enumerate() {
            let other_shape = e.mem.alloc(0x20);
            e.mem.set_u32(other_shape + 0xc, shape_type);
            let other = e.mem.alloc(0x20);
            e.mem.set_u32(other, other_shape);
            others[index] = other;
        }
        let array = pointer_array(e, &others);
        e.mem.set_u32(this + 0x160, array);
        e.mem.set_u32(this + 0x164, 2);

        e.mem.set_u8(dispatcher + 450, 1);
        e.mem.set_u8(dispatcher + 451, 2);
        for kind in 1..3u32 {
            for (slot, offset) in [(0u32, 0x9a4u32), (1, 0x9a8), (2, 0x9ac)] {
                let function = FUNCTIONS + kind * 0x10 + slot;
                e.mem.set_u32(dispatcher + kind * 20 + offset, function);
                log_calls(e, function, log, 0);
            }
        }
        (this, collision_input, dispatcher, others)
    }
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    const FUNCTIONS: u32 = 0x0900_4000;
    const GET_AABB_DOUBLE: u32 = 0x0900_311c;
    const SHAPE_VTABLE: u32 = 0x0900_3100;
    fn log_calls(e: &mut Engine, address: u32, log: &EventLog, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let array = e.mem.alloc(4 * items.len() as u32 + 4);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *item);
        }
        array
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hkp_simple_shape_phantom_get_closest_points() {
        Diff::new(entry!(
            0x00d1_f4a0,
            vector_ops::hkpsimpleshapephantom::hkp_simple_shape_phantom_get_closest_points(
                Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let (this, _collision_input, _, _others) = phantom_scene(e, &log);
            args![this, 0xc011u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkptriangleshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    const ALL_ONES: u32 = 0x010c_e1c0;
    const BUNDLE_THRESHOLD_FACTOR: u32 = 0x010c_e1e0;
    const EDGE_THRESHOLD_FACTOR: u32 = 0x010c_b430;
    const EXTRUSION_FACTOR_TABLE: u32 = 0x011b_3b20;
    const ONES_CAST_RAY: u32 = 0x010e_c7f0;
    const ONE_THIRD: u32 = 0x0106_c2e0;
    const VERTEX_INDEX_TABLE: u32 = 0x011b_3b4c;
    fn vector_at(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, v);
        address
    }
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const LANE_BITS: u32 = 0x010c_92e0;

    pub(crate) const ONES: u32 = 0x010c_7170;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn the_edge_function_of_four_points() {
        Diff::new(entry!(
            0x00d2_01a0,
            vector_ops::hkptriangleshape::the_edge_function_of_four_points(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let a = vector_at(e, [0.0, 0.0, 0.0, 0.0]);
            let b = vector_at(e, [1.0, 0.0, 0.0, 0.0]);
            let n = vector_at(e, [0.0, 0.0, 1.0, 0.0]);
            let points = e.mem.alloc(0x30);
            store_vec(e, points, [0.0, 1.0, 2.0, 3.0]);
            store_vec(e, points + 0x10, [0.5, 1.0, -2.0, 0.25]);
            store_vec(e, points + 0x20, [7.0, 7.0, 7.0, 7.0]);
            let out = e.mem.alloc(0x10);
            args![a, points, b, n, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmoppagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const AABB_CAST: u32 = 0x00da_8180;
    const HALF: u32 = 0x0101_6248;
    const ONES: u32 = 0x010e_c7f0;
    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    const TRANSFORM_VECTOR: u32 = 0x004b_4ab0;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    const SHAPE_SLOT: u32 = 0x0900_0201;
    fn log_double(e: &mut Engine, addr: u32, log: &Log, tag: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            sink.borrow_mut().push(row);
            Ret::default()
        });
    }
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn hkp_mopp_agent_static_linear_cast() {
        Diff::new(entry!(
            0x00d2_f0d0,
            vector_ops::hkpmoppagent::hkp_mopp_agent_static_linear_cast(Ptr, Ptr, Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00cb_22f0, 0x004b_4ab0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.set_global(HALF, 0.5f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }
            log_double(e, SET_MUL_INVERSE_MUL, &log, 1);
            e.register_double(SHAPE_SLOT, {
                let sink = Rc::clone(&log);
                move |e, a| {
                    sink.borrow_mut().push(vec![2, a[0], a[1], a[2], a[3]]);
                    for (lane, v) in [0.0f32, 2.0, 4.0, 6.0].into_iter().enumerate() {
                        e.mem.set_f32(a[3] + 4 * lane as u32, v);
                    }
                    for (lane, v) in [2.0f32, 4.0, 8.0, 10.0].into_iter().enumerate() {
                        e.mem.set_f32(a[3] + 0x10 + 4 * lane as u32, v);
                    }
                    Ret::default()
                }
            });
            e.register_double(TRANSFORM_VECTOR, {
                let sink = Rc::clone(&log);
                move |e, a| {
                    sink.borrow_mut().push(vec![3, a[0], a[1], a[2]]);
                    for (lane, v) in [10.0f32, 20.0, 30.0, 40.0].into_iter().enumerate() {
                        e.mem.set_f32(a[0] + 4 * lane as u32, v);
                    }
                    Ret::default()
                }
            });
            e.register_double(AABB_CAST, {
                let sink = Rc::clone(&log);
                move |e, a| {
                    let mut row = vec![4, a[1], a[2], a[3]];
                    row.extend((0..14).map(|i| e.mem.u32(a[1] + 4 * i)));
                    sink.borrow_mut().push(row);
                    Ret::default()
                }
            });
            let shape_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(shape_vtable + 0x1c, SHAPE_SLOT);
            let shape = e.mem.alloc(0x10);
            e.mem.set_u32(shape, shape_vtable);
            let body_a = e.mem.alloc(0x20);
            e.mem.set_u32(body_a, shape);
            e.mem.set_u32(body_a + 8, 0xa000);
            let body_b = e.mem.alloc(0x20);
            e.mem.set_u32(body_b + 8, 0xb000);
            let input = e.mem.alloc(0x80);
            e.mem.set_f32(input + 8, 0.25);
            args![body_a, body_b, input, 0x7001u32, 0x7002u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_keeps_the_constructed_object_when_the_holder_word_is_set {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install(e: &mut Engine, holder_word_c: u32) -> Scene {
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(0x0101_2054, 0xbf80_0000);
        e.set_global(0x0126_835c, 3u32);
        let stream = e.mem.alloc(0x40);
        let records = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(0x00fd_f044, move |_, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        let info = e.mem.alloc(0x80);
        for word in 0..0x20 {
            e.mem.set_u32(info + word * 4, 0x3000 + word);
        }
        let holder = e.mem.alloc(0x80);
        e.mem.set_u32(info, holder);
        e.mem.set_u32(holder, 0x5000);
        e.mem.set_u32(holder + 8, 0x5008);
        e.mem.set_u32(holder + 0xc, holder_word_c);
        for word in 0..11 {
            e.mem.set_u32(holder + 0x20 + word * 4, 0x6000 + word);
        }
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable, 0x0900_00a1);
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 0x1c, 9);
        e.mem.set_u32(object + 0x20, 0x4000_0004);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0x7777);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [0x00d3_3260, 0x00d0_1a60, 0x0900_00a1] {
            e.register(address, |_, _| Ret::default());
        }
        e.register_double(0x00cf_5640, move |e, a| {
            assert_eq!(e.mem.u32(a[1]), 0x5000);
            Ret {
                eax: object,
                ..Ret::default()
            }
        });
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(0x00d3_5770, move |e, a| {
            let mut words = a.to_vec();
            for word in 0..0x20 {
                words.push(e.mem.u32(a[0] + word * 4));
            }
            let record = e.mem.u32(a[0]);
            for word in 0..0x14 {
                words.push(e.mem.u32(record + word * 4));
            }
            for offset in [0x60, 0x70, 0x74, 0x78, 0x7c] {
                words.push(e.mem.u32(a[0] + offset));
            }
            *log.borrow_mut() = words;
            Ret {
                eax: 0x1234,
                ..Ret::default()
            }
        });
        Scene { info }
    }
    struct Scene {
        info: u32,
    }
    #[test]
    fn keeps_the_constructed_object_when_the_holder_word_is_set() {
        Diff::new(entry!(0x00d3_65d0, vector_ops::support_92_keeps_the_constructed_object_when_the_holder_word_is_set::keeps_the_constructed_object_when_the_holder_word_is_set(Ptr, u32, u32, u32, u32) -> u32))
            .goes_by_address(&[0x00d0_1a60, 0x00c8_5750])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let scene = install(e, 0x5c5c);
                args![scene.info, 0u32, 0u32, 0u32, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpboxboxagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CALC_MANIFOLD: u32 = 0x00db_2960;
    const SKIN_WIDTH: u32 = 0x0101_3ea4;
    fn box_body(e: &mut Engine, radius: f32, half: [f32; 4]) -> (u32, u32) {
        let shape = e.mem.alloc(0x40);
        e.mem.set_f32(shape + 0x10, radius);
        for (lane, value) in half.into_iter().enumerate() {
            e.mem.set_f32(shape + 0x20 + 4 * lane as u32, value);
        }
        let motion = e.mem.alloc(0x20);
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        (body, motion)
    }
    fn install_manifold(e: &mut Engine) -> Objects {
        let seen: Objects = Rc::default();
        let log = Rc::clone(&seen);
        e.register_double(CALC_MANIFOLD, move |e, a| {
            let words = (0..0x2e).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
            log.borrow_mut().push((words, a[1]));
            e.mem.set_u8(a[1] + 0x21, 0x5a);
            Ret::default()
        });
        seen
    }
    fn monitor_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x40);
        e.mem.set_u32(stream + 0xc, stream + 0x40);
        e.mem.set_u32(MONITOR_SLOT, 5);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 5);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }
    type Objects = Rc<RefCell<Vec<(Vec<u32>, u32)>>>;
    pub(super) const MONITOR_SLOT: u32 = 0x0126_835c;
    pub(super) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn hk_box_box_agent3_process() {
        Diff::new(entry!(0x00d3_fe90, vector_ops::hkpboxboxagent3::hk_box_box_agent3_process(Ptr, Ptr, Ptr, u32, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let _stream = monitor_stream(e);
                let _seen = install_manifold(e);
                e.mem.set_f32(SKIN_WIDTH, 0.01);
                let (a, _motion_a) = box_body(e, 0.5, [1.0, 2.0, 3.0, 4.0]);
                let (b, _motion_b) = box_body(e, 0.25, [10.0, 20.0, 30.0, 40.0]);
                let collision_input = e.mem.alloc(0x20);
                e.mem.set_f32(collision_input + 8, 0.125);
                let input = e.mem.alloc(0x80);
                e.mem.set_u32(input, a);
                e.mem.set_u32(input + 4, b);
                e.mem.set_u32(input + 0xc, collision_input);
                e.mem.set_u32(input + 0x10, 0x4444);
                for word in 8..0x18 {
                    e.mem.set_u32(input + 4 * word, 0x2000 + word);
                }
                let entry = e.mem.alloc(0x40);
                let output = e.mem.alloc(0x80);
                args![input, entry, output, 0u32, 0x5757u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpstoragesampledheightfieldshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE: u32 = 0x0040_1000;
    const CELL_BIAS: u32 = 0x011b_1bd0;
    const LARGE_F32: u32 = 0x0104_da48;
    const ONE_F32: u32 = 0x0101_2068;
    const ONE_F64: u32 = 0x0101_2070;
    const LARGE: f32 = 3.0e30;
    type HeightQueries = Rc<RefCell<Vec<(u32, u32)>>>;
    fn height_field(e: &mut Engine, flip: u8) -> (u32, HeightQueries) {
        let asked = Rc::new(RefCell::new(Vec::new()));
        let asked_log = Rc::clone(&asked);
        e.register_double(HEIGHT_SLOT_DOUBLE, move |_, a| {
            asked_log.borrow_mut().push((a[1], a[2]));
            Ret {
                st0: surface(a[1], a[2]),
                ..Ret::default()
            }
        });
        e.register_double(FLAG_SLOT_DOUBLE, move |e, a| {
            e.mem.set_u8(a[1], flip);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x34, HEIGHT_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x38, FLAG_SLOT_DOUBLE);
        let field = e.mem.alloc(0x80);
        e.mem.set_u32(field, vtable);
        e.mem.set_u32(field + 0x10, 4);
        e.mem.set_u32(field + 0x14, 4);
        for lane in 0..4 {
            e.mem.set_f32(field + 0x20 + 4 * lane, 1.0);
            e.mem.set_f32(field + 0x30 + 4 * lane, 1.0);
        }
        (field, asked)
    }
    const FLAG_SLOT_DOUBLE: u32 = 0x0900_0038;
    const HEIGHT_SLOT_DOUBLE: u32 = 0x0900_0034;
    fn surface(column: u32, row: u32) -> f64 {
        f64::from(2 * column + 3 * row) + f64::from(column * row) / 4.0
    }
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    #[test]
    fn constructor_copies_the_source_and_samples_its_heights() {
        Diff::new(entry!(0x00d4_9750, vector_ops::hkpstoragesampledheightfieldshape::constructor_copies_the_source_and_samples_its_heights(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(ONE_F32, 1.0f32);
                e.set_global(LARGE_F32, LARGE);
                e.set_global(ONE_F64, 1.0f64);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                for lane in 0..4 {
                    e.set_global(CELL_BIAS + 4 * lane, 196608.0f32);
                }

                let (source, _asked) = height_field(e, 1);
                e.mem.set_u32(source + 0x10, 3);
                e.mem.set_u32(source + 0x14, 2);
                e.mem.set_u32(source + 0x18, 0x7fa0_0000);
                for lane in 0..16 {
                    e.mem.set_u8(source + 0x20 + lane, lane as u8 + 1);
                    e.mem.set_u8(source + 0x50 + lane, 0x80 + lane as u8);
                }
                let requests = Rc::new(RefCell::new(Vec::new()));
                let request_log = Rc::clone(&requests);
                let storage = e.mem.alloc(0x40);
                e.register_double(ALLOCATE, move |_, a| {
                    request_log.borrow_mut().push(a[0]);
                    Ret {
                        eax: storage,
                        ..Ret::default()
                    }
                });
                let this = e.mem.alloc(0x80);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpstorageextendedmeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};

    #[test]
    fn the_subpart_header_copy_skips_the_middle_words() {
        Diff::new(entry!(0x00d4_abf0, vector_ops::hkpstorageextendedmeshshape::the_subpart_header_copy_skips_the_middle_words(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let src = e.mem.alloc(0x60);
                let dest = e.mem.alloc(0x60);
                for i in 0..0x18u32 {
                    e.mem.set_u32(src + 4 * i, 0x100 + i);
                    e.mem.set_u32(dest + 4 * i, 0xdead_0000);
                }
                args![dest, src].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_93_stores_the_frame_through_both_matrices {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    const HALF_00D4F3D0: u32 = 0x0101_6248;
    type Lanes = [f32; 4];
    const THREE_00D4F3D0: u32 = 0x0101_7718;
    const ZERO_00D4F3D0: u32 = 0x0101_1d78;
    fn store_00d4f3d0(e: &mut Engine, at: u32, value: Lanes) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(lane as u32 * 4), word.to_bits());
        }
    }
    fn put(e: &mut Engine, lanes: Lanes) -> u32 {
        let at = e.mem.alloc(0x10);
        store_00d4f3d0(e, at, lanes);
        at
    }
    fn rows(e: &mut Engine, rows: [Lanes; 3]) -> u32 {
        let at = e.mem.alloc(0x30);
        for (index, row) in rows.into_iter().enumerate() {
            store_00d4f3d0(e, at + index as u32 * 0x10, row);
        }
        at
    }
    #[test]
    fn stores_the_frame_through_both_matrices() {
        Diff::new(entry!(0x00d4_f3d0, vector_ops::support_93_stores_the_frame_through_both_matrices::stores_the_frame_through_both_matrices(Ptr, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(ZERO_00D4F3D0, 0.0);
                e.mem.set_f32(THREE_00D4F3D0, 3.0);
                e.mem.set_f32(HALF_00D4F3D0, 0.5);

                let this = e.mem.alloc(0x100);
                let identity = rows(
                    e,
                    [
                        [1.0, 0.0, 0.0, 0.0],
                        [0.0, 1.0, 0.0, 0.0],
                        [0.0, 0.0, 1.0, 0.0],
                    ],
                );

                let swap = rows(
                    e,
                    [
                        [0.0, 1.0, 0.0, 0.0],
                        [1.0, 0.0, 0.0, 0.0],
                        [0.0, 0.0, 1.0, 0.0],
                    ],
                );
                let a = put(e, [3.0, 0.0, 0.0, 0.0]);
                let b = put(e, [0.0, 5.0, 0.0, 0.0]);
                args![this, identity, swap, a, b].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn stores_two_normalised_pairs_and_their_cross_products() {
        Diff::new(entry!(0x00d4_f5d0, vector_ops::support_93_stores_the_frame_through_both_matrices::stores_two_normalised_pairs_and_their_cross_products(Ptr, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(ZERO_00D4F3D0, 0.0);
                e.mem.set_f32(THREE_00D4F3D0, 3.0);
                e.mem.set_f32(HALF_00D4F3D0, 0.5);

                let this = e.mem.alloc(0x100);
                let direct_a = put(e, [0.0, 0.0, 2.0, 0.0]);
                let copy_a = put(e, [3.0, 0.0, 0.0, 0.0]);
                let direct_b = put(e, [0.0, 4.0, 0.0, 0.0]);
                let copy_b = put(e, [0.0, 0.0, 7.0, 0.0]);
                args![this, copy_a, copy_b, direct_a, direct_b].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpplaneshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    const ABSOLUTE_MASK: u32 = 0x0101_7d10;
    const CENTRE: u32 = 0x20;
    const HALF_EXTENTS: u32 = 0x30;
    const HALF_VECTOR: u32 = 0x010c_71d0;
    const ONES: u32 = 0x010e_c7f0;
    const PLANE: u32 = 0x10;
    fn plane_shape(e: &mut Engine) -> u32 {
        let shape = e.mem.alloc(0x40);
        set_vec(e, shape + PLANE, [0.0, 1.0, 0.0, 0.0]);
        set_vec(e, shape + CENTRE, [0.0; 4]);
        set_vec(e, shape + HALF_EXTENTS, [10.0, 10.0, 10.0, 0.0]);
        shape
    }
    fn set_vec(e: &mut Engine, address: u32, v: Vec4) {
        store_vec(e, address, v);
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn plane_shape_collide_spheres() {
        Diff::new(entry!(
            0x00d5_5160,
            vector_ops::hkpplaneshape::plane_shape_collide_spheres(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for page in [0x010e_c000, 0x0101_7000, 0x010c_7000, 0x0126_8000] {
                e.map(page, 0x1000);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
            }

            let shape = plane_shape(e);
            e.mem.set_f32(shape + 0x1c, 1.0);
            let data = e.mem.alloc(0x20);
            set_vec(e, data, [3.0, 5.0, 7.0, 0.5]);
            set_vec(e, data + 0x10, [0.0, -2.0, 0.0, 1.0]);
            let spheres = e.mem.alloc(8);
            e.mem.set_u32(spheres, data);
            e.mem.set_u32(spheres + 4, 2);
            let output = e.mem.alloc(0x20);
            args![shape, spheres, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_box_constructor_sets_the_header_and_the_centre_and_half_extents() {
        Diff::new(entry!(0x00d5_51d0, vector_ops::hkpplaneshape::the_box_constructor_sets_the_header_and_the_centre_and_half_extents(Ptr, u32, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                for page in [0x010e_c000, 0x0101_7000, 0x010c_7000, 0x0126_8000] {
                    e.map(page, 0x1000);
                }
                for lane in 0..4 {
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                    e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
                    e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                }

                let shape = e.mem.alloc(0x40);
                let plane = e.mem.alloc(0x10);
                set_vec(e, plane, [0.0, 0.0, 1.0, -4.0]);
                let aabb = e.mem.alloc(0x20);
                set_vec(e, aabb, [-2.0, -4.0, 0.0, 0.0]);
                set_vec(e, aabb + 0x10, [6.0, 4.0, 8.0, 0.0]);
                args![shape, plane, aabb].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_centre_constructor_derives_the_plane_offset() {
        Diff::new(entry!(0x00d5_5240, vector_ops::hkpplaneshape::the_centre_constructor_derives_the_plane_offset(Ptr, u32, u32, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                for page in [0x010e_c000, 0x0101_7000, 0x010c_7000, 0x0126_8000] {
                    e.map(page, 0x1000);
                }
                for lane in 0..4 {
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                    e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
                    e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                }

                let shape = e.mem.alloc(0x40);
                let normal = e.mem.alloc(0x10);
                set_vec(e, normal, [0.0, 1.0, 0.0, 9.0]);
                let centre = e.mem.alloc(0x10);
                set_vec(e, centre, [1.0, 3.0, 2.0, 0.0]);
                let half = e.mem.alloc(0x10);
                set_vec(e, half, [5.0, 6.0, 7.0, 8.0]);
                args![shape, normal, centre, half].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpcylindershape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    const CONVEX_RADIUS: u32 = 0x10;
    const CYLINDER_RADIUS: u32 = 0x14;
    const DIRECTION_U: u32 = 0x40;
    const DIRECTION_V: u32 = 0x50;
    const EPSILON: u32 = 0x0104_da4c;
    const EXTENT_LIMIT_DOUBLE: u32 = 0x010d_0f68;
    const FOUR_DOUBLE: u32 = 0x0101_db80;
    const HALF: u32 = 0x0101_6248;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const ID_ANGLE_SCALE: u32 = 0x011b_5be4;
    const INDEX_BIAS: u32 = 0x0103_c7c8;
    const INDEX_OFFSET: u32 = 0x011b_5be8;
    const INDEX_SLOPE: u32 = 0x011b_5be0;
    const LANE_MASK: u32 = 0x010c_bfc0;
    const LARGE_DISTANCE: u32 = 0x0104_da48;
    const MINUS_ONE: u32 = 0x0101_2054;
    const ONES: u32 = 0x010e_c7f0;
    const RADIUS_FACTOR: u32 = 0x18;
    const ROOT_HALF_DOUBLE: u32 = 0x010d_0f10;
    const THREE: u32 = 0x0101_7718;
    const TINY_LENGTH_SQUARED: u32 = 0x010c_b428;
    const VERTEX_A: u32 = 0x20;
    const VERTEX_B: u32 = 0x30;
    type Vec4 = [f32; 4];
    const ZERO: u32 = 0x0101_1d78;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn angle_pair(low: u32) -> (f32, f32) {
        let step = (low as f64 + 0.5) as f32;
        let first = (step as f64 * f32::from_bits(0x3ebe_8495) as f64) as f32;
        let second = ((1.0 - first as f64 * first as f64) as f32).sqrt();
        (first, second)
    }
    fn cylinder(e: &mut Engine, convex_radius: f32, factor: f32) -> Ptr {
        let this = e.mem.alloc(0x60);
        e.mem.set_f32(this + CONVEX_RADIUS, convex_radius);
        e.mem.set_f32(this + CYLINDER_RADIUS, 1.0);
        e.mem.set_f32(this + RADIUS_FACTOR, factor);
        store_vec(e, this + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + VERTEX_B, [0.0, 0.0, 2.0, 0.0]);
        store_vec(e, this + DIRECTION_U, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + DIRECTION_V, [0.0, 1.0, 0.0, 0.0]);
        Ptr::new(this)
    }
    fn vector_at(e: &mut Engine, v: Vec4) -> Ptr {
        let address = e.mem.alloc(16);
        store_vec(e, address, v);
        Ptr::new(address)
    }
    #[test]
    fn hkp_cylinder_shape_get_supporting_vertex_impl() {
        Diff::new(entry!(
            0x00d5_7400,
            vector_ops::hkpcylindershape::hkp_cylinder_shape_get_supporting_vertex_impl(
                Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .goes_by_address(&[0x00ed_2808, 0x00ed_2795, 0x00ed_5ae4, 0x00ed_5abb])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(EPSILON, f32::from_bits(0x3400_0000));
            e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
            e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
            e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
            e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
            e.set_global(INDEX_OFFSET, -1.0f32);
            e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(FOUR_DOUBLE, 4.0f64);
            e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
            e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem
                    .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
            }

            let this = cylinder(e, 0.1, 1.0);
            let out = e.mem.alloc(16);
            let (_first, _second) = angle_pair(1);

            let along_x = vector_at(e, [1.0, 0.0, 0.0, 0.0]);
            args![this, along_x, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_cylinder_shape_get_centre_impl() {
        Diff::new(entry!(
            0x00d5_7830,
            vector_ops::hkpcylindershape::hkp_cylinder_shape_get_centre_impl(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(EPSILON, f32::from_bits(0x3400_0000));
            e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
            e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
            e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
            e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
            e.set_global(INDEX_OFFSET, -1.0f32);
            e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(FOUR_DOUBLE, 4.0f64);
            e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
            e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem
                    .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
            }

            let this = cylinder(e, 0.0, 1.0);
            let out = e.mem.alloc(16);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkdisplaycylinder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hk_display_cylinder_constructor() {
        Diff::new(entry!(0x00d5_8510, vector_ops::hkdisplaycylinder::hk_display_cylinder_constructor(Ptr, Ptr, Ptr, f32, i32, i32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let this = e.mem.alloc(0x90);
                for offset in (0..0x90).step_by(4) {
                    e.mem.set_u32(this + offset, 0xdead_beef);
                }
                let a = e.mem.alloc(0x10);
                let b = e.mem.alloc(0x10);
                store_vec(e, a, [1.0, 2.0, 3.0, 4.0]);
                store_vec(e, b, [5.0, 6.0, 7.0, 8.0]);
                let radius = f32::from_bits(0x7f80_0001);
                args![this, a, b, radius, 12i32, -3i32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkgeometryutility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_CONFIG_CONSTRUCTOR: u32 = 0x00d7_4d40;
    const BUILD_INDICES_FLOAT: u32 = 0x0106_ea1c;
    const CONVEX_HULL_BUILD: u32 = 0x00d7_7200;
    const CONVEX_HULL_BUILD_INDICES: u32 = 0x00d7_6990;
    const CONVEX_HULL_CONSTRUCTOR: u32 = 0x00d7_6ca0;
    const CONVEX_HULL_DESTRUCTOR: u32 = 0x00d7_6940;
    const CONVEX_HULL_FETCH_PLANES: u32 = 0x00d7_6250;
    const CONVEX_HULL_GENERATE_GEOMETRY: u32 = 0x00d7_6410;
    const HALF_AS_DOUBLE: u32 = 0x0101_1588;
    const HALF_FLOAT: u32 = 0x0101_6248;
    const ONE_AS_DOUBLE: u32 = 0x0101_2070;
    const ONE_FLOAT_UTILITY: u32 = 0x0101_2068;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const START_MAXIMUM: u32 = 0x010d_1010;
    const START_MINIMUM: u32 = 0x010d_1014;
    fn hull_doubles(e: &mut Engine, built: i32) -> Log {
        let log = logging(
            e,
            &[
                CONVEX_HULL_CONSTRUCTOR,
                BUILD_CONFIG_CONSTRUCTOR,
                CONVEX_HULL_GENERATE_GEOMETRY,
                CONVEX_HULL_BUILD_INDICES,
                CONVEX_HULL_FETCH_PLANES,
                CONVEX_HULL_DESTRUCTOR,
            ],
        );
        let sink = Rc::clone(&log);
        e.register_double(CONVEX_HULL_BUILD, move |e, a| {
            let mut words = a.to_vec();
            words.push(u32::from(e.mem.u8(a[2])));
            sink.borrow_mut().push((CONVEX_HULL_BUILD, words));
            Ret {
                eax: built as u32,
                ..Ret::default()
            }
        });
        log
    }
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn logging(e: &mut Engine, addresses: &[u32]) -> Log {
        let log: Log = Rc::default();
        for &address in addresses {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }

    #[test]
    fn hk_geometry_utility_create_convex_geometry_ov2() {
        Diff::new(entry!(
            0x00d5_a630,
            vector_ops::hkgeometryutility::hk_geometry_utility_create_convex_geometry_ov2(
                u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for page in [
                0x0101_1000,
                0x0101_2000,
                0x0101_6000,
                0x0106_e000,
                0x010c_4000,
                0x010d_1000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(ONE_FLOAT_UTILITY, 1.0);
            e.mem.set_f64(HALF_AS_DOUBLE, 0.5);
            e.mem.set_f64(ONE_AS_DOUBLE, 1.0);
            e.mem.set_f32(BUILD_INDICES_FLOAT, 0.75);
            e.mem.set_f32(START_MINIMUM, 1e30);
            e.mem.set_f32(START_MAXIMUM, -1e30);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }

            let _log = hull_doubles(e, 0);
            args![0x7000u32, 0x8000u32, 0x9000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpsimulationislandviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const DISPLAY_AABB_CONSTRUCT: u32 = 0x00de_1210;
    const DISPLAY_AABB_SET_EXTENTS: u32 = 0x00de_1170;
    const LARGEST_NEGATIVE: u32 = 0x0104_e148;
    const LARGEST_POSITIVE: u32 = 0x0104_da48;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const VIEWER_PROCESS_TAG: u32 = 0x0126_8fdc;
    const DRAW_DOUBLE: u32 = 0x0900_4038;
    const ENTITY_AABB_DOUBLE: u32 = 0x0900_403c;
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn entity(e: &mut Engine, active: bool, x: f32) -> u32 {
        let entity = e.mem.alloc(0x40);
        e.mem.set_u32(entity + 0x10, u32::from(active));
        e.mem.set_f32(entity + 0x24, x);
        entity
    }
    fn island(e: &mut Engine, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let data = e.mem.alloc(0x10);
        for (index, entity) in entities.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entity);
        }
        e.mem.set_u32(island + 0x48, data);
        e.mem.set_u32(island + 0x4c, entities.len() as u32);
        island
    }
    fn island_array(e: &mut Engine, islands: &[u32]) -> u32 {
        let data = e.mem.alloc(0x10);
        for (index, island) in islands.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *island);
        }
        data
    }
    fn noop(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }
    fn router(e: &mut Engine) -> (u32, u32) {
        let table = 0x0900_4100;
        e.put_vtable(table, &[0, 0, 0, 0, FREE_DOUBLE]);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        e.mem.set_u32(first, table);
        e.mem.set_u32(second, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, first);
        e.mem.set_u32(router + 0x10, second);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        noop(e, FREE_DOUBLE);
        (first, second)
    }
    const FREE_DOUBLE: u32 = 0x0900_4010;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn hkp_simulation_island_viewer_post_simulation_callback() {
        Diff::new(entry!(0x00d6_4c00, vector_ops::hkpsimulationislandviewer::hkp_simulation_island_viewer_post_simulation_callback(Ptr, u32)))
            .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00de_1210, 0x00de_1170])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let stream = e.mem.alloc(0x40);
                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x20);
                e.set_global(PROFILE_SLOT, 3u32);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                e.set_global(LARGEST_NEGATIVE, (-3.0e38f32).to_bits());
                e.set_global(LARGEST_POSITIVE, 3.0e38f32.to_bits());
                e.set_global(VIEWER_PROCESS_TAG, 0x55u32);
                let (_wide_allocator, _narrow_allocator) = router(e);

                e.register_double(ARRAY_RESERVE, |e, a| {
                    let data = e.mem.alloc(a[2] * a[3]);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                noop(e, DISPLAY_AABB_CONSTRUCT);
                let extents: EventLog = Rc::new(RefCell::new(Vec::new()));
                let extents_log = Rc::clone(&extents);
                e.register_double(DISPLAY_AABB_SET_EXTENTS, move |e, a| {
                    let mut entry = vec![a[0]];
                    entry.extend((0..4).map(|lane| e.mem.u32(a[1] + 4 * lane)));
                    entry.extend((0..4).map(|lane| e.mem.u32(a[2] + 4 * lane)));
                    extents_log.borrow_mut().push(entry);
                    Ret::default()
                });

                e.register_double(ENTITY_AABB_DOUBLE, |e, a| {
                    let x = e.mem.f32(a[1]);
                    for lane in 0..4 {
                        e.mem.set_f32(a[2] + 4 * lane, x);
                        e.mem.set_f32(a[2] + 0x10 + 4 * lane, x + 2.0);
                    }
                    Ret::default()
                });
                let bounds_object = e.mem.alloc(0x10);
                e.put_vtable(0x0900_4300, &[0; 16]);
                e.mem.set_u32(0x0900_4300 + 0x3c, ENTITY_AABB_DOUBLE);
                e.mem.set_u32(bounds_object, 0x0900_4300);
                let drawn: EventLog = Rc::new(RefCell::new(Vec::new()));
                let drawn_log = Rc::clone(&drawn);
                e.register_double(DRAW_DOUBLE, move |e, a| {
                    let mut entry = vec![a[0], a[2], a[3], a[4]];
                    let (data, size) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
                    entry.extend((0..size).map(|index| e.mem.u32(data + 4 * index)));
                    drawn_log.borrow_mut().push(entry);
                    Ret::default()
                });
                let process = e.mem.alloc(0x10);
                e.put_vtable(0x0900_4400, &[0; 16]);
                e.mem.set_u32(0x0900_4400 + 0x38, DRAW_DOUBLE);
                e.mem.set_u32(process, 0x0900_4400);
                let block = e.mem.alloc(0x40);
                let this = block + 0x20;
                e.mem.set_u32(this - 0x10, process);
                e.mem.set_u8(this + 4, 1);
                e.mem.set_u8(this + 5, 1);
                let world = e.mem.alloc(0x80);
                e.mem.set_u32(world + 0x58, bounds_object);
                let low = entity(e, true, 1.0);
                let high = entity(e, true, 5.0);
                let first = [low, high];
                let ignored = entity(e, false, 100.0);
                let negative = entity(e, true, -2.0);
                let active = [island(e, &[first[0], ignored, first[1]]), island(e, &[])];
                let inactive = [island(e, &[negative])];
                let active_data = island_array(e, &active);
                e.mem.set_u32(world + 0x28, active_data);
                e.mem.set_u32(world + 0x2c, 2);
                let inactive_data = island_array(e, &inactive);
                e.mem.set_u32(world + 0x34, inactive_data);
                e.mem.set_u32(world + 0x38, 1);
                args![this, world].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkakeyframehierarchyutility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    const ABS_MASK: u32 = 0x0101_7d10;
    const ELEMENT_FILL: u32 = 0x0126_7e30;
    const NEG_HALF_LANES: u32 = 0x010c_71e0;
    const ONE_LANES: u32 = 0x010e_c7f0;
    const SIGN_BITS: u32 = 0x010c_44d0;
    const TOLERANCE: u32 = 0x0101_7d00;
    const X87_SQRT: u32 = 0x00ec_6040;
    fn put(e: &mut Engine, at: u32, v: Vec4) {
        store_vec(e, at, v);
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
    #[test]
    fn hka_key_frame_hierarchy_utility_initialize() {
        Diff::new(entry!(
            0x00d6_b4b0,
            vector_ops::hkakeyframehierarchyutility::hka_key_frame_hierarchy_utility_initialize(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register(X87_SQRT, |_, a| {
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

            let list = e.mem.alloc(8);
            let objects = e.mem.alloc(8);
            e.mem.set_u32(list, 2);
            e.mem.set_u32(list + 4, objects);
            for k in 0..2u32 {
                let object = e.mem.alloc(0x200);
                e.mem.set_u32(objects + 4 * k, object);
                for (n, offset) in [0x140u32, 0x160, 0x1b0, 0x1c0].into_iter().enumerate() {
                    let base = (100 * k + 10 * n as u32) as f32;
                    put(
                        e,
                        object + offset,
                        [base, base + 1.0, base + 2.0, base + 3.0],
                    );
                }
            }
            let out = e.mem.alloc(0x80);
            args![list, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const LINEAR_BUILD_JACOBIAN: u32 = 0x00dc_f280;
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    fn block(e: &mut Engine, vectors: u32, contents: &[Vec4]) -> u32 {
        let address = e.mem.alloc(vectors * 16);
        put(e, address, contents);
        address
    }
    fn record(e: &mut Engine, callee: u32) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(callee, move |e, a| {
            let at = a[0];
            let frame = [
                load_vec(e, at),
                load_vec(e, at + 0x10),
                load_vec(e, at + 0x20),
            ];
            log.borrow_mut().push((a.to_vec(), frame));
            Ret::default()
        });
        seen
    }
    type Seen = Rc<RefCell<Vec<(Vec<u32>, [Vec4; 3])>>>;
    fn put(e: &mut Engine, address: u32, vectors: &[Vec4]) {
        for (index, vector) in vectors.iter().enumerate() {
            store_vec(e, address + 16 * index as u32, *vector);
        }
    }
    const VECTOR_PAIR_OP: u32 = 0x004b_4ab0;
    const COLUMNS: [Vec4; 3] = [
        [1.0, 2.0, 3.0, 4.0],
        [0.5, -1.0, 2.0, 8.0],
        [3.0, 0.25, -2.0, 1.0],
    ];
    fn source_vectors() -> [Vec4; 9] {
        std::array::from_fn(|i| [i as f32 + 1.0, 0.5 * i as f32, 2.0 - i as f32, 1.0])
    }
    fn two_transforms(e: &mut Engine) -> (u32, [Vec4; 4], [Vec4; 4]) {
        let first_columns: [Vec4; 4] = [
            COLUMNS[0],
            COLUMNS[1],
            COLUMNS[2],
            [100.0, 200.0, 300.0, 400.0],
        ];
        let second_columns: [Vec4; 4] = [
            [2.0, 0.0, 0.0, 1.0],
            [0.0, 3.0, 0.0, 2.0],
            [0.0, 0.0, 4.0, 3.0],
            [1.0, 1.0, 1.0, 1.0],
        ];
        let object = e.mem.alloc(0x40);
        let first = block(e, 4, &first_columns);
        let second = block(e, 4, &second_columns);
        e.mem.set_u32(object + 0x38, first);
        e.mem.set_u32(object + 0x3c, second);
        (object, first_columns, second_columns)
    }
    const ANGULAR_BUILD_JACOBIAN: u32 = 0x00dc_ee80;
    const AXIS_OFFSETS: u32 = 0x010d_33c0;
    const SIGN_MASK: u32 = 0x010c_44d0;
    fn put_axis_table(e: &mut Engine) {
        for (index, byte) in [
            0u8, 0x10, 0x20, 0, 0x10, 0x20, 0, 0x10, 0x20, 0, 0, 0, 0, 0, 0, 0,
        ]
        .iter()
        .enumerate()
        {
            e.mem.set_u8(AXIS_OFFSETS + index as u32, *byte);
        }
        e.set_global(SIGN_MASK, 0x8000_0000u32);
        e.set_global(SIGN_MASK + 4, 0x8000_0000u32);
        e.set_global(SIGN_MASK + 8, 0x8000_0000u32);
        e.set_global(SIGN_MASK + 12, 0x8000_0000u32);
    }
    #[test]
    fn axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks() {
        Diff::new(entry!(0x00d6_c030, vector_ops::support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks::axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks(u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let _seen = record(e, LINEAR_BUILD_JACOBIAN);
                let first = block(e, 4, &[[0.0; 4], [0.0; 4], [0.0; 4], [1.0, 2.0, 3.0, 4.0]]);
                let second = block(e, 4, &[[9.0; 4], [8.0; 4], [7.0; 4], [5.0, 6.0, 7.0, 8.0]]);
                let holder = e.mem.alloc(8);
                e.mem.set_u8(holder + 2, 1);
                args![first, second, holder, 0xaaaau32, 0xbbbbu32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn cross_product_builder_combines_the_two_crosses_with_the_scale() {
        Diff::new(entry!(0x00d6_c080, vector_ops::support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks::cross_product_builder_combines_the_two_crosses_with_the_scale(u32, u32, u32, u32, u32, f32, f32)))
            .goes_by_address(&[0x004b_4ab0])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let ecx = block(e, 1, &[[1.0, 2.0, 3.0, 4.0]]);
                let edx = block(e, 1, &[[0.5, 0.25, 2.0, 1.0]]);
                let edi = block(e, 1, &[]);
                let first = block(e, 6, &[]);
                let second = block(e, 6, &[]);
                put(e, first + 0x40, &[[1.0, 1.0, 1.0, 1.0]]);
                put(e, second + 0x40, &[[2.0, 0.0, 1.0, 3.0]]);
                let results: [Vec4; 2] = [[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]];
                let count = Rc::new(RefCell::new(0usize));
                let seen = Rc::new(RefCell::new(Vec::new()));
                let (counter, log) = (Rc::clone(&count), Rc::clone(&seen));
                e.register_double(VECTOR_PAIR_OP, move |e, a| {
                    let mut n = counter.borrow_mut();
                    store_vec(e, a[0], results[*n]);
                    log.borrow_mut().push(a.to_vec());
                    *n += 1;
                    Ret::default()
                });
                args![ecx, edx, edi, first, second, 2.0f32, 3.0f32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn transform_product_scales_the_columns_and_adds_the_translation() {
        Diff::new(entry!(0x00d6_c1d0, vector_ops::support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks::transform_product_scales_the_columns_and_adds_the_translation(u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let left = block(
                    e,
                    4,
                    &[COLUMNS[0], COLUMNS[1], COLUMNS[2], [10.0, 20.0, 30.0, 40.0]],
                );
                let vectors: [Vec4; 4] = [
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [1.0, 2.0, 3.0, 0.0],
                    [0.5, 0.25, 2.0, 1.0],
                ];
                let right = block(e, 4, &vectors);
                let result = block(e, 4, &[]);
                args![left, right, result].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn two_transforms_of_four_vectors_each_with_translations_added() {
        Diff::new(entry!(0x00d6_c240, vector_ops::support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks::two_transforms_of_four_vectors_each_with_translations_added(u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let (object, _first, _second) = two_transforms(e);
                let vectors = source_vectors();
                let source = block(e, 9, &vectors);
                let out_first = block(e, 4, &[]);
                let out_second = block(e, 4, &[]);
                args![out_first, source, object, out_second].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn point_transform_scales_adds_the_translation_and_stores_at_plus_0x30() {
        Diff::new(entry!(0x00d6_c320, vector_ops::support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks::point_transform_scales_adds_the_translation_and_stores_at_plus_0x30(u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let (object, _first, _second) = two_transforms(e);
                let vectors = source_vectors();
                let source = block(e, 3, &vectors[..3]);
                let out_first = block(e, 4, &[]);
                let out_second = block(e, 4, &[]);
                args![object, source, out_first, out_second].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn two_column_passes_read_the_second_pointer_after_the_first_pass() {
        Diff::new(entry!(0x00d6_c3c0, vector_ops::support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks::two_column_passes_read_the_second_pointer_after_the_first_pass(u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let (object, _first, _second) = two_transforms(e);
                let vectors = source_vectors();
                let source = block(e, 8, &vectors[..8]);
                let out_first = block(e, 4, &[]);
                let out_second = block(e, 4, &[]);
                args![object, out_first, source, out_second].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn angular_info_calls_twice_with_the_next_axes_and_the_flipped_one() {
        Diff::new(entry!(0x00d6_c470, vector_ops::support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks::angular_info_calls_twice_with_the_next_axes_and_the_flipped_one(u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                put_axis_table(e);
                let _seen = record(e, ANGULAR_BUILD_JACOBIAN);
                let holder = e.mem.alloc(8);
                e.mem.set_u8(holder + 2, 1);
                let own = block(e, 3, &[[0.0; 4], [1.0, 2.0, 3.0, 4.0], [0.0; 4]]);
                let other = block(
                    e,
                    3,
                    &[
                        [10.0, 11.0, 12.0, 13.0],
                        [20.0, 21.0, 22.0, 23.0],
                        [30.0, 31.0, 32.0, 33.0],
                    ],
                );
                args![holder, own, other, 0x77u32, 0x88u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn angular_loop_runs_once_per_axis_and_not_at_all_for_a_zero_count() {
        Diff::new(entry!(0x00d6_c500, vector_ops::support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks::angular_loop_runs_once_per_axis_and_not_at_all_for_a_zero_count(u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                put_axis_table(e);
                let _seen = record(e, ANGULAR_BUILD_JACOBIAN);
                let holder = e.mem.alloc(8);
                let base_first = block(
                    e,
                    3,
                    &[
                        [1.0, 1.0, 1.0, 1.0],
                        [2.0, 2.0, 2.0, 2.0],
                        [3.0, 3.0, 3.0, 3.0],
                    ],
                );
                let base_second = block(
                    e,
                    3,
                    &[
                        [4.0, 4.0, 4.0, 4.0],
                        [5.0, 5.0, 5.0, 5.0],
                        [6.0, 6.0, 6.0, 6.0],
                    ],
                );

                e.mem.set_u8(holder + 2, 1);
                e.mem.set_u8(holder + 3, 0);
                args![holder, 0x51u32, base_first, base_second, 0x53u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpsolver {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    fn put(e: &mut Engine, at: u32, v: Vec4) {
        store_vec(e, at, v);
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    #[test]
    fn solver_elements_are_cleared_by_type() {
        Diff::new(entry!(
            0x00d8_9ed0,
            vector_ops::hkpsolver::solver_elements_are_cleared_by_type(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let info = e.mem.alloc(0x40);
            put(e, info + 0x10, [1.0, 2.0, 3.0, 4.0]);
            let block = e.mem.alloc(0x400);

            for (index, kind) in [0u8, 0, 1, 2, 3, 0].into_iter().enumerate() {
                let element = block + 0x80 * index as u32;
                e.mem.set_u8(element, kind);
                e.mem.set_f32(element + 8, 2.0);
                put(e, element + 0x10, [1.0; 4]);
                put(e, element + 0x40, [9.0; 4]);
                put(e, element + 0x50, [9.0; 4]);
            }
            args![info, block, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_97_the_record_copy_moves_two_vectors_a_word_and_two_halves {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};

    #[test]
    fn the_record_copy_moves_two_vectors_a_word_and_two_halves() {
        Diff::new(entry!(0x00d9_a4e0, vector_ops::support_97_the_record_copy_moves_two_vectors_a_word_and_two_halves::the_record_copy_moves_two_vectors_a_word_and_two_halves(Ptr, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let source = e.mem.alloc(0x30);
                for word in 0..10u32 {
                    e.mem.set_u32(source + 4 * word, 0x4000_0000 + word);
                }
                let this = e.mem.alloc(0x40);
                for word in 0..16u32 {
                    e.mem.set_u32(this + 4 * word, 0xeeee_eeee);
                }
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpsolvergettoivelocities {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    const COMMAND_SIZES: u32 = 0x011b_9414;
    const NEGATIVE: Vec4 = [0.0, -1.0, 0.0, 0.0];
    const POSITIVE: Vec4 = [0.0, 1.0, 0.0, 0.0];
    const SIZES: [u8; 28] = [
        16, 16, 16, 16, 255, 48, 48, 64, 64, 64, 80, 64, 32, 48, 48, 64, 48, 48, 48, 48, 112, 112,
        112, 144, 80, 32, 32, 96,
    ];
    const ZERO: Vec4 = [0.0; 4];
    fn bodies(e: &mut Engine) -> u32 {
        let base = e.mem.alloc(0x100);
        store_vec(e, base + 0x10, [0.0, 3.0, 0.0, 0.0]);
        store_vec(e, base + 0x20, [0.0, 5.0, 0.0, 0.0]);
        store_vec(e, base + 0x80 + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, base + 0x80 + 0x20, [0.0, 0.0, 7.0, 0.0]);
        base
    }
    fn put_command(e: &mut Engine, at: u32, kind: u8, linear: Vec4, first: Vec4, second: Vec4) {
        store_vec(e, at, linear);
        store_vec(e, at + 0x10, first);
        store_vec(e, at + 0x20, second);
        e.mem.set_u8(at, kind);
    }
    fn schema(e: &mut Engine, size: u32) -> u32 {
        let schema = e.mem.alloc(0x10 + size);
        e.mem.set_u16(schema + 4, 0);
        e.mem.set_u16(schema + 6, 1);
        schema
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hk_solve_get_toi_violating_constraint_velocity() {
        Diff::new(entry!(0x00d9_f6f0, vector_ops::hkpsolvergettoivelocities::hk_solve_get_toi_violating_constraint_velocity(u32, u32, u32, i32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x011b_9000, 0x1000);

                for (index, size) in SIZES.into_iter().enumerate() {
                    e.mem.set_u8(COMMAND_SIZES + index as u32, size);
                }

                let base = bodies(e);
                let schema = schema(e, 0x180);
                let commands = schema + 0x10;

                put_command(e, commands, 5, POSITIVE, POSITIVE, [0.0, 0.0, 1.0, 0.0]);

                put_command(e, commands + 0x30, 0x10, NEGATIVE, ZERO, ZERO);
                put_command(e, commands + 0x60, 0x11, POSITIVE, ZERO, ZERO);

                put_command(e, commands + 0x90, 7, POSITIVE, ZERO, ZERO);

                e.mem.set_u8(commands + 0xd0, 3);
                e.mem.set_u8(commands + 0xe0, 3);
                e.mem.set_u8(commands + 0xf0, 2);
                e.mem.set_u32(commands + 0xf4, 0x10);

                put_command(e, commands + 0x100, 0x14, POSITIVE, ZERO, ZERO);
                put_command(e, commands + 0x130, 0, NEGATIVE, ZERO, ZERO);
                e.mem.set_u8(commands + 0x170, 0);
                let out = e.mem.alloc(0x40);
                args![0u32, schema, base, 8i32, out].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_97_the_triple_product_of_three_vectors {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    fn put(e: &mut Engine, address: u32, vector: Vec4) {
        store_vec(e, address, vector);
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    const SIX: u32 = 0x0103_4208;
    fn vector_array(e: &mut Engine, vectors: &[Vec4]) -> u32 {
        let array = e.mem.alloc(0x10);
        let data = e.mem.alloc(16 * vectors.len() as u32 + 16);
        for (i, v) in vectors.iter().enumerate() {
            put(e, data + 16 * i as u32, *v);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, vectors.len() as u32);
        e.mem.set_u32(array + 8, vectors.len() as u32);
        array
    }
    const BOX_MARGIN: u32 = 0x0101_3ea4;
    const HIGH_WEIGHT: u32 = 0x010c_d644;
    const MAX_START: u32 = 0x0104_da48;
    const MIN_START: u32 = 0x0104_e148;
    const ONE: u32 = 0x0101_2070;
    #[test]
    fn the_triple_product_of_three_vectors() {
        Diff::new(entry!(0x00da_0bd0, vector_ops::support_97_the_triple_product_of_three_vectors::the_triple_product_of_three_vectors(u32, u32, u32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x1000);
                let (p, q, t) = (0x0100_0100, 0x0100_0200, 0x0100_0300);
                put(e, p, [1.0, 2.0, 3.0, 0.0]);
                put(e, q, [4.0, 5.0, 6.0, 0.0]);
                put(e, t, [1.0, 0.0, 0.0, 0.0]);
                args![p, q, t].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_signed_volume_of_a_tetrahedron_is_a_sixth_and_an_empty_mesh_is_zero() {
        Diff::new(entry!(0x00da_0c30, vector_ops::support_97_the_triple_product_of_three_vectors::the_signed_volume_of_a_tetrahedron_is_a_sixth_and_an_empty_mesh_is_zero(u32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(SIX, 6.0f64);
                let mesh = e.mem.alloc(0x20);
                let vertices = vector_array(
                    e,
                    &[
                        [1.0, 0.0, 0.0, 0.0],
                        [0.0, 1.0, 0.0, 0.0],
                        [0.0, 0.0, 1.0, 0.0],
                    ],
                );
                e.mem.set_u32(mesh, e.mem.u32(vertices));
                let triangles = e.mem.alloc(0x40);
                for (i, corner) in [0u32, 1, 2, 0].iter().enumerate() {
                    e.mem.set_u32(triangles + 4 * i as u32, *corner);
                }
                e.mem.set_u32(mesh + 0xc, triangles);
                e.mem.set_u32(mesh + 0x10, 1);
                args![mesh].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_points_are_moved_by_the_transform_in_place() {
        Diff::new(entry!(0x00da_0ce0, vector_ops::support_97_the_triple_product_of_three_vectors::the_points_are_moved_by_the_transform_in_place(u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x1000);
                let transform = 0x0100_0100;
                put(e, transform, [0.0, 1.0, 0.0, 0.0]);
                put(e, transform + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                put(e, transform + 0x20, [0.0, 0.0, 2.0, 0.0]);
                put(e, transform + 0x30, [10.0, 20.0, 30.0, 0.0]);
                let array = vector_array(e, &[[1.0, 2.0, 3.0, 0.0], [0.0, 0.0, 0.0, 0.0]]);
                args![transform, array].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn points_snap_to_a_grid_inside_their_bounding_box() {
        Diff::new(entry!(0x00da_0d50, vector_ops::support_97_the_triple_product_of_three_vectors::points_snap_to_a_grid_inside_their_bounding_box(u32, i32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(MAX_START, 0x7f7f_ffeeu32);
                e.set_global(MIN_START, 0xff7f_ffeeu32);
                e.set_global(BOX_MARGIN, 0.01f32);
                e.set_global(ONE, 1.0f64);
                e.set_global(HIGH_WEIGHT, 65536.0f32);
                let points = [
                    [0.0, 0.0, 0.0, 0.0],
                    [10.0, 20.0, 30.0, 0.0],
                    [5.0, 5.0, 5.0, 0.0],
                ];
                let array = vector_array(e, &points);
                args![array, 11u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_98_the_signed_square_keeps_the_sign_of_the_weighted_sum {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    fn vector(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, v);
        address
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    #[test]
    fn the_signed_square_keeps_the_sign_of_the_weighted_sum() {
        Diff::new(entry!(0x00da_82e0, vector_ops::support_98_the_signed_square_keeps_the_sign_of_the_weighted_sum::the_signed_square_keeps_the_sign_of_the_weighted_sum(u32, u32, u32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let q = vector(e, [1.0, 2.0, 3.0, 9.0]);
                let w = vector(e, [2.0, 1.0, 0.5, 7.0]);
                let p = vector(e, [5.0, 7.0, 9.0, 4.0]);
                args![p, q, w].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_plane_function_copies_the_normal_and_sums_the_product() {
        Diff::new(entry!(0x00da_8350, vector_ops::support_98_the_signed_square_keeps_the_sign_of_the_weighted_sum::the_plane_function_copies_the_normal_and_sums_the_product(u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let p = vector(e, [5.0, 7.0, 9.0, 1.0]);
                let q = vector(e, [1.0, 2.0, 3.0, 4.0]);
                let normal = vector(e, [2.0, 3.0, 4.0, 6.0]);
                let copy = vector(e, [0.0; 4]);
                let out = vector(e, [0.0; 4]);
                args![out, p, q, normal, copy].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_98_the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    const ONES: u32 = 0x010e_c7f0;
    const SIGN_MASK: u32 = 0x010c_44d0;
    fn object_with_factor(e: &mut Engine, factor: f32) -> u32 {
        let at = e.mem.alloc(0xb0);
        e.mem.set_f32(at + 0xa0, factor);
        at
    }
    fn vector(e: &mut Engine, lanes: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec4(e, at, lanes);
        at
    }
    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }
    fn mover(e: &mut Engine, time: f32, scale: f32, low: [f32; 3], high: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x70);
        store_vec4(e, at + 0x40, [low[0], low[1], low[2], time]);
        store_vec4(e, at + 0x50, [high[0], high[1], high[2], scale]);
        at
    }
    #[test]
    fn the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored() {
        Diff::new(entry!(0x00db_47a0, vector_ops::support_98_the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored::the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored(u32, u32, u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(ONES, 0x10);
                e.map(SIGN_MASK, 0x10);
                for lane in 0..4 {
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }

                let a = vector(e, [3.0, 0.0, 0.0, 0.0]);
                let b = e.mem.alloc(0x20);
                store_vec4(e, b, [0.0, 1.0, 0.0, 0.0]);
                store_vec4(e, b + 0x10, [0.0, 0.0, 1.0, 0.0]);
                let first = object_with_factor(e, 2.0);
                let second = object_with_factor(e, 0.5);
                let c = vector(e, [0.5, 2.0, 3.0, 9.0]);
                let out_dot = e.mem.alloc(4);
                let out_sum = e.mem.alloc(4);
                args![a, b, first, second, c, out_dot, out_sum].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_triple_product_of_the_two_offsets_is_weighted_and_summed() {
        Diff::new(entry!(0x00db_48a0, vector_ops::support_98_the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored::the_triple_product_of_the_two_offsets_is_weighted_and_summed(u32, u32, u32, u32, u32, u32, f32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(ONES, 0x10);
                e.map(SIGN_MASK, 0x10);
                for lane in 0..4 {
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }

                let a = mover(e, 0.0, 2.0, [9.0; 3], [0.0, 1.0, 1.0]);
                let b = mover(e, 0.25, 4.0, [7.0; 3], [1.0, 1.0, 0.0]);
                let p = vector(e, [1.0, 2.0, 3.0, 0.0]);
                let d = e.mem.alloc(0x20);
                store_vec4(e, d, [1.0, 0.0, 0.0, 0.0]);
                store_vec4(e, d + 0x10, [0.0, 0.0, 1.0, 0.0]);
                let w = vector(e, [1.0, 1.0, 5.0, 0.0]);
                let n = vector(e, [2.0, 0.0, 0.0, 0.0]);
                args![b, d, p, a, w, n, 0.5f32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmotorbuildjacobian {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    const EPSILON: u32 = 0x010c_9300;
    fn body_of(e: &mut Engine, weight: [f32; 4], position: [f32; 4], rows: [f32; 3]) -> u32 {
        let body = e.mem.alloc(0x80);
        set_floats(e, body + 0x30, &weight);
        set_floats(e, body + 0x40, &position);
        for (index, scale) in rows.into_iter().enumerate() {
            e.mem
                .set_f32(body + 0x50 + 0x10 * index as u32 + 4 * index as u32, scale);
        }
        body
    }
    fn set_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, *value);
        }
    }
    #[test]
    fn hk1d_linear_velocity_motor_begin_jacobian() {
        Diff::new(entry!(
            0x00dd_0260,
            vector_ops::hkpmotorbuildjacobian::hk1d_linear_velocity_motor_begin_jacobian(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x010c_9000, 0x1000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));

            let body_a = body_of(e, [1.0, 2.0, 3.0, 10.0], [0.0; 4], [1.0, 2.0, 3.0]);
            let body_b = body_of(
                e,
                [4.0, 5.0, 6.0, 20.0],
                [1.0, -1.0, 0.0, 0.0],
                [4.0, 5.0, 6.0],
            );
            let info = e.mem.alloc(0x40);
            e.mem.set_u32(info + 0x30, body_a);
            e.mem.set_u32(info + 0x34, body_b);
            let direction = e.mem.alloc(0x10);
            set_floats(e, direction, &[0.0, 0.0, 1.0, 0.0]);
            let point = e.mem.alloc(0x10);
            set_floats(e, point, &[1.0, 0.0, 0.0, 0.0]);
            let jacobian = e.mem.alloc(0x30);
            let result = e.mem.alloc(8);
            args![direction, point, info, jacobian, result].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_two_blocks_carry_the_coupling_into_the_second {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    const FLOOR_FLOAT: u32 = 0x0104_da4c;
    const TINY_DOUBLE: u32 = 0x010c_9300;
    fn ones_index(e: &mut Engine, entries: u32) -> u32 {
        let target = e.mem.alloc(0x40);
        store_vec4(e, target + 0x30, [1.0; 4]);
        let arr = e.mem.alloc(4 * entries);
        for i in 0..entries {
            e.mem.set_u32(arr + 4 * i, target);
        }
        arr
    }
    fn two_blocks(e: &mut Engine) -> u32 {
        let blocks = e.mem.alloc(0x80);
        let vectors = [
            [1.0, 1.0, 1.0, 1.0],
            [1.0, 2.0, 3.0, 4.0],
            [1.0, 1.0, 1.0, 1.0],
            [1.0, 1.0, 1.0, 4.0],
            [2.0, 2.0, 2.0, 2.0],
            [1.0, 1.0, 1.0, 1.0],
            [0.0; 4],
        ];
        for (i, v) in vectors.into_iter().enumerate() {
            store_vec4(e, blocks + 0x10 * i as u32, v);
        }
        blocks
    }
    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }
    fn record_area(e: &mut Engine) -> (u32, u32, u32) {
        let record = e.mem.alloc(0x100);
        e.mem.set_f32(record, 1.0);
        store_vec4(e, record + 0x20, [1.0, 2.0, 3.0, 4.0]);
        store_vec4(e, record + 0x30, [1.0; 4]);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, record);
        let source = ones_index(e, 2);
        (record, cursor, source)
    }
    #[test]
    fn two_blocks_carry_the_coupling_into_the_second() {
        Diff::new(entry!(0x00dd_0ff0, vector_ops::support_98_two_blocks_carry_the_coupling_into_the_second::two_blocks_carry_the_coupling_into_the_second(u32, u32, i32, f32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(FLOOR_FLOAT, 8);
                e.map(TINY_DOUBLE, 16);
                e.mem.set_f32(FLOOR_FLOAT, f32::EPSILON);
                e.mem.set_f64(TINY_DOUBLE, f64::from(f32::EPSILON));

                let blocks = two_blocks(e);
                let arr = ones_index(e, 3);
                let out = e.mem.alloc(0x30);
                args![out, blocks, 2i32, 0.5f32, arr, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn a_record_is_built_with_its_header_copied_words_and_first_block() {
        Diff::new(entry!(0x00dd_1180, vector_ops::support_98_two_blocks_carry_the_coupling_into_the_second::a_record_is_built_with_its_header_copied_words_and_first_block(u32, f32, f32, f32, u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(FLOOR_FLOAT, 8);
                e.map(TINY_DOUBLE, 16);
                e.mem.set_f32(FLOOR_FLOAT, f32::EPSILON);
                e.mem.set_f64(TINY_DOUBLE, f64::from(f32::EPSILON));

                let (_record, cursor, source) = record_area(e);
                args![1u32, 1.5f32, 2.5f32, 0.5f32, source, 0u32, 0u32, 0u32, cursor].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpmoppraybundlevirtualmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    const ALL_BITS: u32 = 0x010c_e1c0;
    const FLOAT_16: u32 = 0x0101_e57c;
    const FLOAT_2: u32 = 0x0101_62c0;
    const FLOAT_255: u32 = 0x0102_3cd8;
    const FLOAT_4: u32 = 0x0101_e570;
    const FLOAT_510: u32 = 0x010d_7ba0;
    const FLOAT_8: u32 = 0x0102_918c;
    const INIT_FLAG: u32 = 0x0126_9cbe;
    const ONES: u32 = 0x010c_7170;
    const ONE_FLOAT: u32 = 0x0101_2068;
    const RAY_LANE_MASKS: u32 = 0x010c_92e0;
    const SCALE_DOUBLE: u32 = 0x010d_5198;
    const SIGN_BITS: u32 = 0x010c_44d0;
    fn splat(word: u32) -> Lanes {
        [word; 4]
    }
    fn st(e: &mut Engine, address: u32, v: Lanes) {
        for (lane, word) in v.iter().enumerate() {
            e.mem.set_u32(address.wrapping_add(4 * lane as u32), *word);
        }
    }
    type Lanes = [u32; 4];
    fn put(e: &mut Engine, address: u32, v: [f32; 4]) {
        for (i, x) in v.iter().enumerate() {
            e.mem.set_f32(address + 4 * i as u32, *x);
        }
    }
    #[test]
    fn reciprocal_pair_gives_the_fractions() {
        Diff::new(entry!(
            0x00dd_2fd0,
            vector_ops::hkpmoppraybundlevirtualmachine::reciprocal_pair_gives_the_fractions(
                u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (address, value) in [
                (ONE_FLOAT, 1.0),
                (FLOAT_255, 255.0),
                (FLOAT_510, 510.0),
                (FLOAT_2, 2.0),
                (FLOAT_4, 4.0),
                (FLOAT_8, 8.0),
                (FLOAT_16, 16.0),
            ] {
                e.mem.set_f32(address, value);
            }
            e.mem.set_f64(SCALE_DOUBLE, 1.0 / 65536.0);
            st(e, ALL_BITS, splat(u32::MAX));
            st(e, ONES, splat(1.0f32.to_bits()));
            st(e, SIGN_BITS, splat(0x8000_0000));
            for (lane, bit) in [1u32, 2, 4, 8].into_iter().enumerate() {
                e.mem.set_u32(RAY_LANE_MASKS + 4 * lane as u32, bit);
            }
            e.mem.set_u8(INIT_FLAG, 1);

            let (a, b, out, result) = (0x0100_1000, 0x0100_1010, 0x0100_1020, 0x0100_1030);
            put(e, a, [1.0, 2.0, 3.0, 4.0]);
            put(e, b, [3.0, 6.0, 9.0, 12.0]);
            args![a, out, b, result].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_each_output_takes_the_new_value_only_in_the_masked_lanes {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    fn mask(e: &mut Engine, lanes: [bool; 4]) -> u32 {
        let at = e.mem.alloc(16);
        for (i, on) in lanes.into_iter().enumerate() {
            e.mem
                .set_u32(at + 4 * i as u32, if on { 0xffff_ffff } else { 0 });
        }
        at
    }
    fn vectors(e: &mut Engine, list: &[Vec4]) -> u32 {
        let at = e.mem.alloc(16 * list.len() as u32);
        for (i, v) in list.iter().enumerate() {
            store_vec4(e, at + 16 * i as u32, *v);
        }
        at
    }
    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }
    #[test]
    fn each_output_takes_the_new_value_only_in_the_masked_lanes() {
        Diff::new(entry!(0x00dd_3020, vector_ops::support_98_each_output_takes_the_new_value_only_in_the_masked_lanes::each_output_takes_the_new_value_only_in_the_masked_lanes(u32, u32, u32, u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let p = vectors(e, &[[2.0; 4], [1.0; 4], [1.0, 0.0, 1.0, 0.0]]);
                let q = vectors(e, &[[1.0; 4], [2.0; 4], [0.0, 1.0, 0.0, 1.0]]);
                let r = vectors(e, &[[1.0, 2.0, 3.0, 4.0]]);
                let s = vectors(e, &[[10.0, 20.0, 30.0, 40.0]]);
                let out_a = vectors(e, &[[-1.0; 4]; 3]);
                let out_b = vectors(e, &[[-2.0; 4]; 3]);
                let mask_a = mask(e, [true, false, true, false]);
                let mask_b = mask(e, [false, true, false, true]);
                args![out_b, mask_b, mask_a, p, q, out_a, r, s].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_98_a_lane_is_all_ones_only_when_the_product_is_negative {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }
    #[test]
    fn a_lane_is_all_ones_only_when_the_product_is_negative() {
        Diff::new(entry!(0x00dd_31b0, vector_ops::support_98_a_lane_is_all_ones_only_when_the_product_is_negative::a_lane_is_all_ones_only_when_the_product_is_negative(u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let a = e.mem.alloc(16);
                let b = e.mem.alloc(16);
                let out = e.mem.alloc(16);
                store_vec4(e, a, [1.0, -1.0, -0.0, f32::NAN]);
                store_vec4(e, b, [2.0, 2.0, 1.0, 1.0]);
                args![a, out, b].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdisplayserializeostream {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    const QUATERNION_SET: u32 = 0x00cb_26e0;
    const WRITE_ARRAY_FLOAT32: u32 = 0x00d6_0b00;
    #[test]
    fn hk_display_serialize_o_stream_write_transform() {
        Diff::new(entry!(0x00dd_a740, vector_ops::hkdisplayserializeostream::hk_display_serialize_o_stream_write_transform(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(QUATERNION_SET, |e, a| {
                    for row in 0..3 {
                        let value = e.mem.u32(a[1] + 0x10 * row);
                        e.mem.set_u32(a[0] + 4 * row, value);
                    }
                    e.mem.set_u32(a[0] + 12, 0x3f80_0000);
                    Ret::default()
                });

                let written = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
                let log = std::rc::Rc::clone(&written);
                e.register_double(WRITE_ARRAY_FLOAT32, move |e, a| {
                    let words: Vec<u32> = (0..a[2]).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                    log.borrow_mut().push(words);
                    Ret {
                        eax: 0x55,
                        ..Ret::default()
                    }
                });
                let transform = (e.mem.alloc(0x50) + 15) & !15;
                for row in 0..4u32 {
                    for lane in 0..4u32 {
                        e.mem
                            .set_u32(transform + 0x10 * row + 4 * lane, 0x100 * (row + 1) + lane);
                    }
                }
                args![0x1000u32, transform].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_99_a_difference_exactly_at_the_limit_counts_as_different {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    const SAME_DISTANCE: u32 = 0x0101_7d00;
    fn record(e: &mut Engine, value: f32) -> u32 {
        let at = e.mem.alloc(0x10);
        e.mem.set_f32(at + 8, value);
        at
    }
    #[test]
    fn a_difference_exactly_at_the_limit_counts_as_different() {
        Diff::new(entry!(0x00dd_ce80, vector_ops::support_99_a_difference_exactly_at_the_limit_counts_as_different::a_difference_exactly_at_the_limit_counts_as_different(u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(SAME_DISTANCE, 4);
                e.mem.set_f32(SAME_DISTANCE, 0.5);
                let out = e.mem.alloc(8);
                let a = record(e, 1.0);
                let b = record(e, 1.5);
                args![out, a, b].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_99_the_angle_routine_gets_the_points_and_two_adjacent_float_slots {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ANGLE: u32 = 0x00dd_d7e0;
    const OFFSET: u32 = 0x0101_ff40;
    const STEP: u32 = 0x010c_d5a8;
    const STEP_VALUE: f64 = 0.209_439_510_239_319_53;
    #[test]
    fn the_angle_routine_gets_the_points_and_two_adjacent_float_slots() {
        Diff::new(entry!(0x00dd_dc40, vector_ops::support_99_the_angle_routine_gets_the_points_and_two_adjacent_float_slots::the_angle_routine_gets_the_points_and_two_adjacent_float_slots(u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(STEP, 8);
                e.map(OFFSET, 8);
                e.mem.set_f64(STEP, STEP_VALUE);
                e.mem.set_f64(OFFSET, std::f64::consts::PI);

                let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
                let seen = Rc::clone(&log);
                e.register_double(ANGLE, move |_, a| {
                    seen.borrow_mut().push(a.to_vec());
                    Ret::default()
                });

                let _frame = e.next_stack_local(8);
                args![0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdisplayconvex {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    type Vec4 = [f32; 4];
    const ARRAY_GROW_BY_ONE: u32 = 0x00c9_0940;
    fn install_grow(e: &mut Engine) {
        e.register_double(ARRAY_GROW_BY_ONE, |e, a| {
            let old = e.mem.u32(a[1]);
            let size = e.mem.u32(a[1] + 4);
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
            let fresh = e.mem.alloc(capacity * a[2]);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * a[2]);
                e.mem.write(fresh, &bytes);
            }
            e.mem.set_u32(a[1], fresh);
            e.mem.set_u32(a[1] + 8, capacity);
            Ret::default()
        });
    }
    fn shape(e: &mut Engine) -> (u32, Vec<Vec4>) {
        let this = e.mem.alloc(0xa0);
        let block = e.mem.alloc(0x18);
        let vertices: Vec<Vec4> = (0..4u8)
            .map(|i| {
                let i = f32::from(i);
                [i, 10.0 + i, 20.0 + i, 30.0 + i]
            })
            .collect();
        let data = e.mem.alloc(0x40);
        for (i, v) in vertices.iter().enumerate() {
            store_vec(e, data + 0x10 * i as u32, *v);
        }
        e.mem.set_u32(block, data);
        e.mem.set_u32(block + 4, 4);
        e.mem.set_u32(block + 8, 4);
        let records = e.mem.alloc(0x20);
        for (i, record) in [[0u32, 1, 2, 0xffff_ffff], [1, 2, 3, 0xffff_ffff]]
            .iter()
            .enumerate()
        {
            for (lane, word) in record.iter().enumerate() {
                e.mem
                    .set_u32(records + 0x10 * i as u32 + 4 * lane as u32, *word);
            }
        }
        e.mem.set_u32(block + 0xc, records);
        e.mem.set_u32(block + 0x10, 2);
        e.mem.set_u32(block + 0x14, 2);
        e.mem.set_u32(this + 8, block);
        (this, vertices)
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hk_display_convex_get_wireframe_geometry() {
        Diff::new(entry!(
            0x00de_1d70,
            vector_ops::hkdisplayconvex::hk_display_convex_get_wireframe_geometry(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install_grow(e);
            let (this, _v) = shape(e);
            let out = e.mem.alloc(0x10);
            e.mem.set_u32(out + 8, 0x8000_0000);
            args![this, out, 0x7777u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_the_callback_draws_every_island_between_two_records {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const DRAW_ALL_CONTACT_POINTS: u32 = 0x00de_2da0;
    fn profile(e: &mut Engine, records: u32) -> (u32, u32) {
        e.map(0x0126_8000, 0x1000);
        let stream = e.mem.alloc(0x20);
        let first = e.mem.alloc(12 * records.max(1));
        e.mem.set_u32(stream + 4, first);
        e.mem.set_u32(stream + 0xc, first + 12 * records);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, words| {
            assert_eq!(words[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        (stream, first)
    }
    fn viewer(e: &mut Engine, islands: &[u32]) -> (u32, Calls) {
        let calls: Calls = Rc::default();
        let viewer = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(viewer, vtable);
        e.mem.set_u32(vtable + 0xc, 0x0900_000c);
        let array = e.mem.alloc(16);
        let data = e.mem.alloc(4 * islands.len().max(1) as u32);
        for (i, island) in islands.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *island);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, islands.len() as u32);
        for (address, eax) in [(0x0900_000c, array), (DRAW_ALL_CONTACT_POINTS, 0)] {
            let calls = calls.clone();
            e.register_double(address, move |_, words| {
                calls.borrow_mut().push((address, words.to_vec()));
                Ret {
                    eax,
                    ..Ret::default()
                }
            });
        }
        (viewer, calls)
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn the_callback_draws_every_island_between_two_records() {
        Diff::new(entry!(0x00de_2fa0, vector_ops::support_101_the_callback_draws_every_island_between_two_records::the_callback_draws_every_island_between_two_records(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (_stream, _first) = profile(e, 0);
                let (viewer, _calls) = viewer(e, &[0x111, 0x222]);
                args![viewer + 0x28, 0x77u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_101_the_setter_copies_the_vectors_and_the_parameters {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    fn object(e: &mut Engine) -> u32 {
        let me = e.mem.alloc(0xa0);
        for word in 0x60 / 4..=0x9c / 4 {
            e.mem.set_u32(me + 4 * word, 0x1000 + word);
        }
        me
    }
    fn vectors(e: &mut Engine) -> (u32, u32, u32) {
        let make = |e: &mut Engine, base: u32| {
            let at = e.mem.alloc(0x10);
            for word in 0..4 {
                e.mem.set_u32(at + 4 * word, base + word);
            }
            at
        };
        (make(e, 0x10), make(e, 0x20), make(e, 0x30))
    }
    #[test]
    fn the_setter_copies_the_vectors_and_the_parameters() {
        Diff::new(entry!(0x00de_4950, vector_ops::support_101_the_setter_copies_the_vectors_and_the_parameters::the_setter_copies_the_vectors_and_the_parameters(Ptr, f32, f32, f32, u32, Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let me = object(e);
                let (centre, axis, direction) = vectors(e);
                args![me, 1.5f32, 0.25f32, 3.0f32, 12u32, centre, axis, direction].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_parameter_constructor_builds_the_block_and_copies_the_vectors() {
        Diff::new(entry!(0x00de_49b0, vector_ops::support_101_the_setter_copies_the_vectors_and_the_parameters::the_parameter_constructor_builds_the_block_and_copies_the_vectors(Ptr, Ptr, Ptr, Ptr, f32, f32, f32, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let me = e.mem.alloc(0xa0);
                for word in 0..0xa0 / 4 {
                    e.mem.set_u32(me + 4 * word, 0xdead_0000 + word);
                }
                let (centre, axis, direction) = vectors(e);
                args![me, centre, axis, direction, 0.5f32, 1.5f32, 2.5f32, 9u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdisplayplane {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    const A: Vec4 = [1.0, 2.0, 3.0, 4.0];
    const B: Vec4 = [10.0, 20.0, 30.0, 40.0];
    const C: Vec4 = [-1.0, 4.0, 2.0, 7.0];
    const D: Vec4 = [2.0, 3.0, 5.0, 6.0];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn copies_the_vectors_to_the_crossed_slots() {
        Diff::new(entry!(
            0x00de_4ee0,
            vector_ops::hkdisplayplane::copies_the_vectors_to_the_crossed_slots(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0xa0);
            let vectors = [A, B, C, D];
            let pointers: Vec<u32> = vectors
                .iter()
                .map(|v| {
                    let p = e.mem.alloc(0x10);
                    store_vec(e, p, *v);
                    p
                })
                .collect();
            args![this, pointers[0], pointers[1], pointers[2], pointers[3]].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn builds_the_header_and_copies_the_vectors() {
        Diff::new(entry!(0x00de_4f20, vector_ops::hkdisplayplane::builds_the_header_and_copies_the_vectors(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = e.mem.alloc(0xa0);
                for offset in (0..0xa0).step_by(4) {
                    e.mem.set_u32(this + offset, 0xdead_beef);
                }
                let pointers: Vec<u32> = [A, B, C, D]
                    .iter()
                    .map(|v| {
                        let p = e.mem.alloc(0x10);
                        store_vec(e, p, *v);
                        p
                    })
                    .collect();
                args![this, pointers[0], pointers[1], pointers[2], pointers[3]].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn builds_the_header_and_zeroes_the_vectors() {
        Diff::new(entry!(0x00de_4ff0, vector_ops::hkdisplayplane::builds_the_header_and_zeroes_the_vectors(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = e.mem.alloc(0xa0);
                for offset in (0..0xa0).step_by(4) {
                    e.mem.set_u32(this + offset, 0xdead_beef);
                }
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_101_the_setter_copies_the_vectors_and_the_parameters_group_49 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    fn object(e: &mut Engine) -> u32 {
        let me = e.mem.alloc(0x90);
        for word in 0x60 / 4..=0x88 / 4 {
            e.mem.set_u32(me + 4 * word, 0x1000 + word);
        }
        me
    }
    fn vectors(e: &mut Engine) -> (u32, u32) {
        let make = |e: &mut Engine, base: u32| {
            let at = e.mem.alloc(0x10);
            for word in 0..4 {
                e.mem.set_u32(at + 4 * word, base + word);
            }
            at
        };
        (make(e, 0x10), make(e, 0x20))
    }
    #[test]
    fn the_setter_copies_the_vectors_and_the_parameters() {
        Diff::new(entry!(0x00de_5370, vector_ops::support_101_the_setter_copies_the_vectors_and_the_parameters_group_49::the_setter_copies_the_vectors_and_the_parameters(Ptr, f32, f32, u32, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let me = object(e);
                let (direction, point) = vectors(e);
                args![me, 0.75f32, 1.25f32, 16u32, direction, point].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_parameter_constructor_builds_the_block_and_copies_the_vectors() {
        Diff::new(entry!(0x00de_53b0, vector_ops::support_101_the_setter_copies_the_vectors_and_the_parameters_group_49::the_parameter_constructor_builds_the_block_and_copies_the_vectors(Ptr, f32, f32, u32, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let me = e.mem.alloc(0x90);
                for word in 0..0x90 / 4 {
                    e.mem.set_u32(me + 4 * word, 0xdead_0000 + word);
                }
                let (direction, point) = vectors(e);
                args![me, 0.5f32, 1.5f32, 9u32, direction, point].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpstiffspringdrawer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const DRAW_BODY_FRAMES: u32 = 0x00de_4530;
    const DRAW_PIVOTS: u32 = 0x00de_44c0;
    const RGB_FROM_FLOATS: u32 = 0x00ca_bb30;
    const SET_DISPLAY_HANDLER: u32 = 0x00e1_0a10;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const UPDATE_COMMON_PARAMETERS: u32 = 0x00de_47e0;
    fn scene(e: &mut Engine, length: f32, a: [f32; 4], b: [f32; 4]) -> (u32, u32, u32) {
        let drawer = e.mem.alloc(0x100);
        let data = e.mem.alloc(0x60);
        let constraint = e.mem.alloc(0x20);
        e.mem.set_u32(constraint + 0xc, data);
        e.mem.set_f32(data + 0x44, length);
        store_vec(e, data + 0x30, b);
        store_vec(e, data + 0x20, a);
        let display = e.mem.alloc(0x10);
        e.mem.set_u32(display, DISPLAY_VTABLE);
        (drawer, constraint, display)
    }
    fn setup(e: &mut Engine) -> EventLog {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        let log: EventLog = Rc::new(RefCell::new(Vec::new()));
        for address in [
            SET_DISPLAY_HANDLER,
            UPDATE_COMMON_PARAMETERS,
            DRAW_PIVOTS,
            DRAW_BODY_FRAMES,
            RGB_FROM_FLOATS,
        ] {
            let double_log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                let mut entry = vec![address];
                entry.extend_from_slice(a);
                double_log.borrow_mut().push(entry);
                Ret {
                    eax: COLOR,
                    ..Ret::default()
                }
            });
        }
        let transform_log = Rc::clone(&log);
        e.register_double(SET_TRANSFORMED_POS, move |e, a| {
            transform_log
                .borrow_mut()
                .push(vec![SET_TRANSFORMED_POS, a[0], a[2]]);
            let position = load_vec(e, a[2]);
            store_vec(e, a[0], position);
            Ret::default()
        });
        e.put_vtable(
            DISPLAY_VTABLE,
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, DRAW_LINE_DOUBLE],
        );
        let line_log = Rc::clone(&log);
        e.register_double(DRAW_LINE_DOUBLE, move |e, a| {
            let mut entry = vec![DRAW_LINE_DOUBLE, a[0]];
            for vector in [a[1], a[2]] {
                entry.extend((0..4).map(|lane| e.mem.u32(vector + 4 * lane)));
            }
            entry.extend_from_slice(&a[3..]);
            line_log.borrow_mut().push(entry);
            Ret::default()
        });
        log
    }
    const COLOR: u32 = 0x1234_abcd;
    const DISPLAY_VTABLE: u32 = 0x0900_3000;
    const DRAW_LINE_DOUBLE: u32 = 0x0900_0024;
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hkp_stiff_spring_drawer_draw_constraint() {
        Diff::new(entry!(
            0x00de_7580,
            vector_ops::hkpstiffspringdrawer::hkp_stiff_spring_drawer_draw_constraint(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00e1_0a10, 0x00de_47e0, 0x00c7_f640, 0x00de_44c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _log = setup(e);
            let a = [1.0, 2.0, 3.0, 4.0];
            let b = [4.0, 6.0, 15.0, 4.5];
            let (drawer, constraint, display) = scene(e, 2.6, a, b);
            args![drawer, constraint, display, 77u32, 88u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkgeometryprocessing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    const ABS_MASK: u32 = 0x0101_7d10;
    const BLEND_SCALAR: u32 = 0x0101_6248;
    const HALVES: u32 = 0x010c_71d0;
    pub(crate) const ONES: u32 = 0x010e_c7f0;
    const QUARTER_SCALAR: u32 = 0x0101_622c;
    const THIRD_SCALAR: u32 = 0x0106_c2e0;
    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    fn constants(e: &mut Engine) {
        for page in [
            0x010c_7000,
            0x0101_7000,
            0x0101_1000,
            0x0101_6000,
            0x010e_c000,
            0x0106_c000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.write(HALVES, &[0, 0, 0, 0x3f].repeat(4));
        e.mem.write(ABS_MASK, &[0xff, 0xff, 0xff, 0x7f].repeat(4));
        e.mem.write(ONES, &[0, 0, 0x80, 0x3f].repeat(4));
        e.mem.set_f32(BLEND_SCALAR, 0.25);
        e.mem.set_f32(THIRD_SCALAR, 0.5);
        e.mem.set_f32(QUARTER_SCALAR, 0.25);
    }
    fn vector(e: &mut Engine, lanes: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec4(e, at, lanes);
        at
    }
    #[test]
    fn the_box_becomes_a_cube_along_its_longest_axis() {
        Diff::new(entry!(
            0x00de_9590,
            vector_ops::hkgeometryprocessing::the_box_becomes_a_cube_along_its_longest_axis(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            constants(e);
            let bounds = e.mem.alloc(0x20);
            store_vec4(e, bounds, [0.0; 4]);
            store_vec4(e, bounds + 0x10, [2.0, 6.0, 4.0, 0.0]);
            args![bounds].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_blend_and_the_averages_use_their_scalars() {
        Diff::new(entry!(
            0x00de_9b10,
            vector_ops::hkgeometryprocessing::the_blend_and_the_averages_use_their_scalars(
                u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            constants(e);
            let a = vector(e, [4.0, 8.0, 0.0, 1.0]);
            let b = vector(e, [8.0, 0.0, 4.0, 1.0]);
            let _c = vector(e, [2.0, 2.0, 2.0, 2.0]);
            let _d = vector(e, [6.0, 6.0, 6.0, 6.0]);
            let out = e.mem.alloc(16);
            args![out, a, b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_geometry_processing_internals_nearest_feature_policy_add_leaf() {
        Diff::new(entry!(0x00de_e640, vector_ops::hkgeometryprocessing::hk_geometry_processing_internals_nearest_feature_policy_add_leaf(Ptr, u32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                constants(e);
                let policy = e.mem.alloc(0x40);
                store_vec4(e, policy + 0x10, [0.0, 0.0, 0.0, 0.0]);
                e.mem.set_f32(policy + 0x20, 100.0);
                let near = e.mem.alloc(0x20);
                store_vec4(e, near, [0.0, 0.0, 0.0, 0.0]);
                store_vec4(e, near + 0x10, [2.0, 2.0, 2.0, 0.0]);
                args![policy, near].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkppointtopathconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    const BRIDGE_ATOM_INIT: u32 = 0x00d2_1ce0;
    fn data_object(e: &mut Engine) -> u32 {
        e.mem.alloc(0xb0)
    }
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;
    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    const VECTOR_SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    const SLOT_10: u32 = 0x0900_0510;
    const SLOT_14: u32 = 0x0900_0514;
    const SLOT_24: u32 = 0x0900_0524;
    fn path_object(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, double) in [
            (0x10, SLOT_10),
            (0x14, SLOT_14),
            (0x18, SLOT_18),
            (0x1c, SLOT_1C),
            (0x20, SLOT_20),
            (0x24, SLOT_24),
            (0x28, SLOT_28),
        ] {
            e.mem.set_u32(vtable + slot, double);
        }
        let path = e.mem.alloc(0x40);
        e.mem.set_u32(path, vtable);
        path
    }
    const SLOT_18: u32 = 0x0900_0518;
    const SLOT_1C: u32 = 0x0900_051c;
    const SLOT_20: u32 = 0x0900_0520;
    const SLOT_28: u32 = 0x0900_0528;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn point_to_path_construct() {
        Diff::new(entry!(0x00de_e750, vector_ops::hkppointtopathconstraintdata::point_to_path_construct(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                for page in [0x0101_1000, 0x0101_7000, 0x0101_6000, 0x010c_4000] {
                    e.map(page, 0x1000);
                }
                e.mem.set_f32(0x0101_1d78, 0.0);
                e.mem.set_f32(0x0101_7718, 3.0);
                e.mem.set_f32(0x0101_6248, 0.5);
                for lane in 0..4 {
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }

                e.register(BRIDGE_ATOM_INIT, |_, _| Ret::default());
                let data = data_object(e);
                args![data].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn point_to_path_set_in_world_space() {
        Diff::new(entry!(
            0x00de_e870,
            vector_ops::hkppointtopathconstraintdata::point_to_path_set_in_world_space(
                Ptr, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cb_2240, 0x00c7_f690, 0x00cb_22f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for page in [0x0101_1000, 0x0101_7000, 0x0101_6000, 0x010c_4000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }

            e.register(ADD_REFERENCE, |_, _| Ret::default());
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());

            e.register(TRANSFORM_SET_MUL, |e, a| {
                for word in 0..16 {
                    let value = e.mem.u32(a[2] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, value);
                }
                Ret::default()
            });
            e.register(TRANSFORM_SET_MUL_INVERSE_MUL, |e, a| {
                for word in 0..16 {
                    let value = e.mem.u32(a[2] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, value);
                }
                Ret::default()
            });
            e.register(VECTOR_SET_TRANSFORMED_INVERSE_POS, |e, a| {
                store_vec(e, a[0], [1.0, 2.0, 3.0, 0.0]);
                Ret::default()
            });
            e.register(SLOT_10, |_, _| Ret {
                st0: 0.25,
                ..Ret::default()
            });
            e.register(SLOT_14, |e, a| {
                store_vec(e, a[2], [0.0, 1.0, 0.0, 0.0]);
                Ret::default()
            });
            e.register(SLOT_24, |e, a| {
                store_vec(e, a[2], [0.0, 0.0, 1.0, 0.0]);
                Ret::default()
            });
            let path = path_object(e);
            let data = data_object(e);
            e.mem.set_u32(data + 0x18, 0x4444);
            let path_transform = e.mem.alloc(0x40);
            for word in 0..16 {
                e.mem
                    .set_f32(path_transform + 4 * word, 100.0 + word as f32);
            }
            args![data, 0x1000u32, 0x2000u32, 0x3000u32, path, path_transform].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_body_space_setter_stores_the_path_and_the_pivots() {
        Diff::new(entry!(0x00de_ea00, vector_ops::hkppointtopathconstraintdata::the_body_space_setter_stores_the_path_and_the_pivots(Ptr, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                for page in [0x0101_1000, 0x0101_7000, 0x0101_6000, 0x010c_4000] {
                    e.map(page, 0x1000);
                }
                e.mem.set_f32(0x0101_1d78, 0.0);
                e.mem.set_f32(0x0101_7718, 3.0);
                e.mem.set_f32(0x0101_6248, 0.5);
                for lane in 0..4 {
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }

                e.register(ADD_REFERENCE, |_, _| Ret::default());
                e.register(REMOVE_REFERENCE, |_, _| Ret::default());
                let data = data_object(e);
                e.mem.set_u32(data + 0x18, 0x4444);
                let pivot_a = e.mem.alloc(0x10);
                store_vec(e, pivot_a, [1.0, 2.0, 3.0, 4.0]);
                let pivot_b = e.mem.alloc(0x10);
                store_vec(e, pivot_b, [5.0, 6.0, 7.0, 8.0]);
                args![data, pivot_a, pivot_b, 0x5555u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_101_the_vector_clearer_takes_the_axes_of_the_flag_byte {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    fn filled(e: &mut Engine, size: u32) -> u32 {
        let at = e.mem.alloc(size);
        for word in 0..size / 4 {
            e.mem.set_f32(at + 4 * word, SENTINEL);
        }
        at
    }
    const SENTINEL: f32 = 7.0;
    #[test]
    fn the_vector_clearer_takes_the_axes_of_the_flag_byte() {
        Diff::new(entry!(0x00df_07c0, vector_ops::support_101_the_vector_clearer_takes_the_axes_of_the_flag_byte::the_vector_clearer_takes_the_axes_of_the_flag_byte(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let flags = e.mem.alloc(0x40);
                let block = filled(e, 0xc0 + 0x30);
                e.mem.set_u8(flags, 0x04);
                args![flags, block].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_101_a_vector_is_stored_at_the_indexed_slot {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    fn put(e: &mut Engine, at: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
    }
    #[test]
    fn a_vector_is_stored_at_the_indexed_slot() {
        Diff::new(entry!(0x00df_30f0, vector_ops::support_101_a_vector_is_stored_at_the_indexed_slot::a_vector_is_stored_at_the_indexed_slot(Ptr, u32, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let vector = e.mem.alloc(0x10);
                let base = e.mem.alloc(0x100);
                put(e, vector, [1.0, 2.0, 3.0, 4.0]);
                args![vector, 3u32, base].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpsimpleconstraintutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    const DETERMINANT_FLOOR: u32 = 0x010d_a2b8;
    const DIAGONAL_LIMIT: u32 = 0x010d_a2b0;
    const KEEP_XYZ_MASK: u32 = 0x010c_bfc0;
    const MASS_FLOOR: u32 = 0x010d_a2bc;
    const MINOR_FLOOR: u32 = 0x010d_a2a0;
    const MINOR_LIMIT: u32 = 0x010d_a2a8;
    const ZERO: Vec4 = [0.0; 4];
    fn body(e: &mut Engine, position: Vec4, mass: f32, word: u32) -> u32 {
        let body = e.mem.alloc(0x60);
        store_vec(e, body, position);
        store_vec(e, body + 0x10, ROW_X);
        store_vec(e, body + 0x20, ROW_Y);
        store_vec(e, body + 0x30, ROW_Z);
        store_vec(e, body + 0x40, [7.0, 8.0, 9.0, 10.0]);
        e.mem.set_f32(body + 0x4c, mass);
        e.mem.set_u32(body + 0x50, word);
        body
    }
    fn identity_rotation(e: &mut Engine) -> u32 {
        let rotation = e.mem.alloc(0x30);
        store_vec(e, rotation, ROW_X);
        store_vec(e, rotation + 0x10, ROW_Y);
        store_vec(e, rotation + 0x20, ROW_Z);
        rotation
    }
    fn real_constants(e: &mut Engine) {
        e.mem.set_u32(MASS_FLOOR, 0x2d2f_ebff);
        e.mem.set_u32(DETERMINANT_FLOOR, 0x08a6_274c);
        e.mem.set_f64(DIAGONAL_LIMIT, 1.0e-11);
        e.mem.set_f64(MINOR_LIMIT, 1.0e-22);
        e.mem.set_u32(MINOR_FLOOR, 0x1af1_c900);
    }
    const ROW_X: Vec4 = [1.0, 0.0, 0.0, 0.0];
    const ROW_Y: Vec4 = [0.0, 1.0, 0.0, 0.0];
    const ROW_Z: Vec4 = [0.0, 0.0, 1.0, 0.0];
    pub(crate) const ONES: u32 = 0x010c_7170;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hk_simple_constraint_util_init_info() {
        Diff::new(entry!(
            0x00df_5950,
            vector_ops::hkpsimpleconstraintutil::hk_simple_constraint_util_init_info(
                u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(KEEP_XYZ_MASK + 4 * lane, 0xffff_ffff);
            }
            e.mem.set_u32(KEEP_XYZ_MASK + 12, 0);

            real_constants(e);
            let a = body(e, ZERO, 1.0, 0xaaaa);
            let b = body(e, ZERO, 1.0, 0xbbbb);
            let rotation = identity_rotation(e);
            let info = e.mem.alloc(0x200);
            args![a, b, rotation, info].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_102_the_support_point_of_the_difference_uses_both_shapes {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    const HALF: u32 = 0x0101_6248;
    const ONES: u32 = 0x010e_c7f0;
    const RANDOM_SCALE: u32 = 0x0102_29b8;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREE: u32 = 0x0101_7718;
    const TINY: u32 = 0x010c_9300;
    type Vec4 = [f32; 4];
    const ZERO: u32 = 0x0101_1d78;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn shapes(e: &mut Engine, this: u32, support_a: Vec4, support_b: Vec4) {
        let table_a = e.mem.alloc(0x40);
        let table_b = e.mem.alloc(0x40);
        let shape_a = e.mem.alloc(8);
        let shape_b = e.mem.alloc(8);
        e.mem.set_u32(shape_a, table_a);
        e.mem.set_u32(shape_b, table_b);
        e.mem.set_u32(this + 0x54, shape_a);
        e.mem.set_u32(this + 0x58, shape_b);
        let slot_a = 0x00d0_0000;
        let slot_b = 0x00d0_0010;
        e.mem.set_u32(table_a + 0x38, slot_a);
        e.mem.set_u32(table_b + 0x38, slot_b);
        e.register_double(slot_a, move |e, a| {
            store_vec(e, a[2], support_a);
            Ret::default()
        });
        e.register_double(slot_b, move |e, a| {
            store_vec(e, a[2], support_b);
            Ret::default()
        });
    }
    const SUBTRACT_WRAPPER: u32 = 0x004b_4ab0;
    fn face_with_vertices(e: &mut Engine, vertices: [Vec4; 3]) -> u32 {
        let face = e.mem.alloc(0x50);
        for (k, v) in vertices.into_iter().enumerate() {
            let record = e.mem.alloc(0x40);
            store_vec(e, record, v);
            store_vec(e, record + 0x10, [k as f32 + 1.0, 0.0, 0.0, 0.0]);
            store_vec(e, record + 0x20, [0.0, k as f32 + 1.0, 0.0, 0.0]);
            e.mem.set_u32(face + 0x10 * (k as u32 + 1), record);
        }
        store_vec(e, face, [0.0, 0.0, 1.0, 0.0]);
        e.mem.set_f32(face + 0x40, 2.0);
        face
    }
    fn search(e: &mut Engine, count: u32) -> u32 {
        let this = e.mem.alloc(0x80);
        let first = e.mem.alloc(0x100);
        let second = e.mem.alloc(0x100);
        let difference = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x60, first);
        e.mem.set_u32(this + 0x64, second);
        e.mem.set_u32(this + 0x68, difference);
        e.mem.set_u32(this + 0x6c, count);
        e.mem.set_f32(this + 0x50, 0.1);
        e.mem.set_f32(this + 0x40, 0.5);
        this
    }
    #[test]
    fn the_support_point_of_the_difference_uses_both_shapes() {
        Diff::new(entry!(0x00df_9b50, vector_ops::support_102_the_support_point_of_the_difference_uses_both_shapes::the_support_point_of_the_difference_uses_both_shapes(Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO, 0.0f32);
                e.set_global(THREE, 3.0f32);
                e.set_global(HALF, 0.5f32);
                for lane in 0..4 {
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                }
                e.set_global(RANDOM_SCALE, 1.0f64 / 2147483648.0);
                e.set_global(TINY, 1.0f64 / 8388608.0);

                let this = e.mem.alloc(0x80);

                store_vec(e, this, [1.0, 0.0, 0.0, 0.0]);
                store_vec(e, this + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, this + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, this + 0x30, [10.0, 0.0, 0.0, 1.0]);
                shapes(e, this, [1.0, 2.0, 3.0, 0.0], [4.0, 5.0, 6.0, 0.0]);
                let direction = e.mem.alloc(16);
                store_vec(e, direction, [1.0, 0.0, 0.0, 0.0]);
                let out = e.mem.alloc(0x30);
                args![this, direction, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn expanding_stops_when_the_point_is_inside_the_tolerance() {
        Diff::new(entry!(0x00df_9c90, vector_ops::support_102_the_support_point_of_the_difference_uses_both_shapes::expanding_stops_when_the_point_is_inside_the_tolerance(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32))
            .goes_by_address(&[0x004b_4ab0])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO, 0.0f32);
                e.set_global(THREE, 3.0f32);
                e.set_global(HALF, 0.5f32);
                for lane in 0..4 {
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                }
                e.set_global(RANDOM_SCALE, 1.0f64 / 2147483648.0);
                e.set_global(TINY, 1.0f64 / 8388608.0);

                let this = search(e, 0);
                store_vec(e, this + 0x40, [1.0; 4]);
                let polytope = e.mem.alloc(0x40);
                let face = face_with_vertices(e, [[0.0; 4]; 3]);
                let point = e.mem.alloc(16);
                store_vec(e, point, [1.0, 2.0, 3.0, 0.0]);
                e.register_double(SUBTRACT_WRAPPER, |e, a| {
                    store_vec(e, a[0], [0.5, 2.0, 2.0, 0.0]);
                    Ret::default()
                });
                let state = e.mem.alloc(4);
                args![this, polytope, face, point, state].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_113_first_faces_are_built_from_the_table {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    const FACE_TABLE: u32 = 0x010e_d0f0;
    const HALF: u32 = 0x0101_6248;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const MAX_FLOAT: u32 = 0x0104_da48;
    const MIN_FLOAT: u32 = 0x0104_e148;
    const NEG_TINY: u32 = 0x010e_b190;
    const NINE_TENTHS: u32 = 0x0106_b9e8;
    const NORMALIZE_FACE: u32 = 0x00e2_cfe0;
    const SHRINK: u32 = 0x0106_d508;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const SMALL_STEP: u32 = 0x0101_7d00;
    const THREE: u32 = 0x0101_7718;
    const ZERO: u32 = 0x0101_1d78;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    #[test]
    fn first_faces_are_built_from_the_table() {
        Diff::new(entry!(0x00e2_d440, vector_ops::support_113_first_faces_are_built_from_the_table::first_faces_are_built_from_the_table(Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO, 0.0f32);
                e.set_global(THREE, 3.0f32);
                e.set_global(HALF, 0.5f32);
                e.set_global(MAX_FLOAT, f32::from_bits(0x7f7f_ffee));
                e.set_global(MIN_FLOAT, f32::from_bits(0xff7f_ffee));
                for lane in 0..4 {
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }
                e.set_global(NEG_TINY, -1e-10f32 as f64);
                e.set_global(NINE_TENTHS, 0.9f32 as f64);
                e.set_global(SHRINK, 0.99f32 as f64);
                e.set_global(HALF_DOUBLE, 0.5f64);
                e.set_global(SMALL_STEP, 0.001f32);

                for j in 0..12u32 {
                    e.mem.set_u32(FACE_TABLE + 12 * j, 0x40 * (j % 4));
                    e.mem.set_u32(FACE_TABLE + 12 * j + 4, 0x10 * j);
                    e.mem.set_u32(FACE_TABLE + 12 * j + 8, 0x20);
                }
                let this = e.mem.alloc(0x1200);
                store_vec(e, this + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, this + 0x60, [0.0; 4]);
                let faces: std::rc::Rc<std::cell::RefCell<Vec<u32>>> = Default::default();
                let log = faces.clone();
                let last = this + 0x1060;
                e.register_double(NORMALIZE_FACE, move |e, a| {
                    log.borrow_mut().push(a[0]);
                    if a[0] == last {
                        store_vec(e, a[0], [0.0, 0.0, 1.0, 0.0]);
                    }
                    Ret::default()
                });
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkawaveletcompressedanimation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CALC_DYNAMIC_STATS: u32 = 0x00e4_e610;
    const DECOMPRESS: u32 = 0x00e3_00b0;
    const RECOMPOSE: u32 = 0x00e4_f640;
    fn install_callees(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let passes = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&passes);
        e.register_double(DECOMPRESS, move |e, a| {
            let pass = log.borrow().len() as f32;
            log.borrow_mut().push(a.to_vec());
            let (table, count, block_size) = (a[0], a[1], a[2]);
            for row in 0..count {
                for column in 0..block_size {
                    e.mem.set_f32(
                        table + 4 * (row * block_size + column),
                        (row * 10 + column) as f32 + 100.0 * pass,
                    );
                }
            }
            Ret::default()
        });
        e.register_double(CALC_DYNAMIC_STATS, |e, a| {
            for (offset, value) in [(0x1c, 1u32), (0x20, 2), (0x24, 3), (0x28, 4)] {
                e.mem.set_u32(a[4] + offset, value);
            }
            Ret::default()
        });
        e.register_double(RECOMPOSE, |_, _| Ret::default());
        passes
    }
    fn install_router(e: &mut Engine) -> u32 {
        let router = e.mem.alloc(0x20);
        let base = e.mem.alloc(0x400);
        e.mem.set_u32(router, base);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        router
    }
    fn install_stream(e: &mut Engine) -> u32 {
        let records = e.mem.alloc(0x40);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        stream
    }
    fn record_recompose(e: &mut Engine) -> Recomposed {
        let seen: Recomposed = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(RECOMPOSE, move |e, a| {
            let words = (0..8).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
            let result = e.mem.u32(a[0] + 0x18);
            let floats = (0..6).map(|i| e.mem.f32(result + 4 * i)).collect();
            sink.borrow_mut().push((words, floats));
            Ret::default()
        });
        seen
    }
    fn setup(e: &mut Engine) -> (u32, u32) {
        let anim = e.mem.alloc(0x80);
        for (offset, value) in [
            (0x10, 2),
            (0x14, 1),
            (0x2c, 4),
            (0x34, 3),
            (0x38, 0x100),
            (0x3c, 0x200),
            (0x40, 0x300),
            (0x44, 0x400),
            (0x48, 0x500),
            (0x4c, 5),
            (0x50, 6),
        ] {
            e.mem.set_u32(anim + offset, value);
        }
        e.mem.set_u8(anim + 0x30, 0x12);
        e.mem.set_u8(anim + 0x31, 0x34);
        let chunks = e.mem.alloc(0x40);
        e.mem.set_u32(chunks, anim - 2);
        e.mem.set_u8(chunks + 8, 2);
        e.mem.set_u32(chunks + 0xc, 0x6000 - 3);
        e.mem.set_u8(chunks + 0x14, 3);
        e.mem.set_u32(chunks + 0x18, 0x7000 - 5);
        e.mem.set_u8(chunks + 0x20, 5);
        e.mem.set_u32(chunks + 0x24, 0x8000 - 7);
        e.mem.set_u8(chunks + 0x2c, 7);
        (anim, chunks)
    }
    type Recomposed = Rc<RefCell<Vec<(Vec<u32>, Vec<f32>)>>>;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn sample_partial_with_data_chunks() {
        Diff::new(entry!(
            0x00e3_0200,
            vector_ops::hkawaveletcompressedanimation::sample_partial_with_data_chunks(
                u32, f32, u32, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let router = install_router(e);
            let _base = e.mem.u32(router);
            let _stream = install_stream(e);
            let _passes = install_callees(e);
            let _seen = record_recompose(e);
            let (_, chunks) = setup(e);
            let transforms = e.mem.alloc(0x20);
            let floats = e.mem.alloc(0x20);
            args![6u32, 0.25f32, 2u32, transforms, 1u32, floats, chunks, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkasplinecompressedanimationctor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const HALF_F64: u32 = 0x0101_1588;
    const ONE_F32: u32 = 0x0101_2068;
    const TWO_POW_32_F32: u32 = 0x0109_9378;
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn vector_array(e: &mut Engine, vectors: &[Vec4]) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(16 * vectors.len().max(1) as u32);
        for (i, vector) in vectors.iter().enumerate() {
            store_vec(e, data + 16 * i as u32, *vector);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, vectors.len() as u32);
        e.mem.set_u32(array + 8, vectors.len() as u32);
        array
    }
    const ALIGN_FOR_KIND: u32 = 0x00e3_18a0;
    const ELEMENT_SIZES: u32 = 0x010e_b3d0;
    const NORMALISE_QUATERNION: u32 = 0x0056_11c0;
    const PAD_ZEROS: u32 = 0x00e3_1800;
    const WRITE_ELEMENT: u32 = 0x00e3_0f50;
    type Written = Rc<RefCell<Vec<(u32, Vec4, u32)>>>;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn mul(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x * y)
    }
    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }
    const ALIGN: u32 = 0x00e3_1850;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const FIT_CURVE: u32 = 0x00e5_8740;
    const LOGGER: u32 = 0x0126_8360;
    const STORE_KNOTS: u32 = 0x00e3_1ca0;
    const STORE_ROTATION: u32 = 0x00e3_19e0;
    const STORE_VECTOR: u32 = 0x00e3_1b20;
    const STREAM_DROP: u32 = 0x00cc_00e0;
    const STREAM_FLOAT: u32 = 0x00cc_0320;
    const STREAM_INIT: u32 = 0x00cb_1600;
    const STREAM_INT: u32 = 0x00cc_0280;
    const STREAM_TEXT: u32 = 0x00cc_01c0;
    const STREAM_UNSIGNED: u32 = 0x00cc_02d0;
    fn init_array(e: &mut Engine, array: u32) {
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
    }
    const NOT_OWNED: u32 = 0x8000_0000;
    const FRAMES_DOUBLE: u32 = 0x0900_0101;
    const LARGEST_DOUBLE: u32 = 0x0900_0102;
    const LOG_CATEGORY_DOUBLE: u32 = 0x0900_0103;
    const LOG_FLUSH_DOUBLE: u32 = 0x0900_0105;
    const LOG_MESSAGE_DOUBLE: u32 = 0x0900_0104;
    type Vectors = Rc<RefCell<Vec<[Vec4; 3]>>>;
    fn install_allocator(e: &mut Engine) -> (u32, FreeLog) {
        let freed: FreeLog = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&freed);
        e.register_double(FREE_DOUBLE, move |_, a| {
            sink.borrow_mut().push((a[1], a[2]));
            Ret::default()
        });
        e.register_double(CHUNK_DOUBLE, |e, a| {
            let bytes = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(bytes),
                ..Ret::default()
            }
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, CHUNK_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        (allocator, freed)
    }
    fn install_array_doubles(e: &mut Engine) {
        e.register_double(ARRAY_GROW, |e, a| {
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            move_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE, |e, a| {
            move_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
    }
    const CHUNK_DOUBLE: u32 = 0x0900_000c;
    const FREE_DOUBLE: u32 = 0x0900_0010;
    type FreeLog = Rc<RefCell<Vec<(u32, u32)>>>;
    fn move_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let data = e.mem.alloc(capacity * element);
        for byte in 0..capacity * element {
            e.mem.set_u8(data + byte, 0xa5);
        }
        for byte in 0..size * element {
            let value = e.mem.u8(old + byte);
            e.mem.set_u8(data + byte, value);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    pub(crate) const ARRAY_GROW: u32 = 0x00c9_0940;
    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn copies_the_transforms_of_a_track_into_three_vector_arrays() {
        Diff::new(entry!(0x00e3_10c0, vector_ops::hkasplinecompressedanimationctor::copies_the_transforms_of_a_track_into_three_vector_arrays(u32, i32, i32, i32, i32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(ONE_F32, 1.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                e.mem.set_f64(HALF_F64, 0.5);
                e.set_global(TWO_POW_32_F32, 4294967296.0f32);

                let transforms = e.mem.alloc(6 * 0x30);
                for word in 0..6 * 12u32 {
                    e.mem.set_u32(transforms + 4 * word, 0x4000_0000 + word);
                }

                e.mem.set_u32(transforms + 3 * 0x30, 0x7f80_0001);
                let mut pointers = Vec::new();
                for _ in 0..3 {
                    let pointer = e.mem.alloc(4);
                    let buffer = e.mem.alloc(32);
                    e.mem.set_u32(pointer, buffer);
                    pointers.push(pointer);
                }
                args![
                    transforms,
                    2i32,
                    2i32,
                    1i32,
                    1i32,
                    pointers[0],
                    pointers[1],
                    pointers[2]
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copies_the_values_of_a_float_track() {
        Diff::new(entry!(
            0x00e3_1180,
            vector_ops::hkasplinecompressedanimationctor::copies_the_values_of_a_float_track(
                u32, i32, i32, i32, i32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(ONE_F32, 1.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.mem.set_f64(HALF_F64, 0.5);
            e.set_global(TWO_POW_32_F32, 4294967296.0f32);

            let values = e.mem.alloc(40);
            for i in 0..10u32 {
                e.mem.set_u32(values + 4 * i, 0x4100_0000 + i);
            }
            let out = e.mem.alloc(4);
            let buffer = e.mem.alloc(32);
            e.mem.set_u32(out, buffer);
            args![values, 3i32, 2i32, 1i32, 2i32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn flags_the_lanes_outside_the_bounds_or_the_reference() {
        Diff::new(entry!(0x00e3_11f0, vector_ops::hkasplinecompressedanimationctor::flags_the_lanes_outside_the_bounds_or_the_reference(u32, u32, u32, f32, u32) -> u8))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(ONE_F32, 1.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                e.mem.set_f64(HALF_F64, 0.5);
                e.set_global(TWO_POW_32_F32, 4294967296.0f32);

                let mut vectors = Vec::new();
                for lanes in [
                    [1.0, 2.0, 3.0, f32::NAN],
                    [1.0, 1.0, 3.0, 1.0],
                    [1.0, 2.0, 3.0, 1.0],
                    [1.0, 2.0, 9.0, 1.0],
                ] {
                    let at = e.mem.alloc(16);
                    store_vec(e, at, lanes);
                    vectors.push(at);
                }
                args![vectors[0], vectors[1], vectors[2], 0.5f32, vectors[3]].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn averages_the_vectors() {
        Diff::new(entry!(0x00e3_1410, vector_ops::hkasplinecompressedanimationctor::averages_the_vectors(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(ONE_F32, 1.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                e.mem.set_f64(HALF_F64, 0.5);
                e.set_global(TWO_POW_32_F32, 4294967296.0f32);

                let array = vector_array(
                    e,
                    &[
                        [1.0, 2.0, 3.0, 4.0],
                        [2.0, 4.0, 6.0, 8.0],
                        [3.0, 6.0, 9.0, 12.0],
                    ],
                );
                let out = e.mem.alloc(16);
                args![out, array].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn takes_the_lane_wise_minimum() {
        Diff::new(entry!(0x00e3_1470, vector_ops::hkasplinecompressedanimationctor::takes_the_lane_wise_minimum(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(ONE_F32, 1.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                e.mem.set_f64(HALF_F64, 0.5);
                e.set_global(TWO_POW_32_F32, 4294967296.0f32);

                let array = vector_array(
                    e,
                    &[
                        [1.0, 5.0, -2.0, f32::NAN],
                        [2.0, 3.0, -1.0, 1.0],
                        [0.5, 9.0, -3.0, 2.0],
                    ],
                );
                let out = e.mem.alloc(16);
                args![out, array].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn takes_the_lane_wise_maximum() {
        Diff::new(entry!(0x00e3_14c0, vector_ops::hkasplinecompressedanimationctor::takes_the_lane_wise_maximum(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(ONE_F32, 1.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                e.mem.set_f64(HALF_F64, 0.5);
                e.set_global(TWO_POW_32_F32, 4294967296.0f32);

                let array = vector_array(
                    e,
                    &[
                        [1.0, 5.0, -2.0, f32::NAN],
                        [2.0, 3.0, -1.0, 1.0],
                        [0.5, 9.0, -3.0, 2.0],
                    ],
                );
                let out = e.mem.alloc(16);
                args![out, array].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn normalises_and_writes_the_vectors_for_the_mask() {
        Diff::new(entry!(0x00e3_19e0, vector_ops::hkasplinecompressedanimationctor::normalises_and_writes_the_vectors_for_the_mask(Ptr, u8, u32, u32, i32, u32)))
            .goes_by_address(&[0x0056_11c0, 0x00e3_0f50])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(ONE_F32, 1.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                e.mem.set_f64(HALF_F64, 0.5);
                e.set_global(TWO_POW_32_F32, 4294967296.0f32);

                e.mem.set_u32(ELEMENT_SIZES + 8, 16);
                let written: Written = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&written);
                e.register_double(WRITE_ELEMENT, move |e, a| {
                    sink.borrow_mut().push((a[0], load_vec(e, a[1]), a[2]));
                    Ret::default()
                });
                e.register_double(NORMALISE_QUATERNION, |e, a| {
                    let v = load_vec(e, a[0]);
                    store_vec(e, a[0], mul(v, [2.0; 4]));
                    Ret::default()
                });
                e.register_double(PAD_ZEROS, |e, a| {
                    let size = e.mem.u32(a[1] + 4);
                    e.mem.set_u32(a[1] + 4, size + a[0]);
                    Ret::default()
                });
                e.register_double(ALIGN_FOR_KIND, |_, _| Ret::default());
                let this = e.mem.alloc(0x100);
                let data = e.mem.alloc(0x100);
                e.mem.set_u32(this + 0x74, data);
                e.mem.set_u32(this + 0x78, 4);
                let vectors = vector_array(e, &[[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]]);
                let single = e.mem.alloc(16);
                store_vec(e, single, [9.0; 4]);
                args![this, 0x10u8, 2u32, single, 1i32, vectors].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_spline_compressed_animation_initialize() {
        Diff::new(entry!(0x00e3_1d50, vector_ops::hkasplinecompressedanimationctor::hka_spline_compressed_animation_initialize(Ptr, u32, u32, u32)))
            .goes_by_address(&[
                0x00c8_5750,
                0x00c9_0940,
                0x00c9_08c0,
                0x00e3_1650,
                0x00e3_10c0,
                0x00e3_1410,
                0x00e3_1470,
                0x00e3_14c0,
                0x00e3_11f0,
                0x00e3_0f20,
                0x00e3_1ca0,
                0x00e3_19e0,
                0x00e3_3330,
            ])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(ONE_F32, 1.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                e.mem.set_f64(HALF_F64, 0.5);
                e.set_global(TWO_POW_32_F32, 4294967296.0f32);

                let (_, _freed) = install_allocator(e);
                install_array_doubles(e);
                e.register_double(PAD_ZEROS, |e, a| {
                    let size = e.mem.u32(a[1] + 4);
                    e.mem.set_u32(a[1] + 4, size + a[0]);
                    Ret::default()
                });
                e.register_double(ALIGN, |_, _| Ret::default());
                e.register_double(FIT_CURVE, |e, a| {
                    e.mem.set_u32(a[5], 5);
                    e.mem.set_u32(a[7], 3);
                    Ret::default()
                });
                e.register_double(STORE_KNOTS, |_, _| Ret::default());
                e.register_double(STORE_ROTATION, |_, _| Ret::default());
                let vectors: Vectors = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&vectors);
                e.register_double(STORE_VECTOR, move |e, a| {
                    sink.borrow_mut().push([
                        load_vec(e, a[3]),
                        load_vec(e, a[4]),
                        load_vec(e, a[5]),
                    ]);
                    Ret::default()
                });
                for address in [STREAM_INIT, STREAM_DROP] {
                    e.register_double(address, |_, _| Ret::default());
                }
                for address in [STREAM_TEXT, STREAM_INT, STREAM_UNSIGNED, STREAM_FLOAT] {
                    e.register_double(address, |_, a| Ret {
                        eax: a[0],
                        ..Ret::default()
                    });
                }

                let source_vtable = e.mem.alloc(0x40);
                e.mem.set_u32(source_vtable + 0x20, FRAMES_DOUBLE);
                e.register_double(FRAMES_DOUBLE, |_, _| Ret {
                    eax: 4,
                    ..Ret::default()
                });
                let source = e.mem.alloc(0x40);
                e.mem.set_u32(source, source_vtable);
                let transforms = e.mem.alloc(4 * 0x30);
                for frame in 0..4u32 {
                    let at = transforms + 0x30 * frame;
                    store_vec(e, at, [frame as f32, 2.0, 3.0, 7.0]);
                    store_vec(e, at + 0x10, [0.0, 0.0, 0.0, 1.0]);
                    store_vec(e, at + 0x20, [2.0, 1.0, 1.0, 9.0]);
                }
                e.mem.set_u32(source + 0x28, transforms);
                e.mem.set_u32(source + 0x2c, 2);
                e.mem.set_u32(source + 0x38, 3);

                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 0x2c, LARGEST_DOUBLE);
                e.register_double(LARGEST_DOUBLE, |_, _| Ret {
                    eax: 0x40,
                    ..Ret::default()
                });
                let this = e.mem.alloc(0x100);
                e.mem.set_u32(this, vtable);
                e.mem.set_f32(this + 0xc, 3.0);
                e.mem.set_u32(this + 0x10, 1);
                let bytes = e.mem.alloc(0x400);
                e.mem.set_u32(this + 0x74, bytes);
                e.mem.set_u32(this + 0x7c, 0x400);
                for at in [0x44, 0x50, 0x5c, 0x68] {
                    init_array(e, this + at);
                }

                let record = e.mem.alloc(0x1c);
                for at in [0, 4, 8, 0xc] {
                    e.mem.set_f32(record + at, 0.1);
                }
                for at in [0x10, 0x12, 0x14, 0x16] {
                    e.mem.set_u16(record + at, 3);
                }
                for (i, byte) in [7u8, 1, 2, 3].into_iter().enumerate() {
                    e.mem.set_u8(record + 0x18 + i as u32, byte);
                }
                let indices = e.mem.alloc(4);
                let params = e.mem.alloc(0x24);
                e.mem.set_u32(params, record);
                e.mem.set_u32(params + 0xc, indices);
                let settings = e.mem.alloc(4);
                e.mem.set_u16(settings, 4);
                e.mem.set_u8(settings + 2, 1);

                let logger_vtable = e.mem.alloc(0x40);
                e.mem.set_u32(logger_vtable + 0x1c, LOG_CATEGORY_DOUBLE);
                e.mem.set_u32(logger_vtable + 0xc, LOG_MESSAGE_DOUBLE);
                e.mem.set_u32(logger_vtable + 0x20, LOG_FLUSH_DOUBLE);
                for address in [LOG_CATEGORY_DOUBLE, LOG_MESSAGE_DOUBLE, LOG_FLUSH_DOUBLE] {
                    e.register_double(address, |_, _| Ret::default());
                }
                let logger = e.mem.alloc(8);
                e.mem.set_u32(logger, logger_vtable);
                e.mem.set_u32(LOGGER, logger);
                args![this, source, params, settings].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkasplinecompressedanimation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const ALIGNMENTS: u32 = 0x010e_b3b8;
    const BYTES_PER_COMPONENT: u32 = 0x010e_b4d4;
    const COMPONENT_COUNTS: u32 = 0x010e_b73c;
    const DEGREE_FUNCTIONS: u32 = 0x011b_e4d0;
    const ELEMENT_SIZES: u32 = 0x010e_b3d0;
    const IDENTITY_SCALE: u32 = 0x0126_8720;
    const IDENTITY_TRANSFORM: u32 = 0x0126_8700;
    fn put_bytes(e: &mut Engine, at: u32, bytes: &[u8]) {
        for (i, byte) in bytes.iter().enumerate() {
            e.mem.set_u8(at + i as u32, *byte);
        }
    }
    fn put_words(e: &mut Engine, at: u32, words: &[u32]) {
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, *word);
        }
    }
    pub(crate) const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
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
    const DECODERS: u32 = 0x011b_e4b8;
    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 0x10) + 0xf) & !0xf
    }
    fn put_floats(e: &mut Engine, at: u32, values: &[f32]) {
        for (i, value) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, *value);
        }
    }
    const DEGREE_DOUBLE: u32 = 0x0900_0002;
    const VECTOR_READ: u32 = 0x00e3_3960;
    const STATIC_OR_ANIMATED: u32 = 0x00e3_3a30;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    const BLOCK_AND_TIME: u32 = 0x00e3_4720;
    const FLOAT_SAMPLE: u32 = 0x00e3_3f10;
    const ROTATION_SAMPLE: u32 = 0x00e3_3dc0;
    const SCALE_SAMPLE: u32 = 0x00e3_3e90;
    const TRANSLATION_SAMPLE: u32 = 0x00e3_3e10;
    fn record_samplers(e: &mut Engine) -> Samples {
        let log: Samples = Rc::new(RefCell::new(Vec::new()));
        for address in [
            TRANSLATION_SAMPLE,
            ROTATION_SAMPLE,
            SCALE_SAMPLE,
            FLOAT_SAMPLE,
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                let mut shown = a.to_vec();
                let cursor_at = shown.remove(5);
                let cursor = e.mem.u32(cursor_at);
                sink.borrow_mut().push((address, shown, cursor));
                Ret::default()
            });
        }
        log
    }
    type Samples = Rc<RefCell<Vec<(u32, Vec<u32>, u32)>>>;
    const GET_FRAME_AND_DELTA: u32 = 0x00e2_f7c0;
    const PACKED_OFFSETS: u32 = 0x00e5_2fa0;
    fn install_block_doubles(e: &mut Engine) {
        e.register_double(GET_FRAME_AND_DELTA, |e, a| {
            e.mem.set_u32(a[2], 9);
            e.mem.set_f32(a[3], 0.5);
            Ret::default()
        });
        e.register_double(BLOCK_AND_TIME, |e, a| {
            e.mem.set_u32(a[3], 1);
            e.mem.set_f32(a[4], 0.25);
            e.mem.set_u8(a[5], 0x42);
            Ret::default()
        });
    }
    fn partial_animation(e: &mut Engine) -> (u32, u32, u32) {
        let this = e.mem.alloc(0x100);
        let data = aligned(e, 0x200);
        let offsets = e.mem.alloc(8);
        put_words(e, offsets, &[0x10, 0x40]);
        let float_offsets = e.mem.alloc(8);
        put_words(e, float_offsets, &[0x08, 0x20]);
        e.mem.set_u32(this + 0x10, 2);
        e.mem.set_u32(this + 0x34, 0x77);
        e.mem.set_u32(this + 0x44, offsets);
        e.mem.set_u32(this + 0x50, float_offsets);
        e.mem.set_u32(this + 0x74, data);
        let headers = e.mem.alloc(0x10);
        put_bytes(
            e,
            headers,
            &[0x8d, 0x11, 0x22, 0x33, 0x00, 0x44, 0x55, 0x66],
        );
        put_bytes(e, data + 8 + 0x40, &[0x13, 0x05]);
        (this, data, headers)
    }
    fn profile_stream(e: &mut Engine) -> u32 {
        let records = e.mem.alloc(0x30);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        stream
    }
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    fn individual_animation(e: &mut Engine, transform_tracks: u32, float_tracks: u32) -> u32 {
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x10, transform_tracks);
        e.mem.set_u32(this + 0x14, float_tracks);
        e.mem.set_u32(this + 0x74, 0x1000);
        e.mem.set_u32(this + 0x44, 0x2000);
        let transform_table = e.mem.alloc(0x40);
        let float_table = e.mem.alloc(0x40);
        for n in 0..4u32 {
            let value = 0x7000_0000 + 0x10 * (n + 1);
            e.mem
                .set_u32(transform_table + 4 * (transform_tracks + n), value);
            e.mem.set_u32(float_table + 4 * (float_tracks + n), value);
        }
        e.mem.set_u32(this + 0x5c, transform_table);
        e.mem.set_u32(this + 0x68, float_table);
        this
    }
    fn install_individual_block_doubles(e: &mut Engine) {
        e.register_double(GET_FRAME_AND_DELTA, |e, a| {
            e.mem.set_u32(a[2], 5);
            e.mem.set_f32(a[3], 0.25);
            Ret::default()
        });
        e.register_double(BLOCK_AND_TIME, |e, a| {
            e.mem.set_u32(a[3], 1);
            e.mem.set_f32(a[4], 0.5);
            e.mem.set_u8(a[5], 0x77);
            Ret::default()
        });
    }
    fn block_animation(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x2c, 4);
        e.mem.set_u32(this + 0x30, 5);
        e.mem.set_f32(this + 0x3c, 100.0);
        e.mem.set_f32(this + 0x40, 0.25);
        this
    }
    #[test]
    fn bisects_the_knot_bytes() {
        Diff::new(entry!(0x00e3_2d90, vector_ops::hkasplinecompressedanimation::bisects_the_knot_bytes(u32, u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                10, 20, 21, 25, 29, 30, 35, 39, 40, 49, 55, 60, 200,
            ])])
            .setup(|e, c| {
                let key = c.word(0);

                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                let knots = e.mem.alloc(8);
                put_bytes(e, knots, &[10, 20, 30, 40, 50, 60]);
                args![4u32, 1u32, key, knots].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_spline_compressed_animation_sample_tracks() {
        Diff::new(entry!(
            0x00e3_2ee0,
            vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_sample_tracks(
                Ptr, f32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
            put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
            put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
            put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
            put_words(
                e,
                DEGREE_FUNCTIONS,
                &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
            );
            store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
            store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, 0x0900_0001);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(this + 0x10, 7);
            e.mem.set_u32(this + 0x14, 3);
            e.register_double(0x0900_0001, |_, _| Ret::default());
            args![this, f32::from_bits(0x7f80_0001), 0x11u32, 0x22u32, 0x33u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reads_the_knots_and_scales_the_ones_around_the_span() {
        Diff::new(entry!(0x00e3_2f10, vector_ops::hkasplinecompressedanimation::reads_the_knots_and_scales_the_ones_around_the_span(u32, u32, u32, u32, f32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                let stream = e.mem.alloc(0x20);
                put_bytes(e, stream, &[3, 0, 1, 10, 20, 30, 40, 50, 60]);
                let words = e.mem.alloc(0x10);
                let floats = e.mem.alloc(0x20);
                let (cursor, count, degree) = (words, words + 4, words + 8);
                e.mem.set_u32(cursor, stream);
                args![cursor, count, degree, 25u32, 0.5f32, floats].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn decodes_the_control_points_around_the_span() {
        Diff::new(entry!(
            0x00e3_3030,
            vector_ops::hkasplinecompressedanimation::decodes_the_control_points_around_the_span(
                u32, u32, u32, i32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
            put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
            put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
            put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
            put_words(
                e,
                DEGREE_FUNCTIONS,
                &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
            );
            store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
            store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

            e.register_double(0x0900_0001, |e, a| {
                e.mem.set_u32(a[1], a[0]);
                Ret::default()
            });
            put_words(e, DECODERS, &[0x0900_0001]);
            let data = e.mem.alloc(0x40);
            let cursor = e.mem.alloc(4);
            let out = e.mem.alloc(0x40);
            e.mem.set_u32(cursor, data + 1);
            args![cursor, 0u32, 5u32, 2i32, 4u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_spline_compressed_animation_get_data_chunks() {
        Diff::new(entry!(0x00e3_3350, vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_get_data_chunks(Ptr, u32, f32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                let this = e.mem.alloc(0x100);
                let data = aligned(e, 0x100);
                let float_offsets = aligned(e, 0x20) + 8;
                let offsets = e.mem.alloc(0x10);
                put_words(e, offsets, &[0, 0x30, 0x70]);
                e.mem.set_u32(this + 0x2c, 3);
                e.mem.set_u32(this + 0x30, 5);
                e.mem.set_f32(this + 0x3c, 1.0);
                e.mem.set_f32(this + 0x40, 0.25);
                e.mem.set_u32(this + 0x44, offsets);
                e.mem.set_u32(this + 0x50, float_offsets);
                e.mem.set_u32(this + 0x74, data + 5);
                e.mem.set_u32(this + 0x78, 0x95);
                let chunk = e.mem.alloc(0x30);
                args![this, 5u32, 0.5f32, chunk, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_spline_compressed_animation_get_max_size_of_combined_data_chunks() {
        Diff::new(entry!(0x00e3_3400, vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_get_max_size_of_combined_data_chunks(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                let this = e.mem.alloc(0x100);
                let offsets = e.mem.alloc(0x10);
                put_words(e, offsets, &[0, 0x30, 0x7c]);
                e.mem.set_u32(this + 0x44, offsets);
                e.mem.set_u32(this + 0x48, 3);
                e.mem.set_u32(this + 0x78, 0xa5);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn builds_the_basis_functions_and_blends_the_points() {
        Diff::new(entry!(0x00e3_3440, vector_ops::hkasplinecompressedanimation::builds_the_basis_functions_and_blends_the_points(f32, i32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                let knots = e.mem.alloc(0x20);
                let points = aligned(e, 0x40);
                let out = aligned(e, 0x10);
                store_vec(e, points, [1.0, 2.0, 3.0, 4.0]);
                store_vec(e, points + 0x10, [5.0, 6.0, 7.0, 8.0]);
                put_floats(e, knots, &[0.0, 1.0]);
                args![0.25f32, 1i32, knots, points, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn blends_two_points_by_the_knot_fraction() {
        Diff::new(entry!(
            0x00e3_3610,
            vector_ops::hkasplinecompressedanimation::blends_two_points_by_the_knot_fraction(
                f32, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
            put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
            put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
            put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
            put_words(
                e,
                DEGREE_FUNCTIONS,
                &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
            );
            store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
            store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

            let knots = e.mem.alloc(0x10);
            let points = aligned(e, 0x20);
            let out = aligned(e, 0x10);
            put_floats(e, knots, &[0.0, 2.0]);
            store_vec(e, points, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, points + 0x10, [5.0, 6.0, 7.0, 8.0]);
            args![0.5f32, 1u32, knots, points, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn weights_three_points_with_the_quadratic_basis() {
        Diff::new(entry!(
            0x00e3_3670,
            vector_ops::hkasplinecompressedanimation::weights_three_points_with_the_quadratic_basis(
                f32, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
            put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
            put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
            put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
            put_words(
                e,
                DEGREE_FUNCTIONS,
                &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
            );
            store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
            store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

            let knots = e.mem.alloc(0x10);
            let points = aligned(e, 0x30);
            let out = aligned(e, 0x10);
            put_floats(e, knots, &[0.0, 1.0, 2.0, 3.0]);
            store_vec(e, points, [8.0, 0.0, 0.0, 0.0]);
            store_vec(e, points + 0x10, [0.0, 8.0, 0.0, 0.0]);
            store_vec(e, points + 0x20, [0.0, 0.0, 8.0, 0.0]);
            args![1.5f32, 2u32, knots, points, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn weights_four_points_with_the_cubic_basis() {
        Diff::new(entry!(
            0x00e3_3760,
            vector_ops::hkasplinecompressedanimation::weights_four_points_with_the_cubic_basis(
                f32, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
            put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
            put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
            put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
            put_words(
                e,
                DEGREE_FUNCTIONS,
                &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
            );
            store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
            store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

            let knots = e.mem.alloc(0x20);
            let points = aligned(e, 0x40);
            let out = aligned(e, 0x10);
            put_floats(e, knots, &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
            store_vec(e, points, [48.0, 0.0, 0.0, 0.0]);
            store_vec(e, points + 0x10, [0.0, 48.0, 0.0, 0.0]);
            store_vec(e, points + 0x20, [0.0, 0.0, 48.0, 0.0]);
            store_vec(e, points + 0x30, [0.0, 0.0, 0.0, 48.0]);
            args![2.5f32, 3u32, knots, points, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reads_an_animated_curve_a_static_element_or_the_identity() {
        Diff::new(entry!(0x00e3_3960, vector_ops::hkasplinecompressedanimation::reads_an_animated_curve_a_static_element_or_the_identity(u32, u32, f32, f32, u8, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                put_words(e, DEGREE_FUNCTIONS + 4, &[DEGREE_DOUBLE]);
                e.register_double(0x0900_0001, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    Ret::default()
                });
                e.register_double(0x0900_0003, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    e.mem.set_u32(a[1] + 4, 0xabcd);
                    Ret::default()
                });
                put_words(e, DECODERS, &[0x0900_0001, 0, 0x0900_0003]);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&seen);
                e.register_double(DEGREE_DOUBLE, move |e, a| {
                    let knots = (e.mem.f32(a[2]), e.mem.f32(a[2] + 4));
                    let points = (e.mem.u32(a[3]), e.mem.u32(a[3] + 16));
                    sink.borrow_mut().push((a.to_vec(), knots, points));
                    Ret::default()
                });
                let stream = aligned(e, 0x40);
                put_bytes(e, stream, &[1, 0, 1, 0, 0, 5, 5]);
                let cursor = e.mem.alloc(4);
                let out = aligned(e, 0x10);
                e.mem.set_u32(cursor, stream);
                args![cursor, 7u32, 0.5f32, 0.75f32, 0x10u32, 0u32, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn fills_static_lanes_without_animated_bits() {
        Diff::new(entry!(
            0x00e3_3a30,
            vector_ops::hkasplinecompressedanimation::fills_static_lanes_without_animated_bits(
                u32, u32, f32, f32, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
            put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
            put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
            put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
            put_words(
                e,
                DEGREE_FUNCTIONS,
                &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
            );
            store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
            store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

            let stream = aligned(e, 0x20);
            put_floats(e, stream + 4, &[1.5, 2.5]);
            let cursor = e.mem.alloc(4);
            e.mem.set_u32(cursor, stream + 1);
            let defaults = aligned(e, 0x10);
            store_vec(e, defaults, [7.0, 8.0, 9.0, 10.0]);
            let out = aligned(e, 0x10);
            args![cursor, 0u32, 1.0f32, 0.0f32, 0x03u32, 0u32, defaults, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_spline_compressed_animation_read_nurbs_quaternion() {
        Diff::new(entry!(0x00e3_3dc0, vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_read_nurbs_quaternion(Ptr, f32, u32, u32, u32, u32, u32)))
            .goes_by_address(&[0x00e3_3960])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                e.register_double(VECTOR_READ, |_, _| Ret::default());
                let this = e.mem.alloc(0x80);
                e.mem.set_f32(this + 0x40, 2.0);
                let cursor = e.mem.alloc(4);
                let base = e.mem.alloc(0x10);
                e.mem.set_u32(cursor, base + 1);
                args![
                    this,
                    f32::from_bits(0x7f80_0001),
                    9u32,
                    0x21u32,
                    3u32,
                    cursor,
                    0x77u32
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn reads_the_translation_with_the_identity_translation_as_default() {
        Diff::new(entry!(0x00e3_3e10, vector_ops::hkasplinecompressedanimation::reads_the_translation_with_the_identity_translation_as_default(Ptr, f32, u32, u32, u32, u32, u32)))
            .goes_by_address(&[0x00e3_3a30])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                let seen = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&seen);
                e.register_double(STATIC_OR_ANIMATED, move |e, a| {
                    sink.borrow_mut().push((a.to_vec(), load_vec(e, a[6])));
                    Ret::default()
                });
                let this = e.mem.alloc(0x80);
                e.mem.set_f32(this + 0x40, 2.0);
                let cursor = e.mem.alloc(4);
                let base = e.mem.alloc(0x10);
                let out = aligned(e, 0x10);
                e.mem.set_u32(cursor, base + 1);
                args![this, 0.5f32, 9u32, 0x1234_5601u32, 1u32, cursor, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_spline_compressed_animation_sample_scale() {
        Diff::new(entry!(
            0x00e3_3e90,
            vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_sample_scale(
                Ptr, f32, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00e3_3a30])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
            put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
            put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
            put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
            put_words(
                e,
                DEGREE_FUNCTIONS,
                &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
            );
            store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
            store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(STATIC_OR_ANIMATED, move |e, a| {
                sink.borrow_mut().push((a.to_vec(), load_vec(e, a[6])));
                Ret::default()
            });
            let this = e.mem.alloc(0x80);
            e.mem.set_f32(this + 0x40, 4.0);
            let cursor = e.mem.alloc(4);
            let base = e.mem.alloc(0x10);
            let out = aligned(e, 0x10);
            e.mem.set_u32(cursor, base + 2);
            args![this, 0.25f32, 3u32, 0x40u32, 2u32, cursor, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn stores_the_first_lane_or_zero() {
        Diff::new(entry!(
            0x00e3_3f10,
            vector_ops::hkasplinecompressedanimation::stores_the_first_lane_or_zero(
                Ptr, f32, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00e3_3a30])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
            put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
            put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
            put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
            put_words(
                e,
                DEGREE_FUNCTIONS,
                &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
            );
            store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
            store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(STATIC_OR_ANIMATED, move |e, a| {
                sink.borrow_mut().push((a.to_vec(), load_vec(e, a[6])));
                e.mem.set_u32(a[7], 0x7f80_0001);
                Ret::default()
            });
            let this = e.mem.alloc(0x80);
            e.mem.set_f32(this + 0x40, 2.0);
            let cursor = e.mem.alloc(4);
            let base = e.mem.alloc(0x10);
            let out = e.mem.alloc(4);
            e.mem.set_u32(cursor, base + 1);
            args![this, 0.5f32, 9u32, 0x11u32, 1u32, cursor, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn samples_the_transform_and_float_tracks_of_a_chunk() {
        Diff::new(entry!(0x00e3_3f90, vector_ops::hkasplinecompressedanimation::samples_the_transform_and_float_tracks_of_a_chunk(u32, f32, u32, u32, u32, u32, u32)))
            .goes_by_address(&[
                0x00e3_4720,
                0x00e3_3e10,
                0x00e3_3dc0,
                0x00e3_3e90,
                0x00e3_3f10,
            ])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                let _samples = record_samplers(e);
                e.register_double(BLOCK_AND_TIME, |e, a| {
                    e.mem.set_u32(a[3], 1);
                    e.mem.set_f32(a[4], 0.25);
                    e.mem.set_u8(a[5], 0x42);
                    Ret::default()
                });
                let this = e.mem.alloc(0x100);
                e.mem.set_u32(this + 0x34, 0x100);
                e.mem.set_u32(this + 0x10, 2);
                let data = aligned(e, 0x40);
                put_bytes(
                    e,
                    data + 2,
                    &[0x8d, 0x11, 0x22, 0x33, 0x00, 0x44, 0x55, 0x66, 0x13, 0x05],
                );
                let table = aligned(e, 0x20);
                e.mem.set_u32(table + 4, 0x50);
                let chunk = e.mem.alloc(0x30);
                e.mem.set_u32(chunk, this);
                e.mem.set_u32(chunk + 0xc, data);
                e.mem.set_u8(chunk + 0x14, 2);
                e.mem.set_u32(chunk + 0x18, table);
                e.mem.set_u8(chunk + 0x20, 4);
                let transforms = e.mem.alloc(0x60);
                let floats = e.mem.alloc(8);
                args![9u32, 0.5f32, 2u32, transforms, 2u32, floats, chunk].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_spline_compressed_animation_sample_partial_tracks() {
        Diff::new(entry!(0x00e3_40e0, vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_sample_partial_tracks(Ptr, f32, u32, u32, u32, u32, u32)))
            .goes_by_address(&[
                0x00e3_4720,
                0x00e3_3e10,
                0x00e3_3dc0,
                0x00e3_3e90,
                0x00e3_3f10,
            ])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                let _stream = profile_stream(e);
                install_block_doubles(e);
                let _samples = record_samplers(e);
                let (this, _data, headers) = partial_animation(e);
                e.register_double(PACKED_OFFSETS, move |_, a| Ret {
                    eax: if a[3] == 0x8000_0000 { headers } else { 0x5000 },
                    ..Ret::default()
                });
                let transforms = e.mem.alloc(0x60);
                let floats = e.mem.alloc(8);
                args![this, 1.5f32, 2u32, transforms, 2u32, floats, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_spline_compressed_animation_sample_individual_transform_tracks() {
        Diff::new(entry!(0x00e3_4310, vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_sample_individual_transform_tracks(Ptr, f32, u32, u32, u32)))
            .goes_by_address(&[0x00e3_4720, 0x00e3_3e10, 0x00e3_3dc0, 0x00e3_3e90])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                install_individual_block_doubles(e);
                let _samples = record_samplers(e);
                let this = individual_animation(e, 3, 0);
                let headers = e.mem.alloc(0x20);
                put_bytes(
                    e,
                    headers,
                    &[
                        0x01, 0x10, 0x20, 0x30, 0x8d, 0x11, 0x22, 0x33, 0x42, 0x01, 0x02, 0x03,
                    ],
                );
                e.register_double(PACKED_OFFSETS, move |_, a| Ret {
                    eax: if a[3] >= 0x7000_0000 {
                        a[3] - 0x7000_0000 + 0x100
                    } else {
                        headers + a[3]
                    },
                    ..Ret::default()
                });
                let indices = e.mem.alloc(0x10);
                for (i, number) in [1u16, 0xffff, 3, 0, 2].iter().enumerate() {
                    e.mem.set_u16(indices + 2 * i as u32, *number);
                }
                let out = e.mem.alloc(5 * 0x30);
                for word in 0..5 * 12 {
                    e.mem.set_u32(out + 4 * word, 0xaaaa_aaaa);
                }
                args![this, 1.5f32, indices, 5u32, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_spline_compressed_animation_sample_individual_float_tracks() {
        Diff::new(entry!(0x00e3_4490, vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_sample_individual_float_tracks(Ptr, f32, u32, u32, u32)))
            .goes_by_address(&[0x00e3_4720, 0x00e3_3f10])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                install_individual_block_doubles(e);
                let _samples = record_samplers(e);
                let this = individual_animation(e, 2, 3);
                let flags = e.mem.alloc(0x10);
                put_bytes(e, flags, &[0x13, 0x05, 0x07]);
                e.register_double(PACKED_OFFSETS, move |_, a| Ret {
                    eax: if a[3] >= 0x7000_0000 {
                        a[3] - 0x7000_0000 + 0x100
                    } else {
                        flags + (a[3] - 8)
                    },
                    ..Ret::default()
                });
                let indices = e.mem.alloc(0x10);
                for (i, number) in [2u16, 0xffff, 0, 5].iter().enumerate() {
                    e.mem.set_u16(indices + 2 * i as u32, *number);
                }
                let out = e.mem.alloc(0x10);
                for word in 0..4 {
                    e.mem.set_f32(out + 4 * word, 9.0);
                }
                args![this, 1.5f32, indices, 4u32, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copies_static_lanes_then_default_lanes() {
        Diff::new(entry!(
            0x00e3_46a0,
            vector_ops::hkasplinecompressedanimation::copies_static_lanes_then_default_lanes(
                u8, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
            put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
            put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
            put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
            put_words(
                e,
                DEGREE_FUNCTIONS,
                &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
            );
            store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
            store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

            let statics = aligned(e, 0x10);
            let defaults = aligned(e, 0x10);
            let out = aligned(e, 0x10);
            store_vec(e, statics, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, defaults, [5.0, 6.0, 7.0, 8.0]);
            store_vec(e, out, [9.0; 4]);
            args![0x05u32, statics, defaults, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_spline_compressed_animation_get_block_and_time() {
        Diff::new(entry!(0x00e3_4720, vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_get_block_and_time(Ptr, u32, f32, u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                let this = block_animation(e);
                let outs = e.mem.alloc(0x10);
                let (block, fraction, byte) = (outs, outs + 4, outs + 8);
                args![this, 9u32, 0.5f32, block, fraction, byte].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkppoweredchaindata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NEGATE_XYZ: u32 = 0x010c_4c00;
    const ZERO_VECTOR: u32 = 0x0126_83b0;

    fn install_router(e: &mut Engine) -> (u32, Log) {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            frees.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (allocator, log)
    }
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0210;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn adding_a_link_grows_the_array_only_when_it_is_full() {
        Diff::new(entry!(
            0x00e3_b850,
            vector_ops::hkppoweredchaindata::adding_a_link_grows_the_array_only_when_it_is_full(
                Ptr, u32, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for page in [
                0x0101_8000,
                0x010d_0000,
                0x0101_e000,
                0x0126_8000,
                0x010c_4000,
            ] {
                e.map(page, 0x1000);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            for lane in 0..3 {
                e.mem.set_u32(NEGATE_XYZ + 4 * lane, 0x8000_0000);
            }

            e.register_double(ARRAY_RESERVE_MORE, |e, a| {
                let storage = e.mem.alloc(0x50 * 4);
                e.mem.set_u32(a[1], storage);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            e.register_double(ADD_REFERENCE, |_, _| Ret::default());
            let (_allocator, _) = install_router(e);
            for (lane, value) in [7.0f32, 8.0, 9.0, 10.0].into_iter().enumerate() {
                e.mem.set_f32(ZERO_VECTOR + 4 * lane as u32, value);
            }
            let this = e.mem.alloc(0x40);
            let (a, b, c) = (e.mem.alloc(0x10), e.mem.alloc(0x10), e.mem.alloc(0x10));
            store_vec(e, a, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, b, [5.0, 6.0, 7.0, 8.0]);
            store_vec(e, c, [9.0, 10.0, 11.0, 12.0]);
            args![this, a, b, c, 0xa1u32, 0xa2u32, 0xa3u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_builds_the_grown_bounds {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn set_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }
    #[test]
    fn builds_the_grown_bounds() {
        Diff::new(entry!(
            0x00e3_c270,
            vector_ops::support_113_builds_the_grown_bounds::builds_the_grown_bounds(
                Ptr, Ptr, f32, Ptr
            )
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(0x0104_da48, 0x7f7f_ffeeu32);
            e.set_global(0x0104_e148, 0xff7f_ffeeu32);
            e.set_global(0x0101_1d78, 0u32);

            let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
            let calls = Rc::clone(&log);
            e.register_double(0x00c7_f640, move |e, a| {
                calls.borrow_mut().push(a.to_vec());
                for lane in 0..4 {
                    let word = e.mem.u32(a[2] + 4 * lane);
                    e.mem.set_u32(a[0] + 4 * lane, word);
                }
                Ret::default()
            });
            let this = e.mem.alloc(0x50);
            let points = e.mem.alloc(0x30);
            set_vec(e, points, [1.0, 2.0, 3.0, 0.0]);
            set_vec(e, points + 0x10, [-1.0, 5.0, 0.0, 0.0]);
            set_vec(e, points + 0x20, [4.0, -2.0, 2.0, 0.0]);
            e.mem.set_u32(this + 0x18, points);
            e.mem.set_u32(this + 0x1c, 3);
            e.mem.set_f32(this + 0x3c, 0.5);
            let bounds = e.mem.alloc(0x20);
            args![this, 0x7000u32, 0.25f32, bounds].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_vector_is_copied_to_offset_0xe0 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    const CALC_AABB: u32 = 0x00d2_6230;
    const HALF_VECTOR: u32 = 0x010c_71d0;
    type BoxCalls = Rc<RefCell<Vec<(Vec<u32>, Vec4, Vec4)>>>;
    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }
    #[test]
    fn vector_is_copied_to_offset_0xe0() {
        Diff::new(entry!(0x00e3_c9e0, vector_ops::support_113_vector_is_copied_to_offset_0xe0::vector_is_copied_to_offset_0xe0(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let this = e.mem.alloc(0x100);
                let source = e.mem.alloc(16);
                store_vec(e, source, [1.0, f32::from_bits(0x7f80_0001), 3.0, 4.0]);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn aabb_call_gets_centre_and_extent() {
        Diff::new(entry!(0x00e3_d380, vector_ops::support_113_vector_is_copied_to_offset_0xe0::aabb_call_gets_centre_and_extent(Ptr, u32, f32, u32)))
            .goes_by_address(&[0x00d2_6230])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                store_vec(e, HALF_VECTOR, [0.5; 4]);
                let this = e.mem.alloc(0x100);
                store_vec(e, this + 0xa0, [1.0, 1.0, 1.0, 1.0]);
                store_vec(e, this + 0xb0, [3.0, 5.0, 7.0, 9.0]);
                let seen: BoxCalls = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(CALC_AABB, move |e, a| {
                    log.borrow_mut()
                        .push((a.to_vec(), load_vec(e, a[1]), load_vec(e, a[2])));
                    Ret::default()
                });
                args![this, 0x77u32, 1.5f32, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_113_identity_rotation_only_translates_the_position {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const ROTATION_CONSTANT: u32 = 0x010c_71e0;
    fn element_array(e: &mut Engine, stride: i32, total: i32, elements: u32) -> u32 {
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x30 * elements);
        for index in 0..elements {
            let at = array + 0x30 * index;
            store_vec(e, at, [index as f32, 2.0, 3.0, 4.0]);
            store_vec(e, at + 0x10, [0.0, 0.0, index as f32, 1.0]);
            store_vec(e, at + 0x20, [2.0; 4]);
        }
        e.mem.set_i32(this + 0x10, stride);
        e.mem.set_i32(this + 0x2c, total);
        e.mem.set_u32(this + 0x28, array);
        this
    }
    fn mul_double(e: &mut Engine) -> MulCalls {
        let seen: MulCalls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            log.borrow_mut().push((a.to_vec(), load_vec(e, a[2])));
            store_vec(e, a[0], [7.0, 7.0, 7.0, 7.0]);
            Ret::default()
        });
        seen
    }
    fn transform(e: &mut Engine, rotation: Vec4) -> u32 {
        let transform = e.mem.alloc(0x30);
        store_vec(e, transform, [10.0, 20.0, 30.0, 40.0]);
        store_vec(e, transform + 0x10, rotation);
        store_vec(e, transform + 0x20, [3.0, 4.0, 5.0, 6.0]);
        transform
    }
    type MulCalls = Rc<RefCell<Vec<(Vec<u32>, Vec4)>>>;
    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    const BASE_ANIMATION_COPY: u32 = 0x00e2_f500;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn allocator(e: &mut Engine, granted: [i32; 2]) -> AllocatorLog {
        let log: AllocatorLog = Rc::new(RefCell::new(Vec::new()));
        e.mem.set_u32(0x0126_0010, 0x0126_0100);
        e.mem.set_u32(0x0126_0100, 0x0126_0200);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });
        e.put_vtable(0x0126_0200, &[0, 0, 0, 0x0ff0_0001, 0x0ff0_0002]);
        let allocations = Rc::new(RefCell::new(0usize));
        let seen = Rc::clone(&log);
        e.register_double(0x0ff0_0001, move |e, a| {
            let mut count = allocations.borrow_mut();
            let asked = e.mem.i32(a[1]);
            seen.borrow_mut().push((0xc, vec![asked as u32]));
            e.mem.set_i32(a[1], granted[(*count).min(1)]);
            *count += 1;
            Ret {
                eax: e.mem.alloc(asked as u32 + 64),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(0x0ff0_0002, move |_, a| {
            seen.borrow_mut().push((0x10, a[1..].to_vec()));
            Ret::default()
        });
        log
    }
    fn source(e: &mut Engine, floats: &[u32]) -> u32 {
        let source = e.mem.alloc(0x40);
        let elements = e.mem.alloc(0x60);
        for index in 0..2u32 {
            for row in 0..3u32 {
                let value = (index * 3 + row) as f32;
                store_vec(e, elements + 0x30 * index + 16 * row, [value; 4]);
            }
        }
        let data = e.mem.alloc(4 * floats.len() as u32 + 4);
        for (index, bits) in floats.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *bits);
        }
        e.mem.set_u32(source + 0x28, elements);
        e.mem.set_u32(source + 0x2c, 2);
        e.mem.set_u32(source + 0x34, data);
        e.mem.set_u32(source + 0x38, floats.len() as u32);
        source
    }
    type AllocatorLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn identity_rotation_only_translates_the_position() {
        Diff::new(entry!(0x00e4_01d0, vector_ops::support_113_identity_rotation_only_translates_the_position::identity_rotation_only_translates_the_position(Ptr, i32, u32)))
            .goes_by_address(&[0x00c6_6320])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                store_vec(e, ROTATION_CONSTANT, [-0.5; 4]);
                let _seen = mul_double(e);
                let this = element_array(e, 2, 6, 6);
                let transform = transform(e, [0.0, 0.0, 0.0, 1.0]);
                args![this, 1i32, transform].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copy_constructor_allocates_and_copies_both_arrays() {
        Diff::new(entry!(0x00e4_02e0, vector_ops::support_113_identity_rotation_only_translates_the_position::copy_constructor_allocates_and_copies_both_arrays(Ptr, u32) -> u32))
            .goes_by_address(&[0x00c8_5750])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let _log = allocator(e, [0x70, 32]);
                let base: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
                let seen = Rc::clone(&base);
                e.register_double(BASE_ANIMATION_COPY, move |_, a| {
                    seen.borrow_mut().push(a.to_vec());
                    Ret::default()
                });
                let floats: Vec<u32> = (0..6).map(|index| (index as f32).to_bits()).collect();
                let source = source(e, &floats);
                let this = e.mem.alloc(0x40);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_116_constructor_merges_the_boxes_of_the_listed_objects {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const BUILD_FROM_AABB: u32 = 0x00e5_d040;
    type BuildCalls = Rc<RefCell<Vec<(Vec<u32>, [f32; 8], u32)>>>;
    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }
    fn resolver(e: &mut Engine) -> (u32, Calls) {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        let current = Rc::new(RefCell::new(0u32));
        let remember = Rc::clone(&current);
        e.put_vtable(0x0126_0000, &[0, 0, 0, 0, 0, 0x0ff0_0014]);
        e.put_vtable(0x0126_0100, &[0, 0, 0, 0, 0, 0, 0, 0x0ff0_001c]);
        let query = e.mem.alloc(8);
        e.mem.set_u32(query, 0x0126_0100);
        e.register_double(0x0ff0_0014, move |_, a| {
            *remember.borrow_mut() = a[1];
            log.borrow_mut().push((0x14, a.to_vec()));
            Ret {
                eax: query,
                ..Ret::default()
            }
        });
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_001c, move |e, a| {
            log.borrow_mut().push((0x1c, a.to_vec()));
            let item = *current.borrow() as f32;
            store_vec(e, a[3], [item - 1.0; 4]);
            store_vec(e, a[3] + 0x10, [item + 1.0; 4]);
            Ret::default()
        });
        let resolver = e.mem.alloc(8);
        e.mem.set_u32(resolver, 0x0126_0000);
        (resolver, calls)
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    const AABB_MAXIMUM: u32 = 0x010e_a628;
    const AABB_MINIMUM: u32 = 0x010e_c1b0;
    type FixedCalls = Rc<RefCell<Vec<(Vec<u32>, Vec4, Vec4, u32)>>>;
    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }
    fn mesh_owner(e: &mut Engine, with_user_data: bool) -> u32 {
        let this = e.mem.alloc(0x50);
        let mesh = e.mem.alloc(0x40);
        let vertices = e.mem.alloc(0x80);
        for vertex in 0..8u32 {
            store_vec(e, vertices + 16 * vertex, [vertex as f32; 4]);
        }
        let records = e.mem.alloc(0x20);
        for (index, value) in [0u16, 1, 2, 3, 4, 5, 6, 7].iter().enumerate() {
            e.mem.set_u16(records + 2 * index as u32, *value);
        }
        put_u32s(
            e,
            mesh,
            &[
                (0, vertices),
                (4, 16),
                (0xc, records),
                (0x14, 8),
                (0x18, 1),
                (0x34, 1),
            ],
        );
        let user_data = e.mem.alloc(16);
        e.mem.set_u16(user_data + 4, 0x4242);
        e.mem.set_u32(this + 0x24, mesh);
        if with_user_data {
            e.mem.set_u32(this + 0x30, user_data);
            e.mem.set_u32(this + 0x34, 1);
        }
        store_vec(e, this + 0x10, [2.0; 4]);
        e.mem.set_u8(this + 0x3c, 9);
        e.mem.set_f32(this + 0x40, 0.5);
        this
    }
    #[test]
    fn constructor_merges_the_boxes_of_the_listed_objects() {
        Diff::new(entry!(0x00e4_85d0, vector_ops::support_116_constructor_merges_the_boxes_of_the_listed_objects::constructor_merges_the_boxes_of_the_listed_objects(Ptr, u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let (resolver, _calls) = resolver(e);
                let built: BuildCalls = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&built);
                e.register_double(BUILD_FROM_AABB, move |e, a| {
                    let mut lanes = [0.0; 8];
                    for (lane, value) in lanes.iter_mut().enumerate() {
                        *value = e.mem.f32(a[1] + 4 * lane as u32);
                    }
                    log.borrow_mut()
                        .push((a.to_vec(), lanes, e.mem.u32(a[2] + 0x10)));
                    Ret::default()
                });
                let this = e.mem.alloc(0x40);
                let data = e.mem.alloc(16);
                for (index, item) in [10u32, 30, 20].iter().enumerate() {
                    e.mem.set_u32(data + 4 * index as u32, *item);
                }
                let list = e.mem.alloc(8);
                put_u32s(e, list, &[(0, data), (4, 3)]);
                args![this, 0x55u32, resolver, list].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn second_constructor_passes_the_fixed_aabb() {
        Diff::new(entry!(0x00e4_87a0, vector_ops::support_116_constructor_merges_the_boxes_of_the_listed_objects::second_constructor_passes_the_fixed_aabb(Ptr, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                e.mem.set_f32(AABB_MINIMUM, -5.0);
                e.mem.set_f32(AABB_MAXIMUM, 5.0);
                let seen: FixedCalls = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(BUILD_FROM_AABB, move |e, a| {
                    log.borrow_mut().push((
                        a.to_vec(),
                        load_vec(e, a[1]),
                        load_vec(e, a[1] + 0x10),
                        e.mem.u32(a[2] + 0x14),
                    ));
                    Ret::default()
                });
                let this = e.mem.alloc(0x40);
                args![this, 0x66u32, 0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_triangle_answers_the_buffer() {
        Diff::new(entry!(0x00e4_8cb0, vector_ops::support_116_constructor_merges_the_boxes_of_the_listed_objects::the_triangle_answers_the_buffer(Ptr, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let this = mesh_owner(e, true);
                let out = e.mem.alloc(0x80);

                args![this, 1u32, out].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_116_item_tail_call_picks_the_first_item_or_the_extra_one {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn owner(e: &mut Engine) -> u32 {
        let owner = e.mem.alloc(0x40);
        let numbers = e.mem.alloc(8);
        put_u32s(e, numbers, &[(0, 0), (4, 4)]);
        let words = e.mem.alloc(0x40);

        put_u32s(e, words, &[(0, 2), (4, 5), (8, 6), (0xc, 0b10101)]);

        put_u32s(e, words, &[(0x10, 1), (0x14, 7), (0x18, 0b111)]);
        let extra = e.mem.alloc(16);
        put_u32s(e, extra, &[(0, 8), (4, 9)]);
        put_u32s(
            e,
            owner,
            &[
                (8, words),
                (0x14, numbers),
                (0x18, 2),
                (0x20, extra),
                (0x24, 2),
            ],
        );
        owner
    }
    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }
    fn source_object(e: &mut Engine) -> (u32, Calls) {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_0014, move |e, a| {
            log.borrow_mut().push((0x14, a.to_vec()));
            let triangle = e.mem.alloc(0x60);
            for vertex in 0..3u32 {
                store_vec(
                    e,
                    triangle + 0x20 + 16 * vertex,
                    [(a[1] * 10 + vertex) as f32; 4],
                );
            }
            Ret {
                eax: triangle,
                ..Ret::default()
            }
        });
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_0010, move |_, a| {
            log.borrow_mut().push((0x10, a.to_vec()));
            Ret {
                eax: a[1] + 100,
                ..Ret::default()
            }
        });
        e.put_vtable(0x0126_0400, &[0, 0, 0, 0, 0x0ff0_0010, 0x0ff0_0014]);
        let source = e.mem.alloc(0x40);
        e.mem.set_u32(source + 0x10, 0x0126_0400);
        (source, calls)
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    const BOX_MAXIMUM_START: u32 = 0x0104_e148;
    const BOX_MINIMUM_START: u32 = 0x0104_da48;
    const LANE_THREE: u32 = 0x0101_1d78;
    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }
    #[test]
    fn item_tail_call_picks_the_first_item_or_the_extra_one() {
        Diff::new(entry!(0x00e4_9290, vector_ops::support_116_item_tail_call_picks_the_first_item_or_the_extra_one::item_tail_call_picks_the_first_item_or_the_extra_one(Ptr, u32) -> u32))
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let (source, _calls) = source_object(e);
                let owner = owner(e);
                let this = e.mem.alloc(0x40);
                put_u32s(e, this, &[(8, owner), (0xc, source)]);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn iterator_boxes_are_merged_into_the_output() {
        Diff::new(entry!(0x00e4_92d0, vector_ops::support_116_item_tail_call_picks_the_first_item_or_the_extra_one::iterator_boxes_are_merged_into_the_output(Ptr, u32, f32, u32)))
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
                e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
                e.mem.set_f32(LANE_THREE, 4.0);

                let calls = record(e, &[]);
                let log = Rc::clone(&calls);
                e.register_double(0x0ff0_0008, move |_, _| Ret {
                    eax: 3,
                    ..Ret::default()
                });
                e.register_double(0x0ff0_000c, move |_, a| Ret {
                    eax: if a[1] == 3 { 5 } else { u32::MAX },
                    ..Ret::default()
                });
                let query = e.mem.alloc(8);
                e.put_vtable(0x0126_0500, &[0, 0, 0, 0, 0, 0, 0, 0x0ff0_001c]);
                e.mem.set_u32(query, 0x0126_0500);
                e.register_double(0x0ff0_0014, move |_, a| Ret {
                    eax: if a[1] == 3 { query } else { query + 4 },
                    ..Ret::default()
                });
                e.mem.set_u32(query + 4, 0x0126_0500);
                e.register_double(0x0ff0_001c, move |e, a| {
                    log.borrow_mut().push((0x1c, a.to_vec()));
                    let base = if a[0] == query { 10.0 } else { 20.0 };
                    store_vec(e, a[3], [base, base, base, 0.0]);
                    store_vec(e, a[3] + 0x10, [base + 5.0, base + 5.0, base + 5.0, 0.0]);
                    Ret::default()
                });
                e.put_vtable(
                    0x0126_0600,
                    &[0, 0, 0x0ff0_0008, 0x0ff0_000c, 0, 0x0ff0_0014],
                );
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x10, 0x0126_0600);
                let out = e.mem.alloc(0x20);
                args![this, 0x77u32, 2.0f32, out].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_116_heights_are_quantised_to_16_bits_by_truncation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RANGE_DIVISOR: u32 = 0x0102_17d0;
    const RANGE_MAXIMUM_START: u32 = 0x0104_e148;
    const RANGE_MINIMUM_START: u32 = 0x0104_da48;
    const RESERVE: u32 = 0x00c9_08c0;
    fn height_source(e: &mut Engine, width: u32, heights: &[f64]) -> u32 {
        let table: Vec<f64> = heights.to_vec();
        e.register_double(0x0ff0_0034, move |_, a| Ret {
            st0: table[(a[2] * width + a[1]) as usize],
            ..Ret::default()
        });
        e.register_double(0x0ff0_0038, |e, a| {
            e.mem.set_u8(a[1], 0x5a);
            Ret::default()
        });
        let mut slots = [0u32; 15];
        slots[13] = 0x0ff0_0034;
        slots[14] = 0x0ff0_0038;
        e.put_vtable(0x0126_0800, &slots);
        let source = e.mem.alloc(0x80);
        let height = heights.len() as u32 / width.max(1);
        put_u32s(
            e,
            source,
            &[
                (0, 0x0126_0800),
                (0x10, width),
                (0x14, height),
                (0x18, 0.25f32.to_bits()),
            ],
        );
        for row in 0..4u32 {
            store_vec(e, source + 0x20 + 16 * row, [row as f32 + 1.0; 4]);
        }
        source
    }
    fn reserve_double(e: &mut Engine) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(RESERVE, move |e, a| {
            log.borrow_mut().push((RESERVE, a.to_vec()));
            let data = e.mem.alloc(2 * a[2] + 8);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        calls
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;
    fn allocator(e: &mut Engine, granted: i32) -> Calls {
        let calls = record(e, &[0x0ff0_0010]);
        e.mem.set_u32(0x0126_0010, 0x0126_0100);
        e.mem.set_u32(0x0126_0100, 0x0126_0200);
        e.put_vtable(0x0126_0200, &[0, 0, 0, 0x0ff0_000c, 0x0ff0_0010]);
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_000c, move |e, a| {
            let asked = e.mem.i32(a[1]);
            log.borrow_mut().push((0xc, vec![asked as u32]));
            e.mem.set_i32(a[1], granted);
            Ret {
                eax: e.mem.alloc(asked as u32 + 64),
                ..Ret::default()
            }
        });
        calls
    }
    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }
    #[test]
    fn heights_are_quantised_to_16_bits_by_truncation() {
        Diff::new(entry!(0x00e4_99d0, vector_ops::support_116_heights_are_quantised_to_16_bits_by_truncation::heights_are_quantised_to_16_bits_by_truncation(Ptr, u32) -> u32))
            .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
                e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
                e.mem.set_f64(RANGE_DIVISOR, 65535.0);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let _reserved = reserve_double(e);
                let source = height_source(e, 2, &[-10.0, -9.5, 0.0, 65525.0]);
                let this = e.mem.alloc(0x80);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn array_constructor_copies_the_pointers_and_references_them() {
        Diff::new(entry!(0x00e4_9e50, vector_ops::support_116_heights_are_quantised_to_16_bits_by_truncation::array_constructor_copies_the_pointers_and_references_them(Ptr, u32) -> u32))
            .goes_by_address(&[0x00c8_5750])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
                e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
                e.mem.set_f64(RANGE_DIVISOR, 65535.0);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let _calls = allocator(e, 12);
                let _refs = record(e, &[BASE_CONSTRUCTOR, ADD_REFERENCE]);
                let source = e.mem.alloc(8);
                let data = e.mem.alloc(8);
                put_u32s(e, data, &[(0, 0x1000), (4, 0x2000)]);
                put_u32s(e, source, &[(0, data), (4, 2)]);
                let this = e.mem.alloc(0x40);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod constraint_step {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    const X87_SQRT: u32 = 0x00ec_6040;
    const EXE_WORDS: [(u32, &[u32]); 10] = [
        (0x0101_1588, &[0, 0x3fe0_0000]),
        (0x0101_2060, &[0, 0]),
        (0x0101_2070, &[0, 0x3ff0_0000]),
        (0x0101_41cc, &[0x38d1_b717]),
        (0x0103_2980, &[0xe000_0000, 0x3f1a_36e2]),
        (0x0102_90b0, &[0, 0x3fd0_0000]),
        (0x010c_9300, &[0, 0x3e80_0000]),
        (0x0104_da4c, &[0x3400_0000]),
        (0x0105_6528, &[0x3f8c_cccd]),
        (0x010e_c9e8, &[0xbf8c_cccd]),
    ];
    #[test]
    fn advance_constraint() {
        Diff::new(entry!(
            0x00e5_9700,
            vector_ops::constraint_step::advance_constraint(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .goes_by_address(&[X87_SQRT])
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            e.map(0x0100_0000, 0x0030_0000);
            for (address, words) in EXE_WORDS {
                for (index, word) in words.iter().enumerate() {
                    e.mem.set_u32(address + 4 * index as u32, *word);
                }
            }
            e.register_double(X87_SQRT, |_, a| Ret {
                st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
                ..Ret::default()
            });

            let table = e.mem.alloc(0x50);
            let state = e.mem.alloc(0xb0);
            let out = e.mem.alloc(0x30);

            let (x, y, scale) = match c.word(0) {
                0 => (0.25, 0., 1.),
                1 => (2., 1., 1.),
                2 => (0.8, 0.9, 1.),
                3 => (-1., 1., 0.1),
                _ => (1., 0., 1.),
            };
            for i in 0..16u16 {
                e.mem
                    .set_f32(table + 4 * u32::from(i), 0.3 + 0.07 * f32::from(i) * scale);
            }
            e.mem.set_f32(table + 64, 1.5 * scale);
            e.mem.set_f32(table + 68, 0.75 * scale);
            for (off, value) in [
                (0x94, x),
                (0x90, y),
                (0x84, 1.),
                (0x80, 1.),
                (0x8c, 2.),
                (0x88, 0.5),
                (0x7c, 1.),
                (0x74, 1.),
                (0x60, 0.25),
                (0x68, 0.5),
                (0x98, 3.),
            ] {
                e.mem.set_f32(state + off, value);
            }
            args![table, state, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_116_frames_follow_the_flag_and_the_signed_offset {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vector_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const ADD_BODY: u32 = 0x00dd_04d0;
    const COMBINE_VECTORS: u32 = 0x00c7_4ac0;
    const PASS_VECTORS: u32 = 0x00d5_3d30;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    fn body(e: &mut Engine, framed: bool, offset: i8) -> u32 {
        let body = e.mem.alloc(0x40);
        if framed {
            e.mem.set_u8(body + 0x28, 1);
            e.mem.set_i8(body + 0x20, offset);
        }
        body
    }
    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |e, a| {
                log.borrow_mut().push((address, a.to_vec()));

                if address == SET_TRANSFORMED_INVERSE_POS || address == COMBINE_VECTORS {
                    store_vec(e, a[0], [a[1] as f32, 0.0, 0.0, 0.0]);
                }
                Ret::default()
            });
        }
        calls
    }
    fn world(e: &mut Engine, bodies: &[u32]) -> u32 {
        let world = e.mem.alloc(0x50);
        let list = e.mem.alloc(4 * bodies.len() as u32 + 4);
        for (index, body) in bodies.iter().enumerate() {
            e.mem.set_u32(list + 4 * index as u32, *body);
        }
        e.mem.set_u32(world + 0x38, list);
        e.mem.set_u32(world + 0x3c, bodies.len() as u32);
        e.mem.set_u32(world + 0xc, 0x5555);
        world
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    const PASS_VECTORS_AND_OBJECTS: u32 = 0x00e3_b850;
    #[test]
    fn frames_follow_the_flag_and_the_signed_offset() {
        Diff::new(entry!(0x00e5_b3a0, vector_ops::support_116_frames_follow_the_flag_and_the_signed_offset::frames_follow_the_flag_and_the_signed_offset(u32, u32, u32)))
            .goes_by_address(&[0x00c7_f690, 0x00dd_04d0])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let _calls = record(e, &[SET_TRANSFORMED_INVERSE_POS, PASS_VECTORS, ADD_BODY]);
                let last = body(e, true, 8);
                let other = body(e, false, 0);
                let world = world(e, &[0x1111, last]);
                args![world, other, 0x4000u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_extended_version_also_combines_the_frames() {
        Diff::new(entry!(0x00e5_b440, vector_ops::support_116_frames_follow_the_flag_and_the_signed_offset::the_extended_version_also_combines_the_frames(u32, u32, u32, u32, u32, u32)))
            .goes_by_address(&[0x00c7_f690, 0x00e3_b850, 0x00dd_04d0])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let _calls = record(
                    e,
                    &[
                        SET_TRANSFORMED_INVERSE_POS,
                        COMBINE_VECTORS,
                        PASS_VECTORS_AND_OBJECTS,
                        ADD_BODY,
                    ],
                );
                let last = body(e, true, 0);
                let other = body(e, true, 4);
                let world = world(e, &[last]);
                args![world, other, 0x4000u32, 0xa1u32, 0xa2u32, 0xa3u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_116_gives_inverse_edge_lengths_and_the_normal_length {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{vector_ops, HAVOK};
    type Vec4 = [f32; 4];
    const HALVES: u32 = 0x010c_71d0;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREES: u32 = 0x010c_71c0;
    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }
    fn with_constants(e: &mut Engine) {
        e.map(0x010c_4000, 0x4000);
        e.map(0x0102_2000, 0x1000);
        e.map(0x0101_1000, 0x1000);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(THREES + 4 * lane, 3.0);
            e.mem.set_f32(HALVES + 4 * lane, 0.5);
        }
        e.mem.set_f64(0x0102_29b8, 1.0 / 2_147_483_648.0);
    }
    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }
    #[test]
    fn gives_inverse_edge_lengths_and_the_normal_length() {
        Diff::new(entry!(0x00e6_1e70, vector_ops::support_116_gives_inverse_edge_lengths_and_the_normal_length::gives_inverse_edge_lengths_and_the_normal_length(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                with_constants(e);
                let at = alloc_ptr(e, 0x30);
                for (index, point) in [[0.0f32, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 4.0, 0.0]]
                    .iter()
                    .enumerate()
                {
                    store_vec4(
                        e,
                        at.addr() + 0x10 * index as u32,
                        [point[0], point[1], point[2], 0.0],
                    );
                }
                let out = alloc_ptr(e, 0x20);
                args![at, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
