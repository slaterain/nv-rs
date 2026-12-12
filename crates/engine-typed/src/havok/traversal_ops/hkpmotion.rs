use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MOTION_STATE: u32 = 0x10;
// Typed from 00c86380
pub fn hkp_motion_set_center_of_mass_in_local(e: &mut Engine, this: Ptr, centre: u32) {
    typed_call!(FAMILY,0x00cf_14a0, crate::havok::sdk::hkswepttransformutil::hk_swept_transform_util_set_centre_of_rotation_local(e, Ptr::new(centre), Ptr::new(this.addr() + MOTION_STATE)));
}

// Typed from 00c863a0
pub fn hkp_motion_set_position(e: &mut Engine, this: Ptr, position: u32) {
    typed_call!(
        FAMILY,
        0x00cf_20d0,
        crate::havok::contact_ops::hkswepttransformutil::hk_swept_transform_util_warp_to_position(
            e,
            Ptr::new(position),
            Ptr::new(this.addr() + MOTION_STATE)
        )
    );
}

// Typed from 00c863c0
pub fn hkp_motion_set_rotation(e: &mut Engine, this: Ptr, rotation: u32) {
    typed_call!(
        FAMILY,
        0x00cf_2160,
        crate::havok::service_ops::hkswepttransformutil::hk_swept_transform_util_warp_to_rotation(
            e,
            Ptr::new(rotation),
            Ptr::new(this.addr() + MOTION_STATE)
        )
    );
}

// Typed from 00c86400
pub fn hkp_motion_set_transform(e: &mut Engine, this: Ptr, transform: u32) {
    typed_call!(
        FAMILY,
        0x00cf_2020,
        crate::havok::sdk::hkswepttransformutil::hk_swept_transform_util_warp_to_ov2(
            e,
            Ptr::new(transform),
            Ptr::new(this.addr() + MOTION_STATE)
        )
    );
}

// Typed from 00c86490
pub fn hkp_motion_approx_transform_at(e: &mut Engine, this: Ptr, time: u32, transform: u32) {
    typed_call!(
        FAMILY,
        0x00cf_22d0,
        crate::havok::vector_ops::hkswepttransform::hk_swept_transform_approx_transform_at(
            e,
            Ptr::new(this.addr() + 0x50),
            f32::from_bits(x87_quiet_bits(time)),
            Ptr::new(transform)
        )
    );
}
