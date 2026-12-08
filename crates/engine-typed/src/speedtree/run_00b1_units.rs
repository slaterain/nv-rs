//! The `run_00b1*` translation units of the tree code: the `std::vector` code of the tree's
//! element types (vectors of 0xC, 0x18 and 0x38-byte elements, their inserts, buys and tidies),
//! and the `std::sort` machinery of the branch pointer sort (an introsort ordered by the `float`
//! at offset `0x34` of each element), with the range-copy helpers it uses.
//!
//! The vector is the PC's 0x18-byte `std::vector` ([`StlVector`]): the proxy at `+0`, the
//! allocator tag at `+8`, first, last and end pointers at `+0x0C`, `+0x10` and `+0x14`. An
//! iterator is two words, a proxy and an element pointer.
//!
//! The comparison the sort builds with `FCOMPP` / `FNSTSW` / `TEST AH,5` / `JP` is true exactly
//! when `ST0 < ST1` and the two are ordered (a NaN gives false), which is Rust's `<` on `f32`.

use super::branch::{checked_iterator, OPERATOR_DELETE};
use super::frond_leaf_geometry;
use super::run_00b0eca0::StlVector;
use super::run_00b0eca0::{self, advance_checked_iterator};
use super::run_00b32410::{
    allocate_elements, clear_pointers, construct_proxy, move_bytes, word_fill_n,
};
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::{args, typed_call};

/// The container proxy allocation (`0044d670`, `cdecl`: a count and a hint).
const PROXY_ALLOCATE: u32 = 0x0044_d670;
/// The CRT's invalid-parameter report (`00ec7c56`, no arguments).
const INVALID_PARAMETER_REPORT: u32 = 0x00ec_7c56;

/// The 0xC-byte vector's storage set-up (`00b1fbe0`, `thiscall`: a count), the construction of
/// one element at the end (`00b244a0`, `cdecl`: dest, count, value, allocator and two tag words)
/// and its single-element insert (`00b1fab0`, `thiscall`: a result iterator slot, the proxy, the
/// position and the value's address); and the tidy of the 0x18-byte vector (`00b1fe80`).
const BUY_ELEMENTS: u32 = 0x00b1_fbe0;
const INSERT_ELEMENT: u32 = 0x00b1_fab0;
const TIDY_ELEMENTS: u32 = 0x00b1_fe80;
/// The range erase (`00b1ffd0`, thiscall, `RET 0x14`: the result iterator's address, then the
/// first and last iterators, each the container word and the element pointer).
const ERASE_RANGE: u32 = 0x00b1_ffd0;
/// The block free `00401030` (`cdecl`, one word).
const FREE_BLOCK: u32 = 0x0040_1030;
/// The element allocation of the 0x38-byte vector (`00b23980`, `cdecl`: a count and a hint).
const ALLOCATE_0038_ELEMENTS: u32 = 0x00b2_3980;
/// The element allocation of the 0x18-byte vector (`00b23aa0`, `cdecl`: a count and a hint).
const ALLOCATE_0018_ELEMENTS: u32 = 0x00b2_3aa0;
/// The 0x18-byte vector's element fill (`00b16cd0`), copy-construct of the tail (`00b16e40`),
/// forward copy (`00b17790`) and backward copy (`00b16a10`).
/// The 4-byte vector's check-advance (`00b2e330`).
const ADVANCE_WORDS: u32 = 0x00b2_e330;

/// The largest element counts of the 4-byte and 0x18-byte vectors.
const WORD_MAX_COUNT: u32 = 0x3fff_ffff;
const FLARE_MAX_COUNT: u32 = 0x0aaa_aaaa;
/// The largest element count of the 0x38-byte vector (`0x4924924`, `0xFFFFFFFF / 0x38`).
const STRUCT38_MAX_COUNT: u32 = 0x0492_4924;
/// The largest element count of the 0x18-byte vector of `00b1f590`.
const STRUCT18_MAX_COUNT: u32 = 0x0aaa_aaaa;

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

/// The checked iterator's test: `pointer` must lie in `[first, last]` of a non-null vector, else
/// the invalid-parameter report.
fn check_iterator(e: &mut Engine, this: u32, pointer: u32) {
    if this == 0 || e.mem.u32(this + 0x0c) > pointer || pointer > e.mem.u32(this + 0x10) {
        e.call(INVALID_PARAMETER_REPORT, &args![]);
    }
}

// ---- run_00b1e3e0 ----

