//! Frond guide, vertex, texture and vector storage: copies, checked iterators, insertion,
//! allocation and guide sorting. The PC vector is 0x18 bytes: proxy at +0, first/last/end at
//! +0x0c/+0x10/+0x14. Guides and vertices occupy 0x38 bytes; textures occupy 0x2c.
//!
//! Float fields copied by FLD/FSTP quiet signalling NaNs; integer copies preserve their bits.
//! No arithmetic changes precision between the main and loader threads. Destructor-only and
//! catch-and-rethrow exception frames are omitted under ADR-0013.

use super::branch::{checked_iterator, copy_float, vector_len, INVALID_PARAMETER, OPERATOR_DELETE};
use super::{run_00b0eca0, spline, FAMILY};
use crate::forms;
use engine_core::abi::OneWord;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The proxy allocation of the checked-iterator `std::vector` constructors (`0044d670`,
/// `cdecl`, `(1, 0)`).
const ALLOCATE_PROXY: u32 = 0x0044_d670;
/// The destructor the linker shares between the empty classes (`CVec`): it does nothing
/// (`00aa7830`).
const TRIVIAL_DESTRUCTOR: u32 = 0x00aa_7830;
/// The `std::string` helpers: `_Tidy(built, new size)` (`0044a730`; `(0, 0)` makes the string
/// empty, `(1, 0)` destroys it) and `assign(source, offset, count)` (`0044a580`); `[010173f0]` is
/// the `npos` the string assignments pass as their count.
const STRING_NPOS: u32 = 0x0101_73f0;
/// The `std::exception` base constructor taking a message pointer (`00ec78f1`), `bad_alloc`'s
/// vtable and throw information, and `_CxxThrowException` (`00ec7894`; it does not return).
const EXCEPTION_FROM_MESSAGE: u32 = 0x00ec_78f1;
const BAD_ALLOC_VTABLE: u32 = 0x0101_76f8;
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const FLOAT_VECTOR_TIDY: u32 = 0x0065_f240;
const FLOAT_VECTOR_RELEASE: u32 = 0x0065_d6e0;
/// The float vector's own helpers used by its copy constructor: the proxy construction
/// (`0065dc90`, `thiscall`, `RET 4`), the reserve (`0044a240`, `RET 4`) and the copy of words
/// (`00b24960`: two iterators as proxy and address, the destination, the allocator).
const FLOAT_VECTOR_CONSTRUCT_PROXY: u32 = 0x0065_dc90;

/// The capacity, in elements, of the `std::vector` at `vector` whose elements are `size` bytes:
/// zero without storage, else `(end - first) / size` as the compiler's signed `IDIV`.
fn vector_capacity(e: &Engine, vector: u32, size: i32) -> u32 {
    if e.mem.u32(vector + 0x0C) == 0 {
        0
    } else {
        (e.mem
            .u32(vector + 0x14)
            .wrapping_sub(e.mem.u32(vector + 0x0C)) as i32
            / size) as u32
    }
}

/// What `_Insert_n` decides before it touches an element (every instance has the same
/// prologue): nothing to insert, a request above the maximum size, storage to grow to
/// (`Grow` holds the new capacity), or room for the elements.
enum Room {
    Nothing,
    TooLong,
    Grow(u32),
    Fits,
}

/// The `_Insert_n` prologue for elements of `size` bytes and a vector that can hold at most
/// `limit` of them: with `count` elements to insert, the capacity grows by half (at least to the
/// new size) when the new size does not fit.
fn insert_room(e: &Engine, vector: u32, size: i32, limit: u32, count: u32) -> Room {
    // The exe tests `limit > 0` before using the limit (a constant, so the 1 is never used).
    let limit = limit.max(1);
    let capacity = vector_capacity(e, vector, size);
    if count == 0 {
        return Room::Nothing;
    }
    let len = vector_len(e, vector, size);
    if limit.wrapping_sub(len) < count {
        return Room::TooLong;
    }
    let required = len.wrapping_add(count);
    if capacity >= required {
        return Room::Fits;
    }
    let mut grown = if limit.wrapping_sub(capacity >> 1) < capacity {
        0
    } else {
        (capacity >> 1).wrapping_add(capacity)
    };
    if grown < required {
        grown = required;
    }
    Room::Grow(grown)
}

/// The tail every growing `_Insert_n` ends with: the new end of the storage and of the elements
/// and the new first pointer (the old storage was released by the caller).
fn finish_growth(
    e: &mut Engine,
    vector: u32,
    size: u32,
    storage: u32,
    capacity: u32,
    new_len: u32,
) {
    e.mem.set_u32(
        vector + 0x14,
        capacity.wrapping_mul(size).wrapping_add(storage),
    );
    e.mem.set_u32(
        vector + 0x10,
        new_len.wrapping_mul(size).wrapping_add(storage),
    );
    e.mem.set_u32(vector + 0x0C, storage);
}

/// The `bad_alloc` throw of the element allocators (`_Allocate`): a count whose byte size
/// overflows. `__CxxThrowException` does not return.
fn throw_bad_alloc(e: &mut Engine) -> ! {
    // The exception is built from a pointer to a null `const char *`.
    e.with_stack(4, |e, message| {
        e.mem.set_u32(message.addr(), 0);
        e.with_stack(0xC, |e, exception| {
            e.call(EXCEPTION_FROM_MESSAGE, &args![exception, message]);
            e.mem.set_u32(exception.addr(), BAD_ALLOC_VTABLE);
            e.call(CXX_THROW_EXCEPTION, &args![exception, BAD_ALLOC_THROW_INFO]);
        });
    });
    unreachable!("__CxxThrowException does not return (00ec7894)")
}

/// The element allocators: a count of zero allocates nothing (the byte count is zero), a count
/// whose byte size does not fit throws `std::bad_alloc`, else `operator new(count * size)`.
pub(super) fn allocate_elements(e: &mut Engine, count: u32, size: u32) -> u32 {
    if count > 0 && 0xffff_ffffu32 / count < size {
        throw_bad_alloc(e);
    }
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, count.wrapping_mul(size))
    )
    .addr()
}

