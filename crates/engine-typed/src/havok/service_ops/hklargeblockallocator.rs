use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn free_segments(e: &mut Engine, base: u32) {
    let sentinel = base + 0xa4;
    let mut segment = word(e, base + 0xa8);
    if segment != sentinel {
        loop {
            let size = word(e, segment + 0xc);
            let server = word(e, base + 0x98);
            let next = word(e, segment + 4);
            e.vcall(server, 0x10, &args![segment, size]);
            segment = next;
            if next == sentinel {
                break;
            }
        }
    }
}
fn word(e: &Engine, address: u32) -> u32 {
    e.mem.u32(address)
}
fn bin_address(base: u32, index: u32) -> u32 {
    base.wrapping_add(0x18).wrapping_add(index.wrapping_mul(4))
}
fn put(e: &mut Engine, address: u32, value: u32) {
    e.mem.set_u32(address, value);
}
const VTABLE: u32 = 0x010d_7c34;
// Typed from 00dd7fc0
pub fn gives_the_segments_back_and_resets_the_state(e: &mut Engine, this: Ptr) {
    free_segments(e, this.addr());
    typed_call!(FAMILY,0x00dd_7f10, crate::havok::dispatch_ops::hklargeblockallocator::the_set_up_clears_the_state_and_links_the_list_head(e, this));
}

// Typed from 00dd8010
pub fn hk_large_block_allocator_insert_large_chunk(
    e: &mut Engine,
    this: Ptr,
    chunk: Ptr,
    size: u32,
) {
    let base = this.addr();
    let node = chunk.addr();
    let index = typed_call!(FAMILY,0x00dd_7e00, crate::havok::dispatch_ops::hklargeblockallocator::hk_large_block_allocator_compute_tree_index(e, size)) as u32;
    put(e, node + 0x14, 0);
    put(e, node + 0x10, 0);
    let bit = 1u32.wrapping_shl(index);
    put(e, node + 0x1c, index);
    let bitmap = word(e, base + 8);
    let bin = bin_address(base, index);
    if bit & bitmap == 0 {
        put(e, base + 8, bitmap | bit);
        put(e, bin, node);
        put(e, node + 0x18, bin);
        put(e, node + 8, node);
        put(e, node + 0xc, node);
        return;
    }
    let mut parent = word(e, bin);
    let shift = if index == 0x1f {
        0
    } else {
        0x19 - (index >> 1)
    };
    let mut key = size.wrapping_shl(shift);
    loop {
        if word(e, parent + 4) & 0xffff_fffc == size {
            let previous = word(e, parent + 8);
            put(e, previous + 0xc, node);
            put(e, parent + 8, node);
            put(e, node + 0xc, parent);
            put(e, node + 8, previous);
            put(e, node + 0x18, 0);
            return;
        }
        let slot = parent
            .wrapping_add(0x10)
            .wrapping_add((key >> 31).wrapping_mul(4));
        let child = word(e, slot);
        key = key.wrapping_add(key);
        if child == 0 {
            put(e, slot, node);
            put(e, node + 0x18, parent);
            put(e, node + 8, node);
            put(e, node + 0xc, node);
            return;
        }
        parent = child;
    }
}

// Typed from 00dd8350
pub fn largest_chunk_functions_walk_the_tree(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let top = word(e, base + 0x14);
    let first = typed_call!(FAMILY,0x00dd_7e00, crate::havok::dispatch_ops::hklargeblockallocator::hk_large_block_allocator_compute_tree_index(e, top));
    let mut bin = 0x1fi32;
    if first <= 0x1f {
        let mut slot = base + 0x94;
        loop {
            let root = word(e, slot);
            if root != 0 {
                return typed_call!(FAMILY,0x00dd_8310, crate::havok::dispatch_ops::hklargeblockallocator::largest_chunk_functions_walk_the_tree(e, Ptr::new(root), top));
            }
            bin -= 1;
            slot = slot.wrapping_sub(4);
            if bin < first {
                break;
            }
        }
    }
    top
}

// Typed from 00dd8d40
pub fn hk_large_block_allocator_hk_large_block_allocator(
    e: &mut Engine,
    this: Ptr,
    parent: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 0x98, parent);
    typed_call!(FAMILY,0x00dd_7f10, crate::havok::dispatch_ops::hklargeblockallocator::the_set_up_clears_the_state_and_links_the_list_head(e, this));
    this
}

// Typed from 00dd8df0
pub fn hk_large_block_allocator_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00dd_7ec0,
        crate::havok::dispatch_ops::hklargeblockallocator::hk_large_block_allocator_destructor(
            e, this
        )
    );
    this
}
