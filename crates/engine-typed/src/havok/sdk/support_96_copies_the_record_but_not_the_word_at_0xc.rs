use engine_core::prelude::*;

// Typed from 00d72030
pub fn copies_the_record_but_not_the_word_at_0xc(e: &mut Engine, this: Ptr, source: Ptr) {
    let to = this.addr();
    let from = source.addr();
    let byte = e.mem.u8(from);
    e.mem.set_u8(to, byte);
    let word = e.mem.u32(from.wrapping_add(4));
    e.mem.set_u32(to.wrapping_add(4), word);
    let float = x87_quiet_bits(e.mem.u32(from.wrapping_add(8)));
    e.mem.set_u32(to.wrapping_add(8), float);
    for offset in (0x10u32..0x80).step_by(0x10) {
        for lane in (0..16).step_by(4) {
            let word = e.mem.u32(from.wrapping_add(offset + lane));
            e.mem.set_u32(to.wrapping_add(offset + lane), word);
        }
    }
}
