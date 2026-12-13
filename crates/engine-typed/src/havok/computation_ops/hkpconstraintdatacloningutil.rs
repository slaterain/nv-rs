use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d85ba0
pub fn assign_extended_atoms(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(FAMILY,0x00d8_5300, crate::havok::sdk::support_96_locators_follow_both_kinds_of_wrapper::record_copy_moves_the_word_and_eight_vectors(e, this, source.addr()));
    let (to, from) = (this.addr(), source.addr());
    let word = e.mem.u16(from + 0x90);
    e.mem.set_u16(to + 0x90, word);
    let byte = e.mem.u8(from + 0x92);
    e.mem.set_u8(to + 0x92, byte);
    let word = e.mem.u16(from + 0x94);
    e.mem.set_u16(to + 0x94, word);
    let word = e.mem.u16(from + 0x96);
    e.mem.set_u16(to + 0x96, word);
    for offset in (0xa0..0xd0).step_by(4) {
        let value = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, value);
    }
    for offset in [0xd0, 0xd4, 0xd8] {
        let value = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, value);
    }
    for offset in (0xe0..=0x12c).step_by(4) {
        let value = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, value);
    }
    this
}
