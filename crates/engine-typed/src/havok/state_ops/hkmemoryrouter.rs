use engine_core::prelude::*;

// Typed from 00c85660
pub fn hk_memory_router_aligned_free(e: &mut Engine, router: u32, block: u32) {
    if block == 0 {
        return;
    }
    let size = e.mem.u32(block.wrapping_sub(0xc)).wrapping_add(0x10);
    let start = block.wrapping_sub(e.mem.u32(block.wrapping_sub(8)));
    e.mem.set_u32(block.wrapping_sub(0x10), 0);
    e.vcall(router, 8, &args![start, size]);
}
