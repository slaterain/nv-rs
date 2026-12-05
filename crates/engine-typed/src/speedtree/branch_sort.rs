//! Branch-pointer introsort and its partition, insertion and heap operations, ordered by
//! the float key at +0x34. NaNs compare unordered as the executable's FCOMPP status test does.
//! Also the three/six-word range operations and the word vector's allocation and lifetime.
//! Float comparisons are exact under either thread's control word; no arithmetic is performed.
//! Destructor-only and catch-and-rethrow frames are not translated (ADR-0013).

use super::branch::OPERATOR_DELETE;
use super::frond_vectors::allocate_elements;
use super::{run_00b0eca0, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

const MEMMOVE_S: u32 = 0x00ec_7ce3;
const ALLOCATE_PROXY: u32 = 0x0044_d670;

/// Clears the vector's first, last and end pointers.
fn clear_pointers(e: &mut Engine, vector: u32) {
    for offset in [0x0c, 0x10, 0x14] {
        e.mem.set_u32(vector + offset, 0);
    }
}

/// The first pointer of a word vector.
fn first_of(e: &Engine, vector: u32) -> u32 {
    e.mem.u32(vector + 0x0c)
}

/// The checked byte move used by the word ranges.
fn move_bytes(e: &mut Engine, target: u32, source: u32, count: u32) {
    e.call(MEMMOVE_S, &args![target, count, source, count]);
}

/// The backward copy of three-word elements (first, last, destination end, three flags).
const VEC3_RANGE_BACKWARD: u32 = 0x00b2_48c0;

/// The most 32-bit elements a vector can hold (`0x3fffffff`, `max_size`).
const WORD_LIMIT: u32 = 0x3fff_ffff;

/// The sort key of the element whose pointer is stored at `slot`: the `float` at offset
/// `0x34` of the element (`CIdvBranch::m_fFuzzyVolume` in the branch builder's layout).
fn key(e: &Engine, slot: u32) -> f32 {
    e.mem.f32(e.mem.u32(slot).wrapping_add(0x34))
}

/// The comparison of the element pointers stored at `lhs` and `rhs`: the key of `lhs` is less
/// than the key of `rhs` (the key of `rhs` is the first `FLD`, the key of `lhs` the second).
fn precedes(e: &Engine, lhs: u32, rhs: u32) -> bool {
    key(e, lhs) < key(e, rhs)
}

/// The key of an element pointer that is held by value rather than stored at an address.
fn key_of_element(e: &Engine, element: u32) -> f32 {
    e.mem.f32(element.wrapping_add(0x34))
}

/// Exchanges the element pointers stored at `x` and `y`.
fn swap_slots(e: &mut Engine, x: u32, y: u32) {
    let first = e.mem.u32(x);
    let second = e.mem.u32(y);
    e.mem.set_u32(x, second);
    e.mem.set_u32(y, first);
}

/// `std::iter_swap` as the exe inlines it: nothing when the two slots are the same address
/// (the code tests this twice in a row).
fn swap_if_different(e: &mut Engine, x: u32, y: u32) {
    if x != y {
        swap_slots(e, x, y);
    }
}

// Typed from 00b169c0
/// Forwards a three-word element range and destination end to the backward copy loop, with three
/// unused flag words. Returns the destination start.
pub fn copy_vec3s_backward(e: &mut Engine, first: u32, last: u32, dest: u32) -> u32 {
    e.call(
        VEC3_RANGE_BACKWARD,
        &args![first, last, dest, 0u32, 0u32, 0u32],
    )
    .u32()
}

// Typed from 00b16a10
/// Forwards a six-word element range and destination end to its backward copy loop, with three
/// unused flag words. Returns the destination start.
pub fn copy_six_words_backward(e: &mut Engine, first: u32, last: u32, dest_end: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b1_6ec0,
        uninit_six_words_backward(e, first, last, dest_end, 0, 0, 0)
    )
}

// Typed from 00b16a60
/// Copies a positive signed count of words backwards through memmove_s and returns the
/// destination start. Empty or reversed ranges skip the move.
pub fn copy_words_backward(e: &mut Engine, first: u32, last: u32, dest_end: u32) -> u32 {
    let count = last.wrapping_sub(first) as i32 >> 2;
    let start = dest_end.wrapping_sub((count as u32).wrapping_shl(2));
    if count > 0 {
        move_bytes(e, start, first, (count as u32).wrapping_shl(2));
    }
    start
}

