use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ALIGNED_TOLERANCE: u32 = 0x0101_3ea4;
const STREAM_FLOAT: u32 = 0x00cc_0320;
const TEXT_AND_B: u32 = 0x010c_4d88;
const TEXT_BONES_A: u32 = 0x010c_4d7c;
const TEXT_CLOSE: u32 = 0x010c_4db0;
const TEXT_NOT_ALIGNED: u32 = 0x010c_4d90;
const TEXT_NOT_LOCKED: u32 = 0x010c_b870;
fn record(base: u32, index: i32, size: u32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(size))
}
fn report(e: &mut Engine, code: u32, text: u32, line: u32) {
    let reporter: u32 = e.global(REPORTER);
    e.vcall(reporter, 0xc, &args![1u32, code, text, REPORT_FILE, line]);
}
fn with_stream(e: &mut Engine, body: impl FnOnce(&mut Engine, u32, u32)) {
    e.with_stack(STREAM_BLOCK, |e, block| {
        let stream = block.addr();
        let buffer = stream + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                Ptr::new(stream),
                buffer,
                0x200u32
            )
        );
        body(e, stream, buffer);
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                Ptr::new(stream)
            )
        );
    });
}
fn word(e: &Engine, addr: u32) -> i32 {
    i32::from(e.mem.u16(addr) as i16)
}
const REPORTER: u32 = 0x0126_8360;
const REPORT_FILE: u32 = 0x010c_b8d0;
const STREAM_BLOCK: u32 = 0x20c;
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}
type Vec4 = [f32; 4];
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

const LABEL_CHAIN_MAPPINGS: u32 = 0x010c_b8f0;
const LABEL_END: u32 = 0x0107_6f38;
const LABEL_ENFORCE_CONSTRAINTS: u32 = 0x010c_b928;
const LABEL_MAP_POSE: u32 = 0x010c_b950;
const LABEL_SIMPLE_MAPPINGS: u32 = 0x010c_b900;
const LABEL_UNMAPPED_BONES: u32 = 0x010c_b940;
const NOT_OWNED: u32 = 0x8000_0000;
fn bump_cursor(e: &mut Engine, bytes: u32) -> u32 {
    let router = router(e);
    let start = e.mem.u32(router);
    let size = bytes.wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, size.wrapping_add(start));
    start
}
fn pick(e: &Engine, array: u32, index: i32) -> i32 {
    word(e, record(array, index, 2))
}
fn pick_raw(e: &Engine, array: u32, index: i32) -> u16 {
    e.mem.u16(record(array, index, 2))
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
fn restore_cursor(e: &mut Engine, start: u32) {
    let router = router(e);
    e.mem.set_u32(router, start);
}
fn transform(base: u32, index: i32) -> u32 {
    record(base, index, 0x30)
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const LABEL_INIT: u32 = 0x010c_6794;
fn router(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e))
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = router(e);
    e.mem.u32(router + 0x10)
}
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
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
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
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

fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn assign_records(
    e: &mut Engine,
    this: u32,
    other: u32,
    field: u32,
    size: u32,
    copy_element: fn(&mut Engine, u32, u32),
) {
    let array = this + field;
    let allocator = router_allocator(e);
    let other_size = e.mem.i32(other + field + 4);
    let common = e.mem.i32(array + 4).min(other_size);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < other_size {
        let wanted = other_size.max(capacity.wrapping_mul(2));
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                size as i32
            )
        );
    }
    let from = e.mem.u32(other + field);
    let to = e.mem.u32(array);
    for index in 0..common.max(0) {
        copy_element(e, record(to, index, size), record(from, index, size));
    }
    for index in common..other_size {
        let target = record(to, index, size);
        if target != 0 {
            copy_element(e, target, record(from, index, size));
        }
    }
    e.mem.set_u32(array + 4, other_size as u32);
}
fn copy_chain_record(e: &mut Engine, to: u32, from: u32) {
    for offset in [0, 2, 4, 6] {
        let value = e.mem.u16(from + offset);
        e.mem.set_u16(to + offset, value);
    }
    for offset in (0x10..0x70).step_by(0x10) {
        copy_vec(e, from + offset, to + offset);
    }
}
fn copy_simple_record(e: &mut Engine, to: u32, from: u32) {
    for offset in [0, 2] {
        let value = e.mem.u16(from + offset);
        e.mem.set_u16(to + offset, value);
    }
    for offset in (0x10..0x40).step_by(0x10) {
        copy_vec(e, from + offset, to + offset);
    }
}
// Typed from 00ce2ae0
pub fn hka_skeleton_mapper_check_mapping(e: &mut Engine, data: Ptr) {
    let data = data.addr();
    if e.mem.u32(data + 0x64) == 0 && e.mem.i32(data + 0xc) > 0 {
        let mut offset = 0u32;
        let mut done = 0i32;
        loop {
            let entry = e.mem.u32(data + 8).wrapping_add(offset);
            let bones_a = e.mem.u32(e.mem.u32(data) + 0x18);
            let bone_a = record(bones_a, word(e, entry), 8);
            let bones_b = e.mem.u32(e.mem.u32(data + 4) + 0x18);
            let bone_b = record(bones_b, word(e, entry + 2), 8);
            if e.mem.u8(bone_b + 4) != 0 {
                let translation = load_vec(e, entry + 0x10);
                let length = dot3(translation, translation).sqrt();
                if e.mem.f32(ALIGNED_TOLERANCE) < length {
                    with_stream(e, |e, stream, buffer| {
                        let out = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(stream), Ptr::new(TEXT_BONES_A))).addr();
                        let out = typed_call!(
                            FAMILY,
                            0x00cc_05a0,
                            crate::havok::object_ops::hkostream::hk_ostream_shl_ov6(
                                e,
                                Ptr::new(out),
                                Ptr::new(bone_a)
                            )
                        )
                        .addr();
                        let out = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(out), Ptr::new(TEXT_AND_B))).addr();
                        let out = typed_call!(
                            FAMILY,
                            0x00cc_05a0,
                            crate::havok::object_ops::hkostream::hk_ostream_shl_ov6(
                                e,
                                Ptr::new(out),
                                Ptr::new(bone_b)
                            )
                        )
                        .addr();
                        let out = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(out), Ptr::new(TEXT_NOT_ALIGNED))).addr();
                        let out = e.call(STREAM_FLOAT, &args![out, x87_quiet(length)]).u32();
                        typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(out), Ptr::new(TEXT_CLOSE)));
                        report(e, 0xabba_efbf, buffer, 0x1f3);
                    });
                }
            }
            offset = offset.wrapping_add(0x40);
            done += 1;
            if done >= e.mem.i32(data + 0xc) {
                break;
            }
        }
    }
    if e.mem.u32(data + 0x64) == 0 {
        let skeleton = e.mem.u32(data + 4);
        let count = e.mem.i32(skeleton + 0x1c);
        let bones = e.mem.u32(skeleton + 0x18).wrapping_add(4);
        for index in 0..count.max(0) {
            if e.mem.u8(record(bones, index, 8)) != 0 {
                return;
            }
        }
        with_stream(e, |e, stream, buffer| {
            typed_call!(
                FAMILY,
                0x00cc_01c0,
                crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                    e,
                    Ptr::new(stream),
                    Ptr::new(TEXT_NOT_LOCKED)
                )
            );
            report(e, 0xabba_77a5, buffer, 0x209);
        });
    }
}

