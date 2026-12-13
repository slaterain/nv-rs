use engine_core::prelude::*;
const FREE: u32 = 0x0040_1030;
const FUNCTION_VTABLE: u32 = 0x010d_9fc4;
// Typed from 00dee620
pub fn hk_geometry_processing_i_function_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), FUNCTION_VTABLE);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}