// Typed from 00b16b00
/// Allocates `count` words, including a zero-byte request. Throws bad_alloc if the byte size
/// overflows; the hint is unread.
pub fn allocate_words(e: &mut Engine, count: u32, _unused_1: u32) -> u32 {
    allocate_elements(e, count, 4)
}

// Typed from 00b16b60
/// Introsorts branch pointers in descending float-key order. Partitions ranges over 32 elements,
/// recursing into the smaller side; reduces the depth budget to `ideal / 2 + ideal / 4`.
/// Finishes by heap sort when spent, otherwise insertion sort.
pub fn sort_branches(e: &mut Engine, first: u32, last: u32, ideal: i32, pred: u8) {
    let mut first = first;
    let mut last = last;
    let mut ideal = ideal;
    let mut count = last.wrapping_sub(first) as i32 >> 2;
    while count > 0x20 && ideal > 0 {
        let (middle_first, middle_last) = e.with_stack(8, |e, pair| {
            typed_call!(
                FAMILY,
                0x00b1_6f70,
                partition_branches(e, pair, first, last, pred)
            );
            (e.mem.u32(pair.addr()), e.mem.u32(pair.addr() + 4))
        });
        let half = ideal / 2;
        ideal = half / 2 + half;
        if (middle_first.wrapping_sub(first) as i32 >> 2)
            < (last.wrapping_sub(middle_last) as i32 >> 2)
        {
            typed_call!(
                FAMILY,
                0x00b1_6b60,
                sort_branches(e, first, middle_first, ideal, pred)
            );
            first = middle_last;
        } else {
            typed_call!(
                FAMILY,
                0x00b1_6b60,
                sort_branches(e, middle_last, last, ideal, pred)
            );
            last = middle_first;
        }
        count = last.wrapping_sub(first) as i32 >> 2;
    }
    if count > 0x20 {
        typed_call!(FAMILY, 0x00b1_74c0, make_heap(e, first, last, pred));
        let mut cursor = last;
        while (cursor.wrapping_sub(first) as i32 >> 2) > 1 {
            typed_call!(FAMILY, 0x00b1_7a60, pop_heap(e, first, cursor, pred));
            cursor = cursor.wrapping_sub(4);
        }
    } else if count > 1 {
        typed_call!(
            FAMILY,
            0x00b1_7630,
            insertion_sort(e, first, last, u32::from(pred), 0)
        );
    }
}

// Typed from 00b16cd0
/// Constructs `count` six-word elements from `value`. A null destination skips that element but
/// still advances. The allocator and flag words are unread.
pub fn fill_six_words(
    e: &mut Engine,
    dest: u32,
    count: u32,
    value: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    let mut remaining = count;
    let mut target = dest;
    while remaining != 0 {
        if target != 0 {
            for word in 0..6 {
                let copied = e.mem.u32(value + 4 * word);
                e.mem.set_u32(target + 4 * word, copied);
            }
        }
        remaining -= 1;
        target = target.wrapping_add(0x18);
    }
}

// Typed from 00b16dc0
/// Forwards a three-word element range to its uninitialized copy with the allocator and two
/// unused flag words. Returns the destination end.
pub fn copy_vec3s(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b1_7b40,
        uninit_vec3s(e, first, last, dest, allocator, 0, 0)
    )
}

// Typed from 00b16e40
/// Forwards a six-word element range to its uninitialized copy with the allocator and two unused
/// flag words. Returns the destination end.
pub fn copy_vectors(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b1_7c20,
        uninit_vectors(e, first, last, dest, allocator, 0, 0)
    )
}

// Typed from 00b16ec0
/// Copies six-word elements last to first, each word in ascending order, and returns the
/// destination start. The allocator and flag words are unread.
pub fn uninit_six_words_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest_end: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let start =
        dest_end.wrapping_sub(((last.wrapping_sub(first) as i32 / 0x18) as u32).wrapping_mul(0x18));
    let mut source = last;
    let mut target = dest_end;
    while first != source {
        source = source.wrapping_sub(0x18);
        target = target.wrapping_sub(0x18);
        for word in 0..6 {
            let copied = e.mem.u32(source + 4 * word);
            e.mem.set_u32(target + 4 * word, copied);
        }
    }
    start
}

