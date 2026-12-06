//! The four-byte word and 0x18-byte flare vector insertions, and their checked iterator operations.

use super::{run_00b0eca0, run_00b32410, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::typed_call;
use engine_core::{args, Engine};

use super::branch::{checked_iterator, INVALID_PARAMETER, OPERATOR_DELETE};
use super::parts_layout::{advance_checked_iterator, StlVector};

const WORD_MAX_COUNT: u32 = 0x3FFF_FFFF;
const FLARE_MAX_COUNT: u32 = 0x0AAA_AAAA;

/// The number of 4-byte elements between two pointers (signed shift).
fn words_between(first: u32, last: u32) -> u32 {
    (last.wrapping_sub(first) as i32 >> 2) as u32
}

/// The number of 0x18-byte elements between two pointers (signed division).
fn flares_between(first: u32, last: u32) -> u32 {
    (last.wrapping_sub(first) as i32 / 0x18) as u32
}

/// Copies one 0x18-byte element as six words.
fn copy_flare(e: &mut Engine, dest: u32, source: u32) {
    for word in 0..6u32 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(dest.wrapping_add(4 * word), value);
    }
}

/// `std::vector<int>::insert(where, value)` of the second 4-byte instance (identified from the
/// code; `thiscall`: the result iterator slot, the iterator's proxy and position and the value's
/// address): remembers the offset of `position` from the first element (0 for an empty vector;
/// the iterators are checked), inserts one copy of `*value` there (`_Insert_n`, `00b16070`,
/// which may reallocate), and writes to `out` the iterator for the same offset in the new
/// storage (an iterator at the first element advanced by the offset, `00b2e330`). Returns `out`.
// Typed from 00b156b0
pub fn insert_word(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    let vector = this.addr();
    let offset = if words_between(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10)) == 0 {
        0
    } else {
        let first = e.mem.u32(vector + 0x0C);
        let own_proxy = checked_iterator(e, vector, first);
        if proxy == 0 || proxy != own_proxy {
            e.call(INVALID_PARAMETER, &args![]);
        }
        words_between(first, position)
    };
    typed_call!(
        FAMILY,
        0x00b1_6070,
        insert_words(e, this, proxy, position, 1, value)
    );
    let first = e.mem.u32(vector + 0x0C);
    let new_proxy = checked_iterator(e, vector, first);
    e.with_stack(8, |e, iterator| {
        e.mem.set_u32(iterator.addr(), new_proxy);
        e.mem.set_u32(iterator.addr() + 4, first);
        typed_call!(
            FAMILY,
            0x00b2_e330,
            super::geometry_storage::advance_words(e, iterator.cast(), offset)
        );
        let advanced_proxy = e.mem.u32(iterator.addr());
        let advanced = e.mem.u32(iterator.addr() + 4);
        e.mem.set_u32(out.addr(), advanced_proxy);
        e.mem.set_u32(out.addr() + 4, advanced);
    });
    out
}

