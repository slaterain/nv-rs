use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MOTION_STATE: u32 = 0x10;
// Typed from 00c86610
pub fn hkp_motion_get_motion_state_and_velocities_and_deactivation_type(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) {
    let from: Ptr = Ptr::new(this.addr() + MOTION_STATE);
    let to = Ptr::new(other.addr() + MOTION_STATE);
    typed_call!(
        FAMILY,
        0x00c8_6660,
        crate::havok::dispatch_ops::hkpmotion::hk_motion_state_assign(e, to, from)
    );
    for offset in (0..0x20).step_by(4) {
        let word = e.mem.u32(this.addr() + 0xd0 + offset);
        e.mem.set_u32(other.addr() + 0xd0 + offset, word);
    }
    let byte = e.mem.u8(this.addr() + 9);
    e.mem.set_u8(other.addr() + 9, byte);
}
