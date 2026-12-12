use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dd7200
pub fn clearing_frees_both_chains_and_zeroes_the_fields(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let blocks = e.mem.u32(base + 0xc);
    typed_call!(
        FAMILY,
        0x00dd_71c0,
        crate::havok::dispatch_ops::hkfreelist::hk_free_list_free_blocks(e, this, blocks)
    );
    let blocks = e.mem.u32(base + 0x10);
    e.mem.set_u32(base + 0xc, 0);
    typed_call!(
        FAMILY,
        0x00dd_71c0,
        crate::havok::dispatch_ops::hkfreelist::hk_free_list_free_blocks(e, this, blocks)
    );
    for offset in [0x10, 0x00, 0x14, 0x28, 0x2c, 0x20, 0x24, 0x08] {
        e.mem.set_u32(base + offset, 0);
    }
}

// Typed from 00dd7360
pub fn hk_free_list_free_all_free_blocks(e: &mut Engine, this: Ptr) {
    let blocks = e.mem.u32(this.addr() + 0x10);
    typed_call!(
        FAMILY,
        0x00dd_71c0,
        crate::havok::dispatch_ops::hkfreelist::hk_free_list_free_blocks(e, this, blocks)
    );
    e.mem.set_u32(this.addr() + 0x10, 0);
}

// Typed from 00dd7430
pub fn the_statistics_record_adds_the_block_sizes_and_counts_the_elements(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    let base = this.addr();
    let spare = e.mem.u32(base + 0x10);
    let first = typed_call!(
        FAMILY,
        0x00dd_72a0,
        crate::havok::dispatch_ops::hkfreelist::the_block_size_sum_adds_what_the_allocator_reports(
            e, this, spare
        )
    );
    let blocks = e.mem.u32(base + 0xc);
    let second = typed_call!(
        FAMILY,
        0x00dd_72a0,
        crate::havok::dispatch_ops::hkfreelist::the_block_size_sum_adds_what_the_allocator_reports(
            e, this, blocks
        )
    );
    let target = out.addr();
    e.mem.set_u32(target, first.wrapping_add(second));
    let used = e.mem.u32(base + 0x28);
    let element_size = e.mem.u32(base + 4);
    let all = e.mem.u32(base + 0x2c);
    let used_bytes = element_size.wrapping_mul(used);
    let free_bytes = all.wrapping_sub(used).wrapping_mul(element_size);
    e.mem.set_u32(target + 0xc, used_bytes);
    e.mem.set_u32(target + 4, free_bytes);
    let element_size = e.mem.u32(base + 4);
    e.mem.set_u32(target + 0x14, element_size);
    e.mem.set_u32(target + 0x10, used_bytes);
}

// Typed from 00dd7540
pub fn hk_free_list_add_space(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let spare = e.mem.u32(base + 0x10);
    if spare != 0 {
        let next = e.mem.u32(spare);
        e.mem.set_u32(base + 0x10, next);
        let first = e.mem.u32(spare + 8);
        e.mem.set_u32(base + 0x20, first);
        let count = e.mem.u32(spare + 0xc);
        let element_size = e.mem.u32(base + 4);
        let end = count
            .wrapping_mul(element_size)
            .wrapping_add(e.mem.u32(spare + 8));
        e.mem.set_u32(base + 0x24, end);
        let head = e.mem.u32(base + 0xc);
        e.mem.set_u32(spare, head);
        let element_size = e.mem.u32(base + 4);
        let used = e.mem.u32(base + 0x28).wrapping_sub(1);
        e.mem.set_u32(base + 0x28, used);
        e.mem.set_u32(base + 0xc, spare);
        let cursor = e.mem.u32(base + 0x20);
        e.mem
            .set_u32(base + 0x20, element_size.wrapping_add(cursor));
        return cursor;
    }
    let block_size = e.mem.u32(base + 0x14);
    let element_size = e.mem.u32(base + 4);
    let elements = if block_size == 0 {
        Some((0x100 / element_size).max(1))
    } else if block_size < e.mem.u32(base + 0x1c) {
        let count = block_size / element_size;
        Some(if count < 8 { 8 } else { count + (count >> 1) })
    } else {
        None
    };
    if let Some(elements) = elements {
        let alignment = e.mem.u32(base + 0x18);
        let size = typed_call!(FAMILY,0x00dd_73d0, crate::havok::dispatch_ops::hkfreelist::the_offset_helper_adds_the_larger_of_0x10_and_the_second_word(e, element_size.wrapping_mul(elements), alignment));
        e.mem.set_u32(base + 0x14, size);
    }
    let allocator = e.mem.u32(base + 0x30);
    let size = e.mem.u32(base + 0x14);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    if block == 0 {
        return 0;
    }
    let allocator = e.mem.u32(base + 0x30);
    let size = e.mem.u32(base + 0x14);
    let allocated = e.vcall(allocator, 0x10, &args![block, size]).u32();
    e.mem.set_u32(block + 4, allocated);
    let alignment = e.mem.u32(base + 0x18);
    let first = alignment.wrapping_add(block).wrapping_add(0xf) & !alignment.wrapping_sub(1);
    e.mem.set_u32(block + 8, first);
    let element_size = e.mem.u32(base + 4);
    let count = allocated.wrapping_sub(first).wrapping_add(block) / element_size;
    e.mem.set_u32(block + 0xc, count);
    let head = e.mem.u32(base + 0xc);
    e.mem.set_u32(base + 0x20, first);
    let count = e.mem.u32(block + 0xc);
    let element_size = e.mem.u32(base + 4);
    let end = count
        .wrapping_mul(element_size)
        .wrapping_add(e.mem.u32(block + 8));
    e.mem.set_u32(base + 0x24, end);
    e.mem.set_u32(block, head);
    let element_size = e.mem.u32(base + 4);
    e.mem.set_u32(base + 0xc, block);
    let count = e.mem.u32(block + 0xc);
    let total = e.mem.u32(base + 0x2c).wrapping_add(count);
    e.mem.set_u32(base + 0x2c, total);
    let count = e.mem.u32(block + 0xc);
    let cursor = e.mem.u32(base + 0x20);
    let used = e.mem.u32(base + 0x28).wrapping_add(count.wrapping_sub(1));
    e.mem.set_u32(base + 0x28, used);
    e.mem
        .set_u32(base + 0x20, element_size.wrapping_add(cursor));
    cursor
}
