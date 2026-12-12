use engine_core::prelude::*;
const FILL_TABLE: u32 = 0x00d5_1760;
// Typed from 00dd0420
pub fn a_zero_flag_changes_nothing(e: &mut Engine, this: u32, flag: u32) -> u32 {
    if flag != 0 {
        e.mem.set_u32(this, 0);
        e.mem.set_u32(this + 8, 0);
        e.mem.set_u32(this + 0xc, 0);
        e.mem.set_u32(this + 4, 0x10);
        e.call(FILL_TABLE, &args![this + 0x1c, this]);
        let word = e.mem.u32(this + 4);
        e.mem.set_u32(this, word);
    }
    this
}