/// The checked iterator advance of the `std::vector` code: the iterator at `this` (a proxy and
/// a position) must have a proxy, and the new position `position + count * size` must lie in
/// the owner's `first..=last` (else the invalid-parameter path); then it moves.
fn advance_iterator(e: &mut Engine, this: u32, count: i32, size: u32) -> u32 {
    if e.mem.u32(this) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let moved = (count as u32)
        .wrapping_mul(size)
        .wrapping_add(e.mem.u32(this + 4));
    let last = e.mem.u32(iterator_owner(e, this) + 0x10);
    if moved <= last {
        let first = e.mem.u32(iterator_owner(e, this) + 0x0C);
        if first > moved {
            e.call(INVALID_PARAMETER, &args![]);
        }
    } else {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.set_u32(this + 4, moved);
    this
}

/// The vector a checked iterator belongs to: the word 0 of its proxy, zero without a proxy.
fn iterator_owner(e: &Engine, iterator: u32) -> u32 {
    let proxy = e.mem.u32(iterator);
    if proxy == 0 {
        0
    } else {
        e.mem.u32(proxy)
    }
}

// Typed from 00b1ff50
/// `SFrondGuide`'s copy constructor: constructs its vertex vector, then copies the five float
/// fields through FLD/FSTP, the map-index byte and the two trailing words. Returns `this`.
pub fn copy_guide(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    typed_call!(
        FAMILY,
        0x00b2_00f0,
        copy_vertex_vector(e, this.cast(), other.cast())
    );
    copy_float(e, t + 0x18, o + 0x18);
    copy_float(e, t + 0x1C, o + 0x1C);
    let index = e.mem.u8(o + 0x20);
    e.mem.set_u8(t + 0x20, index);
    copy_float(e, t + 0x24, o + 0x24);
    copy_float(e, t + 0x28, o + 0x28);
    copy_float(e, t + 0x2C, o + 0x2C);
    let word = e.mem.u32(o + 0x30);
    e.mem.set_u32(t + 0x30, word);
    let word = e.mem.u32(o + 0x34);
    e.mem.set_u32(t + 0x34, word);
    this
}

// Typed from 00b1e750
/// Clears the vector of six-word elements. The executable checks the end iterator first.
pub fn clear_cvec_vector(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let last = e.mem.u32(base.wrapping_add(0x10));
    let end_proxy = checked_iterator(e, base, last);
    let first = e.mem.u32(base.wrapping_add(0x0c));
    let begin_proxy = checked_iterator(e, base, first);
    e.with_stack(8, |e, result| {
        typed_call!(
            FAMILY,
            0x00b1_ffd0,
            erase_guide_vectors(e, this, result, begin_proxy, first, end_proxy, last)
        );
    });
}

// Typed from 00b1ffd0
/// Erases a checked range of six-word elements by copying the tail down, destroying the remaining
/// trailing elements and shortening the vector. Writes the first iterator to `out`, which it
/// returns.
pub fn erase_guide_vectors(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _unused_2: u32,
    first: u32,
    _unused_4: u32,
    last: u32,
) -> Ptr {
    let t = this.addr();
    let first_proxy = checked_iterator(e, t, first);
    let last_proxy = checked_iterator(e, t, last);
    e.with_stack(0x10, |e, frame| {
        let a = frame.addr();
        let b = a + 8;
        e.mem.set_u32(a, first_proxy);
        e.mem.set_u32(a + 4, first);
        e.mem.set_u32(b, last_proxy);
        e.mem.set_u32(b + 4, last);
        if typed_call!(
            FAMILY,
            0x00b1_6830,
            super::flare_vectors::iterators_differ(e, Ptr::new(a), Ptr::new(OneWord::one_word(b)))
        ) {
            let end = e.mem.u32(t + 0x10);
            let new_end = typed_call!(FAMILY, 0x00b2_36a0, copy_six_words(e, last, end, first));
            let end = e.mem.u32(t + 0x10);
            let mut element = new_end;
            while element != end {
                e.call(TRIVIAL_DESTRUCTOR, &args![element]);
                element = element.wrapping_add(0x18);
            }
            e.mem.set_u32(t + 0x10, new_end);
        }
    });
    e.mem.set_u32(out.addr(), first_proxy);
    e.mem.set_u32(out.addr() + 4, first);
    out
}

// Typed from 00b200f0
/// Constructs the proxy and storage of a vertex vector, then constructs copies of the source's
/// 0x38-byte vertices in order. An empty source allocates no element storage. Returns `this`.
pub fn copy_vertex_vector(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    typed_call!(FAMILY, 0x00b2_0ba0, construct_proxy(e, this, 0));
    let count = (e.mem.u32(o + 0x10).wrapping_sub(e.mem.u32(o + 0x0C)) as i32 / 0x38) as u32;
    if typed_call!(
        FAMILY,
        0x00b1_eb00,
        super::vector_storage::buy_nested_records(e, this.cast(), count)
    ) {
        let last = e.mem.u32(o + 0x10);
        checked_iterator(e, o, last);
        let first = e.mem.u32(o + 0x0C);
        checked_iterator(e, o, first);
        let storage = e.mem.u32(t + 0x0C);
        let end = typed_call!(
            FAMILY,
            0x00b2_6db0,
            super::frond_leaf_geometry::construct_vertices(
                e,
                first,
                last,
                storage,
                t + 8,
                0u32,
                0u32
            )
        );
        e.mem.set_u32(t + 0x10, end);
    }
    this
}

// Typed from 00b20360
/// Inserts `count` copies of a 0x38-byte vertex before `position`. Grows capacity by half or to
/// the required size when needed; otherwise saves an aliased value before moving the tail, using
/// construction past the old end and assignment within it. Zero does nothing; past max_size
/// throws.
pub fn insert_vertices(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    position: u32,
    count: u32,
    value: Ptr,
) {
    let t = this.addr();
    match insert_room(e, t, 0x38, 0x0492_4924, count) {
        Room::Nothing => {}
        Room::TooLong => {
            typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
        }
        Room::Grow(capacity) => {
            let storage = typed_call!(FAMILY, 0x00b2_3980, allocate_vertices(e, capacity, 0));
            let first = e.mem.u32(t + 0x0C);
            let copied = typed_call!(
                FAMILY,
                0x00b2_64a0,
                super::frond_leaf_geometry::copy_vertex_range(e, first, position, storage, t + 8)
            );
            typed_call!(
                FAMILY,
                0x00b2_3f60,
                super::frond_leaf_geometry::fill_vertices(
                    e,
                    copied,
                    count,
                    value.addr(),
                    t + 8,
                    0u32,
                    0u32
                )
            );
            let filled = count.wrapping_mul(0x38).wrapping_add(copied);
            let last = e.mem.u32(t + 0x10);
            typed_call!(
                FAMILY,
                0x00b2_64a0,
                super::frond_leaf_geometry::copy_vertex_range(e, position, last, filled, t + 8)
            );
            let new_len = vector_len(e, t, 0x38).wrapping_add(count);
            if e.mem.u32(t + 0x0C) != 0 {
                let block = e.mem.u32(t + 0x0C);
                e.call(OPERATOR_DELETE, &args![block]);
            }
            finish_growth(e, t, 0x38, storage, capacity, new_len);
        }
        Room::Fits => {
            let after = (e.mem.u32(t + 0x10).wrapping_sub(position) as i32 / 0x38) as u32;
            let mut temporary = [0u32; 14];
            for (i, word) in (0u32..).zip(temporary.iter_mut()) {
                *word = e.mem.u32(value.addr() + 4 * i);
            }
            if after < count {
                let last = e.mem.u32(t + 0x10);
                typed_call!(
                    FAMILY,
                    0x00b2_64a0,
                    super::frond_leaf_geometry::copy_vertex_range(
                        e,
                        position,
                        last,
                        count.wrapping_mul(0x38).wrapping_add(position),
                        t + 8
                    )
                );
                e.with_stack(0x38, |e, copy| {
                    for (i, word) in (0u32..).zip(temporary.iter()) {
                        e.mem.set_u32(copy.addr() + 4 * i, *word);
                    }
                    let last = e.mem.u32(t + 0x10);
                    let surplus =
                        count.wrapping_sub((last.wrapping_sub(position) as i32 / 0x38) as u32);
                    typed_call!(
                        FAMILY,
                        0x00b2_3f60,
                        super::frond_leaf_geometry::fill_vertices(
                            e,
                            last,
                            surplus,
                            copy.addr(),
                            t + 8,
                            0u32,
                            0u32
                        )
                    );
                });
                let end = count.wrapping_mul(0x38).wrapping_add(e.mem.u32(t + 0x10));
                e.mem.set_u32(t + 0x10, end);
                let stop = e.mem.u32(t + 0x10).wrapping_sub(count.wrapping_mul(0x38));
                let mut element = position;
                while element != stop {
                    for (i, word) in (0u32..).zip(temporary.iter()) {
                        e.mem.set_u32(element + 4 * i, *word);
                    }
                    element = element.wrapping_add(0x38);
                }
            } else {
                let old_last = e.mem.u32(t + 0x10);
                let tail = old_last.wrapping_sub(count.wrapping_mul(0x38));
                let this_last = e.mem.u32(t + 0x10);
                let end = typed_call!(
                    FAMILY,
                    0x00b2_4690,
                    super::frond_leaf_geometry::copy_vertices(e, tail, old_last, this_last, t + 8)
                );
                e.mem.set_u32(t + 0x10, end);
                typed_call!(
                    FAMILY,
                    0x00b2_3930,
                    move_vertices_backward(e, position, tail, old_last)
                );
                let stop = count.wrapping_mul(0x38).wrapping_add(position);
                let mut element = position;
                while element != stop {
                    for (i, word) in (0u32..).zip(temporary.iter()) {
                        e.mem.set_u32(element + 4 * i, *word);
                    }
                    element = element.wrapping_add(0x38);
                }
            }
        }
    }
}

// Typed from 00b20ba0
/// Allocates a checked-iterator proxy, stores its owner when non-null, and stores the proxy in
/// the vector. The allocator word is unread. Returns `this`.
pub fn construct_proxy(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    let proxy = e.call(ALLOCATE_PROXY, &args![1u32, 0u32]).u32();
    let stored = if proxy == 0 {
        0
    } else {
        e.mem.set_u32(proxy, this.addr());
        proxy
    };
    e.mem.set_u32(this.addr(), stored);
    this
}

// Typed from 00b20c30
/// Destroys each guide vector in the half-open range, then releases its proxy. The deleting-
/// destructor flag is folded to zero in the executable.
pub fn destroy_guide_vectors(e: &mut Engine, _this: u32, first: u32, last: u32) {
    let mut element = first;
    while element != last {
        typed_call!(
            FAMILY,
            0x00b1_ec70,
            super::vector_storage::tidy_nested_records(e, Ptr::new(OneWord::one_word(element)))
        );
        let proxy = e.mem.u32(element);
        e.call(OPERATOR_DELETE, &args![proxy]);
        element = element.wrapping_add(0x18);
    }
}

// Typed from 00b20ce0
/// Inserts copies of a guide vector into a vector of 0x18-byte elements. Grows storage or moves
/// the tail within its capacity; the in-place paths copy the value to a temporary before moving
/// possibly aliased elements. Destroys that temporary and any replaced storage.
pub fn insert_guide_vectors(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    position: u32,
    count: u32,
    value: Ptr,
) {
    let t = this.addr();
    match insert_room(e, t, 0x18, 0x0aaa_aaaa, count) {
        Room::Nothing => {}
        Room::TooLong => {
            typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
        }
        Room::Grow(capacity) => {
            let storage = typed_call!(FAMILY, 0x00b2_3aa0, allocate_vectors(e, capacity, 0));
            let first = e.mem.u32(t + 0x0C);
            let copied = typed_call!(
                FAMILY,
                0x00b2_5ca0,
                super::frond_leaf_geometry::move_guide_vectors(
                    e,
                    first,
                    position,
                    storage,
                    t + 8,
                    0u32,
                    0u32
                )
            );
            typed_call!(
                FAMILY,
                0x00b2_4290,
                super::frond_leaf_geometry::fill_guide_vectors(
                    e,
                    copied,
                    count,
                    value.addr(),
                    t + 8,
                    0u32,
                    0u32
                )
            );
            let filled = count.wrapping_mul(0x18).wrapping_add(copied);
            let last = e.mem.u32(t + 0x10);
            typed_call!(
                FAMILY,
                0x00b2_5ca0,
                super::frond_leaf_geometry::move_guide_vectors(
                    e,
                    position,
                    last,
                    filled,
                    t + 8,
                    0u32,
                    0u32
                )
            );
            let new_len = vector_len(e, t, 0x18).wrapping_add(count);
            if e.mem.u32(t + 0x0C) != 0 {
                let first = e.mem.u32(t + 0x0C);
                let last = e.mem.u32(t + 0x10);
                typed_call!(
                    FAMILY,
                    0x00b2_0c30,
                    destroy_guide_vectors(e, 0, first, last)
                );
                let block = e.mem.u32(t + 0x0C);
                e.call(OPERATOR_DELETE, &args![block]);
            }
            finish_growth(e, t, 0x18, storage, capacity, new_len);
        }
        Room::Fits => {
            let after = (e.mem.u32(t + 0x10).wrapping_sub(position) as i32 / 0x18) as u32;
            e.with_stack(0x18, |e, temporary| {
                let temp = temporary.addr();
                typed_call!(
                    FAMILY,
                    0x00b2_31f0,
                    copy_guide_vector(e, temporary.cast(), value.cast())
                );
                if after < count {
                    let last = e.mem.u32(t + 0x10);
                    typed_call!(
                        FAMILY,
                        0x00b2_5ca0,
                        super::frond_leaf_geometry::move_guide_vectors(
                            e,
                            position,
                            last,
                            count.wrapping_mul(0x18).wrapping_add(position),
                            t + 8,
                            0u32,
                            0u32
                        )
                    );
                    let last = e.mem.u32(t + 0x10);
                    let surplus =
                        count.wrapping_sub((last.wrapping_sub(position) as i32 / 0x18) as u32);
                    typed_call!(
                        FAMILY,
                        0x00b2_4290,
                        super::frond_leaf_geometry::fill_guide_vectors(
                            e,
                            last,
                            surplus,
                            temp,
                            t + 8,
                            0u32,
                            0u32
                        )
                    );
                    let end = count.wrapping_mul(0x18).wrapping_add(e.mem.u32(t + 0x10));
                    e.mem.set_u32(t + 0x10, end);
                    let stop = e.mem.u32(t + 0x10).wrapping_sub(count.wrapping_mul(0x18));
                    let mut element = position;
                    while element != stop {
                        typed_call!(
                            FAMILY,
                            0x00b2_4f40,
                            super::frond_leaf_geometry::assign_guides(
                                e,
                                Ptr::new(OneWord::one_word(element)),
                                Ptr::new(temp)
                            )
                        );
                        element = element.wrapping_add(0x18);
                    }
                    typed_call!(
                        FAMILY,
                        0x00b1_ec70,
                        super::vector_storage::tidy_nested_records(e, Ptr::new(temp))
                    );
                    typed_call!(FAMILY, 0x00b3_9460, spline::fn_00b39460(e, temporary));
                } else {
                    let old_last = e.mem.u32(t + 0x10);
                    let tail = old_last.wrapping_sub(count.wrapping_mul(0x18));
                    let this_last = e.mem.u32(t + 0x10);
                    let end = typed_call!(
                        FAMILY,
                        0x00b2_5ca0,
                        super::frond_leaf_geometry::move_guide_vectors(
                            e,
                            tail,
                            old_last,
                            this_last,
                            t + 8,
                            0u32,
                            0u32
                        )
                    );
                    e.mem.set_u32(t + 0x10, end);
                    typed_call!(
                        FAMILY,
                        0x00b2_39e0,
                        move_guide_vectors_backward(e, position, tail, old_last)
                    );
                    let stop = count.wrapping_mul(0x18).wrapping_add(position);
                    let mut element = position;
                    while element != stop {
                        typed_call!(
                            FAMILY,
                            0x00b2_4f40,
                            super::frond_leaf_geometry::assign_guides(
                                e,
                                Ptr::new(OneWord::one_word(element)),
                                Ptr::new(temp)
                            )
                        );
                        element = element.wrapping_add(0x18);
                    }
                    typed_call!(
                        FAMILY,
                        0x00b1_ec70,
                        super::vector_storage::tidy_nested_records(e, Ptr::new(temp))
                    );
                    let proxy = e.mem.u32(temp);
                    e.call(OPERATOR_DELETE, &args![proxy]);
                }
            });
        }
    }
}

// Typed from 00b21560
/// Inserts copies of a 0x2c-byte texture, including its owned filename. Grows storage or first
/// copies the value to a temporary and moves the tail in place, constructing past the old end and
/// assigning within it. Destroys the old strings and temporary as required.
pub fn insert_textures(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    position: u32,
    count: u32,
    value: Ptr,
) {
    let t = this.addr();
    match insert_room(e, t, 0x2C, 0x05d1_745d, count) {
        Room::Nothing => {}
        Room::TooLong => {
            typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
        }
        Room::Grow(capacity) => {
            let storage = typed_call!(FAMILY, 0x00b2_3b50, allocate_textures(e, capacity, 0));
            let first = e.mem.u32(t + 0x0C);
            let copied = typed_call!(
                FAMILY,
                0x00b2_3f10,
                super::frond_leaf_geometry::copy_textures(e, first, position, storage, t + 8)
            );
            typed_call!(
                FAMILY,
                0x00b2_43a0,
                super::frond_leaf_geometry::fill_textures(
                    e,
                    copied,
                    count,
                    value.addr(),
                    t + 8,
                    0u32,
                    0u32
                )
            );
            let filled = count.wrapping_mul(0x2C).wrapping_add(copied);
            let last = e.mem.u32(t + 0x10);
            typed_call!(
                FAMILY,
                0x00b2_47b0,
                super::frond_leaf_geometry::copy_texture_range(e, position, last, filled, t + 8)
            );
            let new_len = vector_len(e, t, 0x2C).wrapping_add(count);
            if e.mem.u32(t + 0x0C) != 0 {
                let last = e.mem.u32(t + 0x10);
                let mut element = e.mem.u32(t + 0x0C);
                while element != last {
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a730,
                        forms::debug_string::tidy(e, element, true, 0u32)
                    );
                    element = element.wrapping_add(0x2C);
                }
                let block = e.mem.u32(t + 0x0C);
                e.call(OPERATOR_DELETE, &args![block]);
            }
            finish_growth(e, t, 0x2C, storage, capacity, new_len);
        }
        Room::Fits => {
            let after = (e.mem.u32(t + 0x10).wrapping_sub(position) as i32 / 0x2C) as u32;
            e.with_stack(0x2C, |e, temporary| {
                let temp = temporary.addr();
                typed_call!(
                    FAMILY,
                    0x00b2_2f80,
                    copy_texture(e, temporary.cast(), value.cast())
                );
                if after < count {
                    let last = e.mem.u32(t + 0x10);
                    typed_call!(
                        FAMILY,
                        0x00b2_3f10,
                        super::frond_leaf_geometry::copy_textures(
                            e,
                            position,
                            last,
                            count.wrapping_mul(0x2C).wrapping_add(position),
                            t + 8
                        )
                    );
                    let last = e.mem.u32(t + 0x10);
                    let surplus =
                        count.wrapping_sub((last.wrapping_sub(position) as i32 / 0x2C) as u32);
                    typed_call!(
                        FAMILY,
                        0x00b2_43a0,
                        super::frond_leaf_geometry::fill_textures(
                            e,
                            last,
                            surplus,
                            temp,
                            t + 8,
                            0u32,
                            0u32
                        )
                    );
                    let end = count.wrapping_mul(0x2C).wrapping_add(e.mem.u32(t + 0x10));
                    e.mem.set_u32(t + 0x10, end);
                    let stop = e.mem.u32(t + 0x10).wrapping_sub(count.wrapping_mul(0x2C));
                    let mut element = position;
                    while element != stop {
                        typed_call!(
                            FAMILY,
                            0x00b2_4a80,
                            super::frond_leaf_geometry::assign_texture(
                                e,
                                Ptr::new(OneWord::one_word(element)),
                                Ptr::new(temp)
                            )
                        );
                        element = element.wrapping_add(0x2C);
                    }
                } else {
                    let old_last = e.mem.u32(t + 0x10);
                    let tail = old_last.wrapping_sub(count.wrapping_mul(0x2C));
                    let this_last = e.mem.u32(t + 0x10);
                    let end = typed_call!(
                        FAMILY,
                        0x00b2_47b0,
                        super::frond_leaf_geometry::copy_texture_range(
                            e,
                            tail,
                            old_last,
                            this_last,
                            t + 8
                        )
                    );
                    e.mem.set_u32(t + 0x10, end);
                    typed_call!(
                        FAMILY,
                        0x00b2_3b00,
                        move_textures_backward(e, position, tail, old_last)
                    );
                    let stop = count.wrapping_mul(0x2C).wrapping_add(position);
                    let mut element = position;
                    while element != stop {
                        typed_call!(
                            FAMILY,
                            0x00b2_4a80,
                            super::frond_leaf_geometry::assign_texture(
                                e,
                                Ptr::new(OneWord::one_word(element)),
                                Ptr::new(temp)
                            )
                        );
                        element = element.wrapping_add(0x2C);
                    }
                }
                typed_call!(
                    forms::FAMILY,
                    0x0044_a730,
                    forms::debug_string::tidy(e, temp, true, 0u32)
                );
            });
        }
    }
}

