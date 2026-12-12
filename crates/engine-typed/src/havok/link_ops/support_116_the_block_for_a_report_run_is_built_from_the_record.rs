use super::{load_vec_wrapping as load_vec, sse_lane, store_vec_wrapping as store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
fn empty_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(4), 0);
    e.mem.set_u32(array.wrapping_add(8), NOT_OWNED);
}
fn reserve_array(e: &mut Engine, array: u32, count: i32, element_size: u32) {
    let allocator = heap_allocator(e);
    let capacity = (e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                element_size as i32
            )
        );
    }
    e.mem.set_i32(array.wrapping_add(4), count);
}
const NOT_OWNED: u32 = 0x8000_0000;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router.wrapping_add(0x10))
}
const MAXIMUM_START: u32 = 0x0104_e148;
const MIDPOINT_FACTOR: u32 = 0x0101_1588;
const MINIMUM_START: u32 = 0x0104_da48;
const THRESHOLD_FACTOR: u32 = 0x0101_1590;
fn release_scratch(e: &mut Engine, array: u32) {
    let allocator = heap_allocator(e);
    let flags = e.mem.u32(array.wrapping_add(8));
    e.mem.set_u32(array.wrapping_add(4), 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (flags & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
}
fn scratch_array(e: &mut Engine, array: u32, count: u32) -> u32 {
    empty_array(e, array);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let block = e.mem.u32(router);
    let rounded = (count.wrapping_mul(4).wrapping_add(0x7f)) & 0xffff_ff80;
    e.mem.set_u32(router, rounded.wrapping_add(block));
    e.mem.set_u32(array.wrapping_add(8), count | NOT_OWNED);
    e.mem.set_u32(array, block);
    block
}
fn fcom_status(st0: f64, operand: f64) -> u8 {
    match st0.partial_cmp(&operand) {
        Some(std::cmp::Ordering::Greater) => 0x00,
        Some(std::cmp::Ordering::Less) => 0x01,
        Some(std::cmp::Ordering::Equal) => 0x40,
        None => 0x45,
    }
}
const FIRST_LIFT_FACTOR: u32 = 0x0104_fd68;
const FIRST_TABLE: [(u32, u32); 8] = [
    (0x0126_ef00, 0x010e_c7f0),
    (0x0126_ef10, 0x010e_c850),
    (0x0126_ef20, 0x010e_c840),
    (0x0126_ef30, 0x010e_c830),
    (0x0126_ef40, 0x010e_c820),
    (0x0126_ef50, 0x010e_c810),
    (0x0126_ef60, 0x010e_c800),
    (0x0126_ef70, 0x010e_c7b0),
];
const SECOND_LIFT_FACTOR: u32 = 0x0101_6248;
const SECOND_TABLE: [(u32, u32); 8] = [
    (0x0126_ee80, 0x010e_c7f0),
    (0x0126_ee90, 0x010e_c7e0),
    (0x0126_eea0, 0x010e_c7d0),
    (0x0126_eeb0, 0x010e_c7c0),
    (0x0126_eec0, 0x010e_c7b0),
    (0x0126_eed0, 0x010e_c7a0),
    (0x0126_eee0, 0x010e_c790),
    (0x0126_eef0, 0x010e_c810),
];
const TABLE_FLAGS: u32 = 0x0126_ef80;
fn copy_rows(e: &mut Engine, rows: &[(u32, u32)]) {
    for (target, source) in rows {
        let row = load_vec(e, *source);
        store_vec(e, *target, row);
    }
}
fn addps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a + b))
}

fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}

