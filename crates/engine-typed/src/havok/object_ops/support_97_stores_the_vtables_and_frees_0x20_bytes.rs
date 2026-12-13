use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DESTROYED_VTABLE: u32 = 0x010c_cfa0;
const VTABLE_FIRST_BASE: u32 = 0x010c_cfac;
// Typed from 00d9a270
pub fn stores_the_vtables_and_frees_0x20_bytes(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = this.addr();
    e.mem.set_u32(base + 4, VTABLE_FIRST_BASE);
    e.mem.set_u32(base, DESTROYED_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![base, 0x20u32]);
    }
    base
}
