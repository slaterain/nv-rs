use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const QUATERNION_SET_AND_NORMALIZE: u32 = 0x00cb_2830;
// Typed from 00cb2d70
pub fn hk_rotation_is_ok(e: &mut Engine, this: Ptr, result: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00cd_4af0,
        crate::havok::object_ops::hkmatrix3::hk_matrix3_is_ok(e, this, Ptr::new(result))
    );
    result
}

// Typed from 00cb2e30
pub fn hk_rotation_set_axis_angle(e: &mut Engine, this: Ptr, axis: u32, angle: f32) {
    e.with_stack(0x10, |e, quaternion| {
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(e, quaternion, Ptr::new(axis), x87_quiet(angle))
        );
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(e, this, quaternion)
        );
    });
}

// Typed from 00cb2fc0
pub fn hk_rotation_renormalize(e: &mut Engine, this: Ptr) {
    e.with_stack(0x10, |e, quaternion| {
        e.call(QUATERNION_SET_AND_NORMALIZE, &args![quaternion, this]);
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(e, this, quaternion)
        );
    });
}
