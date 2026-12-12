use engine_core::prelude::*;

// Typed from 00d84bd0
pub fn the_constructor_sets_the_identity_blocks(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    e.mem.set_u32(at, 0x010d_37e4);
    e.mem.set_u16(at + 6, 1);
    e.mem.set_u32(at + 8, 0);
    e.mem.set_u16(at + 0x10, 2);
    e.mem.set_u16(at + 0xa0, 7);
    for offset in (0x20..0xa0).step_by(4) {
        e.mem.set_u32(at + offset, 0);
    }
    for offset in [0x20, 0x34, 0x48, 0x60, 0x74, 0x88] {
        e.mem.set_f32(at + offset, 1.0);
    }
    e.mem.set_u8(at + 0xa2, 0);
    this
}
