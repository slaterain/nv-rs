use engine_core::prelude::*;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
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
fn count_allocation(e: &mut Engine, base: u32) {
    let used = e.mem.u32(base + 0xc).wrapping_sub(e.mem.u32(base + 4));
    let live = e.mem.u32(base + 0x10);
    e.mem.set_u32(base + 0x10, live.wrapping_add(1));
    if used > e.mem.u32(base + 0x14) {
        e.mem.set_u32(base + 0x14, used);
    }
}
// Typed from 00d5e9b0
pub fn hk_solver_allocator_buf_alloc(e: &mut Engine, this: Ptr, size_ptr: u32) -> u32 {
    let base = this.addr();
    let section = base + 0x124;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let flags = e.mem.u32(base + 0x20);
    let list_count = e.mem.i32(base + 0x1c);
    let live = e.mem.i32(base + 0x10);
    let wanted = e.mem.i32(size_ptr);
    let room = ((flags & CAPACITY_MASK) as i32)
        .wrapping_add((flags & CAPACITY_MASK) as i32)
        .wrapping_sub(list_count);
    if live.wrapping_add(1) >= room {
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        return 0;
    }
    let mut best: i32 = -1;
    let mut best_size: i32 = 0x7ff_ffff;
    let mut index = list_count.wrapping_sub(1);
    let list = e.mem.u32(base + 0x18);
    if index >= 0 {
        let mut at = list
            .wrapping_add((index as u32).wrapping_mul(8))
            .wrapping_add(4);
        loop {
            let entry_size = e.mem.i32(at);
            if (wanted..best_size).contains(&entry_size) {
                best_size = entry_size;
                best = index;
            }
            at = at.wrapping_sub(8);
            index = index.wrapping_sub(1);
            if index < 0 {
                break;
            }
        }
    }
    if best >= 0 {
        let entry = (best as u32).wrapping_mul(8);
        let block = e.mem.u32(entry.wrapping_add(list));
        if best_size.wrapping_mul(2) > wanted.wrapping_mul(3) && wanted > 0x400 {
            let at = entry.wrapping_add(list);
            let remaining = e.mem.i32(at + 4).wrapping_sub(wanted);
            e.mem.set_i32(at + 4, remaining);
            e.mem.set_u32(at, block.wrapping_add(wanted as u32));
        } else {
            let granted = e.mem.u32(entry.wrapping_add(list) + 4);
            e.mem.set_u32(size_ptr, granted);
            let count = e.mem.i32(base + 0x1c).wrapping_sub(1);
            e.mem.set_i32(base + 0x1c, count);
            let moved = count.wrapping_sub(best).wrapping_mul(8);
            let list = e.mem.u32(base + 0x18);
            close_gap(e, entry.wrapping_add(list), moved);
        }
        count_allocation(e, base);
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        return block;
    }
    let top = e.mem.u32(base + 0xc);
    let remaining = e.mem.i32(base + 8).wrapping_sub(top as i32);
    if remaining < wanted {
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        return 0;
    }
    e.mem.set_u32(base + 0xc, top.wrapping_add(wanted as u32));
    e.mem.set_i32(size_ptr, wanted);
    count_allocation(e, base);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    top
}
