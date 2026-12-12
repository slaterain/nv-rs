use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d33b70
pub fn hkp_convex_list_agent_get_closest_points(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    typed_call!(FAMILY,0x00d3_39d0, crate::havok::agent_ops::hkpconvexlistagent::hkp_convex_list_agent_static_get_closest_points(e, body_a, body_b, input, collector));
}
