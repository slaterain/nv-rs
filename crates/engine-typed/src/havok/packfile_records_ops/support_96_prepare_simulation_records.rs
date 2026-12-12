use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn router_allocate(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 4, &args![size]).u32()
}
// Typed from 00d94ec0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn prepare_simulation_records(
    e: &mut Engine,
    eax: u32,
    a0: u32,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
    a8: u32,
    a9: u32,
    a10: u32,
    a11: u32,
    a12: u8,
    a13: u8,
    a14: u32,
) {
    let original_a7 = e.mem.u32(a7);
    let original_a6 = e.mem.u32(a6);
    let block = router_allocate(e, 0x1000);
    if block != 0 {
        e.mem.set_u32(block + 0x14, 0);
        e.mem.set_u32(block + 0x10, 0);
        e.mem.set_u32(block, 0);
    }
    let tail = e.mem.u32(a2);
    if tail == 0 {
        if a12 == 0 {
            e.mem.set_u32(eax, block);
            e.mem.set_u32(eax + 4, 0);
        }
    } else {
        e.mem.set_u32(tail, block);
        let last = e.mem.u32(a2);
        let current = e.mem.u32(a6);
        e.mem.set_u32(last + 0x10, current);
    }
    let count_word = e.mem.u32(eax + 4).wrapping_add(1);
    e.mem.set_u32(eax + 4, count_word);
    e.mem.set_u32(block + 4, a0);
    let entry_count = e.mem.u32(a8 + 4);
    e.mem.set_u32(block + 0x14, entry_count);
    let word = e.mem.u32(a0 + 0x30);
    e.mem.set_u32(block + 8, word);
    e.mem.set_u32(block + 0xc, original_a6);
    let count = e.mem.u32(a8 + 4);
    if (count as i32) > 0 {
        let mut record = block + 0x1c;
        let mut index = 0u32;
        loop {
            let data = e.mem.u32(a8);
            let pair = data.wrapping_add(index.wrapping_mul(8));
            let q = e.mem.u32(pair);
            if e.mem.u8(q + 0x12) & 0xb != 0 {
                let appended = e.mem.u32(a14 + 4);
                e.mem.set_u32(a14 + 4, appended.wrapping_add(1));
                let slot = (appended << 4).wrapping_add(e.mem.u32(a14));
                let first = e.mem.u32(pair);
                e.mem.set_u32(slot, first);
                let second = e.mem.u32(pair + 4);
                e.mem.set_u32(slot + 4, second);
                e.mem.set_u32(slot + 8, record.wrapping_sub(4));
            }
            let word = e.mem.u32(q + 0xc);
            e.mem.set_u32(record.wrapping_sub(4), word);
            let half = e.mem.u16(q + 0x10);
            e.mem.set_u16(record + 0x10, half);
            let word = e.mem.u32(q);
            e.mem.set_u32(record, word);
            let word = e.mem.u32(q + 0x1c);
            e.mem.set_u32(record + 4, word);
            let half = e.mem.u16(q + 0x20);
            e.mem.set_u16(record + 0x12, half);
            let second_half = e.mem.u16(pair + 6);
            let first_half = e.mem.u16(pair + 4).wrapping_add(1);
            e.mem.set_u16(record + 0x14, first_half);
            e.mem.set_u16(record + 0x16, second_half.wrapping_add(1));
            let word = e.mem.u32(q + 4).wrapping_add(0xf0);
            e.mem.set_u32(record + 8, word);
            let word = e.mem.u32(q + 8).wrapping_add(0xf0);
            e.mem.set_u32(record + 0xc, word);
            let grow = u32::from(e.mem.u16(q + 0x14));
            let total = e.mem.u32(a6).wrapping_add(grow);
            e.mem.set_u32(a6, total);
            let grow = u32::from(e.mem.u16(q + 0x18)).wrapping_mul(4);
            let total = e.mem.u32(a7).wrapping_add(grow);
            e.mem.set_u32(a7, total);
            index = index.wrapping_add(1);
            record = record.wrapping_add(0x1c);
            if (index as i32) >= (count as i32) {
                break;
            }
        }
    }
    e.mem.set_u32(a8 + 4, 0);
    let total = e.mem.u32(a6).wrapping_add(0x10);
    e.mem.set_u32(a6, total);
    let word = e.mem.u32(a6);
    e.mem.set_u32(block + 0x10, word);
    let rounded = e.mem.u32(a7).wrapping_add(0xf) & 0xffff_fff0;
    e.mem.set_u32(a7, rounded);
    e.mem.set_u32(a2, block);
    if a13 == 0 {
        return;
    }

    let node = router_allocate(e, 0x30);
    if node != 0 {
        e.mem.set_u32(node, 0);
        e.mem.set_u8(node + 0x1c, 0);
        e.mem.set_u16(node + 0x1e, 0);
        e.mem.set_u32(node + 0x20, 0);
    }
    let previous = e.mem.u32(a3);
    if previous != 0 {
        e.mem.set_u32(previous, node);
    }
    if a10 != e.mem.u32(a9) {
        if a10 == 0 {
            e.mem.set_u32(a1, node);
        }
        e.mem.set_u32(a9, a10);
        if e.mem.u32(a3) == 0 {
            // The chain walk is skipped.
        } else {
            let mut chain = e.mem.u32(a4);
            let stamp = u32::from(e.mem.u16(e.mem.u32(a11)));
            if chain != 0 && chain != e.mem.u32(a5) {
                loop {
                    e.mem.set_u16(
                        chain + 0x1e,
                        u16::from_le_bytes([stamp.to_le_bytes()[0], stamp.to_le_bytes()[1]]),
                    );
                    let link = e.mem.u32(a5);
                    e.mem.set_u32(chain + 0x20, link);
                    chain = e.mem.u32(chain);
                    if chain == 0 || chain == e.mem.u32(a5) {
                        break;
                    }
                }
            }
            let owner = e.mem.u32(a3);
            e.mem.set_u8(owner + 0x1c, 1);
            let owner = e.mem.u32(a3);
            e.mem.set_u32(a11, owner.wrapping_add(0x1e));
        }
        let shared = e.mem.u32(a5);
        e.mem.set_u32(a4, shared);
        e.mem.set_u32(a5, node);
    }
    let counter = e.mem.u32(a11);
    let value = e.mem.u16(counter).wrapping_add(1);
    e.mem.set_u16(counter, value);
    e.mem.set_u32(node + 4, a0);
    let word = e.mem.u32(a0 + 0x30);
    e.mem.set_u32(node + 8, word);
    e.mem.set_u32(node + 0xc, original_a6);
    e.mem.set_u32(node + 0x10, original_a7);
    let used = e.mem.u32(a6).wrapping_sub(original_a6);
    e.mem.set_u32(node + 0x14, used);
    let used_second = e.mem.u32(a7).wrapping_sub(original_a7);
    e.mem.set_u32(node + 0x18, used_second);
    e.mem.set_u32(a3, node);
}
