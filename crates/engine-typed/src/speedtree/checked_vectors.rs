//! MSVC bit-vector iterators and the contiguous word and pair operations that back the leaf
//! LOD calculation. Bit iterators have a proxy, a word pointer and an offset within the word.

use super::branch::INVALID_PARAMETER;
use super::{leaf_reduction, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `memmove_s(dest, dest_size, source, count)` (`00ec7ce3`, `cdecl`).
const MEMMOVE_S: u32 = 0x00ec_7ce3;
/// `_CxxThrowException(object, throw_info)` (`00ec7894`).
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
/// `std::exception::exception(const char *const &)` (`00ec78f1`, `thiscall`), the base of
/// `std::bad_alloc`, its vtable (`010176f8`) and its throw info (`01140ef8`).
const EXCEPTION_FROM_MESSAGE: u32 = 0x00ec_78f1;
const BAD_ALLOC_VTABLE: u32 = 0x0101_76f8;
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;

/// An iterator's fields: the proxy, the pointer to the 32-bit word and the bit in it.
const ITERATOR_POINTER: u32 = 4;
const ITERATOR_BIT: u32 = 8;

/// The container an iterator belongs to: the first word of its proxy, or 0 without a proxy.
pub(super) fn iterator_owner(e: &Engine, iterator: u32) -> u32 {
    let proxy = e.mem.u32(iterator);
    if proxy == 0 {
        0
    } else {
        e.mem.u32(proxy)
    }
}

/// The index of the iterator's bit from the start of the words:
/// `(((pointer - first word) >> 2) << 5) + bit`, `bit` read before the first word is looked up
/// (`00b42c60`).
fn bit_position(e: &mut Engine, iterator: u32) -> u32 {
    let bit = e.mem.u32(iterator + ITERATOR_BIT);
    let first = typed_call!(FAMILY, 0x00b4_2c60, first_bit_word(e, Ptr::new(iterator)));
    let pointer = e.mem.u32(iterator + ITERATOR_POINTER);
    (((pointer.wrapping_sub(first)) as i32 >> 2) as u32)
        .wrapping_shl(5)
        .wrapping_add(bit)
}

/// Copies one 8-byte element.
fn copy_pair(e: &mut Engine, dest: u32, source: u32) {
    let low = e.mem.u32(source);
    let high = e.mem.u32(source.wrapping_add(4));
    e.mem.set_u32(dest, low);
    e.mem.set_u32(dest.wrapping_add(4), high);
}

// Typed from 00b42a60
/// The checked bit iterator's `operator+=(n)` (identified from the code): nothing for 0;
/// otherwise the iterator needs a proxy and a word pointer, and the target bit index must be
/// inside `0..=bit count` (a backward move before the start is an invalid parameter, as is a
/// forward move past the end); then the bit number and the word pointer move so that the bit
/// number stays below 32. Returns `this`.
pub fn advance_bit_iterator(e: &mut Engine, this: Ptr, count: i32) -> Ptr {
    let iterator = this.addr();
    if count == 0 {
        return this;
    }
    if e.mem.u32(iterator) == 0 || e.mem.u32(iterator + ITERATOR_POINTER) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let step = count as u32;
    if count < 0 {
        let position = bit_position(e, iterator);
        if position < step.wrapping_neg() {
            e.call(INVALID_PARAMETER, &args![]);
        }
    } else {
        let position = bit_position(e, iterator);
        let owner = iterator_owner(e, iterator);
        if position.wrapping_add(step) > e.mem.u32(owner.wrapping_add(8)) {
            e.call(INVALID_PARAMETER, &args![]);
        }
    }
    if count < 0 && e.mem.u32(iterator + ITERATOR_BIT) < step.wrapping_neg() {
        let bit = e.mem.u32(iterator + ITERATOR_BIT).wrapping_add(step);
        e.mem.set_u32(iterator + ITERATOR_BIT, bit);
        let back = ((0xFFFF_FFFFu32.wrapping_sub(bit)) >> 5)
            .wrapping_mul(4)
            .wrapping_add(4);
        let pointer = e.mem.u32(iterator + ITERATOR_POINTER).wrapping_sub(back);
        e.mem.set_u32(iterator + ITERATOR_POINTER, pointer);
        let bit = e.mem.u32(iterator + ITERATOR_BIT) % 0x20;
        e.mem.set_u32(iterator + ITERATOR_BIT, bit);
    } else {
        let bit = e.mem.u32(iterator + ITERATOR_BIT).wrapping_add(step);
        e.mem.set_u32(iterator + ITERATOR_BIT, bit);
        let pointer = e
            .mem
            .u32(iterator + ITERATOR_POINTER)
            .wrapping_add((e.mem.u32(iterator + ITERATOR_BIT) >> 5).wrapping_mul(4));
        e.mem.set_u32(iterator + ITERATOR_POINTER, pointer);
        let bit = e.mem.u32(iterator + ITERATOR_BIT) % 0x20;
        e.mem.set_u32(iterator + ITERATOR_BIT, bit);
    }
    this
}

// Typed from 00b42be0
/// Builds the bit iterator `this` from the one at `other` (identified from the code): the word
/// pointer and bit number are copied and the proxy is taken from the first word of the
/// container of `other` (`*(*other.proxy)`); an iterator without a proxy is an invalid
/// parameter. Returns `this`.
pub fn copy_bit_iterator(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let owner = iterator_owner(e, other.addr());
    let bit = e.mem.u32(other.addr() + ITERATOR_BIT);
    let pointer = e.mem.u32(other.addr() + ITERATOR_POINTER);
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + ITERATOR_POINTER, pointer);
    e.mem.set_u32(this.addr() + ITERATOR_BIT, bit);
    if owner == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.mem.u32(owner);
    e.mem.set_u32(this.addr(), proxy);
    this
}

