use engine_core::prelude::*;
const TAGFILE_READER_VTABLE: u32 = 0x010d_6ce8;
// Typed from 00dc5d30
pub fn tagfile_reader_construct(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this, TAGFILE_READER_VTABLE);
    this
}
