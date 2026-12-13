use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn free_if_owned(e: &mut Engine, allocator: u32, array: u32, flags: u32, bytes: u32) {
    if flags & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00ddc870
pub fn hk_monitor_stream_string_map_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let allocator = router_allocator(e);
    let size = e.mem.i32(base + 4);
    let data = e.mem.u32(base);
    if size > 0 {
        let mut at = data.wrapping_add(8);
        for _ in 0..size {
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(at))
            );
            at = at.wrapping_add(0x10);
        }
    }
    let flags = e.mem.u32(base + 8);
    e.mem.set_u32(base + 4, 0);
    free_if_owned(
        e,
        allocator,
        base,
        flags,
        (flags & 0x3fff_ffff).wrapping_shl(4),
    );
    e.mem.set_u32(base + 8, 0x8000_0000);
    e.mem.set_u32(base, 0);
}
