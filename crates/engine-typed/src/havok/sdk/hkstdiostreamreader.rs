use engine_core::prelude::*;

// Typed from 00d2bdd0
pub fn hk_seekable_stream_reader_set_mark(e: &mut Engine, this: Ptr, _unused_1: u32) -> bool {
    let position = e.vcall(this.addr(), 0x2c, &args![]).u32();
    e.mem.set_u32(this.addr() + 8, position);
    position == 0xffff_ffff
}

// Typed from 00d2bdf0
pub fn hk_seekable_stream_reader_rewind_to_mark(e: &mut Engine, this: Ptr) -> u32 {
    let mark = e.mem.u32(this.addr() + 8);
    e.vcall(this.addr(), 0x28, &args![mark, 0u32]).u32()
}
