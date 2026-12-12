use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ACTION_SIZE: u32 = 0x30;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
fn havok_allocate(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
// Typed from 00d2c9d0
pub fn hk_liquid_action_clone(e: &mut Engine, this: u32, first: u32, second: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let mut result = 0;
    if e.mem.u32(first + 4) == 2 && e.mem.u32(second + 4) == 0 {
        let block = havok_allocate(e, ACTION_SIZE);
        let owner = e.mem.u32(e.mem.u32(first));
        let world = e.mem.u32(this + 0x10);
        result = typed_call!(
            FAMILY,
            0x00d2_c910,
            crate::havok::dispatch_ops::hkliquidaction::hk_liquid_action_hk_liquid_action(
                e, block, owner, world
            )
        );
        for lane in 0..4 {
            let value = e.mem.u32(this + 0x20 + 4 * lane);
            e.mem.set_u32(result + 0x20 + 4 * lane, value);
        }
    }
    e.mem.set_u32(word, saved);
    result
}
