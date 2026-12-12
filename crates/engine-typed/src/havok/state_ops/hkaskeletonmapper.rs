use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn place_on(e: &mut Engine, parent: u32, child: u32, out: u32) {
    let moved = rotate_and_move(
        e,
        load_vec(e, parent + 0x10),
        load_vec(e, child),
        load_vec(e, parent),
    );
    store_vec(e, out, moved);
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(out + 0x10),
            Ptr::new(parent + 0x10),
            Ptr::new(child + 0x10)
        )
    );
    let scale = mul4(load_vec(e, parent + 0x20), load_vec(e, child + 0x20));
    store_vec(e, out + 0x20, scale);
}
fn transform(base: u32, index: i32) -> u32 {
    record(base, index, 0x30)
}
fn record(base: u32, index: i32, size: u32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(size))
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
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn rotate_lanes_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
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
fn bump_cursor(e: &mut Engine, bytes: u32) -> u32 {
    let router = router(e);
    let start = e.mem.u32(router);
    let size = bytes.wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, size.wrapping_add(start));
    start
}
fn restore_cursor(e: &mut Engine, start: u32) {
    let router = router(e);
    e.mem.set_u32(router, start);
}
fn router(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e))
}
fn inverse_transform(e: &Engine, transform: u32) -> [Vec4; 3] {
    let rotation = load_vec(e, transform + 0x10);
    let translation = load_vec(e, transform);
    let half = rotate_half(e, rotation, translation);
    let negated = xor_bits(add4(half, half), load_bits(e, SIGN_BITS));
    let inverse_rotation = xor_bits(rotation, load_bits(e, SIGN_BITS_XYZ));
    let scale = load_vec(e, transform + 0x20);
    let ones = load_vec(e, ONE_LANES);
    let lanes = shufps(scale, unpckhps(scale, ones), 0xc4);
    let mask = load_bits(e, MASK_XYZ);
    let inverse_scale: Vec4 = std::array::from_fn(|lane| {
        f32::from_bits(refined_reciprocal(lanes[lane]).to_bits() & mask[lane])
    });
    [negated, inverse_rotation, inverse_scale]
}
const MASK_XYZ: u32 = 0x010c_4c10;
const ONE_LANES: u32 = 0x010c_7170;
const SIGN_BITS: u32 = 0x010c_44d0;
const SIGN_BITS_XYZ: u32 = 0x010c_4c00;
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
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
const LABEL_CHAIN_MAPPINGS: u32 = 0x010c_b8f0;
const LABEL_END: u32 = 0x0107_6f38;
const LABEL_MAP_POSE_LOCAL_SPACE: u32 = 0x010c_b914;
const LABEL_SIMPLE_MAPPINGS: u32 = 0x010c_b900;
const NORMALISE_PAIR: u32 = 0x00ce_2a50;
const QUATERNION_BETWEEN: u32 = 0x00cd_9d10;
const QUATERNION_MULTIPLY_IN_PLACE: u32 = 0x00ce_0ca0;
const QUATERNION_PRODUCT: u32 = 0x00c7_4ac0;
fn pick(e: &Engine, array: u32, index: i32) -> i32 {
    word(e, record(array, index, 2))
}
fn pick_raw(e: &Engine, array: u32, index: i32) -> u16 {
    e.mem.u16(record(array, index, 2))
}
fn profile_begin(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 0xc, LABEL_INIT);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
fn word(e: &Engine, addr: u32) -> i32 {
    i32::from(e.mem.u16(addr) as i16)
}
const LABEL_INIT: u32 = 0x010c_6794;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const ZERO_F32: u32 = 0x0101_1d78;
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
const NOT_OWNED: u32 = 0x8000_0000;
fn push_word(e: &mut Engine, array: u32, value: u16) {
    let allocator = router_allocator(e);
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & CAPACITY_MASK {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 2u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u16(data + 2 * size, value);
    e.mem.set_u32(array + 4, size + 1);
}
fn release_words(e: &mut Engine, array: u32) {
    let allocator = router_allocator(e);
    let capacity_word = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity_word & NOT_OWNED == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity_word & CAPACITY_MASK).wrapping_mul(2)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
fn resize_words(e: &mut Engine, array: u32, count: i32) {
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < count {
        let wanted = count.max(capacity.wrapping_mul(2));
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                2u32 as i32
            )
        );
    }
    let size = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    for index in size..count.max(size) {
        e.mem.set_u16(record(data, index, 2), 0xffff);
    }
    e.mem.set_u32(array + 4, count as u32);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = router(e);
    e.mem.u32(router + 0x10)
}
const ASSIGN_DATA: u32 = 0x00ce_4ae0;
const VTABLE: u32 = 0x010c_b864;
fn copy_chain_record(e: &mut Engine, to: u32, from: u32) {
    for offset in [0, 2, 4, 6] {
        let value = e.mem.u16(from + offset);
        e.mem.set_u16(to + offset, value);
    }
    for offset in (0x10..0x70).step_by(0x10) {
        copy_vec(e, from + offset, to + offset);
    }
}
// Typed from 00ce2ca0
pub fn a_bone_is_placed_on_the_translation_of_the_other_with_the_scale_of_the_other(
    e: &mut Engine,
    _unused_1: u32,
    out: Ptr,
    a: Ptr,
    b: Ptr,
) {
    let (out, a, b) = (out.addr(), a.addr(), b.addr());
    let moved = add4(mul4(load_vec(e, a + 0x20), load_vec(e, b)), load_vec(e, a));
    store_vec(e, out, moved);
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(out + 0x10),
            Ptr::new(a + 0x10),
            Ptr::new(b + 0x10)
        )
    );
    copy_vec(e, b + 0x20, out + 0x20);
}

