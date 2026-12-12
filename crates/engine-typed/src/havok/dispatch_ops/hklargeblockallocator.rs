use engine_core::prelude::*;
const BASE_VTABLE: u32 = 0x010d_7c10;
const VTABLE: u32 = 0x010d_7c34;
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
// Typed from 00dd7e00
pub fn hk_large_block_allocator_compute_tree_index(_e: &mut Engine, size: u32) -> i32 {
    let high = size >> 8;
    if high == 0 {
        return 0;
    }
    if high > 0xffff {
        return 0x1f;
    }
    let first = (high.wrapping_add(0xffff_ff00) >> 16) & 8;
    let mut value = high << first;
    let second = (value.wrapping_add(0xffff_f000) >> 16) & 4;
    value <<= second;
    let third = (value.wrapping_add(0xffff_c000) >> 16) & 2;
    value <<= third;
    let position = (value >> 15)
        .wrapping_sub(third)
        .wrapping_sub(first.wrapping_add(second))
        .wrapping_add(14);
    let next_bit = (size >> (position.wrapping_add(7) & 31)) & 1;
    next_bit.wrapping_add(position.wrapping_mul(2)) as i32
}

// Typed from 00dd7e70
pub fn is_the_base_two_logarithm_of_a_power_of_two(_e: &mut Engine, value: u32) -> u32 {
    let mut v = value.wrapping_sub(1);
    let mut sum = (v >> 12) & 0x10;
    v >>= sum;
    let step = (v >> 5) & 8;
    v >>= step;
    sum += step;
    let step = (v >> 2) & 4;
    v >>= step;
    sum += step;
    let step = (v >> 1) & 2;
    v >>= step;
    sum += step;
    let last = (v >> 1) & 1;
    v >>= last;
    v.wrapping_add(sum).wrapping_add(last)
}

// Typed from 00dd7ec0
pub fn hk_large_block_allocator_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    free_segments(e, this.addr());
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00dd7f10
pub fn the_set_up_clears_the_state_and_links_the_list_head(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for offset in [0xc0, 0xbc, 0x08, 0x0c] {
        e.mem.set_u32(base + offset, 0);
    }
    for offset in (0x18..=0x94).step_by(4) {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + 0x9c, 0);
    e.mem.set_u32(base + 0x14, 0);
    e.mem.set_u32(base + 0xa0, 3);
    e.mem.set_u32(base + 0x10, base + 0x9c);
    e.mem.set_u32(base + 0xa8, base + 0xa4);
    e.mem.set_u32(base + 0xa4, base + 0xa4);
}

// Typed from 00dd80d0
pub fn hk_large_block_allocator_unlink_large_chunk(e: &mut Engine, this: Ptr, chunk: Ptr) {
    let base = this.addr();
    let node = chunk.addr();
    let mut replacement = word(e, node + 0xc);
    let parent = word(e, node + 0x18);
    if replacement == node {
        let mut slot = node + 0x14;
        let mut current = word(e, slot);
        let mut has_child = true;
        if current == 0 {
            slot = node + 0x10;
            current = word(e, slot);
            if current == 0 {
                replacement = 0;
                has_child = false;
            }
        }
        if has_child {
            loop {
                if word(e, current + 0x14) != 0 {
                    slot = current + 0x14;
                } else if word(e, current + 0x10) != 0 {
                    slot = current + 0x10;
                } else {
                    break;
                }
                current = word(e, slot);
            }
            put(e, slot, 0);
            replacement = current;
        }
    } else {
        let previous = word(e, node + 8);
        put(e, previous + 0xc, replacement);
        put(e, replacement + 8, previous);
    }
    if parent == 0 {
        return;
    }
    let index = word(e, node + 0x1c);
    let bin = bin_address(base, index);
    if node == word(e, bin) {
        put(e, bin, replacement);
        if replacement == 0 {
            let bitmap = word(e, base + 8) & !1u32.wrapping_shl(index);
            put(e, base + 8, bitmap);
            return;
        }
    } else {
        if word(e, parent + 0x10) == node {
            put(e, parent + 0x10, replacement);
        } else {
            put(e, parent + 0x14, replacement);
        }
        if replacement == 0 {
            return;
        }
    }
    put(e, replacement + 0x18, parent);
    let first_child = word(e, node + 0x10);
    if first_child != 0 {
        put(e, replacement + 0x10, first_child);
        put(e, first_child + 0x18, replacement);
    }
    let second_child = word(e, node + 0x14);
    if second_child != 0 {
        put(e, replacement + 0x14, second_child);
        put(e, second_child + 0x18, replacement);
    }
}

