use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00cf2160
pub fn hk_swept_transform_util_warp_to_rotation(e: &mut Engine, rotation: Ptr, motion_state: Ptr) {
    typed_call!(
        FAMILY,
        0x00cf_1f80,
        crate::havok::dispatch_ops::hkswepttransformutil::hk_swept_transform_util_warp_to(
            e,
            Ptr::<()>::new(motion_state.addr().wrapping_add(0x30)),
            rotation,
            motion_state
        )
    );
}
