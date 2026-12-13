use engine_core::prelude::*;
const WRITER_VTABLE: u32 = 0x010c_f734;
// Typed from 00d466e0
pub fn constructor(e: &mut Engine, this: Ptr, track: u32, owns: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u32(t, WRITER_VTABLE);
    e.mem.set_u32(t + 0x10, owns);
    e.mem.set_u32(t + 8, track);
    e.mem.set_u32(t + 0xc, 0);
    this
}
