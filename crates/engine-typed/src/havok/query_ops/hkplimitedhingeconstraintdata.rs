use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ORTHONORMAL_TOLERANCE: u32 = 0x0101_7d00;
// Typed from 00cb9020
pub fn hkp_limited_hinge_constraint_data_is_valid(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let me = this.addr();
    let tolerance = x87_quiet_bits(e.global::<u32>(ORTHONORMAL_TOLERANCE));
    let valid = e.with_stack(4, |e, flags| {
        let first = typed_call!(
            FAMILY,
            0x00cb_2e70,
            crate::havok::state_ops::hkrotation::hk_rotation_is_orthonormal(
                e,
                Ptr::new(me + 0x20),
                flags.addr() + 2,
                f32::from_bits(tolerance)
            )
        );
        if e.mem.u8(first) == 0 {
            return false;
        }
        let second = typed_call!(
            FAMILY,
            0x00cb_2e70,
            crate::havok::state_ops::hkrotation::hk_rotation_is_orthonormal(
                e,
                Ptr::new(me + 0x60),
                flags.addr() + 3,
                f32::from_bits(tolerance)
            )
        );
        if e.mem.u8(second) == 0 {
            return false;
        }
        e.mem.u8(me + 0xa2) == 0 || e.mem.u8(me + 0xc2) != 0
    });
    e.mem.set_u8(result.addr(), u8::from(valid));
    result
}
