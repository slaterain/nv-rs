use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FIRST_COLLECTOR_VTABLE: u32 = 0x010c_ebe0;
const ITERATIVE_LINEAR_CAST: u32 = 0x00da_f8e0;
const LABEL_CONVEX_CAST: u32 = 0x010c_ec4c;
const LABEL_END: u32 = 0x0107_6f38;
const LABEL_LINEAR_CAST: u32 = 0x010c_ec54;
const LABEL_LINEAR_CAST_DETAIL: u32 = 0x010c_ec34;
fn far_distance_bits(e: &Engine) -> u32 {
    x87_quiet_bits(e.mem.u32(FAR_DISTANCE))
}
fn monitor_record(e: &mut Engine, label: u32) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0xc);
    }
}
fn monitor_start_record(e: &mut Engine, first: u32, second: u32) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
const FAR_DISTANCE: u32 = 0x0104_da48;
fn monitor_stream(e: &mut Engine) -> u32 {
    let index: u32 = e.global(MONITOR_SLOT);
    e.call(TLS_GET_VALUE, &args![index]).u32()
}
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const CAST_COLLECTOR_VTABLE: u32 = 0x010c_e80c;
const CAST_FORWARD: u32 = 0x00d4_3b90;
const SIGN_MASK: u32 = 0x010c_44d0;
// Typed from 00d33ca0
pub fn convex_cast_forwards_only_when_the_collector_flag_is_set(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    monitor_start_record(e, LABEL_LINEAR_CAST, LABEL_LINEAR_CAST_DETAIL);
    // The exe's frame: the collector at +0x10 (its field at +0x2C is the frame's +0x3C).
    e.with_stack(0x40, |e, frame| {
        let collector = frame.addr() + 0x10;
        let far = far_distance_bits(e);
        e.mem.set_u32(collector + 0x2c, far);
        e.mem.set_u32(collector + 4, far);
        e.mem.set_u32(collector, FIRST_COLLECTOR_VTABLE);
        e.mem.set_u8(collector + 8, 0);
        e.call(
            ITERATIVE_LINEAR_CAST,
            &args![first, second, input, collector, collector],
        );
        if e.mem.u8(collector + 8) != 0 {
            monitor_record(e, LABEL_CONVEX_CAST);
            typed_call!(FAMILY,0x00d3_4810, crate::havok::link_ops::hkpconvexlistagent::forwarding_cast_builds_one_or_two_collectors_and_negates_the_vector(e, first, second, input, cast_collector, start_collector));
        }
    });
    monitor_record(e, LABEL_END);
}

// Typed from 00d33da0
pub fn hkp_convex_list_agent_linear_cast(
    e: &mut Engine,
    _this: u32,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    typed_call!(FAMILY,0x00d3_3ca0, crate::havok::link_ops::hkpconvexlistagent::convex_cast_forwards_only_when_the_collector_flag_is_set(e, first, second, input, cast_collector, start_collector));
}

// Typed from 00d34810
pub fn forwarding_cast_builds_one_or_two_collectors_and_negates_the_vector(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    // The exe's frame, 0xD8 bytes: the first collector at +8, the second at +0x38 and the
    // input copy at +0x68.
    e.with_stack(0xd8, |e, frame| {
        let frame = frame.addr();
        let far = far_distance_bits(e);
        e.mem.set_u32(frame + 0xc, far);
        let input_bytes = e.mem.bytes(input.addr(), 0x70);
        e.mem.write(frame + 0x68, &input_bytes);
        for lane in 0..4u32 {
            let word = e.mem.u32(input.addr() + 0x50 + 4 * lane);
            e.mem.set_u32(frame + 0x18 + 4 * lane, word);
        }
        e.mem.set_u32(frame + 0x28, cast_collector);
        for lane in 0..4u32 {
            let word = e.mem.u32(input.addr() + 0x50 + 4 * lane);
            let mask = e.mem.u32(SIGN_MASK + 4 * lane);
            e.mem.set_u32(frame + 0xb8 + 4 * lane, word ^ mask);
        }
        e.mem.set_u32(frame + 8, CAST_COLLECTOR_VTABLE);
        let second_collector = if start_collector != 0 {
            e.mem.set_u32(frame + 0x38, CAST_COLLECTOR_VTABLE);
            e.mem.set_u32(frame + 0x3c, far);
            for lane in 0..4u32 {
                let word = e.mem.u32(input.addr() + 0x50 + 4 * lane);
                e.mem.set_u32(frame + 0x48 + 4 * lane, word);
            }
            e.mem.set_u32(frame + 0x58, start_collector);
            frame + 0x38
        } else {
            0
        };
        e.call(
            CAST_FORWARD,
            &args![second, first, frame + 0x68, frame + 8, second_collector],
        );
    });
}
