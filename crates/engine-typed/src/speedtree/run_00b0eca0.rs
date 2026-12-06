//! Native SpeedTree checked-iterator and `std::vector` helpers for byte, 32-bit integer and
//! 0x1C-byte struct elements (`00b0eca0`–`00b10d60`).
//!
//! Covers checked iterator construction, comparison and stepping; `_Insert_n` for byte, integer
//! and 0x1C-byte element vectors; element allocators; forward/backward range copies and fills;
//! and the `vector<T> too long` throw path. No floating-point maths lives here.
//! ADR-0013 leaves the vector helpers' destructor-only unwind frames out.

use super::run_00b32410::word_fill_n;
use super::FAMILY;
use crate::{forms, image};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `MemoryManager::Allocate` (`00aa3e40`, overridable) and `Deallocate` (`00aa4060`, overridable),
/// with the manager singleton at `011f6238`.
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `memmove_s` (`00ec7ce3`) and the checked-iterator invalid-parameter handler (`00ec7c56`).
const MEMMOVE_S: u32 = 0x00ec_7ce3;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// `_CxxThrowException` (`00ec7894`).
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
/// `std::exception` constructor from message pointer (`00ec78f1`), `std::bad_alloc` vtable and
/// throw info.
const EXCEPTION_FROM_MESSAGE: u32 = 0x00ec_78f1;
const BAD_ALLOC_VTABLE: u32 = 0x0101_76f8;
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;
/// `length_error` message and throw constants (`0044a4c0` and `0044a310` are called via Forms'
/// `typed_call!`).
const VECTOR_TOO_LONG_TEXT: u32 = 0x0101_73c4;
const LENGTH_ERROR_VTABLE: u32 = 0x0101_73dc;
const VECTOR_TOO_LONG_THROW_INFO: u32 = 0x0114_0cb0;
/// Byte-vector length error (`0065f640`) and byte allocator (`0065fa30`), outside this batch.
const CHAR_VECTOR_TOO_LONG: u32 = 0x0065_f640;
const CHAR_ALLOCATE: u32 = 0x0065_fa30;
/// Int-vector copy and fill helpers outside this batch.
/// Maximum element counts (`max_size`) for byte, 4-byte integer and 0x1C-byte struct vectors.
const BYTE_MAX_COUNT: u32 = 0xffff_ffff;
const INT_MAX_COUNT: u32 = 0x3fff_ffff;
const STRUCT_MAX_COUNT: u32 = 0x0924_9249;
const STRUCT_SIZE: u32 = 0x1c;

image! {
    /// Checked MSVC `std::vector` layout (0x18 bytes): container proxy at +0, empty allocator
    /// address at +8, and the `[first, last, end)` storage pointers at +0x0C..+0x14.
    pub struct StlVector / StlVectorImage: 0x18 {
        0x00 proxy: u32,
        0x04 padding_04: [u32; 2],
        0x0c first: u32,
        0x10 last: u32,
        0x14 end: u32,
    }

    /// Checked `std::vector` iterator (8 bytes): container proxy pointer and element pointer.
    pub struct CheckedIterator / CheckedIteratorImage: 0x08 {
        0x00 proxy: u32,
        0x04 position: u32,
    }
}

/// The container behind a checked iterator's proxy (`*proxy`), or 0 when the iterator has no proxy.
fn iterator_owner(e: &Engine, iterator: Ptr<CheckedIterator>) -> u32 {
    let proxy = e.get(iterator, CheckedIterator::proxy);
    if proxy == 0 {
        0
    } else {
        e.mem.u32(proxy)
    }
}

/// Validates that two checked iterators share a nonzero proxy.
fn check_same_container(
    e: &mut Engine,
    iterator: Ptr<CheckedIterator>,
    other: Ptr<CheckedIterator>,
) {
    let proxy = e.get(iterator, CheckedIterator::proxy);
    if proxy == 0 || proxy != e.get(other, CheckedIterator::proxy) {
        e.call(INVALID_PARAMETER, &args![]);
    }
}