/// Checked insertion of 0x18-byte flare records. A source inside the vector may need a
/// temporary copy. The exception frame is not translated.
// Typed from 00b157e0
pub fn insert_flares(
    e: &mut Engine,
    this: Ptr<StlVector>,
    _unused_1: u32,
    position: u32,
    count: u32,
    value: Ptr,
) {
    let vector = this.addr();
    let first = e.mem.u32(vector + 0x0C);
    let mut capacity = if first == 0 {
        0
    } else {
        flares_between(first, e.mem.u32(vector + 0x14))
    };
    if count == 0 {
        return;
    }
    let size = flares_between(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10));
    if FLARE_MAX_COUNT.wrapping_sub(size) < count {
        typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
        return;
    }
    if capacity < size.wrapping_add(count) {
        capacity = if FLARE_MAX_COUNT.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        let needed =
            flares_between(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10)).wrapping_add(count);
        if capacity < needed {
            capacity = needed;
        }
        let buffer = typed_call!(
            FAMILY,
            0x00b2_3aa0,
            super::frond_vectors::allocate_vectors(e, capacity, 0u32)
        );
        let first = e.mem.u32(vector + 0x0C);
        let mut end = typed_call!(
            FAMILY,
            0x00b1_7790,
            super::branch_sort::relocate_vectors(e, first, position, buffer, vector + 8)
        );
        // The byte after the allocator is an uninitialised stack byte in the exe; zero here.
        typed_call!(
            FAMILY,
            0x00b1_6cd0,
            super::branch_sort::fill_six_words(e, end, count, value.addr(), vector + 8, 0u32, 0u32)
        );
        end = count.wrapping_mul(0x18).wrapping_add(end);
        let last = e.mem.u32(vector + 0x10);
        typed_call!(
            FAMILY,
            0x00b1_7790,
            super::branch_sort::relocate_vectors(e, position, last, end, vector + 8)
        );
        let new_size =
            flares_between(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10)).wrapping_add(count);
        if e.mem.u32(vector + 0x0C) != 0 {
            let mut at = e.mem.u32(vector + 0x0C);
            while at != e.mem.u32(vector + 0x10) {
                at = at.wrapping_add(0x18);
            }
            let old_first = e.mem.u32(vector + 0x0C);
            e.call(OPERATOR_DELETE, &args![old_first]);
        }
        e.mem.set_u32(
            vector + 0x14,
            capacity.wrapping_mul(0x18).wrapping_add(buffer),
        );
        e.mem.set_u32(
            vector + 0x10,
            new_size.wrapping_mul(0x18).wrapping_add(buffer),
        );
        e.mem.set_u32(vector + 0x0C, buffer);
        return;
    }
    let last = e.mem.u32(vector + 0x10);
    let tail = flares_between(position, last);
    let span = count.wrapping_mul(0x18);
    e.with_stack(0x18, |e, local| {
        copy_flare(e, local.addr(), value.addr());
        if tail < count {
            typed_call!(
                FAMILY,
                0x00b1_7790,
                super::branch_sort::relocate_vectors(
                    e,
                    position,
                    last,
                    position.wrapping_add(span),
                    vector + 8
                )
            );
            let last = e.mem.u32(vector + 0x10);
            let tail = flares_between(position, last);
            typed_call!(
                FAMILY,
                0x00b1_6cd0,
                super::branch_sort::fill_six_words(
                    e,
                    last,
                    count.wrapping_sub(tail),
                    local.addr(),
                    vector + 8,
                    0u32,
                    0u32
                )
            );
            let grown = e.mem.u32(vector + 0x10).wrapping_add(span);
            e.mem.set_u32(vector + 0x10, grown);
            let end = e.mem.u32(vector + 0x10).wrapping_sub(span);
            let mut at = position;
            while at != end {
                copy_flare(e, at, local.addr());
                at = at.wrapping_add(0x18);
            }
        } else {
            let moved_from = last.wrapping_sub(span);
            let moved = typed_call!(
                FAMILY,
                0x00b1_6e40,
                super::branch_sort::copy_vectors(
                    e,
                    moved_from,
                    last,
                    e.mem.u32(vector + 0x10),
                    vector + 8
                )
            );
            e.mem.set_u32(vector + 0x10, moved);
            typed_call!(
                FAMILY,
                0x00b1_6a10,
                super::branch_sort::copy_six_words_backward(e, position, moved_from, last)
            );
            let end = position.wrapping_add(span);
            let mut at = position;
            while at != end {
                copy_flare(e, at, local.addr());
                at = at.wrapping_add(0x18);
            }
        }
    });
}

