use super::layouts::BhkOrientHingedBodyAction;
use engine_core::prelude::*;
const BASE_LOAD_BINARY: u32 = 0x00c8_6790;
fn swap_cinfo_words(e: &mut Engine, cinfo: u32) {
    for index in 0..10 {
        let address = cinfo + 0x10 + 4 * index;
        let word = e.mem.u32(address);
        e.mem.set_u32(address, word.swap_bytes());
    }
}
const BASE_SAVE_BINARY: u32 = 0x00c8_68b0;
// Typed from 00cb8590
pub fn bhk_orient_hinged_body_action_load_binary(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    stream: Ptr,
) {
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    if e.mem.u8(stream.addr() + 0x1e5) != 1 {
        let cinfo = e.with_stack(4, |e, created| {
            e.vcall(this.addr(), 0xb4, &args![created]).u32()
        });
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00cb8610
pub fn bhk_orient_hinged_body_action_save_binary(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    stream: Ptr,
) {
    let cinfo = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]).u32()
    });
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
}
