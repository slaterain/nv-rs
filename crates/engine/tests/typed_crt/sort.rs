//! `qsort` and its two helpers (`engine_typed::crt::sort`), each against its translation.
//!
//! What stands in, besides the family's [`world`]: the comparison function, which orders the
//! elements by their first byte, signed (its words compare as calls). The elements sit in [`OUT`], filled
//! from a pattern the case picks.

use super::*;
use engine_typed::crt::sort;

/// The comparison function the sorts are given.
const COMPARE: u32 = 0x0400_0300;

/// The elements' first bytes for a pattern: rising, falling, all equal, scattered, and three values
/// repeated.
fn fill(e: &mut Engine, pattern: u32) {
    for i in 0..0x200u32 {
        let byte = match pattern {
            0 => i,
            1 => 0x1ff - i,
            2 => 7,
            3 => i.wrapping_mul(0x9e37_79b9) >> 24,
            _ => i % 3,
        };
        e.mem.set_u8(OUT + i, byte as u8);
    }
}

/// The family's world, the elements and the comparison function.
fn sort_world(e: &mut Engine, pattern: u32) {
    world(e);
    fill(e, pattern);
    e.register(COMPARE, |e, a| {
        let order = i32::from(e.mem.u8(a[0]) as i8) - i32::from(e.mem.u8(a[1]) as i8);
        ret(order as u32)
    });
}

/// The same element, either one first, overlapping ones, and sizes from none up.
#[test]
fn qsort_swap() {
    Diff::new(entry!(0x00ec_6e60, sort::qsort_swap(u32, u32, u32)))
        .common()
        .inputs(&[
            Input::Of(&[OUT, OUT + 4]),
            Input::Of(&[OUT, OUT + 8, OUT + 3]),
            Input::Of(&[0, 1, 4, 7]),
        ])
        .setup(|e, case| {
            sort_world(e, 3);
            case.words()
        })
        .run()
        .assert_same();
}

/// No element (the last below the first), one, two and up to eight, of one and of four bytes, in
/// each pattern.
#[test]
fn shortsort() {
    Diff::new(entry!(0x00ec_6e90, sort::shortsort(u32, u32, u32, u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 5, 8]),
            Input::Of(&[1, 4]),
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, case| {
            sort_world(e, case.word(2));
            let width = case.word(1);
            let lo = OUT + 0x10;
            let hi = (lo + case.word(0) * width).wrapping_sub(width);
            vec![hi, lo, width, COMPARE]
        })
        .run()
        .assert_same();
}

/// The invalid arguments (a null base with elements, a size of 0, no comparison function), fewer
/// than two elements, a range `shortsort` takes whole, and ranges that partition, in each pattern.
#[test]
fn qsort() {
    Diff::new(entry!(0x00ec_6f20, sort::qsort(u32, u32, u32, u32)))
        .common()
        .max_cases(320)
        .inputs(&[
            Input::Of(&[OUT, 0]),
            Input::Of(&[0, 1, 2, 9, 20, 40, 0x80]),
            Input::Of(&[1, 4, 0]),
            Input::Of(&[COMPARE, 0]),
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, case| {
            sort_world(e, case.word(4));
            case.words()[..4].to_vec()
        })
        .run()
        .assert_same();
}