// Typed from 00b21e00
/// Inserts copies of a three-word vector. Grows storage or saves the value before moving the tail
/// within capacity; copies beyond the end are constructed, the remaining elements assigned. Word
/// copies preserve even signalling NaN bits.
pub fn insert_vectors(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    position: u32,
    count: u32,
    value: Ptr,
) {
    let t = this.addr();
    match insert_room(e, t, 0xC, 0x1555_5555, count) {
        Room::Nothing => {}
        Room::TooLong => {
            typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
        }
        Room::Grow(capacity) => {
            let storage = typed_call!(FAMILY, 0x00b2_3bb0, allocate_vec3s(e, capacity, 0));
            let first = e.mem.u32(t + 0x0C);
            let copied = typed_call!(
                FAMILY,
                0x00b1_7740,
                super::branch_sort::relocate_vec3s(e, first, position, storage, t + 8)
            );
            typed_call!(
                FAMILY,
                0x00b2_44a0,
                super::frond_leaf_geometry::fill_vectors(
                    e,
                    copied,
                    count,
                    value.addr(),
                    t + 8,
                    0u32,
                    0u32
                )
            );
            let filled = count.wrapping_mul(0xC).wrapping_add(copied);
            let last = e.mem.u32(t + 0x10);
            typed_call!(
                FAMILY,
                0x00b1_7740,
                super::branch_sort::relocate_vec3s(e, position, last, filled, t + 8)
            );
            let new_len = vector_len(e, t, 0xC).wrapping_add(count);
            if e.mem.u32(t + 0x0C) != 0 {
                let block = e.mem.u32(t + 0x0C);
                e.call(OPERATOR_DELETE, &args![block]);
            }
            finish_growth(e, t, 0xC, storage, capacity, new_len);
        }
        Room::Fits => {
            let after = (e.mem.u32(t + 0x10).wrapping_sub(position) as i32 / 0xC) as u32;
            let temporary = [
                e.mem.u32(value.addr()),
                e.mem.u32(value.addr() + 4),
                e.mem.u32(value.addr() + 8),
            ];
            if after < count {
                let last = e.mem.u32(t + 0x10);
                typed_call!(
                    FAMILY,
                    0x00b1_7740,
                    super::branch_sort::relocate_vec3s(
                        e,
                        position,
                        last,
                        count.wrapping_mul(0xC).wrapping_add(position),
                        t + 8
                    )
                );
                e.with_stack(0xC, |e, copy| {
                    for (i, word) in (0u32..).zip(temporary.iter()) {
                        e.mem.set_u32(copy.addr() + 4 * i, *word);
                    }
                    let last = e.mem.u32(t + 0x10);
                    let surplus =
                        count.wrapping_sub((last.wrapping_sub(position) as i32 / 0xC) as u32);
                    typed_call!(
                        FAMILY,
                        0x00b2_44a0,
                        super::frond_leaf_geometry::fill_vectors(
                            e,
                            last,
                            surplus,
                            copy.addr(),
                            t + 8,
                            0u32,
                            0u32
                        )
                    );
                });
                let end = count.wrapping_mul(0xC).wrapping_add(e.mem.u32(t + 0x10));
                e.mem.set_u32(t + 0x10, end);
                let stop = e.mem.u32(t + 0x10).wrapping_sub(count.wrapping_mul(0xC));
                let mut element = position;
                while element != stop {
                    for (i, word) in (0u32..).zip(temporary.iter()) {
                        e.mem.set_u32(element + 4 * i, *word);
                    }
                    element = element.wrapping_add(0xC);
                }
            } else {
                let old_last = e.mem.u32(t + 0x10);
                let tail = old_last.wrapping_sub(count.wrapping_mul(0xC));
                let this_last = e.mem.u32(t + 0x10);
                let end = typed_call!(
                    FAMILY,
                    0x00b1_6dc0,
                    super::branch_sort::copy_vec3s(e, tail, old_last, this_last, t + 8)
                );
                e.mem.set_u32(t + 0x10, end);
                typed_call!(
                    FAMILY,
                    0x00b1_69c0,
                    super::branch_sort::copy_vec3s_backward(e, position, tail, old_last)
                );
                let stop = count.wrapping_mul(0xC).wrapping_add(position);
                let mut element = position;
                while element != stop {
                    for (i, word) in (0u32..).zip(temporary.iter()) {
                        e.mem.set_u32(element + 4 * i, *word);
                    }
                    element = element.wrapping_add(0xC);
                }
            }
        }
    }
}

