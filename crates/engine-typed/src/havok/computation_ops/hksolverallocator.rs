use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
fn close_gap(e: &mut Engine, entry: u32, bytes: i32) {
    if bytes > 0 {
        let dwords = ((bytes - 1) as u32 >> 2) + 1;
        for i in 0..dwords {
            let value = e.mem.u32(entry.wrapping_add(8).wrapping_add(4 * i));
            e.mem.set_u32(entry.wrapping_add(4 * i), value);
        }
    }
}
// Typed from 00d5eb10
pub fn hk_solver_allocator_buf_free(e: &mut Engine, this: Ptr, block: u32, size: u32) {
    let base = this.addr();
    let section = base + 0x124;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let top = e.mem.u32(base + 0xc);
    let live = e.mem.u32(base + 0x10);
    e.mem.set_u32(base + 0x10, live.wrapping_add(0xffff_ffff));
    let block_end = block.wrapping_add(size);
    if block_end == top {
        e.mem.set_u32(base + 0xc, top.wrapping_sub(size));
        if e.mem.u32(base + 0x1c) != 0 {
            loop {
                let list = e.mem.u32(base + 0x18);
                let count = e.mem.u32(base + 0x1c);
                let last = list.wrapping_add(count.wrapping_mul(8)).wrapping_sub(8);
                let end = e.mem.u32(last + 4).wrapping_add(e.mem.u32(last));
                if end != block {
                    break;
                }
                let list = e.mem.u32(base + 0x18);
                let count = e.mem.u32(base + 0x1c);
                let address = e
                    .mem
                    .u32(list.wrapping_add(count.wrapping_mul(8)).wrapping_sub(8));
                e.mem.set_u32(base + 0xc, address);
                let count = e.mem.u32(base + 0x1c).wrapping_add(0xffff_ffff);
                e.mem.set_u32(base + 0x1c, count);
                if count == 0 {
                    break;
                }
            }
        }
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        return;
    }
    let count = e.mem.i32(base + 0x1c);
    if count == 0 {
        let list = e.mem.u32(base + 0x18);
        e.mem.set_u32(base + 0x1c, 1);
        e.mem.set_u32(list, block);
        e.mem.set_u32(list + 4, size);
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        return;
    }
    // `last_index` is also kept (in the stack slot of `size`) for the later comparisons.
    let last_index = count.wrapping_sub(1);
    let mut index = last_index;
    let mut found_previous = false;
    if index >= 0 {
        let list = e.mem.u32(base + 0x18);
        let mut entry = list.wrapping_add((index as u32).wrapping_mul(8));
        loop {
            if e.mem.u32(entry) < block {
                found_previous = true;
                break;
            }
            index = index.wrapping_sub(1);
            entry = entry.wrapping_sub(8);
            if index < 0 {
                break;
            }
        }
        if found_previous {
            let slot = list.wrapping_add((index as u32).wrapping_mul(8));
            let previous_size = e.mem.u32(slot + 4);
            let previous_end = e.mem.u32(slot).wrapping_add(previous_size);
            if previous_end == block {
                let merged = previous_size.wrapping_add(size);
                e.mem.set_u32(slot + 4, merged);
                let last = e.mem.i32(base + 0x1c).wrapping_sub(1);
                if index < last {
                    let list = e.mem.u32(base + 0x18);
                    let next = list.wrapping_add((index as u32).wrapping_mul(8));
                    if block_end == e.mem.u32(next + 8) {
                        let total = e.mem.u32(next + 0xc).wrapping_add(merged);
                        e.mem.set_u32(slot + 4, total);
                        let count = e.mem.i32(base + 0x1c).wrapping_sub(1);
                        e.mem.set_i32(base + 0x1c, count);
                        let list = e.mem.u32(base + 0x18);
                        let first_moved = index.wrapping_add(1);
                        let moved = count.wrapping_sub(first_moved).wrapping_mul(8);
                        let entry = list.wrapping_add((first_moved as u32).wrapping_mul(8));
                        close_gap(e, entry, moved);
                    }
                }
                e.call(LEAVE_CRITICAL_SECTION, &args![section]);
                return;
            }
        }
    }
    // Not next to an earlier block. `index` is the entry below the block (-1 when none).
    if index < last_index {
        let list = e.mem.u32(base + 0x18);
        let next = list
            .wrapping_add((index as u32).wrapping_mul(8))
            .wrapping_add(8);
        if e.mem.u32(next) == block_end {
            let next_size = e.mem.u32(next + 4);
            e.mem.set_u32(next + 4, next_size.wrapping_add(size));
            e.mem.set_u32(next, block);
            e.call(LEAVE_CRITICAL_SECTION, &args![section]);
            return;
        }
    }
    // The exe's frame (`SUB ESP,0x8`, four pushes): 0x18 bytes, the inserted pair at +0x10
    // (00d5ec96).
    e.with_stack(0x18, |e, frame| {
        let pair = frame.addr() + 0x10;
        e.mem.set_u32(pair, block);
        e.mem.set_u32(pair + 4, size);
        typed_call!(FAMILY,0x00d5_eda0, crate::havok::dispatch_ops::hksolverallocator::the_single_insert_passes_one_entry_to_the_insert_function(e, Ptr::<()>::new(base + 0x18), 0, index.wrapping_add(1) as u32, pair));
    });
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}
