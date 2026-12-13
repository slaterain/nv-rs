use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FALLBACK_MESSAGE: u32 = 0x010d_a240;
const REPORT_SINK: u32 = 0x0126_8360;
const SOURCE_FILE_NAME: u32 = 0x010d_a21c;
const WORST_COST: u32 = 0x0104_da48;
fn abs_difference(left: i32, right: i32) -> f32 {
    narrow(f64::from(left.wrapping_sub(right)).abs())
}
fn copy_entries(e: &mut Engine, from: u32, to: u32, entries: u32) {
    let dwords = (entries & 0x0fff_ffff).wrapping_mul(4);
    for dword in 0..dwords {
        let value = e.mem.u32(from.wrapping_add(4 * dword));
        e.mem.set_u32(to.wrapping_add(4 * dword), value);
    }
}
fn load_words(e: &Engine, at: u32) -> [u32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.u32(at + 4 * i))
}
fn store_words(e: &mut Engine, at: u32, words: [u32; 4]) {
    for (i, word) in words.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            word,
        );
    }
}
fn widen(value: f32) -> f64 {
    let bits = crate::havok::quiet_bits(value.to_bits());
    if f32::from_bits(bits).is_nan() {
        let sign = u64::from(bits >> 31) << 63;
        f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (u64::from(bits & 0x007f_ffff) << 29))
    } else {
        f64::from(value)
    }
}
fn narrow(value: f64) -> f32 {
    if value.is_nan() {
        let bits = value.to_bits();
        let sign = u32::from(bits >> 63 != 0) << 31;
        f32::from_bits(
            sign | 0x7f80_0000
                | 0x0040_0000
                | (u32::from_le_bytes((bits >> 29).to_le_bytes()[..4].try_into().unwrap())
                    & 0x007f_ffff),
        )
    } else {
        crate::native::to_float(value)
    }
}
const AREA_STEP: u32 = 0x0102_40b0;
const COST_FACTOR: u32 = 0x0105_559c;
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
type Vec4 = [f32; 4];
fn load_bits(e: &Engine, at: u32) -> [u32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.u32(at + 4 * i))
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
const AXIS_MASK_TABLE: u32 = 0x0126_8460;
const DEFAULT_MASK: u32 = 0x0126_84d0;
// Typed from 00df37b0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_kd_tree_builder_split_tree_building(
    e: &mut Engine,
    tree: u32,
    nodes: u32,
    capacity: i32,
    count: i32,
    ranges: u32,
    counts: u32,
    bounds: u32,
) {
    let first = e.mem.u32(tree);
    let mut minima = [[0i32; 4]; 64];
    let mut maxima = [[0i32; 4]; 64];
    let step: i32 = if count > 10000 {
        5
    } else if count > 1000 {
        4
    } else if count > 100 {
        3
    } else if count > 10 {
        2
    } else {
        1
    };
    if count > 0 {
        let mut cursor = first;
        let mut index = 0i32;
        loop {
            let dword0 = e.mem.u32(cursor);
            let dword1 = e.mem.u32(cursor + 4);
            let dword2 = e.mem.u32(cursor + 8);
            let maximum_z = u32::from(e.mem.u16(cursor + 0xc));
            index = index.wrapping_add(step);
            minima[((dword0 & 0xffff) >> 10) as usize][0] += 1;
            minima[((dword0 >> 16) >> 10) as usize][1] += 1;
            minima[((dword1 & 0xffff) >> 10) as usize][2] += 1;
            cursor = cursor.wrapping_add((step as u32) << 4);
            maxima[((dword2 & 0xffff) >> 10) as usize][0] += 1;
            maxima[((dword2 >> 16) >> 10) as usize][1] += 1;
            maxima[(maximum_z >> 10) as usize][2] += 1;
            if index >= count {
                break;
            }
        }
    }
    let sampled = count.wrapping_div(step);
    let largest = crate::havok::quiet(e.mem.f32(WORST_COST));
    let mut best_score = largest;
    // The best cut so far: the axis, `k1`, `p_left`, `p_right` and the four counts (the
    // exe starts the indices at -1).
    let mut best_axis = -1i32;
    let mut best_median = -1i32;
    let mut best_left_cut = -1i32;
    let mut best_right_cut = -1i32;
    let mut best_counts = [0i32; 4];
    for axis in 0..3usize {
        let mut left = minima[0][axis];
        let mut right = sampled.wrapping_sub(maxima[0][axis]);
        let mut best = largest;
        let (mut median_left, mut median_right, mut median) = (0i32, 0i32, 0usize);
        for bin in 1..62usize {
            left = left.wrapping_add(minima[bin][axis]);
            right = right.wrapping_sub(maxima[bin][axis]);
            let value = abs_difference(left, right);
            if value < best {
                best = value;
                median_left = left;
                median_right = right;
                median = bin;
            }
        }
        // The left part: bins 0 to `median - 1`, starting from the entries left of the median.
        let mut left = 0i32;
        let mut right = median_left;
        let mut best = largest;
        let (mut group0, mut group1, mut left_cut) = (0i32, 0i32, 0usize);
        for bin in 0..median {
            left = left.wrapping_add(minima[bin][axis]);
            right = right.wrapping_sub(maxima[bin][axis]);
            let value = abs_difference(left, right);
            if value < best {
                best = value;
                group0 = left;
                group1 = right;
                left_cut = bin;
            }
        }
        // The right part: bins `median + 1` to 62, starting from the entries right of it.
        let mut left = 0i32;
        let mut right = median_right;
        let mut best = largest;
        let (mut group2, mut group3, mut right_cut) = (0i32, 0i32, 0usize);
        for bin in median + 1..63 {
            left = left.wrapping_add(minima[bin][axis]);
            right = right.wrapping_sub(maxima[bin][axis]);
            let value = abs_difference(left, right);
            if value < best {
                best = value;
                group2 = left;
                group3 = right;
                right_cut = bin;
            }
        }
        let groups = [group0, group1, group2, group3];
        let mut score = 0.0f32;
        for i in 0..3usize {
            for j in i..4usize {
                let term = abs_difference(groups[i], groups[j]);
                score = narrow(widen(score) + widen(term));
            }
        }
        if score < best_score {
            best_score = score;
            best_left_cut = i32::try_from(left_cut).expect("index fits in a game word");
            best_median = i32::try_from(median).expect("index fits in a game word");
            best_right_cut = i32::try_from(right_cut).expect("index fits in a game word");
            best_axis = i32::try_from(axis).expect("index fits in a game word");
            best_counts = groups;
        }
    }
    let axis = best_axis as u32;
    let axis_offset = axis.wrapping_mul(2);
    let bounds_minimum = e.mem.u16(bounds.wrapping_add(axis_offset));
    let bounds_maximum = e.mem.u16(bounds.wrapping_add(axis_offset).wrapping_add(8));
    // The smallest minimum and the largest maximum of each group, and its count.
    let mut minimums = [bounds_maximum; 4];
    let mut maximums = [bounds_minimum; 4];
    let mut sizes = [0u32; 4];
    let pivot_left = ((best_left_cut as u32).wrapping_add(1) << 10) as i32;
    let pivot_median = ((best_median as u32).wrapping_add(1) << 10) as i32;
    let pivot_right = ((best_right_cut as u32).wrapping_add(1) << 10) as i32;
    let end = first.wrapping_add((count as u32) << 4);
    let mut fallback = best_counts.contains(&0);
    if !fallback {
        let mut cursor = first;
        while cursor < end {
            let minimum = e.mem.u16(cursor.wrapping_add(axis_offset));
            let maximum = e.mem.u16(cursor.wrapping_add(axis_offset).wrapping_add(8));
            let value = i32::from(minimum);
            let group = if value < pivot_left {
                0
            } else if value < pivot_median {
                1
            } else if value < pivot_right {
                2
            } else {
                3
            };
            sizes[group] += 1;
            if minimum <= minimums[group] {
                minimums[group] = minimum;
            }
            if maximum >= maximums[group] {
                maximums[group] = maximum;
            }
            cursor = cursor.wrapping_add(0x10);
        }
        if sizes.contains(&0) {
            fallback = true;
            minimums = [bounds_maximum; 4];
            maximums = [bounds_minimum; 4];
            sizes = [0; 4];
        }
    }
    let quarter = count.wrapping_add((count >> 31) & 3) >> 2;
    if fallback {
        if capacity < quarter.wrapping_mul(8).wrapping_add(8) {
            e.with_stack(0x40, |e, stream| {
                e.with_stack(0x200, |e, buffer| {
                    typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(stream.addr()), buffer.addr(), 0x200u32));
                    typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(stream.addr()), Ptr::new(FALLBACK_MESSAGE)));
                    let sink = e.global::<u32>(REPORT_SINK);
                    let answer = e.vcall(
                        sink,
                        0xc,
                        &args![
                            3u32,
                            0x5010_d60cu32,
                            buffer.addr(),
                            SOURCE_FILE_NAME,
                            0x198u32
                        ],
                    );
                    // A nonzero answer runs into an `INT3` (a debugger breakpoint).
                    let _breakpoint = answer.u32() != 0;
                    typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(stream.addr())));
                });
            });
        }
        let quarter_bytes = (quarter as u32) << 4;
        let ends = [
            first.wrapping_add(quarter_bytes),
            first.wrapping_add(quarter_bytes << 1),
            first.wrapping_add(quarter_bytes.wrapping_mul(3)),
            end,
        ];
        let mut cursor = first;
        for group in 0..4 {
            if cursor < ends[group] {
                let entries =
                    (ends[group].wrapping_sub(cursor).wrapping_sub(1) >> 4).wrapping_add(1);
                let mut word = cursor.wrapping_add(axis_offset).wrapping_add(8);
                let mut minimum = minimums[group];
                let mut maximum = maximums[group];
                sizes[group] = sizes[group].wrapping_add(entries);
                cursor = cursor.wrapping_add(entries << 4);
                for _ in 0..entries {
                    let low = e.mem.u16(word.wrapping_sub(8));
                    minimum = typed_call!(
                        FAMILY,
                        0x00cf_cb80,
                        crate::havok::scalar::smaller_word(e, minimum, low)
                    );
                    let high = e.mem.u16(word);
                    maximum = typed_call!(
                        FAMILY,
                        0x00d1_9d70,
                        crate::havok::scalar::larger_halfword(e, maximum, high)
                    );
                    word = word.wrapping_add(0x10);
                }
                minimums[group] = minimum;
                maximums[group] = maximum;
            }
        }
    }
    // The groups go to the second buffer one after the other.
    let second = e.mem.u32(tree + 4);
    let mut write = [
        second,
        second.wrapping_add(sizes[0] << 4),
        second.wrapping_add(sizes[0].wrapping_add(sizes[1]) << 4),
        second.wrapping_add(sizes[1].wrapping_add(sizes[2]).wrapping_add(sizes[0]) << 4),
    ];
    if !fallback {
        let mut cursor = first;
        while cursor < end {
            let value = i32::from(e.mem.u16(cursor.wrapping_add(axis_offset)));
            let group = if value < pivot_left {
                0
            } else if value < pivot_median {
                1
            } else if value < pivot_right {
                2
            } else {
                3
            };
            let entry = load_words(e, cursor);
            store_words(e, write[group], entry);
            write[group] = write[group].wrapping_add(0x10);
            cursor = cursor.wrapping_add(0x10);
        }
    } else {
        let quarter_bytes = (quarter as u32) << 4;
        let ends = [
            first.wrapping_add(quarter_bytes),
            first.wrapping_add(quarter_bytes << 1),
            first.wrapping_add(quarter_bytes.wrapping_mul(3)),
            end,
        ];
        let mut cursor = first;
        for group in 0..4 {
            if cursor < ends[group] {
                let entries =
                    (ends[group].wrapping_sub(cursor).wrapping_sub(1) >> 4).wrapping_add(1);
                copy_entries(e, cursor, write[group], entries);
                cursor = cursor.wrapping_add(entries << 4);
            }
        }
    }
    // The top of the tree: the node 0 and the nodes 2 and 3 below it.
    let left_maximum = if maximums[1] > maximums[0] {
        maximums[1]
    } else {
        maximums[0]
    };
    let right_minimum = if minimums[2] < minimums[3] {
        minimums[2]
    } else {
        minimums[3]
    };
    e.mem.set_u32(
        nodes + 4,
        (u32::from(left_maximum) << 16) | u32::from(right_minimum),
    );
    let head = axis & 3;
    e.mem.set_u32(nodes, head | 0x8000_0010);
    e.mem.set_u32(nodes + 0x10, head | 0x8000_0010);
    e.mem.set_u32(
        nodes + 0x14,
        (u32::from(maximums[0]) << 16) | u32::from(minimums[1]),
    );
    e.mem.set_u32(nodes + 0x18, head | 0x8000_0018);
    e.mem.set_u32(
        nodes + 0x1c,
        (u32::from(maximums[2]) << 16) | u32::from(minimums[3]),
    );
    // The four descriptors of the groups.
    let swapped_first = e.mem.u32(tree);
    let swapped_second = e.mem.u32(tree + 4);
    let starts = [
        0u32,
        sizes[0],
        sizes[0].wrapping_add(sizes[1]),
        sizes[0].wrapping_add(sizes[1]).wrapping_add(sizes[2]),
    ];
    for group in 0..4usize {
        let range =
            ranges.wrapping_add(0x50 * u32::try_from(group).expect("index fits in a game word"));
        let pair = e.mem.u32(range);
        e.mem.set_u32(pair, swapped_second);
        e.mem.set_u32(pair + 4, swapped_first);
        e.mem.set_u32(range + 0xc, starts[group]);
        e.mem.set_u32(range + 4, 0);
        e.mem
            .set_u32(range + 0x10, starts[group].wrapping_add(sizes[group]));
        let box_words = load_words(e, bounds);
        store_words(e, range + 0x20, box_words);
        e.mem.set_u16(
            range.wrapping_add(axis_offset).wrapping_add(0x20),
            minimums[group],
        );
        e.mem.set_u16(
            range.wrapping_add(axis_offset).wrapping_add(0x28),
            maximums[group],
        );
        e.mem.set_u32(range + 8, capacity as u32);
        e.mem.set_u32(
            counts + 4 * u32::try_from(group).expect("index fits in a game word"),
            sizes[group].wrapping_add(sizes[group]),
        );
    }
}