// Typed from 00b1e3e0
/// The default constructor of the 0xC-byte element vector (identified from the code;
/// `fastcall`): makes the container proxy (`0044d670`; its first word is the vector) and stores
/// it at the vector's start (a null block stays null), then sets up empty storage (`00b1fbe0` with
/// a count of 0). Returns `this`.
pub fn fn_00b1e3e0(e: &mut Engine, this: Ptr<StlVector>) -> Ptr<StlVector> {
    let proxy = e.call(PROXY_ALLOCATE, &args![1u32, 0u32]).u32();
    let stored = if proxy == 0 {
        0
    } else {
        e.mem.set_u32(proxy, this.addr());
        proxy
    };
    e.mem.set_u32(this.addr(), stored);
    e.call(BUY_ELEMENTS, &args![this, 0u32]);
    this
}

// Typed from 00b1e4c0
/// `push_back(const T &)` of the 0xC-byte element vector (identified from the code): with room
/// left (size below the capacity; a vector without a buffer has capacity 0) the element at `value`
/// is constructed at the end (`00b244a0`, with the allocator at `+8` and two tag words, the first
/// an uninitialised stack byte in the exe and 0 here) and the end advanced by 0xC; otherwise the
/// single-element insert at the end (`00b1fab0`) reallocates.
pub fn fn_00b1e4c0(e: &mut Engine, this: Ptr<StlVector>, value: Ptr) {
    let vector = this.addr();
    let capacity = if e.mem.u32(vector + 0x0C) == 0 {
        0
    } else {
        ((e.mem
            .u32(vector + 0x14)
            .wrapping_sub(e.mem.u32(vector + 0x0C))) as i32
            / 0x0C) as u32
    };
    let size = ((e
        .mem
        .u32(vector + 0x10)
        .wrapping_sub(e.mem.u32(vector + 0x0C))) as i32
        / 0x0C) as u32;
    if size < capacity {
        let last = e.mem.u32(vector + 0x10);
        typed_call!(
            FAMILY,
            0x00b2_44a0,
            frond_leaf_geometry::fill_vectors(e, last, 1, value.addr(), vector + 8, 0, 0)
        );
        e.mem.set_u32(vector + 0x10, last.wrapping_add(0x0C));
    } else {
        let last = e.mem.u32(vector + 0x10);
        let proxy = checked_iterator(e, vector, last);
        e.with_stack(8, |e, out| {
            e.call(INSERT_ELEMENT, &args![this, out, proxy, last, value]);
        });
    }
}

// Typed from 00b1e5d0
/// The destructor of the 0x18-byte element vector (identified from the code; `fastcall`): tidies
/// it (`00b1fe80`) and frees its container proxy.
pub fn fn_00b1e5d0(e: &mut Engine, this: Ptr<StlVector>) {
    e.call(TIDY_ELEMENTS, &args![this]);
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// ---- run_00b1e750 ----

// Typed from 00b1e750
/// A vector's `clear` (unnamed in the engine map): the end and begin iterators (each checked, the
/// invalid-parameter report when out of range) handed to the range erase
/// `00b1ffd0(this, &result, begin, end)`; the result is not used.
pub fn fn_00b1e750(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let last = e.mem.u32(base + 0x10);
    check_iterator(e, base, last);
    let end_container = e.mem.u32(base);
    let first = e.mem.u32(base + 0x0c);
    check_iterator(e, base, first);
    let begin_container = e.mem.u32(base);
    e.with_stack(8, |e, result| {
        e.call(
            ERASE_RANGE,
            &args![this, result, begin_container, first, end_container, last],
        );
    });
}

// ---- run_00b1e970 ----

// Typed from 00b1e970
/// Unnamed in the engine map (`thiscall`, no stack words): a vector's tidy-up for 0x38-byte
/// elements (first +0xC, last +0x10, end of storage +0x14). With storage, the code walks from the
/// first element to the last in 0x38-byte steps doing nothing for each (the elements need no
/// destructor; like the exe, the walk only ends on reaching the last exactly), works out the
/// capacity ((end - first) / 0x38, signed, unused) and frees the storage (`00401030`). Then the
/// three pointers are cleared.
pub fn fn_00b1e970(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let first = e.mem.u32(t.wrapping_add(0xc));
    if first != 0 {
        let last = e.mem.u32(t.wrapping_add(0x10));
        let mut element = first;
        while element != last {
            element = element.wrapping_add(0x38);
        }
        let end = e.mem.u32(t.wrapping_add(0x14));
        let _capacity = (end.wrapping_sub(first) as i32) / 0x38;
        let storage = e.mem.u32(t.wrapping_add(0xc));
        e.call(FREE_BLOCK, &args![storage]);
    }
    e.mem.set_u32(t.wrapping_add(0xc), 0);
    e.mem.set_u32(t.wrapping_add(0x10), 0);
    e.mem.set_u32(t.wrapping_add(0x14), 0);
}

// ---- run_00b1eb00 ----

// Typed from 00b1eb00
/// The storage set-up (`_Buy(count)`) of the 0x38-byte element vector (identified from the code):
/// clears the first, last and end pointers; false for a count of 0; a count above `0x4924924`
/// reports a length error; otherwise allocates `count` elements (`00b23980`), sets first and last
/// to the block and the end `count * 0x38` bytes after it. Returns true after a nonzero count.
pub fn fn_00b1eb00(e: &mut Engine, this: Ptr<StlVector>, count: u32) -> bool {
    let vector = this.addr();
    e.mem.set_u32(vector + 0x0C, 0);
    e.mem.set_u32(vector + 0x10, 0);
    e.mem.set_u32(vector + 0x14, 0);
    if count == 0 {
        return false;
    }
    // `max > 0 ? max : 1` takes the maximum: the constant is never 0.
    if STRUCT38_MAX_COUNT < count {
        typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
    } else {
        let storage = e.call(ALLOCATE_0038_ELEMENTS, &args![count, 0u32]).u32();
        e.mem.set_u32(vector + 0x0C, storage);
        let first = e.mem.u32(vector + 0x0C);
        e.mem.set_u32(vector + 0x10, first);
        let end = count
            .wrapping_mul(0x38)
            .wrapping_add(e.mem.u32(vector + 0x0C));
        e.mem.set_u32(vector + 0x14, end);
    }
    true
}

// Typed from 00b1ebc0
/// Destroys the 0x38-byte elements `first..last` (identified from the code; `thiscall`, `this` is
/// not read): each element is destroyed by `00b1e970` and the block its first word points at (the
/// element's container proxy) freed with `operator delete`.
pub fn fn_00b1ebc0(e: &mut Engine, _this: Ptr, first: u32, last: u32) {
    let mut element = first;
    while element != last {
        typed_call!(FAMILY, 0x00b1_e970, fn_00b1e970(e, Ptr::new(element)));
        let proxy = e.mem.u32(element);
        e.call(OPERATOR_DELETE, &args![proxy]);
        // The destructor's delete flag is the constant 0, so the element itself is never freed.
        element = element.wrapping_add(0x38);
    }
}

// Typed from 00b1ec70
/// The tidy of the 0x38-byte element vector (identified from the code; `fastcall`): when there is
/// storage, destroys the elements (`00b1ebc0`) and frees it with `operator delete`; clears the
/// first, last and end pointers.
pub fn fn_00b1ec70(e: &mut Engine, this: Ptr<StlVector>) {
    let vector = this.addr();
    if e.mem.u32(vector + 0x0C) != 0 {
        let (first, last) = (e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10));
        fn_00b1ebc0(e, this.cast(), first, last);
        let storage = e.mem.u32(vector + 0x0C);
        e.call(OPERATOR_DELETE, &args![storage]);
    }
    e.mem.set_u32(vector + 0x0C, 0);
    e.mem.set_u32(vector + 0x10, 0);
    e.mem.set_u32(vector + 0x14, 0);
}

