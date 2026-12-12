use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00dfc2c0
pub fn hkp_tyremarks_wheel_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let object = this.addr();
    e.mem.set_u32(object, 0x010e_00cc);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.mem.set_u32(object + 0x14, 0);
    let capacity = e.mem.u32(object + 0x18);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(object + 0x10);
        let bytes = (capacity & 0x3fff_ffff) << 5;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(object + 0x10, 0);
    e.mem.set_u32(object + 0x18, 0x8000_0000);
    e.mem.set_u32(object, 0x0102_e388);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(object + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
