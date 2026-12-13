use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn new_server_segment(e: &mut Engine, base: u32, wanted: u32, granted_cell: u32) -> u32 {
    let server = word(e, base + 0x98);
    let rounded = e.vcall(server, 8, &args![wanted]).u32();
    put(e, granted_cell, rounded);
    let server = word(e, base + 0x98);
    e.vcall(server, 0xc, &args![rounded, granted_cell]).u32()
}
fn put(e: &mut Engine, address: u32, value: u32) {
    e.mem.set_u32(address, value);
}
fn word(e: &Engine, address: u32) -> u32 {
    e.mem.u32(address)
}
// Typed from 00dd84c0
pub fn hk_large_block_allocator_alloc(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    let base = this.addr();
    e.with_stack(8, |e, cells| {
        let flag_cell = cells.addr();
        let granted_cell = cells.addr() + 4;
        e.mem.set_u32(flag_cell, size);
        e.mem.set_u32(granted_cell, base);
        let mut rounded = size.wrapping_add(0x1f) & 0xffff_fff0;
        if rounded < 0x100 {
            rounded = 0x100;
        }
        let found = typed_call!(FAMILY,0x00dd_8480, crate::havok::link_ops::hklargeblockallocator::hk_large_block_allocator_underscore_alloc(e, this, rounded));
        if found != 0 {
            return found;
        }
        let server = word(e, base + 0x98);
        let answer = e.vcall(server, 4, &args![flag_cell]).u32();
        if e.mem.u8(answer) != 0 && word(e, base + 0xa8) != base + 0xa4 {
            let segment = word(e, base + 0xa8);
            let wanted = word(e, segment + 0xc).wrapping_add(rounded);
            let answer = typed_call!(FAMILY,0x00dd_8400, crate::havok::dispatch_ops::hklargeblockallocator::hk_large_block_allocator_resize_single_block_server_page(e, this, Ptr::new(flag_cell), wanted));
            if e.mem.u8(answer) != 0 {
                return typed_call!(FAMILY,0x00dd_83c0, crate::havok::dispatch_ops::hklargeblockallocator::the_top_chunk_helpers_write_its_header_and_carve_from_it_ov2(e, this, rounded));
            }
            let fallback = word(e, base + 4);
            if fallback == 0 {
                return 0;
            }
            e.vcall(fallback, 4, &args![rounded]);
            let found = typed_call!(FAMILY,0x00dd_8480, crate::havok::link_ops::hklargeblockallocator::hk_large_block_allocator_underscore_alloc(e, this, rounded));
            if found != 0 {
                return found;
            }
            let wanted = word(e, segment + 0xc).wrapping_add(rounded);
            let answer = typed_call!(FAMILY,0x00dd_8400, crate::havok::dispatch_ops::hklargeblockallocator::hk_large_block_allocator_resize_single_block_server_page(e, this, Ptr::new(flag_cell), wanted));
            if e.mem.u8(answer) != 0 {
                return typed_call!(FAMILY,0x00dd_83c0, crate::havok::dispatch_ops::hklargeblockallocator::the_top_chunk_helpers_write_its_header_and_carve_from_it_ov2(e, this, rounded));
            }
            let fallback = word(e, base + 4);
            e.vcall(fallback, 8, &args![rounded]);
            return 0;
        }
        let wanted = rounded.wrapping_add(0x138);
        let mut segment = new_server_segment(e, base, wanted, granted_cell);
        if segment == 0 {
            let fallback = word(e, base + 4);
            if fallback == 0 {
                return 0;
            }
            e.vcall(fallback, 4, &args![rounded]);
            let found = typed_call!(FAMILY,0x00dd_8480, crate::havok::link_ops::hklargeblockallocator::hk_large_block_allocator_underscore_alloc(e, this, rounded));
            if found != 0 {
                return found;
            }
            segment = new_server_segment(e, base, wanted, granted_cell);
            if segment == 0 {
                let fallback = word(e, base + 4);
                e.vcall(fallback, 8, &args![rounded]);
                return 0;
            }
        }
        // The new segment: its first chunk and its end.
        put(e, segment + 8, 0);
        let granted = word(e, granted_cell);
        put(e, segment + 0x10, segment + 0x18);
        put(e, segment + 0xc, granted);
        let first = (segment + 0x18).wrapping_add(0xf) & 0xffff_fff0;
        put(e, segment + 0x14, segment.wrapping_add(granted));
        let end = word(e, segment + 0x14) & 0xffff_fff0;
        put(e, segment + 0x14, end);
        put(e, segment + 0x10, first);
        // Link it into the ring, ordered by address.
        let sentinel = base + 0xa4;
        let mut after = word(e, base + 0xa8);
        while after != sentinel && after < segment {
            after = word(e, after + 4);
        }
        put(e, segment + 4, after);
        let before = word(e, after);
        put(e, segment, before);
        put(e, before + 4, segment);
        put(e, after, segment);
        // The old top chunk goes back in the tree; the new range becomes the top.
        if word(e, base + 0x10) != base + 0x9c {
            typed_call!(FAMILY,0x00dd_83a0, crate::havok::dispatch_ops::hklargeblockallocator::the_top_chunk_helpers_write_its_header_and_carve_from_it(e, this));
            let top = word(e, base + 0x10);
            let top_size = word(e, top + 4) & 0xffff_fffc;
            typed_call!(FAMILY,0x00dd_8010, crate::havok::service_ops::hklargeblockallocator::hk_large_block_allocator_insert_large_chunk(e, this, Ptr::new(top), top_size));
        }
        let usable = word(e, segment + 0x14)
            .wrapping_sub(word(e, segment + 0x10))
            .wrapping_sub(0x10);
        put(e, base + 0x14, usable);
        let first = word(e, segment + 0x10);
        put(e, base + 0x10, first);
        typed_call!(FAMILY,0x00dd_83a0, crate::havok::dispatch_ops::hklargeblockallocator::the_top_chunk_helpers_write_its_header_and_carve_from_it(e, this));
        let fence = word(e, segment + 0x14).wrapping_sub(0x10);
        put(e, fence + 4, 2);
        let next = word(e, segment + 4);
        if next != sentinel {
            let next_first = word(e, next + 0x10);
            put(e, fence + 4, next_first.wrapping_sub(fence) | 2);
        }
        let previous = word(e, segment);
        if previous != sentinel {
            let end = word(e, previous + 0x14);
            let top = word(e, base + 0x10);
            let flags = word(e, end.wrapping_sub(0xc)) & 3;
            let fence = end.wrapping_sub(0x10);
            put(e, fence + 4, top.wrapping_sub(fence) | flags);
        }
        typed_call!(FAMILY,0x00dd_83c0, crate::havok::dispatch_ops::hklargeblockallocator::the_top_chunk_helpers_write_its_header_and_carve_from_it_ov2(e, this, rounded))
    })
}

