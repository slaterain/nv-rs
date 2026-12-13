use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FIRST_MODIFIER_TYPE: u16 = 0x17;
// Typed from 00d277f0
pub fn last_modifier_is_the_one_before_the_end_atom(e: &mut Engine, instance: Ptr) -> u32 {
    let mut atom = e.mem.u32(instance.addr() + 0x10);
    if atom == 0 {
        return 0;
    }
    let mut next = e.mem.u32(atom + 0x14);
    while e.mem.u16(next) >= FIRST_MODIFIER_TYPE {
        atom = next;
        next = e.mem.u32(next + 0x14);
    }
    atom
}

// Typed from 00d27f50
pub fn insert_one_forwards_with_a_count_of_one(e: &mut Engine, this: Ptr, index: u32, source: Ptr) {
    typed_call!(FAMILY,0x00d2_7ec0, crate::havok::state_ops::support_92_inserts_in_the_middle_without_growing::inserts_in_the_middle_without_growing(e, this, index, source, 1u32));
}
