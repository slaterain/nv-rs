use engine_core::prelude::*;
fn write_command_word(e: &mut Engine, at: u32, value: u32) {
    e.mem.set_u8(at + 1, (value >> 24) as u8);
    e.mem.set_u8(at + 2, (value >> 16).to_le_bytes()[0]);
    e.mem.set_u8(at + 3, (value >> 8).to_le_bytes()[0]);
    e.mem.set_u8(at + 4, value.to_le_bytes()[0]);
}
// Typed from 00dd4bd0
pub fn the_command_word_reads_and_writes_big_endian_at_one_to_four(
    e: &mut Engine,
    this: Ptr,
    value: u32,
) {
    write_command_word(e, this.addr(), value);
}