// Typed from 00b22650
/// Destroys each float vector in the half-open range, then releases its proxy. The outer element
/// itself is not deleted.
pub fn destroy_float_vectors(e: &mut Engine, _this: u32, first: u32, last: u32) {
    let mut element = first;
    while element != last {
        e.call(FLOAT_VECTOR_TIDY, &args![element]);
        let proxy = e.mem.u32(element);
        e.call(OPERATOR_DELETE, &args![proxy]);
        element = element.wrapping_add(0x18);
    }
}

// Typed from 00b22700
/// Inserts copies of a float vector into a vector of 0x18-byte elements. Grows storage or saves
/// an owning temporary before moving an aliased tail in place; destroys the old vectors or
/// temporary after copying.
pub fn insert_float_vectors(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    position: u32,
    count: u32,
    value: Ptr,
) {
    let t = this.addr();
    match insert_room(e, t, 0x18, 0x0aaa_aaaa, count) {
        Room::Nothing => {}
        Room::TooLong => {
            typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
        }
        Room::Grow(capacity) => {
            let storage = typed_call!(FAMILY, 0x00b2_3aa0, allocate_vectors(e, capacity, 0));
            let first = e.mem.u32(t + 0x0C);
            let copied = typed_call!(
                FAMILY,
                0x00b2_5e20,
                super::frond_leaf_geometry::move_float_vectors(
                    e,
                    first,
                    position,
                    storage,
                    t + 8,
                    0u32,
                    0u32
                )
            );
            typed_call!(
                FAMILY,
                0x00b2_4580,
                super::frond_leaf_geometry::fill_float_vectors(
                    e,
                    copied,
                    count,
                    value.addr(),
                    t + 8,
                    0u32,
                    0u32
                )
            );
            let filled = count.wrapping_mul(0x18).wrapping_add(copied);
            let last = e.mem.u32(t + 0x10);
            typed_call!(
                FAMILY,
                0x00b2_5e20,
                super::frond_leaf_geometry::move_float_vectors(
                    e,
                    position,
                    last,
                    filled,
                    t + 8,
                    0u32,
                    0u32
                )
            );
            let new_len = vector_len(e, t, 0x18).wrapping_add(count);
            if e.mem.u32(t + 0x0C) != 0 {
                let first = e.mem.u32(t + 0x0C);
                let last = e.mem.u32(t + 0x10);
                typed_call!(
                    FAMILY,
                    0x00b2_2650,
                    destroy_float_vectors(e, 0, first, last)
                );
                let block = e.mem.u32(t + 0x0C);
                e.call(OPERATOR_DELETE, &args![block]);
            }
            finish_growth(e, t, 0x18, storage, capacity, new_len);
        }
        Room::Fits => {
            let after = (e.mem.u32(t + 0x10).wrapping_sub(position) as i32 / 0x18) as u32;
            e.with_stack(0x18, |e, temporary| {
                let temp = temporary.addr();
                typed_call!(
                    FAMILY,
                    0x00b2_2ff0,
                    copy_float_vector(e, temporary.cast(), value.cast())
                );
                if after < count {
                    let last = e.mem.u32(t + 0x10);
                    typed_call!(
                        FAMILY,
                        0x00b2_5e20,
                        super::frond_leaf_geometry::move_float_vectors(
                            e,
                            position,
                            last,
                            count.wrapping_mul(0x18).wrapping_add(position),
                            t + 8,
                            0u32,
                            0u32
                        )
                    );
                    let last = e.mem.u32(t + 0x10);
                    let surplus =
                        count.wrapping_sub((last.wrapping_sub(position) as i32 / 0x18) as u32);
                    typed_call!(
                        FAMILY,
                        0x00b2_4580,
                        super::frond_leaf_geometry::fill_float_vectors(
                            e,
                            last,
                            surplus,
                            temp,
                            t + 8,
                            0u32,
                            0u32
                        )
                    );
                    let end = count.wrapping_mul(0x18).wrapping_add(e.mem.u32(t + 0x10));
                    e.mem.set_u32(t + 0x10, end);
                    let stop = e.mem.u32(t + 0x10).wrapping_sub(count.wrapping_mul(0x18));
                    let mut element = position;
                    while element != stop {
                        typed_call!(
                            FAMILY,
                            0x00b1_d5d0,
                            super::frondengine::assign_float_vector(
                                e,
                                Ptr::new(OneWord::one_word(element)),
                                Ptr::new(temp)
                            )
                        );
                        element = element.wrapping_add(0x18);
                    }
                    e.call(FLOAT_VECTOR_TIDY, &args![temp]);
                    e.call(FLOAT_VECTOR_RELEASE, &args![temp]);
                } else {
                    let old_last = e.mem.u32(t + 0x10);
                    let tail = old_last.wrapping_sub(count.wrapping_mul(0x18));
                    let this_last = e.mem.u32(t + 0x10);
                    let end = typed_call!(
                        FAMILY,
                        0x00b2_5e20,
                        super::frond_leaf_geometry::move_float_vectors(
                            e,
                            tail,
                            old_last,
                            this_last,
                            t + 8,
                            0u32,
                            0u32
                        )
                    );
                    e.mem.set_u32(t + 0x10, end);
                    typed_call!(
                        FAMILY,
                        0x00b2_3c10,
                        move_float_vectors_backward(e, position, tail, old_last)
                    );
                    let stop = count.wrapping_mul(0x18).wrapping_add(position);
                    let mut element = position;
                    while element != stop {
                        typed_call!(
                            FAMILY,
                            0x00b1_d5d0,
                            super::frondengine::assign_float_vector(
                                e,
                                Ptr::new(OneWord::one_word(element)),
                                Ptr::new(temp)
                            )
                        );
                        element = element.wrapping_add(0x18);
                    }
                    e.call(FLOAT_VECTOR_TIDY, &args![temp]);
                    let proxy = e.mem.u32(temp);
                    e.call(OPERATOR_DELETE, &args![proxy]);
                }
            });
        }
    }
}