// Typed from 00b16f70
/// Partitions branch pointers around the median pivot, expanding the equal-key run and exchanging
/// out-of-order elements on either side. Stores the start and end of the equal run in `out`,
/// which it returns. Unordered comparisons are false.
pub fn partition_branches(e: &mut Engine, out: Ptr, first: u32, last: u32, pred: u8) -> Ptr {
    let count = last.wrapping_sub(first) as i32 >> 2;
    let middle = first.wrapping_add(((count / 2) as u32).wrapping_mul(4));
    typed_call!(
        FAMILY,
        0x00b1_7530,
        choose_pivot(e, first, middle, last.wrapping_sub(4), pred)
    );
    let mut a = middle;
    let mut b = a.wrapping_add(4);
    while first < a && !precedes(e, a, a.wrapping_sub(4)) && !precedes(e, a.wrapping_sub(4), a) {
        a = a.wrapping_sub(4);
    }
    while b < last && !precedes(e, a, b) && !precedes(e, b, a) {
        b = b.wrapping_add(4);
    }
    let mut c = b;
    let mut d = a;
    loop {
        while c < last {
            if precedes(e, c, a) {
                c = c.wrapping_add(4);
                continue;
            }
            if precedes(e, a, c) {
                break;
            }
            let previous = b;
            b = b.wrapping_add(4);
            swap_if_different(e, previous, c);
            c = c.wrapping_add(4);
        }
        while first < d {
            if precedes(e, a, d.wrapping_sub(4)) {
                d = d.wrapping_sub(4);
                continue;
            }
            if precedes(e, d.wrapping_sub(4), a) {
                break;
            }
            a = a.wrapping_sub(4);
            swap_if_different(e, a, d.wrapping_sub(4));
            d = d.wrapping_sub(4);
        }
        if d == first && c == last {
            e.mem.set_u32(out.addr(), a);
            e.mem.set_u32(out.addr() + 4, b);
            return out;
        }
        if d == first {
            if b != c {
                swap_if_different(e, a, b);
            }
            b = b.wrapping_add(4);
            let old_a = a;
            let old_c = c;
            a = a.wrapping_add(4);
            c = c.wrapping_add(4);
            swap_if_different(e, old_a, old_c);
        } else if c == last {
            d = d.wrapping_sub(4);
            a = a.wrapping_sub(4);
            swap_if_different(e, d, a);
            b = b.wrapping_sub(4);
            swap_if_different(e, a, b);
        } else {
            d = d.wrapping_sub(4);
            swap_if_different(e, c, d);
            c = c.wrapping_add(4);
        }
    }
}

// Typed from 00b174c0
/// Builds a min-heap of branch pointers by adjusting internal nodes from the last parent to the
/// root. Empty and single-element ranges do nothing.
pub fn make_heap(e: &mut Engine, first: u32, last: u32, pred: u8) {
    if (last.wrapping_sub(first) as i32 >> 2) > 1 {
        let bottom = last.wrapping_sub(first) as i32 >> 2;
        let mut hole = bottom / 2;
        while hole > 0 {
            hole -= 1;
            let value = e.mem.u32(first.wrapping_add((hole as u32).wrapping_mul(4)));
            typed_call!(
                FAMILY,
                0x00b1_7980,
                adjust_heap(e, first, hole, bottom, value, pred)
            );
        }
    }
}

// Typed from 00b17530
/// Orders the first, middle and last pointers; when their span exceeds 40 elements, first orders
/// three triples spaced by one eighth of the range, then their middles.
pub fn choose_pivot(e: &mut Engine, first: u32, middle: u32, last: u32, pred: u8) {
    let count = last.wrapping_sub(first) as i32 >> 2;
    if count > 0x28 {
        let next = count.wrapping_add(1);
        let step = (next.wrapping_add((next >> 31) & 7) >> 3) as u32;
        let step_bytes = step.wrapping_mul(4);
        let two_steps_bytes = step.wrapping_mul(8);
        typed_call!(
            FAMILY,
            0x00b1_7850,
            median_three(
                e,
                first,
                first.wrapping_add(step_bytes),
                first.wrapping_add(two_steps_bytes),
                u32::from(pred),
            )
        );
        typed_call!(
            FAMILY,
            0x00b1_7850,
            median_three(
                e,
                middle.wrapping_sub(step_bytes),
                middle,
                middle.wrapping_add(step_bytes),
                u32::from(pred),
            )
        );
        typed_call!(
            FAMILY,
            0x00b1_7850,
            median_three(
                e,
                last.wrapping_sub(two_steps_bytes),
                last.wrapping_sub(step_bytes),
                last,
                u32::from(pred),
            )
        );
        typed_call!(
            FAMILY,
            0x00b1_7850,
            median_three(
                e,
                first.wrapping_add(step_bytes),
                middle,
                last.wrapping_sub(step_bytes),
                u32::from(pred),
            )
        );
    } else {
        typed_call!(
            FAMILY,
            0x00b1_7850,
            median_three(e, first, middle, last, u32::from(pred))
        );
    }
}

