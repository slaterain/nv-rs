use engine_core::prelude::*;
const BINARY_ACTION_SAVE_BINARY: u32 = 0x00c8_aac0;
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
// Typed from 00cc3c50
pub fn bhk_dashpot_action_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
    e.call(BINARY_ACTION_SAVE_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
}