// ---- run_00b1f590 ----

// Typed from 00b1f590
/// A vector's `_Buy` (thiscall, `RET 4`; unnamed in the engine map): the three pointers cleared;
/// false for a zero count. A count above the maximum gives the length error; otherwise the
/// storage for `count` elements of 0x18 bytes is allocated (`00b23aa0`) and the pointers set to it
/// (end at `count * 0x18`). Then true.
pub fn fn_00b1f590(e: &mut Engine, this: Ptr, count: u32) -> bool {
    let base = this.addr();
    e.mem.set_u32(base + 0x0C, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x14, 0);
    if count == 0 {
        return false;
    }
    // The code takes the maximum, or 1 when it is 0 (it never is).
    let limit = STRUCT18_MAX_COUNT;
    let maximum = if limit > 0 { limit } else { 1 };
    if maximum < count {
        typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
    } else {
        let storage = e.call(ALLOCATE_0018_ELEMENTS, &args![count, 0u32]).u32();
        e.mem.set_u32(base + 0x0C, storage);
        let first = e.mem.u32(base + 0x0C);
        e.mem.set_u32(base + 0x10, first);
        let end = count
            .wrapping_mul(0x18)
            .wrapping_add(e.mem.u32(base + 0x0C));
        e.mem.set_u32(base + 0x14, end);
    }
    true
}

// ---- run_00b156b0 ----

// Typed from 00b156b0
/// `std::vector<int>::insert(where, value)` of the second 4-byte instance (identified from the
/// code; `thiscall`: the result iterator slot, the iterator's proxy and position and the value's
/// address): remembers the offset of `position` from the first element (0 for an empty vector;
/// the iterators are checked), inserts one copy of `*value` there (`_Insert_n`, `00b16070`,
/// which may reallocate), and writes to `out` the iterator for the same offset in the new storage
/// (an iterator at the first element advanced by the offset, `00b2e330`). Returns `out`.
pub fn fn_00b156b0(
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
            e.call(INVALID_PARAMETER_REPORT, &args![]);
        }
        words_between(first, position)
    };
    fn_00b16070(e, this, proxy, position, 1, value);
    let first = e.mem.u32(vector + 0x0C);
    let new_proxy = checked_iterator(e, vector, first);
    e.with_stack(8, |e, iterator| {
        e.mem.set_u32(iterator.addr(), new_proxy);
        e.mem.set_u32(iterator.addr() + 4, first);
        e.call(ADVANCE_WORDS, &args![iterator, offset]);
        let advanced_proxy = e.mem.u32(iterator.addr());
        let advanced = e.mem.u32(iterator.addr() + 4);
        e.mem.set_u32(out.addr(), advanced_proxy);
        e.mem.set_u32(out.addr() + 4, advanced);
    });
    out
}

