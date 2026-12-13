use engine_core::prelude::*;
const DEFAULT_VALUE: u32 = 0x0101_e2bc;
const MODE_0_VALUE: u32 = 0x0101_df44;
const MODE_1_VALUE: u32 = 0x0101_81bc;
// Typed from 00dd50f0
pub fn the_mode_picks_the_first_float_and_mode_one_the_third_word(
    e: &mut Engine,
    this: u32,
    mode: u32,
) {
    let default = x87_quiet_bits(e.mem.u32(DEFAULT_VALUE));
    e.mem.set_u32(this, default);
    e.mem.set_u32(this + 0x10, 5);
    e.mem.set_u32(this + 0xc, 5);
    e.mem.set_u32(this + 4, 0x3e8);
    e.mem.set_u32(this + 8, 0xa);
    e.mem.set_u8(this + 0x14, 1);
    if mode == 0 {
        let value = x87_quiet_bits(e.mem.u32(MODE_0_VALUE));
        e.mem.set_u32(this, value);
    } else if mode == 1 {
        let value = x87_quiet_bits(e.mem.u32(MODE_1_VALUE));
        e.mem.set_u32(this + 8, 0x1e);
        e.mem.set_u32(this, value);
    }
}
