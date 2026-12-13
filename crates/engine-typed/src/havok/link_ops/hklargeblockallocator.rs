use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn bin_address(base: u32, index: u32) -> u32 {
    base.wrapping_add(0x18).wrapping_add(index.wrapping_mul(4))
}
fn put(e: &mut Engine, address: u32, value: u32) {
    e.mem.set_u32(address, value);
}
fn word(e: &Engine, address: u32) -> u32 {
    e.mem.u32(address)
}
// Typed from 00dd8180
pub fn hk_large_block_allocator_alloc_large(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    let base = this.addr();
    let mut best = 0u32;
    let mut surplus = size.wrapping_neg();
    let index = typed_call!(FAMILY,0x00dd_7e00, crate::havok::dispatch_ops::hklargeblockallocator::hk_large_block_allocator_compute_tree_index(e, size)) as u32;
    let mut node = word(e, bin_address(base, index));
    let mut lower = 0u32;
    let mut key = 0u32;
    let mut step = Search::Bitmap;
    if node != 0 {
        let shift = if index == 0x1f {
            0
        } else {
            0x19 - (index >> 1)
        };
        key = size.wrapping_shl(shift);
        step = Search::Tree;
    }
    loop {
        match step {
            Search::Tree => {
                let candidate = (word(e, node + 4) & 0xffff_fffc).wrapping_sub(size);
                if candidate < surplus {
                    best = node;
                    surplus = candidate;
                    if candidate == 0 {
                        step = Search::TreeEnd;
                        continue;
                    }
                }
                let right = word(e, node + 0x14);
                let next = word(e, node.wrapping_add((key >> 31).wrapping_mul(4)) + 0x10);
                if right != 0 && right != next {
                    lower = right;
                }
                if next != 0 {
                    key = key.wrapping_add(key);
                    node = next;
                    continue;
                }
                node = lower;
                step = Search::TreeEnd;
            }
            Search::TreeEnd => {
                step = if node != 0 {
                    Search::Scan
                } else if best != 0 {
                    Search::Found
                } else {
                    Search::Bitmap
                };
            }
            Search::Bitmap => {
                let bit = 1u32.wrapping_shl(index);
                let doubled = bit.wrapping_add(bit);
                let mask = (doubled.wrapping_neg() | doubled) & word(e, base + 8);
                node = 0;
                if mask != 0 {
                    let lowest = mask.wrapping_neg() & mask;
                    let bin = typed_call!(FAMILY,0x00dd_7e70, crate::havok::dispatch_ops::hklargeblockallocator::is_the_base_two_logarithm_of_a_power_of_two(e, lowest));
                    node = word(e, bin_address(base, bin));
                }
                step = if node != 0 {
                    Search::Scan
                } else {
                    Search::Done
                };
            }
            Search::Scan => {
                let candidate = (word(e, node + 4) & 0xffff_fffc).wrapping_sub(size);
                if candidate < surplus {
                    surplus = candidate;
                    best = node;
                }
                let first = word(e, node + 0x10);
                node = if first != 0 {
                    first
                } else {
                    word(e, node + 0x14)
                };
                step = if node != 0 {
                    Search::Scan
                } else {
                    Search::Done
                };
            }
            Search::Done => {
                if best == 0 {
                    return 0;
                }
                step = Search::Found;
            }
            Search::Found => {
                let chunk = best;
                let remainder = chunk.wrapping_add(size);
                typed_call!(FAMILY,0x00dd_80d0, crate::havok::dispatch_ops::hklargeblockallocator::hk_large_block_allocator_unlink_large_chunk(e, this, Ptr::new(chunk)));
                if surplus < 0x100 {
                    let whole = surplus.wrapping_add(size);
                    put(e, chunk + 4, whole | 3);
                    let next_header = whole.wrapping_add(chunk) + 4;
                    let header = word(e, next_header) | 1;
                    put(e, next_header, header);
                    let handed = word(e, base + 0xbc).wrapping_add(whole);
                    put(e, base + 0xbc, handed);
                    let payload = word(e, base + 0xc0).wrapping_add(whole.wrapping_sub(0x10));
                    put(e, base + 0xc0, payload);
                    return chunk + 0x10;
                }
                put(e, chunk + 4, size | 3);
                let handed = word(e, base + 0xbc).wrapping_add(size);
                put(e, base + 0xbc, handed);
                let payload = word(e, base + 0xc0).wrapping_add(size.wrapping_sub(0x10));
                put(e, base + 0xc0, payload);
                put(e, remainder + 4, surplus | 1);
                put(e, surplus.wrapping_add(remainder), surplus);
                typed_call!(FAMILY,0x00dd_8010, crate::havok::service_ops::hklargeblockallocator::hk_large_block_allocator_insert_large_chunk(e, this, Ptr::new(remainder), surplus));
                return chunk + 0x10;
            }
        }
    }
}