// Typed from 00df4ec0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn split_tree_entries(
    e: &mut Engine,
    tree: u32,
    start: i32,
    end: i32,
    split: u32,
    counter: u32,
    buffers: u32,
    bounds: u32,
    mask: u32,
) -> u32 {
    let count = end.wrapping_sub(start);
    let finish = |e: &mut Engine| {
        let first = e.mem.u32(tree);
        let second = e.mem.u32(tree + 4);
        e.mem.set_u32(buffers + 4, first);
        e.mem.set_u32(buffers, second);
    };
    if count == 2 {
        let first = e.mem.u32(tree);
        let second = e.mem.u32(tree + 4);
        let offset = (start as u32) << 4;
        let entry0 = first.wrapping_add(offset);
        let destination = second.wrapping_add(offset);
        let words0 = load_words(e, entry0);
        let words1 = load_words(e, entry0.wrapping_add(0x10));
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
        let half_word = |words: &[u32; 4], index: u32| -> u16 {
            let word = words[(index / 2) as usize];
            if index % 2 == 0 {
                u16::from_le_bytes([word.to_le_bytes()[0], word.to_le_bytes()[1]])
            } else {
                (word >> 16) as u16
            }
        };
        let minimum1 = half_word(&words1, axis);
        let minimum0 = half_word(&words0, axis);
        let boundary = start.wrapping_add(1);
        if minimum0 > minimum1 {
            store_words(e, destination, words1);
            store_words(e, destination + 0x10, words0);
            e.mem.set_u16(split + 0xa, half_word(&words1, axis + 4));
            e.mem.set_u16(split + 8, minimum0);
        } else {
            store_words(e, destination, words0);
            store_words(e, destination + 0x10, words1);
            e.mem.set_u16(split + 0xa, half_word(&words0, axis + 4));
            e.mem.set_u16(split + 8, minimum1);
        }
        e.mem.set_u32(split, axis);
        e.mem.set_i32(split + 4, boundary);
        finish(e);
        return 0;
    }
    if count < 8 {
        return typed_call!(
            FAMILY,
            0x00df_33b0,
            crate::havok::link_ops::hkkdtreebuilder::entries_are_split_at_the_mean_of_their_middles(
                e, tree, start, end, split, buffers, bounds
            )
        );
    }
    e.with_stack(0x200, |e, frame| {
        let s = frame.addr();
        let buffer1 = e.mem.u32(tree);
        typed_call!(FAMILY,0x00df_3170, crate::havok::group_ops::hkkdtreebuilder::the_word_differences_become_floats(e, bounds, s + 0x80));
        let extents = load_vec4(e, s + 0x80);
        let zero = e.mem.f32(ZERO_FLOAT);
        let [ex, ey, ez, _] = extents;
        let first = [ez, ex, ey, zero];
        let second = [ey, ez, ex, zero];
        let areas = mul4(first, second);
        store_vec4(e, s + 0xe0, areas);
        let factor = [e.mem.f32(COST_FACTOR); 4];
        let sums = add4(first, second);
        let costs = mul4(mul4(factor, load_vec4(e, s + 0x80)), sums);
        store_vec4(e, s + 0xf0, costs);
        typed_call!(FAMILY,0x00df_3210, crate::havok::dispatch_ops::hkkdtreebuilder::eight_vectors_are_zeroed(e, s + 0x100));
        typed_call!(FAMILY,0x00df_3210, crate::havok::dispatch_ops::hkkdtreebuilder::eight_vectors_are_zeroed(e, s + 0x180));
        // The shifts of the three axes.
        for axis in 0..3u32 {
            let range = e
                .mem
                .u16(bounds + 8 + 2 * axis)
                .wrapping_sub(e.mem.u16(bounds + 2 * axis));
            let leading = typed_call!(FAMILY,0x00df_3250, crate::havok::link_ops::hkkdtreebuilder::the_leading_zero_trick_counts_sixteen_bit_zeros(e, u32::from(range)));
            let shift = 13i32.wrapping_sub(leading as i32);
            let shift = if shift <= 0 { 0 } else { shift };
            e.mem.set_i32(s + 0x80 + 4 * axis, shift);
        }
        let entries = buffer1.wrapping_add((start as u32) << 4);
        let step: i32 = if count > 10000 {
            5
        } else if count > 1000 {
            4
        } else if count > 100 {
            3
        } else if count > 10 {
            2
        } else {
            1
        };
        let stride_bytes = (step as u32) << 4;
        let minimum = [0u32, 1, 2].map(|axis| u32::from(e.mem.u16(bounds + 2 * axis)));
        if start < end {
            let mut index = start;
            let mut cursor = entries;
            while index < end {
                let dword0 = e.mem.u32(cursor);
                let dword2 = e.mem.u32(cursor + 8);
                let shift_x = e.mem.u32(s + 0x80);
                let shift_y = e.mem.u32(s + 0x84);
                let shift_z = e.mem.u32(s + 0x88);
                let bin = |value: u32, base: u32, shift: u32| -> u32 {
                    (((value.wrapping_sub(base)) as i32) >> (shift & 31)) as u32
                };
                let bump = |e: &mut Engine, at: u32| {
                    let value = e.mem.u32(at).wrapping_add(1);
                    e.mem.set_u32(at, value);
                };
                let bin_at = |base: u32, bin: u32, lane: u32| {
                    s.wrapping_add(base)
                        .wrapping_add(bin << 4)
                        .wrapping_add(lane)
                };
                let b = bin(dword0 & 0xffff, minimum[0], shift_x);
                bump(e, bin_at(0x100, b, 0));
                let b = bin(dword2 & 0xffff, minimum[0], shift_x);
                bump(e, bin_at(0x180, b, 0));
                let b = bin(dword0 >> 16, minimum[1], shift_y);
                bump(e, bin_at(0x100, b, 4));
                let b = bin(dword2 >> 16, minimum[1], shift_y);
                bump(e, bin_at(0x180, b, 4));
                let b = bin(u32::from(e.mem.u16(cursor + 4)), minimum[2], shift_z);
                bump(e, bin_at(0x100, b, 8));
                let b = bin(u32::from(e.mem.u16(cursor + 0xc)), minimum[2], shift_z);
                bump(e, bin_at(0x180, b, 8));
                cursor = cursor.wrapping_add(stride_bytes);
                index = index.wrapping_add(step);
            }
        }
        let sampled = (step.wrapping_add(count).wrapping_sub(1)) / step;
        e.mem.set_f32(s + 0xb8, crate::havok::quiet(e.mem.f32(WORST_COST)));
        let wide = e.mem.i32(counter) > 1;
        let mask_bits = {
            let lanes = load_bits(e, mask);
            (0..4).fold(0u32, |bits, i| bits | ((lanes[i] >> 31) << i))
        };
        let axis_bits = [1u32, 2, 4];
        let mut best_axis = 0u32;
        let mut best_bin = 0u32;
        let mut best_left = sampled;
        let mut best_right = sampled;
        let bins = e.mem.f64(AREA_STEP);
        for axis in 0..3u32 {
            let mut right = sampled;
            let mut left = 0i32;
            let step_area = widen(e.mem.f32(s+0xf0+4*axis));
            let face_area = widen(e.mem.f32(s+0xe0+4*axis));
            // Each candidate moves one strip from the right box to the left.
            // Both areas are stored as floats before weighting by the counts.
            let mut right_area = crate::native::to_float(step_area*bins+face_area);
            let mut left_area = crate::native::to_float(face_area);
            for bin in 0..7u32 {
                let offset = 4*axis + 0x10*bin;
                right = right.wrapping_sub(e.mem.i32(s+0x180+offset));
                left = left.wrapping_add(e.mem.i32(s+0x100+offset));
                left_area=crate::native::to_float(f64::from(left_area)+step_area);
                right_area=crate::native::to_float(f64::from(right_area)-step_area);
                e.mem.set_i32(s+0xdc,right);
                e.mem.set_f32(s+0x74,left_area);
                e.mem.set_f32(s+0x6c,right_area);
                let cost=crate::native::to_float(f64::from(left)*f64::from(left_area)+f64::from(right)*f64::from(right_area));
                e.mem.set_f32(s+0xac,cost);
                let allowed=(left>0 && right>0) || (wide && mask_bits & axis_bits[axis as usize]!=0);
                if allowed && cost < e.mem.f32(s+0xb8) {
                    e.mem.set_f32(s+0xb8,cost);
                    best_axis=axis;
                    best_bin=bin;
                    best_left=left;
                    best_right=right;
                }
            }
        }
        let shift = e.mem.u32(s + 4 * best_axis + 0x80);
        let lower = u32::from(e.mem.u16(bounds + 2 * best_axis));
        let pivot = (1i32.wrapping_shl(shift & 31))
            .wrapping_mul(best_bin as i32 + 1)
            .wrapping_add(lower as i32);
        let mut right_minimum = u32::from(e.mem.u16(bounds + 2 * best_axis + 8));
        let mut left_maximum = lower;
        let second = e.mem.u32(tree + 4);
        let mut destination = second.wrapping_add((start as u32) << 4);
        let mut from_end = second.wrapping_add((end as u32) << 4).wrapping_sub(0x10);
        let source_end = buffer1.wrapping_add((end as u32) << 4);
        let mut source = entries;
        let low = |e: &Engine, entry: u32| u32::from(e.mem.u16(entry + 2 * best_axis));
        let high = |e: &Engine, entry: u32| u32::from(e.mem.u16(entry + 2 * best_axis + 8));
        let boundary: i32;
        if best_left < sampled {
            while source < source_end {
                let minimum = low(e, source);
                let entry = load_words(e, source);
                if (minimum as i32) < pivot {
                    let maximum = high(e, source);
                    store_words(e, destination, entry);
                    destination = destination.wrapping_add(0x10);
                    if (u16::from_le_bytes([left_maximum.to_le_bytes()[0],left_maximum.to_le_bytes()[1]])) <= u16::from_le_bytes([maximum.to_le_bytes()[0],maximum.to_le_bytes()[1]]) {
                        left_maximum = maximum;
                    }
                } else {
                    store_words(e, from_end, entry);
                    from_end = from_end.wrapping_sub(0x10);
                    if (u16::from_le_bytes([right_minimum.to_le_bytes()[0],right_minimum.to_le_bytes()[1]])) >= u16::from_le_bytes([minimum.to_le_bytes()[0],minimum.to_le_bytes()[1]]) {
                        right_minimum = minimum;
                    }
                }
                source = source.wrapping_add(0x10);
            }
            boundary = i32::from_ne_bytes(destination.wrapping_sub(second).to_ne_bytes()) >> 4;
        } else if best_right < sampled {
            while source < source_end {
                let maximum = high(e, source);
                let entry = load_words(e, source);
                if (maximum as i32) < pivot {
                    store_words(e, destination, entry);
                    destination = destination.wrapping_add(0x10);
                    if (u16::from_le_bytes([left_maximum.to_le_bytes()[0],left_maximum.to_le_bytes()[1]])) <= u16::from_le_bytes([maximum.to_le_bytes()[0],maximum.to_le_bytes()[1]]) {
                        left_maximum = maximum;
                    }
                } else {
                    store_words(e, from_end, entry);
                    from_end = from_end.wrapping_sub(0x10);
                    let minimum = low(e, source);
                    if (u16::from_le_bytes([right_minimum.to_le_bytes()[0],right_minimum.to_le_bytes()[1]])) >= u16::from_le_bytes([minimum.to_le_bytes()[0],minimum.to_le_bytes()[1]]) {
                        right_minimum = minimum;
                    }
                }
                source = source.wrapping_add(0x10);
            }
            boundary = i32::from_ne_bytes(destination.wrapping_sub(second).to_ne_bytes()) >> 4;
        } else {
            let middle = start.wrapping_add(count >> 1);
            boundary = middle;
            let mut reached = start;
            if start < middle {
                let first_part = middle - start;
                reached = start.wrapping_add(first_part);
                for _ in 0..first_part {
                    let maximum = high(e, source);
                    let entry = load_words(e, source);
                    store_words(e, destination, entry);
                    destination = destination.wrapping_add(0x10);
                    if (u16::from_le_bytes([left_maximum.to_le_bytes()[0],left_maximum.to_le_bytes()[1]])) <= u16::from_le_bytes([maximum.to_le_bytes()[0],maximum.to_le_bytes()[1]]) {
                        left_maximum = maximum;
                    }
                    source = source.wrapping_add(0x10);
                }
            }
            if reached < end {
                for _ in 0..end - reached {
                    let minimum = low(e, source);
                    let entry = load_words(e, source);
                    store_words(e, destination, entry);
                    destination = destination.wrapping_add(0x10);
                    if (u16::from_le_bytes([right_minimum.to_le_bytes()[0],right_minimum.to_le_bytes()[1]])) >= u16::from_le_bytes([minimum.to_le_bytes()[0],minimum.to_le_bytes()[1]]) {
                        right_minimum = minimum;
                    }
                    source = source.wrapping_add(0x10);
                }
            }
        }
        if boundary == start || boundary == end {
            let value = e.mem.i32(counter).wrapping_sub(2);
            e.mem.set_i32(counter, value);
        }
        e.mem.set_u16(split + 8, u16::from_le_bytes([right_minimum.to_le_bytes()[0],right_minimum.to_le_bytes()[1]]));
        e.mem.set_u16(split + 0xa, u16::from_le_bytes([left_maximum.to_le_bytes()[0],left_maximum.to_le_bytes()[1]]));
        e.mem.set_i32(split + 4, boundary);
        e.mem.set_u32(split, best_axis);
        finish(e);
        0
    })
}

