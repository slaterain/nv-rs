use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocate_agent_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block.wrapping_add(4),
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
// Typed from 00d62f20
pub fn makes_a_viewer_with_the_flag_cleared(e: &mut Engine, contexts: Ptr) -> u32 {
    let block = allocate_agent_block(e, 0x2c);
    let viewer = typed_call!(FAMILY,0x00d6_2ef0, crate::havok::dispatch_ops::support_94_stores_the_vtables_and_the_flag_byte::stores_the_vtables_and_the_flag_byte(e, Ptr::new(block), contexts, 0)).cast::<()>();
    if viewer.is_null() {
        return 0;
    }
    viewer.addr().wrapping_add(8)
}

// Typed from 00d62f60
pub fn makes_a_viewer_with_the_flag_set(e: &mut Engine, contexts: Ptr) -> u32 {
    let block = allocate_agent_block(e, 0x2c);
    let viewer = typed_call!(FAMILY,0x00d6_2ef0, crate::havok::dispatch_ops::support_94_stores_the_vtables_and_the_flag_byte::stores_the_vtables_and_the_flag_byte(e, Ptr::new(block), contexts, 1)).cast::<()>();
    if viewer.is_null() {
        return 0;
    }
    viewer.addr().wrapping_add(8)
}