// Typed from 00b157e0
/// `std::vector<T>::_Insert_n(where, count, value)` for the 0x18-byte flare element (identified
/// from the code; the first argument is the iterator's proxy and is not read): nothing for a
/// count of 0; a count above the room left reports a length error. Without room for the new size
/// a buffer of at least 1.5 times the capacity (`00b23aa0`) takes the head (`00b17790`), `count`
/// copies of `*value` (`00b16cd0`) and the tail (`00b17790`); the old elements are walked (the
/// destructor is empty) and the old buffer freed. With room, `value` is first copied to six
/// locals; a tail shorter than `count` is copied up (`00b17790`), the gap beyond the old end
/// filled with the local (`00b16cd0`) and `where..` overwritten with it; otherwise the last
/// `count` elements are copy-constructed at the end (`00b16e40`), the rest moved up backwards
/// (`00b16a10`) and `where..` overwritten.
pub fn fn_00b157e0(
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
        let buffer = e.call(ALLOCATE_0018_ELEMENTS, &args![capacity, 0u32]).u32();
        let first = e.mem.u32(vector + 0x0C);
        let mut end = typed_call!(
            FAMILY,
            0x00b1_7790,
            fn_00b17790(e, first, position, buffer, vector + 8)
        );
        // The byte after the allocator is an uninitialised stack byte in the exe; zero here.
        typed_call!(
            FAMILY,
            0x00b1_6cd0,
            fn_00b16cd0(e, end, count, value.addr(), vector + 8, 0, 0)
        );
        end = count.wrapping_mul(0x18).wrapping_add(end);
        let last = e.mem.u32(vector + 0x10);
        typed_call!(
            FAMILY,
            0x00b1_7790,
            fn_00b17790(e, position, last, end, vector + 8)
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
                fn_00b17790(e, position, last, position.wrapping_add(span), vector + 8)
            );
            let last = e.mem.u32(vector + 0x10);
            let tail = flares_between(position, last);
            typed_call!(
                FAMILY,
                0x00b1_6cd0,
                fn_00b16cd0(
                    e,
                    last,
                    count.wrapping_sub(tail),
                    local.addr(),
                    vector + 8,
                    0,
                    0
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
                fn_00b16e40(e, moved_from, last, e.mem.u32(vector + 0x10), vector + 8)
            );
            e.mem.set_u32(vector + 0x10, moved);
            typed_call!(
                FAMILY,
                0x00b1_6a10,
                fn_00b16a10(e, position, moved_from, last)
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

// Typed from 00b16070
/// `std::vector<int>::_Insert_n(where, count, value)` of the second 4-byte instance (identified
/// from the code; the first argument is the iterator's proxy and is not read): the algorithm of
/// `00b0f410` with the allocation `00b16b00` and `operator delete` for the old buffer. A count
/// above the room left reports a length error; growth copies with `00b177e0` and fills with
/// `00b36b10`; a shorter tail fills the gap with `00b167e0`; otherwise the last elements are
/// copied to the end and the rest moved up with `00b16a60`.
pub fn fn_00b16070(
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
        let buffer = typed_call!(FAMILY, 0x00b1_6b00, fn_00b16b00(e, capacity, 0));
        let first = e.mem.u32(vector + 0x0C);
        let mut end = typed_call!(
            FAMILY,
            0x00b1_77e0,
            fn_00b177e0(e, first, position, buffer, vector + 8)
        );
        typed_call!(
            FAMILY,
            0x00b3_6b10,
            word_fill_n(e, end, count, value.addr())
        );
        end = end.wrapping_add(count.wrapping_mul(4));
        let last = e.mem.u32(vector + 0x10);
        typed_call!(
            FAMILY,
            0x00b1_77e0,
            fn_00b177e0(e, position, last, end, vector + 8)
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
            fn_00b177e0(e, position, last, position.wrapping_add(span), vector + 8)
        );
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), fill);
            let last = e.mem.u32(vector + 0x10);
            let tail = words_between(position, last);
            fn_00b167e0(e, this.cast(), last, count.wrapping_sub(tail), local);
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
            fn_00b177e0(e, moved_from, last, e.mem.u32(vector + 0x10), vector + 8)
        );
        e.mem.set_u32(vector + 0x10, moved);
        typed_call!(
            FAMILY,
            0x00b1_6a60,
            fn_00b16a60(e, position, moved_from, last)
        );
        let end = position.wrapping_add(span);
        let mut at = position;
        while at != end {
            e.mem.set_u32(at, fill);
            at = at.wrapping_add(4);
        }
    }
}