// Typed from 00ce3a00
pub fn hka_skeleton_mapper_map_pose(
    e: &mut Engine,
    this: Ptr,
    pose_a: Ptr,
    local_pose_b: Ptr,
    pose_b: Ptr,
    constraint_mode: u32,
) {
    let me = this.addr();
    let (pose_a, local_pose_b, pose_b) = (pose_a.addr(), local_pose_b.addr(), pose_b.addr());
    profile_begin(e, LABEL_MAP_POSE);
    profile_record(e, LABEL_SIMPLE_MAPPINGS);
    let simple_count = e.mem.i32(me + 0x1c);
    for index in 0..simple_count.max(0) {
        let entry = e
            .mem
            .u32(me + 0x18)
            .wrapping_add((index as u32).wrapping_mul(0x40));
        let parent = transform(pose_a, word(e, entry));
        let out = transform(pose_b, word(e, entry + 2));
        place_on(e, parent, entry + 0x10, out);
    }
    profile_record(e, LABEL_CHAIN_MAPPINGS);
    let chain_count = e.mem.i32(me + 0x28);
    if chain_count > 0 {
        e.with_stack(0x70, |e, frame| {
            let frame = frame.addr();
            let (list, flag) = (frame, frame + 0xc);
            let (first_vector, second_vector) = (frame + 0x10, frame + 0x20);
            let (rotation, copy, product, spare) =
                (frame + 0x30, frame + 0x40, frame + 0x50, frame + 0x60);
            for index in 0..chain_count {
                let entry = e
                    .mem
                    .u32(me + 0x24)
                    .wrapping_add((index as u32).wrapping_mul(0x70));
                let start_a = word(e, entry);
                let end_a = word(e, entry + 2);
                let first_b = e.mem.u16(entry + 4);
                let last_b = e.mem.u16(entry + 6);
                let start_b = i32::from(first_b as i16);
                let end_b = i32::from(last_b as i16);
                let placed = transform(pose_b, start_b);
                place_on(e, transform(pose_a, start_a), entry + 0x10, placed);
                let length = end_b.wrapping_sub(start_b).wrapping_add(1);
                e.mem.set_u32(list, 0);
                e.mem.set_u32(list + 4, 0);
                e.mem.set_u32(list + 8, NOT_OWNED);
                let begin = bump_cursor(e, (length as u32).wrapping_mul(2));
                e.mem.set_u32(list, begin);
                e.mem.set_u32(list + 8, length as u32 | NOT_OWNED);
                let skeleton_b = e.mem.u32(me + 0x14);
                typed_call!(FAMILY,0x00cd_e3d0, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_get_bone_chain(e, flag, Ptr::new(skeleton_b), u32::from(first_b), u32::from(last_b), list));
                let mut vector = load_vec(e, transform(local_pose_b, end_b));
                let mut at = e.mem.i32(list + 4).wrapping_sub(2);
                while at >= 1 {
                    let bone = transform(local_pose_b, pick(e, e.mem.u32(list), at));
                    let scaled = mul4(load_vec(e, bone + 0x20), vector);
                    vector =
                        rotate_and_move(e, load_vec(e, bone + 0x10), scaled, load_vec(e, bone));
                    at -= 1;
                }
                let scaled = mul4(load_vec(e, placed + 0x20), vector);
                let half = rotate_half(e, load_vec(e, placed + 0x10), scaled);
                let end_pose = transform(pose_a, end_a);
                let target = rotate_and_move(
                    e,
                    load_vec(e, end_pose + 0x10),
                    load_vec(e, entry + 0x40),
                    load_vec(e, end_pose),
                );
                typed_call!(FAMILY,0x00c6_6320, crate::havok::maths::quaternion_set_mul(e, Ptr::new(spare), Ptr::new(end_pose + 0x10), Ptr::new(entry + 0x50)));
                let origin = load_vec(e, placed);
                let first = sub4(add4(add4(half, half), origin), origin);
                store_vec(e, first_vector, first);
                store_vec(e, second_vector, sub4(target, origin));
                typed_call!(FAMILY,0x00ce_2a50, crate::havok::link_ops::hkaskeletonmapper::two_vectors_are_scaled_to_unit_length_by_their_first_three_lanes(e, Ptr::new(first_vector), Ptr::new(second_vector)));
                typed_call!(FAMILY,0x00cd_9d10, crate::havok::link_ops::support_90_quaternion_identity_and_half_turn::quaternion_identity_and_half_turn(e, Ptr::new(rotation), Ptr::new(first_vector), Ptr::new(second_vector)));
                copy_vec(e, placed + 0x10, copy);
                typed_call!(FAMILY,0x00c6_6320, crate::havok::maths::quaternion_set_mul(e, Ptr::new(product), Ptr::new(rotation), Ptr::new(copy)));
                copy_vec(e, product, placed + 0x10);
                let mut at = 1i32;
                while at < e.mem.i32(list + 4).wrapping_sub(1) {
                    let data = e.mem.u32(list);
                    let parent = pick(e, data, at - 1);
                    let child = pick(e, data, at);
                    place_on(
                        e,
                        transform(pose_b, parent),
                        transform(local_pose_b, child),
                        transform(pose_b, child),
                    );
                    at += 1;
                }
                if begin == e.mem.u32(list) {
                    e.mem.set_u32(list + 4, 0);
                }
                restore_cursor(e, begin);
                release_words(e, list);
            }
        });
    }
    profile_record(e, LABEL_UNMAPPED_BONES);
    let keep_local = e.mem.u8(me + 0x70) != 0;
    let unmapped_count = e.mem.i32(me + 0x34);
    if keep_local {
        for index in 0..unmapped_count.max(0) {
            let bone = pick(e, e.mem.u32(me + 0x30), index);
            let skeleton_b = e.mem.u32(me + 0x14);
            let parent = pick_raw(e, e.mem.u32(skeleton_b + 0xc), bone);
            let local = transform(local_pose_b, bone);
            let out = transform(pose_b, bone);
            if parent == 0xffff {
                for offset in [0, 0x10, 0x20] {
                    copy_vec(e, local + offset, out + offset);
                }
            } else {
                let parent = transform(pose_b, i32::from(parent as i16));
                place_on(e, parent, local, out);
            }
        }
    }
    profile_record(e, LABEL_ENFORCE_CONSTRAINTS);
    let skeleton_b = e.mem.u32(me + 0x14);
    match constraint_mode {
        1 => {
            typed_call!(FAMILY,0x00cd_e1d0, crate::havok::vector_ops::hkaskeletonutils::places_the_flagged_bones_by_their_reference_translation(e, Ptr::new(skeleton_b), pose_b));
        }
        2 => {
            typed_call!(FAMILY,0x00cd_e2d0, crate::havok::vector_ops::hkaskeletonutils::writes_the_flagged_bones_to_another_pose(e, Ptr::new(skeleton_b), local_pose_b, pose_b));
        }
        _ => {}
    }
    profile_record(e, LABEL_END);
}