// Typed from 00b22f80
/// `SFrondTexture`'s copy constructor: initializes an empty filename, assigns the source
/// filename, then copies the four floats through FLD/FSTP. Returns `this`.
pub fn copy_texture(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        forms::debug_string::tidy(e, t, false, 0u32)
    );
    let npos = e.mem.u32(STRING_NPOS);
    typed_call!(
        forms::FAMILY,
        0x0044_a580,
        forms::debug_string::assign_range(e, t, o, 0u32, npos)
    );
    for offset in [0x1Cu32, 0x20, 0x24, 0x28] {
        copy_float(e, t + offset, o + offset);
    }
    this
}

// Typed from 00b22ff0
/// Constructs a float vector proxy, buys the source count of words, then copies the checked range
/// into its new storage. The copied float words retain their bits. Returns `this`.
pub fn copy_float_vector(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    e.call(FLOAT_VECTOR_CONSTRUCT_PROXY, &args![this, 0u32]);
    let count = (e.mem.u32(o + 0x10).wrapping_sub(e.mem.u32(o + 0x0C)) as i32 >> 2) as u32;
    if typed_call!(
        forms::FAMILY,
        0x0044_a240,
        forms::word_vector::word_vector_buy(e, this.addr(), count)
    ) {
        let last = e.mem.u32(o + 0x10);
        let last_proxy = checked_iterator(e, o, last);
        let first = e.mem.u32(o + 0x0C);
        let first_proxy = checked_iterator(e, o, first);
        let storage = e.mem.u32(t + 0x0C);
        let end = typed_call!(
            FAMILY,
            0x00b2_4960,
            super::frond_leaf_geometry::move_words(
                e,
                first_proxy,
                first,
                last_proxy,
                last,
                storage,
                t + 8
            )
        );
        e.mem.set_u32(t + 0x10, end);
    }
    this
}

