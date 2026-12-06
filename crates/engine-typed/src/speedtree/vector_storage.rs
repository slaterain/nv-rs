//! Storage, single-element inserts and destruction for the PC SpeedTree containers.

use super::branch::{checked_iterator, vector_len, INVALID_PARAMETER, OPERATOR_DELETE};
use super::{flare_vectors, frond_vectors, geometry_storage, run_00b0eca0, run_00b32410, FAMILY};
use crate::forms::{self, debug_string};
use engine_core::abi::OneWord;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

const FIRST: u32 = 0x0c;
const LAST: u32 = 0x10;
const END: u32 = 0x14;
const ALLOCATE_PROXY: u32 = 0x0044_d670;

fn clear_storage(e: &mut Engine, vector: u32) {
    for offset in [FIRST, LAST, END] {
        e.mem.set_u32(vector.wrapping_add(offset), 0);
    }
}

// Typed from 00b1e970
/// Tidies a vector of 0x38-byte vertices. The elements have trivial destructors and the proxy
/// remains owned by the caller.
pub fn tidy_frond_vertices(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    if first != 0 {
        let last = e.mem.u32(vector.wrapping_add(LAST));
        let mut element = first;
        while element != last {
            element = element.wrapping_add(0x38);
        }
        let _capacity = (e.mem.u32(vector.wrapping_add(END)).wrapping_sub(first) as i32) / 0x38;
        let storage = e.mem.u32(vector.wrapping_add(FIRST));
        e.call(OPERATOR_DELETE, &args![storage]);
    }
    clear_storage(e, vector);
}

fn buy_storage(
    e: &mut Engine,
    this: Ptr,
    count: u32,
    size: u32,
    allocate_backing_block: impl FnOnce(&mut Engine, u32) -> u32,
) -> bool {
    let vector = this.addr();
    clear_storage(e, vector);
    if count == 0 {
        return false;
    }
    if count > u32::MAX / size {
        typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
    } else {
        let storage = allocate_backing_block(e, count);
        e.mem.set_u32(vector.wrapping_add(FIRST), storage);
        e.mem.set_u32(vector.wrapping_add(LAST), storage);
        e.mem.set_u32(
            vector.wrapping_add(END),
            storage.wrapping_add(count.wrapping_mul(size)),
        );
    }
    true
}

fn construct_proxy(e: &mut Engine, vector: u32) {
    let proxy = e.call(ALLOCATE_PROXY, &args![1u32, 0u32]).u32();
    if proxy != 0 {
        e.mem.set_u32(proxy, vector);
    }
    e.mem.set_u32(vector, proxy);
}

fn insert_one(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    (proxy, position, value): (u32, u32, Ptr),
    size: i32,
    insert_single_value: impl FnOnce(&mut Engine, Ptr, u32, u32, Ptr),
    advance_result_iterator: impl FnOnce(&mut Engine, Ptr, i32),
) -> Ptr {
    let vector = this.addr();
    let mut offset = 0;
    if vector_len(e, vector, size) != 0 {
        let first = e.mem.u32(vector.wrapping_add(FIRST));
        let own_proxy = checked_iterator(e, vector, first);
        if proxy == 0 || proxy != own_proxy {
            e.call(INVALID_PARAMETER, &args![]);
        }
        offset = position.wrapping_sub(first) as i32 / size;
    }
    insert_single_value(e, this, proxy, position, value);
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    let new_proxy = checked_iterator(e, vector, first);
    e.with_stack(8, |e, it| {
        e.mem.set_u32(it.addr(), new_proxy);
        e.mem.set_u32(it.addr() + 4, first);
        advance_result_iterator(e, it, offset);
        let proxy = e.mem.u32(it.addr());
        let position = e.mem.u32(it.addr() + 4);
        e.mem.set_u32(out.addr(), proxy);
        e.mem.set_u32(out.addr().wrapping_add(4), position);
    });
    out
}

