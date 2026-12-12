use engine_core::prelude::*;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
const BASE_DESTRUCT: u32 = 0x00a5_d3d0;
const VTABLE_REF_OBJECT: u32 = 0x010c_5b54;
// Typed from 00c87c90
pub fn bhk_ref_object_link(e: &mut Engine, this: Ptr, add_lanes: u8) {
    let (word, saved) = enter_scope(e);
    let object = e.mem.u32(this.addr() + 8);
    if object != 0 {
        if add_lanes != 0 {
            e.call(ADD_REFERENCE, &args![object]);
        } else {
            e.call(REMOVE_REFERENCE, &args![object]);
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c87d20
pub fn bhk_ref_object_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_REF_OBJECT);
    let (word, saved) = enter_scope(e);
    let object = e.mem.u32(this.addr() + 8);
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(word, saved);
    e.call(BASE_DESTRUCT, &args![this]);
}
