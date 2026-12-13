use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const CALC_MANIFOLD: u32 = 0x00db_2960;
const PROFILE_BEGIN: u32 = 0x010c_f208;
struct QueryFrame {
    transform: u32,

    extents_a: u32,
    extents_b: u32,

    query: u32,
}
fn build_query(e: &mut Engine, frame: &QueryFrame, body_a: u32, body_b: u32, input: u32) {
    let shape_a = e.mem.u32(body_a);
    let radius_a = x87_quiet(e.mem.f32(shape_a + 0x10));
    let half_a = load_vec(e, shape_a + 0x20);
    let shape_b = e.mem.u32(body_b);
    let radius_b = x87_quiet(e.mem.f32(shape_b + 0x10));
    let half_b = load_vec(e, shape_b + 0x20);
    let transform_b = e.mem.u32(body_b + 8);
    let extents_a: Vec4 = std::array::from_fn(|lane| radius_a + half_a[lane]);
    store_vec(e, frame.extents_a, extents_a);
    let transform_a = e.mem.u32(body_a + 8);
    let extents_b: Vec4 = std::array::from_fn(|lane| radius_b + half_b[lane]);
    store_vec(e, frame.extents_b, extents_b);
    typed_call!(
        FAMILY,
        0x00cb_22f0,
        crate::havok::maths::set_mul_inverse_mul(
            e,
            Ptr::new(frame.transform),
            Ptr::new(transform_a),
            Ptr::new(transform_b)
        )
    );

    let query = frame.query;
    let tolerance_bits = x87_quiet_bits(e.mem.u32(input + 8));
    let tolerance = f32::from_bits(tolerance_bits);
    for row in 0..4 {
        copy_vec(e, frame.transform + 0x10 * row, query + 0x20 + 0x10 * row);
    }
    e.mem.set_u32(query + 0xb0, tolerance_bits);
    let constant_bits = x87_quiet_bits(e.mem.u32(QUERY_CONSTANT));
    e.mem.set_u32(query + 0xb4, constant_bits);
    e.mem.set_u32(query, body_a);
    e.mem.set_u32(query + 4, body_b);
    e.mem.set_u32(query + 0x14, transform_a);
    e.mem.set_u32(query + 0x18, transform_b);
    store_vec(e, query + 0x60, extents_a);
    store_vec(e, query + 0x70, extents_b);
    store_vec(e, query + 0x80, [tolerance; 4]);
    let with_tolerance_a: Vec4 = std::array::from_fn(|lane| tolerance + extents_a[lane]);
    store_vec(e, query + 0x90, with_tolerance_a);
    let with_tolerance_b: Vec4 = std::array::from_fn(|lane| tolerance + extents_b[lane]);
    store_vec(e, query + 0xa0, with_tolerance_b);
}
const QUERY_CONSTANT: u32 = 0x0101_3ea4;
const PROFILE_END: u32 = 0x010c_41f8;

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
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}

const CALCULATE_CLOSEST_POINT: u32 = 0x00db_2750;
const CHECK_INTERSECTION: u32 = 0x00db_0ec0;
const PREPARE_QUERY: u32 = 0x00d4_0940;
// Typed from 00d40280
pub fn hkp_box_box_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    result: u32,
) {
    let agent = this.addr();
    e.with_stack(0x194, |e, frame| {
        let f = frame.addr();
        profile_record(e, PROFILE_BEGIN);
        let query_frame = QueryFrame {
            transform: f + 0x24,
            extents_a: f + 0x14,
            extents_b: f + 4,
            query: f + 0x64,
        };
        build_query(e, &query_frame, body_a, body_b, input);
        let agent_word = e.mem.u32(agent + 8);
        e.mem.set_u32(query_frame.query + 8, input);
        e.mem.set_u32(query_frame.query + 0xc, agent_word);
        e.mem.set_u32(query_frame.query + 0x10, result);
        e.call(CALC_MANIFOLD, &args![query_frame.query, agent + 0x10]);
        profile_record(e, PROFILE_END);
    });
}

// Typed from 00d40470
pub fn hkp_box_box_agent_static_get_closest_points(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    e.with_stack(0x1c8, |e, frame| {
        let f = frame.addr();
        profile_record(e, PROFILE_BEGIN);
        let query_frame = QueryFrame {
            transform: f + 0x58,
            extents_a: f + 0x18,
            extents_b: f + 8,
            query: f + 0x98,
        };
        build_query(e, &query_frame, body_a, body_b, input);
        let query = query_frame.query;
        e.mem.set_u32(query + 8, 0);
        e.mem.set_u32(query + 0xc, 0);
        e.mem.set_u32(query + 0x10, 0);
        let point = f + 0x28;
        e.mem.set_u32(point + 0x20, body_a);
        e.mem.set_u32(point + 0x24, body_b);
        e.call(CALCULATE_CLOSEST_POINT, &args![query, f + 3, point]);
        if e.mem.u8(f + 3) != 0 {
            e.vcall(collector, 4, &args![point]);
        }
        profile_record(e, PROFILE_END);
    });
}

// Typed from 00d406a0
pub fn hkp_box_box_agent_get_closest_points(
    e: &mut Engine,
    _this: u32,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    typed_call!(
        FAMILY,
        0x00d4_0470,
        crate::havok::link_ops::hkpboxboxagent::hkp_box_box_agent_static_get_closest_points(
            e, body_a, body_b, input, collector
        )
    );
}

// Typed from 00d406c0
pub fn hkp_box_box_agent_static_get_penetrations(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    e.with_stack(0x194, |e, frame| {
        let f = frame.addr();
        profile_record(e, PROFILE_BEGIN);
        let query_frame = QueryFrame {
            transform: f + 0x24,
            extents_a: f + 0x14,
            extents_b: f + 4,
            query: f + 0x64,
        };
        build_query(e, &query_frame, body_a, body_b, input);
        let query = query_frame.query;
        e.mem.set_u32(query + 8, 0);
        e.mem.set_u32(query + 0xc, 0);
        e.mem.set_u32(query + 0x10, 0);
        e.call(PREPARE_QUERY, &args![query]);
        let intersecting = e
            .call(CHECK_INTERSECTION, &args![query, query + 0x80])
            .u32();
        if intersecting == 0 {
            e.vcall(collector, 4, &args![body_a, body_b]);
        }
        profile_record(e, PROFILE_END);
    });
}

// Typed from 00d408c0
pub fn hkp_box_box_agent_get_penetrations(
    e: &mut Engine,
    _this: u32,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    typed_call!(
        FAMILY,
        0x00d4_06c0,
        crate::havok::link_ops::hkpboxboxagent::hkp_box_box_agent_static_get_penetrations(
            e, body_a, body_b, input, collector
        )
    );
}
