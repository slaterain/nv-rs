use engine_core::prelude::*;
const FREE: u32 = 0x0040_1030;
const PURE_VIRTUAL_VTABLE: u32 = 0x0101_e594;
// Typed from 00d26210
pub fn nearest_hit_collector_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), PURE_VIRTUAL_VTABLE);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}
