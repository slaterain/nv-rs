use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use std::cmp::Ordering;
const ORTHONORMAL_EPSILON: u32 = 0x0101_7d00;
const ROTATION_A: u32 = 0x20;
const ROTATION_B: u32 = 0x60;
// Typed from 00d4fdd0
pub fn prismatic_is_valid(e: &mut Engine, this: Ptr, valid: u32) -> u32 {
    let data = this.addr();
    let ok = e.with_stack(4, |e, scratch| {
        let result = scratch.addr();
        let epsilon = x87_quiet(e.global::<f32>(ORTHONORMAL_EPSILON));
        let got = typed_call!(
            FAMILY,
            0x00cb_2e70,
            crate::havok::state_ops::hkrotation::hk_rotation_is_orthonormal(
                e,
                Ptr::new(data + ROTATION_A),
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
                Ptr::new(data + ROTATION_B),
                result + 3,
                epsilon
            )
        );
        if e.mem.u8(got) == 0 {
            return false;
        }
        let lower = f64::from(x87_quiet(e.mem.f32(data + 0xc8)));
        let upper = f64::from(x87_quiet(e.mem.f32(data + 0xcc)));
        matches!(
            upper.partial_cmp(&lower),
            Some(Ordering::Greater | Ordering::Equal)
        )
    });
    e.mem.set_u8(valid, u8::from(ok));
    valid
}
