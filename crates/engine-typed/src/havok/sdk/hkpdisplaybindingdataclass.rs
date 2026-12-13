use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
fn allocator_of_router(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn release_slot(e: &mut Engine, address: u32) {
    let object = e.mem.u32(address);
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(address, 0);
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00dff640
pub fn hkp_display_binding_data_rigid_body_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let me = this.addr();
    release_slot(e, me + 0xc);
    release_slot(e, me + 8);
    e.mem.set_u32(me, BASE_VTABLE);
    if flags & 1 != 0 {
        let allocator = allocator_of_router(e);
        let size = u32::from(e.mem.u16(me + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