/// Validates and advances a checked iterator's element pointer by `bytes`.
pub(super) fn advance_checked_iterator(e: &mut Engine, iterator: Ptr<CheckedIterator>, bytes: u32) {
    if e.get(iterator, CheckedIterator::proxy) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let target = e
        .get(iterator, CheckedIterator::position)
        .wrapping_add(bytes);
    let mut inside = false;
    let owner = iterator_owner(e, iterator);
    if target <= e.mem.u32(owner.wrapping_add(0x10)) {
        let owner = iterator_owner(e, iterator);
        inside = e.mem.u32(owner.wrapping_add(0x0c)) <= target;
    }
    if !inside {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let updated = e
        .get(iterator, CheckedIterator::position)
        .wrapping_add(bytes);
    e.set(iterator, CheckedIterator::position, updated);
}

/// Throws `std::bad_alloc` built from a null message pointer.
fn throw_bad_alloc(e: &mut Engine) -> ! {
    e.with_stack(4, |e, message| {
        e.mem.set_u32(message.addr(), 0);
        e.with_stack(0x0c, |e, exception| {
            e.call(EXCEPTION_FROM_MESSAGE, &args![exception, message]);
            e.mem.set_u32(exception.addr(), BAD_ALLOC_VTABLE);
            e.call(CXX_THROW_EXCEPTION, &args![exception, BAD_ALLOC_THROW_INFO]);
        });
    });
    unreachable!("_CxxThrowException does not return")
}

/// Allocates `count` elements of `size` bytes via `MemoryManager::Allocate`, throwing
/// `std::bad_alloc` when `count * size` would overflow 32 bits.
fn allocate_elements(e: &mut Engine, count: u32, size: u32) -> u32 {
    if count != 0 && 0xffff_ffffu32 / count < size {
        throw_bad_alloc(e);
    }
    e.call(ALLOCATE, &args![MEMORY_MANAGER, count.wrapping_mul(size)])
        .u32()
}

/// Frees a vector's storage block through `MemoryManager::Deallocate`.
fn deallocate(e: &mut Engine, block: u32) {
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

/// Calls `memmove_s(dest, count, source, count)`.
fn memmove(e: &mut Engine, dest: u32, source: u32, count: u32) {
    e.call(MEMMOVE_S, &args![dest, count, source, count]);
}

/// Copies one 0x1C-byte element (seven 32-bit words).
fn copy_struct(e: &mut Engine, dest: u32, source: u32) {
    for word in 0..7u32 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(dest.wrapping_add(4 * word), value);
    }
}

// Typed from 00b0eca0
/// Checks that two SpeedTree vector iterators share a container, then compares their positions.
pub fn checked_iterator_eq(
    e: &mut Engine,
    this: Ptr<CheckedIterator>,
    other: Ptr<CheckedIterator>,
) -> bool {
    check_same_container(e, this, other);
    e.get(this, CheckedIterator::position) == e.get(other, CheckedIterator::position)
}

// Typed from 00b0ecf0
/// Inserts copies of a byte into a SpeedTree vector, growing storage or shifting the tail in place.
pub fn byte_vector_insert_n(
    e: &mut Engine,
    this: Ptr<StlVector>,
    _proxy: u32,
    position: u32,
    count: u32,
    value: Ptr,
) {
    let allocator = this.addr().wrapping_add(8);
    let first = e.get(this, StlVector::first);
    let mut capacity = if first == 0 {
        0
    } else {
        e.get(this, StlVector::end).wrapping_sub(first)
    };
    if count == 0 {
        return;
    }
    let size = e
        .get(this, StlVector::last)
        .wrapping_sub(e.get(this, StlVector::first));
    if BYTE_MAX_COUNT.wrapping_sub(size) < count {
        e.call(CHAR_VECTOR_TOO_LONG, &args![]);
        return;
    }
    let size = e
        .get(this, StlVector::last)
        .wrapping_sub(e.get(this, StlVector::first));
    if capacity < size.wrapping_add(count) {
        capacity = if BYTE_MAX_COUNT.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        let needed = e
            .get(this, StlVector::last)
            .wrapping_sub(e.get(this, StlVector::first))
            .wrapping_add(count);
        if capacity < needed {
            capacity = needed;
        }
        let buffer = e.call(CHAR_ALLOCATE, &args![capacity, 0u32]).u32();
        let first = e.get(this, StlVector::first);
        let mut end = typed_call!(
            FAMILY,
            0x00b1_0d60,
            byte_uninit_copy(e, first, position, buffer, allocator)
        );
        typed_call!(FAMILY, 0x00b1_0cf0, byte_fill_n(e, end, count, value));
        end = end.wrapping_add(count);
        let last = e.get(this, StlVector::last);
        typed_call!(
            FAMILY,
            0x00b1_0d60,
            byte_uninit_copy(e, position, last, end, allocator)
        );
        let new_size = e
            .get(this, StlVector::last)
            .wrapping_sub(e.get(this, StlVector::first))
            .wrapping_add(count);
        let old_first = e.get(this, StlVector::first);
        if old_first != 0 {
            deallocate(e, old_first);
        }
        e.set(this, StlVector::end, buffer.wrapping_add(capacity));
        e.set(this, StlVector::last, buffer.wrapping_add(new_size));
        e.set(this, StlVector::first, buffer);
        return;
    }
    let last = e.get(this, StlVector::last);
    if last.wrapping_sub(position) < count {
        let fill = e.mem.u8(value.addr());
        typed_call!(
            FAMILY,
            0x00b1_0d60,
            byte_uninit_copy(e, position, last, position.wrapping_add(count), allocator)
        );
        e.with_stack(4, |e, local| {
            e.mem.set_u8(local.addr(), fill);
            let last = e.get(this, StlVector::last);
            let tail = last.wrapping_sub(position);
            typed_call!(
                FAMILY,
                0x00b0_f3c0,
                byte_uninit_fill_n(e, this.cast(), last, count.wrapping_sub(tail), local)
            );
        });
        let grown = e.get(this, StlVector::last).wrapping_add(count);
        e.set(this, StlVector::last, grown);
        let end = e.get(this, StlVector::last).wrapping_sub(count);
        let mut at = position;
        while at != end {
            e.mem.set_u8(at, fill);
            at = at.wrapping_add(1);
        }
    } else {
        let fill = e.mem.u8(value.addr());
        let moved = typed_call!(
            FAMILY,
            0x00b1_0a60,
            byte_uninit_copy_alt(
                e,
                last.wrapping_sub(count),
                last,
                e.get(this, StlVector::last),
                allocator
            )
        );
        e.set(this, StlVector::last, moved);
        typed_call!(
            FAMILY,
            0x00b1_07a0,
            byte_copy_backward(e, position, last.wrapping_sub(count), last)
        );
        let end = position.wrapping_add(count);
        let mut at = position;
        while at != end {
            e.mem.set_u8(at, fill);
            at = at.wrapping_add(1);
        }
    }
}

// Typed from 00b0f3c0
/// Fills new byte-vector storage with copies of a byte and returns the end of the fill.
pub fn byte_uninit_fill_n(e: &mut Engine, _this: Ptr, dest: u32, count: u32, value: Ptr) -> u32 {
    typed_call!(FAMILY, 0x00b1_0cf0, byte_fill_n(e, dest, count, value));
    dest.wrapping_add(count)
}

// Typed from 00b0f410
/// Inserts copies of an integer into a SpeedTree vector, growing storage or shifting the tail in
/// place.
pub fn int_vector_insert_n(
    e: &mut Engine,
    this: Ptr<StlVector>,
    _proxy: u32,
    position: u32,
    count: u32,
    value: Ptr,
) {
    let allocator = this.addr().wrapping_add(8);
    let first = e.get(this, StlVector::first);
    let mut capacity = if first == 0 {
        0
    } else {
        (e.get(this, StlVector::end).wrapping_sub(first) as i32 >> 2) as u32
    };
    if count == 0 {
        return;
    }
    let size = (e
        .get(this, StlVector::last)
        .wrapping_sub(e.get(this, StlVector::first)) as i32
        >> 2) as u32;
    if INT_MAX_COUNT.wrapping_sub(size) < count {
        typed_call!(FAMILY, 0x00b0_fb80, throw_vector_too_long(e));
        return;
    }
    if capacity < size.wrapping_add(count) {
        capacity = if INT_MAX_COUNT.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        let needed = ((e
            .get(this, StlVector::last)
            .wrapping_sub(e.get(this, StlVector::first)) as i32
            >> 2) as u32)
            .wrapping_add(count);
        if capacity < needed {
            capacity = needed;
        }
        let buffer = typed_call!(FAMILY, 0x00b1_0830, int_allocate(e, capacity, 0));
        let first = e.get(this, StlVector::first);
        let mut end = typed_call!(
            FAMILY,
            0x00b1_77e0,
            super::branch_sort::uninit_words(e, first, position, buffer, allocator)
        );
        typed_call!(
            FAMILY,
            0x00b3_6b10,
            word_fill_n(e, end, count, value.addr())
        );
        end = end.wrapping_add(count.wrapping_mul(4));
        let last = e.get(this, StlVector::last);
        typed_call!(
            FAMILY,
            0x00b1_77e0,
            super::branch_sort::uninit_words(e, position, last, end, allocator)
        );
        let new_size = ((e
            .get(this, StlVector::last)
            .wrapping_sub(e.get(this, StlVector::first)) as i32
            >> 2) as u32)
            .wrapping_add(count);
        let old_first = e.get(this, StlVector::first);
        if old_first != 0 {
            deallocate(e, old_first);
        }
        e.set(
            this,
            StlVector::end,
            buffer.wrapping_add(capacity.wrapping_mul(4)),
        );
        e.set(
            this,
            StlVector::last,
            buffer.wrapping_add(new_size.wrapping_mul(4)),
        );
        e.set(this, StlVector::first, buffer);
        return;
    }
    let last = e.get(this, StlVector::last);
    let tail = (last.wrapping_sub(position) as i32 >> 2) as u32;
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
                allocator
            )
        );
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), fill);
            let last = e.get(this, StlVector::last);
            let tail = (last.wrapping_sub(position) as i32 >> 2) as u32;
            typed_call!(
                FAMILY,
                0x00b1_67e0,
                super::flare_vectors::fill_words(
                    e,
                    this.cast(),
                    last,
                    count.wrapping_sub(tail),
                    local
                )
            );
        });
        let grown = e.get(this, StlVector::last).wrapping_add(span);
        e.set(this, StlVector::last, grown);
        let end = e.get(this, StlVector::last).wrapping_sub(span);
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
                e.get(this, StlVector::last),
                allocator
            )
        );
        e.set(this, StlVector::last, moved);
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