/// `std::vector<int>::_Insert_n(where, count, value)` of the second 4-byte instance (identified
/// from the code; the first argument is the iterator's proxy and is not read): the algorithm of
/// `00b0f410` with the allocation `00b16b00` and `operator delete` for the old buffer. A count
/// above the room left reports a length error (`00b0fb80`); growth copies with `00b177e0` and
/// fills with `00b36b10`; a shorter tail fills the gap with `00b167e0`; otherwise the last
/// elements are copied to the end and the rest moved up with `00b16a60`.
/// The exception frame is not translated (ADR-0013), including its catch-and-rethrow cleanup.
// Typed from 00b16070
pub fn insert_words(
    e: &mut Engine,
    this: Ptr<StlVector>,
    _unused_1: u32,
    position: u32,
    count: u32,
    value: Ptr,
) {
    let vector = this.addr();
    let first = e.mem.u32(vector + 0x0C);
    let mut capacity = if first == 0 {
        0
    } else {
        words_between(first, e.mem.u32(vector + 0x14))
    };
    if count == 0 {
        return;
    }
    let size = words_between(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10));
    if WORD_MAX_COUNT.wrapping_sub(size) < count {
        typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
        return;
    }
    if capacity < size.wrapping_add(count) {
        capacity = if WORD_MAX_COUNT.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        let needed =
            words_between(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10)).wrapping_add(count);
        if capacity < needed {
            capacity = needed;
        }
        let buffer = typed_call!(
            FAMILY,
            0x00b1_6b00,
            super::branch_sort::allocate_words(e, capacity, 0u32)
        );
        let first = e.mem.u32(vector + 0x0C);
        let mut end = typed_call!(
            FAMILY,
            0x00b1_77e0,
            super::branch_sort::uninit_words(e, first, position, buffer, vector + 8)
        );
        typed_call!(
            FAMILY,
            0x00b3_6b10,
            run_00b32410::word_fill_n(e, end, count, value.addr())
        );
        end = end.wrapping_add(count.wrapping_mul(4));
        let last = e.mem.u32(vector + 0x10);
        typed_call!(
            FAMILY,
            0x00b1_77e0,
            super::branch_sort::uninit_words(e, position, last, end, vector + 8)
        );
        let new_size =
            words_between(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10)).wrapping_add(count);
        let old_first = e.mem.u32(vector + 0x0C);
        if old_first != 0 {
            e.call(OPERATOR_DELETE, &args![old_first]);
        }
        e.mem
            .set_u32(vector + 0x14, buffer.wrapping_add(capacity.wrapping_mul(4)));
        e.mem
            .set_u32(vector + 0x10, buffer.wrapping_add(new_size.wrapping_mul(4)));
        e.mem.set_u32(vector + 0x0C, buffer);
        return;
    }
    let last = e.mem.u32(vector + 0x10);
    let tail = words_between(position, last);
    if tail < count {
        let fill = e.mem.u32(value.addr());
        let span = count.wrapping_mul(4);
        typed_call!(
            FAMILY,
            0x00b1_77e0,
            super::branch_sort::uninit_words(
                e,
                position,
                last,
                position.wrapping_add(span),
                vector + 8
            )
        );
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), fill);
            let last = e.mem.u32(vector + 0x10);
            let tail = words_between(position, last);
            typed_call!(
                FAMILY,
                0x00b1_67e0,
                fill_words(e, this.cast(), last, count.wrapping_sub(tail), local)
            );
        });
        let grown = e.mem.u32(vector + 0x10).wrapping_add(span);
        e.mem.set_u32(vector + 0x10, grown);
        let end = e.mem.u32(vector + 0x10).wrapping_sub(span);
        let mut at = position;
        while at != end {
            e.mem.set_u32(at, fill);
            at = at.wrapping_add(4);
        }
    } else {
        let fill = e.mem.u32(value.addr());
        let span = count.wrapping_mul(4);
        let moved_from = last.wrapping_sub(span);
        let moved = typed_call!(
            FAMILY,
            0x00b1_77e0,
            super::branch_sort::uninit_words(
                e,
                moved_from,
                last,
                e.mem.u32(vector + 0x10),
                vector + 8
            )
        );
        e.mem.set_u32(vector + 0x10, moved);
        typed_call!(
            FAMILY,
            0x00b1_6a60,
            super::branch_sort::copy_words_backward(e, position, moved_from, last)
        );
        let end = position.wrapping_add(span);
        let mut at = position;
        while at != end {
            e.mem.set_u32(at, fill);
            at = at.wrapping_add(4);
        }
    }
}

/// Fills `count` 4-byte elements at `dest` with the one at `value` (`00b36b10`) and returns the
/// end, `dest + count * 4` (identified from the code: the `_Uninit_fill_n` of the 4-byte vector;
/// `thiscall`, `this` is not read).
// Typed from 00b167e0
pub fn fill_words(e: &mut Engine, _this: Ptr, dest: u32, count: u32, value: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x00b3_6b10,
        run_00b32410::word_fill_n(e, dest, count, value.addr())
    );
    dest.wrapping_add(count.wrapping_mul(4))
}

/// The checked vector iterator's `operator!=` (identified from the code): both must have the
/// same nonzero proxy, else the invalid-parameter path runs; true when the element pointers
/// differ.
// Typed from 00b16830
pub fn iterators_differ(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let proxy = e.mem.u32(this.addr());
    if proxy == 0 || proxy != e.mem.u32(other.addr()) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(this.addr() + 4) != e.mem.u32(other.addr() + 4)
}

/// The checked iterator's `operator+=(n)` for 0x18-byte elements (identified from the code; see
/// `00b104f0`): moves the element pointer by `n * 0x18` bytes; an iterator without a proxy, or a
/// target outside the container's `[first, last]`, takes the invalid-parameter path. Returns
/// `this`.
// Typed from 00b16890
pub fn advance_flares(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance_checked_iterator(e, this.addr(), count.wrapping_mul(0x18));
    this
}