// Typed from 00b167e0
/// Fills `count` 4-byte elements at `dest` with the one at `value` (`00b36b10`) and returns the
/// end, `dest + count * 4` (identified from the code: the `_Uninit_fill_n` of the 4-byte vector;
/// `thiscall`, `this` is not read).
pub fn fn_00b167e0(e: &mut Engine, _this: Ptr, dest: u32, count: u32, value: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x00b3_6b10,
        word_fill_n(e, dest, count, value.addr())
    );
    dest.wrapping_add(count.wrapping_mul(4))
}

// Typed from 00b16830
/// The checked vector iterator's `operator!=` (identified from the code): both must have the same
/// nonzero proxy, else the invalid-parameter path runs; true when the element pointers differ.
pub fn fn_00b16830(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let proxy = e.mem.u32(this.addr());
    if proxy == 0 || proxy != e.mem.u32(other.addr()) {
        e.call(INVALID_PARAMETER_REPORT, &args![]);
    }
    e.mem.u32(this.addr() + 4) != e.mem.u32(other.addr() + 4)
}

// Typed from 00b16890
/// The checked iterator's `operator+=(n)` for 0x18-byte elements (identified from the code; see
/// `00b104f0`): moves the element pointer by `n * 0x18` bytes; an iterator without a proxy, or a
/// target outside the container's `[first, last]`, takes the invalid-parameter path. Returns
/// `this`.
pub fn fn_00b16890(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance_checked_iterator(e, this.cast(), count.wrapping_mul(0x18));
    this
}

// ---- run_00b169c0: the sort machinery and range helpers ----

/// The sort key of the element whose pointer is stored at `slot`: the `float` at offset `0x34`
/// of the element.
fn key(e: &Engine, slot: u32) -> f32 {
    e.mem.f32(e.mem.u32(slot).wrapping_add(0x34))
}

/// The comparison of the element pointers stored at `lhs` and `rhs`: the key of `lhs` is less
/// than the key of `rhs`.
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

/// `std::iter_swap` as the exe inlines it: nothing when the two slots are the same address (the
/// code tests this twice in a row).
fn swap_if_different(e: &mut Engine, x: u32, y: u32) {
    if x != y {
        swap_slots(e, x, y);
    }
}

// Typed from 00b169c0
/// A forwarding wrapper (the engine map gives it no name): calls `00b248c0` with `first`, `last`,
/// `dest` and three words the exe leaves partly uninitialised (passed as zeros).
pub fn fn_00b169c0(e: &mut Engine, first: u32, last: u32, dest: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_48c0,
        frond_leaf_geometry::copy_vectors_backward(e, first, last, dest, 0, 0, 0)
    )
}

// Typed from 00b16a10
/// A forwarding wrapper (the engine map gives it no name): calls `00b16ec0` (the backward copy of
/// 6-word elements) with `first`, `last`, `dest_end` and three words the exe leaves partly
/// uninitialised (passed as zeros).
pub fn fn_00b16a10(e: &mut Engine, first: u32, last: u32, dest_end: u32) -> u32 {
    fn_00b16ec0(e, first, last, dest_end, 0, 0, 0)
}

// Typed from 00b16a60
/// The backward copy of the 32-bit elements in `[first, last)` to end at `dest_end`
/// (`std::_Copy_backward_opt`, as the exe instantiates it; the engine map gives it no name):
/// with a positive element count (signed), `memmove_s` (`00ec7ce3`); answers the start of the
/// destination.
pub fn fn_00b16a60(e: &mut Engine, first: u32, last: u32, dest_end: u32) -> u32 {
    let count = last.wrapping_sub(first) as i32 >> 2;
    let start = dest_end.wrapping_sub((count as u32).wrapping_shl(2));
    if count > 0 {
        move_bytes(e, start, first, (count as u32).wrapping_shl(2));
    }
    start
}

// Typed from 00b16b00
/// The allocator of 32-bit elements (`std::allocator<int>::allocate`; the second word is not
/// read): a count of zero allocates zero bytes; a count above `0x3fffffff` throws
/// `std::bad_alloc`; otherwise `operator new(count * 4)`.
pub fn fn_00b16b00(e: &mut Engine, count: u32, _unused_1: u32) -> u32 {
    allocate_elements(e, count, 4)
}