// Typed from 00ce4ae0
pub fn assigning_to_empty_data_takes_the_skeletons_makes_room_and_copies_everything(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) -> Ptr {
    let (me, other) = (this.addr(), other.addr());
    for field in [0, 4] {
        let incoming = e.mem.u32(other + field);
        if incoming != 0 {
            e.call(ADD_REFERENCE, &args![incoming]);
        }
        let old = e.mem.u32(me + field);
        if old != 0 {
            e.call(REMOVE_REFERENCE, &args![old]);
        }
        let incoming = e.mem.u32(other + field);
        e.mem.set_u32(me + field, incoming);
    }
    assign_records(e, me, other, 8, 0x40, copy_simple_record);
    assign_records(e, me, other, 0x14, 0x70, copy_chain_record);
    let allocator = router_allocator(e);
    let capacity_word = e.mem.u32(me + 0x28);
    let capacity = capacity_word & CAPACITY_MASK;
    let other_size = e.mem.i32(other + 0x24);
    if (capacity as i32) < other_size {
        if capacity_word & NOT_OWNED == 0 {
            let data = e.mem.u32(me + 0x20);
            e.vcall(allocator, 0x10, &args![data, capacity.wrapping_mul(2)]);
        }
        e.with_stack(4, |e, bytes| {
            e.mem
                .set_u32(bytes.addr(), (other_size as u32).wrapping_mul(2));
            let data = e.vcall(allocator, 0xc, &args![bytes]).u32();
            e.mem.set_u32(me + 0x20, data);
            let rounded = e.mem.i32(bytes.addr());
            e.mem
                .set_u32(me + 0x28, (rounded.wrapping_sub(rounded >> 31) >> 1) as u32);
        });
    }
    let count = e.mem.i32(other + 0x24);
    e.mem.set_u32(me + 0x24, count as u32);
    let to = e.mem.u32(me + 0x20);
    let from = e.mem.u32(other + 0x20);
    for index in 0..count.max(0) as u32 {
        let value = e.mem.u16(from + 2 * index);
        e.mem.set_u16(to + 2 * index, value);
    }
    for offset in [0x30, 0x40, 0x50] {
        copy_vec(e, other + offset, me + offset);
    }
    let flag = e.mem.u8(other + 0x60);
    e.mem.set_u8(me + 0x60, flag);
    let kind = e.mem.u32(other + 0x64);
    e.mem.set_u32(me + 0x64, kind);
    this
}
