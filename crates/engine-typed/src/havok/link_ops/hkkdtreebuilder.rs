use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn copy_entries(e: &mut Engine, from: u32, to: u32, entries: u32) {
    let dwords = (entries & 0x0fff_ffff).wrapping_mul(4);
    for dword in 0..dwords {
        let value = e.mem.u32(from.wrapping_add(4 * dword));
        e.mem.set_u32(to.wrapping_add(4 * dword), value);
    }
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
// Typed from 00df3250
pub fn the_leading_zero_trick_counts_sixteen_bit_zeros(_e: &mut Engine, value: u32) -> u32 {
    let step = |edx: u32, bound: i32, mask: u32| -> (u32, u32) {
        let shifted = ((((edx & 0xffff) as i32).wrapping_sub(bound)) >> 16) as u32 & mask;
        (edx << shifted, shifted)
    };
    let (edx, mut total) = step(value, 0x100, 8);
    let (edx, add_lanes) = step(edx, 0x1000, 4);
    total += add_lanes;
    let (edx, add_lanes) = step(edx, 0x4000, 2);
    total += add_lanes;
    let top = (edx & 0xffff) >> 14;
    let both = !((top as i32) >> 1) as u32 & top;
    total.wrapping_sub(both).wrapping_add(2)
}

// Typed from 00df33b0
pub fn entries_are_split_at_the_mean_of_their_middles(
    e: &mut Engine,
    tree: u32,
    start: i32,
    end: i32,
    split: u32,
    buffers: u32,
    bounds: u32,
) -> u32 {
    let first = e.mem.u32(tree);
    let second = e.mem.u32(tree + 4);
    let start_bytes = (start as u32) << 4;
    let entries = first.wrapping_add(start_bytes);
    let word = |e: &Engine, at: u32| u32::from(e.mem.u16(at));
    let range_x = e.mem.u16(bounds + 8).wrapping_sub(e.mem.u16(bounds));
    let range_y = e.mem.u16(bounds + 0xa).wrapping_sub(e.mem.u16(bounds + 2));
    let range_z = e.mem.u16(bounds + 0xc).wrapping_sub(e.mem.u16(bounds + 4));
    let axis: u32 = if range_x > range_y {
        if range_z < range_x {
            0
        } else {
            2
        }
    } else if range_z < range_y {
        1
    } else {
        2
    };
    let count = end.wrapping_sub(start);
    let low = |e: &Engine, entry: u32| word(e, entry + 2 * axis);
    let high = |e: &Engine, entry: u32| word(e, entry + 2 * axis + 8);
    let mut sum_even = 0i32;
    let mut sum_odd = 0i32;
    let mut handled = 0i32;
    let mut cursor = entries;
    if count >= 2 {
        let pairs = (((count - 2) as u32) >> 1) + 1;
        handled = (pairs * 2) as i32;
        for _ in 0..pairs {
            let middle = ((low(e, cursor) + high(e, cursor)) as i32) >> 1;
            sum_even = sum_even.wrapping_add(middle);
            let middle = ((low(e, cursor + 0x10) + high(e, cursor + 0x10)) as i32) >> 1;
            sum_odd = sum_odd.wrapping_add(middle);
            cursor = cursor.wrapping_add(0x20);
        }
    }
    let mut last_middle = 0i32;
    if handled < count {
        last_middle = ((high(e, cursor) + low(e, cursor)) as i32) >> 1;
    }
    let total = sum_odd.wrapping_add(sum_even).wrapping_add(last_middle);
    let pivot = total / count;
    let (mut low_even, mut high_even, mut low_odd, mut high_odd) = (0i32, 0i32, 0i32, 0i32);
    let mut cursor = entries;
    if count >= 2 {
        let pairs = (((count - 2) as u32) >> 1) + 1;
        for _ in 0..pairs {
            low_even += i32::from(low(e, cursor) as i32 <= pivot);
            high_even += i32::from(high(e, cursor) as i32 >= pivot);
            low_odd += i32::from(low(e, cursor + 0x10) as i32 <= pivot);
            high_odd += i32::from(high(e, cursor + 0x10) as i32 >= pivot);
            cursor = cursor.wrapping_add(0x20);
        }
    }
    let (mut low_last, mut high_last) = (0i32, 0i32);
    if handled < count {
        low_last = i32::from(low(e, cursor) as i32 <= pivot);
        high_last = i32::from(high(e, cursor) as i32 >= pivot);
    }
    let total_high = high_last + (high_odd + high_even);
    let total_low = low_last + (low_odd + low_even);
    let degenerate = total_low == 0 || total_high == 0;
    if total_low == total_high && total_low == count {
        return 1;
    }
    let mut destination = second.wrapping_add(start_bytes);
    let mut low_maximum = word(e, bounds + 2 * axis);
    let mut high_minimum = word(e, bounds + 2 * axis + 8);
    let boundary: i32;
    let mut source = entries;
    if degenerate {
        let half = count >> 1;
        boundary = start.wrapping_add(half);
        let mut copied = 0i32;
        if half > 0 {
            copy_entries(e, source, destination, half as u32);
            destination = destination.wrapping_add((half as u32) << 4);
            for _ in 0..half {
                let maximum = high(e, source);
                if (u16::from_le_bytes([
                    low_maximum.to_le_bytes()[0],
                    low_maximum.to_le_bytes()[1],
                ])) <= u16::from_le_bytes([maximum.to_le_bytes()[0], maximum.to_le_bytes()[1]])
                {
                    low_maximum = maximum;
                }
                source = source.wrapping_add(0x10);
            }
            copied = half;
        }
        if copied < count {
            let remaining = count - copied;
            copy_entries(e, source, destination, remaining as u32);
            let mut cursor = source;
            for _ in 0..remaining {
                let minimum = low(e, cursor);
                if (u16::from_le_bytes([
                    high_minimum.to_le_bytes()[0],
                    high_minimum.to_le_bytes()[1],
                ])) >= u16::from_le_bytes([minimum.to_le_bytes()[0], minimum.to_le_bytes()[1]])
                {
                    high_minimum = minimum;
                }
                cursor = cursor.wrapping_add(0x10);
            }
        }
    } else if total_low < total_high {
        boundary = start.wrapping_add(total_low);
        let mut right = second.wrapping_add((boundary as u32) << 4);
        for _ in 0..count.max(0) {
            let minimum = low(e, source);
            let maximum = high(e, source);
            let entry = load_vec4(e, source);
            if minimum as i32 > pivot {
                store_vec4(e, right, entry);
                right = right.wrapping_add(0x10);
                if (u16::from_le_bytes([
                    high_minimum.to_le_bytes()[0],
                    high_minimum.to_le_bytes()[1],
                ])) >= u16::from_le_bytes([minimum.to_le_bytes()[0], minimum.to_le_bytes()[1]])
                {
                    high_minimum = minimum;
                }
            } else {
                store_vec4(e, destination, entry);
                destination = destination.wrapping_add(0x10);
                if (u16::from_le_bytes([
                    low_maximum.to_le_bytes()[0],
                    low_maximum.to_le_bytes()[1],
                ])) <= u16::from_le_bytes([maximum.to_le_bytes()[0], maximum.to_le_bytes()[1]])
                {
                    low_maximum = maximum;
                }
            }
            source = source.wrapping_add(0x10);
        }
    } else {
        boundary = count.wrapping_sub(total_high).wrapping_add(start);
        let mut right = second.wrapping_add((boundary as u32) << 4);
        for _ in 0..count.max(0) {
            let minimum = low(e, source);
            let maximum = high(e, source);
            let entry = load_vec4(e, source);
            if (maximum as i32) < pivot {
                store_vec4(e, destination, entry);
                destination = destination.wrapping_add(0x10);
                if (u16::from_le_bytes([
                    low_maximum.to_le_bytes()[0],
                    low_maximum.to_le_bytes()[1],
                ])) <= u16::from_le_bytes([maximum.to_le_bytes()[0], maximum.to_le_bytes()[1]])
                {
                    low_maximum = maximum;
                }
            } else {
                store_vec4(e, right, entry);
                right = right.wrapping_add(0x10);
                if (u16::from_le_bytes([
                    high_minimum.to_le_bytes()[0],
                    high_minimum.to_le_bytes()[1],
                ])) >= u16::from_le_bytes([minimum.to_le_bytes()[0], minimum.to_le_bytes()[1]])
                {
                    high_minimum = minimum;
                }
            }
            source = source.wrapping_add(0x10);
        }
    }
    e.mem.set_u16(
        split + 8,
        u16::from_le_bytes([high_minimum.to_le_bytes()[0], high_minimum.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        split + 0xa,
        u16::from_le_bytes([low_maximum.to_le_bytes()[0], low_maximum.to_le_bytes()[1]]),
    );
    e.mem.set_u32(split, axis);
    e.mem.set_i32(split + 4, boundary);
    e.mem.set_u32(buffers + 4, first);
    e.mem.set_u32(buffers, second);
    0
}
