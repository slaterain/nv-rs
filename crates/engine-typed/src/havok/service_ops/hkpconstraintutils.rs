use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PIVOT_TOLERANCE: u32 = 0x0109_59f4;
const SET_POSITION: u32 = 0x00ca_8800;
const VECTOR_ONES: u32 = 0x010e_c7f0;
fn add_lanes(a: f32, b: f32) -> f32 {
    a + b
}
fn lane_sum(lanes: Lanes) -> u32 {
    let low = sse(lanes[1], lanes[0], add_lanes);
    sse(lanes[2], low, add_lanes)
}
fn lanes_op(dest: Lanes, source: Lanes, op: fn(f32, f32) -> f32) -> Lanes {
    [0, 1, 2, 3].map(|lane| sse(dest[lane], source[lane], op))
}
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.u32(addr + 4 * lane))
}
fn mul(a: f32, b: f32) -> f32 {
    a * b
}
fn report(e: &mut Engine, message: u32, id: u32, line: u32) {
    e.with_stack(0x20c, |e, block| {
        let builder = block.addr();
        let buffer = builder + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                Ptr::new(builder),
                buffer,
                0x200u32
            )
        );
        typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                Ptr::new(builder),
                Ptr::new(message)
            )
        );
        let sink = e.global::<u32>(REPORT_SINK);
        e.vcall(sink, 0xc, &args![1u32, id, buffer, REPORT_FILE, line]);
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                Ptr::new(builder)
            )
        );
    });
}
fn store_lanes(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sub(a: f32, b: f32) -> f32 {
    a - b
}
type Lanes = [u32; 4];
const REPORT_FILE: u32 = 0x010e_ca10;
const REPORT_SINK: u32 = 0x0126_8360;
fn sse(dest: u32, source: u32, op: fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}
// Typed from 00e5af80
pub fn check_and_fix_constraint(
    e: &mut Engine,
    out: Ptr,
    constraint: Ptr,
    max_distance: u32,
    blend: u32,
) -> Ptr {
    e.with_stack(0x60, |e, frame| {
        let pivot_a = frame.addr() + 0x20;
        let pivot_b = frame.addr() + 0x30;
        let world_b = frame.addr() + 0x40;
        let world_a = frame.addr() + 0x50;
        let new_position = frame.addr() + 0x10;
        if typed_call!(
            FAMILY,
            0x00e5_ad40,
            crate::havok::dispatch_ops::hkpconstraintutils::get_constraint_pivots(
                e,
                constraint,
                Ptr::new(pivot_a),
                Ptr::new(pivot_b)
            )
        ) != 0
        {
            e.mem.set_u8(out.addr(), 0);
            return;
        }
        let tolerance = x87_load32(e.mem.u32(PIVOT_TOLERANCE));
        let squares = lanes_op(load_lanes(e, pivot_a), load_lanes(e, pivot_a), mul);
        let length = f32::from_bits(lane_sum(squares));
        if tolerance < f64::from(length) {
            report(e, 0x010e_cab0, 0xabba_5dff, 0x11d);
        }
        let body_b = e.mem.u32(constraint.addr() + 0x18);
        let body_a = e.mem.u32(constraint.addr() + 0x14);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(world_b),
                Ptr::new(body_b + 0xf0),
                Ptr::new(pivot_b)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(world_a),
                Ptr::new(body_a + 0xf0),
                Ptr::new(pivot_a)
            )
        );
        let limit = x87_load32(max_distance);
        let apart = lanes_op(load_lanes(e, world_b), load_lanes(e, world_a), sub);
        let squares = lanes_op(apart, apart, mul);
        let distance = f64::from(f32::from_bits(lane_sum(squares)));
        if rounded(limit * limit) < distance {
            let blend = [blend; 4];
            let ones = load_lanes(e, VECTOR_ONES);
            let weighted = lanes_op(lanes_op(ones, blend, sub), load_lanes(e, world_b), mul);
            let other = lanes_op(load_lanes(e, body_b + 0x120), blend, mul);
            store_lanes(e, new_position, lanes_op(weighted, other, add_lanes));
            e.call(SET_POSITION, &args![body_a, new_position]);
            typed_call!(
                FAMILY,
                0x0056_16d0,
                crate::havok::keyframe::rigid_set_linear_velocity(
                    e,
                    Ptr::new(body_a),
                    Ptr::new(body_b + 0x1b0)
                )
            );
            typed_call!(
                FAMILY,
                0x0056_1800,
                crate::havok::keyframe::rigid_set_angular_velocity(
                    e,
                    Ptr::new(body_a),
                    Ptr::new(body_b + 0x1c0)
                )
            );
            e.mem.set_u8(out.addr(), 1);
        } else {
            e.mem.set_u8(out.addr(), 0);
        }
    });
    out
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
