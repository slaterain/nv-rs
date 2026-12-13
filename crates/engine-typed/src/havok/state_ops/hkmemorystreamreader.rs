use engine_core::prelude::*;
const MARK: u32 = 0x14;
const POSITION: u32 = 0x0c;
// Typed from 00e059d0
pub fn hk_memory_stream_reader_set_mark(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    let position = e.mem.u32(this.addr() + POSITION);
    e.mem.set_u32(this.addr() + MARK, position);
    0
}

// Typed from 00e05a70
pub fn hk_memory_stream_reader_tell(e: &mut Engine, this: Ptr) -> i32 {
    e.mem.i32(this.addr() + POSITION)
}
