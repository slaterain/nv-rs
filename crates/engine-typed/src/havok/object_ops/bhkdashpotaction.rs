use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BINARY_ACTION_LOAD_BINARY: u32 = 0x00c8_a7a0;
fn cinfo_of(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]))
        .u32()
}
fn swap_cinfo_words(e: &mut Engine, cinfo: u32) {
    for offset in (0x10..=0x34).step_by(4) {
        let word = e.mem.u32(cinfo + offset);
        e.mem.set_u32(cinfo + offset, word.swap_bytes());
    }
}
const POOL: u32 = 0x011f_6238;
const POOL_RELEASE: u32 = 0x00aa_4060;
const HK_DASHPOT_CONSTRUCT: u32 = 0x00d4_d980;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocate_havok(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn copy_bytes(e: &mut Engine, to: u32, from: u32, len: u32) {
    let data = e.mem.bytes(from, len);
    e.mem.write(to, &data);
}
fn enter_scope(e: &mut Engine) -> u32 {
    let word = e.tls() + SCOPE_WORD;
    let old = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    old
}
const SCOPE_WORD: u32 = 0x2b4;
fn leave_scope(e: &mut Engine, old: u32) {
    let word = e.tls() + SCOPE_WORD;
    e.mem.set_u32(word, old);
}
// Typed from 00cc3bd0
pub fn bhk_dashpot_action_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(BINARY_ACTION_LOAD_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let cinfo = cinfo_of(e, this);
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00cc3d30
pub fn bhk_dashpot_action_kill_cinfo(e: &mut Engine, this: Ptr, kill: u32) {
    if kill.to_le_bytes()[0] == 0 {
        return;
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    if cinfo != 0 {
        let adjust = e.mem.u8(cinfo.wrapping_sub(1)) as u32;
        e.call(POOL_RELEASE, &args![POOL, cinfo.wrapping_sub(adjust)]);
    }
    e.mem.set_u32(this.addr() + 0xc, 0);
}

// Typed from 00cc3f40
pub fn bhk_dashpot_action_init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let old = enter_scope(e);
    let block = allocate_havok(e, 0x60);
    let first = e.mem.u32(cinfo + 4);
    let second = e.mem.u32(cinfo + 8);
    let action = e
        .call(HK_DASHPOT_CONSTRUCT, &args![block, first, second, 0u32])
        .u32();
    copy_bytes(e, action + 0x30, cinfo + 0x20, 16);
    copy_bytes(e, action + 0x20, cinfo + 0x10, 16);
    let distance = x87_quiet_bits(e.mem.u32(cinfo + 0x30));
    e.mem.set_u32(action + 0x40, distance);
    let damping = x87_quiet_bits(e.mem.u32(cinfo + 0x34));
    e.mem.set_u32(action + 0x44, damping);
    e.vcall(this.addr(), 0x8c, &args![action]);
    e.call(REMOVE_REFERENCE, &args![action]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    leave_scope(e, old);
}
