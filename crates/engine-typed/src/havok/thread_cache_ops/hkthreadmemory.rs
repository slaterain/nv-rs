use crate::havok::FAMILY;
use engine_core::hkmem_check;
use engine_core::prelude::*;
use engine_core::typed_call;
const ALLOCATOR: u32 = 4;
const ROW_COUNT: u32 = 0x10;
const ROW_LIMIT: u32 = 8;
const SLOT_BLOCK_FREE: u32 = 8;
const SLOT_BLOCK_FREE_BATCH: u32 = 0x1c;
fn class_size_field(this: u32, class: i32) -> u32 {
    word_at(this.wrapping_add(CLASS_SIZE), class)
}
fn pop_block(e: &mut Engine, this: u32, class: i32) -> u32 {
    let head = e.mem.u32(row_field(this, class, ROW_HEAD));
    if head != 0 {
        let count = e.mem.i32(row_field(this, class, ROW_COUNT));
        e.mem
            .set_i32(row_field(this, class, ROW_COUNT), count.wrapping_sub(1));
        let next = e.mem.u32(head);
        e.mem.set_u32(row_field(this, class, ROW_HEAD), next);
    }
    head
}
fn push_block(e: &mut Engine, this: u32, class: i32, block: u32) {
    let head = e.mem.u32(row_field(this, class, ROW_HEAD));
    let count = e.mem.i32(row_field(this, class, ROW_COUNT));
    e.mem
        .set_i32(row_field(this, class, ROW_COUNT), count.wrapping_add(1));
    e.mem.set_u32(block, head);
    e.mem.set_u32(row_field(this, class, ROW_HEAD), block);
    hkmem_check::note_freed(e, block);
}
fn row_field(this: u32, class: i32, field: u32) -> u32 {
    this.wrapping_add((class as u32).wrapping_mul(8))
        .wrapping_add(field)
}
fn word_at(base: u32, index: i32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(4))
}
const CLASS_SIZE: u32 = 0x94;
const ROW_HEAD: u32 = 0xc;
fn block_alloc(e: &mut Engine, this: Ptr, size: i32) -> u32 {
    let base = this.addr();
    if size > LARGEST_ROW_SIZE {
        let allocator = e.mem.u32(base + ALLOCATOR);
        return e.vcall(allocator, SLOT_BLOCK_ALLOC, &args![size]).u32();
    }
    let class = class_of(e, base, size);
    if e.mem.u32(row_field(base, class, ROW_HEAD)) == 0 {
        return block_alloc_refill(e, base, class);
    }
    pop_block(e, base, class)
}
const LARGEST_ROW_SIZE: i32 = 0x2000;
const SLOT_BLOCK_ALLOC: u32 = 4;
fn block_alloc_refill(e: &mut Engine, this: u32, class: i32) -> u32 {
    let limit = e.mem.i32(this + ROW_LIMIT);
    let allocator = e.mem.u32(this + ALLOCATOR);
    let block_size = e.mem.u32(class_size_field(this, class));
    if limit == 0 {
        return e
            .vcall(allocator, SLOT_BLOCK_ALLOC, &args![block_size])
            .u32();
    }
    let batch = limit.min(4);
    e.with_stack(0x10, |e, blocks| {
        e.vcall(
            allocator,
            SLOT_BLOCK_ALLOC_BATCH,
            &args![blocks, batch, block_size],
        );
        let mut index = 1i32;
        while index < batch {
            let block = e.mem.u32(word_at(blocks.addr(), index));
            push_block(e, this, class, block);
            index += 1;
        }
        e.mem.u32(blocks.addr())
    })
}
fn class_of(e: &Engine, this: u32, size: i32) -> i32 {
    if size <= 0x280 {
        let index = size.wrapping_add(0xf) >> 4;
        let table = this.wrapping_add(SMALL_CLASS_TABLE);
        i32::from(e.mem.i8(table.wrapping_add(index as u32)))
    } else {
        let index = size.wrapping_sub(1) >> 10;
        e.mem
            .i32(word_at(this.wrapping_add(LARGE_CLASS_TABLE), index))
    }
}
const LARGE_CLASS_TABLE: u32 = 0x104;
const SLOT_BLOCK_ALLOC_BATCH: u32 = 0x18;
const SMALL_CLASS_TABLE: u32 = 0xd8;
fn block_free(e: &mut Engine, this: Ptr, block: u32, size: i32) {
    if block == 0 {
        return;
    }
    let base = this.addr();
    if size > LARGEST_ROW_SIZE {
        let allocator = e.mem.u32(base + ALLOCATOR);
        e.vcall(allocator, SLOT_BLOCK_FREE, &args![block, size]);
        return;
    }
    let class = class_of(e, base, size);
    let count = e.mem.i32(row_field(base, class, ROW_COUNT));
    if count >= e.mem.i32(base + ROW_LIMIT) {
        typed_call!(
            FAMILY,
            0x00d2_c450,
            crate::havok::thread_cache_ops::hkthreadmemory::hk_thread_memory_on_row_full(
                e, this, class, block
            )
        );
        return;
    }
    push_block(e, base, class, block);
}
fn release_cached_memory(e: &mut Engine, this: Ptr) {
    let mut class = 0x10i32;
    while class >= 0 {
        if e.mem.u32(row_field(this.addr(), class, ROW_COUNT)) != 0 {
            typed_call!(FAMILY,0x00d2_c520, crate::havok::spatial_ops::hkthreadmemory::the_row_emptier_pops_blocks_and_stores_a_null_for_a_null_head(e, this, class));
        }
        class -= 1;
    }
}
// Typed from 00d2c450
pub fn hk_thread_memory_on_row_full(e: &mut Engine, this: Ptr, class: i32, block: u32) {
    let base = this.addr();
    let block_size = e.mem.u32(class_size_field(base, class));
    let limit = e.mem.i32(base + ROW_LIMIT);
    let allocator = e.mem.u32(base + ALLOCATOR);
    if limit == 0 {
        e.vcall(allocator, SLOT_BLOCK_FREE, &args![block, block_size]);
        return;
    }
    let half = limit.wrapping_sub(limit >> 31) >> 1;
    let mut count = e.mem.i32(row_field(base, class, ROW_COUNT));
    while count > half {
        let surplus = count.wrapping_sub(half);
        let batch = surplus.min(4);
        e.with_stack(0x10, |e, blocks| {
            let mut index = 0i32;
            while index < batch {
                let popped = pop_block(e, base, class);
                e.mem.set_u32(word_at(blocks.addr(), index), popped);
                index += 1;
            }
            count = count.wrapping_sub(batch);
            e.vcall(
                allocator,
                SLOT_BLOCK_FREE_BATCH,
                &args![blocks, batch, block_size],
            );
        });
    }
    push_block(e, base, class, block);
}

