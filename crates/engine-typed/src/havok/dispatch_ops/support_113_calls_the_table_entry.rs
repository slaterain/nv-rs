use engine_core::prelude::*;
const WALK_TABLE: u32 = 0x011b_e4a0;
// Typed from 00e30ff0
pub fn calls_the_table_entry(e: &mut Engine, kind: u32, value: u32) -> u32 {
    let function = e.mem.u32(WALK_TABLE.wrapping_add(kind.wrapping_mul(4)));
    e.call(function, &args![value]).u32()
}
