use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
// Typed from 00de10b0
pub fn the_scalar_deleting_destructor_frees_only_with_bit_zero(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    e.mem.set_u32(this, BASE_OBJECT_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
