//! The quicksort of the translation's `units/crt/sort.rs` (batch core-012, LIBCMT's `qsort.c` of
//! MSVC 2008): `_qsort` with its two helpers, `swap` (here `qsort_swap`, since other typed code
//! calls helpers and parameters named `swap`) and `shortsort`, which take their arguments in
//! registers (`swap`: `EAX`, `ECX`, `EDX`; `shortsort`: `EAX`, then three stack words), registered
//! as their translations are, the register words first.
//!
//! The element exchanges `_qsort` and `shortsort` make inline are kept as the exe's byte loops, and
//! `_qsort`'s partition loop as its jump targets ([`Step`]). The comparison function is the caller's
//! and is called by address; `_errno` and the invalid-parameter report are this family's.

use super::{math, runtime, signed, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `errno`'s `EINVAL`.
const EINVAL: u32 = 0x16;
/// The longest range `_qsort` hands to `shortsort`.
const SHORT_RANGE: u32 = 8;

/// The bytes of the `width`-byte elements at `at` and `at + distance` exchanged one at a time from
/// the first up, the byte at `at + distance` stored first (`shortsort`'s inline exchange).
fn exchange_from_far(e: &mut Engine, at: u32, distance: u32, width: u32) {
    let mut at = at;
    let mut left = width;
    loop {
        let near = e.mem.u8(at);
        let far = e.mem.u8(distance.wrapping_add(at));
        e.mem.set_u8(distance.wrapping_add(at), near);
        left = left.wrapping_sub(1);
        e.mem.set_u8(at, far);
        at = at.wrapping_add(1);
        if left == 0 {
            break;
        }
    }
}

// Typed from 00ec6e60
/// `swap`, registers only: `EAX` and `ECX` the two elements, `EDX` their size. Unless the two are
/// the same address or the size is 0, the bytes are exchanged one at a time from the first up (the
/// byte of `ECX` stored at `EAX` first).
pub fn qsort_swap(e: &mut Engine, a: u32, b: u32, width: u32) {
    if a == b || width == 0 {
        return;
    }
    let (mut a, mut b, mut left) = (a, b, width);
    loop {
        let from_b = e.mem.u8(b);
        let from_a = e.mem.u8(a);
        e.mem.set_u8(a, from_b);
        left = left.wrapping_sub(1);
        e.mem.set_u8(b, from_a);
        a = a.wrapping_add(1);
        b = b.wrapping_add(1);
        if left == 0 {
            break;
        }
    }
}

// Typed from 00ec6e90
/// `shortsort`: `EAX` the last element, then cdecl the first element, the element size and the
/// comparison function. A selection sort from the top: while the last element is above the first
/// (unsigned), the largest of the elements up to it is found (each element from the second up is
/// compared with the largest so far, `compare(element, largest)`; a positive result, signed, makes
/// it the largest) and, unless it is the last one or the size is 0, its bytes are exchanged with
/// the last's; then the last element moves down one.
pub fn shortsort(e: &mut Engine, hi: u32, lo: u32, width: u32, compare: u32) {
    let mut hi = hi;
    if hi <= lo {
        return;
    }
    let second = lo.wrapping_add(width);
    loop {
        let mut max = lo;
        let mut p = second;
        while p <= hi {
            if e.call(compare, &args![p, max]).i32() > 0 {
                max = p;
            }
            p = p.wrapping_add(width);
        }
        if max != hi && width != 0 {
            exchange_from_far(e, hi, max.wrapping_sub(hi), width);
        }
        hi = hi.wrapping_sub(width);
        if hi <= lo {
            break;
        }
    }
}

/// Where `_qsort`'s partition loop goes on (its jump targets).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    /// `00ec6fa8`: a new range.
    Range,
    /// `00ec7020`: the scan from the low end, while the middle is above it.
    ScanLow,
    /// `00ec7040`: the scan from the low end above the middle.
    ScanLowAbove,
    /// `00ec7054`: the scan from the high end.
    ScanHigh,
    /// `00ec7141`: the next range from the stack.
    Pop,
}

/// `compare(a, b)`, signed.
fn compare_at(e: &mut Engine, compare: u32, a: u32, b: u32) -> i32 {
    e.call(compare, &args![a, b]).i32()
}

/// `errno` set to `EINVAL` and the invalid-parameter report called with five zeros.
fn invalid(e: &mut Engine) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), EINVAL);
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

