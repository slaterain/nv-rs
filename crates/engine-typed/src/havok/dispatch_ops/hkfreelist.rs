use engine_core::prelude::*;

// Typed from 00dd71c0
pub fn hk_free_list_free_blocks(e: &mut Engine, this: Ptr, first: u32) -> u32 {
    let base = this.addr();
    let mut count = 0u32;
    let mut block = first;
    while block != 0 {
        let size = e.mem.u32(block + 0xc);
        let total = e.mem.u32(base + 0x2c).wrapping_sub(size);
        e.mem.set_u32(base + 0x2c, total);
        let size = e.mem.u32(block + 0xc);
        let used = e.mem.u32(base + 0x28).wrapping_sub(size);
        e.mem.set_u32(base + 0x28, used);
        let allocator = e.mem.u32(base + 0x30);
        let next = e.mem.u32(block);
        count = count.wrapping_add(1);
        e.vcall(allocator, 8, &args![block]);
        block = next;
    }
    count
}

// Typed from 00dd72a0
pub fn the_block_size_sum_adds_what_the_allocator_reports(
    e: &mut Engine,
    this: Ptr,
    first: u32,
) -> u32 {
    let allocator = e.mem.u32(this.addr() + 0x30);
    let mut sum = 0u32;
    let mut block = first;
    while block != 0 {
        let size = e.mem.u32(block + 4);
        let answer = e.vcall(allocator, 0x10, &args![block, size]).u32();
        block = e.mem.u32(block);
        sum = sum.wrapping_add(answer);
    }
    sum
}

// Typed from 00dd72f0
pub fn hk_free_list_walk_memory_block_list(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    callback: u32,
    context_a: u32,
    context_b: u32,
) {
    let base = this.addr();
    let mut block = first;
    if block == 0 {
        return;
    }
    let mut size = e.mem.u32(base + 4);
    loop {
        let count = e.mem.u32(block + 0xc);
        let mut element = e.mem.u32(block + 8);
        let end = size.wrapping_mul(count).wrapping_add(element);
        if element < end {
            loop {
                let element_size = e.mem.u32(base + 4);
                e.call(
                    callback,
                    &args![
                        element,
                        element_size,
                        block & 0xffff_ff00,
                        context_a,
                        context_b
                    ],
                );
                size = e.mem.u32(base + 4);
                element = element.wrapping_add(size);
                if element >= end {
                    break;
                }
            }
        }
        block = e.mem.u32(block);
        if block == 0 {
            break;
        }
    }
}

// Typed from 00dd73d0
pub fn the_offset_helper_adds_the_larger_of_0x10_and_the_second_word(
    _e: &mut Engine,
    base: u32,
    extra: u32,
) -> u32 {
    if extra > 0x10 {
        base.wrapping_add(extra)
    } else {
        base.wrapping_add(0x10)
    }
}
