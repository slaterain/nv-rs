use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;
const COUNT_MALLEABLE: u32 = 0x0126_830c;
const VTABLE_MALLEABLE: u32 = 0x010c_81ac;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00ca9860
pub fn bhk_malleable_constraint_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_MALLEABLE);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(COUNT_MALLEABLE);
    e.mem.set_u32(COUNT_MALLEABLE, count.wrapping_sub(1));
    e.call(CONSTRAINT_DESTRUCT, &args![this]);
}

// Typed from 00ca9b40
pub fn ahkp_malleable_constraint_data_set_child(e: &mut Engine, this: Ptr, child: u32) {
    let (word, saved) = enter_scope(e);
    if child != 0 {
        e.call(ADD_REFERENCE, &args![child]);
    }
    let old = e.mem.u32(this.addr() + 0xc);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.mem.set_u32(this.addr() + 0xc, child);
    e.mem.set_u32(word, saved);
}