// Typed from 00dd8910
pub fn hk_large_block_allocator_is_valid_alloc(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    block: u32,
) -> u32 {
    let result = out.addr();
    if block & 0xf != 0 {
        e.mem.set_u8(result, 0);
        return result;
    }
    let chunk = block.wrapping_sub(0x10);
    if (word(e, block.wrapping_sub(0xc)) >> 1) & 1 == 0 {
        e.mem.set_u8(result, 0);
        return result;
    }
    let sentinel = this.addr() + 0xa4;
    let mut segment = word(e, this.addr() + 0xa8);
    loop {
        if segment == sentinel {
            e.mem.set_u8(result, 0);
            return result;
        }
        let start = word(e, segment + 0x10);
        let end = word(e, segment + 0x14);
        if start <= block && block < end {
            let fence = end.wrapping_sub(0x10);
            if start == fence {
                e.mem.set_u8(result, 0);
                return result;
            }
            let mut walk = start;
            loop {
                if walk == chunk {
                    e.mem.set_u8(result, 1);
                    return result;
                }
                walk = walk.wrapping_add(word(e, walk + 4) & 0xffff_fffc);
                if walk == fence {
                    break;
                }
            }
            e.mem.set_u8(result, 0);
            return result;
        }
        segment = word(e, segment + 4);
    }
}
