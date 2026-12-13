use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE_COLLECTOR: u32 = 0x0104_e328;
// Typed from 00d2dc40
pub fn hkp_symmetric_agent_flip_body_collector_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_COLLECTOR);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![this, 0xcu32]);
    }
    this
}
