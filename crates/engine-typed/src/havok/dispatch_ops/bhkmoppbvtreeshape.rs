use engine_core::prelude::*;
const MOPP_BUILD_CODE: u32 = 0x00d5_4cd0;
const MOPP_CONFIG_INIT: u32 = 0x00d5_4de0;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00cca360
pub fn builds_the_code_and_runs_init_with_a_stack_cinfo(e: &mut Engine, this: Ptr, shape: u32) {
    let (word, saved) = enter_scope(e);
    // The exe's frame (`AND ESP,0xfffffff0`, exception record, `SUB ESP,0x58`, four pushes):
    // 0x74 bytes up to the 16-byte boundary. The cinfo at +0x14 (00cca418), the build settings
    // at +0x24 (00cca3d6).
    e.with_stack(0x74 + 0x10, |e, raw| {
        let frame = ((raw.addr() + 4 + 0xf) & !0xf) - 4;
        let child = e.mem.u32(shape + 8);
        let info = frame + 0x14;
        e.mem.set_u32(info, 0);
        e.mem.set_u32(info + 4, child);
        e.mem.set_u32(info + 0xc, 1.0f32.to_bits());
        let config = frame + 0x24;
        e.call(MOPP_CONFIG_INIT, &args![config]);
        if e.mem.u32(child + 0xc) == 0xe {
            e.mem.set_u8(config + 0x1e, 1);
        }
        let data = if child != 0 { child + 0x10 } else { 0 };
        let code = e.call(MOPP_BUILD_CODE, &args![data, config, 0u32]).u32();
        e.mem.set_u32(info + 8, code);
        e.vcall(this.addr(), 0xb0, &args![info]);
    });
    e.mem.set_u32(word, saved);
}
