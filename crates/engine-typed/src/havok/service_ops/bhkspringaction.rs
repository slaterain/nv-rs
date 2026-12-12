use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_OBJECT: u32 = 0x011f_6238;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00cc2f90
pub fn bhk_spring_action_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let empty = e.mem.u32(me + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, 0x50u32]).u32();
        let pad = 0x10 - (block & 0xf) as u8;
        let aligned = block.wrapping_add(u32::from(pad));
        e.mem.set_u8(aligned.wrapping_sub(1), pad);
        let info = typed_call!(
            FAMILY,
            0x00cc_2f40,
            crate::havok::dispatch_ops::bhkspringaction::writes_the_default_cinfo(
                e,
                Ptr::new(aligned)
            )
        )
        .cast::<()>()
        .addr();
        let has_action = e.mem.u32(me + 8) != 0;
        e.mem.set_u32(me + 0xc, info);
        if has_action {
            typed_call!(FAMILY,0x00cc_2b60, crate::havok::dispatch_ops::bhkspringaction::copies_the_havok_floats_vectors_and_flags_when_there_is_an_action(e, this, info));
        }
    }
    let info = e.mem.u32(me + 0xc);
    e.mem.set_u32(word, saved);
    info
}
