use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HOLDER_DESTRUCT: u32 = 0x00e3_eaa0;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e01ef0
pub fn hkx_mesh_user_channel_info_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let base = this.addr();
    e.call(STRING_PTR_DESTRUCT, &args![base + 0x18]);
    e.call(STRING_PTR_DESTRUCT, &args![base + 0x14]);
    e.call(HOLDER_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        let allocator = router_allocator(e);
        let size = u32::from(e.mem.u16(base + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
