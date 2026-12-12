use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DEFAULT_GAIN: u32 = 0x0101_62c0;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_OBJECT: u32 = 0x011f_6238;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00cc3630
pub fn bhk_motor_action_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let empty = e.mem.u32(me + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, 0x40u32]).u32();
        let pad = 0x10 - (block & 0xf) as u8;
        let info = block.wrapping_add(u32::from(pad));
        e.mem.set_u8(info.wrapping_sub(1), pad);
        e.mem.set_u32(info, 0);
        e.mem.set_u32(info + 4, 0);
        for offset in [0x10, 0x14, 0x18, 0x1c, 0x20] {
            e.mem.set_u32(info + offset, 0);
        }
        let gain = x87_quiet_bits(e.mem.u32(DEFAULT_GAIN));
        e.mem.set_u32(info + 0x24, gain);
        e.mem.set_u8(info + 0x28, 1);
        let has_action = e.mem.u32(me + 8) != 0;
        e.mem.set_u32(me + 0xc, info);
        if has_action {
            typed_call!(
                FAMILY,
                0x00cc_3320,
                crate::havok::dispatch_ops::bhkmotoraction::copies_the_vector_and_the_two_floats(
                    e, this, info
                )
            );
        }
    }
    let info = e.mem.u32(me + 0xc);
    e.mem.set_u32(word, saved);
    info
}