// Typed from 00dd8480
pub fn hk_large_block_allocator_underscore_alloc(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    let base = this.addr();
    if word(e, base + 8) != 0 {
        let found = typed_call!(
            FAMILY,
            0x00dd_8180,
            crate::havok::link_ops::hklargeblockallocator::hk_large_block_allocator_alloc_large(
                e, this, size
            )
        );
        if found != 0 {
            return found;
        }
    }
    if size.wrapping_add(0x100) >= word(e, base + 0x14) {
        return 0;
    }
    typed_call!(FAMILY,0x00dd_83c0, crate::havok::dispatch_ops::hklargeblockallocator::the_top_chunk_helpers_write_its_header_and_carve_from_it_ov2(e, this, size))
}

// Typed from 00dd8790
pub fn hk_large_block_allocator_garbage_collect(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let sentinel = base + 0xa4;
    let empty_top = base + 0x9c;
    typed_call!(FAMILY,0x00dd_83a0, crate::havok::dispatch_ops::hklargeblockallocator::the_top_chunk_helpers_write_its_header_and_carve_from_it(e, this));
    let mut segment = word(e, base + 0xa8);
    while segment != sentinel {
        let chunk = word(e, segment + 0x10);
        let header = word(e, chunk + 4);
        let fence = word(e, segment + 0x14).wrapping_sub(0x10);
        if (header >> 1) & 1 != 0 || (header & 0xffff_fffc).wrapping_add(chunk) != fence {
            segment = word(e, segment + 4);
            continue;
        }
        let previous = word(e, segment);
        let next = word(e, segment + 4);
        put(e, previous + 4, next);
        let previous = word(e, segment);
        put(e, word(e, segment + 4), previous);
        if chunk == word(e, base + 0x10) {
            put(e, base + 0x10, empty_top);
            put(e, base + 0x14, 0);
        } else {
            typed_call!(FAMILY,0x00dd_80d0, crate::havok::dispatch_ops::hklargeblockallocator::hk_large_block_allocator_unlink_large_chunk(e, this, Ptr::new(chunk)));
        }
        let size = word(e, segment + 0xc);
        let server = word(e, base + 0x98);
        e.vcall(server, 0x10, &args![segment, size]);
        segment = next;
    }
    if word(e, base + 0xa8) == sentinel {
        put(e, base + 0x10, empty_top);
        put(e, base + 0x14, 0);
        return;
    }
    // The flag is answered into the last byte of a local that held `this`.
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), base);
        let flag = cell.addr() + 3;
        let server = word(e, base + 0x98);
        let answer = e.vcall(server, 4, &args![flag]).u32();
        if e.mem.u8(answer) != 0 {
            if word(e, base + 0x14) < 0x8000 {
                return;
            }
            let first = word(e, base + 0xa8);
            let offset = word(e, base + 0x10).wrapping_sub(word(e, first + 0x10));
            typed_call!(FAMILY,0x00dd_8400, crate::havok::dispatch_ops::hklargeblockallocator::hk_large_block_allocator_resize_single_block_server_page(e, this, Ptr::new(flag), offset.wrapping_add(0x120)));
            return;
        }
        let top = word(e, base + 0x10);
        if top != empty_top {
            let top_size = word(e, base + 0x14);
            typed_call!(FAMILY,0x00dd_8010, crate::havok::service_ops::hklargeblockallocator::hk_large_block_allocator_insert_large_chunk(e, this, Ptr::new(top), top_size));
            put(e, base + 0x10, empty_top);
            put(e, base + 0x14, 0);
        }
        let mut segment = word(e, base + 0xa8);
        let mut largest = 0u32;
        while segment != sentinel {
            let last = word(e, segment + 0x14).wrapping_sub(0x10);
            if word(e, last + 4) & 1 == 0 {
                let start = last.wrapping_sub(word(e, last));
                if largest == 0
                    || word(e, largest + 4) & 0xffff_fffc < word(e, start + 4) & 0xffff_fffc
                {
                    largest = start;
                }
            }
            segment = word(e, segment + 4);
        }
        if largest != 0 {
            typed_call!(FAMILY,0x00dd_80d0, crate::havok::dispatch_ops::hklargeblockallocator::hk_large_block_allocator_unlink_large_chunk(e, this, Ptr::new(largest)));
            put(e, base + 0x10, largest);
            let size = word(e, largest + 4) & 0xffff_fffc;
            put(e, base + 0x14, size);
            return;
        }
        put(e, base + 0x10, empty_top);
        put(e, base + 0x14, 0);
    });
}

