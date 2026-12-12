use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STATIC_GET_PENETRATIONS: u32 = 0x00d3_12f0;
fn with_flip_body_collector(e: &mut Engine, output: u32, f: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0xc, |e, flip| {
        let flip = flip.addr();
        e.mem.set_u32(flip, FLIP_BODY_COLLECTOR_VTABLE);
        e.mem.set_u8(flip + 4, 0);
        e.mem.set_u32(flip + 8, output);
        f(e, flip);
    });
}
const FLIP_BODY_COLLECTOR_VTABLE: u32 = 0x010c_e81c;
const STATIC_GET_CLOSEST_POINTS: u32 = 0x00d3_1110;
fn with_flip_collector(e: &mut Engine, output: u32, f: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0xc, |e, flip| {
        let flip = flip.addr();
        e.mem.set_u32(flip, FLIP_COLLECTOR_VTABLE);
        let large = x87_quiet_bits(e.global::<u32>(LARGE_FLOAT));
        e.mem.set_u32(flip + 4, large);
        e.mem.set_u32(flip + 8, output);
        f(e, flip);
    });
}
const FLIP_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
const LARGE_FLOAT: u32 = 0x0104_da48;
const PROCESS_COLLISION: u32 = 0x00d2_df90;
fn symmetric_process_collision(
    e: &mut Engine,
    output: u32,
    process_pair: impl FnOnce(&mut Engine),
) {
    let mut point = e.mem.u32(output);
    let old_time = e.mem.f32(output + 0x3030);
    process_pair(e);
    while point < e.mem.u32(output) {
        let normal: [f32; 4] = [0, 4, 8, 12].map(|offset| e.mem.f32(point + 0x10 + offset));
        let position: [f32; 4] = [0, 4, 8, 12].map(|offset| e.mem.f32(point + offset));
        for lane in 0..4usize {
            e.mem.set_f32(
                point + 4 * u32::try_from(lane).expect("index fits in a game word"),
                normal[3] * normal[lane] + position[lane],
            );
        }
        negate_xyz(e, point + 0x10);
        point += 0x30;
    }
    let new_time = e.mem.f32(output + 0x3030);

    if old_time != new_time {
        negate_xyz(e, output + 0x3020);
        flip_toi_words(e, output + 0x3040);
    }
}
fn flip_toi_words(e: &mut Engine, base: u32) {
    let packed = e.mem.u8(base + 0xa);
    let swapped = (packed >> 4) | ((packed & 0xf) << 4);
    let old_9 = e.mem.u8(base + 9);
    e.mem.set_u8(base + 0xa, swapped);
    let old_8 = e.mem.u8(base + 8);
    e.mem.set_u8(base + 9, old_8);
    e.mem.set_u8(base + 8, old_9);
    let index = u32::from(old_9)
        .wrapping_add(u32::from(old_8))
        .wrapping_sub(1);
    let other_at = base.wrapping_add(index.wrapping_mul(2));
    let first = e.mem.u16(base);
    let other = e.mem.u16(other_at);
    e.mem.set_u16(base, other);
    e.mem.set_u16(other_at, first);
    if e.mem.u8(base + 8) & e.mem.u8(base + 9) == 2 {
        let at_2 = e.mem.u16(base + 2);
        let at_4 = e.mem.u16(base + 4);
        e.mem.set_u16(base + 2, at_4);
        e.mem.set_u16(base + 4, at_2);
    }
}
fn negate_xyz(e: &mut Engine, at: u32) {
    for lane in 0..4u32 {
        let mask = e.mem.u32(NEGATE_XYZ_MASK + 4 * lane);
        let value = e.mem.u32(at + 4 * lane) ^ mask;
        e.mem.set_u32(at + 4 * lane, value);
    }
}
const NEGATE_XYZ_MASK: u32 = 0x010c_4c00;
const SHAPE_COLLECTION_GET_PENETRATIONS: u32 = 0x00d4_3cd0;
const SHAPE_COLLECTION_GET_CLOSEST_POINTS: u32 = 0x00d4_3880;
const SHAPE_COLLECTION_PROCESS_COLLISION: u32 = 0x00d4_37a0;
// Typed from 00d2e970
pub fn static_reversed_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        e.call(STATIC_GET_PENETRATIONS, &args![body_b, body_a, input, flip]);
    });
}

// Typed from 00d2e9b0
pub fn static_reversed_closest_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        e.call(
            STATIC_GET_CLOSEST_POINTS,
            &args![body_b, body_a, input, flip],
        );
    });
}

// Typed from 00d2ebb0
pub fn reversed_tree_penetrations(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        typed_call!(FAMILY,0x00d2_dd30, crate::havok::listener_ops::hkpbvtreestreamagent::hkp_bv_tree_stream_agent_get_penetrations(e, _unused_this, body_b, body_a, input, Ptr::new(flip)));
    });
}

// Typed from 00d2ebf0
pub fn reversed_tree_closest_points(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        typed_call!(FAMILY,0x00d2_dd50, crate::havok::listener_ops::hkpbvtreestreamagent::hkp_bv_tree_stream_agent_get_closest_points(e, _unused_this, body_b, body_a, input, Ptr::new(flip)));
    });
}

// Typed from 00d2ec50
pub fn hkp_symmetric_agent_linear_cast_bv_tree_stream_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    symmetric_process_collision(e, output.addr(), |e| {
        e.call(
            PROCESS_COLLISION,
            &args![this, body_b, body_a, input, output],
        );
    });
}

// Typed from 00d2ed90
pub fn hkp_symmetric_agent_linear_cast_shape_collection_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        e.call(
            SHAPE_COLLECTION_GET_PENETRATIONS,
            &args![this, body_b, body_a, input, flip],
        );
    });
}

// Typed from 00d2edd0
pub fn hkp_symmetric_agent_linear_cast_shape_collection_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        e.call(
            SHAPE_COLLECTION_GET_CLOSEST_POINTS,
            &args![this, body_b, body_a, input, flip],
        );
    });
}

// Typed from 00d2ee10
pub fn hkp_symmetric_agent_linear_cast_shape_collection_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    symmetric_process_collision(e, output.addr(), |e| {
        e.call(
            SHAPE_COLLECTION_PROCESS_COLLISION,
            &args![this, body_b, body_a, input, output],
        );
    });
}
