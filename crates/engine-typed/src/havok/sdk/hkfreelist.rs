use engine_core::prelude::*;
const COMPARE_ADDRESSES: u32 = 0x00dd_70f0;
const QUICK_SORT: u32 = 0x00dd_7d00;
fn chain_length(e: &Engine, head: u32) -> u32 {
    let mut count = 0u32;
    let mut element = head;
    while element != 0 {
        element = e.mem.u32(element);
        count = count.wrapping_add(1);
    }
    count
}
fn free_element_addresses(e: &mut Engine, this: Ptr, entries: u32, clear_run: bool) -> (u32, u32) {
    let base = this.addr();
    let allocator = e.mem.u32(base + 0x30);
    let bytes = entries.wrapping_mul(4);
    let array = e.vcall(allocator, 0x18, &args![bytes]).u32();
    if array == 0 {
        return (0, bytes);
    }
    let mut index = 0u32;
    let mut element = e.mem.u32(base);
    while element != 0 {
        e.mem.set_u32(array + index * 4, element);
        element = e.mem.u32(element);
        index += 1;
    }
    let mut run = e.mem.u32(base + 0x20);
    while run < e.mem.u32(base + 0x24) {
        e.mem.set_u32(array + index * 4, run);
        run = run.wrapping_add(e.mem.u32(base + 4));
        index += 1;
    }
    if clear_run {
        e.mem.set_u32(base + 0x24, 0);
        e.mem.set_u32(base + 0x20, 0);
    }
    if (entries as i32) > 1 {
        e.call(
            QUICK_SORT,
            &args![array, 0u32, entries - 1, COMPARE_ADDRESSES],
        );
    }
    (array, bytes)
}
// Typed from 00dd7110
pub fn the_default_constructor_clears_all_but_the_word_at_8(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for offset in [
        0x00, 0x04, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30,
    ] {
        e.mem.set_u32(base + offset, 0);
    }
    this
}

// Typed from 00dd7480
pub fn hk_free_list_get_blocks(e: &mut Engine, this: Ptr, out: Ptr, _unused_2: u32) {
    let base = this.addr();
    let mut target = out.addr();
    for head in [e.mem.u32(base + 0xc), e.mem.u32(base + 0x10)] {
        let mut block = head;
        while block != 0 {
            e.mem.set_u32(target, block);
            block = e.mem.u32(block);
            target = target.wrapping_add(4);
        }
    }
}

// Typed from 00dd7680
pub fn hk_free_list_find_garbage(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let head = e.mem.u32(base + 0xc);
    if head == 0 {
        return head;
    }
    let count = chain_length(e, head);
    let allocator = e.mem.u32(base + 0x30);
    let block_bytes = count.wrapping_mul(4);
    let blocks = e.vcall(allocator, 0x18, &args![block_bytes]).u32();
    if blocks == 0 {
        return 0xffff_ffff;
    }
    let mut block = e.mem.u32(base + 0xc);
    let mut slot = blocks;
    while block != 0 {
        e.mem.set_u32(slot, block);
        block = e.mem.u32(block);
        slot = slot.wrapping_add(4);
    }
    if (count as i32) > 1 {
        e.call(
            QUICK_SORT,
            &args![blocks, 0u32, count - 1, COMPARE_ADDRESSES],
        );
    }
    let run_length =
        e.mem.u32(base + 0x24).wrapping_sub(e.mem.u32(base + 0x20)) / e.mem.u32(base + 4);
    let free_count = run_length.wrapping_add(chain_length(e, e.mem.u32(base)));
    let (free, free_bytes) = free_element_addresses(e, this, free_count, true);
    if free == 0 {
        let allocator = e.mem.u32(base + 0x30);
        e.vcall(allocator, 0x1c, &args![blocks, block_bytes]);
        return 0xffff_ffff;
    }
    let free_end = free_bytes.wrapping_add(free);
    let mut cursor = free;
    let mut freed = 0u32;
    let mut index = 0u32;
    if count != 0 {
        loop {
            if cursor >= free_end {
                break;
            }
            let candidate = e.mem.u32(blocks + index * 4);
            let element_size = e.mem.u32(base + 4);
            let elements = e.mem.u32(candidate + 0xc);
            let mut element = e.mem.u32(candidate + 8);
            let block_end = element_size.wrapping_mul(elements).wrapping_add(element);
            let whole = loop {
                if element != e.mem.u32(cursor) {
                    break element == block_end;
                }
                if element >= block_end {
                    break element == block_end;
                }
                cursor = cursor.wrapping_add(4);
                element = element.wrapping_add(element_size);
                if cursor >= free_end {
                    break element == block_end;
                }
            };
            if whole {
                let spare = e.mem.u32(base + 0x10);
                freed = freed.wrapping_add(1);
                e.mem.set_u32(candidate, spare);
                e.mem.set_u32(base + 0x10, candidate);
                e.mem.set_u32(blocks + index * 4, 0);
                let start = cursor.wrapping_sub(elements.wrapping_mul(4));
                if start < cursor {
                    let words = ((cursor - start - 1) >> 2) + 1;
                    for word in 0..words {
                        e.mem.set_u32(start + word * 4, 0);
                    }
                }
            } else if cursor < free_end {
                while e.mem.u32(cursor) < block_end {
                    cursor = cursor.wrapping_add(4);
                    if cursor >= free_end {
                        break;
                    }
                }
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    let mut tail = base + 0xc;
    for slot in 0..count {
        let survivor = e.mem.u32(blocks + slot * 4);
        if survivor != 0 {
            e.mem.set_u32(tail, survivor);
            tail = survivor;
        }
    }
    e.mem.set_u32(tail, 0);
    let mut tail = base;
    let mut entry = free;
    while entry < free_end {
        let element = e.mem.u32(entry);
        if element != 0 {
            e.mem.set_u32(tail, element);
            tail = element;
        }
        entry = entry.wrapping_add(4);
    }
    e.mem.set_u32(tail, 0);
    let allocator = e.mem.u32(base + 0x30);
    e.vcall(allocator, 0x1c, &args![free, free_bytes]);
    let allocator = e.mem.u32(base + 0x30);
    e.vcall(allocator, 0x1c, &args![blocks, block_bytes]);
    e.mem.set_u32(base + 8, 0);
    freed
}