// Typed from 00dd89b0
pub fn hk_large_block_allocator_free(e: &mut Engine, this: Ptr, block: u32) {
    if block == 0 {
        return;
    }
    let base = this.addr();
    let mut chunk = block.wrapping_sub(0x10);
    let mut size = word(e, chunk + 4) & 0xffff_fffc;
    let handed = word(e, base + 0xbc).wrapping_sub(size);
    put(e, base + 0xbc, handed);
    let header_size = word(e, chunk + 4) & 0xffff_fffc;
    let payload = word(e, base + 0xc0).wrapping_add(0x10u32.wrapping_sub(header_size));
    put(e, base + 0xc0, payload);
    let next = size.wrapping_add(chunk);
    if word(e, chunk + 4) & 1 == 0 {
        let previous_size = word(e, chunk);
        chunk = chunk.wrapping_sub(previous_size);
        typed_call!(FAMILY,0x00dd_80d0, crate::havok::dispatch_ops::hklargeblockallocator::hk_large_block_allocator_unlink_large_chunk(e, this, Ptr::new(chunk)));
        size = size.wrapping_add(previous_size);
    }
    let next_header = word(e, next + 4);
    if (next_header >> 1) & 1 == 0 {
        if next == word(e, base + 0x10) {
            let top_size = word(e, base + 0x14).wrapping_add(size);
            put(e, base + 0x14, top_size);
            let top_size = word(e, base + 0x14);
            put(e, base + 0x10, chunk);
            put(e, chunk + 4, top_size | 1);
            return;
        }
        size = size.wrapping_add(next_header & 0xffff_fffc);
        typed_call!(FAMILY,0x00dd_80d0, crate::havok::dispatch_ops::hklargeblockallocator::hk_large_block_allocator_unlink_large_chunk(e, this, Ptr::new(next)));
        put(e, chunk + 4, size | 1);
        put(e, size.wrapping_add(chunk), size);
        typed_call!(FAMILY,0x00dd_8010, crate::havok::service_ops::hklargeblockallocator::hk_large_block_allocator_insert_large_chunk(e, this, Ptr::new(chunk), size));
        return;
    }
    put(e, next + 4, next_header & 0xffff_fffe);
    put(e, chunk + 4, size | 1);
    put(e, size.wrapping_add(chunk), size);
    typed_call!(FAMILY,0x00dd_8010, crate::havok::service_ops::hklargeblockallocator::hk_large_block_allocator_insert_large_chunk(e, this, Ptr::new(chunk), size));
}

// Typed from 00dd8d70
pub fn the_heap_walk_visits_every_chunk_and_the_statistics_add_up(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    let total = typed_call!(FAMILY,0x00dd_8c20, crate::havok::dispatch_ops::hklargeblockallocator::the_heap_walk_visits_every_chunk_and_the_statistics_add_up(e, this));
    put(e, out.addr(), total);
    let handed = word(e, this.addr() + 0xc0);
    put(e, out.addr() + 4, handed);
    let free = total.wrapping_sub(word(e, this.addr() + 0xc0));
    put(e, out.addr() + 0xc, free);
    let largest = typed_call!(
        FAMILY,
        0x00dd_8350,
        crate::havok::service_ops::hklargeblockallocator::largest_chunk_functions_walk_the_tree(
            e, this
        )
    );
    put(e, out.addr() + 0x14, largest);
    put(e, out.addr() + 0x10, 0);
}

#[derive(Clone, Copy)]
enum Search {
    /// Walking the bin's tree from `node` by the bits of the size.
    Tree,
    /// The bin walk ended (with `node` the best lower candidate, or 0).
    TreeEnd,
    /// Looking for the next used bin above.
    Bitmap,
    /// Scanning a subtree for a smaller fit.
    Scan,
    /// Nothing more to look at.
    Done,
    /// A chunk was chosen.
    Found,
}