// Typed from 00b0fb80
/// Throws the SpeedTree vector length error with a copy of the diagnostic string.
///
/// The executable uses `00f200d0` to destroy its temporary std::string while unwinding. ADR-0013
/// omits destructor-only unwind frames, so the temporary string leaks on the throw.
pub fn throw_vector_too_long(e: &mut Engine) {
    throw_speedtree_length_error(e, VECTOR_TOO_LONG_TEXT);
}

pub(super) fn throw_speedtree_length_error(e: &mut Engine, message: u32) {
    e.with_stack(0x1c, |e, text| {
        typed_call!(
            forms::FAMILY,
            0x0044_a4c0,
            forms::debug_string::construct_from_text(e, text.addr(), message)
        );
        e.with_stack(0x28, |e, error| {
            typed_call!(
                forms::FAMILY,
                0x0044_a310,
                forms::std_exceptions::logic_error_construct(e, error.addr(), text.addr())
            );
            e.mem.set_u32(error.addr(), LENGTH_ERROR_VTABLE);
            e.call(
                CXX_THROW_EXCEPTION,
                &args![error, VECTOR_TOO_LONG_THROW_INFO],
            );
        });
    });
    unreachable!("_CxxThrowException does not return")
}

// Typed from 00b0fc00
/// Inserts copies of a 28-byte record into a SpeedTree vector, growing storage or shifting the tail
/// in place.
pub fn struct_vector_insert_n(
    e: &mut Engine,
    this: Ptr<StlVector>,
    _proxy: u32,
    position: u32,
    count: u32,
    value: Ptr,
) {
    let allocator = this.addr().wrapping_add(8);
    let first = e.get(this, StlVector::first);
    let mut capacity = if first == 0 {
        0
    } else {
        (e.get(this, StlVector::end).wrapping_sub(first) as i32 / STRUCT_SIZE as i32) as u32
    };
    if count == 0 {
        return;
    }
    let size = (e
        .get(this, StlVector::last)
        .wrapping_sub(e.get(this, StlVector::first)) as i32
        / STRUCT_SIZE as i32) as u32;
    if STRUCT_MAX_COUNT.wrapping_sub(size) < count {
        typed_call!(FAMILY, 0x00b0_fb80, throw_vector_too_long(e));
        return;
    }
    if capacity < size.wrapping_add(count) {
        capacity = if STRUCT_MAX_COUNT.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        let needed = ((e
            .get(this, StlVector::last)
            .wrapping_sub(e.get(this, StlVector::first)) as i32
            / STRUCT_SIZE as i32) as u32)
            .wrapping_add(count);
        if capacity < needed {
            capacity = needed;
        }
        let buffer = typed_call!(FAMILY, 0x00b1_08e0, struct_allocate(e, capacity, 0));
        let first = e.get(this, StlVector::first);
        let mut end = typed_call!(
            FAMILY,
            0x00b1_0940,
            struct_uninit_copy_forwarder(e, first, position, buffer, allocator)
        );
        typed_call!(
            FAMILY,
            0x00b1_0990,
            struct_uninit_fill_n(e, end, count, value, allocator, 0, 0)
        );
        end = count.wrapping_mul(STRUCT_SIZE).wrapping_add(end);
        let last = e.get(this, StlVector::last);
        typed_call!(
            FAMILY,
            0x00b1_0940,
            struct_uninit_copy_forwarder(e, position, last, end, allocator)
        );
        let new_size = ((e
            .get(this, StlVector::last)
            .wrapping_sub(e.get(this, StlVector::first)) as i32
            / STRUCT_SIZE as i32) as u32)
            .wrapping_add(count);
        let old_first = e.get(this, StlVector::first);
        if old_first != 0 {
            deallocate(e, old_first);
        }
        e.set(
            this,
            StlVector::end,
            capacity.wrapping_mul(STRUCT_SIZE).wrapping_add(buffer),
        );
        e.set(
            this,
            StlVector::last,
            new_size.wrapping_mul(STRUCT_SIZE).wrapping_add(buffer),
        );
        e.set(this, StlVector::first, buffer);
        return;
    }
    let last = e.get(this, StlVector::last);
    let tail = (last.wrapping_sub(position) as i32 / STRUCT_SIZE as i32) as u32;
    let span = count.wrapping_mul(STRUCT_SIZE);
    e.with_stack(STRUCT_SIZE, |e, local| {
        copy_struct(e, local.addr(), value.addr());
        if tail < count {
            typed_call!(
                FAMILY,
                0x00b1_0940,
                struct_uninit_copy_forwarder(
                    e,
                    position,
                    last,
                    position.wrapping_add(span),
                    allocator
                )
            );
            let last = e.get(this, StlVector::last);
            let tail = (last.wrapping_sub(position) as i32 / STRUCT_SIZE as i32) as u32;
            typed_call!(
                FAMILY,
                0x00b1_0990,
                struct_uninit_fill_n(e, last, count.wrapping_sub(tail), local, allocator, 0, 0)
            );
            let grown = e.get(this, StlVector::last).wrapping_add(span);
            e.set(this, StlVector::last, grown);
            let end = e.get(this, StlVector::last).wrapping_sub(span);
            let mut at = position;
            while at != end {
                copy_struct(e, at, local.addr());
                at = at.wrapping_add(STRUCT_SIZE);
            }
        } else {
            let moved_from = last.wrapping_sub(span);
            let moved = typed_call!(
                FAMILY,
                0x00b1_0b00,
                struct_uninit_copy_tail_forwarder(
                    e,
                    moved_from,
                    last,
                    e.get(this, StlVector::last),
                    allocator
                )
            );
            e.set(this, StlVector::last, moved);
            typed_call!(
                FAMILY,
                0x00b1_0890,
                struct_copy_backward_forwarder(e, position, moved_from, last)
            );
            let end = position.wrapping_add(span);
            let mut at = position;
            while at != end {
                copy_struct(e, at, local.addr());
                at = at.wrapping_add(STRUCT_SIZE);
            }
        }
    });
}

