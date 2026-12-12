//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkaskeletonmapperutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::skeleton_map_ops;
    const BONE_POINTS: u32 = 0x00ce_5560;
    const CHAIN_TOLERANCE: u32 = 0x0107_18c0;
    pub(crate) const CONJUGATE_MASK: u32 = 0x010c_4c00;
    const FLOAT_ONE: u32 = 0x0101_2068;
    pub(crate) const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
    pub(crate) const ROTATION_BIAS: u32 = 0x010c_71e0;
    pub(crate) const XYZ_MASK: u32 = 0x010c_4c10;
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
    pub(crate) const ONES: u32 = 0x010c_7170;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const CAPACITY_BITS: u32 = 0x3fff_ffff;
    const CHAIN_MAPPING_COPY: u32 = 0x00ce_4a50;
    const FIND_BONE_WITH_NAME: u32 = 0x00cd_d390;
    const GET_BONE_CHAIN: u32 = 0x00cd_e3d0;
    const LOCAL_POSE_TO_MODEL_POSE: u32 = 0x00cd_dcf0;
    const MAPPING_IS_VALID: u32 = 0x00ce_50e0;
    const NEAREST_START: u32 = 0x0101_7130;
    const NOT_OWNED: u32 = 0x8000_0000;
    const PARAMS_DESTRUCT: u32 = 0x00c7_c2b0;
    pub(crate) const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const QUATERNION_SET_MUL_2: u32 = 0x00c7_4ac0;
    const QUATERNION_SET_MUL_3: u32 = 0x00c7_4b70;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const REPORT_BUILDER_BONE: u32 = 0x00cc_05a0;
    const REPORT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;
    const REPORT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;
    const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;
    const REPORT_SINK: u32 = 0x0126_8360;
    const ROTATION_BETWEEN: u32 = 0x00cd_9d10;
    const BEGIN_SLOT: u32 = 0x0900_00d0;
    const DEALLOCATE: u32 = 0x0900_00f0;
    const END_SLOT: u32 = 0x0900_00e0;
    const SINK_SLOT: u32 = 0x0900_00c0;
    fn bone_name(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(16);
        e.mem.set_cstr(at, text);
        at
    }
    fn grow(e: &mut Engine, array: u32, capacity: u32, size: u32) {
        let data = e.mem.alloc(capacity * size);
        let old = e.mem.u32(array);
        for byte in 0..e.mem.u32(array + 4) * size {
            let value = e.mem.u8(old + byte);
            e.mem.set_u8(data + byte, value);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    fn install_quaternion_doubles(e: &mut Engine) {
        e.register_double(QUATERNION_SET_MUL, |e, a| {
            let left = load_vec(e, a[1]);
            store_vec(e, a[0], left);
            Ret::default()
        });
        e.register_double(QUATERNION_SET_MUL_2, |e, a| {
            let left = load_vec(e, a[1]);
            store_vec(e, a[0], left);
            Ret::default()
        });
    }
    fn install_validity(e: &mut Engine, valid: bool) {
        if valid {
            e.register_double(MAPPING_IS_VALID, |e, a| {
                e.mem.set_u8(a[1], 1);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
        } else {
            e.register_double(MAPPING_IS_VALID, |e, a| {
                e.mem.set_u8(a[1], 0);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
        }
    }
    fn mapper_output(e: &mut Engine) -> u32 {
        let at = e.mem.alloc(0x68);
        for list in [8, 0x14, 0x20] {
            e.mem.set_u32(at + list + 8, NOT_OWNED);
        }
        at
    }
    fn mapper_params(e: &mut Engine, skeleton_a: u32, skeleton_b: u32, mode: u32) -> u32 {
        let at = e.mem.alloc(0x54);
        e.mem.set_u32(at, skeleton_a);
        e.mem.set_u32(at + 4, skeleton_b);
        e.mem.set_f32(at + 0xc, 0.1);
        e.mem.set_f32(at + 0x10, 1.0);
        for list in [0x14, 0x20, 0x2c] {
            e.mem.set_u32(at + list + 8, NOT_OWNED);
        }
        e.mem.set_u32(at + 0x3c, mode);
        at
    }
    fn name_list(e: &mut Engine, params: u32, list: u32, names: &[u32]) {
        let data = e.mem.alloc(4 * names.len() as u32);
        for (index, name) in names.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *name);
        }
        let count = names.len() as u32 / 2;
        e.mem.set_u32(params + list, data);
        e.mem.set_u32(params + list + 4, count);
        e.mem.set_u32(params + list + 8, count);
    }
    fn skeleton(e: &mut Engine, parents: &[i16], names: &[u32], positions: &[Vec4]) -> u32 {
        let count = parents.len() as u32;
        let at = e.mem.alloc(0x30);
        let parent_list = e.mem.alloc(2 * count);
        let records = e.mem.alloc(8 * count);
        let pose = e.mem.alloc(0x30 * count);
        for bone in 0..count {
            let index = bone as usize;
            e.mem.set_i16(parent_list + 2 * bone, parents[index]);
            e.mem.set_u32(records + 8 * bone, names[index]);
            store_vec(e, pose + 0x30 * bone, positions[index]);
            store_vec(e, pose + 0x30 * bone + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, pose + 0x30 * bone + 0x20, [1.0; 4]);
        }
        e.mem.set_u32(at + 0xc, parent_list);
        e.mem.set_u32(at + 0x18, records);
        e.mem.set_u32(at + 0x1c, count);
        e.mem.set_u32(at + 0x24, pose);
        at
    }
    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn scale_mapping_by_bone_length() {
        Diff::new(entry!(
            0x00ce_55d0,
            skeleton_map_ops::hkaskeletonmapperutils::scale_mapping_by_bone_length(
                Ptr, u32, Ptr, u32, Ptr, u32, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_vec(e, ONES, [1.0; 4]);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_u32(CHAIN_TOLERANCE, 0x3727_c5ac);
            e.register_double(BONE_POINTS, |e, a| {
                let first = load_vec(e, a[0]);
                let second = load_vec(e, a[0] + 0x10);
                store_vec(e, a[2], first);
                store_vec(e, a[3], second);
                Ret::default()
            });
            let params = e.mem.alloc(0x14);
            e.mem.set_f32(params + 0xc, 2.0);
            e.mem.set_f32(params + 0x10, 4.0);
            let bones_a = e.mem.alloc(0x100);
            let bones_b = e.mem.alloc(0x100);
            let out_a = e.mem.alloc(0x30);
            let out_b = e.mem.alloc(0x30);

            store_vec(e, bones_a, [1.0, 2.0, 3.0, 0.0]);
            store_vec(e, bones_a + 0x10, [4.0, 6.0, 3.0, 0.0]);
            store_vec(e, bones_b, [0.0; 4]);
            store_vec(e, bones_b + 0x10, [0.0, 0.0, 10.0, 0.0]);
            e.mem.set_u32(params, 0);

            args![params, 0x1111u32, bones_a, 7u32, bones_b, 9u32, out_a, out_b].to_vec()
        })
        .goes_by_address(&[0x00ce_5560])
        .run()
        .assert_same();
    }

    #[test]
    fn hka_skeleton_mapper_utils_create_mapping() {
        Diff::new(entry!(
            0x00ce_61c0,
            skeleton_map_ops::hkaskeletonmapperutils::hka_skeleton_mapper_utils_create_mapping(
                Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_vec(e, ONES, [1.0; 4]);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_u32(CHAIN_TOLERANCE, 0x3727_c5ac);
            install_validity(e, true);
            install_quaternion_doubles(e);
            e.mem.set_f32(NEAREST_START, 100_000.0);
            for address in [
                SINK_SLOT,
                BEGIN_SLOT,
                END_SLOT,
                DEALLOCATE,
                REPORT_BUILDER_CONSTRUCT,
                REPORT_BUILDER_DESTRUCT,
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                PARAMS_DESTRUCT,
                ROTATION_BETWEEN,
                QUATERNION_SET_MUL_3,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            for address in [REPORT_BUILDER_TEXT, REPORT_BUILDER_BONE] {
                e.register_double(address, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
            }
            let vtable = e.mem.alloc(0x24);
            e.mem.set_u32(vtable + 0xc, SINK_SLOT);
            e.mem.set_u32(vtable + 0x1c, BEGIN_SLOT);
            e.mem.set_u32(vtable + 0x20, END_SLOT);
            let sink = e.mem.alloc(0x10);
            e.mem.set_u32(sink, vtable);
            e.mem.set_u32(REPORT_SINK, sink);
            let allocator_vtable = e.mem.alloc(0x14);
            e.mem.set_u32(allocator_vtable + 0x10, DEALLOCATE);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, allocator_vtable);
            let stack = e.mem.alloc(0x4000);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ARRAY_RESERVE, |e, a| {
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            e.register_double(ARRAY_RESERVE_MORE, |e, a| {
                let capacity = e.mem.u32(a[1] + 8) & CAPACITY_BITS;
                let wanted = if capacity == 0 { 4 } else { capacity * 2 };
                grow(e, a[1], wanted, a[2]);
                Ret::default()
            });
            e.register_double(FIND_BONE_WITH_NAME, |e, a| {
                let bones = e.mem.u32(a[0] + 0x18);
                let count = e.mem.u32(a[0] + 0x1c);
                let found = (0..count).find(|&bone| e.mem.u32(bones + 8 * bone) == a[1]);
                Ret {
                    eax: found.unwrap_or(0xffff),
                    ..Ret::default()
                }
            });
            e.register_double(GET_BONE_CHAIN, |e, a| {
                let (start, parents) = (a[2] as u16 as i16, e.mem.u32(a[1] + 0xc));
                let mut chain = vec![];
                let mut bone = a[3] as u16 as i16;
                while bone >= 0 && bone != start {
                    chain.push(bone);
                    bone = e.mem.i16(parents + 2 * bone as u32);
                }
                let reached = bone == start;
                if reached {
                    chain.push(start);
                    chain.reverse();
                    let data = e.mem.alloc(2 * chain.len() as u32);
                    for (index, bone) in chain.iter().enumerate() {
                        e.mem.set_i16(data + 2 * index as u32, *bone);
                    }
                    e.mem.set_u32(a[4], data);
                    e.mem.set_u32(a[4] + 4, chain.len() as u32);
                    e.mem.set_u32(a[4] + 8, chain.len() as u32);
                }
                e.mem.set_u8(a[0], u8::from(reached));
                Ret::default()
            });
            e.register_double(LOCAL_POSE_TO_MODEL_POSE, |e, a| {
                for word in 0..a[0] * 12 {
                    let value = e.mem.u32(a[2] + 4 * word);
                    e.mem.set_u32(a[3] + 4 * word, value);
                }
                Ret::default()
            });
            e.register_double(CHAIN_MAPPING_COPY, |e, a| {
                for word in 0..0x1c {
                    let value = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, value);
                }
                Ret::default()
            });
            let [r, s, h, x, missing] =
                [b"r", b"s", b"h", b"x", b"y"].map(|text| bone_name(e, text));
            let a = skeleton(
                e,
                &[-1, 0, 1],
                &[r, s, h],
                &[[0.0; 4], [0.0, 1.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0]],
            );
            let b = skeleton(
                e,
                &[-1, 0, 1, 2],
                &[r, s, h, x],
                &[
                    [0.0; 4],
                    [0.0, 2.0, 0.0, 0.0],
                    [0.0, 4.0, 0.0, 0.0],
                    [0.0, 5.0, 0.0, 0.0],
                ],
            );
            let params = mapper_params(e, a, b, 0);
            name_list(e, params, 0x20, &[s, s, h, missing]);
            name_list(e, params, 0x2c, &[r, r]);
            let (out_a, out_b) = (mapper_output(e), mapper_output(e));

            args![params, out_a, out_b].to_vec()
        })
        .goes_by_address(&[
            0x00ce_9580,
            0x00c8_5750,
            0x00cd_dcf0,
            0x00cd_d390,
            0x00ce_5f90,
            0x00c9_0940,
            0x00cb_1600,
            0x00cc_01c0,
            0x00cc_00e0,
            0x00c7_c2b0,
        ])
        .run()
        .assert_same();
    }
}