// Typed from 00b1fab0
/// Inserts one 12-byte element. In a nonempty vector, checks that the insertion iterator has
/// the vector's proxy and saves the element offset. Returns an iterator at that offset from
/// the start pointer reloaded after insertion.
pub fn insert_triple(e: &mut Engine, this: Ptr, out: Ptr, proxy: u32, at: u32, value: Ptr) -> Ptr {
    insert_one(
        e,
        this,
        out,
        (proxy, at, value),
        12,
        |e, this, proxy, position, value| {
            typed_call!(
                FAMILY,
                0x00b2_1e00,
                frond_vectors::insert_vectors(e, this, proxy, position, 1, value)
            );
        },
        |e, iterator, offset| {
            typed_call!(
                FAMILY,
                0x00b2_35e0,
                frond_vectors::advance_vector_iterator(e, iterator, offset)
            );
        },
    )
}

// Typed from 00b1fbe0
/// Clears the storage pointers for the vector of 12-byte elements. Returns false for zero
/// count, invokes the length-error path if the size would overflow, and otherwise sets up
/// empty storage with room for `count` elements.
pub fn buy_triples(e: &mut Engine, this: Ptr, count: u32) -> bool {
    buy_storage(e, this, count, 12, |e, count| {
        typed_call!(
            FAMILY,
            0x00b2_3bb0,
            frond_vectors::allocate_vec3s(e, count, 0)
        )
    })
}

// Typed from 00b1fca0
/// Frees the backing storage of the vector of 12-byte elements when allocated and zeros its
/// first, last and capacity pointers. The elements have trivial destructors.
pub fn tidy_triples(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    if first != 0 {
        e.call(OPERATOR_DELETE, &args![first]);
    }
    clear_storage(e, vector);
}

// Typed from 00b1fd50
/// Inserts one 24-byte element. In a nonempty vector, validates the insertion proxy and saves
/// the element offset before insertion. Reloads the start pointer and returns a checked
/// iterator at that offset.
pub fn insert_record(e: &mut Engine, this: Ptr, out: Ptr, proxy: u32, at: u32, value: Ptr) -> Ptr {
    insert_one(
        e,
        this,
        out,
        (proxy, at, value),
        24,
        |e, this, proxy, position, value| {
            typed_call!(
                FAMILY,
                0x00b2_2700,
                frond_vectors::insert_float_vectors(e, this, proxy, position, 1, value)
            );
        },
        |e, iterator, offset| {
            typed_call!(
                FAMILY,
                0x00b1_6890,
                flare_vectors::advance_flares(e, iterator, offset as u32)
            );
        },
    )
}

// Typed from 00b1fe80
/// When backing storage exists, destroys the live range of 24-byte elements and reloads the
/// first pointer before freeing the storage. Zeros the three storage pointers.
pub fn tidy_records(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    if first != 0 {
        let last = e.mem.u32(vector.wrapping_add(LAST));
        typed_call!(
            FAMILY,
            0x00b2_2650,
            super::frond_vectors::destroy_float_vectors(e, this.addr(), first, last)
        );
        let storage = e.mem.u32(vector.wrapping_add(FIRST));
        e.call(OPERATOR_DELETE, &args![storage]);
    }
    clear_storage(e, vector);
}

// Typed from 00b1f590
/// Clears the storage pointers for the vector of 24-byte elements. Returns false for zero
/// count, invokes the length-error path if the size would overflow, and otherwise allocates
/// capacity for `count` elements.
pub fn buy_records(e: &mut Engine, this: Ptr, count: u32) -> bool {
    buy_storage(e, this, count, 24, |e, count| {
        typed_call!(
            FAMILY,
            0x00b2_3aa0,
            frond_vectors::allocate_vectors(e, count, 0)
        )
    })
}

// Typed from 00b1e3e0
/// Constructs a checked vector of 12-byte elements with empty storage. Allocates the iterator
/// proxy, sets its owner when available, and returns the vector.
///
/// The exception frame is not translated.
pub fn construct_triples(e: &mut Engine, this: Ptr) -> Ptr {
    construct_proxy(e, this.addr());
    typed_call!(FAMILY, 0x00b1_fbe0, buy_triples(e, this, 0));
    this
}

