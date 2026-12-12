use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;
const IS_DEGENERATE: u32 = 0x00ce_b8d0;
const RECORD_LESS: u32 = 0x00dd_cda0;
// Typed from 00dde880
pub fn a_degenerate_triangle_clears_the_word_and_answers_true(
    e: &mut Engine,
    key: u32,
    object: Ptr,
    arg_3: u32,
    flags: Ptr,
) -> bool {
    // The exe's frame: the degenerate byte at `+0x17`, the word at `+0x18`, the result at
    // `+0x1c` and the shape buffer at `+0x20`.
    e.with_stack(0x220, |e, frame| {
        let f = frame.addr();
        let container = e.vcall(object.addr(), 0x10, &args![]).u32();
        let shape = e.vcall(container, 0x14, &args![key, f + 0x20]).u32();
        let tolerance = x87_quiet_bits(e.mem.u32(DEGENERATE_TOLERANCE));
        let degenerate_byte = e
            .call(
                IS_DEGENERATE,
                &args![
                    f + 0x17,
                    shape.wrapping_add(0x20),
                    shape.wrapping_add(0x30),
                    shape.wrapping_add(0x40),
                    tolerance
                ],
            )
            .u32();
        if e.mem.u8(degenerate_byte) != 0 {
            e.mem.set_u16(flags.addr(), 0);
            return true;
        }
        e.mem.set_u32(f + 0x18, 0);
        e.mem.set_u32(f + 0x1c, 0);
        for vertex in 0..3 {
            let welded = e
                .call(
                    0x00dd_e4c0,
                    &args![object, shape, key, vertex, arg_3, Ptr::<()>::new(f + 0x18)],
                )
                .bool();
            if welded {
                e.mem.set_u32(f + 0x1c, 1);
            }
        }
        let word = e.mem.u16(f + 0x18);
        e.mem.set_u16(flags.addr(), word);
        e.mem.u32(f + 0x1c) != 0
    })
}

// Typed from 00ddeb70
pub fn the_quicksort_orders_records_by_their_third_float(
    e: &mut Engine,
    data: u32,
    low: i32,
    high: i32,
    _unused_4: u32,
) {
    visit_the_quicksort_orders_records_by_their_third_float(e, data, low, high, _unused_4)
}

fn visit_the_quicksort_orders_records_by_their_third_float(
    e: &mut Engine,
    data: u32,
    low: i32,
    high: i32,
    _unused_4: u32,
) {
    // The exe's frame: the two result bytes at `+0xe` / `+0xf`, the pivot at `+0x10` and a
    // spare record at `+0x24`.
    e.with_stack(0x30, |e, frame| {
        let f = frame.addr();
        let record = |index: i32| data.wrapping_add((index as u32).wrapping_mul(12));
        let mut low = low;
        loop {
            let mut i = low;
            let mut j = high;
            let middle = record(low.wrapping_add(high) >> 1);
            for word in 0..3 {
                let value = e.mem.u32(middle + 4 * word);
                e.mem.set_u32(f + 0x10 + 4 * word, value);
            }
            loop {
                let mut at = record(i);
                let mut less = e.call(RECORD_LESS, &args![f + 0xe, at, f + 0x10]).u32();
                while e.mem.u8(less) != 0 {
                    at = at.wrapping_add(12);
                    i = i.wrapping_add(1);
                    less = e.call(RECORD_LESS, &args![f + 0xe, at, f + 0x10]).u32();
                }
                let mut at = record(j);
                let mut less = e.call(RECORD_LESS, &args![f + 0xf, f + 0x10, at]).u32();
                while e.mem.u8(less) != 0 {
                    at = at.wrapping_sub(12);
                    less = e.call(RECORD_LESS, &args![f + 0xf, f + 0x10, at]).u32();
                    j = j.wrapping_sub(1);
                }
                if j < i {
                    break;
                }
                if j != i {
                    let upper = record(j);
                    let lower = record(i);
                    let first = e.mem.u32(upper);
                    let second = e.mem.u32(upper + 4);
                    let third = e.mem.u32(upper + 8);
                    e.mem.set_u32(f + 0x24, second);
                    e.mem.set_u32(f + 0x28, third);
                    for word in 0..3 {
                        let value = e.mem.u32(lower + 4 * word);
                        e.mem.set_u32(upper + 4 * word, value);
                    }
                    let second = e.mem.u32(f + 0x24);
                    let third = e.mem.u32(f + 0x28);
                    e.mem.set_u32(lower, first);
                    e.mem.set_u32(lower + 4, second);
                    e.mem.set_u32(lower + 8, third);
                }
                j = j.wrapping_sub(1);
                i = i.wrapping_add(1);
                if i > j {
                    break;
                }
            }
            if low < j {
                visit_the_quicksort_orders_records_by_their_third_float(e, data, low, j, _unused_4);
            }
            if i < high {
                low = i;
                continue;
            }
            break;
        }
    });
}

// Typed from 00ddecd0
pub fn insert_at_is_a_splice_without_deletion_and_insert_one_adds_a_record(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    source: u32,
) {
    typed_call!(FAMILY,0x00dd_ecb0, crate::havok::service_ops::support_101_welding_with_a_record_builds_the_array_and_gives_the_cursor_back::insert_at_is_a_splice_without_deletion_and_insert_one_adds_a_record(e, this, allocator, index, source, 1i32));
}
