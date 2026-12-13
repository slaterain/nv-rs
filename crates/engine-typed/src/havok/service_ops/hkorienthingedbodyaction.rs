use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ACTION_SIZE: u32 = 0x60;
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_vec(e: &mut Engine, address: u32, lanes: Vec4) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
type Vec4 = [f32; 4];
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
// Typed from 00d2b110
pub fn hk_orient_hinged_body_action_clone(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let mut result = 0;
    if e.mem.u32(first + 4) == 2 && e.mem.u32(second + 4) == 0 {
        let block = havok_allocate(e, ACTION_SIZE);
        let owner = e.mem.u32(e.mem.u32(first));
        let gain = f32::from_bits(x87_quiet_bits(e.mem.u32(this + 0x50)));
        let damping = f32::from_bits(x87_quiet_bits(e.mem.u32(this + 0x54)));
        let world = e.mem.u32(this + 0x10);
        result = typed_call!(FAMILY,0x00d2_acf0, crate::havok::dispatch_ops::hkorienthingedbodyaction::hk_orient_hinged_body_action_hk_orient_hinged_body_action(e, block, owner, this + 0x20, this + 0x30, gain, damping, world));
        let reference = load_vec(e, this + 0x40);
        store_vec(e, result + 0x40, reference);
    }
    e.mem.set_u32(word, saved);
    result
}
