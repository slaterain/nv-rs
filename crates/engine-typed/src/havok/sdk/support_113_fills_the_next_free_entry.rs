use engine_core::prelude::*;

// Typed from 00e2b9b0
pub fn fills_the_next_free_entry(e: &mut Engine, chain: Ptr, candidate: Ptr, store: Ptr) {
    let (chain, candidate, store) = (chain.addr(), candidate.addr(), store.addr());
    let count = e.mem.i32(store + 0x14);
    let entry = if count < e.mem.i32(store + 0x10) {
        let entry = e.mem.u32(store + 0xc);
        e.mem.set_i32(store + 0x14, count.wrapping_add(1));
        e.mem.set_u32(store + 0xc, entry.wrapping_add(0x60));
        entry
    } else {
        let mut best = e.mem.u32(store + 8);
        if count > 1 {
            let mut other = best.wrapping_add(0x60);
            let mut remaining = count - 1;
            loop {
                let other_key = x87_load32(e.mem.u32(other + 0x10));
                let best_key = x87_load32(e.mem.u32(best + 0x10));
                if best_key < other_key {
                    best = other;
                }
                other = other.wrapping_add(0x60);
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
        let new_key = x87_load32(e.mem.u32(candidate + 0x10));
        let best_key = x87_load32(e.mem.u32(best + 0x10));
        if best_key.partial_cmp(&new_key) != Some(std::cmp::Ordering::Greater) {
            return;
        }
        best
    };
    let key = x87_quiet_bits(e.mem.u32(candidate + 0x10));
    e.mem.set_u32(entry + 0x10, key);
    for lane in 0..4 {
        let word = e.mem.u32(candidate + 4 * lane);
        e.mem.set_u32(entry + 4 * lane, word);
    }
    let word = e.mem.u32(candidate + 0x14);
    e.mem.set_u32(entry + 0x14, word);
    let override_pointer = e.mem.u32(store + 0x18);
    if override_pointer != 0 {
        e.mem.set_u32(entry + 0x50, override_pointer);
    } else {
        let mut last = chain;
        let mut link = e.mem.u32(chain + 0xc);
        if link != 0 {
            loop {
                last = link;
                link = e.mem.u32(last + 0xc);
                if link == 0 {
                    break;
                }
            }
        }
        e.mem.set_u32(entry + 0x50, last);
    }
    let mut length: u32 = 0;
    let mut link = e.mem.u32(chain + 0xc);
    if link != 0 {
        loop {
            link = e.mem.u32(link + 0xc);
            length += 1;
            if link == 0 {
                break;
            }
        }
    }
    e.mem.set_u32(entry + length * 4 + 0x20, 0xffff_ffff);
    let mut index = length as i32 - 1;
    if index >= 0 {
        let mut node = chain;
        let mut slot = entry
            .wrapping_add((index as u32).wrapping_mul(4))
            .wrapping_add(0x20);
        loop {
            let word = e.mem.u32(node + 4);
            e.mem.set_u32(slot, word);
            node = e.mem.u32(node + 0xc);
            index -= 1;
            slot = slot.wrapping_sub(4);
            if index < 0 {
                break;
            }
        }
    }
}
