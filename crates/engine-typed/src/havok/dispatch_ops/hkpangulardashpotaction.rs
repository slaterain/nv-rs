use engine_core::prelude::*;
const ANGULAR_DASHPOT_VTABLE: u32 = 0x010d_09f4;
const BINARY_ACTION_CONSTRUCT: u32 = 0x00cf_4d80;
const DEFAULT_DAMPING: u32 = 0x0101_3ea4;
const DEFAULT_ROTATION: u32 = 0x010c_71b0;
const DEFAULT_STRENGTH: u32 = 0x0101_e2bc;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00d4dbe0
pub fn hkp_angular_dashpot_action_construct(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    user_data: u32,
) -> Ptr {
    let base = this.addr();
    e.call(
        BINARY_ACTION_CONSTRUCT,
        &args![this, body_a, body_b, user_data],
    );
    let strength = x87_quiet(e.mem.f32(DEFAULT_STRENGTH));
    e.mem.set_f32(base + 0x30, strength);
    e.mem.set_u32(base, ANGULAR_DASHPOT_VTABLE);
    let damping = x87_quiet(e.mem.f32(DEFAULT_DAMPING));
    e.mem.set_f32(base + 0x34, damping);
    copy_vec(e, DEFAULT_ROTATION, base + 0x20);
    this
}
