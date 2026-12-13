use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d1e190
pub fn hkp_fixed_rigid_motion_get_position_and_velocities(e: &mut Engine, this: Ptr, out: Ptr) {
    let out = out.addr();
    typed_call!(
        FAMILY,
        0x00c8_6660,
        crate::havok::dispatch_ops::hkpmotion::hk_motion_state_assign(
            e,
            Ptr::new(out + 0x10),
            Ptr::new(this.addr() + 0x10)
        )
    );
    for word in 0..8 {
        e.mem.set_u32(out + 0xd0 + 4 * word, 0);
    }
}
