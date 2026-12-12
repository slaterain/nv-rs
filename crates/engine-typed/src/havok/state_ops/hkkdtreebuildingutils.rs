use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router.wrapping_add(0x10))
}
// Typed from 00d9d840
pub fn hk_kd_tree_building_utils_deallocate_buffers(e: &mut Engine, buffers: Ptr, count: i32) {
    if count > 0 {
        let second = e.mem.u32(buffers.addr() + 4);
        let bytes = (count as u32) << 4;
        let allocator = heap_allocator(e);
        e.vcall(allocator, 8, &args![second, bytes]);
        let first = e.mem.u32(buffers.addr());
        let allocator = heap_allocator(e);
        e.vcall(allocator, 8, &args![first, bytes]);
    }
}
