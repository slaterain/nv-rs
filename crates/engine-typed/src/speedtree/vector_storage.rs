//! Storage, single-element inserts and destruction for the PC SpeedTree containers.

use super::branch::{checked_iterator, vector_len, INVALID_PARAMETER, OPERATOR_DELETE};
use super::FAMILY;
use crate::forms::{self, debug_string};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

const FIRST: u32 = 0x0c;
const LAST: u32 = 0x10;
const END: u32 = 0x14;
const LENGTH_ERROR: u32 = 0x00b0_fb80;
const ALLOCATE_PROXY: u32 = 0x0044_d670;

fn clear_storage(e: &mut Engine, vector: u32) {
    for offset in [FIRST, LAST, END] {
        e.mem.set_u32(vector.wrapping_add(offset), 0);
    }
}

fn buy_storage(e: &mut Engine, this: Ptr, count: u32, size: u32, allocate: u32) -> bool {
    let vector = this.addr();
    clear_storage(e, vector);
    if count == 0 {
        return false;
    }
    if count > u32::MAX / size {
        e.call(LENGTH_ERROR, &args![]);
    } else {
        let storage = e.call(allocate, &args![count, 0u32]).u32();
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
    (size, insert, advance): (i32, u32, u32),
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
    e.call(insert, &args![this, proxy, position, 1u32, value]);
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    let new_proxy = checked_iterator(e, vector, first);
    e.with_stack(8, |e, it| {
        e.mem.set_u32(it.addr(), new_proxy);
        e.mem.set_u32(it.addr() + 4, first);
        e.call(advance, &args![it, offset]);
        let proxy = e.mem.u32(it.addr());
        let position = e.mem.u32(it.addr() + 4);
        e.mem.set_u32(out.addr(), proxy);
        e.mem.set_u32(out.addr().wrapping_add(4), position);
    });
    out
}

// Typed from 00b1fab0
/// Inserts a 12-byte element and returns the iterator at its offset after allocation.
pub fn insert_triple(e: &mut Engine, this: Ptr, out: Ptr, proxy: u32, at: u32, value: Ptr) -> Ptr {
    insert_one(
        e,
        this,
        out,
        (proxy, at, value),
        (12, 0x00b2_1e00, 0x00b2_35e0),
    )
}

// Typed from 00b1fbe0
/// Sets up storage for the vector of 12-byte elements.
pub fn buy_triples(e: &mut Engine, this: Ptr, count: u32) -> bool {
    buy_storage(e, this, count, 12, 0x00b2_3bb0)
}

// Typed from 00b1fca0
/// Releases the vector of 12-byte elements, whose elements have trivial destructors.
pub fn tidy_triples(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    if first != 0 {
        e.call(OPERATOR_DELETE, &args![first]);
    }
    clear_storage(e, vector);
}

// Typed from 00b1fd50
/// Inserts a 24-byte element and returns the iterator at its offset after allocation.
pub fn insert_record(e: &mut Engine, this: Ptr, out: Ptr, proxy: u32, at: u32, value: Ptr) -> Ptr {
    insert_one(
        e,
        this,
        out,
        (proxy, at, value),
        (24, 0x00b2_2700, 0x00b1_6890),
    )
}

// Typed from 00b1fe80
/// Destroys the elements and releases the storage of the vector of 24-byte elements.
pub fn tidy_records(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    if first != 0 {
        let last = e.mem.u32(vector.wrapping_add(LAST));
        e.call(0x00b2_2650, &args![this, first, last]);
        let storage = e.mem.u32(vector.wrapping_add(FIRST));
        e.call(OPERATOR_DELETE, &args![storage]);
    }
    clear_storage(e, vector);
}

// Typed from 00b1f590
/// Sets up storage for the vector of 24-byte elements.
pub fn buy_records(e: &mut Engine, this: Ptr, count: u32) -> bool {
    buy_storage(e, this, count, 24, 0x00b2_3aa0)
}

// Typed from 00b1e3e0
/// Constructs the checked vector of 12-byte elements with empty storage.
pub fn construct_triples(e: &mut Engine, this: Ptr) -> Ptr {
    construct_proxy(e, this.addr());
    typed_call!(FAMILY, 0x00b1_fbe0, buy_triples(e, this, 0));
    this
}

// Typed from 00b1e4c0
/// Appends a 12-byte element in spare storage or inserts it at the end.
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
        e.call(
            0x00b2_44a0,
            &args![last, 1u32, value, vector.wrapping_add(8), 0u32, 0u32],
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
/// Destroys the 24-byte element vector and frees its iterator proxy.
pub fn destroy_records(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00b1_fe80, tidy_records(e, this));
    e.call(OPERATOR_DELETE, &args![e.mem.u32(this.addr())]);
}

// Typed from 00b1eb00
/// Sets up storage for the vector of 56-byte elements.
pub fn buy_nested_records(e: &mut Engine, this: Ptr, count: u32) -> bool {
    buy_storage(e, this, count, 56, 0x00b2_3980)
}

// Typed from 00b1ebc0
/// Destroys the 56-byte elements in a range and frees the proxy of each nested vector.
pub fn destroy_nested_range(e: &mut Engine, _this: Ptr, mut first: u32, last: u32) {
    while first != last {
        e.call(0x00b1_e970, &args![first]);
        e.call(OPERATOR_DELETE, &args![e.mem.u32(first)]);
        first = first.wrapping_add(56);
    }
}

// Typed from 00b1ec70
/// Destroys the 56-byte element vector's elements and releases its storage.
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
/// Clears the vector of 84-byte elements by erasing its checked range.
pub fn clear_string_records(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    let last = e.mem.u32(vector.wrapping_add(LAST));
    let last_proxy = checked_iterator(e, vector, last);
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    let first_proxy = checked_iterator(e, vector, first);
    e.with_stack(8, |e, out| {
        e.call(
            0x00b2_e250,
            &args![this, out, first_proxy, first, last_proxy, last],
        );
    });
}

// Typed from 00b2e080
/// Sets up storage for the vector of 84-byte elements.
pub fn buy_string_records(e: &mut Engine, this: Ptr, count: u32) -> bool {
    buy_storage(e, this, count, 84, 0x00b2_e4a0)
}

// Typed from 00b2e140
/// Destroys the string in each 84-byte element in the range.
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
/// Destroys the string at +0x14 of a single 84-byte element. The uniform ABI records zero in EAX.
pub fn destroy_string_record(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        debug_string::tidy(e, this.addr().wrapping_add(0x14), true, 0)
    );
    0
}

