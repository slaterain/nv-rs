use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d36920
pub fn hkp_shape_collection_agent_static_get_closest_points(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    typed_call!(
        FAMILY,
        0x00d3_47d0,
        crate::havok::agent_ops::hkpconvexlistagent::child_walk_stubs_wrap_the_collector_ov2(
            e,
            Ptr::new(body_a),
            Ptr::new(body_b),
            Ptr::new(input),
            collector
        )
    );
}