// Typed from 00b17630
/// Insertion-sorts branch pointers in descending key order. An element above the first moves to
/// the front through the backward word move; others move up past smaller keys. Empty and single-
/// element ranges do nothing.
pub fn insertion_sort(e: &mut Engine, first: u32, last: u32, _unused_2: u32, _unused_3: u32) {
    if first == last {
        return;
    }
    let mut cursor = first;
    loop {
        cursor = cursor.wrapping_add(4);
        if cursor == last {
            break;
        }
        let mut hole = cursor;
        let value = e.mem.u32(cursor);
        if key(e, first) < key_of_element(e, value) {
            hole = hole.wrapping_add(4);
            typed_call!(
                FAMILY,
                0x00b1_7ac0,
                move_words_backward(e, first, cursor, hole)
            );
            e.mem.set_u32(first, value);
        } else {
            let mut previous = hole;
            loop {
                previous = previous.wrapping_sub(4);
                if key(e, previous) < key_of_element(e, value) {
                    let moved = e.mem.u32(previous);
                    e.mem.set_u32(hole, moved);
                    hole = previous;
                } else {
                    break;
                }
            }
            e.mem.set_u32(hole, value);
        }
    }
}

// Typed from 00b17740
/// Forwards a three-word element range to its uninitialized copy, passing the allocator and two
/// unused flags. Returns the destination end.
pub fn relocate_vec3s(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b1_7b40,
        uninit_vec3s(e, first, last, dest, allocator, 0, 0)
    )
}

// Typed from 00b17790
/// Forwards a six-word element range to its uninitialized copy, passing the allocator and two
/// unused flags. Returns the destination end.
pub fn relocate_vectors(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b1_7c20,
        uninit_vectors(e, first, last, dest, allocator, 0, 0)
    )
}

// Typed from 00b177e0
/// Moves a nonzero unsigned word count through memmove_s and returns the destination end. The
/// element count comes from an arithmetic shift of the byte difference; the allocator is unread.
pub fn uninit_words(e: &mut Engine, first: u32, last: u32, dest: u32, _unused_3: u32) -> u32 {
    let count = last.wrapping_sub(first) as i32 >> 2;
    let end = dest.wrapping_add((count as u32).wrapping_mul(4));
    if count != 0 {
        move_bytes(e, dest, first, (count as u32).wrapping_shl(2));
    }
    end
}

// Typed from 00b17850
/// Orders three branch pointers by descending key, exchanging only distinct slots. NaNs compare
/// unordered and therefore never cause a swap on that comparison.
pub fn median_three(e: &mut Engine, first: u32, second: u32, third: u32, _unused_3: u32) {
    if precedes(e, first, second) && second != first {
        swap_slots(e, second, first);
    }
    if precedes(e, second, third) && third != second {
        swap_slots(e, third, second);
    }
    if precedes(e, first, second) && second != first {
        swap_slots(e, second, first);
    }
}

// Typed from 00b17980
/// Promotes the smaller-keyed child into the hole until the bottom, including a lone last child,
/// then pushes the held value up as far as the original hole.
pub fn adjust_heap(e: &mut Engine, first: u32, hole: i32, bottom: i32, value: u32, pred: u8) {
    let top = hole;
    let mut hole = hole;
    let mut child = hole.wrapping_mul(2).wrapping_add(2);
    let slot = |index: i32| first.wrapping_add((index as u32).wrapping_mul(4));
    while child < bottom {
        if precedes(e, slot(child.wrapping_sub(1)), slot(child)) {
            child = child.wrapping_sub(1);
        }
        let moved = e.mem.u32(slot(child));
        e.mem.set_u32(slot(hole), moved);
        hole = child;
        child = child.wrapping_mul(2).wrapping_add(2);
    }
    if child == bottom {
        let moved = e.mem.u32(slot(bottom.wrapping_sub(1)));
        e.mem.set_u32(slot(hole), moved);
        hole = bottom.wrapping_sub(1);
    }
    typed_call!(
        FAMILY,
        0x00b1_7d10,
        push_heap(e, first, hole, top, value, pred)
    );
}

// Typed from 00b17a60
/// Moves the root of a branch-pointer heap to its last slot and adjusts the remaining heap with
/// the held last element. Empty and single-element ranges do nothing.
pub fn pop_heap(e: &mut Engine, first: u32, last: u32, pred: u8) {
    if (last.wrapping_sub(first) as i32 >> 2) > 1 {
        let value = e.mem.u32(last.wrapping_sub(4));
        let top = e.mem.u32(first);
        e.mem.set_u32(last.wrapping_sub(4), top);
        let bottom = last.wrapping_sub(4).wrapping_sub(first) as i32 >> 2;
        typed_call!(
            FAMILY,
            0x00b1_7980,
            adjust_heap(e, first, 0, bottom, value, pred)
        );
    }
}

