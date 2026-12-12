use super::layouts::HkpTransformShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const CONTAINER_VTABLE: u32 = 0x010c_6fd0;
const SHAPE_VTABLE: u32 = 0x010c_c41c;
// Typed from 00cf5990
pub fn hkp_transform_shape_hkp_transform_shape(
    e: &mut Engine,
    this: Ptr<HkpTransformShape>,
    child: Ptr,
    transform: Ptr,
) -> Ptr<HkpTransformShape> {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr() + 8, 0);
    e.mem.set_u32(this.addr() + 0xc, 0xf);
    e.mem.set_u32(this.addr(), SHAPE_VTABLE);
    e.mem.set_u32(this.addr() + 0x10, CONTAINER_VTABLE);
    e.mem.set_u32(this.addr() + 0x14, child.addr());
    e.call(ADD_REFERENCE, &args![child]);
    typed_call!(FAMILY,0x00cf_5950, crate::havok::dispatch_ops::hkptransformshape::set_transform_copies_the_matrix_and_sets_the_quaternion(e, this.cast(), transform));
    this
}
