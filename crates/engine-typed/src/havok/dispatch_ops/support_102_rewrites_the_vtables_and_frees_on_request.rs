use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00df9470
pub fn rewrites_the_vtables_and_frees_on_request(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 0xc, 0x010c_cfac);
    e.mem.set_u32(me + 8, 0x010c_cfa0);
    e.mem.set_u32(me + 4, 0x010c_cf8c);
    e.mem.set_u32(me, 0x010c_3bb8);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![me, 0x80u32]);
    }
    this
}
