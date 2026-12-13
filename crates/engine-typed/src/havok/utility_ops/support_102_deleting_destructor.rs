use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00df71b0
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00df_71d0,
        crate::havok::utility_ops::support_102_deleting_destructor::deleting_destructor_ov2(
            e,
            Ptr::<()>::new(this.addr().wrapping_sub(0xc)),
            flags
        )
    )
    .cast::<()>()
}

// Typed from 00df71d0
pub fn deleting_destructor_ov2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(0xc), 0x010c_cfac);
    e.mem.set_u32(base.wrapping_add(0x8), 0x010c_cfa0);
    e.mem.set_u32(base.wrapping_add(0x4), 0x010c_cf8c);
    e.mem.set_u32(base, 0x010c_3bb8);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![base, 0x90u32]);
    }
    this
}
