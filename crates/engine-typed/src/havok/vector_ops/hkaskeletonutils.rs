use super::{add_lanes, load_bits, load_vec, mul, shufps, store_bits, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
const SKELETON_BONES: u32 = 0x18;
const SKELETON_BONE_COUNT: u32 = 0x1c;
const STRING_COMPARE: u32 = 0x00cb_0fe0;
fn sign_extend(value: u16) -> i32 {
    i32::from(value as i16)
}
const MEMSET: u32 = 0x00ec_61c0;
fn parent_word(e: &Engine, skeleton: u32, index: i32) -> u16 {
    let parents = e.mem.u32(skeleton + SKELETON_PARENTS);
    e.mem
        .u16(parents.wrapping_add((index as u32).wrapping_mul(2)))
}
const SKELETON_PARENTS: u32 = 0xc;

fn transform_at(base: u32, index: i32) -> u32 {
    base.wrapping_add(index.wrapping_mul(TRANSFORM_SIZE) as u32)
}
const TRANSFORM_SIZE: i32 = 0x30;
const ONES: u32 = 0x010c_7170;

const HALF_VECTOR: u32 = 0x010c_71d0;
const THREE_VECTOR: u32 = 0x010c_71c0;
fn sum4(v: Vec4) -> f32 {
    (v[3] + v[1]) + (v[2] + v[0])
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;
fn normalising_scale(sum: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let value = (half * estimate) * (three - (sum * estimate) * estimate);
    if sum == zero {
        0.0
    } else {
        value
    }
}
fn compose_translation_and_rotation(e: &mut Engine, parent: u32, local: u32, out: u32) {
    let bias = load_vec(e, ROTATION_BIAS);
    let rotation = load_vec(e, parent + 0x10);
    let translation = load_vec(e, local);
    let moved = rotate_twice(cross(rotation, translation), translation, rotation, bias);
    let parent_translation = load_vec(e, parent);
    store_vec(e, out, add_lanes(moved, parent_translation));
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(out + 0x10),
            Ptr::new(parent + 0x10),
            Ptr::new(local + 0x10)
        )
    );
}
const ROTATION_BIAS: u32 = 0x010c_71e0;

fn cross(r: Vec4, v: Vec4) -> Vec4 {
    let minus = mul(shufps(v, v, 0xc9), shufps(r, r, 0xd2));
    let plus = mul(shufps(v, v, 0xd2), shufps(r, r, 0xc9));
    sub(plus, minus)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn rotate_twice(cross_term: Vec4, v: Vec4, q: Vec4, bias: Vec4) -> Vec4 {
    let dot = sum3(mul(q, v));
    let w = splat(q, 3);
    let weighted = add_lanes(mul(w, w), bias);
    let r = add_lanes(
        mul(cross_term, w),
        add_lanes(mul(weighted, v), mul([dot; 4], q)),
    );
    add_lanes(r, r)
}
fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}