// Typed from 00b16b60
/// `std::_Sort` (an introsort, as the exe instantiates it for the element pointers ordered by
/// their key; the engine map gives it no name): while the range holds more than 32 elements and
/// the allowed depth `ideal` is positive, partitions it (`00b16f70`), lets the depth shrink
/// (`ideal / 2 + ideal / 4` in signed arithmetic) and recurses into the smaller part while looping
/// on the larger; a range of more than 32 elements with the depth used up is heap sorted
/// (`00b174c0` makes the heap, then `00b17a60` pops the elements one by one); a range of two to
/// 32 elements is insertion sorted (`00b17630`).
pub fn fn_00b16b60(e: &mut Engine, first: u32, last: u32, ideal: i32, pred: u8) {
    let mut first = first;
    let mut last = last;
    let mut ideal = ideal;
    let mut count = last.wrapping_sub(first) as i32 >> 2;
    while count > 0x20 && ideal > 0 {
        let (middle_last, middle_first) = e.with_stack(8, |e, pair| {
            fn_00b16f70(e, pair, first, last, pred);
            (e.mem.u32(pair.addr()), e.mem.u32(pair.addr() + 4))
        });
        let half = ideal / 2;
        ideal = half / 2 + half;
        if (middle_last.wrapping_sub(first) as i32 >> 2)
            < (last.wrapping_sub(middle_first) as i32 >> 2)
        {
            fn_00b16b60(e, first, middle_last, ideal, pred);
            first = middle_first;
        } else {
            fn_00b16b60(e, middle_first, last, ideal, pred);
            last = middle_last;
        }
        count = last.wrapping_sub(first) as i32 >> 2;
    }
    if count > 0x20 {
        fn_00b174c0(e, first, last, pred);
        let mut cursor = last;
        while (cursor.wrapping_sub(first) as i32 >> 2) > 1 {
            fn_00b17a60(e, first, cursor, pred);
            cursor = cursor.wrapping_sub(4);
        }
    } else if count > 1 {
        fn_00b17630(e, first, last, u32::from(pred), 0);
    }
}

