use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn chain_end(e: &Engine, start: u32) -> u32 {
    let mut link = start;
    loop {
        let next = e.mem.u32(link + 0xc);
        if next == 0 {
            return link;
        }
        link = next;
    }
}
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00cb9810
pub fn a_known_body_is_not_added(e: &mut Engine, this: u32, first: u32, second: u32) {
    let (word, saved) = enter_scope(e);
    let count = e.mem.i32(this + 0xc);
    let mut found = false;
    let mut index = 0i32;
    while index < count && !found {
        let root = chain_end(e, second);
        let records = e.mem.u32(this + 8);
        let record_word = e
            .mem
            .u32(records.wrapping_add(index as u32 * 16).wrapping_add(8));
        found = root == record_word;
        index += 1;
    }
    if !found {
        typed_call!(FAMILY,0x00cb_7550, crate::havok::state_ops::hkpallcdbodypaircollector::hkp_all_cd_body_pair_collector_add_cd_body_pair(e, this, first, second));
    }
    e.mem.set_u32(word, saved);
}
