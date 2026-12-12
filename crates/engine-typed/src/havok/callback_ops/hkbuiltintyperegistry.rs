use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d47b30
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let t = this.addr();
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(t + 0xc))
    );
    e.mem.set_u32(t, BASE_VTABLE);
    if flags & 1 != 0 {
        let allocator = router_allocator(e);
        let size = u32::from(e.mem.u16(t + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00d47b70
pub fn deleting_destructor_ov2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let t = this.addr();
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(t + 8))
    );
    e.mem.set_u32(t, BASE_VTABLE);
    if flags & 1 != 0 {
        let allocator = router_allocator(e);
        let size = u32::from(e.mem.u16(t + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