// Typed from 00b42c60
/// The first word of the bit vector's storage as seen from an iterator (identified from the
/// code; `fastcall`, `this` = the iterator): the first pointer of the `std::vector<unsigned
/// int>` inside the container (`+0x18`), after the checks that the vector exists and that its
/// first pointer is not past its last. Returns that pointer.
pub fn first_bit_word(e: &mut Engine, this: Ptr) -> u32 {
    let owner = iterator_owner(e, this.addr());
    let words = owner.wrapping_add(0x0C);
    let first = e.mem.u32(words.wrapping_add(0x0C));
    // The compiler tests the sum `owner + 0x0C` for zero (the flags of the `ADD`).
    // The second load of the first word sees the same value as the first load.
    if words == 0
        || e.mem.u32(words.wrapping_add(0x0C)) > first
        || first > e.mem.u32(words.wrapping_add(0x10))
    {
        e.call(INVALID_PARAMETER, &args![]);
    }
    first
}

// Typed from 00b42ce0
/// The checked iterator's `operator+=(n)` for 8-byte elements (identified from the code; see
/// `00b104f0`): moves the element pointer by `n * 8` bytes; an iterator without a proxy, or a
/// target outside the container's `[first, last]`, takes the invalid-parameter path. Returns
/// `this`.
pub fn advance_pair_iterator(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    let iterator = this.addr();
    if e.mem.u32(iterator) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let bytes = count.wrapping_mul(8);
    let target = e.mem.u32(iterator + 4).wrapping_add(bytes);
    let owner = iterator_owner(e, iterator);
    if target > e.mem.u32(owner.wrapping_add(0x10))
        || target < e.mem.u32(iterator_owner(e, iterator).wrapping_add(0x0c))
    {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let target = e.mem.u32(iterator + 4).wrapping_add(bytes);
    e.mem.set_u32(iterator + 4, target);
    this
}

// Typed from 00b42da0
/// Forwards the backward copy of 8-byte elements to `00b43090` (identified from the code;
/// `cdecl`) with three tag bytes, uninitialised stack bytes in the exe and zero here. Returns
/// what it returns.
pub fn move_pairs_backward(e: &mut Engine, first: u32, last: u32, dest_end: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b4_3090,
        copy_pairs_backward(e, first, last, dest_end, 0, 0, 0)
    )
}