// Typed from 00ce2d10
pub fn without_parents_every_transform_is_put_on_the_one_of_the_same_index(
    e: &mut Engine,
    a: Ptr,
    b: Ptr,
    parents: Ptr,
    count: i32,
    out: Ptr,
) {
    let (a, b, parents, out) = (a.addr(), b.addr(), parents.addr(), out.addr());
    if parents == 0 {
        for index in 0..count.max(0) {
            place_on(
                e,
                transform(a, index),
                transform(b, index),
                transform(out, index),
            );
        }
        return;
    }
    e.with_stack(0x10, |e, scratch| {
        let scratch = scratch.addr();
        for i in 0..count.max(0) {
            let entry = e.mem.u16(parents + 2 * i as u32);
            if (entry as i16) < 0 {
                continue;
            }
            let index = i32::from(entry as i16);
            let parent = transform(a, index);
            let child = transform(b, i);
            let target = transform(out, index);
            let rotation = load_vec(e, parent + 0x10);
            let scale = load_vec(e, parent + 0x20);
            let translation = load_vec(e, parent);
            let half = rotate_half(e, rotation, load_vec(e, child));
            store_vec(e, target, add4(add4(half, half), translation));
            store_vec(e, scratch, rotation);
            typed_call!(
                FAMILY,
                0x00c6_6320,
                crate::havok::maths::quaternion_set_mul(
                    e,
                    Ptr::new(target + 0x10),
                    Ptr::new(scratch),
                    Ptr::new(child + 0x10)
                )
            );
            let scaled = mul4(load_vec(e, child + 0x20), scale);
            store_vec(e, target + 0x20, scaled);
        }
    });
}

// Typed from 00ce2f30
pub fn the_thunk_calls_the_placing_routine_with_the_same_arguments(
    e: &mut Engine,
    a: Ptr,
    b: Ptr,
    parents: Ptr,
    count: i32,
    out: Ptr,
) {
    typed_call!(FAMILY,0x00ce_2d10, crate::havok::state_ops::hkaskeletonmapper::without_parents_every_transform_is_put_on_the_one_of_the_same_index(e, a, b, parents, count, out));
}

// Typed from 00ce2f40
pub fn the_inverse_variant_builds_the_inverses_in_the_arena_and_gives_it_back(
    e: &mut Engine,
    a: Ptr,
    b: Ptr,
    parents: Ptr,
    count: i32,
    out: Ptr,
) {
    let start = bump_cursor(e, (count as u32).wrapping_mul(0x30));
    for index in 0..count.max(0) {
        let [translation, rotation, scale] = inverse_transform(e, transform(b.addr(), index));
        let target = transform(start, index);
        store_vec(e, target, translation);
        store_vec(e, target + 0x10, rotation);
        store_vec(e, target + 0x20, scale);
    }
    typed_call!(FAMILY,0x00ce_2d10, crate::havok::state_ops::hkaskeletonmapper::without_parents_every_transform_is_put_on_the_one_of_the_same_index(e, a, Ptr::new(start), parents, count, out));
    restore_cursor(e, start);
}