// Typed from 00b16cd0
/// The fill construction of `count` 6-word elements at `dest` from the element at `value`
/// (`std::_Uninit_fill_n`, as the exe instantiates it; the engine map gives it no name; the three
/// words after `value`, the allocator and two bytes, are not read): each non-null destination
/// gets the six words copied.
pub fn fn_00b16cd0(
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
/// A forwarding wrapper (the engine map gives it no name): calls `00b17b40` (the uninitialised copy
/// of 3-word elements) with `first`, `last`, `dest`, the allocator word and two bytes the exe
/// leaves partly uninitialised (passed as zeros). Answers what that function answers (the final
/// destination).
pub fn fn_00b16dc0(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    fn_00b17b40(e, first, last, dest, allocator, 0, 0)
}

// Typed from 00b16e40
/// A forwarding wrapper (the engine map gives it no name): calls `00b17c20` (the uninitialised copy
/// of 6-word elements) with `first`, `last`, `dest`, the allocator word and two bytes the exe
/// leaves partly uninitialised (passed as zeros). Answers what that function answers (the final
/// destination).
pub fn fn_00b16e40(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    fn_00b17c20(e, first, last, dest, allocator, 0, 0)
}

// Typed from 00b16ec0
/// The backward copy of the 6-word elements in `[first, last)` to end at `dest_end`
/// (`std::_Copy_backward_opt`, as the exe instantiates it; the engine map gives it no name; the
/// three words after `dest_end` are not read): the elements are copied last to first, word by
/// word. Answers the start of the destination, `dest_end` minus the element count (a signed
/// `IDIV` by 0x18) times 0x18, computed before the copying.
pub fn fn_00b16ec0(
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
/// `std::_Unguarded_partition` (as the exe instantiates it for the element pointers ordered by
/// their key; the engine map gives it no name; the comparison object, one byte, is not read):
/// picks the median of the range as the pivot (`00b17530` on the first, the middle and the element
/// before the end), widens the run of elements equal to the pivot around the middle, then
/// partitions with the equal elements swapped to the ends of the middle run. Writes the start and
/// the end of the run of pivot-equal elements to `out` (the pair of iterators the C++ function
/// returns) and returns `out`.
pub fn fn_00b16f70(e: &mut Engine, out: Ptr, first: u32, last: u32, pred: u8) -> Ptr {
    let count = last.wrapping_sub(first) as i32 >> 2;
    let middle = first.wrapping_add(((count / 2) as u32).wrapping_mul(4));
    fn_00b17530(e, first, middle, last.wrapping_sub(4), pred);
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
/// `std::_Make_heap` (as the exe instantiates it for the element pointers ordered by their key;
/// the engine map gives it no name): for a range of more than one element, adjusts every internal
/// node from the last one (`count / 2 - 1`) down to the first with `00b17980`.
pub fn fn_00b174c0(e: &mut Engine, first: u32, last: u32, pred: u8) {
    if (last.wrapping_sub(first) as i32 >> 2) > 1 {
        let bottom = last.wrapping_sub(first) as i32 >> 2;
        let mut hole = bottom / 2;
        while hole > 0 {
            hole -= 1;
            let value = e.mem.u32(first.wrapping_add((hole as u32).wrapping_mul(4)));
            fn_00b17980(e, first, hole, bottom, value, pred);
        }
    }
}

// Typed from 00b17530
/// `std::_Med3`-style pivot selection (as the exe instantiates it for the element pointers ordered
/// by their key; the engine map gives it no name): for a range of up to 40 elements orders the
/// first, middle and last with `00b17850`; for a longer one first orders three triples spaced
/// `(count + 1) / 8` apart (rounded as the signed shift does) and then their middles.
pub fn fn_00b17530(e: &mut Engine, first: u32, middle: u32, last: u32, pred: u8) {
    let count = last.wrapping_sub(first) as i32 >> 2;
    if count > 0x28 {
        let next = count.wrapping_add(1);
        let step = (next.wrapping_add((next >> 31) & 7) >> 3) as u32;
        let quarter = step.wrapping_mul(4);
        let eighth = step.wrapping_mul(8);
        fn_00b17850(
            e,
            first,
            first.wrapping_add(quarter),
            first.wrapping_add(eighth),
            u32::from(pred),
        );
        fn_00b17850(
            e,
            middle.wrapping_sub(quarter),
            middle,
            middle.wrapping_add(quarter),
            u32::from(pred),
        );
        fn_00b17850(
            e,
            last.wrapping_sub(eighth),
            last.wrapping_sub(quarter),
            last,
            u32::from(pred),
        );
        fn_00b17850(
            e,
            first.wrapping_add(quarter),
            middle,
            last.wrapping_sub(quarter),
            u32::from(pred),
        );
    } else {
        fn_00b17850(e, first, middle, last, u32::from(pred));
    }
}

// Typed from 00b17630
/// `std::_Insertion_sort` (as the exe instantiates it for the element pointers ordered by their
/// key; the engine map gives it no name; the last two words are not read): each element after the
/// first is compared with the first; one the first precedes goes to the front (the others shifted
/// up by the backward copy `00b17ac0`), any other is moved down past the elements that precede it.
pub fn fn_00b17630(e: &mut Engine, first: u32, last: u32, _unused_2: u32, _unused_3: u32) {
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
            fn_00b17ac0(e, first, cursor, hole);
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
/// A forwarding wrapper (a second instantiation of `00b16dc0`; the engine map gives it no name):
/// calls `00b17b40` with `first`, `last`, `dest`, the allocator word and two bytes the exe leaves
/// partly uninitialised (passed as zeros).
pub fn fn_00b17740(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    fn_00b17b40(e, first, last, dest, allocator, 0, 0)
}

// Typed from 00b17790
/// A forwarding wrapper (a second instantiation of `00b16e40`; the engine map gives it no name):
/// calls `00b17c20` with `first`, `last`, `dest`, the allocator word and two bytes the exe leaves
/// partly uninitialised (passed as zeros).
pub fn fn_00b17790(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    fn_00b17c20(e, first, last, dest, allocator, 0, 0)
}

// Typed from 00b177e0
/// The uninitialised copy of 32-bit elements (`std::_Uninit_copy`, as the exe instantiates it; the
/// engine map gives it no name; the allocator word is not read): with an element count (arithmetic
/// shift) that is not zero, `memmove_s` (`00ec7ce3`) from `first` to `dest`; answers `dest` plus
/// the count.
pub fn fn_00b177e0(e: &mut Engine, first: u32, last: u32, dest: u32, _unused_3: u32) -> u32 {
    let count = last.wrapping_sub(first) as i32 >> 2;
    let end = dest.wrapping_add((count as u32).wrapping_mul(4));
    if count != 0 {
        move_bytes(e, dest, first, (count as u32).wrapping_shl(2));
    }
    end
}

// Typed from 00b17850
/// Orders three element pointers by their key (`std::_Med3`, as the exe instantiates it; the engine
/// map gives it no name; the comparison object word is not read): swaps the first two when the
/// first's key is less than the second's, the second and third when the second's is less than the
/// third's, then the first two again (each swap only for distinct slots).
pub fn fn_00b17850(e: &mut Engine, first: u32, second: u32, third: u32, _unused_3: u32) {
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
/// `std::_Adjust_heap` (as the exe instantiates it for the element pointers ordered by their key;
/// the engine map gives it no name): moves the hole at index `hole` down, each time promoting the
/// smaller-keyed child (of the two at `2 * hole + 1` and `2 * hole + 2`), until it reaches the
/// bottom (a lone last child is promoted too), then pushes `value` up from there with `00b17d10`
/// (stopping at the original hole `hole`).
pub fn fn_00b17980(e: &mut Engine, first: u32, hole: i32, bottom: i32, value: u32, pred: u8) {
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
    fn_00b17d10(e, first, hole, top, value, pred);
}

// Typed from 00b17a60
/// `std::_Pop_heap` (as the exe instantiates it for the element pointers ordered by their key; the
/// engine map gives it no name): for a range of more than one element, takes the last element
/// out, stores the first in its place and re-adjusts the heap of the remaining elements from the
/// root (`00b17980`).
pub fn fn_00b17a60(e: &mut Engine, first: u32, last: u32, pred: u8) {
    if (last.wrapping_sub(first) as i32 >> 2) > 1 {
        let value = e.mem.u32(last.wrapping_sub(4));
        let top = e.mem.u32(first);
        e.mem.set_u32(last.wrapping_sub(4), top);
        let bottom = last.wrapping_sub(4).wrapping_sub(first) as i32 >> 2;
        fn_00b17980(e, first, 0, bottom, value, pred);
    }
}

// Typed from 00b17ac0
/// The backward copy of the 32-bit elements in `[first, last)` to end at `dest_end`
/// (`std::_Copy_backward_opt`, as the exe instantiates it; the engine map gives it no name; a
/// second instantiation of `00b16a60`): with a positive element count (signed), `memmove_s`
/// (`00ec7ce3`); answers the start of the destination.
pub fn fn_00b17ac0(e: &mut Engine, first: u32, last: u32, dest_end: u32) -> u32 {
    let count = last.wrapping_sub(first) as i32 >> 2;
    let start = dest_end.wrapping_sub((count as u32).wrapping_shl(2));
    if count > 0 {
        move_bytes(e, start, first, (count as u32).wrapping_shl(2));
    }
    start
}

// Typed from 00b17b40
/// The uninitialised copy of the 3-word elements in `[first, last)` to `dest`
/// (`std::_Uninit_copy`, as the exe instantiates it; the engine map gives it no name; the three
/// words after `dest` are not read): each non-null destination gets the three words copied.
/// Answers the final destination.
pub fn fn_00b17b40(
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
/// The uninitialised copy of the 6-word elements in `[first, last)` to `dest`
/// (`std::_Uninit_copy`, as the exe instantiates it; the engine map gives it no name; the three
/// words after `dest` are not read): each non-null destination gets the six words copied.
/// Answers the final destination.
pub fn fn_00b17c20(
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
/// `std::_Push_heap_0` (as the exe instantiates it for the element pointers ordered by their key;
/// the engine map gives it no name; the comparison object byte is not read): moves `value` up
/// from the hole at index `hole`, while the hole is above `top` and `value`'s key is less than
/// its parent's (index `(hole - 1) / 2`), copying the parent down; then stores `value` in the
/// hole.
pub fn fn_00b17d10(e: &mut Engine, first: u32, hole: i32, top: i32, value: u32, _unused_4: u8) {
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
/// The default constructor of a 32-bit element vector (the `std::vector<unsigned short *>` of
/// `CIndexedGeometry`, `CONSTRUCT_POINTER_VECTOR`; the engine map gives it no name): the
/// container proxy, then the buy of zero elements (`00b17e90`). Returns `this`.
pub fn fn_00b17db0(e: &mut Engine, this: Ptr<StlVector>) -> Ptr<StlVector> {
    construct_proxy(e, this);
    fn_00b17e90(e, this, 0);
    this
}

// Typed from 00b17e90
/// The buy of a 32-bit element vector (the engine map gives it no name): clears the three
/// pointers; with a count of zero answers false; a count above `0x3fffffff` raises the length
/// error; otherwise allocates the storage (`00b16b00`), points the first, last and end at it and
/// answers true.
pub fn fn_00b17e90(e: &mut Engine, this: Ptr<StlVector>, count: u32) -> bool {
    let v = this.addr();
    clear_pointers(e, this);
    if count == 0 {
        return false;
    }
    let limit = WORD_MAX_COUNT.max(1);
    if limit < count {
        typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
    } else {
        let storage = fn_00b16b00(e, count, 0);
        e.mem.set_u32(v + 0x0C, storage);
        e.mem.set_u32(v + 0x10, storage);
        e.mem
            .set_u32(v + 0x14, count.wrapping_mul(4).wrapping_add(storage));
    }
    true
}

// Typed from 00b17f50
/// The tidy of a 32-bit element vector (the engine map gives it no name): frees the storage (when
/// there is any) and zeroes the first, last and end pointers.
pub fn fn_00b17f50(e: &mut Engine, this: Ptr<StlVector>) {
    let v = this.addr();
    if e.mem.u32(v + 0x0C) != 0 {
        let block = e.mem.u32(v + 0x0C);
        e.call(OPERATOR_DELETE, &args![block]);
    }
    clear_pointers(e, this);
}
