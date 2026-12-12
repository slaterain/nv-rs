use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn adjust_current_target_body(
    e: &mut Engine,
    base: u32,
    point: u32,
    second_point: u32,
    offset_at: u32,
) {
    let (transform, target) = (base + 0x10, base + 0xd0);
    typed_call!(
        FAMILY,
        0x00c7_f840,
        crate::havok::conversion_ops::hkvector4::undoes_the_transform_of(
            e,
            Ptr::new(point),
            Ptr::new(transform),
            Ptr::new(target)
        )
    );
    let normalised = refined_normal(e, load4(e, point));
    store4(e, point, normalised);
    let along_y = dot_xyz(mulps([0.0, 1.0, 0.0, 0.0], normalised));
    let below = along_y < 0.0;
    e.mem.set_u8(base + 0x1a4, u8::from(below));
    let half = load4(e, NEG_HALF_LANES);
    let hard = e.mem.u8(base + 0xb2) != 0;
    if hard {
        let bone_transform = target_bone_transform(e, base);
        let bone_quaternion = load4(e, bone_transform + 0x10);
        let first = rotate_lanes(load4(e, base + 0x150), bone_quaternion, half, true);
        let second = rotate_lanes(first, load4(e, base + 0x20), half, true);
        let three = e.mem.f32(ROOT_THREE);
        let scaled = mulps([three; 4], second);
        let offset = target_bone_offset(e, base);
        store4(e, offset_at, offset);
        let bone_transform = target_bone_transform(e, base);
        typed_call!(FAMILY,0x00c7_f7a0, crate::havok::conversion_ops::hkvector4::with_the_identity_rotation_scales_and_translates(e, Ptr::new(offset_at), Ptr::new(bone_transform), Ptr::new(offset_at)));
        typed_call!(FAMILY,0x00c7_f7a0, crate::havok::conversion_ops::hkvector4::with_the_identity_rotation_scales_and_translates(e, Ptr::new(offset_at), Ptr::new(transform), Ptr::new(offset_at)));
        let moved = addps(load4(e, offset_at), scaled);
        store4(e, target, moved);
    } else if below {
        typed_call!(
            FAMILY,
            0x00c7_f840,
            crate::havok::conversion_ops::hkvector4::undoes_the_transform_of(
                e,
                Ptr::new(second_point),
                Ptr::new(transform),
                Ptr::new(target)
            )
        );
        let positive = e.mem.u32(TARGET_OFFSET_POSITIVE);
        let negative = e.mem.u32(TARGET_OFFSET_NEGATIVE);

        let adjustment = if 0.0 > x87_m32(e.mem.u32(second_point)) {
            x87_quiet_bits(negative)
        } else {
            x87_quiet_bits(positive)
        };
        let offset = target_bone_offset(e, base);
        store4(e, offset_at, offset);
        let bone_transform = target_bone_transform(e, base);
        typed_call!(FAMILY,0x00c7_f7a0, crate::havok::conversion_ops::hkvector4::with_the_identity_rotation_scales_and_translates(e, Ptr::new(offset_at), Ptr::new(bone_transform), Ptr::new(offset_at)));
        let first = store_float(rounded(
            x87_load32(e.mem.u32(offset_at)) + x87_m32(adjustment),
        ));
        e.mem.set_u32(offset_at, first);
        typed_call!(FAMILY,0x00c7_f7a0, crate::havok::conversion_ops::hkvector4::with_the_identity_rotation_scales_and_translates(e, Ptr::new(offset_at), Ptr::new(transform), Ptr::new(offset_at)));
        let moved = load4(e, offset_at);
        store4(e, target, moved);
    }

    let offset = target_bone_offset(e, base);
    store4(e, offset_at, offset);
    let bone_transform = target_bone_transform(e, base);
    typed_call!(
        FAMILY,
        0x00c7_f7a0,
        crate::havok::conversion_ops::hkvector4::with_the_identity_rotation_scales_and_translates(
            e,
            Ptr::new(offset_at),
            Ptr::new(bone_transform),
            Ptr::new(offset_at)
        )
    );
    typed_call!(
        FAMILY,
        0x00c7_f7a0,
        crate::havok::conversion_ops::hkvector4::with_the_identity_rotation_scales_and_translates(
            e,
            Ptr::new(offset_at),
            Ptr::new(transform),
            Ptr::new(offset_at)
        )
    );
    let anchor = load4(e, offset_at);
    let direction = subps(load4(e, target), anchor);
    let length = dot_xyz(mulps(direction, direction)).sqrt();
    let limit = x87_m32(e.mem.u32(TARGET_CLAMP_DISTANCE));

    if limit < x87_load32(length.to_bits()) {
        let unit = refined_normal(e, direction);
        let clamp = e.mem.f32(TARGET_CLAMP_DISTANCE);
        store4(e, target, addps(mulps(unit, [clamp; 4]), anchor));
    }
}
const NEG_HALF_LANES: u32 = 0x010c_71e0;
const ROOT_THREE: u32 = 0x0101_7718;
const TARGET_CLAMP_DISTANCE: u32 = 0x011b_05a8;
const TARGET_OFFSET_NEGATIVE: u32 = 0x0102_caf8;
const TARGET_OFFSET_POSITIVE: u32 = 0x0101_712c;
fn addps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn dot_xyz(product: Lanes) -> f32 {
    product[2] + (product[1] + product[0])
}
fn load4(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}
fn mulps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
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
fn subps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn target_bone_offset(e: &mut Engine, base: u32) -> Lanes {
    let zero = [0.0f32; 4];
    if e.mem.u8(base + 0x190) == 0 {
        return zero;
    }
    let object = e.mem.u32(base + 0xf0);
    let vector = typed_call!(
        FAMILY,
        0x00cd_a8e0,
        crate::havok::object_ops::hkapose::hka_pose_access_bone_local_space(
            e,
            Ptr::new(object),
            1u32 as i32
        )
    );
    addps(zero, load4(e, vector))
}
fn target_bone_transform(e: &mut Engine, base: u32) -> u32 {
    let bone = i32::from(e.mem.u16(base + 0x144) as i16) as u32;
    let pose = e.mem.u32(base + 0x88);
    let flags = e.mem.u32(pose + 0x1c);
    if e.mem.u8(flags.wrapping_add(bone.wrapping_mul(4))) & 2 == 0 {
        let transforms = e.mem.u32(pose + 0x10);
        bone.wrapping_mul(3)
            .wrapping_shl(4)
            .wrapping_add(transforms)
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
type Lanes = [f32; 4];
const ROOT_HALF: u32 = 0x0101_6248;
const VECTOR_FILL: u32 = 0x0101_1d78;
fn shufps(destination: Lanes, source: Lanes, selector: u8) -> Lanes {
    let pick = |lanes: Lanes, shift: u8| lanes[usize::from((selector >> shift) & 3)];
    [
        pick(destination, 0),
        pick(destination, 2),
        pick(source, 4),
        pick(source, 6),
    ]
}
fn look_at_update(e: &mut Engine, base: u32, index: u32, transform: u32, frame: u32) -> bool {
    let entry = index.wrapping_mul(0x50).wrapping_add(base);
    let block = index
        .wrapping_mul(5)
        .wrapping_add(0xf)
        .wrapping_shl(4)
        .wrapping_add(base);
    let (target, input, kept, copy) = (frame, frame + 0x10, frame + 0x50, frame + 0x80);
    let (solved_byte, check_byte) = (frame + 0xb0, frame + 0xb4);
    let constants = load_pose_constants(e);

    let angle = store_float(x87_load32(e.mem.u32(entry + 0xf8)));
    e.mem.set_u32(input + 0x30, angle);
    store4(e, input + 0x10, [0.0; 4]);
    copy16(e, entry + 0x100, input);
    let pose = e.mem.u32(block);
    let parent = i32::from(e.mem.u16(entry + 0xf6) as i16) as u32;
    let parent_model = pose_bone_model_transform(e, pose, parent);

    let rotated = rotate_lanes(
        load4(e, entry + 0x110),
        load4(e, parent_model + 0x10),
        constants.half,
        true,
    );
    let reference_direction = refined_normal(e, rotated);
    store4(e, input + 0x20, reference_direction);
    typed_call!(
        FAMILY,
        0x00c7_f840,
        crate::havok::conversion_ops::hkvector4::undoes_the_transform_of(
            e,
            Ptr::new(target),
            Ptr::new(transform),
            Ptr::new(base + 0xd0)
        )
    );
    if e.mem.u8(base + 0x190) != 0 && index == 1 {
        let object = e.mem.u32(base + 0xf0);
        let vector = typed_call!(
            FAMILY,
            0x00cd_a8e0,
            crate::havok::object_ops::hkapose::hka_pose_access_bone_local_space(
                e,
                Ptr::new(object),
                1u32 as i32
            )
        );
        let p = load4(e, vector);
        let d = load4(e, base + 0x150);
        let cross = subps(
            mulps(shufps(p, p, 0xd2), shufps(d, d, 0xc9)),
            mulps(shufps(p, p, 0xc9), shufps(d, d, 0xd2)),
        );
        let side = refined_normal(e, cross);
        let second = subps(
            mulps(shufps(side, side, 0xc9), shufps(d, d, 0xd2)),
            mulps(shufps(side, side, 0xd2), shufps(d, d, 0xc9)),
        );
        let unit = refined_normal(e, second);
        let squares = mulps(unit, unit);
        let object = e.mem.u32(base + 0xf0);
        let vector = typed_call!(
            FAMILY,
            0x00cd_a8e0,
            crate::havok::object_ops::hkapose::hka_pose_access_bone_local_space(
                e,
                Ptr::new(object),
                1u32 as i32
            )
        );
        let p = load4(e, vector);
        let along = dot_xyz(mulps(unit, p));
        let reach = along / dot_xyz(squares).sqrt();
        let other_pose = e.mem.u32(base + 0x140);
        let other_bone = i32::from(e.mem.u16(base + 0x144) as i16) as u32;
        let other = pose_bone_model_transform(e, other_pose, other_bone);
        let anchor = load4(e, other);
        let point = load4(e, target);
        let difference = subps(point, anchor);
        let distance = dot_xyz(mulps(difference, difference)).sqrt();
        if reach > distance {
            let direction = refined_normal(e, difference);
            let moved = addps(mulps(direction, [reach; 4]), point);
            store4(e, target, moved);
        }
        let object = e.mem.u32(base + 0xf0);
        let vector = typed_call!(
            FAMILY,
            0x00cd_a8e0,
            crate::havok::object_ops::hkapose::hka_pose_access_bone_local_space(
                e,
                Ptr::new(object),
                1u32 as i32
            )
        );
        copy16(e, vector, input + 0x10);
    }
    let pose = e.mem.u32(block);
    let bone = i32::from(e.mem.u16(entry + 0xf4) as i16) as u32;
    let output = synced_bone_output(e, pose, bone, &constants);
    let reference = load4(e, LOOK_AT_REFERENCE);
    let current = load4(e, entry + 0x120);
    let difference = andps(subps(current, reference), load4(e, QUATERNION_ABS_MASK));
    let tolerance = e.mem.f32(QUATERNION_TOLERANCE);
    for offset in [0, 0x10, 0x20] {
        copy16(e, output + offset, kept + offset);
    }
    if (0..3).all(|lane| difference[lane] <= tolerance) {
        copy16(e, output + 0x10, entry + 0x120);
    }
    let pose = e.mem.u32(block);
    let bone = i32::from(e.mem.u16(entry + 0xf4) as i16) as u32;
    let bone_info = typed_call!(FAMILY,0x00cd_ad80, crate::havok::object_ops::hkapose::accessing_a_bone_model_transform_marks_its_children_or_descendants(e, Ptr::new(pose), bone as i32, 1u32));
    let answer = e
        .call(
            LOOK_AT_SOLVE,
            &args![
                solved_byte,
                input,
                target,
                1.0f32.to_bits(),
                bone_info,
                0u32
            ],
        )
        .u32();
    let solved = e.mem.u8(answer) != 0;
    let pose = e.mem.u32(block);
    let bone = i32::from(e.mem.u16(entry + 0xf4) as i16) as u32;
    let output = synced_bone_output(e, pose, bone, &constants);
    for offset in [0, 0x10, 0x20] {
        copy16(e, output + offset, copy + offset);
    }
    let angle = if e.mem.u8(entry + 0x130) == 0 {
        0.0f32
    } else {
        typed_call!(FAMILY,0x00c7_55e0, crate::havok::state_ops::bhkragdollcontroller::a_target_close_to_the_current_quaternion_changes_nothing(e, Ptr::new(base), index, Ptr::new(copy + 0x10)))
    };
    let pose = e.mem.u32(block);
    let bone = i32::from(e.mem.u16(entry + 0xf4) as i16) as u32;
    let model = pose_bone_model_transform(e, pose, bone);
    let ok = typed_call!(
        FAMILY,
        0x00cb_24c0,
        crate::havok::vector_ops::hkquaternion::accepts_unit_quaternions_only(
            e,
            Ptr::new(model + 0x10),
            Ptr::new(check_byte)
        )
    )
    .addr();
    if e.mem.u8(ok) == 0 {
        let pose = e.mem.u32(block);
        flag_descendants(e, pose, bone, &constants);
        let output = e.mem.u32(pose + 4).wrapping_add(bone.wrapping_mul(0x30));
        for offset in [0, 0x10, 0x20] {
            copy16(e, kept + offset, output + offset);
        }
        let flags = e.mem.u32(pose + 0x1c);
        e.mem.set_u32(flags.wrapping_add(bone.wrapping_mul(4)), 2);
        e.mem.set_u8(pose + 0x28, 0);
    }
    e.mem.set_u8(entry + 0x130, 1);
    if e.mem.u8(base + 0xb2) != 0 {
        let radians: f64 = e.global(DEGREES_TO_RADIANS);
        let limit = rounded(x87_load32(e.mem.u32(LOOK_AT_ANGLE_LIMIT)) * radians);

        if limit > x87_load32(angle.to_bits()) {
            copy16(e, UNIT_QUATERNION, entry + 0x120);
            if index == 0 || e.mem.u8(base + 0x190) == 0 {
                e.mem.set_u8(base + 0xb2, 0);
                e.mem.set_u8(base + 0xb3, 0);
            } else {
                let count = e.mem.u32(base + 0x194);
                e.mem
                    .set_u8(count.wrapping_mul(0x50).wrapping_add(base) + 0x131, 0);
                e.mem.set_u32(base + 0x194, count.wrapping_sub(1));
            }
        }
    }
    !solved
}
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const LOOK_AT_ANGLE_LIMIT: u32 = 0x0126_7d3c;
const LOOK_AT_REFERENCE: u32 = 0x0126_7e30;
const LOOK_AT_SOLVE: u32 = 0x00ce_0290;
const QUATERNION_ABS_MASK: u32 = 0x0101_7d10;
const QUATERNION_TOLERANCE: u32 = 0x0101_7d00;
const UNIT_QUATERNION: u32 = 0x010c_71b0;
fn andps(a: Lanes, mask: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| f32::from_bits(a[lane].to_bits() & mask[lane].to_bits()))
}
fn copy16(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 4, 8, 12] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
}
fn flag_descendants(e: &mut Engine, pose: u32, bone: u32, constants: &PoseConstants) {
    let skeleton = e.mem.u32(pose);
    let count = e.mem.i32(skeleton + 0x1c);
    let flags = e.mem.u32(pose + 0x1c);
    let at = flags.wrapping_add(bone.wrapping_mul(4));
    let word = e.mem.u32(at) | 4;
    e.mem.set_u32(at, word);
    let first = bone.wrapping_add(1);
    if (first as i32) < count {
        let mut current = first;
        let mut offset = first.wrapping_mul(0x30);
        loop {
            let skeleton = e.mem.u32(pose);
            let parents = e.mem.u32(skeleton + 0xc);
            let parent = e.mem.u16(parents.wrapping_add(current.wrapping_mul(2)));
            let flags = e.mem.u32(pose + 0x1c);
            let parent_index = i32::from(parent as i16) as u32;
            if parent != 0xffff
                && e.mem.u8(flags.wrapping_add(parent_index.wrapping_mul(4))) & 4 != 0
            {
                if e.mem.u8(flags.wrapping_add(current.wrapping_mul(4))) & 1 != 0 {
                    let local = e.mem.u32(pose + 0x10);
                    compose_or_copy(e, pose, parent, constants, local, offset);
                    let flags = e.mem.u32(pose + 0x1c);
                    let at = flags.wrapping_add(current.wrapping_mul(4));
                    let word = e.mem.u32(at) & 0xffff_fffe;
                    e.mem.set_u32(at, word);
                }
                let flags = e.mem.u32(pose + 0x1c);
                let at = flags.wrapping_add(current.wrapping_mul(4));
                let word = e.mem.u32(at) | 4;
                e.mem.set_u32(at, word);
                e.mem.set_u8(pose + 0x28, 0);
            }
            offset = offset.wrapping_add(0x30);
            current = current.wrapping_add(1);
            if (current as i32) >= count {
                break;
            }
        }
    }
    let mut later = first;
    while (later as i32) < count {
        let flags = e.mem.u32(pose + 0x1c);
        let at = flags.wrapping_add(later.wrapping_mul(4));
        let word = e.mem.u32(at);
        if word & 4 != 0 {
            e.mem.set_u32(at, (word & 0xffff_fffb) | 2);
        }
        later = later.wrapping_add(1);
    }
}
fn load_pose_constants(e: &Engine) -> PoseConstants {
    PoseConstants {
        half: load4(e, NEG_HALF_LANES),
        ones: load4(e, ONE_LANES),
        sign: load4(e, SIGN_LANES),
        sign_xyz: load4(e, SIGN_XYZ_LANES),
        mask_xyz: load4(e, MASK_XYZ_LANES),
    }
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
fn synced_bone_output(e: &mut Engine, pose: u32, bone: u32, constants: &PoseConstants) -> u32 {
    let offset = bone.wrapping_mul(0x30);
    let flags = e.mem.u32(pose + 0x1c);
    if e.mem.u8(flags.wrapping_add(bone.wrapping_mul(4))) & 1 != 0 {
        let skeleton = e.mem.u32(pose);
        let parents = e.mem.u32(skeleton + 0xc);
        let parent = e.mem.u16(parents.wrapping_add(bone.wrapping_mul(2)));
        let local = e.mem.u32(pose + 0x10);
        compose_or_copy(e, pose, parent, constants, local, offset);
        let flags = e.mem.u32(pose + 0x1c);
        let at = flags.wrapping_add(bone.wrapping_mul(4));
        let word = e.mem.u32(at) & 0xffff_fffe;
        e.mem.set_u32(at, word);
    }
    e.mem.u32(pose + 4).wrapping_add(offset)
}
const MASK_XYZ_LANES: u32 = 0x010c_4c10;
const ONE_LANES: u32 = 0x010c_7170;
struct PoseConstants {
    half: Lanes,
    ones: Lanes,
    sign: Lanes,
    sign_xyz: Lanes,
    mask_xyz: Lanes,
}
const SIGN_LANES: u32 = 0x010c_44d0;
const SIGN_XYZ_LANES: u32 = 0x010c_4c00;
fn compose_or_copy(
    e: &mut Engine,
    pose: u32,
    parent: u16,
    constants: &PoseConstants,
    local: u32,
    offset: u32,
) {
    if parent == 0xffff {
        let output = e.mem.u32(pose + 4).wrapping_add(offset);
        for lane_offset in [0, 0x10, 0x20] {
            copy16(
                e,
                local.wrapping_add(offset).wrapping_add(lane_offset),
                output.wrapping_add(lane_offset),
            );
        }
    } else {
        compose_with_parent(e, pose, parent, constants, local, offset);
    }
}
fn compose_with_parent(
    e: &mut Engine,
    pose: u32,
    parent: u16,
    constants: &PoseConstants,
    local: u32,
    offset: u32,
) {
    let flags = e.mem.u32(pose + 0x1c);
    let parent_index = i32::from(parent as i16) as u32;
    let transform = if e.mem.u8(flags.wrapping_add(parent_index.wrapping_mul(4))) & 2 == 0 {
        local.wrapping_add(parent_index.wrapping_mul(0x30))
    } else {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(pose),
                parent_index as i32
            )
        )
    };
    let translation = load4(e, transform);
    let rotation = load4(e, transform + 0x10);
    let parent_scale = load4(e, transform + 0x20);
    let doubled = rotate_lanes(translation, rotation, constants.half, false);
    let negated = xorps(doubled, constants.sign);
    let rotation = load4(e, transform + 0x10);
    let conjugate = xorps(rotation, constants.sign_xyz);
    let output = e.mem.u32(pose + 4) + offset;
    let inverse = reciprocal_scale(parent_scale, constants.ones, constants.mask_xyz);
    let local_translation = load4(e, local + offset);
    let result = rotate_lanes(local_translation, conjugate, constants.half, true);
    store4(e, output, addps(result, negated));
    e.with_stack(0x10, |e, quaternion| {
        let quaternion = quaternion.addr();
        store4(e, quaternion, conjugate);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(output + 0x10),
                Ptr::new(quaternion),
                Ptr::new(local + offset + 0x10)
            )
        );
    });
    let local_scale = load4(e, local + offset + 0x20);
    store4(e, output + 0x20, mulps(local_scale, inverse));
}
fn reciprocal_scale(scale: Lanes, ones: Lanes, mask: Lanes) -> Lanes {
    let unpacked = unpckhps(scale, ones);
    let divisor = shufps(scale, unpacked, 0xc4);
    let estimate = rcpps(divisor);
    let product = mulps(mulps(estimate, divisor), estimate);
    andps(subps(addps(estimate, estimate), product), mask)
}
fn xorps(a: Lanes, mask: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| f32::from_bits(a[lane].to_bits() ^ mask[lane].to_bits()))
}
fn rcpps(a: Lanes) -> Lanes {
    a.map(engine_core::estimate::rcp)
}
fn unpckhps(destination: Lanes, source: Lanes) -> Lanes {
    [destination[2], source[2], destination[3], source[3]]
}
// Typed from 00c78160
pub fn bhk_ragdoll_controller_adjust_current_target(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    // The exe's frame (`AND ESP,0xfffffff0`, `SUB ESP,0x74`, three pushes): 0x80 bytes from a
    // 16-byte boundary; the first inverse point at +0x60 (00c78184), the second at +0x50
    // (00c78430) and the offset carried through the transforms at +0x40 (00c78407).
    e.with_stack(0x90, |e, raw| {
        let frame = (raw.addr() + 0xf) & !0xf;
        adjust_current_target_body(e, base, frame + 0x60, frame + 0x50, frame + 0x40);
    });
}

// Typed from 00c78610
pub fn the_solver_gets_the_axis_the_target_and_the_bone_info(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    transform: u32,
) -> bool {
    e.with_stack(0x100, |e, frame| {
        look_at_update(e, this.addr(), index, transform, frame.addr())
    })
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
