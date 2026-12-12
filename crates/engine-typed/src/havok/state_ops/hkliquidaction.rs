use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const APPLY_SLOT: u32 = 0x58;
// Typed from 00d2c960
pub fn hk_liquid_action_apply_action(e: &mut Engine, this: u32, info: u32) {
    let step = x87_quiet_bits(e.mem.u32(info + 8));
    let body = e.mem.u32(this + 0x18);
    e.with_stack(0x10, |e, copy| {
        for lane in 0..4 {
            let value = e.mem.u32(body + 0x120 + 4 * lane);
            e.mem.set_u32(copy.addr() + 4 * lane, value);
        }
        typed_call!(
            FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, Ptr::new(body))
        );
        e.vcall(
            body + 0xe0,
            APPLY_SLOT,
            &args![step, this + 0x20, copy.addr()],
        );
    });
}
