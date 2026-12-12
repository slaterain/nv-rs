use engine_core::prelude::*;

// Typed from 00cf6d20
pub fn checks_are_toggled_by_bit_fifteen(e: &mut Engine, this: Ptr) {
    let count = e.mem.u16(this.addr() + 4);
    e.mem.set_u16(this.addr() + 4, count | 0x8000);
}
