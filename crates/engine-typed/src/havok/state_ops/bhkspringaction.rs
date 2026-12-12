use engine_core::prelude::*;
const BINARY_SAVE_BINARY: u32 = 0x00c8_aac0;
fn swap_cinfo_words(e: &mut Engine, info: u32) {
    for index in 0..11 {
        let word = e.mem.u32(info + 0x10 + 4 * index);
        e.mem.set_u32(info + 0x10 + 4 * index, word.swap_bytes());
    }
}
// Typed from 00cc2e50
pub fn bhk_spring_action_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let info = e
        .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
        .u32();
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_cinfo_words(e, info);
    }
    e.call(BINARY_SAVE_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_cinfo_words(e, info);
    }
}
