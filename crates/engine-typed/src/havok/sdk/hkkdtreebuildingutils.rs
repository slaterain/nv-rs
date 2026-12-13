use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router.wrapping_add(0x10))
}
// Typed from 00d9d800
pub fn hk_kd_tree_building_utils_allocate_buffers(e: &mut Engine, buffers: Ptr, count: i32) {
    let bytes = (count as u32) << 4;
    let allocator = heap_allocator(e);
    let first = e.vcall(allocator, 4, &args![bytes]).u32();
    e.mem.set_u32(buffers.addr(), first);
    let allocator = heap_allocator(e);
    let second = e.vcall(allocator, 4, &args![bytes]).u32();
    e.mem.set_u32(buffers.addr() + 4, second);
}
