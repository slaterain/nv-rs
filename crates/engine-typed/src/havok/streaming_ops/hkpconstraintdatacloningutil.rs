use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d85a20
pub fn hkp_limited_hinge_constraint_data_atoms_assign(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    typed_call!(FAMILY,0x00d8_5300, crate::havok::sdk::support_96_locators_follow_both_kinds_of_wrapper::record_copy_moves_the_word_and_eight_vectors(e, this, source.addr()));
    for offset in (0x90..=0xc8).step_by(4) {
        let word = e.mem.u32(source.addr() + offset);
        e.mem.set_u32(this.addr() + offset, word);
    }
    this
}

// Typed from 00d85af0
pub fn assign_constraint_atom_tail(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(FAMILY,0x00d8_5300, crate::havok::sdk::support_96_locators_follow_both_kinds_of_wrapper::record_copy_moves_the_word_and_eight_vectors(e, this, source.addr()));
    for offset in (0x90..=0xbc).step_by(4) {
        let word = e.mem.u32(source.addr() + offset);
        e.mem.set_u32(this.addr() + offset, word);
    }
    this
}
