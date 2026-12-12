use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const NEG_HALF_LANES: u32 = 0x010c_71e0;
const VECTOR_FILL: u32 = 0x0101_1d78;
const VECTOR_THIRD: u32 = 0x0101_2068;
fn copy16(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 4, 8, 12] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
}
fn load4(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}
fn pose_bone_model_transform(e: &mut Engine, pose: u32, bone: u32) -> u32 {
    let flags = e.mem.u32(pose + 0x1c);
    if e.mem.u8(flags.wrapping_add(bone.wrapping_mul(4))) & 2 == 0 {
        let transforms = e.mem.u32(pose + 0x10);
        bone.wrapping_mul(0x30).wrapping_add(transforms)
    } else {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(pose),
                bone as i32
            )
        )
    }
}
fn refined_normal(e: &Engine, vector: Lanes) -> Lanes {
    let sum = dot_xyz(mulps(vector, vector));
    let fill = e.mem.f32(VECTOR_FILL);
    let three = e.mem.f32(ROOT_THREE);
    let half = e.mem.f32(ROOT_HALF);
    let estimate = engine_core::x87::rsqrt_estimate(sum);
    let refined = (half * estimate) * (three - (sum * estimate) * estimate);
    let scale = if sum == fill { 0.0 } else { refined };
    mulps([scale; 4], vector)
}
fn rotate_lanes(vector: Lanes, quaternion: Lanes, half: Lanes, negated_cross: bool) -> Lanes {
    let dot = dot_xyz(mulps(vector, quaternion));
    let forward = mulps(
        shufps(vector, vector, 0xc9),
        shufps(quaternion, quaternion, 0xd2),
    );
    let backward = mulps(
        shufps(vector, vector, 0xd2),
        shufps(quaternion, quaternion, 0xc9),
    );
    let cross = if negated_cross {
        subps(backward, forward)
    } else {
        subps(forward, backward)
    };
    let w = shufps(quaternion, quaternion, 0xff);
    let by_w = mulps(cross, w);
    let scaled = mulps(addps(mulps(w, w), half), vector);
    let along = mulps([dot; 4], quaternion);
    let sum = addps(scaled, along);
    let total = addps(by_w, sum);
    addps(total, total)
}
fn store4(e: &mut Engine, address: u32, lanes: [f32; 4]) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
type Lanes = [f32; 4];
const ROOT_HALF: u32 = 0x0101_6248;
const ROOT_THREE: u32 = 0x0101_7718;
fn addps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn dot_xyz(product: Lanes) -> f32 {
    product[2] + (product[1] + product[0])
}
fn mulps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn shufps(destination: Lanes, source: Lanes, selector: u8) -> Lanes {
    let pick = |lanes: Lanes, shift: u8| lanes[usize::from((selector >> shift) & 3)];
    [
        pick(destination, 0),
        pick(destination, 2),
        pick(source, 4),
        pick(source, 6),
    ]
}
fn subps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn build_look_ik_pose(e: &mut Engine, base: u32) -> u32 {
    let pose = allocator_block(e, 0x38);
    if pose == 0 {
        return 0;
    }
    let cell = e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c);
    let skeleton = e.mem.u32(cell);
    e.mem.set_u32(pose, skeleton);
    e.mem.set_u32(pose + 4, 0);
    e.mem.set_u32(pose + 8, 0);
    e.mem.set_u32(pose + 0xc, 0x8000_0000);
    e.mem.set_u32(pose + 0x10, 0);
    e.mem.set_u32(pose + 0x14, 0);
    e.mem.set_u32(pose + 0x18, 0x8000_0000);
    e.mem.set_u32(pose + 0x1c, 0);
    e.mem.set_u32(pose + 0x20, 0);
    e.mem.set_u32(pose + 0x24, 0x8000_0000);
    e.mem.set_u8(pose + 0x28, 0);
    e.mem.set_u8(pose + 0x29, 0);
    e.mem.set_u32(pose + 0x2c, 0);
    e.mem.set_u32(pose + 0x30, 0);
    e.mem.set_u32(pose + 0x34, 0x8000_0000);
    let count = e.mem.u32(e.mem.u32(pose) + 0x1c);
    grow_array(e, pose + 0x10, count, 0x30);
    e.mem.set_u32(pose + 0x14, count);
    grow_array(e, pose + 4, count, 0x30);
    e.mem.set_u32(pose + 8, count);
    grow_array(e, pose + 0x1c, count, 4);
    e.mem.set_u32(pose + 0x20, count);
    let rounded = e.mem.u32(e.mem.u32(pose) + 0x34).wrapping_add(3) & 0xffff_fffc;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(pose + 0x34) & 0x3fff_ffff;
    if (capacity as i32) < (rounded as i32) {
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(pose + 0x2c),
                rounded as i32,
                4u32 as i32
            )
        );
    }
    let slots = e.mem.u32(e.mem.u32(pose) + 0x34);
    grow_array(e, pose + 0x2c, slots, 4);
    let size = e.mem.u32(pose + 0x30);
    let data = e.mem.u32(pose + 0x2c);
    let missing = slots.wrapping_sub(size) as i32;
    if missing > 0 {
        for index in 0..missing as u32 {
            e.mem.set_u32(data + 4 * size + 4 * index, 0);
        }
    }
    e.mem.set_u32(pose + 0x30, slots);
    pose
}
fn build_look_ik_skeleton(e: &mut Engine, base: u32) {
    let cell = typed_call!(
        FAMILY,
        0x00c7_4ea0,
        crate::havok::dispatch_ops::bhkragdollcontroller::aligns_up_and_stores_the_distance_below(
            e, 0x30
        )
    );
    let cell = if cell != 0 {
        e.mem.set_u32(cell, 0);
        cell
    } else {
        0
    };
    let mappers = e.mem.u32(base + 0x2a4);
    e.mem.set_u32(mappers + 0x1c, cell);
    let skeleton = allocator_block(e, 0x48);
    e.mem.set_u16(skeleton + 4, 0x48);
    e.mem.set_u16(skeleton + 6, 1);
    e.mem.set_u32(skeleton, HKA_SKELETON_VTABLE);
    e.call(HK_STRING_CONSTRUCT, &args![skeleton + 8]);
    for array in 0..5 {
        let at = skeleton + 0xc + 0xc * array;
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at + 4, 0);
        e.mem.set_u32(at + 8, 0x8000_0000);
    }
    let mappers = e.mem.u32(base + 0x2a4);
    let cell = e.mem.u32(mappers + 0x1c);
    e.mem.set_u32(cell, skeleton);
    let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
    let bones = skeleton + 0x18;
    grow_array(e, bones, 2, 8);
    let size = e.mem.u32(bones + 4);
    let data = e.mem.u32(bones);
    let surplus = size.wrapping_sub(2) as i32;
    if surplus > 0 {
        for index in 0..surplus as u32 {
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(
                    e,
                    Ptr::new(data + 0x10 + 8 * index)
                )
            );
        }
    }
    let size = e.mem.u32(bones + 4);
    let data = e.mem.u32(bones);
    let missing = 2u32.wrapping_sub(size) as i32;
    if missing > 0 {
        for index in 0..missing as u32 {
            let bone = data + 8 * size + 8 * index;
            if bone != 0 {
                e.call(HK_STRING_CONSTRUCT, &args![bone]);
                e.mem.set_u8(bone + 4, 0);
            }
        }
    }
    e.mem.set_u32(bones + 4, 2);
    let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
    grow_array(e, skeleton + 0xc, 2, 2);
    e.mem.set_u32(skeleton + 0x10, 2);
    let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
    grow_array(e, skeleton + 0x24, 2, 0x30);
    e.mem.set_u32(skeleton + 0x28, 2);
    let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
    let parents = e.mem.u32(skeleton + 0xc);
    e.mem.set_u16(parents, 0xffff);
    let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
    let parents = e.mem.u32(skeleton + 0xc);
    e.mem.set_u16(parents + 2, 0);
    e.with_stack(0x34, |e, transform| {
        let transform = transform.addr();
        e.call(NI_TRANSFORM_MAKE_IDENTITY, &args![transform]);
        let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
        let poses = e.mem.u32(skeleton + 0x24);
        typed_call!(
            FAMILY,
            0x00c7_4dd0,
            crate::havok::dispatch_ops::bhkragdollcontroller::ni2hk_ov2(
                e,
                Ptr::new(poses),
                Ptr::new(transform)
            )
        )
        .cast::<()>();
        copy_quiet(e, LOOK_IK_POSE_X, transform + 0x24);
        copy_quiet(e, LOOK_IK_POSE_Y, transform + 0x28);
        e.mem.set_u32(transform + 0x2c, 0);
        let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
        let poses = e.mem.u32(skeleton + 0x24);
        typed_call!(
            FAMILY,
            0x00c7_4dd0,
            crate::havok::dispatch_ops::bhkragdollcontroller::ni2hk_ov2(
                e,
                Ptr::<()>::new(poses + 0x30),
                Ptr::new(transform)
            )
        )
        .cast::<()>();
    });
    let cell = e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c);
    copy16(e, base + 0x160, cell + 0x10);
    let cell = e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c);
    copy16(e, base + 0x150, cell + 0x20);
}
const HKA_SKELETON_VTABLE: u32 = 0x010c_4dec;
const HK_STRING_CONSTRUCT: u32 = 0x00cb_0a60;
const LOOK_IK_POSE_X: u32 = 0x0105_0c98;
const LOOK_IK_POSE_Y: u32 = 0x0105_0c48;
const NI_TRANSFORM_MAKE_IDENTITY: u32 = 0x00a8_6bf0;
fn allocator_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 4, &args![size]).u32()
}
fn copy_quiet(e: &mut Engine, from: u32, to: u32) {
    let bits = e.mem.u32(from);
    e.mem.set_u32(to, x87_quiet_bits(bits));
}
fn grow_array(e: &mut Engine, array: u32, wanted: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let mut capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if (capacity as i32) < (wanted as i32) {
        capacity = capacity.wrapping_add(capacity);
        if (wanted as i32) >= (capacity as i32) {
            capacity = wanted;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                capacity as i32,
                element_size as i32
            )
        );
    }
}
// Typed from 00c79340
pub fn bhk_ragdoll_controller_init_bone_params(
    e: &mut Engine,
    this: Ptr,
    pose: u32,
    name: u32,
    index: u32,
) -> bool {
    let base = this.addr();
    let owner = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(owner + 0xc);
    let found = u16::from_le_bytes(
        (typed_call!(
            FAMILY,
            0x00cd_d390,
            crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_find_bone_with_name(
                e,
                Ptr::new(skeleton),
                name,
                0u32
            )
        ))
        .to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    );
    let entry = index.wrapping_mul(0x50).wrapping_add(base);
    e.mem.set_u16(entry + 0xf4, found);
    let mut valid = true;
    if found != 0xffff {
        let owner = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(owner + 0xc);
        let parents = e.mem.u32(skeleton + 0xc);
        let signed = i32::from(found as i16) as u32;
        let parent = e.mem.u16(parents.wrapping_add(signed.wrapping_mul(2)));
        e.mem.set_u16(entry + 0xf6, parent);
        if parent == 0xffff {
            valid = false;
        }
    } else {
        valid = false;
    }
    e.mem.set_u8(base + 0xb2, 0);
    if !valid {
        return false;
    }
    let world = e.mem.u32(base + 0x58);
    e.with_stack(0x34, |e, record| {
        let record = record.addr();
        for word in 0..13 {
            let value = e.mem.u32(world + 0x68 + 4 * word);
            e.mem.set_u32(record + 4 * word, value);
        }
        e.with_stack(0x24, |e, result| {
            let product = e
                .call(MATRIX_MULTIPLY, &args![base + 0x60, result, record])
                .u32();
            for word in 0..9 {
                let value = e.mem.u32(product + 4 * word);
                e.mem.set_u32(record + 4 * word, value);
            }
        });
        e.mem.set_f32(record + 0x30, 1.0);
        e.with_stack(0x3c, |e, scratch| {
            typed_call!(
                FAMILY,
                0x00c7_4dd0,
                crate::havok::dispatch_ops::bhkragdollcontroller::ni2hk_ov2(
                    e,
                    scratch,
                    Ptr::new(record)
                )
            )
            .cast::<()>();
        });
    });
    let fill = e.mem.f32(VECTOR_FILL);
    let one = e.mem.f32(VECTOR_THIRD);
    let vector = [fill, one, fill, fill];
    let bone = i32::from(e.mem.u16(entry + 0xf4) as i16) as u32;
    let bone_transform = pose_bone_model_transform(e, pose, bone);
    let parent = i32::from(e.mem.u16(entry + 0xf6) as i16) as u32;
    let parent_transform = pose_bone_model_transform(e, pose, parent);
    let half = load4(e, NEG_HALF_LANES);
    let parent_quaternion = load4(e, parent_transform + 0x10);
    let turned = rotate_lanes(vector, parent_quaternion, half, false);
    store4(e, entry + 0x110, turned);
    let bone_quaternion = load4(e, bone_transform + 0x10);
    let turned = rotate_lanes(vector, bone_quaternion, half, false);
    store4(e, entry + 0x100, turned);
    let stored = load4(e, entry + 0x100);
    let normalised = refined_normal(e, stored);
    store4(e, entry + 0x100, normalised);
    let owner = e.mem.u32(base + 0x2a4);
    let extra = e.mem.u32(owner + 0x1c);
    if extra != 0 && index == 1 {
        copy16(e, extra + 0x10, base + 0x160);
        let owner = e.mem.u32(base + 0x2a4);
        let extra = e.mem.u32(owner + 0x1c);
        copy16(e, extra + 0x20, base + 0x150);
    }
    let pose_word = e.mem.u32(base + 0x88);
    let block = index.wrapping_mul(5).wrapping_add(0xf) << 4;
    e.mem.set_u32(block.wrapping_add(base), pose_word);
    true
}