// Typed from 00d2c5a0
pub fn hk_thread_memory_block_alloc(e: &mut Engine, this: Ptr, size: i32) -> u32 {
    // `NV_HKMEM_CHECK` (diagnostic only, reads memory): the lists before and after.
    hkmem_check::at_op(e, "blockAlloc", false, this.addr(), size as u32, 0);
    let block = block_alloc(e, this, size);
    hkmem_check::at_op(e, "blockAlloc", true, this.addr(), size as u32, block);
    block
}

// Typed from 00d2c600
pub fn hk_thread_memory_block_free(e: &mut Engine, this: Ptr, block: u32, size: i32) {
    // `NV_HKMEM_CHECK` (diagnostic only, reads memory): the lists before and after.
    hkmem_check::at_op(e, "blockFree", false, this.addr(), block, size as u32);
    block_free(e, this, block, size);
    hkmem_check::at_op(e, "blockFree", true, this.addr(), block, size as u32);
}

// Typed from 00d2c7a0
pub fn hk_thread_memory_release_cached_memory(e: &mut Engine, this: Ptr) {
    // `NV_HKMEM_CHECK` (diagnostic only, reads memory): the lists before and after.
    hkmem_check::at_op(e, "releaseCachedMemory", false, this.addr(), 0, 0);
    release_cached_memory(e, this);
    hkmem_check::at_op(e, "releaseCachedMemory", true, this.addr(), 0, 0);
}
