use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MOTION_THIN_BOX_INERTIA: u8 = 6;
const MOTION_TYPE: u32 = 0x08;
const THIN_BOX_MOTION_VTABLE: u32 = 0x010c_6e34;
// Typed from 00d21930
pub fn thin_box_motion_constructor_sets_vtable_and_type(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d1_e690,
        crate::havok::vector_ops::hkpboxmotion::construct_fills_the_box_motion_fields(
            e,
            this,
            Ptr::new(first),
            Ptr::new(second)
        )
    );
    e.mem.set_u32(this.addr(), THIN_BOX_MOTION_VTABLE);
    e.mem
        .set_u8(this.addr() + MOTION_TYPE, MOTION_THIN_BOX_INERTIA);
    this
}
