use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e60c30
pub fn stores_the_vtables_and_frees_with_the_size(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags)
}
pub(crate) fn destroy(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let object = this.addr();
    e.mem.set_u32(object.wrapping_add(0x14), 0x010c_6fb0);
    e.mem.set_u32(object, 0x0102_e388);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let size = u32::from(e.mem.u16(object.wrapping_add(4)));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        e.vcall(allocator, 8, &args![object, size]);
    }
    this
}