// Typed from 00b10430
/// Binds a checked iterator to a position in a SpeedTree vector, including its end.
pub fn checked_iterator_construct(
    e: &mut Engine,
    this: Ptr<CheckedIterator>,
    position: u32,
    vector: Ptr<StlVector>,
) -> Ptr<CheckedIterator> {
    e.set(this, CheckedIterator::proxy, 0);
    if vector.is_null()
        || e.get(vector, StlVector::first) > position
        || position > e.get(vector, StlVector::last)
    {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.get(vector, StlVector::proxy);
    e.set(this, CheckedIterator::proxy, proxy);
    e.set(this, CheckedIterator::position, position);
    this
}

// Typed from 00b10490
/// Checks that two SpeedTree vector iterators share a container, then tests if their positions
/// differ.
pub fn checked_iterator_ne(
    e: &mut Engine,
    this: Ptr<CheckedIterator>,
    other: Ptr<CheckedIterator>,
) -> bool {
    check_same_container(e, this, other);
    e.get(this, CheckedIterator::position) != e.get(other, CheckedIterator::position)
}

// Typed from 00b104f0
/// Steps a checked iterator over 28-byte records and validates the resulting position.
pub fn checked_iterator_advance_struct(
    e: &mut Engine,
    this: Ptr<CheckedIterator>,
    count: u32,
) -> Ptr<CheckedIterator> {
    advance_checked_iterator(e, this, count.wrapping_mul(STRUCT_SIZE));
    this
}

// Typed from 00b105b0
/// Steps a checked iterator over 32-bit integers and validates the resulting position.
pub fn checked_iterator_advance_int(
    e: &mut Engine,
    this: Ptr<CheckedIterator>,
    count: u32,
) -> Ptr<CheckedIterator> {
    advance_checked_iterator(e, this, count.wrapping_mul(4));
    this
}

// Typed from 00b10670
/// Steps a checked byte iterator and validates the resulting position.
pub fn checked_iterator_advance_byte(
    e: &mut Engine,
    this: Ptr<CheckedIterator>,
    count: u32,
) -> Ptr<CheckedIterator> {
    advance_checked_iterator(e, this, count);
    this
}

// Typed from 00b10730
/// Copies a byte range to the given destination and returns the new end.
pub fn byte_copy(e: &mut Engine, first: u32, last: u32, dest: u32) -> u32 {
    let length = last.wrapping_sub(first);
    if (length as i32) > 0 {
        memmove(e, dest, first, length);
    }
    dest.wrapping_add(length)
}

// Typed from 00b107a0
/// Copies a byte range to a destination specified by its end and returns the new start.
pub fn byte_copy_backward(e: &mut Engine, first: u32, last: u32, dest_end: u32) -> u32 {
    let length = last.wrapping_sub(first);
    let dest = dest_end.wrapping_sub(length);
    if (length as i32) > 0 {
        memmove(e, dest, first, length);
    }
    dest
}

// Typed from 00b10830
/// Allocates SpeedTree integer-vector storage from the game heap, throwing if the byte size overflows.
pub fn int_allocate(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    allocate_elements(e, count, 4)
}

// Typed from 00b10890
/// Dispatches the backward copy of a 28-byte record range with zeroes for the unused tags.
pub fn struct_copy_backward_forwarder(e: &mut Engine, first: u32, last: u32, dest_end: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b1_0b80,
        struct_copy_backward(e, first, last, dest_end, 0, 0, 0)
    )
}