// Typed from 00b3d830
/// Constructs the checked vector of 84-byte elements with empty storage.
pub fn construct_string_records(e: &mut Engine, this: Ptr) -> Ptr {
    construct_proxy(e, this.addr());
    typed_call!(FAMILY, 0x00b2_e080, buy_string_records(e, this, 0));
    this
}

// Typed from 00b0dce0
/// Constructs the checked vector of 4-byte elements with empty storage.
pub fn construct_words(e: &mut Engine, this: Ptr) -> Ptr {
    construct_proxy(e, this.addr());
    e.call(0x00b0_e730, &args![this, 0u32]);
    this
}

// Typed from 00b0ddc0
/// Appends a word in spare storage or inserts it at the end.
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
        e.call(0x00b3_6b10, &args![last, 1u32, value]);
        e.mem
            .set_u32(vector.wrapping_add(LAST), last.wrapping_add(4));
    } else {
        let proxy = checked_iterator(e, vector, last);
        e.with_stack(8, |e, out| {
            e.call(0x00b0_e600, &args![this, out, proxy, last, value]);
        });
    }
}

// Typed from 00b0df00
/// Erases a word, moves the tail down, and returns a checked iterator at the erased position.
pub fn erase_word(e: &mut Engine, this: Ptr, out: Ptr, _proxy: u32, at: u32) -> Ptr {
    let vector = this.addr();
    let last = e.mem.u32(vector.wrapping_add(LAST));
    e.call(0x00b4_2e50, &args![at.wrapping_add(4), last, at]);
    let last = e.mem.u32(vector.wrapping_add(LAST)).wrapping_sub(4);
    e.mem.set_u32(vector.wrapping_add(LAST), last);
    e.mem.set_u32(out.addr(), 0);
    let proxy = checked_iterator(e, vector, at);
    e.mem.set_u32(out.addr(), proxy);
    e.mem.set_u32(out.addr().wrapping_add(4), at);
    out
}
