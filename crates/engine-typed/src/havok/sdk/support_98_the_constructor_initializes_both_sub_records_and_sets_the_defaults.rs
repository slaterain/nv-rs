use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HALF: u32 = 0x0101_6248;
const INIT_FIRST: u32 = 0x00dd_50f0;
const SETTING_A: u32 = 0x0101_df44;
const SETTING_B: u32 = 0x0101_81bc;
const ZERO: u32 = 0x0101_1d78;
// Typed from 00dd4bf0
pub fn the_constructor_initializes_both_sub_records_and_sets_the_defaults(
    e: &mut Engine,
    this: u32,
    mode: u32,
) -> u32 {
    e.call(INIT_FIRST, &args![this + 8, mode]);
    typed_call!(FAMILY,0x00dd_5150, crate::havok::sdk::support_98_the_unit_defaults_and_the_word_copy::the_unit_defaults_and_the_word_copy(e, this + 0x20, mode));
    let half = x87_quiet_bits(e.mem.u32(HALF));
    e.mem.set_u32(this + 0x40, half);
    let setting_a = e.mem.u32(SETTING_A);
    let setting_b = e.mem.u32(SETTING_B);
    let zero = e.mem.u32(ZERO);
    e.mem.set_u32(this + 0x44, x87_quiet_bits(setting_a));
    e.mem.set_u32(this + 0x48, 1.0f32.to_bits());
    e.mem.set_u32(this + 0x60, 5);
    for (i, bits) in [setting_a, setting_a, setting_b, zero]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(
            this + 0x50 + 4 * u32::try_from(i).expect("index fits in a game word"),
            bits,
        );
    }
    e.mem.set_u8(this + 0x64, 1);
    e.mem.set_u32(this + 4, 0);
    this
}

// Typed from 00dd4c70
pub fn the_settings_block_is_copied_with_the_floats_quieted(
    e: &mut Engine,
    this: u32,
    source: u32,
) {
    for i in 0..3 {
        let bits = e.mem.u32(source + 4 * i);
        e.mem.set_u32(this + 0x40 + 4 * i, x87_quiet_bits(bits));
    }
    for i in 0..4 {
        let bits = e.mem.u32(source + 0x10 + 4 * i);
        e.mem.set_u32(this + 0x50 + 4 * i, bits);
    }
    let word = e.mem.u32(source + 0x20);
    e.mem.set_u32(this + 0x60, word);
    let byte = e.mem.u8(source + 0x24);
    e.mem.set_u8(this + 0x64, byte);
}