// Typed from 00b231f0
/// Constructs the proxy and storage of a guide vector, then copy-constructs its 0x38-byte guides
/// in order. An empty source allocates no element storage. Returns `this`.
pub fn copy_guide_vector(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    typed_call!(FAMILY, 0x00b2_0ba0, construct_proxy(e, this, 0));
    let count = (e.mem.u32(o + 0x10).wrapping_sub(e.mem.u32(o + 0x0C)) as i32 / 0x38) as u32;
    if typed_call!(
        FAMILY,
        0x00b1_eb00,
        super::vector_storage::buy_nested_records(e, this.cast(), count)
    ) {
        let last = e.mem.u32(o + 0x10);
        checked_iterator(e, o, last);
        let first = e.mem.u32(o + 0x0C);
        checked_iterator(e, o, first);
        let storage = e.mem.u32(t + 0x0C);
        let end = typed_call!(
            FAMILY,
            0x00b2_5fa0,
            super::frond_leaf_geometry::construct_guides(
                e,
                first,
                last,
                storage,
                t + 8,
                0u32,
                0u32
            )
        );
        e.mem.set_u32(t + 0x10, end);
    }
    this
}

// Typed from 00b23460
/// Advances a checked iterator by `count` 0x38-byte elements. Reports a missing proxy or a
/// position outside the owner's first..=last range, then writes the computed position and returns
/// the iterator.
pub fn advance_vertex_iterator(e: &mut Engine, this: Ptr, count: i32) -> Ptr {
    advance_iterator(e, this.addr(), count, 0x38);
    this
}

