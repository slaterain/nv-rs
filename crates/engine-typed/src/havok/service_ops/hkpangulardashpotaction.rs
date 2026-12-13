use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ACTION_SIZE: u32 = 0x40;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00d4dc30
pub fn hkp_angular_dashpot_action_clone(e: &mut Engine, this: Ptr, bodies: u32, other: u32) -> Ptr {
    if e.mem.u32(bodies + 4) != 2 || e.mem.u32(other + 4) != 0 {
        return Ptr::new(0);
    }
    let base = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![ACTION_SIZE]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([ACTION_SIZE.to_le_bytes()[0], ACTION_SIZE.to_le_bytes()[1]]),
    );
    let array = e.mem.u32(bodies);
    let (body_a, body_b) = (e.mem.u32(array), e.mem.u32(array + 4));
    let user_data = e.mem.u32(base + 0x10);
    let copy = typed_call!(
        FAMILY,
        0x00d4_dbe0,
        crate::havok::dispatch_ops::hkpangulardashpotaction::hkp_angular_dashpot_action_construct(
            e,
            Ptr::new(block),
            body_a,
            body_b,
            user_data
        )
    )
    .cast::<()>();
    copy_vec(e, base + 0x20, block + 0x20);
    let strength = x87_quiet(e.mem.f32(base + 0x30));
    e.mem.set_f32(block + 0x30, strength);
    let damping = x87_quiet(e.mem.f32(base + 0x34));
    e.mem.set_f32(block + 0x34, damping);
    copy
}
