use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_column(e: &mut Engine, to: u32, from: u32) {
    for offset in (0..0x10).step_by(4) {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
}
// Typed from 00dfaf80
pub fn fill_copies_the_columns_to_their_slots(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr, c: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base + 8, 4);
    for column in 0..4u32 {
        let slot = base + 0x40 * column;
        copy_column(e, slot + 0x30, a.addr() + 0x10 * column);
        copy_column(e, slot + 0x40, b.addr() + 0x10 * column);
        copy_column(e, slot + 0x20, c.addr() + 0x10 * column);
        e.mem.set_u32(slot + 0x50, 0);
    }
    typed_call!(FAMILY,0x00e2_d440, crate::havok::vector_ops::support_113_first_faces_are_built_from_the_table::first_faces_are_built_from_the_table(e, this));
    e.mem.set_u32(base + 0xc, 0);
}
