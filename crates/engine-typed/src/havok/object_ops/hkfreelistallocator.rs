use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const FREE_LIST_IS_OK: u32 = 0x00dd_7140;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const LIST_COUNT: u32 = 0x234;
const LIST_OF_LISTS: u32 = 0x190;
const LARGE_BLOCK_ALLOCATOR: u32 = 0x28;
fn size_table_entry(base: u32, size: u32) -> u32 {
    let index = (size.wrapping_add(0xf) as i32) >> 4;
    base.wrapping_add((index as u32).wrapping_mul(4))
        .wrapping_add(SIZE_TABLE)
}
const SIZE_TABLE: u32 = 0xec;
const OSTREAM_PRINTF: u32 = 0x00cc_0410;
const PRINT_STATISTICS_FORMAT: u32 = 0x010d_1400;
fn add_freed_bytes(e: &mut Engine, base: u32, list: u32, before: u32) {
    let bytes = e
        .mem
        .u32(list + 0x28)
        .wrapping_sub(before)
        .wrapping_mul(e.mem.u32(list + 4));
    let freed = e.mem.u32(base + 0x1c).wrapping_add(bytes);
    e.mem.set_u32(base + 0x1c, freed);
}
const FREE_LIST_ADD_SPACE: u32 = 0x00dd_7540;
fn note_memory_in_use(e: &mut Engine, base: u32) {
    let in_use = e.mem.u32(base + 0xe8).wrapping_sub(e.mem.u32(base + 0x1c));
    let mut peak = e.mem.u32(base + 0x20);
    if in_use > peak {
        peak = in_use;
    }
    e.mem.set_u32(base + 0x20, peak);
    if in_use >= e.mem.u32(base + 0xa94) {
        typed_call!(
            FAMILY,
            0x00d8_8040,
            crate::havok::sdk::hkmemoryexceptiontestingutil::hk_set_out_of_memory_state(e, 1u32)
        );
    }
}
const COMPARE_BLOCKS: u32 = 0x00dd_70f0;
const FREE_LIST_WALK_MEMORY: u32 = 0x00dd_78f0;
const LARGE_BLOCK_NEXT_BLOCK: u32 = 0x00dd_8b60;
const SORT_BLOCKS: u32 = 0x00dd_7d00;
fn chain_length(e: &Engine, head: u32) -> u32 {
    let mut count = 0u32;
    let mut node = head;
    while node != 0 {
        node = e.mem.u32(node);
        count += 1;
    }
    count
}
// Typed from 00d5f890
pub fn hk_free_list_allocator_is_ok(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let base = this.addr();
    let section = base + 4;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    e.mem.set_u8(out.addr(), 1);
    if e.mem.i32(base + LIST_COUNT) > 0 {
        let mut index = 0i32;
        e.with_stack(4, |e, flag| loop {
            let list = e.mem.u32(base + LIST_OF_LISTS + (index as u32) * 4);
            e.call(FREE_LIST_IS_OK, &args![list, flag]);
            if e.mem.u8(flag.addr()) == 0 {
                e.mem.set_u8(out.addr(), 0);
                break;
            }
            index += 1;
            if index >= e.mem.i32(base + LIST_COUNT) {
                break;
            }
        });
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    out
}

// Typed from 00d5f910
pub fn hk_free_list_allocator_get_allocated_size(
    e: &mut Engine,
    this: Ptr,
    block: u32,
    size: u32,
) -> u32 {
    let base = this.addr();
    if (size as i32) <= 0x280 {
        if size == 0 {
            return 0;
        }
        let list = e.mem.u32(size_table_entry(base, size));
        if list != 0 {
            return e.mem.u32(list + 4);
        }
    }
    e.vcall(base + LARGE_BLOCK_ALLOCATOR, 0x10, &args![block, size])
        .u32()
}

// Typed from 00d5f950
pub fn hk_free_list_allocator_print_statistics(e: &mut Engine, _this: Ptr, stream: u32) {
    e.call(OSTREAM_PRINTF, &args![stream, PRINT_STATISTICS_FORMAT]);
}

// Typed from 00d5f970
pub fn hk_free_list_allocator_block_alloc(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), size);
        e.vcall(this.addr(), 0xc, &args![slot]).u32()
    })
}

