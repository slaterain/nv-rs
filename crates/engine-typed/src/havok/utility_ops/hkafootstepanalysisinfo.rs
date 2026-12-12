use engine_core::prelude::*;
const INFO_VTABLE: u32 = 0x010e_bd64;
// Typed from 00e40ca0
pub fn constructor(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    e.mem.set_u32(this.addr(), INFO_VTABLE);
    this
}
