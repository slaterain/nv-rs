use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PENETRATION_COLLECTOR_VTABLE: u32 = 0x010c_e81c;
const CLOSEST_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
const NEARLY_FLOAT_MAX: u32 = 0x0104_da48;
// Typed from 00d37860
pub fn reverse_penetration_bodies(e: &mut Engine, a0: Ptr, a1: Ptr, a2: u32, a3: u32) {
    e.with_stack(0xc, |e, collector| {
        let c = collector.addr();
        e.mem.set_u32(c + 8, a3);
        e.mem.set_u8(c + 4, 0);
        e.mem.set_u32(c, PENETRATION_COLLECTOR_VTABLE);
        typed_call!(FAMILY,0x00d3_74f0, crate::havok::scene_ops::hkpmultirayconvexagent::hkp_multi_ray_convex_agent_static_get_penetrations(e, a1, a0, a2, collector));
    });
}

// Typed from 00d37b90
pub fn hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_closest_points(
    e: &mut Engine,
    this: u32,
    a0: Ptr,
    a1: Ptr,
    a2: u32,
    a3: u32,
) {
    e.with_stack(0xc, |e, collector| {
        let c = collector.addr();
        e.mem.set_u32(c + 8, a3);
        let limit = x87_quiet_bits(e.mem.u32(NEARLY_FLOAT_MAX));
        e.mem.set_u32(c + 4, limit);
        e.mem.set_u32(c, CLOSEST_COLLECTOR_VTABLE);
        typed_call!(FAMILY,0x00d3_7010, crate::havok::scene_ops::hkpmultirayconvexagent::hkp_multi_ray_convex_agent_get_closest_points(e, Ptr::new(this), a1, a0, a2, collector));
    });
}

// Typed from 00d37bd0
pub fn hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_penetrations(
    e: &mut Engine,
    this: u32,
    a0: Ptr,
    a1: Ptr,
    a2: u32,
    a3: u32,
) {
    e.with_stack(0xc, |e, collector| {
        let c = collector.addr();
        e.mem.set_u32(c + 8, a3);
        e.mem.set_u8(c + 4, 0);
        e.mem.set_u32(c, PENETRATION_COLLECTOR_VTABLE);
        typed_call!(FAMILY,0x00d3_7690, crate::havok::scene_ops::hkpmultirayconvexagent::hkp_multi_ray_convex_agent_get_penetrations(e, this, a1, a0, a2, collector));
    });
}
