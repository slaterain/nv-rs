use super::layouts::BhkLiquidAction;
use engine_core::prelude::*;
const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;
fn swap_cinfo_words(e: &mut Engine, info: u32) {
    for offset in [8, 0xc, 0x10, 0x14] {
        let word = e.mem.u32(info + offset);
        e.mem.set_u32(info + offset, word.swap_bytes());
    }
}
const ALLOCATE: u32 = 0x00aa_13e0;
const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
const CONSTRUCT: u32 = 0x00cb_c550;
const UNARY_COPY_MEMBERS: u32 = 0x00c8_6800;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
const SHAPE_POOL: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const UNARY_COPY_CINFO: u32 = 0x00c8_67d0;
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}
// Typed from 00cbc650
pub fn bhk_liquid_action_load_binary(e: &mut Engine, this: Ptr<BhkLiquidAction>, stream: u32) {
    e.call(UNARY_LOAD_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let info = e
            .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
            .u32();
        swap_cinfo_words(e, info);
    }
}

// Typed from 00cbca20
pub fn bhk_liquid_action_create_clone(
    e: &mut Engine,
    this: Ptr<BhkLiquidAction>,
    process_info: u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    e.call(CLONE_CRIT_LOCK, &args![]);
    let block = e.call(ALLOCATE, &args![0x40u32]).u32();
    let clone = if block != 0 {
        e.call(CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    e.call(UNARY_COPY_MEMBERS, &args![this, clone, process_info]);
    e.call(CLONE_CRIT_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cbcad0
pub fn bhk_liquid_action_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkLiquidAction>,
    created: Ptr,
) -> u32 {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let empty = e.get(this, BhkLiquidAction::pInfo) == 0;
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = e.call(POOL_ALLOCATE, &args![SHAPE_POOL, 0x28u32]).u32();
        let pad = 0x10 - (block & 0xf) as u8;
        let info = block.wrapping_add(u32::from(pad));
        e.mem.set_u8(info.wrapping_sub(1), pad);
        e.mem.set_u32(info, 0);
        copy_float(e, 0x0103_0020, info + 8);
        e.mem.set_u32(info + 4, 0);
        copy_float(e, 0x0101_e580, info + 0xc);
        copy_float(e, 0x0101_e6ec, info + 0x10);
        copy_float(e, 0x0101_e580, info + 0x14);
        e.set(this, BhkLiquidAction::pInfo, info);
        if e.get(this, BhkLiquidAction::phkObject) != 0 {
            e.call(UNARY_COPY_CINFO, &args![this, info]);
            copy_float(e, me + 0x1c, info + 8);
            copy_float(e, me + 0x20, info + 0xc);
            copy_float(e, me + 0x14, info + 0x10);
            copy_float(e, me + 0x18, info + 0x14);
        }
    }
    let info = e.get(this, BhkLiquidAction::pInfo);
    e.mem.set_u32(word, saved);
    info
}
