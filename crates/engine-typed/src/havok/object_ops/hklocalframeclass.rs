use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LOCAL_FRAME_GROUP_VTABLE: u32 = 0x0102_e388;
const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;
// Typed from 00da0800
pub fn hk_localframe_group_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(STRING_PTR_DESTRUCTOR, &args![this.addr() + 8]);
    e.mem.set_u32(this.addr(), LOCAL_FRAME_GROUP_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let size = u32::from(e.mem.u16(this.addr() + 4));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