// Typed from 00b23520
/// Advances a checked iterator by `count` 0x2c-byte elements, checking its proxy and both bounds.
/// Returns the iterator.
pub fn advance_texture_iterator(e: &mut Engine, this: Ptr, count: i32) -> Ptr {
    advance_iterator(e, this.addr(), count, 0x2C);
    this
}

// Typed from 00b235e0
/// Advances a checked iterator by `count` three-word elements, checking its proxy and both
/// bounds. Returns the iterator.
pub fn advance_vector_iterator(e: &mut Engine, this: Ptr, count: i32) -> Ptr {
    advance_iterator(e, this.addr(), count, 0xC);
    this
}

// Typed from 00b236a0
/// Copies six-word elements forwards in address order and returns the destination end. Each word
/// is read immediately before its store, including with overlapping ranges.
pub fn copy_six_words(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    let mut target = destination;
    let mut source = first;
    while source != last {
        for word in 0..6 {
            let value = e.mem.u32(source + 4 * word);
            e.mem.set_u32(target + 4 * word, value);
        }
        target = target.wrapping_add(0x18);
        source = source.wrapping_add(0x18);
    }
    ((last.wrapping_sub(first) as i32 / 0x18) as u32)
        .wrapping_mul(0x18)
        .wrapping_add(destination)
}

// Typed from 00b23760
/// Assigns 0x38-byte guides forwards through their assignment operator and returns the
/// destination end.
pub fn assign_guides(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    let mut target = destination;
    let mut source = first;
    while source != last {
        typed_call!(
            FAMILY,
            0x00b2_49d0,
            super::frond_leaf_geometry::assign_guide(
                e,
                Ptr::new(OneWord::one_word(target)),
                Ptr::new(OneWord::one_word(source))
            )
        );
        target = target.wrapping_add(0x38);
        source = source.wrapping_add(0x38);
    }
    ((last.wrapping_sub(first) as i32 / 0x38) as u32)
        .wrapping_mul(0x38)
        .wrapping_add(destination)
}

// Typed from 00b23830
/// Assigns 0x2c-byte textures forwards through their assignment operator and returns the
/// destination end.
pub fn assign_textures(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    let mut target = destination;
    let mut source = first;
    while source != last {
        typed_call!(
            FAMILY,
            0x00b2_4a80,
            super::frond_leaf_geometry::assign_texture(
                e,
                Ptr::new(OneWord::one_word(target)),
                Ptr::new(OneWord::one_word(source))
            )
        );
        target = target.wrapping_add(0x2C);
        source = source.wrapping_add(0x2C);
    }
    ((last.wrapping_sub(first) as i32 / 0x2C) as u32)
        .wrapping_mul(0x2C)
        .wrapping_add(destination)
}

// Typed from 00b238e0
/// Forwards a guide range and destination end to the backward assignment loop, with three unused
/// flag words. Returns the destination start.
pub fn move_guides_backward(e: &mut Engine, first: u32, last: u32, destination_end: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_40b0,
        super::frond_leaf_geometry::assign_guides_backward(
            e,
            first,
            last,
            destination_end,
            0u32,
            0u32,
            0u32
        )
    )
}

