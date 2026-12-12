use engine_core::prelude::*;

// Typed from 00d9fcf0
pub fn hk_radix_sort_sort16(e: &mut Engine, data: Ptr, count: i32, scratch: Ptr) {
    let (data, scratch) = (data.addr(), scratch.addr());
    let mut low_counts = [0u32; 256];
    let mut high_counts = [0u32; 256];
    let groups = if count > 0 {
        ((count as u32 - 1) >> 2) + 1
    } else {
        0
    };
    for group in 0..groups {
        for word in 0..4u32 {
            let at = data.wrapping_add(16 * group + 4 * word);
            let low = e.mem.u8(at);
            low_counts[usize::from(low)] = low_counts[usize::from(low)].wrapping_add(1);
            let high = e.mem.u8(at + 1);
            high_counts[usize::from(high)] = high_counts[usize::from(high)].wrapping_add(1);
        }
    }
    // The destinations: 4 bytes for each word counted before.
    let mut low_next = [0u32; 256];
    let mut high_next = [0u32; 256];
    low_next[0] = scratch;
    high_next[0] = data;
    for index in 0..255 {
        low_next[index + 1] = low_next[index].wrapping_add(low_counts[index].wrapping_mul(4));
        high_next[index + 1] = high_next[index].wrapping_add(high_counts[index].wrapping_mul(4));
    }
    for group in 0..groups {
        for word in 0..4u32 {
            let at = data.wrapping_add(16 * group + 4 * word);
            let key = usize::from(e.mem.u8(at));
            let moved = e.mem.u32(at);
            let destination = low_next[key];
            e.mem.set_u32(destination, moved);
            low_next[key] = destination.wrapping_add(4);
        }
    }
    for group in 0..groups {
        for word in 0..4u32 {
            let at = scratch.wrapping_add(16 * group + 4 * word);
            let moved = e.mem.u32(at);
            let key = usize::from(e.mem.u8(at + 1));
            let destination = high_next[key];
            e.mem.set_u32(destination, moved);
            high_next[key] = destination.wrapping_add(4);
        }
    }
}
