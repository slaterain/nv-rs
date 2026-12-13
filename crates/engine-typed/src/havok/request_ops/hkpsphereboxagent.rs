use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PENETRATION_COLLECTOR_VTABLE: u32 = 0x010c_e81c;
const CLOSEST_POINTS_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
const SYMMETRIC_COLLECTOR_VALUE: u32 = 0x0104_da48;
// Typed from 00d3cf80
pub fn hkp_symmetric_agent_linear_cast_sphere_box_agent_get_penetrations(
    e: &mut Engine,
    this: u32,
    a: u32,
    b: u32,
    c: u32,
    collector: u32,
) {
    e.with_stack(0xc, |e, wrapper| {
        e.mem.set_u32(wrapper.addr(), PENETRATION_COLLECTOR_VTABLE);
        e.mem.set_u8(wrapper.addr() + 4, 0);
        e.mem.set_u32(wrapper.addr() + 8, collector);
        typed_call!(
            FAMILY,
            0x00d3_c590,
            crate::havok::service_ops::hkpsphereboxagent::hkp_sphere_box_agent_get_penetrations(
                e,
                this,
                b,
                a,
                c,
                wrapper.addr()
            )
        );
    });
}

// Typed from 00d3cfc0
pub fn check_symmetric_penetrations(e: &mut Engine, a: u32, b: u32, c: u32, collector: u32) {
    e.with_stack(0xc, |e, wrapper| {
        e.mem.set_u32(wrapper.addr(), PENETRATION_COLLECTOR_VTABLE);
        e.mem.set_u8(wrapper.addr() + 4, 0);
        e.mem.set_u32(wrapper.addr() + 8, collector);
        typed_call!(FAMILY,0x00d3_c440, crate::havok::dispatch_ops::hkpsphereboxagent::hkp_sphere_box_agent_static_get_penetrations(e, b, a, c, wrapper.addr()));
    });
}

// Typed from 00d3d000
pub fn hkp_symmetric_agent_linear_cast_sphere_box_agent_get_closest_points(
    e: &mut Engine,
    this: u32,
    a: u32,
    b: u32,
    c: u32,
    collector: u32,
) {
    e.with_stack(0xc, |e, wrapper| {
        let value = x87_quiet(e.mem.f32(SYMMETRIC_COLLECTOR_VALUE));
        e.mem.set_u32(wrapper.addr() + 8, collector);
        e.mem.set_f32(wrapper.addr() + 4, value);
        e.mem
            .set_u32(wrapper.addr(), CLOSEST_POINTS_COLLECTOR_VTABLE);
        typed_call!(
            FAMILY,
            0x00d3_c910,
            crate::havok::dispatch_ops::hkpsphereboxagent::sphere_box_closest(
                e,
                this,
                b,
                a,
                c,
                wrapper.addr()
            )
        );
    });
}

// Typed from 00d3d040
pub fn check_symmetric_closest_points(e: &mut Engine, a: u32, b: u32, c: u32, collector: u32) {
    e.with_stack(0xc, |e, wrapper| {
        let value = x87_quiet(e.mem.f32(SYMMETRIC_COLLECTOR_VALUE));
        e.mem.set_f32(wrapper.addr() + 4, value);
        e.mem.set_u32(wrapper.addr() + 8, collector);
        e.mem
            .set_u32(wrapper.addr(), CLOSEST_POINTS_COLLECTOR_VTABLE);
        typed_call!(
            FAMILY,
            0x00d3_cc00,
            crate::havok::dispatch_ops::hkpsphereboxagent::static_sphere_box_closest(
                e,
                b,
                a,
                c,
                wrapper.addr()
            )
        );
    });
}
