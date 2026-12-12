use engine_core::prelude::*;
const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
// Typed from 00ca6610
pub fn bhk_ni_tri_strips_shape_can_share(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    e.call(SHAPE_CAN_SHARE, &args![this, other]).u8()
}
