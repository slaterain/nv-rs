use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ORTHONORMAL_TOLERANCE: u32 = 0x0101_7d00;
// Typed from 00e3b500
pub fn hkp_rotational_constraint_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    typed_call!(
        FAMILY,
        0x00d2_1a60,
        crate::havok::scene_ops::hkpconstraintdata::hkp_constraint_data_get_constraint_info_util(
            e,
            Ptr::new(this.addr().wrapping_add(0x10)),
            0x74u32,
            info
        )
    );
}

// Typed from 00e3b550
pub fn hkp_rotational_constraint_data_is_valid(e: &mut Engine, this: Ptr, valid: Ptr) -> Ptr {
    let tolerance = x87_quiet_bits(e.global::<u32>(ORTHONORMAL_TOLERANCE));
    let result = e.with_stack(2, |e, buffer| {
        let buffer = buffer.addr();
        let first = typed_call!(
            FAMILY,
            0x00cb_2e70,
            crate::havok::state_ops::hkrotation::hk_rotation_is_orthonormal(
                e,
                Ptr::new(this.addr().wrapping_add(0x20)),
                buffer,
                f32::from_bits(tolerance)
            )
        );
        if e.mem.u8(first) != 0 {
            let second = typed_call!(
                FAMILY,
                0x00cb_2e70,
                crate::havok::state_ops::hkrotation::hk_rotation_is_orthonormal(
                    e,
                    Ptr::new(this.addr().wrapping_add(0x50)),
                    buffer + 1,
                    f32::from_bits(tolerance)
                )
            );
            return e.mem.u8(second) != 0;
        }
        false
    });
    e.mem.set_u8(valid.addr(), u8::from(result));
    valid
}