// Typed from 00b1e4c0
/// Appends a copy of a 12-byte element. With spare capacity it constructs the copy at the live
/// end and advances that pointer. When full it inserts at the checked end iterator.
pub fn push_triple(e: &mut Engine, this: Ptr, value: Ptr) {
    let vector = this.addr();
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    let last = e.mem.u32(vector.wrapping_add(LAST));
    let size = ((last.wrapping_sub(first) as i32) / 12) as u32;
    let capacity = if first == 0 {
        0
    } else {
        let bytes = e.mem.u32(vector.wrapping_add(END)).wrapping_sub(first) as i32;
        (bytes / 12) as u32
    };
    if size < capacity {
        typed_call!(
            FAMILY,
            0x00b2_44a0,
            super::frond_leaf_geometry::fill_vectors(
                e,
                last,
                1u32,
                value.addr(),
                vector.wrapping_add(8),
                0u32,
                0u32
            )
        );
        e.mem
            .set_u32(vector.wrapping_add(LAST), last.wrapping_add(12));
    } else {
        let proxy = checked_iterator(e, vector, last);
        e.with_stack(8, |e, out| {
            typed_call!(
                FAMILY,
                0x00b1_fab0,
                insert_triple(e, this, out, proxy, last, value)
            );
        });
    }
}

// Typed from 00b1e5d0
/// Tidies the live elements and storage of a vector of 24-byte elements, then frees its
/// iterator proxy.
///
/// The exception frame is not translated.
pub fn destroy_records(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00b1_fe80, tidy_records(e, this));
    e.call(OPERATOR_DELETE, &args![e.mem.u32(this.addr())]);
}

// Typed from 00b1eb00
/// Clears the storage pointers for the vector of 56-byte elements. Returns false for zero
/// count, invokes the length-error path if the size would overflow, and otherwise allocates
/// empty storage.
pub fn buy_nested_records(e: &mut Engine, this: Ptr, count: u32) -> bool {
    buy_storage(e, this, count, 56, |e, count| {
        typed_call!(
            FAMILY,
            0x00b2_3980,
            frond_vectors::allocate_vertices(e, count, 0)
        )
    })
}

// Typed from 00b1ebc0
/// Walks a half-open range in 56-byte strides. Destroys the nested vector in each element
/// and frees its iterator proxy.
///
/// The exception frame is not translated.
pub fn destroy_nested_range(e: &mut Engine, _this: Ptr, mut first: u32, last: u32) {
    while first != last {
        typed_call!(FAMILY, 0x00b1_e970, tidy_frond_vertices(e, Ptr::new(first)));
        e.call(OPERATOR_DELETE, &args![e.mem.u32(first)]);
        first = first.wrapping_add(56);
    }
}

// Typed from 00b1ec70
/// When backed by storage, destroys the live range of 56-byte elements, then frees the
/// reloaded first pointer. Zeros the three storage pointers.
pub fn tidy_nested_records(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    if first != 0 {
        let last = e.mem.u32(vector.wrapping_add(LAST));
        typed_call!(
            FAMILY,
            0x00b1_ebc0,
            destroy_nested_range(e, this, first, last)
        );
        let storage = e.mem.u32(vector.wrapping_add(FIRST));
        e.call(OPERATOR_DELETE, &args![storage]);
    }
    clear_storage(e, vector);
}

// Typed from 00b2df90
/// Clears the vector of 84-byte elements by passing its checked begin and end iterators
/// to the range erase. The scratch result iterator is discarded.
pub fn clear_string_records(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    let last = e.mem.u32(vector.wrapping_add(LAST));
    let last_proxy = checked_iterator(e, vector, last);
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    let first_proxy = checked_iterator(e, vector, first);
    e.with_stack(8, |e, out| {
        typed_call!(
            FAMILY,
            0x00b2_e250,
            super::geometry_storage::erase_elements(
                e,
                this.cast(),
                Ptr::new(OneWord::one_word(out)),
                first_proxy,
                first,
                last_proxy,
                last
            )
        );
    });
}

// Typed from 00b2e080
/// Clears the storage pointers for the vector of 84-byte elements. Returns false for zero
/// count, invokes the length-error path if the size would overflow, and otherwise allocates
/// capacity for `count` elements.
pub fn buy_string_records(e: &mut Engine, this: Ptr, count: u32) -> bool {
    buy_storage(e, this, count, 84, |e, count| {
        typed_call!(
            FAMILY,
            0x00b2_e4a0,
            geometry_storage::allocate_elements(e, count, 0)
        )
    })
}