// Typed from 00b108e0
/// Allocates storage for 28-byte records from the game heap, throwing if the byte size overflows.
pub fn struct_allocate(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    allocate_elements(e, count, STRUCT_SIZE)
}

// Typed from 00b10940
/// Dispatches the record prefix copy into new vector storage with zeroes for the unused tags.
pub fn struct_uninit_copy_forwarder(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00b1_0c20,
        struct_uninit_copy(e, first, last, dest, allocator, 0, 0)
    )
}

// Typed from 00b10990
/// Copy-constructs repeated 28-byte records into new vector storage, skipping a null destination
/// slot.
pub fn struct_uninit_fill_n(
    e: &mut Engine,
    mut dest: u32,
    mut count: u32,
    value: Ptr,
    _allocator: u32,
    _tag0: u32,
    _tag1: u32,
) {
    while count != 0 {
        if dest != 0 {
            copy_struct(e, dest, value.addr());
        }
        count = count.wrapping_sub(1);
        dest = dest.wrapping_add(STRUCT_SIZE);
    }
}

// Typed from 00b10a60
/// Copies a byte range into new storage and returns the end of the copied range.
pub fn byte_uninit_copy_alt(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _allocator: u32,
) -> u32 {
    let length = last.wrapping_sub(first);
    if length != 0 {
        memmove(e, dest, first, length);
    }
    dest.wrapping_add(length)
}

