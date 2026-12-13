use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn release_field(e: &mut Engine, field: u32) {
    let object = e.mem.u32(field);
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(field, 0);
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00dfdcb0
pub fn hkx_sparsely_animated_enum_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let base = this.addr();
    release_field(e, base + 0x20);
    typed_call!(FAMILY,0x00df_db90, crate::havok::dispatch_ops::hkxsparselyanimatedenumclass::hkx_sparsely_animated_int_destructor(e, this));
    if flags & 1 != 0 {
        let allocator = router_allocator(e);
        let size = u32::from(e.mem.u16(base + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
