use engine_core::prelude::*;
const STATIC_GET_PENETRATIONS: u32 = 0x00d3_12f0;
const STATIC_GET_CLOSEST_POINTS: u32 = 0x00d3_1110;
const STATIC_LINEAR_CAST: u32 = 0x00d3_0f50;
// Typed from 00d2dd30
pub fn hkp_bv_tree_stream_agent_get_penetrations(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    e.call(
        STATIC_GET_PENETRATIONS,
        &args![body_a, body_b, input, collector],
    );
}

// Typed from 00d2dd50
pub fn hkp_bv_tree_stream_agent_get_closest_points(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    e.call(
        STATIC_GET_CLOSEST_POINTS,
        &args![body_a, body_b, input, collector],
    );
}

// Typed from 00d2dd70
pub fn hkp_bv_tree_stream_agent_linear_cast(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    e.call(
        STATIC_LINEAR_CAST,
        &args![body_a, body_b, input, cast_collector, start_collector],
    );
}