const CUTOFF_OFFSET: u32 = 0x010c_9300;
const FLOAT_TO_INT: u32 = 0x00ec_62c0;
const UNSIGNED_BIAS: u32 = 0x0109_9378;
fn threshold_by_levels(e: &mut Engine, data: u32, count: u32, threshold: f32) {
    let mut limit_bits = x87_quiet_bits(threshold.to_bits());
    let mut level = count >> 1;
    let mut largest_bits = 0u32;
    let mut remaining = count;
    if remaining == 0 {
        return;
    }
    loop {
        let element_bits = e
            .mem
            .u32(data.wrapping_add((remaining - 1).wrapping_mul(4)));
        remaining -= 1;
        let magnitude_bits = x87_quiet_bits(element_bits) & 0x7fff_ffff;
        let magnitude = x87_load32(magnitude_bits);
        let limit = x87_load32(limit_bits);

        if (fcom_status(magnitude, limit) & 0x05).count_ones() == 1 {
            e.mem
                .set_u32(data.wrapping_add(remaining.wrapping_mul(4)), 0);

            if (fcom_status(x87_load32(largest_bits), magnitude) & 0x05).count_ones() == 1 {
                largest_bits = store_float(magnitude);
            }
        }
        if remaining == level {
            let reduced = rounded(limit - x87_m32(largest_bits));
            level >>= 1;
            limit_bits = store_float(reduced);
            largest_bits = 0;
        }
        if remaining == 0 {
            break;
        }
    }
}
// Typed from 00e50650
pub fn the_block_for_a_report_run_is_built_from_the_record(
    e: &mut Engine,
    source: u32,
    second: u32,
    third: u32,
) {
    e.with_stack(0x48, |e, block| {
        let block = block.addr();
        let count = e.mem.i32(source.wrapping_add(4));
        let first_word = e.mem.u32(source);
        let third_word = e.mem.u32(source.wrapping_add(8));
        for offset in [0x0cu32, 0x18, 0x24, 0x30, 0x3c] {
            empty_array(e, block.wrapping_add(offset));
        }
        e.mem.set_u32(block, first_word);
        e.mem.set_i32(block.wrapping_add(4), count);
        e.mem.set_u32(block.wrapping_add(8), third_word);
        for (offset, element_size) in [(0x0cu32, 4u32), (0x18, 4), (0x24, 4), (0x30, 4), (0x3c, 1)]
        {
            reserve_array(e, block.wrapping_add(offset), count, element_size);
        }
        for index in 0..count.max(0) as u32 {
            for (array, field) in [(0x0cu32, 0xcu32), (0x18, 0x10), (0x24, 0x14), (0x30, 0x18)] {
                let data = e.mem.u32(block.wrapping_add(array));
                let bits = x87_quiet_bits(e.mem.u32(source.wrapping_add(field)));
                e.mem.set_u32(data.wrapping_add(4 * index), bits);
            }
            let data = e.mem.u32(block.wrapping_add(0x3c));
            let flag = e.mem.u8(source.wrapping_add(0x1c));
            e.mem.set_u8(data.wrapping_add(index), flag);
        }
        e.call(0x00e4_f910, &args![block, second, third, 1]);
        typed_call!(FAMILY,0x00e5_0ca0, crate::havok::dispatch_ops::track_arrays::arrays_are_emptied_and_only_owned_blocks_are_freed(e, Ptr::new(block)));
    });
}

