use engine_core::prelude::*;

// Typed from 00dd1f00
pub fn record_copy_moves_all_32_bytes(e: &mut Engine, this: Ptr, source: Ptr) {
    for offset in (0..0x10).step_by(4) {
        let word = e.mem.u32(source.addr() + offset);
        e.mem.set_u32(this.addr() + offset, word);
    }
    let word = e.mem.u32(source.addr() + 0x10);
    e.mem.set_u32(this.addr() + 0x10, word);
    let float = x87_quiet_bits(e.mem.u32(source.addr() + 0x14));
    e.mem.set_u32(this.addr() + 0x14, float);
    for offset in [0x18, 0x1c] {
        let word = e.mem.u32(source.addr() + offset);
        e.mem.set_u32(this.addr() + offset, word);
    }
}