// Typed from 00d5f980
pub fn hk_free_list_allocator_block_free(e: &mut Engine, this: Ptr, block: u32, size: u32) {
    let base = this.addr();
    if block == 0 {
        return;
    }
    let section = base + 4;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    if (size as i32) <= 0x280 {
        let list = e.mem.u32(size_table_entry(base, size));
        let count = e.mem.u32(list + 0x28);
        e.mem.set_u32(list + 0x28, count.wrapping_add(1));
        let head = e.mem.u32(list);
        e.mem.set_u32(block, head);
        let grown = e.mem.u32(list + 0x28).wrapping_sub(count);
        let bytes = grown.wrapping_mul(e.mem.u32(list + 4));
        e.mem.set_u32(list, block);
        let freed = e.mem.u32(base + 0x1c).wrapping_add(bytes);
        e.mem.set_u32(base + 0x1c, freed);
    } else {
        e.vcall(base + LARGE_BLOCK_ALLOCATOR, 8, &args![block]);
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}

// Typed from 00d5f9f0
pub fn hk_free_list_allocator_block_free_batch(
    e: &mut Engine,
    this: Ptr,
    blocks: u32,
    count: i32,
    size: u32,
) {
    let base = this.addr();
    let section = base + 4;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    if (size as i32) <= 0x280 {
        let list = e.mem.u32(size_table_entry(base, size));
        let before = e.mem.u32(list + 0x28);
        let mut head = e.mem.u32(list);
        e.mem
            .set_u32(list + 0x28, before.wrapping_add(count as u32));
        let mut remaining = count.wrapping_sub(1);
        let mut cursor = blocks;
        while remaining >= 0 {
            let block = e.mem.u32(cursor);
            cursor = cursor.wrapping_add(4);
            if block != 0 {
                e.mem.set_u32(block, head);
                head = block;
            } else {
                let taken = e.mem.u32(list + 0x28).wrapping_sub(1);
                e.mem.set_u32(list + 0x28, taken);
            }
            remaining = remaining.wrapping_sub(1);
        }
        let grown = e.mem.u32(list + 0x28).wrapping_sub(before);
        let bytes = grown.wrapping_mul(e.mem.u32(list + 4));
        e.mem.set_u32(list, head);
        let freed = e.mem.u32(base + 0x1c).wrapping_add(bytes);
        e.mem.set_u32(base + 0x1c, freed);
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        return;
    }
    let mut index = 0i32;
    if count > 0 {
        loop {
            let block = e
                .mem
                .u32(blocks.wrapping_add((index as u32).wrapping_mul(4)));
            if block != 0 {
                e.vcall(base + LARGE_BLOCK_ALLOCATOR, 8, &args![block]);
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}

// Typed from 00d5fbb0
pub fn hk_free_list_allocator_optimize(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let section = base + 4;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    if e.mem.i32(base + LIST_COUNT) > 0 {
        let mut slot = base + LIST_OF_LISTS;
        let mut index = 0i32;
        loop {
            let list = e.mem.u32(slot);
            let before = e.mem.u32(list + 0x28);
            if typed_call!(
                FAMILY,
                0x00dd_7680,
                crate::havok::sdk::hkfreelist::hk_free_list_find_garbage(e, Ptr::new(list))
            ) as i32
                > 0
            {
                let word = e.mem.u32(list + 0x14);
                typed_call!(FAMILY,0x00dd_7380, crate::havok::object_ops::hkfreelist::the_small_block_release_frees_spare_blocks_up_to_the_limit(e, Ptr::new(list), word - word / 10));
            }
            add_freed_bytes(e, base, list, before);
            index += 1;
            slot += 4;
            if index >= e.mem.i32(base + LIST_COUNT) {
                break;
            }
        }
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}

// Typed from 00d5fc30
pub fn hk_free_list_allocator_release_unused_pages_to_system_memory(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    e.vcall(this.addr(), 0x40, &args![]).u32()
}

// Typed from 00d5fca0
pub fn hk_free_list_allocator_buf_alloc(e: &mut Engine, this: Ptr, size: Ptr) -> u32 {
    let base = this.addr();
    let requested = e.mem.u32(size.addr());
    let section = base + 4;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let block = if (requested as i32) <= 0x280 {
        let list = e.mem.u32(size_table_entry(base, requested));
        let mut taken = e.mem.u32(list);
        let count = e.mem.u32(list + 0x28);
        if taken != 0 {
            e.mem.set_u32(list + 0x28, count.wrapping_sub(1));
            let next = e.mem.u32(taken);
            e.mem.set_u32(list, next);
        } else {
            taken = e.mem.u32(list + 0x20);
            if taken >= e.mem.u32(list + 0x24) {
                taken = e.call(FREE_LIST_ADD_SPACE, &args![list]).u32();
            } else {
                let next = e.mem.u32(list + 4).wrapping_add(taken);
                e.mem.set_u32(list + 0x28, count.wrapping_sub(1));
                e.mem.set_u32(list + 0x20, next);
            }
        }
        add_freed_bytes(e, base, list, count);
        let rounded = e.mem.u32(list + 4);
        e.mem.set_u32(size.addr(), rounded);
        taken
    } else {
        e.vcall(base + LARGE_BLOCK_ALLOCATOR, 4, &args![requested])
            .u32()
    };
    note_memory_in_use(e, base);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    block
}

// Typed from 00d5fd70
pub fn hk_free_list_allocator_block_alloc_batch(
    e: &mut Engine,
    this: Ptr,
    blocks: u32,
    count: i32,
    size: u32,
) {
    let base = this.addr();
    let section = base + 4;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    if (size as i32) <= 0x280 {
        let list = e.mem.u32(size_table_entry(base, size));
        let before = e.mem.u32(list + 0x28);
        let mut head = e.mem.u32(list);
        let end = blocks.wrapping_add((count as u32).wrapping_mul(4));
        let mut cursor = blocks;
        while cursor < end && head != 0 {
            e.mem.set_u32(cursor, head);
            head = e.mem.u32(head);
            cursor = cursor.wrapping_add(4);
        }
        e.mem.set_u32(list, head);
        let taken = (cursor.wrapping_sub(blocks) as i32) >> 2;
        let left = e.mem.u32(list + 0x28).wrapping_sub(taken as u32);
        e.mem.set_u32(list + 0x28, left);
        while cursor < end {
            let chunk_start = cursor;
            if e.mem.u32(list + 0x20) >= e.mem.u32(list + 0x24) {
                let added = e.call(FREE_LIST_ADD_SPACE, &args![list]).u32();
                e.mem.set_u32(cursor, added);
                cursor = cursor.wrapping_add(4);
            } else {
                while cursor < end {
                    let space = e.mem.u32(list + 0x20);
                    e.mem.set_u32(cursor, space);
                    let step = e.mem.u32(list + 4);
                    let moved = e.mem.u32(list + 0x20).wrapping_add(step);
                    e.mem.set_u32(list + 0x20, moved);
                    cursor = cursor.wrapping_add(4);
                    if e.mem.u32(list + 0x20) >= e.mem.u32(list + 0x24) {
                        break;
                    }
                }
                let taken = (cursor.wrapping_sub(chunk_start) as i32) >> 2;
                let left = e.mem.u32(list + 0x28).wrapping_sub(taken as u32);
                e.mem.set_u32(list + 0x28, left);
            }
        }
        add_freed_bytes(e, base, list, before);
    } else {
        let mut index = 0i32;
        if count > 0 {
            loop {
                let block = e.vcall(base + LARGE_BLOCK_ALLOCATOR, 4, &args![size]).u32();
                e.mem
                    .set_u32(blocks.wrapping_add((index as u32).wrapping_mul(4)), block);
                index += 1;
                if index >= count {
                    break;
                }
            }
        }
    }
    note_memory_in_use(e, base);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}

// Typed from 00d600c0
pub fn hk_free_list_allocator_walk_memory(
    e: &mut Engine,
    this: Ptr,
    callback: u32,
    user: u32,
) -> u32 {
    let base = this.addr();
    let count = e.mem.i32(base + LIST_COUNT);
    let mut total = 0u32;
    if count > 0 {
        let mut slot = base + LIST_OF_LISTS;
        let mut left = count as u32;
        loop {
            let list = e.mem.u32(slot);
            let second = chain_length(e, e.mem.u32(list + 0x10));
            let first = chain_length(e, e.mem.u32(list + 0xc));
            total = total.wrapping_add(first.wrapping_add(second));
            slot += 4;
            left = left.wrapping_sub(1);
            if left == 0 {
                break;
            }
        }
    }
    let parent = e.mem.u32(base + 0x24);
    let bytes = total.wrapping_mul(4);
    let array = e.vcall(parent, 0x24, &args![bytes]).u32();
    if array == 0 {
        return array.wrapping_add(1);
    }
    if e.mem.i32(base + LIST_COUNT) > 0 {
        let mut slot = base + LIST_OF_LISTS;
        let mut index = 0i32;
        let mut out = array;
        loop {
            let list = e.mem.u32(slot);
            let second = chain_length(e, e.mem.u32(list + 0x10));
            let first = chain_length(e, e.mem.u32(list + 0xc));
            let length = first.wrapping_add(second);
            typed_call!(
                FAMILY,
                0x00dd_7480,
                crate::havok::sdk::hkfreelist::hk_free_list_get_blocks(
                    e,
                    Ptr::new(list),
                    Ptr::new(out),
                    length
                )
            );
            index += 1;
            slot += 4;
            out = out.wrapping_add(length.wrapping_mul(4));
            if index >= e.mem.i32(base + LIST_COUNT) {
                break;
            }
        }
    }
    if (total as i32) > 1 {
        e.call(
            SORT_BLOCKS,
            &args![array, 0u32, total.wrapping_sub(1), COMPARE_BLOCKS],
        );
    }
    e.with_stack(0xc, |e, iterator| {
        typed_call!(FAMILY,0x00dd_8b20, crate::havok::sdk::hklargeblockallocator::the_heap_walk_visits_every_chunk_and_the_statistics_add_up(e, Ptr::new(base + LARGE_BLOCK_ALLOCATOR), iterator));
        let mut cursor = array;
        let mut block = e.mem.u32(iterator.addr());
        if block != 0 {
            e.with_stack(4, |e, has_next| loop {
                let payload = block.wrapping_add(0x10);
                if payload == e.mem.u32(cursor) {
                    cursor = cursor.wrapping_add(4);
                } else {
                    let header = e.mem.u32(block + 4);
                    let flag = (header >> 1) & 1;
                    let flag_word = (callback & 0xffff_ff00) | flag;
                    e.call(
                        callback,
                        &args![payload, header & 0xffff_fffc, flag_word, 0u32, user],
                    );
                }
                e.call(
                    LARGE_BLOCK_NEXT_BLOCK,
                    &args![base + LARGE_BLOCK_ALLOCATOR, has_next, iterator],
                );
                block = e.mem.u32(iterator.addr());
                if block == 0 {
                    break;
                }
            });
        }
    });
    let parent = e.mem.u32(base + 0x24);
    e.vcall(parent, 0x28, &args![array, bytes]);
    if e.mem.i32(base + LIST_COUNT) > 0 {
        let mut slot = base + LIST_OF_LISTS;
        let mut index = 0u32;
        loop {
            let list = e.mem.u32(slot);
            index += 1;
            e.call(FREE_LIST_WALK_MEMORY, &args![list, callback, index, user]);
            slot += 4;
            if (index as i32) >= e.mem.i32(base + LIST_COUNT) {
                break;
            }
        }
    }
    0
}
