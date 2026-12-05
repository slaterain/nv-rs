//! Checked vectors of 0x54-byte texture records with strings: tidy, insertion, fill and copying.

use super::{run_00b0eca0, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::typed_call;
use engine_core::{args, Engine};

use super::branch::OPERATOR_DELETE;
use super::parts_layout::advance_checked_iterator;
use super::parts_layout::StlVector;

const DESTROY_ELEMENTS: u32 = 0x00b2_e140;
const MAX_COUNT: u32 = 0x030C_30C3;

/// The number of 0x54-byte elements between two pointers (signed division).
fn elements_between(first: u32, last: u32) -> u32 {
    ((last.wrapping_sub(first)) as i32 / 0x54) as u32
}

/// The destruction of the copy-constructed local element: its string is tidied
/// (`0044a730` with built = 1, new size 0).
fn destroy_local(e: &mut Engine, local: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0044_a730,
        crate::forms::debug_string::tidy(e, local + 0x14, true, 0u32)
    );
}

/// The tidy of the 0x54-byte element vector (identified from the code; `fastcall`): when there is
/// storage, destroys the elements (`00b2e140`) and frees it with `operator delete`; clears the
/// first, last and end pointers.
// Typed from 00b3db50
pub fn tidy(e: &mut Engine, this: Ptr<StlVector>) {
    let vector = this.addr();
    if e.mem.u32(vector + 0x0C) != 0 {
        let (first, last) = (e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10));
        e.call(DESTROY_ELEMENTS, &args![this, first, last]);
        let storage = e.mem.u32(vector + 0x0C);
        e.call(OPERATOR_DELETE, &args![storage]);
    }
    e.mem.set_u32(vector + 0x0C, 0);
    e.mem.set_u32(vector + 0x10, 0);
    e.mem.set_u32(vector + 0x14, 0);
}

/// `std::vector<T>::_Insert_n(where, count, value)` for the 0x54-byte element (identified from
/// the code; the first argument is the iterator's proxy and is not read): nothing for a count
/// of 0; a count above the room left reports a length error (`00b0fb80`). Without room for the
/// new size a buffer of at least 1.5 times the capacity (`00b2e4a0`) takes the head
/// (`00b3e450`), `count` copies of `*value` (`00b3e5b0`) and the tail (`00b3e4a0`); the old
/// elements are destroyed (`00b2e140`) and the old buffer freed. With room, `value` is first
/// copy-constructed to a local (`00b2e740`); a tail shorter than `count` is copied up
/// (`00b3e450`), the gap beyond the old end filled with the local (`00b3e5b0`) and
/// `where..` assigned the local (`00b2e680`); otherwise the last `count` elements are
/// copy-constructed at the end (`00b3e4a0`), the rest assigned up backwards (`00b3e520`) and
/// `where..` assigned the local. The local's string is tidied last.
/// The exception frame is not translated (ADR-0013), including its catch-and-rethrow cleanup.
// Typed from 00b3dbd0
pub fn insert(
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
        elements_between(first, e.mem.u32(vector + 0x14))
    };
    if count == 0 {
        return;
    }
    let size = elements_between(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10));
    if MAX_COUNT.wrapping_sub(size) < count {
        typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
        return;
    }
    if capacity < size.wrapping_add(count) {
        capacity = if MAX_COUNT.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        let needed = elements_between(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10))
            .wrapping_add(count);
        if capacity < needed {
            capacity = needed;
        }
        let buffer = typed_call!(
            FAMILY,
            0x00b2_e4a0,
            super::geometry_storage::allocate_elements(e, capacity, 0u32)
        );
        let first = e.mem.u32(vector + 0x0C);
        let mut end = typed_call!(
            FAMILY,
            0x00b3_e450,
            copy_head(e, first, position, buffer, vector + 8)
        );
        // The byte after the allocator is an uninitialised stack byte in the exe; zero here.
        typed_call!(
            FAMILY,
            0x00b3_e5b0,
            fill_texture_elements(e, end, count, value, vector + 8, 0, 0)
        );
        end = count.wrapping_mul(0x54).wrapping_add(end);
        let last = e.mem.u32(vector + 0x10);
        typed_call!(
            FAMILY,
            0x00b3_e4a0,
            copy_tail(e, position, last, end, vector + 8)
        );
        let new_size = elements_between(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10))
            .wrapping_add(count);
        if e.mem.u32(vector + 0x0C) != 0 {
            let (old_first, old_last) = (e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10));
            e.call(DESTROY_ELEMENTS, &args![this, old_first, old_last]);
            e.call(OPERATOR_DELETE, &args![old_first]);
        }
        e.mem.set_u32(
            vector + 0x14,
            capacity.wrapping_mul(0x54).wrapping_add(buffer),
        );
        e.mem.set_u32(
            vector + 0x10,
            new_size.wrapping_mul(0x54).wrapping_add(buffer),
        );
        e.mem.set_u32(vector + 0x0C, buffer);
        return;
    }
    let last = e.mem.u32(vector + 0x10);
    let tail = elements_between(position, last);
    let span = count.wrapping_mul(0x54);
    e.with_stack(0x54, |e, local| {
        typed_call!(
            FAMILY,
            0x00b2_e740,
            super::geometry_storage::copy_element(e, local.cast(), value.cast())
        );
        if tail < count {
            typed_call!(
                FAMILY,
                0x00b3_e450,
                copy_head(e, position, last, position.wrapping_add(span), vector + 8)
            );
            let last = e.mem.u32(vector + 0x10);
            let tail = elements_between(position, last);
            typed_call!(
                FAMILY,
                0x00b3_e5b0,
                fill_texture_elements(e, last, count.wrapping_sub(tail), local, vector + 8, 0, 0)
            );
            let grown = e.mem.u32(vector + 0x10).wrapping_add(span);
            e.mem.set_u32(vector + 0x10, grown);
            let end = e.mem.u32(vector + 0x10).wrapping_sub(span);
            let mut at = position;
            while at != end {
                typed_call!(
                    FAMILY,
                    0x00b2_e680,
                    super::geometry_storage::assign_element(e, Ptr::new(at), local.cast())
                );
                at = at.wrapping_add(0x54);
            }
        } else {
            let moved_from = last.wrapping_sub(span);
            // The two tag bytes after the allocator: an uninitialised stack byte and a zero.
            let moved = typed_call!(
                FAMILY,
                0x00b3_e4a0,
                copy_tail(e, moved_from, last, e.mem.u32(vector + 0x10), vector + 8)
            );
            e.mem.set_u32(vector + 0x10, moved);
            typed_call!(
                FAMILY,
                0x00b3_e520,
                copy_backward(e, position, moved_from, last, 0, 0, 0)
            );
            let end = position.wrapping_add(span);
            let mut at = position;
            while at != end {
                typed_call!(
                    FAMILY,
                    0x00b2_e680,
                    super::geometry_storage::assign_element(e, Ptr::new(at), local.cast())
                );
                at = at.wrapping_add(0x54);
            }
        }
        destroy_local(e, local.addr());
    });
}

