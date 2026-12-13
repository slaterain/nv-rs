use engine_core::prelude::*;
fn replace_entry(e: &mut Engine, slot: u32, object: u32) {
    e.call(ADD_REFERENCE, &args![object]);
    let old = e.mem.u32(slot);
    e.call(REMOVE_REFERENCE, &args![old]);
    e.mem.set_u32(slot, object);
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00cfb240
pub fn a_row_and_a_column_are_replaced(e: &mut Engine, this: Ptr, object: u32, index: u32) {
    let table = this.addr() + 0xc;
    let mut column = table.wrapping_add(index.wrapping_mul(4));
    let mut row = table.wrapping_add(index.wrapping_mul(0x20));
    for _ in 0..8 {
        replace_entry(e, column, object);
        replace_entry(e, row, object);
        row = row.wrapping_add(4);
        column = column.wrapping_add(0x20);
    }
}