const IDENTITY_TRANSFORM: u32 = 0x0126_8700;
fn inverse_compose(e: &mut Engine, a: u32, b: u32, out: u32) {
    let bias = load_vec(e, ROTATION_BIAS);
    let translation = load_vec(e, a);
    let rotation = load_vec(e, a + 0x10);
    let scale = load_vec(e, a + 0x20);
    let forward = sub(
        mul(
            shufps(translation, translation, 0xc9),
            shufps(rotation, rotation, 0xd2),
        ),
        mul(
            shufps(translation, translation, 0xd2),
            shufps(rotation, rotation, 0xc9),
        ),
    );
    let moved = rotate_twice(forward, translation, rotation, bias);
    let negated = xor_bits(moved, load_bits(e, SIGN_MASK));
    let conjugate = xor_bits(load_vec(e, a + 0x10), load_bits(e, CONJUGATE_MASK));
    let ones = load_vec(e, ONES);
    let reciprocal_input = shufps(scale, unpckhps(scale, ones), 0xc4);
    let inverse_scale = and_bits(
        reciprocal_input.map(refined_reciprocal),
        load_bits(e, XYZ_MASK),
    );
    let b_translation = load_vec(e, b);
    let backward = rotate_twice(
        cross(conjugate, b_translation),
        b_translation,
        conjugate,
        bias,
    );
    store_vec(e, out, add_lanes(backward, negated));
    e.with_stack(0x10, |e, copy| {
        store_vec(e, copy.addr(), conjugate);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(out + 0x10),
                Ptr::new(copy.addr()),
                Ptr::new(b + 0x10)
            )
        );
    });
    let b_scale = load_vec(e, b + 0x20);
    store_vec(e, out + 0x20, mul(b_scale, inverse_scale));
}
const CONJUGATE_MASK: u32 = 0x010c_4c00;
const SIGN_MASK: u32 = 0x010c_44d0;
const XYZ_MASK: u32 = 0x010c_4c10;
fn and_bits(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() & mask[lane]))
}
fn refined_reciprocal(x: f32) -> f32 {
    let r = rcp_estimate(x);
    (r + r) - (r * x) * r
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn xor_bits(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ mask[lane]))
}
const SKELETON_REFERENCE_POSE: u32 = 0x24;
fn push_back_word(e: &mut Engine, array: u32, value: u16) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 2u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u16(data.wrapping_add(size.wrapping_mul(2)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const LENGTH_EPSILON: u32 = 0x0104_da4c;
const MINUS_ONE: u32 = 0x0101_2054;
const ONES_INTERPOLATE: u32 = 0x010e_c7f0;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const ARRAY_INSERT: u32 = 0x00cd_e920;
// Typed from 00cdd390
pub fn hka_skeleton_utils_find_bone_with_name(
    e: &mut Engine,
    skeleton: Ptr,
    name: u32,
    compare: u32,
) -> u32 {
    let skeleton = skeleton.addr();
    let compare = if compare == 0 {
        STRING_COMPARE
    } else {
        compare
    };
    let count = e.mem.i32(skeleton + SKELETON_BONE_COUNT);
    let mut index: u16 = 0;
    if count <= 0 {
        return u32::MAX;
    }
    loop {
        let bones = e.mem.u32(skeleton + SKELETON_BONES);
        let bone_name = e
            .mem
            .u32(bones.wrapping_add((sign_extend(index) as u32).wrapping_mul(8)))
            & 0xffff_fffe;
        if e.call(compare, &args![name, bone_name]).u32() == 0 {
            return u32::from(index);
        }
        index = index.wrapping_add(1);
        if sign_extend(index) >= count {
            return u32::MAX;
        }
    }
}

// Typed from 00cdd410
pub fn marks_the_bones_below_a_bone(
    e: &mut Engine,
    skeleton: Ptr,
    count: i32,
    buffer: u32,
    last: u8,
) {
    let skeleton = skeleton.addr();
    if count > 0 {
        e.call(MEMSET, &args![buffer, 0u32, count]);
    }
    let first = count.wrapping_add(1);
    let marker = buffer.wrapping_add(count as u32);
    e.mem.set_u8(marker, 1);
    let mut bone = first;
    while bone < e.mem.i32(skeleton + SKELETON_BONE_COUNT) {
        let parent = parent_word(e, skeleton, bone);
        let marked =
            parent as i16 >= 0 && e.mem.u8(buffer.wrapping_add(sign_extend(parent) as u32)) != 0;
        e.mem
            .set_u8(buffer.wrapping_add(bone as u32), u8::from(marked));
        bone += 1;
    }
    e.mem.set_u8(marker, last);
}

// Typed from 00cdd480
pub fn interpolates_each_pair_with_its_weight(
    e: &mut Engine,
    count: u32,
    from_a: u32,
    from_b: u32,
    weights: u32,
    out: u32,
) {
    for i in 0..count {
        let weight = e.mem.u32(weights.wrapping_add(i.wrapping_mul(4)));
        let offset = i.wrapping_mul(0x30);
        e.with_stack(0x10, |e, vector| {
            store_bits(e, vector.addr(), [weight, 0, 0, 0]);
            typed_call!(
                FAMILY,
                0x00cd_e740,
                crate::havok::vector_ops::hkaskeletonutils::interpolates_two_transforms(
                    e,
                    from_a.wrapping_add(offset),
                    from_b.wrapping_add(offset),
                    vector.addr(),
                    out.wrapping_add(offset)
                )
            );
        });
    }
}

// Typed from 00cdd4f0
pub fn interpolates_each_pair_with_one_weight(
    e: &mut Engine,
    count: u32,
    from_a: u32,
    from_b: u32,
    weight: f32,
    out: u32,
) {
    e.with_stack(0x10, |e, vector| {
        store_bits(e, vector.addr(), [weight.to_bits(), 0, 0, 0]);
        for i in 0..count {
            let offset = i.wrapping_mul(0x30);
            typed_call!(
                FAMILY,
                0x00cd_e740,
                crate::havok::vector_ops::hkaskeletonutils::interpolates_two_transforms(
                    e,
                    from_a.wrapping_add(offset),
                    from_b.wrapping_add(offset),
                    vector.addr(),
                    out.wrapping_add(offset)
                )
            );
        }
    });
}

// Typed from 00cdd550
pub fn interpolates_the_transforms_picked_by_index(
    e: &mut Engine,
    count: u32,
    indices: u32,
    from_a: u32,
    from_b: u32,
    weight: f32,
    out: u32,
) {
    e.with_stack(0x10, |e, vector| {
        store_bits(e, vector.addr(), [weight.to_bits(), 0, 0, 0]);
        for i in 0..count {
            let index = e.mem.i16(indices.wrapping_add(i.wrapping_mul(2)));
            let offset = transform_at(0, i32::from(index));
            typed_call!(
                FAMILY,
                0x00cd_e740,
                crate::havok::vector_ops::hkaskeletonutils::interpolates_two_transforms(
                    e,
                    from_a.wrapping_add(offset),
                    from_b.wrapping_add(offset),
                    vector.addr(),
                    out.wrapping_add(offset)
                )
            );
        }
    });
}

// Typed from 00cdd600
pub fn multiplies_the_scales_up_the_parents(
    e: &mut Engine,
    skeleton: Ptr,
    transforms: u32,
    index: i32,
    out: u32,
) {
    let skeleton = skeleton.addr();
    let mut product = load_vec(e, ONES);
    let mut index = index;
    if index != -1 {
        let parents = e.mem.u32(skeleton + SKELETON_PARENTS);
        loop {
            let scale = load_vec(e, transform_at(transforms, index).wrapping_add(0x20));
            product = mul(scale, product);
            index = sign_extend(
                e.mem
                    .u16(parents.wrapping_add((index as u32).wrapping_mul(2))),
            );
            if index == -1 {
                break;
            }
        }
    }
    store_vec(e, out, product);
}

// Typed from 00cdd660
pub fn normalises_the_rotations_in_groups_of_four_and_a_tail(
    e: &mut Engine,
    transforms: u32,
    count: i32,
) {
    let groups = (count.wrapping_add((count >> 31) & 3) >> 2) as u32;
    let mut cursor = transforms;
    for _ in 0..groups {
        let quaternions: [Vec4; 4] = std::array::from_fn(|k| {
            load_vec(
                e,
                cursor.wrapping_add(
                    0x10 + 0x30 * u32::try_from(k).expect("index fits in a game word"),
                ),
            )
        });
        let squares = quaternions.map(|q| sum4(mul(q, q)));
        let estimates = squares.map(rsqrt_estimate);
        let three = load_vec(e, THREE_VECTOR);
        let half = load_vec(e, HALF_VECTOR);
        let scales: Vec4 = std::array::from_fn(|k| {
            let r = estimates[k];
            (three[k] - (r * squares[k]) * r) * (half[k] * r)
        });
        for (k, quaternion) in quaternions.into_iter().enumerate() {
            let at = cursor
                .wrapping_add(0x10 + 0x30 * u32::try_from(k).expect("index fits in a game word"));
            store_vec(e, at, mul([scales[k]; 4], quaternion));
        }
        cursor = cursor.wrapping_add(0xc0);
    }
    let mut tail = (count as u32 & 0x8000_0003) as i32;
    if tail < 0 {
        tail = (tail.wrapping_sub(1) | -4).wrapping_add(1);
    }
    if tail != 0 {
        let zero = e.mem.f32(ZERO_F32);
        let three = e.mem.f32(THREE_F32);
        let half = e.mem.f32(HALF_F32);
        let mut at = cursor.wrapping_add(0x10);
        for _ in 0..tail as u32 {
            let quaternion = load_vec(e, at);
            let scale = normalising_scale(sum4(mul(quaternion, quaternion)), zero, half, three);
            store_vec(e, at, mul([scale; 4], quaternion));
            at = at.wrapping_add(0x30);
        }
    }
}

// Typed from 00cddad0
pub fn hka_skeleton_utils_transform_local_pose_to_world_pose(
    e: &mut Engine,
    count: i32,
    parents: u32,
    root: u32,
    local: u32,
    out: u32,
) {
    for i in 0..count {
        let parent_index = sign_extend(e.mem.u16(parents.wrapping_add((i as u32).wrapping_mul(2))));
        let parent = if parent_index == -1 {
            root
        } else {
            transform_at(out, parent_index)
        };
        let local_i = transform_at(local, i);
        let out_i = transform_at(out, i);
        compose_translation_and_rotation(e, parent, local_i, out_i);
        let scale = mul(load_vec(e, local_i + 0x20), load_vec(e, parent + 0x20));
        store_vec(e, out_i + 0x20, scale);
    }
}

// Typed from 00cddbf0
pub fn composes_a_bone_with_all_its_ancestors(
    e: &mut Engine,
    index: i32,
    parents: u32,
    transforms: u32,
    out: u32,
) {
    let source = transform_at(transforms, index);
    for offset in [0, 0x10, 0x20] {
        let word = load_bits(e, source + offset);
        store_bits(e, out + offset, word);
    }
    let mut ancestor = sign_extend(
        e.mem
            .u16(parents.wrapping_add((index as u32).wrapping_mul(2))),
    );
    while ancestor >= 0 {
        let parent = transform_at(transforms, ancestor);
        compose_translation_and_rotation(e, parent, out, out);
        let scale = mul(load_vec(e, parent + 0x20), load_vec(e, out + 0x20));
        store_vec(e, out + 0x20, scale);
        ancestor = sign_extend(
            e.mem
                .u16(parents.wrapping_add((ancestor as u32).wrapping_mul(2))),
        );
    }
}

// Typed from 00cddcf0
pub fn hka_skeleton_utils_transform_local_pose_to_model_pose(
    e: &mut Engine,
    count: i32,
    parents: u32,
    local: u32,
    out: u32,
) {
    typed_call!(FAMILY,0x00cd_dad0, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_transform_local_pose_to_world_pose(e, count, parents, IDENTITY_TRANSFORM, local, out));
}

// Typed from 00cddd20
pub fn hka_skeleton_utils_transform_world_pose_to_local_pose(
    e: &mut Engine,
    count: i32,
    parents: u32,
    root: u32,
    world: u32,
    out: u32,
) {
    for i in 0..count {
        let parent_index = sign_extend(e.mem.u16(parents.wrapping_add((i as u32).wrapping_mul(2))));
        let parent = if parent_index == -1 {
            root
        } else {
            transform_at(world, parent_index)
        };
        inverse_compose(e, parent, transform_at(world, i), transform_at(out, i));
    }
}

// Typed from 00cddf20
pub fn composes_one_transform_with_each_pose(
    e: &mut Engine,
    count: i32,
    base: u32,
    poses: u32,
    out: u32,
) {
    for i in 0..count {
        let pose = transform_at(poses, i);
        let out_i = transform_at(out, i);
        compose_translation_and_rotation(e, base, pose, out_i);
        let scale = mul(load_vec(e, pose + 0x20), load_vec(e, base + 0x20));
        store_vec(e, out_i + 0x20, scale);
    }
}

// Typed from 00cde010
pub fn removes_one_transform_from_each_pose(
    e: &mut Engine,
    count: i32,
    base: u32,
    poses: u32,
    out: u32,
) {
    for i in 0..count {
        inverse_compose(e, base, transform_at(poses, i), transform_at(out, i));
    }
}

// Typed from 00cde1d0
pub fn places_the_flagged_bones_by_their_reference_translation(
    e: &mut Engine,
    skeleton: Ptr,
    poses: u32,
) {
    let skeleton = skeleton.addr();
    let count = e.mem.i32(skeleton + SKELETON_BONE_COUNT);
    for i in 0..count {
        let bones = e.mem.u32(skeleton + SKELETON_BONES);
        let flag = e.mem.u8(bones
            .wrapping_add((i as u32).wrapping_mul(8))
            .wrapping_add(4));
        let parent = parent_word(e, skeleton, i);
        if flag == 0 {
            continue;
        }
        let reference = e.mem.u32(skeleton + SKELETON_REFERENCE_POSE);
        let reference = transform_at(reference, i);
        let out_i = transform_at(poses, i);
        if parent == 0xffff {
            let translation = load_bits(e, reference);
            store_bits(e, out_i, translation);
        } else {
            let parent_pose = transform_at(poses, sign_extend(parent));
            let bias = load_vec(e, ROTATION_BIAS);
            let translation = load_vec(e, reference);
            let rotation = load_vec(e, parent_pose + 0x10);
            let moved = rotate_twice(cross(rotation, translation), translation, rotation, bias);
            store_vec(e, out_i, moved);
            let sum = add_lanes(load_vec(e, out_i), load_vec(e, parent_pose));
            store_vec(e, out_i, sum);
        }
    }
}

// Typed from 00cde2d0
pub fn writes_the_flagged_bones_to_another_pose(
    e: &mut Engine,
    skeleton: Ptr,
    poses: u32,
    out: u32,
) {
    let skeleton = skeleton.addr();
    let count = e.mem.i32(skeleton + SKELETON_BONE_COUNT);
    for i in 0..count {
        let bones = e.mem.u32(skeleton + SKELETON_BONES);
        let flag = e.mem.u8(bones
            .wrapping_add((i as u32).wrapping_mul(8))
            .wrapping_add(4));
        let parent = parent_word(e, skeleton, i);
        if flag == 0 {
            continue;
        }
        let pose = transform_at(poses, i);
        let out_i = transform_at(out, i);
        if parent == 0xffff {
            let translation = load_bits(e, pose);
            store_bits(e, out_i, translation);
        } else {
            let parent_out = transform_at(out, sign_extend(parent));
            let bias = load_vec(e, ROTATION_BIAS);
            let translation = load_vec(e, pose);
            let rotation = load_vec(e, parent_out + 0x10);
            let moved = rotate_twice(cross(rotation, translation), translation, rotation, bias);
            let parent_translation = load_vec(e, parent_out);
            store_vec(e, out_i, add_lanes(moved, parent_translation));
        }
    }
}

// Typed from 00cde3d0
pub fn hka_skeleton_utils_get_bone_chain(
    e: &mut Engine,
    found: u32,
    skeleton: Ptr,
    stop: u32,
    start: u32,
    chain: u32,
) -> u32 {
    let skeleton = skeleton.addr();
    e.with_stack(8, |e, slots| {
        let start_slot = slots.addr();
        let stop_slot = slots.addr() + 4;
        e.mem.set_u32(stop_slot, stop);
        let mut bone = start & 0xffff;
        e.mem.set_u32(start_slot, bone);
        if (u16::from_le_bytes([bone.to_le_bytes()[0], bone.to_le_bytes()[1]]) as i16) > 0 {
            loop {
                if u16::from_le_bytes([bone.to_le_bytes()[0], bone.to_le_bytes()[1]])
                    == u16::from_le_bytes([stop.to_le_bytes()[0], stop.to_le_bytes()[1]])
                {
                    break;
                }
                let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                let allocator = e.mem.u32(router + 0x10);
                typed_call!(FAMILY,0x00cd_e940, crate::havok::vector_ops::hkaskeletonutils::pushes_one_element_through_the_array_insert(e, Ptr::new(chain), allocator, 0u32, start_slot));
                bone = u32::from(parent_word(
                    e,
                    skeleton,
                    sign_extend(u16::from_le_bytes([
                        bone.to_le_bytes()[0],
                        bone.to_le_bytes()[1],
                    ])),
                ));
                e.mem.set_u32(start_slot, bone);
                if (u16::from_le_bytes([bone.to_le_bytes()[0], bone.to_le_bytes()[1]]) as i16) <= 0
                {
                    break;
                }
            }
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(FAMILY,0x00cd_e940, crate::havok::vector_ops::hkaskeletonutils::pushes_one_element_through_the_array_insert(e, Ptr::new(chain), allocator, 0u32, stop_slot));
        e.mem.set_u8(
            found,
            u8::from(
                u16::from_le_bytes([bone.to_le_bytes()[0], bone.to_le_bytes()[1]]) as i16 >= 0,
            ),
        );
    });
    found
}

// Typed from 00cde450
pub fn hka_skeleton_utils_get_descendants(
    e: &mut Engine,
    skeleton: Ptr,
    bone: u32,
    out: u32,
    include_bone: bool,
) {
    let skeleton = skeleton.addr();
    e.with_stack(0x10, |e, local| {
        // The local array: data, size, capacity and flags; then the saved stack pointer.
        let local = local.addr();
        let (data_at, size_at, flags_at, saved_at) = (local, local + 4, local + 8, local + 12);
        e.mem.set_u32(data_at, 0);
        e.mem.set_u32(size_at, 0);
        e.mem.set_u32(flags_at, 0x8000_0000);
        let count = e.mem.i32(skeleton + SKELETON_BONE_COUNT);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let saved = e.mem.u32(router);
        let reserved = (count as u32).wrapping_add(0x7f) & 0xffff_ff80;
        e.mem.set_u32(router, saved.wrapping_add(reserved));
        e.mem.set_u32(flags_at, count as u32 | 0x8000_0000);
        let count = e.mem.i32(skeleton + SKELETON_BONE_COUNT);
        e.mem.set_u32(data_at, saved);
        e.mem.set_u32(saved_at, saved);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(flags_at) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if count < doubled { doubled } else { count };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(local),
                    wanted,
                    1u32 as i32
                )
            );
        }
        let size = e.mem.i32(size_at);
        let data = e.mem.u32(data_at);
        let missing = count.wrapping_sub(size);
        if missing > 0 {
            e.call(
                MEMSET,
                &args![data.wrapping_add(size as u32), 0u32, missing],
            );
        }
        e.mem.set_u32(size_at, count as u32);
        let mut index = bone;
        if include_bone {
            push_back_word(
                e,
                out,
                u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
            );
        }
        let marks = e.mem.u32(data_at);
        e.mem.set_u8(
            marks.wrapping_add(sign_extend(u16::from_le_bytes([
                index.to_le_bytes()[0],
                index.to_le_bytes()[1],
            ])) as u32),
            1,
        );
        index = u32::from(
            (u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]])).wrapping_add(1),
        );
        let mut current = sign_extend(u16::from_le_bytes([
            index.to_le_bytes()[0],
            index.to_le_bytes()[1],
        ]));
        let mut marks = e.mem.u32(data_at);
        if current < e.mem.i32(skeleton + SKELETON_BONE_COUNT) {
            loop {
                let parent = parent_word(e, skeleton, current);
                if parent != 0xffff && e.mem.u8(marks.wrapping_add(sign_extend(parent) as u32)) != 0
                {
                    e.mem.set_u8(marks.wrapping_add(current as u32), 1);
                    push_back_word(
                        e,
                        out,
                        u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
                    );
                    marks = e.mem.u32(data_at);
                }
                index = index.wrapping_add(1);
                current = sign_extend(u16::from_le_bytes([
                    index.to_le_bytes()[0],
                    index.to_le_bytes()[1],
                ]));
                if current >= e.mem.i32(skeleton + SKELETON_BONE_COUNT) {
                    break;
                }
            }
        }
        if saved == marks {
            e.mem.set_u32(size_at, 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, saved);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let flags = e.mem.u32(flags_at);
        e.mem.set_u32(size_at, 0);
        if (flags as i32) >= 0 {
            let data = e.mem.u32(data_at);
            e.vcall(allocator, 0x10, &args![data, flags & 0x3fff_ffff]);
        }
    });
}

