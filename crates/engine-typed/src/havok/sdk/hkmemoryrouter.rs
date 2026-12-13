use engine_core::prelude::*;

// Typed from 00c85620
pub fn hk_memory_router_aligned_alloc(
    e: &mut Engine,
    router: u32,
    size: u32,
    alignment: u32,
) -> u32 {
    let total = size.wrapping_add(alignment);
    let block = e.vcall(router, 4, &args![total.wrapping_add(0x10)]).u32();
    let aligned = block.wrapping_add(alignment).wrapping_add(0xf) & !alignment.wrapping_sub(1);
    e.mem.set_u32(aligned.wrapping_sub(0xc), total);
    e.mem.set_u32(aligned.wrapping_sub(0x10), router);
    e.mem
        .set_u32(aligned.wrapping_sub(8), aligned.wrapping_sub(block));
    aligned
}

// Typed from 00c85770
pub fn hk_memory_router_hk_memory_router(e: &mut Engine, this: Ptr) -> Ptr {
    for word in 0..8 {
        e.mem.set_u32(this.addr() + word * 4, 0);
    }
    this
}