// Typed from 00e50920
pub fn column_ranges_set_flags_and_write_midpoints(
    e: &mut Engine,
    info: u32,
    matrix: u32,
    flags: u32,
    out: u32,
    report: u8,
) {
    e.call(0x00e4_f910, &args![info, flags, out, 0]);
    let mut cursor = e.with_stack(0x38, |e, stats| {
        let stats = stats.addr();
        for word in 0..14u32 {
            e.mem.set_u32(stats.wrapping_add(4 * word), 0);
        }
        let start = e.mem.u32(info.wrapping_add(4));
        typed_call!(
            FAMILY,
            0x00e4_ead0,
            crate::havok::link_ops::hkatrackanalysis::transform_statistics_derive_the_static_dofs(
                e, flags, start, stats
            )
        );
        let advance = e
            .mem
            .u32(stats.wrapping_add(8))
            .wrapping_add(e.mem.u32(stats.wrapping_add(4)))
            .wrapping_add(e.mem.u32(stats));
        out.wrapping_add(advance.wrapping_mul(4))
    });
    let columns_for_minimum = e.mem.u32(matrix.wrapping_add(4));
    e.with_stack(0x20, |e, arrays| {
        let minimums = arrays.addr();
        let maximums = minimums.wrapping_add(0x10);
        let saved_minimums = scratch_array(e, minimums, columns_for_minimum);
        let columns = e.mem.u32(matrix.wrapping_add(4));
        reserve_array(e, minimums, columns as i32, 4);
        let columns_for_maximum = e.mem.u32(matrix.wrapping_add(4));
        let saved_maximums = scratch_array(e, maximums, columns_for_maximum);
        let columns = e.mem.u32(matrix.wrapping_add(4));
        reserve_array(e, maximums, columns as i32, 4);
        let midpoint_factor = e.mem.f64(MIDPOINT_FACTOR);
        let threshold_factor = e.mem.f64(THRESHOLD_FACTOR);
        let low_start = x87_quiet_bits(e.mem.u32(MINIMUM_START));
        let high_start = x87_quiet_bits(e.mem.u32(MAXIMUM_START));
        let mut column = 0u32;
        if e.mem.u32(matrix.wrapping_add(4)) != 0 {
            loop {
                let threshold_bits = x87_quiet_bits(
                    e.mem
                        .u32(e.mem.u32(matrix.wrapping_add(0xc)).wrapping_add(4 * column)),
                );
                let low_slot = e.mem.u32(minimums).wrapping_add(4 * column);
                e.mem.set_u32(low_slot, low_start);
                let high_slot = e.mem.u32(maximums).wrapping_add(4 * column);
                e.mem.set_u32(high_slot, high_start);
                let mut row = 0u32;
                if e.mem.u32(info.wrapping_add(8)) != 0 {
                    loop {
                        let stride = e.mem.u32(matrix.wrapping_add(4));
                        let cell = e.mem.u32(matrix).wrapping_add(
                            stride
                                .wrapping_mul(row)
                                .wrapping_add(column)
                                .wrapping_mul(4),
                        );
                        let value = x87_load32(x87_quiet_bits(e.mem.u32(cell)));
                        let low_slot = e.mem.u32(minimums).wrapping_add(4 * column);
                        let low = x87_load32(e.mem.u32(low_slot));
                        // FCOMP and `TEST AH, 0x41`: a smaller value replaces the minimum.
                        if fcom_status(low, value) & 0x41 == 0 {
                            e.mem.set_u32(low_slot, store_float(value));
                        }
                        let high_slot = e.mem.u32(maximums).wrapping_add(4 * column);
                        let high = x87_load32(e.mem.u32(high_slot));
                        // FCOMP, `TEST AH, 5` and `JP`: a larger value replaces the maximum.
                        if (fcom_status(high, value) & 0x05).count_ones() == 1 {
                            e.mem.set_u32(high_slot, store_float(value));
                        }
                        row += 1;
                        if row >= e.mem.u32(info.wrapping_add(8)) {
                            break;
                        }
                    }
                }
                let low_slot = e.mem.u32(minimums).wrapping_add(4 * column);
                let high_slot = e.mem.u32(maximums).wrapping_add(4 * column);
                let sum = rounded(x87_load32(e.mem.u32(low_slot)) + x87_m32(e.mem.u32(high_slot)));
                let midpoint_bits = store_float(rounded(sum * midpoint_factor));
                let difference =
                    rounded(x87_load32(e.mem.u32(high_slot)) - x87_m32(e.mem.u32(low_slot)));
                let magnitude = x87_load32(x87_quiet_bits(store_float(difference)) & 0x7fff_ffff);
                let limit = rounded(x87_load32(threshold_bits) * threshold_factor);
                let limit = x87_load32(store_float(limit));
                let index = e.mem.u32(info.wrapping_add(4)).wrapping_add(column);
                // FCOMPP of the limit with the magnitude, `TEST AH, 0x41`: only a limit above it.
                if fcom_status(limit, magnitude) & 0x41 == 0 {
                    e.mem.set_u16(flags.wrapping_add(index.wrapping_mul(2)), 1);
                    e.mem.set_u32(cursor, x87_quiet_bits(midpoint_bits));
                    cursor = cursor.wrapping_add(4);
                } else {
                    e.mem.set_u16(flags.wrapping_add(index.wrapping_mul(2)), 0);
                }
                column += 1;
                if column >= e.mem.u32(matrix.wrapping_add(4)) {
                    break;
                }
            }
        }
        if report != 0 {
            let columns = e.mem.u32(matrix.wrapping_add(4));
            let start = e.mem.u32(info.wrapping_add(4));
            e.with_stack(0x38, |e, stats| {
                let stats = stats.addr();
                for word in 0..14u32 {
                    e.mem.set_u32(stats.wrapping_add(4 * word), 0);
                }
                typed_call!(
                    FAMILY,
                    0x00e4_ebb0,
                    crate::havok::link_ops::hkatrackanalysis::statistics_with_float_tracks(
                        e,
                        flags,
                        flags.wrapping_add(start.wrapping_mul(2)),
                        start,
                        columns,
                        stats
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00e4_e660,
                    crate::havok::sdk::hkatrackanalysis::analysis_stats_display_report(
                        e,
                        Ptr::new(stats)
                    )
                );
            });
        }
        if saved_maximums == e.mem.u32(maximums) {
            e.mem.set_u32(maximums.wrapping_add(4), 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, saved_maximums);
        release_scratch(e, maximums);
        e.mem.set_u32(maximums, 0);
        e.mem.set_u32(maximums.wrapping_add(8), NOT_OWNED);
        if saved_minimums == e.mem.u32(minimums) {
            e.mem.set_u32(minimums.wrapping_add(4), 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, saved_minimums);
        release_scratch(e, minimums);
    });
}

// Typed from 00e50d90
pub fn first_lifting_step_adds_neighbour_sums_and_the_doubled_end(
    e: &mut Engine,
    factor: f32,
    source: u32,
    target: u32,
    count: i32,
) {
    let factor = x87_load32(factor.to_bits());
    let last = count.wrapping_sub(1);
    let element = |e: &Engine, base: u32, index: i32| {
        e.mem.u32(base.wrapping_add((index as u32).wrapping_mul(4)))
    };
    let mut done = 0i32;
    if last >= 4 {
        done = ((((last - 4) as u32) >> 2) + 1) as i32 * 4;
    }
    for k in 0..done.min(last.max(0)) {
        // Groups of four: elements 0 and 2 load `source[k]` and add_lanes `source[k + 1]`, 1 and 3 load
        // `source[k + 1]` and add_lanes `source[k]`.
        let (loaded, added) = if k % 2 == 0 { (k, k + 1) } else { (k + 1, k) };
        let sum =
            rounded(x87_load32(element(e, source, loaded)) + x87_m32(element(e, source, added)));
        let scaled = rounded(sum * factor);
        let total = rounded(scaled + x87_m32(element(e, target, k)));
        e.mem.set_u32(
            target.wrapping_add((k as u32).wrapping_mul(4)),
            store_float(total),
        );
    }
    for k in done..last {
        let sum = rounded(x87_load32(element(e, source, k + 1)) + x87_m32(element(e, source, k)));
        let scaled = rounded(sum * factor);
        let total = rounded(scaled + x87_m32(element(e, target, k)));
        e.mem.set_u32(
            target.wrapping_add((k as u32).wrapping_mul(4)),
            store_float(total),
        );
    }
    let doubled = rounded(factor + factor);
    let product = rounded(x87_load32(element(e, source, last)) * doubled);
    let total = rounded(product + x87_m32(element(e, target, last)));
    e.mem.set_u32(
        target.wrapping_add((last as u32).wrapping_mul(4)),
        store_float(total),
    );
}

// Typed from 00e50e50
pub fn second_lifting_step_mirrors_the_first(
    e: &mut Engine,
    factor: f32,
    target: u32,
    source: u32,
    count: i32,
) {
    let factor = x87_load32(factor.to_bits());
    let last = count.wrapping_sub(1);
    let element = |e: &Engine, base: u32, index: i32| {
        e.mem.u32(base.wrapping_add((index as u32).wrapping_mul(4)))
    };
    let mut done = 1i32;
    if last >= 4 {
        done = ((((count - 5) as u32) >> 2) + 1) as i32 * 4 + 1;
    }
    for k in 1..done.min(count) {
        // In a group of four starting at 1 the first two elements load the lower neighbour.
        let in_group = (k - 1) % 4;
        let (loaded, added) = if in_group < 2 { (k - 1, k) } else { (k, k - 1) };
        let sum =
            rounded(x87_load32(element(e, source, loaded)) + x87_m32(element(e, source, added)));
        let scaled = rounded(sum * factor);
        let total = rounded(scaled + x87_m32(element(e, target, k)));
        e.mem.set_u32(
            target.wrapping_add((k as u32).wrapping_mul(4)),
            store_float(total),
        );
    }
    for k in done..count {
        let sum = rounded(x87_load32(element(e, source, k - 1)) + x87_m32(element(e, source, k)));
        let scaled = rounded(sum * factor);
        let total = rounded(scaled + x87_m32(element(e, target, k)));
        e.mem.set_u32(
            target.wrapping_add((k as u32).wrapping_mul(4)),
            store_float(total),
        );
    }
    let doubled = rounded(factor + factor);
    let product = rounded(doubled * x87_m32(element(e, source, 0)));
    let total = rounded(product + x87_m32(element(e, target, 0)));
    e.mem.set_u32(target, store_float(total));
}

// Typed from 00e50f10
pub fn sort_orders_a_range_ascending(e: &mut Engine, array: u32, low: i32, high: i32, extra: u32) {
    visit_sort_orders_a_range_ascending(e, array, low, high, extra)
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_sort_orders_a_range_ascending(
    e: &mut Engine,
    array: u32,
    low: i32,
    high: i32,
    extra: u32,
) {
    let element = |index: i32| array.wrapping_add((index as u32).wrapping_mul(4));
    let mut low = low;
    loop {
        let middle = low.wrapping_add(high) >> 1;
        let pivot = x87_load32(x87_quiet_bits(e.mem.u32(element(middle))));
        let mut j = high;
        let mut i = low;
        loop {
            while matches!(
                fcom_status(x87_load32(e.mem.u32(element(i))), pivot) & 0x05,
                0x01 | 0x04
            ) {
                i += 1;
            }
            while fcom_status(x87_load32(e.mem.u32(element(j))), pivot) & 0x41 == 0 {
                j -= 1;
            }
            if j < i {
                break;
            }
            if j != i {
                let held = x87_quiet_bits(e.mem.u32(element(j)));
                let lower = x87_quiet_bits(e.mem.u32(element(i)));
                e.mem.set_u32(element(j), lower);
                e.mem.set_u32(element(i), x87_quiet_bits(held));
            }
            j -= 1;
            i += 1;
            if i > j {
                break;
            }
        }
        if low < j {
            visit_sort_orders_a_range_ascending(e, array, low, j, extra);
        }
        if i < high {
            low = i;
        } else {
            return;
        }
    }
}

// Typed from 00e51140
pub fn forward_transform_of_eight_sums_the_rows(e: &mut Engine, data: u32, count: u32) {
    let mut flags = e.mem.u32(TABLE_FLAGS);
    if flags & 1 == 0 {
        copy_rows(e, &FIRST_TABLE[..7]);
        flags |= 1;
        e.mem.set_u32(TABLE_FLAGS, flags);
        copy_rows(e, &FIRST_TABLE[7..]);
    }
    if flags & 2 == 0 {
        copy_rows(e, &SECOND_TABLE[..7]);
        flags |= 2;
        e.mem.set_u32(TABLE_FLAGS, flags);
        copy_rows(e, &SECOND_TABLE[7..]);
    }
    let first = [f32::from_bits(e.mem.u32(data)), 0.0, 0.0, 0.0];
    let broadcast = |v: Vec4| [v[0]; 4];
    let mut sum_first = broadcast(first);
    let mut sum_second = broadcast(first);
    for k in 0..7u32 {
        let value = [
            f32::from_bits(e.mem.u32(data.wrapping_add(4 + 4 * k))),
            0.0,
            0.0,
            0.0,
        ];
        let row_first = load_vec(e, 0x0126_ef10 + 16 * k);
        sum_first = addps(mulps(broadcast(value), row_first), sum_first);
        let row_second = load_vec(e, 0x0126_ee90 + 16 * k);
        sum_second = addps(mulps(broadcast(value), row_second), sum_second);
    }
    for (lane, value) in sum_first.iter().chain(sum_second.iter()).enumerate() {
        e.mem.set_u32(
            data.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            x87_quiet_bits(value.to_bits()),
        );
    }
    let mut length = 8u32;
    if count > length {
        loop {
            let second_half = data.wrapping_add(length.wrapping_mul(4));
            let factor = x87_quiet(f32::from_bits(e.mem.u32(FIRST_LIFT_FACTOR)));
            typed_call!(FAMILY,0x00e5_0e50, crate::havok::link_ops::support_116_the_block_for_a_report_run_is_built_from_the_record::second_lifting_step_mirrors_the_first(e, factor, data, second_half, length as i32));
            let factor = x87_quiet(f32::from_bits(e.mem.u32(SECOND_LIFT_FACTOR)));
            typed_call!(FAMILY,0x00e5_0d90, crate::havok::link_ops::support_116_the_block_for_a_report_run_is_built_from_the_record::first_lifting_step_adds_neighbour_sums_and_the_doubled_end(e, factor, data, second_half, length as i32));
            length = length.wrapping_add(length);
            typed_call!(FAMILY,0x00e5_1070, crate::havok::dispatch_ops::track_arrays::interleave_takes_the_halves_alternately_and_puts_the_router_back(e, data, data, length as i32));
            if length >= count {
                break;
            }
        }
    }
}

// Typed from 00e51390
pub fn small_values_are_zeroed_level_by_level(
    e: &mut Engine,
    data: u32,
    count: u32,
    threshold: f32,
    mode: u8,
) {
    if mode == 0 {
        threshold_by_levels(e, data, count, threshold);
        return;
    }
    let float_count = {
        let mut value = f64::from(count as i32);
        if (count as i32) < 0 {
            value = rounded(value + x87_m32(e.mem.u32(UNSIGNED_BIAS)));
        }
        store_float(value)
    };
    let threshold_value = x87_load32(threshold.to_bits());
    let reciprocal = rounded(1.0 / x87_load32(float_count));
    // FCOMPP with `TEST AH, 0x41`: a reciprocal above the threshold ends the function.
    if fcom_status(reciprocal, threshold_value) & 0x41 == 0 {
        return;
    }
    e.with_stack(0x10, |e, array| {
        let array = array.addr();
        let saved = scratch_array(e, array, count);
        let allocator = heap_allocator(e);
        let capacity = (e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff) as i32;
        if capacity < count as i32 {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if (count as i32) < doubled {
                doubled
            } else {
                count as i32
            };
            typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(array), wanted, 4u32 as i32));
        }
        e.mem.set_u32(array.wrapping_add(4), count);
        for index in 0..count {
            let bits = e.mem.u32(data.wrapping_add(4 * index));
            let magnitude = x87_quiet_bits(bits) & 0x7fff_ffff;
            let buffer = e.mem.u32(array);
            e.mem.set_u32(buffer.wrapping_add(4 * index), magnitude);
        }
        let scaled = rounded(x87_load32(float_count) *  x87_m32(threshold.to_bits()));
        let adjusted = rounded(scaled -  e.mem.f64(CUTOFF_OFFSET));
        let position = e.call(FLOAT_TO_INT, &args![adjusted]).i32();
        let mut position = position.wrapping_sub(1);
        if position >= count as i32 {
            position = (count as i32).wrapping_sub(1);
        }
        let clamped = if position < 0 { 0 } else { position };
        if (count as i32) > 1 {
            let buffer = e.mem.u32(array);
            typed_call!(FAMILY,0x00e5_0f10, crate::havok::link_ops::support_116_the_block_for_a_report_run_is_built_from_the_record::sort_orders_a_range_ascending(e, buffer, 0i32, (count as i32).wrapping_sub(1), 0));
        }
        let buffer = e.mem.u32(array);
        let cutoff_bits = x87_quiet_bits(
            e.mem
                .u32(buffer.wrapping_add((u32::from_ne_bytes(clamped.to_ne_bytes())).wrapping_mul(4))),
        );
        let cutoff = x87_load32(cutoff_bits);
        for index in 0..count {
            let bits = e.mem.u32(data.wrapping_add(4 * index));
            let magnitude = x87_load32(x87_quiet_bits(bits) & 0x7fff_ffff);
            // FCOMP with the cutoff, `TEST AH, 0x41` and `JP`: equal or below only.
            if matches!(fcom_status(magnitude, cutoff) & 0x41, 0x01 | 0x40) {
                e.mem.set_u32(data.wrapping_add(4 * index), 0);
            }
        }
        let buffer = e.mem.u32(array);
        if saved == buffer {
            e.mem.set_u32(array.wrapping_add(4), 0);
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, saved);
        release_scratch(e, array);
    });
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
