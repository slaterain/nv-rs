use engine_core::prelude::*;
const POLYNOMIAL: u32 = 0xedb8_8320;
// Typed from 00db7790
pub fn table_step_matches_the_crc_table(_e: &mut Engine, value: u32) -> u32 {
    let mut crc = value;
    for _ in 0..8 {
        crc = if crc & 1 != 0 {
            (crc >> 1) ^ POLYNOMIAL
        } else {
            crc >> 1
        };
    }
    crc
}

// Typed from 00db7860
pub fn writer_computes_the_standard_crc(e: &mut Engine, this: Ptr) -> u32 {
    !e.mem.u32(this.addr() + 8)
}

// Typed from 00db7870
pub fn writer_computes_the_standard_crc_ov2(e: &mut Engine, this: Ptr, initial: u32) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), 0x010d_538c);
    e.mem.set_u32(this.addr() + 8, !initial);
    this
}
