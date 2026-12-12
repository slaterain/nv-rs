use super::layouts::HkpConvexTransformShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SHAPE_TYPE: u32 = 0x0c;
const TRANSFORM: u32 = 0x20;
const VTABLE: u32 = 0x010d_102c;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00d5d7a0
pub fn hkp_convex_transform_shape_constructor(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    shape: Ptr,
    transform: Ptr,
    flag: u32,
) -> Ptr<HkpConvexTransformShape> {
    let radius = x87_quiet(e.mem.f32(shape.addr() + 0x10));
    typed_call!(
        FAMILY,
        0x00c9_e340,
        crate::havok::sdk::hkpconvexshape::hkp_convex_transform_shape_base_ctor(
            e,
            this.cast(),
            SHAPE_TYPE,
            radius,
            shape,
            flag
        )
    );
    e.set(this, HkpConvexTransformShape::vtable, VTABLE);
    for index in 0..4 {
        copy_vec(
            e,
            transform.addr() + 0x10 * index,
            this.addr() + TRANSFORM + 0x10 * index,
        );
    }
    this
}
