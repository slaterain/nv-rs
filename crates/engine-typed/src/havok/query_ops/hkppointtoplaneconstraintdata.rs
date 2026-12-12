use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASIS: u32 = 0x60;
const ORTHONORMAL_EPSILON: u32 = 0x0101_7d00;
const ROTATION: u32 = 0x20;
// Typed from 00d84b70
pub fn point_to_plane_is_valid(e: &mut Engine, this: Ptr, valid: u32) -> u32 {
    let data = this.addr();
    let ok = e.with_stack(8, |e, scratch| {
        let result = scratch.addr();
        let epsilon = x87_quiet(e.global::<f32>(ORTHONORMAL_EPSILON));
        let got = typed_call!(
            FAMILY,
            0x00cb_2e70,
            crate::havok::state_ops::hkrotation::hk_rotation_is_orthonormal(
                e,
                Ptr::new(data + ROTATION),
                result + 2,
                epsilon
            )
        );
        if e.mem.u8(got) == 0 {
            return false;
        }
        let epsilon = x87_quiet(e.global::<f32>(ORTHONORMAL_EPSILON));
        let got = typed_call!(
            FAMILY,
            0x00cb_2e70,
            crate::havok::state_ops::hkrotation::hk_rotation_is_orthonormal(
                e,
                Ptr::new(data + BASIS),
                result + 3,
                epsilon
            )
        );
        e.mem.u8(got) != 0
    });
    e.mem.set_u8(valid, u8::from(ok));
    valid
}
