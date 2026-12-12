use super::layouts::BhkLiquidAction;
use engine_core::prelude::*;
const UNARY_SAVE_BINARY: u32 = 0x00c8_68b0;
fn swap_cinfo_words(e: &mut Engine, info: u32) {
    for offset in [8, 0xc, 0x10, 0x14] {
        let word = e.mem.u32(info + offset);
        e.mem.set_u32(info + offset, word.swap_bytes());
    }
}
// Typed from 00cbc6a0
pub fn bhk_liquid_action_save_binary(e: &mut Engine, this: Ptr<BhkLiquidAction>, stream: u32) {
    let info = e
        .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
        .u32();
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_cinfo_words(e, info);
    }
    e.call(UNARY_SAVE_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_cinfo_words(e, info);
    }
}
