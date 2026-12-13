use engine_core::prelude::*;
const FILL_BASE: u32 = 0x00c8_79e0;
// Typed from 00c8a800
pub fn copies_the_two_words_of_the_inner_object(e: &mut Engine, this: u32, out: u32) {
    e.call(FILL_BASE, &args![this, out]);
    let object = if this == 0 { 0 } else { e.mem.u32(this + 8) };
    let (first, second) = if object == 0 {
        (0, 0)
    } else {
        (e.mem.u32(object + 0x18), e.mem.u32(object + 0x1c))
    };
    e.mem.set_u32(out + 4, first);
    e.mem.set_u32(out + 8, second);
}
