use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STATIC_LINEAR_CAST: u32 = 0x00d3_0f50;
fn symmetric_linear_cast(
    e: &mut Engine,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
    cast: impl FnOnce(&mut Engine, u32, u32, u32),
) {
    e.with_stack(0xc0, |e, frame| {
        let frame = frame.addr();
        let copy = frame;
        let first = frame + 0x70;
        let second = frame + 0x98;
        let large = x87_quiet_bits(e.global::<u32>(LARGE_FLOAT));
        let path = input.addr() + 0x50;

        let bytes = e.mem.bytes(input.addr(), 0x70);
        e.mem.write(copy, &bytes);
        for lane in 0..4u32 {
            let mask = e.mem.u32(NEGATE_ALL_MASK + 4 * lane);
            let value = e.mem.u32(path + 4 * lane) ^ mask;
            e.mem.set_u32(copy + 0x50 + 4 * lane, value);
        }

        e.mem.set_u32(first, FLIP_CAST_COLLECTOR_VTABLE);
        e.mem.set_u32(first + 4, large);
        for lane in 0..4u32 {
            let value = e.mem.u32(path + 4 * lane);
            e.mem.set_u32(first + 0x10 + 4 * lane, value);
        }
        e.mem.set_u32(first + 0x20, cast_collector);
        let second_argument = if start_collector != 0 {
            e.mem.set_u32(second, FLIP_CAST_COLLECTOR_VTABLE);
            e.mem.set_u32(second + 4, large);
            for lane in 0..4u32 {
                let value = e.mem.u32(path + 4 * lane);
                e.mem.set_u32(second + 0x10 + 4 * lane, value);
            }
            e.mem.set_u32(second + 0x20, start_collector);
            second
        } else {
            0
        };
        cast(e, copy, first, second_argument);
    });
}
const FLIP_CAST_COLLECTOR_VTABLE: u32 = 0x010c_e80c;
const LARGE_FLOAT: u32 = 0x0104_da48;
const NEGATE_ALL_MASK: u32 = 0x010c_44d0;
const SHAPE_COLLECTION_LINEAR_CAST: u32 = 0x00d4_3aa0;
// Typed from 00d2e9f0
pub fn cast(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            e.call(
                STATIC_LINEAR_CAST,
                &args![body_b, body_a, copy, first, second],
            );
        },
    );
}

// Typed from 00d2ef30
pub fn cast_ov2(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            typed_call!(FAMILY,0x00d2_dd70, crate::havok::listener_ops::hkpbvtreestreamagent::hkp_bv_tree_stream_agent_linear_cast(e, this, body_b, body_a, Ptr::new(copy), first, second));
        },
    );
}

// Typed from 00d2f000
pub fn hkp_symmetric_agent_shape_collection_agent_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            e.call(
                SHAPE_COLLECTION_LINEAR_CAST,
                &args![this, body_b, body_a, copy, first, second],
            );
        },
    );
}