// Typed from 00b42df0
/// The allocation of the 8-byte element vector (identified from the code; `std::_Allocate(count,
/// hint)`, the hint unused): `operator new(count * 8)`. A count of 0 allocates 0 bytes; a count
/// too large for the multiplication throws `std::bad_alloc`.
pub fn allocate_pairs(e: &mut Engine, count: u32, _unused_1: u32) -> u32 {
    // A count of 0 skips the overflow test and allocates 0 bytes.
    if count != 0 && 0xFFFF_FFFFu32 / count < 8 {
        e.with_stack(4, |e, message| {
            e.mem.set_u32(message.addr(), 0);
            e.with_stack(0xC, |e, exception| {
                e.call(EXCEPTION_FROM_MESSAGE, &args![exception, message]);
                e.mem.set_u32(exception.addr(), BAD_ALLOC_VTABLE);
                e.call(CXX_THROW_EXCEPTION, &args![exception, BAD_ALLOC_THROW_INFO]);
            });
        });
        unreachable!("_CxxThrowException does not return (00ec7894)")
    }
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, count.wrapping_shl(3))
    )
    .addr()
}

// Typed from 00b42e50
/// A copy of 4-byte words (identified from the code; `cdecl`, `first`, `last`, `dest`): the
/// word count is `(last - first) >> 2` (signed); a positive count is moved with `memmove_s`.
/// Returns `dest` plus the count of bytes.
pub fn move_words(e: &mut Engine, first: u32, last: u32, dest: u32) -> u32 {
    let words = (last.wrapping_sub(first)) as i32 >> 2;
    if words > 0 {
        let bytes = (words as u32).wrapping_shl(2);
        e.call(MEMMOVE_S, &args![dest, bytes, first, bytes]);
    }
    dest.wrapping_add((words as u32).wrapping_mul(4))
}

// Typed from 00b42ed0
/// Fills a range of a bit vector (identified from the code; `cdecl`, the first iterator and the
/// end iterator by value, three words each, and a pointer to the value byte): while the
/// iterator's word pointer and bit differ from the end's, a copy of the iterator is made
/// (`00b42be0`), the bit assigned the value (`00b41ae0`) and the iterator advanced one bit
/// (`00b43120`).
#[allow(clippy::too_many_arguments)]
pub fn fill_bits(
    e: &mut Engine,
    first_proxy: u32,
    first_pointer: u32,
    first_bit: u32,
    _last_proxy: u32,
    last_pointer: u32,
    last_bit: u32,
    value: Ptr,
) {
    e.with_stack(0xC, |e, first| {
        e.mem.set_u32(first.addr(), first_proxy);
        e.mem
            .set_u32(first.addr() + ITERATOR_POINTER, first_pointer);
        e.mem.set_u32(first.addr() + ITERATOR_BIT, first_bit);
        while e.mem.u32(first.addr() + ITERATOR_POINTER) != last_pointer
            || e.mem.u32(first.addr() + ITERATOR_BIT) != last_bit
        {
            e.with_stack(0xC, |e, copy| {
                typed_call!(FAMILY, 0x00b4_2be0, copy_bit_iterator(e, copy, first));
                let byte = e.mem.u8(value.addr());
                typed_call!(
                    FAMILY,
                    0x00b4_1ae0,
                    leaf_reduction::assign_bit(e, copy, byte)
                );
            });
            typed_call!(FAMILY, 0x00b4_3120, increment_bit_iterator(e, first));
        }
    });
}

