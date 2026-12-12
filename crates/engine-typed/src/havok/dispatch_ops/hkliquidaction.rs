use engine_core::prelude::*;
const ACTION_CONSTRUCT: u32 = 0x00d2_b260;
const CLASS_VTABLE: u32 = 0x010c_e740;
const VECTOR_START: u32 = 0x0101_1d78;
// Typed from 00d2c910
pub fn hk_liquid_action_hk_liquid_action(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
) -> u32 {
    e.call(ACTION_CONSTRUCT, &args![this, first, second]);
    let start = e.mem.u32(VECTOR_START);
    e.mem.set_u32(this, CLASS_VTABLE);
    for lane in 0..4 {
        e.mem.set_u32(this + 0x20 + 4 * lane, start);
    }
    this
}
