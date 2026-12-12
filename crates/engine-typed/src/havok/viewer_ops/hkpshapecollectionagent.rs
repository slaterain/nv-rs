use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d36990
pub fn hkp_shape_collection_agent_static_get_penetrations(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    typed_call!(
        FAMILY,
        0x00d3_4790,
        crate::havok::agent_ops::hkpconvexlistagent::child_walk_stubs_wrap_the_collector(
            e,
            Ptr::new(body_a),
            Ptr::new(body_b),
            Ptr::new(input),
            collector
        )
    );
}