// Typed from 00cde740
pub fn interpolates_two_transforms(e: &mut Engine, from: u32, to: u32, weight: u32, out: u32) {
    let t = splat(load_vec(e, weight), 0);
    let ones = load_vec(e, ONES_INTERPOLATE);
    let from_translation = load_vec(e, from);
    let to_translation = load_vec(e, to);
    let translation = add_lanes(mul(sub(ones, t), from_translation), mul(to_translation, t));
    store_vec(e, out, translation);
    let from_rotation = load_vec(e, from + 0x10);
    let to_rotation = load_vec(e, to + 0x10);
    let dot = sum4(mul(from_rotation, to_rotation));
    let minus_one = e.mem.f32(MINUS_ONE);
    let to_rotation = if 0.0 > dot {
        mul([minus_one; 4], to_rotation)
    } else {
        to_rotation
    };
    let t = splat(load_vec(e, weight), 0);
    let ones = load_vec(e, ONES_INTERPOLATE);
    let rotation = add_lanes(mul(sub(ones, t), from_rotation), mul(t, to_rotation));
    store_vec(e, out + 0x10, rotation);
    let t = splat(load_vec(e, weight), 0);
    let ones = load_vec(e, ONES_INTERPOLATE);
    let scale = add_lanes(
        mul(sub(ones, t), load_vec(e, from + 0x20)),
        mul(load_vec(e, to + 0x20), t),
    );
    store_vec(e, out + 0x20, scale);
    let result = load_vec(e, out + 0x10);
    let epsilon = e.mem.f32(LENGTH_EPSILON);
    if epsilon > sum4(mul(result, result)) {
        let identity = load_bits(e, IDENTITY_QUATERNION);
        store_bits(e, out + 0x10, identity);
    } else {
        typed_call!(
            FAMILY,
            0x0056_11c0,
            crate::havok::maths::normalize(e, Ptr::new(out + 0x10))
        );
    }
}

// Typed from 00cde940
pub fn pushes_one_element_through_the_array_insert(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: u32,
    source: u32,
) {
    e.call(ARRAY_INSERT, &args![this, allocator, index, source, 1u32]);
}