// Typed from 00dd8310
pub fn largest_chunk_functions_walk_the_tree(e: &mut Engine, node: Ptr, largest: u32) -> u32 {
    let mut largest = largest;
    let mut node = node.addr();
    while node != 0 {
        let size = word(e, node + 4) & 0xffff_fffc;
        if size > largest {
            largest = size;
        }
        let second = word(e, node + 0x14);
        node = if second != 0 {
            second
        } else {
            word(e, node + 0x10)
        };
    }
    largest
}

// Typed from 00dd83a0
pub fn the_top_chunk_helpers_write_its_header_and_carve_from_it(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let top = word(e, base + 0x10);
    let size = word(e, base + 0x14);
    put(e, top + 4, size | 1);
    let size = word(e, base + 0x14);
    let top = word(e, base + 0x10);
    put(e, size.wrapping_add(top), size);
}

// Typed from 00dd83c0
pub fn the_top_chunk_helpers_write_its_header_and_carve_from_it_ov2(
    e: &mut Engine,
    this: Ptr,
    size: u32,
) -> u32 {
    let base = this.addr();
    let top_size = word(e, base + 0x14).wrapping_sub(size);
    put(e, base + 0x14, top_size);
    let handed = word(e, base + 0xbc).wrapping_add(size);
    put(e, base + 0xbc, handed);
    let chunk = word(e, base + 0x10);
    let payload = word(e, base + 0xc0).wrapping_add(size.wrapping_sub(0x10));
    put(e, base + 0xc0, payload);
    let top_size = word(e, base + 0x14);
    let new_top = chunk.wrapping_add(size);
    put(e, base + 0x10, new_top);
    put(e, new_top, size);
    put(e, new_top + 4, top_size | 1);
    put(e, chunk + 4, size | 3);
    chunk + 0x10
}

// Typed from 00dd8400
pub fn hk_large_block_allocator_resize_single_block_server_page(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    new_size: u32,
) -> u32 {
    let base = this.addr();
    e.with_stack(8, |e, cells| {
        let granted_cell = cells.addr();
        let answer_cell = cells.addr() + 4;
        e.mem.set_u32(granted_cell, base);
        e.mem.set_u32(answer_cell, new_size);
        let segment = word(e, base + 0xa8);
        let server = word(e, base + 0x98);
        let segment_size = word(e, segment + 0xc);
        let answer = e
            .vcall(
                server,
                0x14,
                &args![answer_cell, segment, segment_size, new_size, granted_cell],
            )
            .u32();
        if e.mem.u8(answer) == 0 {
            e.mem.set_u8(out.addr(), 0);
            return out.addr();
        }
        let top_size = word(e, base + 0x14);
        let top = word(e, base + 0x10);
        let fence = word(e, top.wrapping_add(top_size) + 4);
        let granted = word(e, granted_cell);
        let delta = granted.wrapping_sub(word(e, segment + 0xc)) & 0xffff_fff0;
        let top_size = top_size.wrapping_add(delta);
        put(e, base + 0x14, top_size);
        let end = word(e, segment + 0x14).wrapping_add(delta);
        put(e, segment + 0x14, end);
        put(e, segment + 0xc, granted);
        let top = word(e, base + 0x10);
        let header = (fence & 0xffff_fffc).wrapping_sub(delta) | 2;
        let top_size = word(e, base + 0x14);
        put(e, top.wrapping_add(top_size) + 4, header);
        e.mem.set_u8(out.addr(), 1);
        out.addr()
    })
}

// Typed from 00dd8c20
pub fn the_heap_walk_visits_every_chunk_and_the_statistics_add_up(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    let sentinel = this.addr() + 0xa4;
    let mut segment = word(e, this.addr() + 0xa8);
    let mut total = 0u32;
    while segment != sentinel {
        total = total.wrapping_add(word(e, segment + 0xc));
        segment = word(e, segment + 4);
    }
    total
}