// Typed from 00b42f40
/// `std::_Uninit_fill_n` for the 8-byte element (identified from the code; `cdecl`): copies
/// the element at `value` to `count` places from `dest`, 8 bytes apart; a null destination is
/// skipped. The exception frame is not translated.
pub fn fill_pairs(
    e: &mut Engine,
    dest: u32,
    count: u32,
    value: Ptr,
    _allocator: u32,
    _tag: u32,
    _detail: u32,
) {
    let mut dest = dest;
    let mut count = count;
    while count != 0 {
        if dest != 0 {
            copy_pair(e, dest, value.addr());
        }
        count = count.wrapping_sub(1);
        dest = dest.wrapping_add(8);
    }
}

// Typed from 00b43010
/// Forwards a range copy-construct of 8-byte elements to `00b43230` (identified from the code;
/// `cdecl`, `first`, `last`, `dest`, the allocator) with two tag bytes, uninitialised stack
/// bytes in the exe and zero here. Returns its result.
pub fn copy_pair_tail(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b4_3230,
        copy_pairs(e, first, last, dest, allocator, 0, 0)
    )
}

// Typed from 00b43090
/// The backward copy of 8-byte elements (identified from the code; `cdecl`, `first`, `last`,
/// `dest_end`, three tag bytes not read): copies the elements from the last one down to the
/// first so that the range ends at `dest_end`. Returns the start of the copy, `dest_end` minus
/// the whole elements' size.
pub fn copy_pairs_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest_end: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let start =
        dest_end.wrapping_sub((((last.wrapping_sub(first)) as i32 >> 3) as u32).wrapping_shl(3));
    let mut source = last;
    let mut dest = dest_end;
    while first != source {
        source = source.wrapping_sub(8);
        dest = dest.wrapping_sub(8);
        let low = e.mem.u32(source);
        let high = e.mem.u32(source.wrapping_add(4));
        e.mem.set_u32(dest, low);
        e.mem.set_u32(dest.wrapping_add(4), high);
    }
    start
}

// Typed from 00b43120
/// The checked bit iterator's `operator++` (identified from the code; `fastcall`, `this` = the
/// iterator): needs a proxy and a word pointer, and the bit index after the step must not be
/// past the bit count (else the invalid-parameter path); the bit number advances, wrapping from
/// 31 to 0 with the word pointer moving on by 4.
pub fn increment_bit_iterator(e: &mut Engine, this: Ptr) {
    let iterator = this.addr();
    if e.mem.u32(iterator) == 0 || e.mem.u32(iterator + ITERATOR_POINTER) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let position = bit_position(e, iterator);
    let owner = iterator_owner(e, iterator);
    if position.wrapping_add(1) > e.mem.u32(owner.wrapping_add(8)) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    if e.mem.u32(iterator + ITERATOR_BIT) < 0x1F {
        let bit = e.mem.u32(iterator + ITERATOR_BIT).wrapping_add(1);
        e.mem.set_u32(iterator + ITERATOR_BIT, bit);
    } else {
        e.mem.set_u32(iterator + ITERATOR_BIT, 0);
        let pointer = e.mem.u32(iterator + ITERATOR_POINTER).wrapping_add(4);
        e.mem.set_u32(iterator + ITERATOR_POINTER, pointer);
    }
}

// Typed from 00b431e0
/// Forwards a range copy-construct of 8-byte elements to `00b43230` (identified from the code;
/// the same forwarder as `00b43010`, one layer of inlined helpers fewer; `cdecl`, `first`,
/// `last`, `dest`, the allocator). Returns its result.
pub fn copy_pair_range(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b4_3230,
        copy_pairs(e, first, last, dest, allocator, 0, 0)
    )
}

// Typed from 00b43230
/// `std::_Uninit_copy` for the 8-byte element (identified from the code; `cdecl`, `first`,
/// `last`, `dest`, the allocator and two tag bytes not read): copies each element of
/// `first..last` to `dest`, 8 bytes apart; a null destination is skipped. Returns the end of
/// the destination. The exception frame is not translated.
pub fn copy_pairs(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut source = first;
    let mut dest = dest;
    while source != last {
        if dest != 0 {
            copy_pair(e, dest, source);
        }
        dest = dest.wrapping_add(8);
        source = source.wrapping_add(8);
    }
    dest
}
