use super::layouts::HkpSphereShape;
use super::store_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SPHERE_SHAPE_CLASS: u32 = 0x0126_8940;

const SPHERE_SHAPE_VTABLE: u32 = 0x010c_b5ac;
// Typed from 00cd8040
pub fn hkp_sphere_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpSphereShape>,
    collector: u32,
    _unused_1: u32,
) {
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::sdk::hkreferencedobject::calc_content_statistics(
            e,
            this.cast(),
            Ptr::new(collector),
            Ptr::new(SPHERE_SHAPE_CLASS)
        )
    );
}

// Typed from 00cd8060
pub fn hkp_sphere_shape_get_supporting_vertex_impl(
    e: &mut Engine,
    _this: Ptr<HkpSphereShape>,
    _direction: Ptr,
    out: Ptr,
) {
    store_vec(e, out.addr(), [0.0; 4]);
}

// Typed from 00cd80c0
pub fn hkp_sphere_shape_get_centre_impl(e: &mut Engine, _this: Ptr<HkpSphereShape>, out: Ptr) {
    store_vec(e, out.addr(), [0.0; 4]);
}

// Typed from 00cd80e0
pub fn hkp_sphere_shape_get_first_vertex(e: &mut Engine, _this: Ptr<HkpSphereShape>, out: Ptr) {
    store_vec(e, out.addr(), [0.0; 4]);
}

// Typed from 00cd8140
pub fn hkp_sphere_shape_get_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr<HkpSphereShape>,
    out: Ptr,
) -> Ptr {
    store_vec(e, out.addr(), [0.0; 4]);
    let radius = e.get(this, HkpSphereShape::m_radius);
    e.mem.set_f32(out.addr() + 0xc, x87_quiet(radius));
    out
}

// Typed from 00cd8160
pub fn hkp_sphere_shape_construct(
    e: &mut Engine,
    this: Ptr<HkpSphereShape>,
    radius: f32,
) -> Ptr<HkpSphereShape> {
    let base = this.addr();
    e.mem.set_u32(base + 0x10, x87_quiet_bits(radius.to_bits()));
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0xc, 1);
    e.mem.set_u32(base, SPHERE_SHAPE_VTABLE);
    this
}