// Typed from 00df56a0
pub fn hk_kd_tree_builder_build_tree_recursive(
    e: &mut Engine,
    range: u32,
    entries: u32,
    destination: u32,
    counter: u32,
    total: u32,
) -> i32 {
    visit_hk_kd_tree_builder_build_tree_recursive(e, range, entries, destination, counter, total)
}

fn visit_hk_kd_tree_builder_build_tree_recursive(
    e: &mut Engine,
    range: u32,
    entries: u32,
    destination: u32,
    counter: u32,
    total: u32,
) -> i32 {
    let start = e.mem.i32(range + 0xc);
    let end = e.mem.i32(range + 0x10);
    let count = end.wrapping_sub(start);
    let tree = e.mem.u32(range);
    let slot = e.mem.u32(range + 4);
    let table = e.mem.u32(entries);
    if count == 0 {
        typed_call!(
            FAMILY,
            0x00df_32a0,
            crate::havok::dispatch_ops::hkkdtreebuilder::entries_are_set_and_vectors_copied(
                e, table, slot
            )
        );
        return count.wrapping_add(1);
    }
    if count == 1 {
        let source = e.mem.u32(tree);
        typed_call!(
            FAMILY,
            0x00df_32d0,
            crate::havok::dispatch_ops::hkkdtreebuilder::entries_are_set_and_vectors_copied_ov2(
                e,
                table,
                source,
                destination,
                slot,
                start as u32
            )
        );
        return count;
    }
    if count <= 4 {
        let source = e.mem.u32(tree);
        let added = typed_call!(
            FAMILY,
            0x00df_3330,
            crate::havok::dispatch_ops::hkkdtreebuilder::entries_are_set_and_vectors_copied_ov3(
                e,
                table,
                source,
                destination,
                slot,
                start as u32,
                count
            )
        );
        let value = e.mem.u32(total).wrapping_add(added);
        e.mem.set_u32(total, value);
        return 1;
    }
    e.with_stack(0x110, |e, frame| {
        let base = frame.addr();
        let buffers = base;
        let split = base + 0x10;
        let data_first = base + 0x20;
        let data_second = base + 0x28;
        let child_first = base + 0x30;
        let child_second = base + 0x80;
        let result = typed_call!(
            FAMILY,
            0x00df_4ec0,
            crate::havok::tree_partitions_ops::hkkdtreebuilder::split_tree_entries(
                e,
                tree,
                start,
                end,
                split,
                total,
                buffers,
                range + 0x20,
                range + 0x40
            )
        );
        if result == 1 {
            let source = e.mem.u32(tree);
            let added = typed_call!(
                FAMILY,
                0x00df_3330,
                crate::havok::dispatch_ops::hkkdtreebuilder::entries_are_set_and_vectors_copied_ov3(
                    e,
                    table,
                    source,
                    destination,
                    slot,
                    start as u32,
                    count
                )
            );
            let value = e.mem.u32(total).wrapping_add(added);
            e.mem.set_u32(total, value);
            return 1;
        }
        let axis = e.mem.u32(split);
        let boundary = e.mem.i32(split + 4);
        let bounds_word = e.mem.u32(split + 8);
        let right_minimum = e.mem.u16(split + 8);
        let left_maximum = e.mem.u16(split + 0xa);
        let used = e.mem.i32(counter);
        e.mem.set_i32(counter, used.wrapping_add(2));
        let first_slot = used.wrapping_add(1);
        let node = table.wrapping_add(slot.wrapping_mul(8));
        let head = (first_slot.wrapping_sub(slot as i32) as u32).wrapping_mul(8)
            | (axis & 3)
            | 0x8000_0000;
        e.mem.set_u32(node, head);
        e.mem.set_u32(node + 4, bounds_word);
        let new_first = e.mem.u32(buffers);
        let new_second = e.mem.u32(buffers + 4);
        for data in [data_first, data_second] {
            e.mem.set_u32(data, new_first);
            e.mem.set_u32(data + 4, new_second);
        }
        let range_eight = e.mem.u32(range + 8);
        let range_word = e.mem.u32(range + 0x30);
        let bounds = load_words(e, range + 0x20);
        let mask_pointer = range + 0x40;
        let default_mask = load_words(e, DEFAULT_MASK);
        let mut mask = default_mask;
        if boundary == end || boundary == start {
            let parent = load_words(e, mask_pointer);
            let selected = [6u32, 5, 3][(axis as usize) % 3];
            let table_vector = load_words(e, AXIS_MASK_TABLE + (selected << 4));
            mask = [0, 1, 2, 3].map(|i| parent[i] & table_vector[i]);
        }
        for (child, data, from, to, second_slot) in [
            (child_first, data_first, start, boundary, first_slot),
            (
                child_second,
                data_second,
                boundary,
                end,
                first_slot.wrapping_add(1),
            ),
        ] {
            e.mem.set_u32(child, data);
            e.mem.set_i32(child + 4, second_slot);
            e.mem.set_u32(child + 8, range_eight);
            e.mem.set_i32(child + 0xc, from);
            e.mem.set_i32(child + 0x10, to);
            store_words(e, child + 0x20, bounds);
            e.mem.set_u32(child + 0x30, range_word);
            store_words(e, child + 0x40, mask);
        }
        e.mem.set_u16(child_first + 0x28 + 2 * axis, left_maximum);
        e.mem.set_u16(child_second + 0x20 + 2 * axis, right_minimum);
        let first_depth = visit_hk_kd_tree_builder_build_tree_recursive(
            e,
            child_first,
            entries,
            destination,
            counter,
            total,
        );
        let second_depth = visit_hk_kd_tree_builder_build_tree_recursive(
            e,
            child_second,
            entries,
            destination,
            counter,
            total,
        );
        let deeper = if first_depth > second_depth {
            first_depth
        } else {
            second_depth
        };
        deeper.wrapping_add(1)
    })
}