// Typed from 00b23930
/// Forwards a vertex range and destination end to the backward word-copy loop, with three unused
/// flag words. Returns the destination start.
pub fn move_vertices_backward(e: &mut Engine, first: u32, last: u32, destination_end: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_4710,
        super::frond_leaf_geometry::copy_vertices_backward(
            e,
            first,
            last,
            destination_end,
            0u32,
            0u32,
            0u32
        )
    )
}

// Typed from 00b23980
/// Allocates `count` 0x38-byte elements, including a zero-byte request. Throws bad_alloc if the
/// byte size overflows; the hint is unread.
pub fn allocate_vertices(e: &mut Engine, count: u32, _unused_1: u32) -> u32 {
    allocate_elements(e, count, 0x38)
}

// Typed from 00b239e0
/// Moves six-word guide-vector elements backwards by exchanging each source with its destination
/// through the vector move operation. Returns the destination start.
pub fn move_guide_vectors_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination_end: u32,
) -> u32 {
    let start = destination_end
        .wrapping_sub(((last.wrapping_sub(first) as i32 / 0x18) as u32).wrapping_mul(0x18));
    let mut target = destination_end;
    let mut source = last;
    while first != source {
        source = source.wrapping_sub(0x18);
        target = target.wrapping_sub(0x18);
        typed_call!(
            FAMILY,
            0x00b2_67a0,
            super::frond_leaf_geometry::swap_guide_vectors(
                e,
                Ptr::new(OneWord::one_word(target)),
                Ptr::new(OneWord::one_word(source))
            )
        );
    }
    start
}

// Typed from 00b23aa0
/// Allocates `count` 0x18-byte elements, including a zero-byte request. Throws bad_alloc if the
/// byte size overflows; the hint is unread.
pub fn allocate_vectors(e: &mut Engine, count: u32, _unused_1: u32) -> u32 {
    allocate_elements(e, count, 0x18)
}

// Typed from 00b23b00
/// Forwards a texture range and destination end to the backward assignment loop, with three
/// unused flag words. Returns the destination start.
pub fn move_textures_backward(e: &mut Engine, first: u32, last: u32, destination_end: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_4830,
        super::frond_leaf_geometry::assign_textures_backward(
            e,
            first,
            last,
            destination_end,
            0u32,
            0u32,
            0u32
        )
    )
}

// Typed from 00b23b50
/// Allocates `count` 0x2c-byte elements, including a zero-byte request. Throws bad_alloc if the
/// byte size overflows; the hint is unread.
pub fn allocate_textures(e: &mut Engine, count: u32, _unused_1: u32) -> u32 {
    allocate_elements(e, count, 0x2C)
}

// Typed from 00b23bb0
/// Allocates `count` three-word elements, including a zero-byte request. Throws bad_alloc if the
/// byte size overflows; the hint is unread.
pub fn allocate_vec3s(e: &mut Engine, count: u32, _unused_1: u32) -> u32 {
    allocate_elements(e, count, 0xC)
}

// Typed from 00b23c10
/// Moves six-word float-vector elements backwards by exchanging each source with its destination
/// through the vector move operation. Returns the destination start.
pub fn move_float_vectors_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination_end: u32,
) -> u32 {
    let mut target = destination_end;
    let mut source = last;
    while first != source {
        source = source.wrapping_sub(0x18);
        target = target.wrapping_sub(0x18);
        typed_call!(
            FAMILY,
            0x00b2_6570,
            super::frond_leaf_geometry::swap_float_vectors(
                e,
                Ptr::new(OneWord::one_word(target)),
                Ptr::new(OneWord::one_word(source))
            )
        );
    }
    destination_end
        .wrapping_sub(((last.wrapping_sub(first) as i32 / 0x18) as u32).wrapping_mul(0x18))
}

// Typed from 00b23cd0
/// Introsorts 0x38-byte guides: partitions ranges over 32 elements while the depth budget is
/// positive, recurses into the smaller partition and iterates on the larger. Finishes with heap
/// sort when the budget is spent, otherwise insertion sort.
pub fn sort_guides(e: &mut Engine, first: u32, last: u32, ideal: i32, comparison: u8) {
    let mut first = first;
    let mut last = last;
    let mut ideal = ideal;
    let mut count = (last.wrapping_sub(first) as i32) / 0x38;
    while count > 0x20 && ideal > 0 {
        let (middle_first, middle_last) = e.with_stack(8, |e, pair| {
            typed_call!(
                FAMILY,
                0x00b2_5680,
                super::frond_leaf_geometry::partition_guides(
                    e,
                    Ptr::new(OneWord::one_word(pair)),
                    first,
                    last,
                    comparison
                )
            );
            (e.mem.u32(pair.addr()), e.mem.u32(pair.addr() + 4))
        });
        ideal /= 2;
        ideal = ideal / 2 + ideal;
        let below = (middle_first.wrapping_sub(first) as i32) / 0x38;
        let above = (last.wrapping_sub(middle_last) as i32) / 0x38;
        if below < above {
            typed_call!(
                FAMILY,
                0x00b2_3cd0,
                sort_guides(e, first, middle_first, ideal, comparison)
            );
            first = middle_last;
        } else {
            typed_call!(
                FAMILY,
                0x00b2_3cd0,
                sort_guides(e, middle_last, last, ideal, comparison)
            );
            last = middle_first;
        }
        count = (last.wrapping_sub(first) as i32) / 0x38;
    }
    if count > 0x20 {
        if (last.wrapping_sub(first) as i32) / 0x38 > 1 {
            typed_call!(
                FAMILY,
                0x00b2_6260,
                super::frond_leaf_geometry::make_heap(e, first, last, comparison, 0u32, 0u32)
            );
        }
        let mut end = last;
        while (end.wrapping_sub(first) as i32) / 0x38 > 1 {
            typed_call!(
                FAMILY,
                0x00b2_6ca0,
                super::frond_leaf_geometry::pop_heap(e, first, end, comparison)
            );
            end = end.wrapping_sub(0x38);
        }
    } else if count > 1 {
        typed_call!(
            FAMILY,
            0x00b2_62d0,
            super::frond_leaf_geometry::insertion_sort(e, first, last, u32::from(comparison), 0u32)
        );
    }
}
