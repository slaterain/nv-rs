use engine_core::prelude::*;
const TEXT: u32 = 0x011b_845c;
// Typed from 00ddb2f0
pub fn the_text_address_and_length_are_stored(
    e: &mut Engine,
    _this: u32,
    out_text: u32,
    out_length: u32,
) {
    e.mem.set_u32(out_text, TEXT);
    e.mem.set_u32(out_length, 5);
}
