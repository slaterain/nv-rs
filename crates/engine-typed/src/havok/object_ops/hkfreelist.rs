use engine_core::prelude::*;

// Typed from 00dd7380
pub fn the_small_block_release_frees_spare_blocks_up_to_the_limit(
    e: &mut Engine,
    this: Ptr,
    limit: u32,
) {
    let base = this.addr();
    let mut link = base + 0x10;
    let mut block = e.mem.u32(link);
    while block != 0 {
        if e.mem.u32(block + 4) > limit {
            link = block;
            block = e.mem.u32(block);
        } else {
            let next = e.mem.u32(block);
            e.mem.set_u32(link, next);
            let size = e.mem.u32(block + 0xc);
            let total = e.mem.u32(base + 0x2c).wrapping_sub(size);
            e.mem.set_u32(base + 0x2c, total);
            let size = e.mem.u32(block + 0xc);
            let used = e.mem.u32(base + 0x28).wrapping_sub(size);
            e.mem.set_u32(base + 0x28, used);
            let allocator = e.mem.u32(base + 0x30);
            e.vcall(allocator, 8, &args![block]);
            block = next;
        }
    }
}