// Typed from 00c7de60
pub fn bhk_ragdoll_controller_init_look_ik(e: &mut Engine, this: Ptr, name: u32) {
    let base = this.addr();
    if e.mem.u8(base + 0x42) == 0 {
        return;
    }
    let pose = e.mem.u32(base + 0x88);
    let found = typed_call!(
        FAMILY,
        0x00c7_9340,
        crate::havok::scene_ops::bhkragdollcontroller::bhk_ragdoll_controller_init_bone_params(
            e,
            Ptr::new(base),
            pose,
            name,
            1u32
        )
    ) as u8;
    if found != 0 {
        e.mem.set_u32(base + 0x194, 1);
        if e.mem.u8(base + 0x190) != 0 {
            let mappers = e.mem.u32(base + 0x2a4);
            if e.mem.u32(mappers + 0x1c) == 0 {
                build_look_ik_skeleton(e, base);
            }
            let pose = build_look_ik_pose(e, base);
            e.mem.set_u32(base + 0x54, pose);
            typed_call!(
                FAMILY,
                0x00cd_a110,
                crate::havok::object_ops::hkapose::hka_pose_set_to_reference_pose(
                    e,
                    Ptr::new(pose)
                )
            );
            let pose = e.mem.u32(base + 0x54);
            typed_call!(
                FAMILY,
                0x00cd_a340,
                crate::havok::object_ops::hkapose::hka_pose_sync_model_space(e, Ptr::new(pose))
            );
            let fill = e.mem.u32(VECTOR_FILL);
            let one = e.mem.u32(VECTOR_THIRD);
            e.mem.set_u16(base + 0xf4, 1);
            let pose = e.mem.u32(base + 0x54);
            for offset in [0x100, 0x110] {
                for (lane, bits) in [fill, one, fill, fill].into_iter().enumerate() {
                    e.mem.set_u32(
                        base + offset + 4 * u32::try_from(lane).expect("index fits in a game word"),
                        bits,
                    );
                }
            }
            e.mem.set_u16(base + 0xf6, 0);
            e.mem.set_u32(base + 0xf0, pose);
            e.mem.set_u32(base + 0x194, 0);
        }
    }
    e.mem.set_u8(base + 0xb0, found);
}