// Typed from 00b17ac0
/// Copies a positive signed count of words backwards through memmove_s and returns the
/// destination start. Empty or reversed ranges skip the move.
pub fn move_words_backward(e: &mut Engine, first: u32, last: u32, dest_end: u32) -> u32 {
    let count = last.wrapping_sub(first) as i32 >> 2;
    let start = dest_end.wrapping_sub((count as u32).wrapping_shl(2));
    if count > 0 {
        move_bytes(e, start, first, (count as u32).wrapping_shl(2));
    }
    start
}

// Typed from 00b17b40
/// Copies three-word elements forwards, reading and storing one word at a time. A null
/// destination skips the element but still advances. Returns the destination end; allocator and
/// flag words are unread.
pub fn uninit_vec3s(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut source = first;
    let mut target = dest;
    while source != last {
        if target != 0 {
            for word in 0..3 {
                let copied = e.mem.u32(source + 4 * word);
                e.mem.set_u32(target + 4 * word, copied);
            }
        }
        target = target.wrapping_add(0xC);
        source = source.wrapping_add(0xC);
    }
    target
}

// Typed from 00b17c20
/// Copies six-word elements forwards, reading and storing one word at a time. A null destination
/// skips the element but still advances. Returns the destination end; allocator and flag words
/// are unread.
pub fn uninit_vectors(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut source = first;
    let mut target = dest;
    while source != last {
        if target != 0 {
            for word in 0..6 {
                let copied = e.mem.u32(source + 4 * word);
                e.mem.set_u32(target + 4 * word, copied);
            }
        }
        target = target.wrapping_add(0x18);
        source = source.wrapping_add(0x18);
    }
    target
}

// Typed from 00b17d10
/// Moves a held branch pointer up from `hole` while its key is below its parent's, stopping at
/// `top` or an ordered/equal parent; stores the value in the final hole.
pub fn push_heap(e: &mut Engine, first: u32, hole: i32, top: i32, value: u32, _unused_4: u8) {
    let slot = |index: i32| first.wrapping_add((index as u32).wrapping_mul(4));
    let mut hole = hole;
    loop {
        let parent = hole.wrapping_sub(1) / 2;
        if top >= hole {
            break;
        }
        if key_of_element(e, value) < key(e, slot(parent)) {
            let moved = e.mem.u32(slot(parent));
            e.mem.set_u32(slot(hole), moved);
            hole = parent;
        } else {
            break;
        }
    }
    e.mem.set_u32(slot(hole), value);
}

// Typed from 00b17db0
/// Constructs the checked-iterator proxy and buys zero words, clearing the first, last and end
/// pointers. Returns `this`.
pub fn construct_word_vector(e: &mut Engine, this: Ptr) -> Ptr {
    let proxy = e.call(ALLOCATE_PROXY, &args![1u32, 0u32]).u32();
    if proxy != 0 {
        e.mem.set_u32(proxy, this.addr());
    }
    e.mem.set_u32(this.addr(), proxy);
    typed_call!(FAMILY, 0x00b1_7e90, buy_words(e, this, 0));
    this
}

// Typed from 00b17e90
/// Clears the three vector pointers. Zero returns false, a count past max_size throws; otherwise
/// allocates the word storage, sets first/last/end and returns true.
pub fn buy_words(e: &mut Engine, this: Ptr, count: u32) -> bool {
    let v = this.addr();
    clear_pointers(e, v);
    if count == 0 {
        return false;
    }
    let limit = WORD_LIMIT.max(1);
    if limit < count {
        typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
    } else {
        let storage = typed_call!(FAMILY, 0x00b1_6b00, allocate_words(e, count, 0));
        e.mem.set_u32(v + 0x0C, storage);
        e.mem.set_u32(v + 0x10, storage);
        e.mem
            .set_u32(v + 0x14, count.wrapping_mul(4).wrapping_add(storage));
    }
    true
}

// Typed from 00b17f50
/// Releases non-null word storage and clears the first, last and end pointers; leaves the proxy
/// intact.
pub fn tidy_words(e: &mut Engine, this: Ptr) {
    let v = this.addr();
    if first_of(e, v) != 0 {
        let block = first_of(e, v);
        e.call(OPERATOR_DELETE, &args![block]);
    }
    clear_pointers(e, v);
}
