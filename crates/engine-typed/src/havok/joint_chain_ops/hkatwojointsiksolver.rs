use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const FRAME_SIZE: u32 = 0x190;
const LABEL_INIT: u32 = 0x010c_b674;
const LABEL_SOLVER: u32 = 0x010c_b67c;
fn profile_start_record(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
fn solve_in_frame(e: &mut Engine, frame: u32, setup: u32, pose: u32) {
    let identity = load_bits(e, IDENTITY_ROTATION);
    let one = e.mem.f32(ONE_F32);
    for base in [frame + 0xf0, frame + 0x140] {
        store_vec(e, base, [0.0; 4]);
        store_bits(e, base + 0x10, identity);
        store_vec(e, base + 0x20, splat(one));
    }
    let first_twist = setup_bone(e, setup, 6);
    if first_twist >= 0 {
        let twist = bone_model(e, pose, first_twist);
        let joint = setup_bone(e, setup, 0);
        let joint = bone_model(e, pose, joint);
        relative_transform(e, frame, joint, twist, frame + 0xf0);
    }
    let second_twist = setup_bone(e, setup, 8);
    if second_twist >= 0 {
        let twist = bone_model(e, pose, second_twist);
        let joint = setup_bone(e, setup, 2);
        let joint = bone_model(e, pose, joint);
        relative_transform(e, frame, joint, twist, frame + 0x140);
    }
    if e.mem.u8(setup + 0x80) != 0 {
        fix_length(e, frame, setup, pose);
        fix_direction(e, frame, setup, pose);
    }
    if e.mem.u8(setup + 0x81) != 0 {
        e.call(
            QUATERNION_PRODUCT,
            &args![frame + 0x90, setup + 0x50, setup + 0x70],
        );
        let end_bone = setup_bone(e, setup, 4);
        let end = bone_model(e, pose, end_bone);
        let gain = x87_quiet(e.mem.f32(setup + 0x30));
        for part in [0, 0x10, 0x20] {
            copy_vec(e, end + part, frame + 0x50 + part);
        }
        typed_call!(
            FAMILY,
            0x00cb_2850,
            crate::havok::vector_ops::hkquaternion::hk_quaternion_set_slerp(
                e,
                Ptr::new(frame + 0x60),
                Ptr::new(end + 0x10),
                Ptr::new(frame + 0x90),
                gain
            )
        );
        set_bone_model_space(e, frame, pose, end_bone, OrphanCopy::Inline);
    }
    if setup_bone(e, setup, 6) >= 0 {
        let joint = setup_bone(e, setup, 0);
        let joint = bone_model(e, pose, joint);
        compose_transform(e, frame, joint, frame + 0xf0);
        let twist = setup_bone(e, setup, 6);
        set_bone_model_space(e, frame, pose, twist, OrphanCopy::Inline);
    }
    if setup_bone(e, setup, 8) >= 0 {
        let joint = setup_bone(e, setup, 2);
        let joint = bone_model(e, pose, joint);
        compose_transform(e, frame, joint, frame + 0x140);
        let twist = setup_bone(e, setup, 8);
        set_bone_model_space(e, frame, pose, twist, OrphanCopy::ByCall);
    }
    profile_record(e, LABEL_END);
}
const IDENTITY_ROTATION: u32 = 0x010c_71b0;
const LABEL_END: u32 = 0x0107_6f38;
const ONE_F32: u32 = 0x0101_2068;
const QUATERNION_PRODUCT: u32 = 0x00c7_4ac0;
fn bone_model(e: &mut Engine, pose: u32, bone: i32) -> u32 {
    if e.mem.u8(flag_word(e, pose, bone)) & 2 != 0 {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(pose),
                bone
            )
        )
    } else {
        e.mem.u32(pose + 0x10).wrapping_add(transform_offset(bone))
    }
}
fn compose_transform(e: &mut Engine, frame: u32, model: u32, relative: u32) {
    let moved = rotate_and_move(
        e,
        load_vec(e, model + 0x10),
        load_vec(e, relative),
        load_vec(e, model),
    );
    store_vec(e, frame + 0x50, moved);
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(frame + 0x60),
            Ptr::new(model + 0x10),
            Ptr::new(relative + 0x10)
        )
    );
    let scaled = mul4(load_vec(e, model + 0x20), load_vec(e, relative + 0x20));
    store_vec(e, frame + 0x70, scaled);
}
fn fix_direction(e: &mut Engine, frame: u32, setup: u32, pose: u32) {
    profile_record(e, LABEL_FIX_DIRECTION);
    let first_bone = setup_bone(e, setup, 0);
    let first = bone_model(e, pose, first_bone);
    let end_bone = setup_bone(e, setup, 4);
    let end_position = if e.mem.u8(setup + 0x81) != 0 {
        let end = bone_model(e, pose, end_bone);
        let position = load_vec(e, end);
        store_vec(e, frame + 0x30, position);
        position
    } else {
        let end = bone_model(e, pose, end_bone);
        typed_call!(FAMILY,0x00c7_f7a0, crate::havok::conversion_ops::hkvector4::with_the_identity_rotation_scales_and_translates(e, Ptr::new(frame + 0x30), Ptr::new(end), Ptr::new(setup + 0x60)));
        load_vec(e, frame + 0x30)
    };
    let gain = x87_quiet(e.mem.f32(setup + 0x28));
    let to_end = sub4(end_position, load_vec(e, first));
    let three = load_vec(e, frame + 0x170)[0];
    let half = load_vec(e, frame + 0x90)[0];
    let zero = load_vec(e, frame + 0x80)[0];
    let scale = normalising_scale(sum3(mul4(to_end, to_end)), zero, half, three);
    store_vec(e, frame + 0xa0, mul4(splat(scale), to_end));
    let to_target = sub4(load_vec(e, frame + 0x120), load_vec(e, first));
    let scale = normalising_scale(sum3(mul4(to_target, to_target)), zero, half, three);
    store_vec(e, frame + 0x90, mul4(splat(scale), to_target));
    typed_call!(FAMILY,0x00cd_b910, crate::havok::dispatch_ops::hkatwojointsiksolver::opposite_directions_are_left_to_the_other_function(e, Ptr::<()>::new(frame + 0xb0), gain, frame + 0xa0, frame + 0x90));
    let first_model = typed_call!(FAMILY,0x00cd_ad80, crate::havok::object_ops::hkapose::accessing_a_bone_model_transform_marks_its_children_or_descendants(e, Ptr::new(pose), first_bone, 1u32));
    let rotation = first_model + 0x10;
    copy_vec(e, rotation, frame + 0x20);
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(rotation),
            Ptr::new(frame + 0xb0),
            Ptr::new(frame + 0x20)
        )
    );
    typed_call!(
        FAMILY,
        0x0056_11c0,
        crate::havok::maths::normalize(e, Ptr::new(rotation))
    );
}
fn fix_length(e: &mut Engine, frame: u32, setup: u32, pose: u32) {
    profile_record(e, LABEL_FIX_LENGTH);
    let (first_bone, second_bone) = (setup_bone(e, setup, 0), setup_bone(e, setup, 2));
    let first = bone_model(e, pose, first_bone);
    let second = bone_model(e, pose, second_bone);
    let end_bone = setup_bone(e, setup, 4);
    let end = bone_model(e, pose, end_bone);
    let (end_position, target) = if e.mem.u8(setup + 0x81) == 0 {
        copy_vec(e, setup + 0x40, frame + 0x120);
        typed_call!(FAMILY,0x00c7_f7a0, crate::havok::conversion_ops::hkvector4::with_the_identity_rotation_scales_and_translates(e, Ptr::new(frame + 0x40), Ptr::new(end), Ptr::new(setup + 0x60)));
        (load_vec(e, frame + 0x40), load_vec(e, frame + 0x120))
    } else {
        let half = inverse_rotate_half(e, load_vec(e, setup + 0x70), load_vec(e, setup + 0x60));
        let offset = add4(half, half);
        let turned = rotate_half(e, load_vec(e, setup + 0x50), offset);
        let target = sub4(load_vec(e, setup + 0x40), add4(turned, turned));
        let end_position = load_vec(e, end);
        store_vec(e, frame + 0x120, target);
        store_vec(e, frame + 0x40, end_position);
        (end_position, target)
    };
    let second_position = load_vec(e, second);
    let first_position = load_vec(e, first);
    let first_to_second = sub4(second_position, first_position);
    let second_to_end = sub4(end_position, second_position);
    let first_to_target = sub4(target, first_position);
    store_vec(e, frame + 0x30, first_to_second);
    store_vec(e, frame + 0x130, second_to_end);
    store_vec(e, frame + 0x80, first_to_target);

    let second = bone_model(e, pose, second_bone);
    copy_vec(e, second + 0x10, frame + 0x20);
    typed_call!(
        FAMILY,
        0x0056_11c0,
        crate::havok::maths::normalize(e, Ptr::new(frame + 0x20))
    );
    let half = rotate_half(e, load_vec(e, frame + 0x20), load_vec(e, setup + 0x10));
    let axis = add4(half, half);

    let along_first = x87_quiet(sum3(mul4(axis, first_to_second)));
    let first_along = mul4(splat(along_first), axis);
    let first_across = sub4(first_to_second, first_along);
    let along_second = x87_quiet(sum3(mul4(axis, second_to_end)));
    let second_along = mul4(splat(along_second), axis);
    let second_across = sub4(second_to_end, second_along);
    let along = sub4(first_along, second_along);
    store_vec(e, frame + 0xb0, first_across);
    store_vec(e, frame + 0xa0, second_across);
    let along_squares = mul4(along, along);
    let upper = x87_quiet(e.mem.f32(setup + 0x24));
    let along_length = sum3(along_squares);
    let target_squares = mul4(first_to_target, first_to_target);
    let target_length = sum3(target_squares);
    let reach = crate::native::to_float(
        f64::from(x87_quiet(target_length)) - f64::from(x87_quiet(along_length)),
    );
    let first_squares = mul4(first_across, first_across);
    let first_length = sum3(first_squares);
    store_vec(e, frame + 0x80, first_squares);
    let first_length_x87 = f64::from(x87_quiet(first_length));
    let partial = f64::from(x87_quiet(reach)) - first_length_x87;
    let second_squares = mul4(second_across, second_across);
    let second_length = sum3(second_squares);
    let numerator = partial - f64::from(x87_quiet(second_length));
    store_vec(e, frame + 0x130, second_squares);
    let first_root = crate::native::to_float(e.call(X87_SQRT, &args![first_length_x87]).f64());
    let denominator = f64::from(x87_quiet(first_root)) * e.mem.f64(MINUS_TWO_F64);
    let second_root = crate::native::to_float(
        e.call(X87_SQRT, &args![f64::from(x87_quiet(second_length))])
            .f64(),
    );
    let cosine =
        crate::native::to_float(numerator / (f64::from(x87_quiet(second_root)) * denominator));
    let cosine = crate::native::to_float(clamp_to_upper(
        f64::from(x87_quiet(cosine)),
        f64::from(upper),
    ));
    let lower = x87_quiet(e.mem.f32(setup + 0x20));
    let cosine = crate::native::to_float(clamp_to_lower(
        f64::from(x87_quiet(cosine)),
        f64::from(lower),
    ));

    let zero = e.mem.f32(ZERO_F32);
    let three = e.mem.f32(THREE_F32);
    let half_f32 = e.mem.f32(HALF_F32);
    let first_scale = normalising_scale(sum3(load_vec(e, frame + 0x80)), zero, half_f32, three);
    store_vec(e, frame + 0x90, [half_f32, 0.0, 0.0, 0.0]);
    let second_sum = sum3(load_vec(e, frame + 0x130));
    let first_unit = mul4(splat(first_scale), load_vec(e, frame + 0xb0));
    store_vec(e, frame + 0x170, [three, 0.0, 0.0, 0.0]);
    let first_unit = bits_xor(first_unit, load_bits(e, SIGN_BITS_XYZ));
    let second_scale = normalising_scale(second_sum, zero, half_f32, three);
    let second_unit = mul4(splat(second_scale), load_vec(e, frame + 0xa0));
    let current = sum3(mul4(first_unit, second_unit));
    store_vec(e, frame + 0x80, [zero, 0.0, 0.0, 0.0]);
    let second_model = typed_call!(FAMILY,0x00cd_ad80, crate::havok::object_ops::hkapose::accessing_a_bone_model_transform_marks_its_children_or_descendants(e, Ptr::new(pose), second_bone, 1u32));
    let rotation = second_model + 0x10;
    copy_vec(e, rotation, frame + 0x20);
    let half = rotate_half(e, load_vec(e, frame + 0x20), load_vec(e, setup + 0x10));
    let axis = add4(half, half);
    let estimate = rsqrt_estimate(sum3(mul4(axis, axis)));
    store_vec(e, frame + 0xa0, mul4(splat(estimate), axis));
    let wanted = crate::native::to_float(f64::from(typed_call!(
        FAMILY,
        0x00c7_4a70,
        crate::havok::maths::acos(e, x87_quiet(cosine))
    )));
    let now = f64::from(typed_call!(
        FAMILY,
        0x00c7_4a70,
        crate::havok::maths::acos(e, x87_quiet(current))
    ));
    let difference = crate::native::to_float(f64::from(x87_quiet(wanted)) - now);
    let gain = x87_quiet(e.mem.f32(setup + 0x2c));
    let angle = crate::native::to_float(f64::from(x87_quiet(difference)) * f64::from(gain));
    typed_call!(
        FAMILY,
        0x00cb_2450,
        crate::havok::world::set_axis_angle(
            e,
            Ptr::new(frame + 0xb0),
            Ptr::new(frame + 0xa0),
            x87_quiet(angle)
        )
    );
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(rotation),
            Ptr::new(frame + 0xb0),
            Ptr::new(frame + 0x20)
        )
    );
    typed_call!(
        FAMILY,
        0x0056_11c0,
        crate::havok::maths::normalize(e, Ptr::new(rotation))
    );
}
fn relative_transform(e: &mut Engine, frame: u32, parent: u32, child: u32, out: u32) {
    let rotation = load_vec(e, parent + 0x10);
    let half = inverse_rotate_half(e, rotation, load_vec(e, parent));
    let negated = bits_xor(add4(half, half), load_bits(e, SIGN_BITS));
    let inverse_rotation = bits_xor(load_vec(e, parent + 0x10), load_bits(e, SIGN_BITS_XYZ));
    let scale = inverse_scale(e, load_vec(e, parent + 0x20));
    store_vec(e, frame + 0x70, scale);
    let moved = rotate_and_move(e, inverse_rotation, load_vec(e, child), negated);
    store_vec(e, frame + 0x50, negated);
    store_vec(e, frame + 0x60, inverse_rotation);
    store_vec(e, out, moved);
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(out + 0x10),
            Ptr::new(frame + 0x60),
            Ptr::new(child + 0x10)
        )
    );
    let scaled = mul4(load_vec(e, child + 0x20), load_vec(e, frame + 0x70));
    store_vec(e, out + 0x20, scaled);
}
fn set_bone_model_space(e: &mut Engine, frame: u32, pose: u32, bone: i32, orphan: OrphanCopy) {
    let count = e.mem.u32(e.mem.u32(pose) + 0x1c) as i32;
    let at = flag_word(e, pose, bone);
    let word = e.mem.u32(at);
    e.mem.set_u32(at, word | 4);
    let mut index = bone.wrapping_add(1);
    while index < count {
        let parents = e.mem.u32(e.mem.u32(pose) + 0xc);
        let parent = e
            .mem
            .u16(parents.wrapping_add((index as u32).wrapping_mul(2)));
        if parent != 0xffff && e.mem.u8(flag_word(e, pose, i32::from(parent as i16))) & 4 != 0 {
            if e.mem.u8(flag_word(e, pose, index)) & 1 != 0 {
                let offset = transform_offset(index);
                if parent == 0xffff {
                    let model = e.mem.u32(pose + 0x10).wrapping_add(offset);
                    let local = e.mem.u32(pose + 4).wrapping_add(offset);
                    if orphan == OrphanCopy::ByCall {
                        e.call(COPY_TRANSFORM, &args![local, model]);
                    } else {
                        for part in [0, 0x10, 0x20] {
                            copy_vec(e, model + part, local + part);
                        }
                    }
                } else {
                    update_local(e, frame, pose, offset, i32::from(parent as i16));
                }
                let at = flag_word(e, pose, index);
                let word = e.mem.u32(at);
                e.mem.set_u32(at, word & 0xffff_fffe);
            }
            let at = flag_word(e, pose, index);
            let word = e.mem.u32(at);
            e.mem.set_u32(at, word | 4);
            e.mem.set_u8(pose + 0x28, 0);
        }
        index += 1;
    }
    let mut index = bone.wrapping_add(1);
    while index < count {
        let at = flag_word(e, pose, index);
        let word = e.mem.u32(at);
        if word & 4 != 0 {
            e.mem.set_u32(at, (word & 0xffff_fffb) | 2);
        }
        index += 1;
    }
    let model = e.mem.u32(pose + 0x10).wrapping_add(transform_offset(bone));
    for part in [0, 0x10, 0x20] {
        copy_vec(e, frame + 0x50 + part, model + part);
    }
    let at = flag_word(e, pose, bone);
    e.mem.set_u32(at, 1);
    e.mem.set_u8(pose + 0x29, 0);
}
fn setup_bone(e: &Engine, setup: u32, offset: u32) -> i32 {
    i32::from(e.mem.i16(setup + offset))
}
const COPY_TRANSFORM: u32 = 0x00c6_cd30;
const LABEL_FIX_DIRECTION: u32 = 0x010c_b658;
const LABEL_FIX_LENGTH: u32 = 0x010c_b668;
const MINUS_TWO_F64: u32 = 0x0106_d4c8;
const SIGN_BITS: u32 = 0x010c_44d0;
const SIGN_BITS_XYZ: u32 = 0x010c_4c00;
const X87_SQRT: u32 = 0x00ec_6040;
fn bits_xor(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ mask[lane]))
}
fn clamp_to_lower(value: f64, lower: f64) -> f64 {
    if value < lower {
        lower
    } else {
        value
    }
}
fn clamp_to_upper(cosine: f64, upper: f64) -> f64 {
    if cosine > upper {
        upper
    } else {
        cosine
    }
}
fn flag_word(e: &Engine, pose: u32, bone: i32) -> u32 {
    e.mem
        .u32(pose + 0x1c)
        .wrapping_add((bone as u32).wrapping_mul(4))
}
fn inverse_rotate_half(e: &Engine, q: Vec4, v: Vec4) -> Vec4 {
    let dot = sum3(mul4(v, q));
    let cross = sub4(
        mul4(shufps(v, v, 0xc9), shufps(q, q, 0xd2)),
        mul4(shufps(v, v, 0xd2), shufps(q, q, 0xc9)),
    );
    let w = shufps(q, q, 0xff);
    let scaled = mul4(cross, w);
    let half = mul4(add4(mul4(w, w), load_vec(e, MINUS_HALF_LANES)), v);
    add4(scaled, add4(half, mul4(splat(dot), q)))
}
fn inverse_scale(e: &Engine, scale: Vec4) -> Vec4 {
    let lanes = shufps(scale, unpckhps(scale, load_vec(e, ONE_LANES)), 0xc4);
    let reciprocal: Vec4 = std::array::from_fn(|lane| refined_reciprocal(lanes[lane]));
    bits_and(reciprocal, load_bits(e, MASK_XYZ))
}
fn transform_offset(bone: i32) -> u32 {
    (bone as u32).wrapping_mul(0x30)
}
fn update_local(e: &mut Engine, frame: u32, pose: u32, offset: u32, parent: i32) {
    let model = e.mem.u32(pose + 0x10);
    let parent_block = if e.mem.u8(flag_word(e, pose, parent)) & 2 != 0 {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(pose),
                parent
            )
        )
    } else {
        model.wrapping_add(transform_offset(parent))
    };
    let rotation = load_vec(e, parent_block + 0x10);
    let half = inverse_rotate_half(e, rotation, load_vec(e, parent_block));
    let negated = bits_xor(add4(half, half), load_bits(e, SIGN_BITS));
    let inverse_rotation = bits_xor(
        load_vec(e, parent_block + 0x10),
        load_bits(e, SIGN_BITS_XYZ),
    );
    let scale = inverse_scale(e, load_vec(e, parent_block + 0x20));
    store_vec(e, frame + 0xe0, scale);
    let own = model.wrapping_add(offset);
    let local = e.mem.u32(pose + 4).wrapping_add(offset);
    let moved = rotate_and_move(e, inverse_rotation, load_vec(e, own), negated);
    store_vec(e, frame + 0xc0, negated);
    store_vec(e, frame + 0xd0, inverse_rotation);
    store_vec(e, local, moved);
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(local + 0x10),
            Ptr::new(frame + 0xd0),
            Ptr::new(own + 0x10)
        )
    );
    let scaled = mul4(load_vec(e, own + 0x20), load_vec(e, frame + 0xe0));
    store_vec(e, local + 0x20, scaled);
}
const MASK_XYZ: u32 = 0x010c_4c10;
const MINUS_HALF_LANES: u32 = 0x010c_71e0;
const ONE_LANES: u32 = 0x010c_7170;
fn bits_and(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() & mask[lane]))
}
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn rotate_and_move(e: &Engine, q: Vec4, v: Vec4, t: Vec4) -> Vec4 {
    let half = rotate_half(e, q, v);
    add4(add4(half, half), t)
}
fn rotate_half(e: &Engine, q: Vec4, v: Vec4) -> Vec4 {
    let dot = dot3(q, v);
    let cross = sub4(
        mul4(rotate_lanes_c9(q), rotate_lanes_d2(v)),
        mul4(rotate_lanes_d2(q), rotate_lanes_c9(v)),
    );
    let w = splat(q[3]);
    let scaled = mul4(cross, w);
    let half = mul4(add4(mul4(w, w), load_vec(e, NEG_HALF_LANES)), v);
    let along = mul4(splat(dot), q);
    add4(scaled, add4(half, along))
}
const NEG_HALF_LANES: u32 = 0x010c_71e0;
fn rotate_lanes_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn rotate_lanes_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}
fn splat(x: f32) -> Vec4 {
    [x; 4]
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

fn normalising_scale(sum: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let value = (half * estimate) * (three - (sum * estimate) * estimate);
    if sum == zero {
        0.0
    } else {
        value
    }
}
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn refined_reciprocal(x: f32) -> f32 {
    let r = rcp_estimate(x);
    (r + r) - (r * x) * r
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}
// Typed from 00cdbae0
pub fn hka_two_joints_ik_solver_solve(e: &mut Engine, result: u32, setup: u32, pose: u32) -> u32 {
    profile_start_record(e, LABEL_SOLVER, LABEL_INIT);
    if e.mem.u8(setup + 0x80) != 0 || e.mem.u8(setup + 0x81) != 0 {
        e.with_stack(FRAME_SIZE, |e, block| {
            let frame = (block.addr() + 0xf) & !0xf;
            solve_in_frame(e, frame, setup, pose);
        });
    }
    e.mem.set_u8(result, 1);
    result
}
#[derive(Clone, Copy, PartialEq)]
enum OrphanCopy {
    Inline,
    ByCall,
}