// Typed from 00ec6f20
/// `_qsort`, cdecl: base, element count, element size, comparison function (cdecl, two element
/// addresses).
///
/// A null base with a nonzero count, a size of 0 or a null comparison function sets `errno` to
/// `EINVAL` and reports the invalid parameter. Fewer than two elements do nothing. Otherwise the
/// range from the base to the last element is sorted: a range of at most 8 elements goes to
/// `shortsort`; a longer one takes the middle element, orders the first, middle and last with three
/// compares and `swap`s and partitions: the low cursor moves up over elements that compare at or
/// below the middle (first up to the middle, then up to the last element), the high cursor down
/// over those above it (down to the middle); while they have not crossed the two are exchanged byte
/// by byte (the middle follows an exchanged element). Then the high cursor moves back down over
/// elements equal to the middle (to the middle, then to the first element), and of the two parts
/// (their sizes compared signed) the larger is pushed on the frame's 30-entry stacks and the
/// smaller sorted next; a part of one element is neither. When nothing is left the next range is
/// popped, until the stack is empty. The stack stays below 30 deep, so it is kept as a list.
pub fn qsort(e: &mut Engine, base: u32, num: u32, width: u32, compare: u32) {
    if (base == 0 && num != 0) || width == 0 || compare == 0 {
        invalid(e);
        return;
    }
    if num < 2 {
        return;
    }
    let mut lo = base;
    let mut hi = num.wrapping_sub(1).wrapping_mul(width).wrapping_add(base);
    let mut stack: Vec<(u32, u32)> = Vec::new();
    let (mut loguy, mut higuy, mut mid) = (0u32, 0u32, 0u32);
    let mut step = Step::Range;
    loop {
        match step {
            Step::Range => {
                let size = hi.wrapping_sub(lo) / width + 1;
                if size <= SHORT_RANGE {
                    typed_call!(FAMILY, 0x00ec_6e90, shortsort(e, hi, lo, width, compare));
                    step = Step::Pop;
                    continue;
                }
                mid = (size >> 1).wrapping_mul(width).wrapping_add(lo);
                for (a, b) in [(lo, mid), (lo, hi), (mid, hi)] {
                    if compare_at(e, compare, a, b) > 0 {
                        typed_call!(FAMILY, 0x00ec_6e60, qsort_swap(e, a, b, width));
                    }
                }
                loguy = lo;
                higuy = hi;
                step = Step::ScanLow;
            }
            Step::ScanLow => {
                step = Step::ScanLowAbove;
                if mid > loguy {
                    loop {
                        loguy = loguy.wrapping_add(width);
                        if loguy >= mid {
                            break;
                        }
                        if compare_at(e, compare, loguy, mid) > 0 {
                            if mid > loguy {
                                step = Step::ScanHigh;
                            }
                            break;
                        }
                    }
                }
            }
            Step::ScanLowAbove => {
                loop {
                    loguy = loguy.wrapping_add(width);
                    if loguy > hi || compare_at(e, compare, loguy, mid) > 0 {
                        break;
                    }
                }
                step = Step::ScanHigh;
            }
            Step::ScanHigh => {
                loop {
                    higuy = higuy.wrapping_sub(width);
                    if higuy <= mid || compare_at(e, compare, higuy, mid) <= 0 {
                        break;
                    }
                }
                if loguy <= higuy {
                    if loguy != higuy {
                        exchange_near_first(e, higuy, loguy.wrapping_sub(higuy), width);
                    }
                    if mid == higuy {
                        mid = loguy;
                    }
                    step = Step::ScanLow;
                    continue;
                }
                higuy = higuy.wrapping_add(width);
                let mut above = false;
                if mid < higuy {
                    loop {
                        higuy = higuy.wrapping_sub(width);
                        if higuy <= mid {
                            break;
                        }
                        if compare_at(e, compare, higuy, mid) != 0 {
                            above = mid < higuy;
                            break;
                        }
                    }
                }
                if !above {
                    loop {
                        higuy = higuy.wrapping_sub(width);
                        if higuy <= lo || compare_at(e, compare, higuy, mid) != 0 {
                            break;
                        }
                    }
                }
                let high_part = signed(hi.wrapping_sub(loguy));
                let low_part = signed(higuy.wrapping_sub(lo));
                if low_part >= high_part {
                    if lo < higuy {
                        stack.push((lo, higuy));
                    }
                    if loguy < hi {
                        lo = loguy;
                        step = Step::Range;
                    } else {
                        step = Step::Pop;
                    }
                } else {
                    if loguy < hi {
                        stack.push((loguy, hi));
                    }
                    if lo < higuy {
                        hi = higuy;
                        step = Step::Range;
                    } else {
                        step = Step::Pop;
                    }
                }
            }
            Step::Pop => match stack.pop() {
                Some((low, high)) => {
                    lo = low;
                    hi = high;
                    step = Step::Range;
                }
                None => return,
            },
        }
    }
}

/// The bytes of the `width`-byte elements at `at` and `at + distance` exchanged one at a time from
/// the first up, the byte at `at` stored first (`_qsort`'s inline exchange at `00ec7072`).
fn exchange_near_first(e: &mut Engine, at: u32, distance: u32, width: u32) {
    let mut at = at;
    let mut left = width;
    loop {
        left = left.wrapping_sub(1);
        let far = e.mem.u8(distance.wrapping_add(at));
        let near = e.mem.u8(at);
        e.mem.set_u8(distance.wrapping_add(at), near);
        e.mem.set_u8(at, far);
        at = at.wrapping_add(1);
        if left == 0 {
            break;
        }
    }
}

/// This file's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_6e60, qsort_swap(u32, u32, u32)),
        entry!(0x00ec_6e90, shortsort(u32, u32, u32, u32)),
        entry!(0x00ec_6f20, qsort(u32, u32, u32, u32)),
    ]
}
