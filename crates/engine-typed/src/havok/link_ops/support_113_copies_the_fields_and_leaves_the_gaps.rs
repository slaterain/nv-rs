use engine_core::prelude::*;

// Typed from 00e39300
pub fn copies_the_fields_and_leaves_the_gaps(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let (to, from) = (this.addr(), source.addr());
    let copy_bits = |e: &mut Engine, offset: u32| {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    };
    let copy_float = |e: &mut Engine, offset: u32| {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, x87_quiet_bits(word));
    };
    for offset in [0x00, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c] {
        copy_bits(e, offset);
    }
    copy_float(e, 0x20);
    for offset in [0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x40, 0x44] {
        copy_bits(e, offset);
    }
    for offset in [0x50, 0x54, 0x58, 0x5c, 0x60, 0x64, 0x68, 0x6c] {
        copy_bits(e, offset);
    }
    copy_float(e, 0x70);
    for offset in (0x80..0xc0u32).step_by(4) {
        copy_bits(e, offset);
    }
    for offset in [0xc0, 0xc4, 0xc8, 0xcc, 0xd0, 0xd4] {
        copy_float(e, offset);
    }
    this
}
