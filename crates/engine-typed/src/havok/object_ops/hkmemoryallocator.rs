use engine_core::prelude::*;
const MEM_COPY: u32 = 0x00d2_caa0;
// Typed from 00cbf1b0
pub fn hk_memory_allocator_buf_alloc(e: &mut Engine, this: Ptr, size_cell: Ptr) -> u32 {
    let size = e.mem.u32(size_cell.addr());
    e.vcall(this.addr(), 4, &args![size]).u32()
}

// Typed from 00cbf1d0
pub fn hk_memory_allocator_buf_free(e: &mut Engine, this: Ptr, block: u32, bytes: u32) {
    e.vcall(this.addr(), 8, &args![block, bytes]);
}

// Typed from 00cbf1e0
pub fn hk_memory_allocator_block_alloc_batch(
    e: &mut Engine,
    this: Ptr,
    blocks: Ptr,
    count: i32,
    bytes: u32,
) {
    let mut index = 0i32;
    if count > 0 {
        loop {
            let block = e.vcall(this.addr(), 4, &args![bytes]).u32();
            e.mem.set_u32(
                blocks.addr().wrapping_add((index as u32).wrapping_mul(4)),
                block,
            );
            index += 1;
            if index >= count {
                break;
            }
        }
    }
}

// Typed from 00cbf220
pub fn hk_memory_allocator_block_free_batch(
    e: &mut Engine,
    this: Ptr,
    blocks: Ptr,
    count: i32,
    bytes: u32,
) {
    let mut index = 0i32;
    if count > 0 {
        loop {
            let block = e
                .mem
                .u32(blocks.addr().wrapping_add((index as u32).wrapping_mul(4)));
            if block != 0 {
                e.vcall(this.addr(), 8, &args![block, bytes]);
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
}

// Typed from 00cbf260
pub fn hk_memory_allocator_can_alloc_single_block(e: &mut Engine, this: Ptr, bytes: u32) -> u32 {
    e.vcall(this.addr(), 0x24, &args![bytes]).u32()
}

// Typed from 00cbf280
pub fn hk_memory_allocator_buf_realloc(
    e: &mut Engine,
    this: Ptr,
    block: Ptr,
    old_bytes: i32,
    size_cell: Ptr,
) -> u32 {
    let new_block = e.vcall(this.addr(), 0xc, &args![size_cell]).u32();
    let mut copied = e.mem.i32(size_cell.addr());
    if old_bytes < copied {
        copied = old_bytes;
    }
    e.call(MEM_COPY, &args![new_block, block, copied]);
    e.vcall(this.addr(), 0x10, &args![block, old_bytes]);
    new_block
}