// Typed from 00ce3090
pub fn hka_skeleton_mapper_map_pose_local_space(
    e: &mut Engine,
    this: Ptr,
    pose_a: Ptr,
    pose_b: Ptr,
    map_a: Ptr,
    map_b: Ptr,
    convert: u8,
) {
    let me = this.addr();
    let (pose_a, pose_b, map_a, map_b) = (pose_a.addr(), pose_b.addr(), map_a.addr(), map_b.addr());
    profile_begin(e, LABEL_MAP_POSE_LOCAL_SPACE);
    profile_record(e, LABEL_SIMPLE_MAPPINGS);
    let partial = map_a != 0 && map_b != 0;
    let skeleton_a = e.mem.u32(me + 0x10);
    let count_a = e.mem.u32(skeleton_a + 0x1c);
    let start = bump_cursor(e, count_a.wrapping_mul(0x30));
    let source = if convert != 0 {
        let skeleton_a = e.mem.u32(me + 0x10);
        let count = e.mem.u32(skeleton_a + 0x1c);
        let reference = e.mem.u32(skeleton_a + 0x24);
        typed_call!(FAMILY,0x00ce_2f30, crate::havok::state_ops::hkaskeletonmapper::the_thunk_calls_the_placing_routine_with_the_same_arguments(e, Ptr::new(pose_a), Ptr::new(reference), Ptr::new(map_a), count as i32, Ptr::new(start)));
        start
    } else {
        pose_a
    };
    let simple_count = e.mem.i32(me + 0x1c);
    for index in 0..simple_count.max(0) {
        let entry = e
            .mem
            .u32(me + 0x18)
            .wrapping_add((index as u32).wrapping_mul(0x40));
        let mut bone_a = word(e, entry);
        let mut bone_b = word(e, entry + 2);
        if partial {
            bone_a = pick(e, map_a, bone_a);
            if bone_a < 0 {
                continue;
            }
            bone_b = pick(e, map_b, bone_b);
        }
        let unused = e.mem.u32(me + 0x74);
        typed_call!(FAMILY,0x00ce_2ca0, crate::havok::state_ops::hkaskeletonmapper::a_bone_is_placed_on_the_translation_of_the_other_with_the_scale_of_the_other(e, unused, Ptr::new(transform(pose_b, bone_b)), Ptr::new(entry + 0x10), Ptr::new(transform(source, bone_a))));
    }
    profile_record(e, LABEL_CHAIN_MAPPINGS);
    let chain_count = e.mem.i32(me + 0x28);
    if chain_count > 0 {
        e.with_stack(0x50, |e, frame| {
            let frame = frame.addr();
            let (vector_b, vector_a) = (frame, frame + 0x10);
            let (rotation, copy, product) = (frame + 0x20, frame + 0x30, frame + 0x40);
            for index in 0..chain_count {
                let entry = e
                    .mem
                    .u32(me + 0x24)
                    .wrapping_add((index as u32).wrapping_mul(0x70));
                let first_a = e.mem.u16(entry);
                let last_a = e.mem.u16(entry + 2);
                let first_b = e.mem.u16(entry + 4);
                let last_b = e.mem.u16(entry + 6);
                let mut length: f32 = e.global(ZERO_F32);
                let mut ok = true;
                let mut walked_a: Vec4 = [0.0; 4];
                if (last_a as i16) > (first_a as i16) {
                    let mut current = last_a;
                    let mut vector: Vec4 = [0.0; 4];
                    loop {
                        let bone = if partial {
                            pick_raw(e, map_a, i32::from(current as i16))
                        } else {
                            current
                        };
                        if (bone as i16) < 0 {
                            ok = false;
                            break;
                        }
                        let pose = transform(source, i32::from(bone as i16));
                        let translation = load_vec(e, pose);
                        vector = rotate_and_move(e, load_vec(e, pose + 0x10), vector, translation);
                        let skeleton_a = e.mem.u32(me + 0x10);
                        let parents = e.mem.u32(skeleton_a + 0xc);
                        current = pick_raw(e, parents, i32::from(current as i16));
                        length += dot3(translation, translation).sqrt();
                        if (current as i16) <= (first_a as i16) {
                            break;
                        }
                    }
                    walked_a = vector;
                }
                if partial && !(ok && pick(e, map_a, i32::from(first_a as i16)) >= 0) {
                    continue;
                }
                let scale = mul4(splat(length), load_vec(e, entry + 0x60));
                let mut walked_b: Vec4 = [0.0; 4];
                if (last_b as i16) > (first_b as i16) {
                    let mut current = last_b;
                    loop {
                        let bone = if partial {
                            pick(e, map_b, i32::from(current as i16))
                        } else {
                            i32::from(current as i16)
                        };
                        let pose = transform(pose_b, bone);
                        let scaled = mul4(scale, load_vec(e, pose));
                        store_vec(e, pose, scaled);
                        let rotation_of_bone = load_vec(e, pose + 0x10);
                        walked_b =
                            rotate_and_move(e, rotation_of_bone, walked_b, load_vec(e, pose));
                        let skeleton_b = e.mem.u32(me + 0x14);
                        let parents = e.mem.u32(skeleton_b + 0xc);
                        current = pick_raw(e, parents, i32::from(current as i16));
                        if (current as i16) <= (first_b as i16) {
                            break;
                        }
                    }
                }
                let mut start_a = i32::from(first_a as i16);
                let mut end_a = i32::from(last_a as i16);
                let mut start_b = i32::from(first_b as i16);
                let mut end_b = i32::from(last_b as i16);
                if partial {
                    start_a = pick(e, map_a, start_a);
                    end_a = pick(e, map_a, end_a);
                    end_b = pick(e, map_b, end_b);
                    start_b = pick(e, map_b, start_b);
                }
                let placed = transform(pose_b, start_b);
                let unused = e.mem.u32(me + 0x74);
                typed_call!(FAMILY,0x00ce_2ca0, crate::havok::state_ops::hkaskeletonmapper::a_bone_is_placed_on_the_translation_of_the_other_with_the_scale_of_the_other(e, unused, Ptr::new(placed), Ptr::new(entry + 0x10), Ptr::new(transform(source, start_a))));
                store_vec(e, vector_b, walked_b);
                store_vec(e, vector_a, walked_a);
                e.call(NORMALISE_PAIR, &args![vector_a, vector_b]);
                e.call(QUATERNION_BETWEEN, &args![rotation, vector_b, vector_a]);
                copy_vec(e, entry + 0x40, copy);
                e.call(QUATERNION_PRODUCT, &args![product, rotation, copy]);
                e.call(QUATERNION_MULTIPLY_IN_PLACE, &args![placed + 0x10, product]);
                typed_call!(FAMILY,0x00c6_6320, crate::havok::maths::quaternion_set_mul(e, Ptr::new(transform(pose_b, end_b) + 0x10), Ptr::new(entry + 0x50), Ptr::new(transform(source, end_a) + 0x10)));
            }
        });
    }
    if convert != 0 {
        let skeleton_b = e.mem.u32(me + 0x14);
        let count = e.mem.u32(skeleton_b + 0x1c);
        let reference = e.mem.u32(skeleton_b + 0x24);
        typed_call!(FAMILY,0x00ce_2f40, crate::havok::state_ops::hkaskeletonmapper::the_inverse_variant_builds_the_inverses_in_the_arena_and_gives_it_back(e, Ptr::new(pose_b), Ptr::new(reference), Ptr::new(map_b), count as i32, Ptr::new(pose_b)));
    }
    profile_record(e, LABEL_END);
    restore_cursor(e, start);
}

