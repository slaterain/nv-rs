use engine_core::prelude::*;
const FREE_BLOCK: u32 = 0x0040_1030;
const HANDLER_VTABLE: u32 = 0x010d_7cfc;
// Typed from 00dd97c0
pub fn hk_debug_display_handler_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), HANDLER_VTABLE);
    if flags & 1 != 0 {
        e.call(FREE_BLOCK, &args![this]);
    }
    this
}
