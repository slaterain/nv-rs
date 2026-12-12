use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NEAREST_FEATURE_POLICY_VTABLE: u32 = 0x010c_d664;
// Typed from 00dee6c0
pub fn hk_geometry_processing_internals_nearest_feature_policy_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), NEAREST_FEATURE_POLICY_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![this, 0x40u32]);
    }
    this
}
