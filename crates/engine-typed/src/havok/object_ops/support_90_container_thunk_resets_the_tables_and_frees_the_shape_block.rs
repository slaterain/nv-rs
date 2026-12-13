use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00cf57d0
pub fn container_thunk_resets_the_tables_and_frees_the_shape_block(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let shape = Ptr::new(this.addr().wrapping_sub(0x10));
    e.mem.set_u32(shape.addr() + 0x10, 0x010c_6fb0);
    e.mem.set_u32(shape.addr(), 0x0102_e388);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let size = u32::from(e.mem.u16(shape.addr() + 4));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![shape, size]);
    }
    shape
}

// Typed from 00cf57e0
pub fn stores_the_vtables_and_frees_with_the_size(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr() + 0x10, 0x010c_6fb0);
    e.mem.set_u32(this.addr(), 0x0102_e388);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let size = u32::from(e.mem.u16(this.addr() + 4));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
