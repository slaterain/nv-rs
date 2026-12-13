use engine_core::prelude::*;

// Typed from 00cfa7d0
pub fn copies_the_listed_fields_and_nothing_else(e: &mut Engine, this: Ptr, source: Ptr) {
    let (to, from) = (this.addr(), source.addr());
    for offset in [0u32, 4, 8, 0xc, 0x10, 0x14] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    for offset in [0x20u32, 0x30, 0x40] {
        for lane in [0u32, 4, 8, 12] {
            let word = e.mem.u32(from + offset + lane);
            e.mem.set_u32(to + offset + lane, word);
        }
    }
    for offset in [0x50u32, 0x54, 0x58, 0x5c, 0x60, 0x68] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    for offset in [0x6cu32, 0x6d] {
        let byte = e.mem.u8(from + offset);
        e.mem.set_u8(to + offset, byte);
    }
    let word = e.mem.u32(from + 0x70);
    e.mem.set_u32(to + 0x70, word);
    let word = e.mem.u32(from + 4);
    e.mem.set_u32(to + 4, word);
}