// Typed from 00b2e140
/// Walks a half-open range in 84-byte strides and tidies the string at `+0x14` of each
/// element, freeing any heap buffer.
pub fn destroy_string_range(e: &mut Engine, _this: Ptr, mut first: u32, last: u32) {
    while first != last {
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            debug_string::tidy(e, first.wrapping_add(0x14), true, 0)
        );
        first = first.wrapping_add(84);
    }
}

// Typed from 00b3d800
/// Destroys the string at +0x14 of one 84-byte element and forwards the EAX left by `_Tidy`.
pub fn destroy_string_record(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        debug_string::tidy(e, this.addr().wrapping_add(0x14), true, 0)
    )
}

// Typed from 00b3d830
/// Constructs a checked vector of 84-byte elements. Allocates the proxy, records its owner
/// when available, and initializes empty storage. Returns the vector.
///
/// The exception frame is not translated.
pub fn construct_string_records(e: &mut Engine, this: Ptr) -> Ptr {
    construct_proxy(e, this.addr());
    typed_call!(FAMILY, 0x00b2_e080, buy_string_records(e, this, 0));
    this
}

// Typed from 00b0dce0
/// Constructs a checked vector of 4-byte elements. Allocates the proxy, records its owner
/// when available, and calls the storage initializer with zero capacity. Returns the vector.
///
/// The exception frame is not translated.
pub fn construct_words(e: &mut Engine, this: Ptr) -> Ptr {
    construct_proxy(e, this.addr());
    typed_call!(
        FAMILY,
        0x00b0_e730,
        super::basic_vectors::buy_ints(e, this.cast(), 0u32)
    );
    this
}

// Typed from 00b0ddc0
/// Appends a word. If the vector has spare capacity, copies the word to its end and advances
/// the end pointer by four bytes. Otherwise inserts at the checked end iterator.
pub fn push_word(e: &mut Engine, this: Ptr, value: Ptr) {
    let vector = this.addr();
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    let last = e.mem.u32(vector.wrapping_add(LAST));
    let size = ((last.wrapping_sub(first) as i32) >> 2) as u32;
    let capacity = if first == 0 {
        0
    } else {
        let bytes = e.mem.u32(vector.wrapping_add(END)).wrapping_sub(first) as i32;
        (bytes >> 2) as u32
    };
    if size < capacity {
        typed_call!(
            FAMILY,
            0x00b3_6b10,
            run_00b32410::word_fill_n(e, last, 1, value.addr())
        );
        e.mem
            .set_u32(vector.wrapping_add(LAST), last.wrapping_add(4));
    } else {
        let proxy = checked_iterator(e, vector, last);
        e.with_stack(8, |e, out| {
            typed_call!(
                FAMILY,
                0x00b0_e600,
                super::basic_vectors::insert_int(
                    e,
                    this.cast(),
                    Ptr::new(OneWord::one_word(out)),
                    proxy,
                    last,
                    value.cast()
                )
            );
        });
    }
}

// Typed from 00b0df00
/// Erases a word by moving the tail down one slot and decrementing the end pointer. Rebuilds
/// a checked iterator at the erased position, which may now be the end.
pub fn erase_word(e: &mut Engine, this: Ptr, out: Ptr, _proxy: u32, at: u32) -> Ptr {
    let vector = this.addr();
    let last = e.mem.u32(vector.wrapping_add(LAST));
    typed_call!(
        FAMILY,
        0x00b4_2e50,
        super::checked_vectors::move_words(e, at.wrapping_add(4), last, at)
    );
    let last = e.mem.u32(vector.wrapping_add(LAST)).wrapping_sub(4);
    e.mem.set_u32(vector.wrapping_add(LAST), last);
    e.mem.set_u32(out.addr(), 0);
    let proxy = checked_iterator(e, vector, at);
    e.mem.set_u32(out.addr(), proxy);
    e.mem.set_u32(out.addr().wrapping_add(4), at);
    out
}