/// The checked iterator's `operator+=(n)` for 0x54-byte elements (identified from the code; see
/// `00b104f0`): moves the element pointer by `n * 0x54` bytes; an iterator without a proxy, or a
/// target outside the container's `[first, last]`, takes the invalid-parameter path. Returns
/// `this`.
// Typed from 00b3e390
pub fn advance(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance_checked_iterator(e, this.addr(), count.wrapping_mul(0x54));
    this
}

/// Forwards a range copy-construct of 0x54-byte elements to `00b2e570` (identified from the code;
/// `cdecl`, `first`, `last`, `dest`, the allocator) with two tag bytes, uninitialised stack
/// bytes in the exe and zero here. Returns its result, the end of the copy.
// Typed from 00b3e450
pub fn copy_head(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_e570,
        super::geometry_storage::construct_range(e, first, last, dest, allocator, 0u32, 0u32)
    )
}

/// The same forwarder as `00b3e450`, built through one more layer of inlined helpers
/// (identified from the code; `cdecl`, `first`, `last`, `dest`, the allocator): the range
/// copy-construct `00b2e570`. Returns its result.
// Typed from 00b3e4a0
pub fn copy_tail(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_e570,
        super::geometry_storage::construct_range(e, first, last, dest, allocator, 0u32, 0u32)
    )
}

/// The backward assignment of 0x54-byte elements (identified from the code; `cdecl`, `first`,
/// `last`, `dest_end`, three tag bytes not read): assigns the elements from the last one down to
/// the first (`00b2e680`) so that the range ends at `dest_end`. Returns the start of the
/// destination, `dest_end` minus the whole elements' size.
// Typed from 00b3e520
pub fn copy_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest_end: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let start = dest_end.wrapping_sub(elements_between(first, last).wrapping_mul(0x54));
    let mut source = last;
    let mut dest = dest_end;
    while first != source {
        source = source.wrapping_sub(0x54);
        dest = dest.wrapping_sub(0x54);
        typed_call!(
            FAMILY,
            0x00b2_e680,
            super::geometry_storage::assign_element(e, Ptr::new(dest), Ptr::new(source))
        );
    }
    start
}

/// `std::_Uninit_fill_n` for the 0x54-byte element (identified from the code; `cdecl`, `dest`,
/// `count`, `value`, the allocator and two tag bytes not read): copy-constructs `*value`
/// (`00b2e740`) at `count` places from `dest`, 0x54 bytes apart; a null destination is
/// skipped.
/// The exception frame is not translated (ADR-0013), including its catch-and-rethrow cleanup.
// Typed from 00b3e5b0
pub fn fill_texture_elements(
    e: &mut Engine,
    dest: u32,
    count: u32,
    value: Ptr,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    let mut dest = dest;
    let mut count = count;
    while count != 0 {
        if dest != 0 {
            typed_call!(
                FAMILY,
                0x00b2_e740,
                super::geometry_storage::copy_element(e, Ptr::new(dest), value.cast())
            );
        }
        count = count.wrapping_sub(1);
        dest = dest.wrapping_add(0x54);
    }
}

/// The constructor of a small class (identified from the code; class unconfirmed; `fastcall`):
/// three triples of floats at `+0`, `+0xC` and `+0x18` cleared (each stored `+8`, `+4`, `+0`)
/// and the string at `+0x24` set to the empty string (`0044a730` with 0 and 0). Returns
/// `this`.
// Typed from 00b3e6c0
pub fn construct_frame(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for triple in [0u32, 0x0C, 0x18] {
        for offset in [8u32, 4, 0] {
            e.mem.set_f32(base + triple + offset, 0.0);
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0044_a730,
        crate::forms::debug_string::tidy(e, base + 0x24, false, 0u32)
    );
    this
}