// Typed from 00ce35f0
pub fn hka_skeleton_mapper_initialize_binding_maps(
    e: &mut Engine,
    this: Ptr,
    bones_a: Ptr,
    slots_a: Ptr,
    slots_b: Ptr,
    bones_b: Ptr,
) {
    let (me, bones_a, slots_a, slots_b, bones_b) = (
        this.addr(),
        bones_a.addr(),
        slots_a.addr(),
        slots_b.addr(),
        bones_b.addr(),
    );
    let skeleton_a = e.mem.u32(me + 0x10);
    let skeleton_b = e.mem.u32(me + 0x14);
    e.mem.set_u32(slots_a + 4, 0);
    let count_a = e.mem.i32(skeleton_a + 0x1c);
    resize_words(e, slots_a, count_a);
    let mut position = 0i16;
    if e.mem.i32(bones_a + 0x14) > 0 {
        loop {
            let bone = word(
                e,
                e.mem.u32(bones_a + 0x10) + 2 * i32::from(position) as u32,
            );
            let target = e.mem.u32(slots_a);
            e.mem.set_u16(
                record(target, bone, 2),
                u16::from_le_bytes([position.to_le_bytes()[0], position.to_le_bytes()[1]]),
            );
            position = position.wrapping_add(1);
            if i32::from(position) >= e.mem.i32(bones_a + 0x14) {
                break;
            }
        }
    }
    e.mem.set_u32(bones_b + 4, 0);
    e.mem.set_u32(slots_b + 4, 0);
    let count_b = e.mem.i32(skeleton_b + 0x1c);
    resize_words(e, slots_b, count_b);
    let mut index = 0i16;
    if e.mem.i32(me + 0x1c) > 0 {
        loop {
            let entry = e
                .mem
                .u32(me + 0x18)
                .wrapping_add((i32::from(index) as u32).wrapping_mul(0x40));
            let bone = word(e, entry);
            let slot = e.mem.u16(record(e.mem.u32(slots_a), bone, 2)) as i16;
            if slot >= 0 {
                let mapped = e.mem.u16(entry + 2);
                push_word(e, bones_b, mapped);
            }
            index = index.wrapping_add(1);
            if i32::from(index) >= e.mem.i32(me + 0x1c) {
                break;
            }
        }
    }
    let mut chain = 0i16;
    if e.mem.i32(me + 0x28) > 0 {
        e.with_stack(0x20, |e, frame| {
            let frame = frame.addr();
            let (list_a, list_b, flag_a, flag_b) = (frame, frame + 0xc, frame + 0x18, frame + 0x1c);
            loop {
                let entry = e
                    .mem
                    .u32(me + 0x24)
                    .wrapping_add((i32::from(chain) as u32).wrapping_mul(0x70));
                for list in [list_a, list_b] {
                    e.mem.set_u32(list, 0);
                    e.mem.set_u32(list + 4, 0);
                    e.mem.set_u32(list + 8, NOT_OWNED);
                }
                let first = u32::from(e.mem.u16(entry));
                let last = u32::from(e.mem.u16(entry + 2));
                let flag = typed_call!(FAMILY,0x00cd_e3d0, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_get_bone_chain(e, flag_a, Ptr::new(skeleton_a), first, last, list_a));
                if e.mem.u8(flag) != 0 {
                    let entry = e
                        .mem
                        .u32(me + 0x24)
                        .wrapping_add((i32::from(chain) as u32).wrapping_mul(0x70));
                    let first = u32::from(e.mem.u16(entry + 4));
                    let last = u32::from(e.mem.u16(entry + 6));
                    let flag = typed_call!(FAMILY,0x00cd_e3d0, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_get_bone_chain(e, flag_b, Ptr::new(skeleton_b), first, last, list_b));
                    if e.mem.u8(flag) != 0 {
                        let size_a = e.mem.i32(list_a + 4);
                        let data_a = e.mem.u32(list_a);
                        let slots = e.mem.u32(slots_a);
                        let outside = (0..size_a.max(0)).any(|at| {
                            let bone = word(e, data_a + 2 * at as u32);
                            (e.mem.u16(record(slots, bone, 2)) as i16) < 0
                        });
                        if !outside {
                            for at in 0..e.mem.i32(list_b + 4).max(0) {
                                let bone = e.mem.u16(e.mem.u32(list_b) + 2 * at as u32);
                                push_word(e, bones_b, bone);
                            }
                        }
                    }
                }
                release_words(e, list_b);
                release_words(e, list_a);
                chain = chain.wrapping_add(1);
                if i32::from(chain) >= e.mem.i32(me + 0x28) {
                    break;
                }
            }
        });
    }
    let count_b = e.mem.i32(skeleton_b + 0x1c);
    resize_words(e, slots_b, count_b);
    let mut position = 0i16;
    if e.mem.i32(bones_b + 4) > 0 {
        loop {
            let bone = word(e, e.mem.u32(bones_b) + 2 * i32::from(position) as u32);
            let target = e.mem.u32(slots_b);
            e.mem.set_u16(
                record(target, bone, 2),
                u16::from_le_bytes([position.to_le_bytes()[0], position.to_le_bytes()[1]]),
            );
            position = position.wrapping_add(1);
            if i32::from(position) >= e.mem.i32(bones_b + 4) {
                break;
            }
        }
    }
}

// Typed from 00ce4a20
pub fn the_constructor_sets_the_count_the_vtable_and_assigns_the_data(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me, VTABLE);
    typed_call!(FAMILY,0x00ce_5310, crate::havok::sdk::support_90_initialiser_writes_the_defaults::initialiser_writes_the_defaults(e, Ptr::new(me + 0x10)));
    e.call(ASSIGN_DATA, &args![me + 0x10, source]);
    this
}

// Typed from 00ce4a50
pub fn a_chain_mapping_is_copied_except_the_dwords_at_eight(
    e: &mut Engine,
    to: Ptr,
    from: Ptr,
) -> Ptr {
    copy_chain_record(e, to.addr(), from.addr());
    to
}