// Typed from 00b10b00
/// Dispatches the record tail copy into new vector storage with zeroes for the unused tags.
pub fn struct_uninit_copy_tail_forwarder(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00b1_0c20,
        struct_uninit_copy(e, first, last, dest, allocator, 0, 0)
    )
}

// Typed from 00b10b80
/// Copies 28-byte records from back to front and returns the start of the copied range.
pub fn struct_copy_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest_end: u32,
    _tag0: u32,
    _tag1: u32,
    _tag2: u32,
) -> u32 {
    let start = dest_end.wrapping_sub(
        ((last.wrapping_sub(first) as i32 / STRUCT_SIZE as i32) as u32).wrapping_mul(STRUCT_SIZE),
    );
    let mut source = last;
    let mut dest = dest_end;
    while first != source {
        source = source.wrapping_sub(STRUCT_SIZE);
        dest = dest.wrapping_sub(STRUCT_SIZE);
        copy_struct(e, dest, source);
    }
    start
}

// Typed from 00b10c20
/// Copies 28-byte records into new vector storage, skipping a null destination slot, and returns
/// the new end.
pub fn struct_uninit_copy(
    e: &mut Engine,
    first: u32,
    last: u32,
    mut dest: u32,
    _allocator: u32,
    _tag0: u32,
    _tag1: u32,
) -> u32 {
    let mut source = first;
    while source != last {
        if dest != 0 {
            copy_struct(e, dest, source);
        }
        dest = dest.wrapping_add(STRUCT_SIZE);
        source = source.wrapping_add(STRUCT_SIZE);
    }
    dest
}

// Typed from 00b10cf0
/// Writes repeated copies of a byte into a SpeedTree vector's storage.
pub fn byte_fill_n(e: &mut Engine, mut dest: u32, mut count: u32, value: Ptr) {
    while count != 0 {
        let byte = e.mem.u8(value.addr());
        e.mem.set_u8(dest, byte);
        count = count.wrapping_sub(1);
        dest = dest.wrapping_add(1);
    }
}

// Typed from 00b10d60
/// Copies a byte range into new vector storage, returning the destination end for the next copy.
pub fn byte_uninit_copy(e: &mut Engine, first: u32, last: u32, dest: u32, _allocator: u32) -> u32 {
    let length = last.wrapping_sub(first);
    if length != 0 {
        memmove(e, dest, first, length);
    }
    dest.wrapping_add(length)
}
