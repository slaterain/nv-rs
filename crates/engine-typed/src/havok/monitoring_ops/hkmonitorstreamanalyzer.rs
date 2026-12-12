use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CHILDREN: u32 = 0x30;
const LIMIT_FLOOR_DOUBLE: u32 = 0x010e_a718;
const LIMIT_FLOOR_FLOAT: u32 = 0x010e_a710;
const QUARTER: u32 = 0x0102_90b0;
const SMOOTHING: u32 = 0x0103_c7c8;
const SMOOTH_LIMIT: u32 = 0x011b_dd84;
const START_TIME: u32 = 0x40;
const START_UNSET: u32 = 0x010e_a720;
const THOUSAND: u32 = 0x0101_7b70;
fn fild_unsigned(e: &Engine, value: u32) -> f64 {
    let loaded = f64::from(value as i32);
    if (value as i32) < 0 {
        rounded(loaded + x87_m32(e.mem.u32(TWO_POW_32)))
    } else {
        loaded
    }
}
fn fistp_truncated_low_word(value: f64) -> u32 {
    if value.is_nan()
        || value >= 9_223_372_036_854_775_808.0
        || value < -9_223_372_036_854_775_808.0
    {
        0
    } else {
        u32::from_le_bytes(
            engine_core::x87::fistp_chop64(value).to_le_bytes()[..4]
                .try_into()
                .unwrap(),
        )
    }
}
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn quiet_f64(value: f64) -> f64 {
    let bits = value.to_bits();
    if value.is_nan() {
        f64::from_bits(bits | 1 << 51)
    } else {
        value
    }
}
fn reserve_at_least(e: &mut Engine, allocator: u32, array: u32, wanted: u32, element: u32) {
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if (capacity as i32) < wanted as i32 {
        let doubled = capacity.wrapping_add(capacity);
        let target = if (wanted as i32) < doubled as i32 {
            doubled
        } else {
            wanted
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target as i32,
                element as i32
            )
        );
    }
}
fn through_float(value: f64) -> f64 {
    x87_load32(store_float(value))
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const TWO_POW_32: u32 = 0x0109_9378;
// Typed from 00e0dd30
pub fn hk_monitor_stream_analyzer_get_timer_limits(
    e: &mut Engine,
    trees: u32,
    range: u32,
    infos: u32,
    max_out: u32,
    starts: u32,
) {
    let thread_count = e.mem.i32(trees + 4);
    let first_tree = e.mem.u32(e.mem.u32(trees));
    let frames = e.mem.i32(first_tree + 0x34);
    let mut count = e.mem.i32(range + 4);
    let mut end = e.mem.i32(range).wrapping_add(count);
    if end > frames {
        count = frames.wrapping_sub(e.mem.i32(range));
        end = frames;
    }
    if count <= 0 {
        return;
    }
    let wanted = e.mem.u32(range + 4);
    let allocator = heap_allocator(e);
    reserve_at_least(e, allocator, starts, wanted, 4);
    let size = e.mem.u32(starts + 4);
    let data = e.mem.u32(starts);
    let missing = wanted.wrapping_sub(size) as i32;
    let mut at = data.wrapping_add(size.wrapping_mul(4));
    for _ in 0..missing.max(0) {
        e.mem.set_u32(at, 0);
        at = at.wrapping_add(4);
    }
    e.mem.set_u32(starts + 4, wanted);
    e.mem.set_u32(max_out, 0);
    let mut frame = e.mem.i32(range);
    if frame < end {
        let records = e.mem.u32(e.mem.u32(infos));
        let mut record = records
            .wrapping_add((frame as u32).wrapping_mul(0x24))
            .wrapping_add(4);
        loop {
            let slot = frame.wrapping_sub(e.mem.i32(range)) as u32;
            let selector = if e.mem.u32(record + 8) == 0 {
                e.mem.u32(record)
            } else {
                e.mem.u32(record + 4)
            };
            let out = e.mem.u32(starts);
            e.mem.set_u32(
                out.wrapping_add(slot.wrapping_mul(4)),
                store_float(x87_load32(e.mem.u32(START_UNSET))),
            );
            let mut thread = 0i32;
            while thread < thread_count {
                let tree = e.mem.u32(
                    e.mem
                        .u32(trees)
                        .wrapping_add((thread as u32).wrapping_mul(4)),
                );
                let slots = e.mem.u32(tree + CHILDREN);
                let node = e
                    .mem
                    .u32(slots.wrapping_add((frame as u32).wrapping_mul(4)));
                let list = node + CHILDREN;
                if e.mem.i32(node + CHILDREN + 4) > 0 {
                    let mut index = 0u32;
                    loop {
                        let child = e
                            .mem
                            .u32(e.mem.u32(list).wrapping_add(index.wrapping_mul(4)));
                        let start = through_float(quiet_f64(e.mem.f64(child + START_TIME)));
                        let out = e.mem.u32(starts).wrapping_add(slot.wrapping_mul(4));
                        let current = through_float(x87_load32(e.mem.u32(out)));
                        let lowest = if current > start { start } else { current };
                        e.mem.set_u32(out, store_float(through_float(lowest)));
                        index += 1;
                        if (index as i32) >= e.mem.i32(list + 4) {
                            break;
                        }
                    }
                    let mut index = 0u32;
                    while (index as i32) < e.mem.i32(list + 4) {
                        let child = e
                            .mem
                            .u32(e.mem.u32(list).wrapping_add(index.wrapping_mul(4)));
                        let value =
                            x87_load32(e.mem.u32(child.wrapping_add(selector.wrapping_mul(4))));
                        let later = rounded(value + e.mem.f64(child + START_TIME));
                        let out = e.mem.u32(starts).wrapping_add(slot.wrapping_mul(4));
                        let length = rounded(later - x87_m32(e.mem.u32(out)));
                        let length = through_float(length);
                        let longest = through_float(x87_load32(e.mem.u32(max_out)));
                        let kept = if longest < length { length } else { longest };
                        e.mem.set_u32(max_out, store_float(through_float(kept)));
                        index += 1;
                    }
                }
                thread += 1;
            }
            record = record.wrapping_add(0x24);
            frame = frame.wrapping_add(1);
            if frame >= end {
                break;
            }
        }
    }
    let padding = e.mem.u32(range + 0x1c);
    if 0.0 < x87_m32(padding) {
        let first = e.mem.i32(range);
        let mut frame = first;
        if end.wrapping_sub(first) >= 4 {
            let stop = end.wrapping_sub(3);
            loop {
                for lane in 0..4i32 {
                    let index = frame.wrapping_add(lane).wrapping_sub(e.mem.i32(range)) as u32;
                    let out = e.mem.u32(starts).wrapping_add(index.wrapping_mul(4));
                    let current = e.mem.u32(out);
                    let sum = if lane < 2 {
                        rounded(x87_load32(padding) + x87_m32(current))
                    } else {
                        rounded(x87_load32(current) + x87_m32(padding))
                    };
                    e.mem.set_u32(out, store_float(sum));
                }
                frame = frame.wrapping_add(4);
                if frame >= stop {
                    break;
                }
            }
        }
        while frame < end {
            let index = frame.wrapping_sub(e.mem.i32(range)) as u32;
            let out = e.mem.u32(starts).wrapping_add(index.wrapping_mul(4));
            let sum = rounded(x87_load32(padding) + x87_m32(e.mem.u32(out)));
            e.mem.set_u32(out, store_float(sum));
            frame = frame.wrapping_add(1);
        }
    }
    let fixed = e.mem.u32(range + 0x18);
    if 0.0 < x87_m32(fixed) {
        e.mem.set_u32(max_out, store_float(x87_load32(fixed)));
        return;
    }
    if count != 1 {
        return;
    }
    let quotient = rounded(x87_load32(e.mem.u32(max_out)) / e.mem.f64(THOUSAND));
    let mut bits = fistp_truncated_low_word(quotient);
    for shift in [1u32, 2, 4, 8, 16] {
        bits |= bits >> shift;
    }
    let power = bits.wrapping_add(1);
    let smooth = x87_load32(e.mem.u32(SMOOTH_LIMIT));
    let quarter = store_float(rounded(e.mem.f64(QUARTER) * smooth));
    let scaled = store_float(rounded(e.mem.f64(THOUSAND) * fild_unsigned(e, power)));
    let excess = store_float(rounded(x87_load32(scaled) - smooth));
    let (excess_value, quarter_value) = (x87_load32(excess), x87_load32(quarter));
    let step = if excess_value > quarter_value {
        quarter_value
    } else {
        excess_value
    };
    let step = store_float(step);
    let moved = store_float(rounded(
        smooth + rounded(x87_load32(step) * e.mem.f64(SMOOTHING)),
    ));
    e.mem.set_u32(max_out, store_float(x87_load32(moved)));
    let moved = x87_load32(moved);
    let limit = if moved < e.mem.f64(LIMIT_FLOOR_DOUBLE) {
        store_float(x87_load32(e.mem.u32(LIMIT_FLOOR_FLOAT)))
    } else {
        store_float(moved)
    };
    e.mem.set_u32(max_out, store_float(x87_load32(limit)));
    e.mem.set_u32(SMOOTH_LIMIT, store_float(x87_load32(limit)));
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
