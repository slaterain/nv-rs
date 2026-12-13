use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FIXED_MOTION_VTABLE: u32 = 0x010c_6cdc;
// Typed from 00d1e160
pub fn hkp_fixed_rigid_motion_construct(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    rotation: Ptr,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d1_dfa0,
        crate::havok::sdk::hkpkeyframedrigidmotion::hkp_keyframed_rigid_motion_construct(
            e, this, position, rotation
        )
    );
    e.mem.set_u32(this.addr(), FIXED_MOTION_VTABLE);
    e.mem.set_u8(this.addr() + 8, 5);
    this
}
