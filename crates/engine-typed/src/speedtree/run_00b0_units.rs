//! The `run_00b0*` translation units of the tree code: the MSVC `std::vector` code for byte, int
//! and 0x1C-byte elements (single-element insert, `_Buy`, tidy, resize, range erase), the file
//! texture flag, the word at `+0x68`, and the proxy free.
//!
//! The vector is the PC's 0x18-byte `std::vector` ([`StlVector`]): the proxy at `+0`, the
//! allocator tag at `+8`, first, last and end pointers at `+0x0C`, `+0x10` and `+0x14`. An
//! iterator is two words, a proxy and an element pointer.

use super::branch::checked_iterator;
use super::run_00b0eca0::{self, StlVector};
use super::run_00b32410;
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::{args, typed_call};

/// The CRT's invalid-parameter report (`00ec7c56`, no arguments).
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// The container proxy allocation (`0044d670`, `cdecl`: a count and a hint).
const PROXY_ALLOCATE: u32 = 0x0044_d670;
/// `MemoryManager::Deallocate` (`00aa4060`, `this` = the manager at `011f6238`, the block).
const DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// The word range copy (`00b42e50`, `cdecl`: first, last, dest).
const COPY_WORDS: u32 = 0x00b4_2e50;
/// The byte both `fn_00b0d7a0` and `fn_00b0d7b0` work on.
const TEXTURE_FLAG: u32 = 0x011f_8b79;

/// The element count of a vector's storage and the element size, which decide how a
/// single-element insert counts, inserts and advances.
struct ElementKind {
    count_between: fn(first: u32, last: u32) -> u32,
    size: u32,
}

fn count_bytes(first: u32, last: u32) -> u32 {
    last.wrapping_sub(first)
}

fn count_ints(first: u32, last: u32) -> u32 {
    (last.wrapping_sub(first) as i32 >> 2) as u32
}

fn count_structs(first: u32, last: u32) -> u32 {
    (last.wrapping_sub(first) as i32 / 0x1C) as u32
}

const BYTES: ElementKind = ElementKind {
    count_between: count_bytes,
    size: 1,
};
const INTS: ElementKind = ElementKind {
    count_between: count_ints,
    size: 4,
};
const STRUCTS: ElementKind = ElementKind {
    count_between: count_structs,
    size: 0x1C,
};

/// `vector::insert(where, value)` of one element: remembers the offset of `position` from the
/// first element (0 for an empty vector; the iterators are checked), inserts one copy of `*value`
/// there (`_Insert_n`, which may reallocate), and writes to `out` the iterator for the same offset
/// in the new storage (an iterator at the first element advanced by the offset). Returns `out`.
fn insert_one(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
    kind: &ElementKind,
) -> Ptr {
    let vector = this.addr();
    let offset = if (kind.count_between)(e.mem.u32(vector + 0x0C), e.mem.u32(vector + 0x10)) == 0 {
        0
    } else {
        let first = e.mem.u32(vector + 0x0C);
        let own_proxy = checked_iterator(e, vector, first);
        if proxy == 0 || proxy != own_proxy {
            e.call(INVALID_PARAMETER, &args![]);
        }
        (kind.count_between)(first, position)
    };
    match kind.size {
        1 => {
            typed_call!(
                FAMILY,
                0x00b0_ecf0,
                run_00b0eca0::byte_vector_insert_n(e, this, proxy, position, 1, value)
            );
        }
        4 => {
            typed_call!(
                FAMILY,
                0x00b0_f410,
                run_00b0eca0::int_vector_insert_n(e, this, proxy, position, 1, value)
            );
        }
        _ => {
            typed_call!(
                FAMILY,
                0x00b0_fc00,
                run_00b0eca0::struct_vector_insert_n(e, this, proxy, position, 1, value)
            );
        }
    }
    let first = e.mem.u32(vector + 0x0C);
    let new_proxy = checked_iterator(e, vector, first);
    e.with_stack(8, |e, iterator| {
        e.mem.set_u32(iterator.addr(), new_proxy);
        e.mem.set_u32(iterator.addr() + 4, first);
        match kind.size {
            1 => {
                typed_call!(
                    FAMILY,
                    0x00b1_0670,
                    run_00b0eca0::checked_iterator_advance_byte(e, iterator.cast(), offset)
                );
            }
            4 => {
                typed_call!(
                    FAMILY,
                    0x00b1_05b0,
                    run_00b0eca0::checked_iterator_advance_int(e, iterator.cast(), offset)
                );
            }
            _ => {
                typed_call!(
                    FAMILY,
                    0x00b1_04f0,
                    run_00b0eca0::checked_iterator_advance_struct(e, iterator.cast(), offset)
                );
            }
        }
        let advanced_proxy = e.mem.u32(iterator.addr());
        let advanced = e.mem.u32(iterator.addr() + 4);
        e.mem.set_u32(out.addr(), advanced_proxy);
        e.mem.set_u32(out.addr() + 4, advanced);
    });
    out
}

/// The storage set-up of a vector of ints or structs: first, last and end cleared, a count of 0
/// gives false; a count above `max` reports a length error; otherwise the storage (`allocate`,
/// `cdecl` with the count and a hint) becomes first and last, `count * size` bytes after it the
/// end. Returns true after any nonzero count.
fn buy(
    e: &mut Engine,
    this: Ptr<StlVector>,
    count: u32,
    (max, size, allocate): (u32, u32, u32),
) -> bool {
    let vector = this.addr();
    e.mem.set_u32(vector + 0x0C, 0);
    e.mem.set_u32(vector + 0x10, 0);
    e.mem.set_u32(vector + 0x14, 0);
    if count == 0 {
        return false;
    }
    // `max > 0 ? max : 1` takes the maximum: the constant is never 0.
    if max < count {
        typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
    } else {
        let storage = if allocate == 0x00b1_0830 {
            typed_call!(FAMILY, 0x00b1_0830, run_00b0eca0::int_allocate(e, count, 0))
        } else {
            typed_call!(
                FAMILY,
                0x00b1_08e0,
                run_00b0eca0::struct_allocate(e, count, 0)
            )
        };
        e.mem.set_u32(vector + 0x0C, storage);
        let first = e.mem.u32(vector + 0x0C);
        e.mem.set_u32(vector + 0x10, first);
        let end = e
            .mem
            .u32(vector + 0x0C)
            .wrapping_add(count.wrapping_mul(size));
        e.mem.set_u32(vector + 0x14, end);
    }
    true
}

// Typed from 00b0d5d0
/// Unnamed in the engine map (`thiscall`, no stack words; called by `UpdateBSTreeNode`
/// `0066c237`): the word at +0x68.
pub fn fn_00b0d5d0(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x68))
}

// Typed from 00b0d7a0
/// Returns the byte at `011f8b79` (identified from the code; `cdecl`, no arguments).
pub fn fn_00b0d7a0(e: &mut Engine) -> u8 {
    e.global::<u8>(TEXTURE_FLAG)
}

// Typed from 00b0d7b0
/// Stores the low byte of the argument in the byte at `011f8b79` (identified from the code;
/// `cdecl`, one word).
pub fn fn_00b0d7b0(e: &mut Engine, value: u8) {
    e.set_global::<u8>(TEXTURE_FLAG, value);
}

// Typed from 00b0dae0
/// A byte vector's `push_back` (thiscall, `RET 4`; unnamed in the engine map): with room left
/// (the size below the capacity, 0 for no storage) the value is filled in at the last pointer and
/// the last pointer moves one byte on; otherwise the end iterator (checked, the
/// invalid-parameter report when out of range) and the value go to the insert.
pub fn fn_00b0dae0(e: &mut Engine, this: Ptr, value: Ptr) {
    let base = this.addr();
    let size = e.mem.u32(base + 0x10).wrapping_sub(e.mem.u32(base + 0x0C));
    let capacity = if e.mem.u32(base + 0x0C) == 0 {
        0
    } else {
        e.mem.u32(base + 0x14).wrapping_sub(e.mem.u32(base + 0x0C))
    };
    if size < capacity {
        let last = e.mem.u32(base + 0x10);
        typed_call!(
            FAMILY,
            0x00b1_0cf0,
            run_00b0eca0::byte_fill_n(e, last, 1, value)
        );
        e.mem.set_u32(base + 0x10, last.wrapping_add(1));
    } else {
        let last = e.mem.u32(base + 0x10);
        if base == 0 || e.mem.u32(base + 0x0C) > last || last > e.mem.u32(base + 0x10) {
            e.call(INVALID_PARAMETER, &args![]);
        }
        let container = e.mem.u32(base);
        e.with_stack(8, |e, result| {
            typed_call!(
                FAMILY,
                0x00b0_e3e0,
                fn_00b0e3e0(e, this.cast(), result, container, last, value)
            );
        });
    }
}

// Typed from 00b0dce0
/// The default constructor of the int vector (identified from the code; `fastcall`): makes the
/// container proxy (`0044d670`; its first word is the vector) and stores it at the vector's
/// start (a null block stays null), then sets up empty storage (`00b0e730` with a count of 0).
/// Returns `this`.
pub fn fn_00b0dce0(e: &mut Engine, this: Ptr<StlVector>) -> Ptr<StlVector> {
    let proxy = e.call(PROXY_ALLOCATE, &args![1u32, 0u32]).u32();
    let stored = if proxy == 0 {
        0
    } else {
        e.mem.set_u32(proxy, this.addr());
        proxy
    };
    e.mem.set_u32(this.addr(), stored);
    typed_call!(FAMILY, 0x00b0_e730, fn_00b0e730(e, this, 0));
    this
}

// Typed from 00b0ddc0
/// `push_back(const int &)` of the vector (identified from the code): with room left (size below
/// the capacity; a vector without a buffer has capacity 0) the element at `value` is
/// constructed at the end and the end advanced by 4; otherwise the single-element insert at the
/// end (`00b0e600`) reallocates.
pub fn fn_00b0ddc0(e: &mut Engine, this: Ptr<StlVector>, value: Ptr) {
    let vector = this.addr();
    let capacity = if e.mem.u32(vector + 0x0C) == 0 {
        0
    } else {
        ((e.mem
            .u32(vector + 0x14)
            .wrapping_sub(e.mem.u32(vector + 0x0C))) as i32
            >> 2) as u32
    };
    let size = ((e
        .mem
        .u32(vector + 0x10)
        .wrapping_sub(e.mem.u32(vector + 0x0C))) as i32
        >> 2) as u32;
    if size < capacity {
        let last = e.mem.u32(vector + 0x10);
        typed_call!(
            FAMILY,
            0x00b3_6b10,
            run_00b32410::word_fill_n(e, last, 1, value.addr())
        );
        e.mem.set_u32(vector + 0x10, last.wrapping_add(4));
    } else {
        let last = e.mem.u32(vector + 0x10);
        let proxy = checked_iterator(e, vector, last);
        e.with_stack(8, |e, out| {
            typed_call!(
                FAMILY,
                0x00b0_e600,
                fn_00b0e600(e, this, out, proxy, last, value)
            );
        });
    }
}

// Typed from 00b0df00
/// `erase(where)` of one element of the vector (identified from the code; `thiscall`: a result
/// iterator slot, the iterator's proxy, which is not read, and its position): the elements after
/// `position` are copied down by one (`00b42e50`) and the last pointer lowered by 4; the
/// position must then be inside `[first, last]` (the invalid-parameter path otherwise). Writes
/// the iterator (the vector's proxy and `position`) to the result slot and returns it.
pub fn fn_00b0df00(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr,
    _unused_1: u32,
    position: u32,
) -> Ptr {
    let vector = this.addr();
    let last = e.mem.u32(vector + 0x10);
    e.call(COPY_WORDS, &args![position.wrapping_add(4), last, position]);
    let lowered = e.mem.u32(vector + 0x10).wrapping_sub(4);
    e.mem.set_u32(vector + 0x10, lowered);
    e.mem.set_u32(out.addr(), 0);
    if vector == 0 || e.mem.u32(vector + 0x0C) > position || position > e.mem.u32(vector + 0x10) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.mem.u32(vector);
    e.mem.set_u32(out.addr(), proxy);
    e.mem.set_u32(out.addr() + 4, position);
    out
}

// Typed from 00b0e1a0
/// Frees the block the object's first word points at (identified from the code; `fastcall`:
/// `MemoryManager::Deallocate` of `*this`, the container proxy of a vector).
pub fn fn_00b0e1a0(e: &mut Engine, this: Ptr) {
    let block = e.mem.u32(this.addr());
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

// Typed from 00b0e200
/// `std::vector<char>::resize(new_size, value)` (identified from the code; the value is a byte
/// passed by value and handed on by address): a larger size inserts the missing bytes at the end;
/// a smaller size erases the bytes from `first + new_size` to the end; an equal size does
/// nothing. The iterators are checked.
pub fn fn_00b0e200(e: &mut Engine, this: Ptr<StlVector>, new_size: u32, value: u8) {
    let vector = this.addr();
    let size = e
        .mem
        .u32(vector + 0x10)
        .wrapping_sub(e.mem.u32(vector + 0x0C));
    if size < new_size {
        let last = e.mem.u32(vector + 0x10);
        let proxy = checked_iterator(e, vector, last);
        e.with_stack(4, |e, slot| {
            e.mem.set_u8(slot.addr(), value);
            let missing = new_size.wrapping_sub(
                e.mem
                    .u32(vector + 0x10)
                    .wrapping_sub(e.mem.u32(vector + 0x0C)),
            );
            typed_call!(
                FAMILY,
                0x00b0_ecf0,
                run_00b0eca0::byte_vector_insert_n(e, this, proxy, last, missing, slot)
            );
        });
    } else if new_size
        < e.mem
            .u32(vector + 0x10)
            .wrapping_sub(e.mem.u32(vector + 0x0C))
    {
        let last = e.mem.u32(vector + 0x10);
        let last_proxy = checked_iterator(e, vector, last);
        let first = e.mem.u32(vector + 0x0C);
        let first_proxy = checked_iterator(e, vector, first);
        e.with_stack(8, |e, iterator| {
            e.mem.set_u32(iterator.addr(), first_proxy);
            e.mem.set_u32(iterator.addr() + 4, first);
            typed_call!(
                FAMILY,
                0x00b1_0670,
                run_00b0eca0::checked_iterator_advance_byte(e, iterator.cast(), new_size)
            );
            let proxy = e.mem.u32(iterator.addr());
            let position = e.mem.u32(iterator.addr() + 4);
            e.with_stack(8, |e, result| {
                fn_00b0e510(e, this, result, proxy, position, last_proxy, last);
            });
        });
    }
}

// Typed from 00b0e3e0
/// `std::vector<char>::insert(where, value)` (identified from the code; `thiscall`: the result
/// iterator slot, the iterator's proxy and position and the value's address): see
/// [`insert_one`], with `_Insert_n` `00b0ecf0` and the advance `00b10670`.
pub fn fn_00b0e3e0(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    insert_one(e, this, out, proxy, position, value, &BYTES)
}

// Typed from 00b0e510
/// The range erase of the byte vector (identified from the code; `thiscall`: a result slot, the
/// first iterator's proxy and position and the end iterator's proxy and position; the proxies are
/// not read): both positions must be inside `[first, last]` of the vector (the invalid-parameter
/// path otherwise); when the iterators differ the bytes from the end position on are copied down
/// to the first position and the last pointer lowered. Writes the first iterator (the vector's
/// proxy and the first position) to the result slot and returns it.
pub fn fn_00b0e510(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr,
    _unused_1: u32,
    first_position: u32,
    _unused_3: u32,
    last_position: u32,
) -> Ptr {
    let vector = this.addr();
    let first_proxy = checked_iterator(e, vector, first_position);
    let last_proxy = checked_iterator(e, vector, last_position);
    let moved = e.with_stack(0x10, |e, iterators| {
        // The first iterator at +0 and the end iterator at +8 (a proxy and a position each).
        e.mem.set_u32(iterators.addr(), first_proxy);
        e.mem.set_u32(iterators.addr() + 4, first_position);
        e.mem.set_u32(iterators.addr() + 8, last_proxy);
        e.mem.set_u32(iterators.addr() + 12, last_position);
        typed_call!(
            FAMILY,
            0x00b1_0490,
            run_00b0eca0::checked_iterator_ne(e, iterators.cast(), iterators.byte_add(8).cast())
        )
    });
    if moved {
        let last = e.mem.u32(vector + 0x10);
        let new_last = typed_call!(
            FAMILY,
            0x00b1_0730,
            run_00b0eca0::byte_copy(e, last_position, last, first_position)
        );
        e.mem.set_u32(vector + 0x10, new_last);
    }
    e.mem.set_u32(out.addr(), first_proxy);
    e.mem.set_u32(out.addr() + 4, first_position);
    out
}

// Typed from 00b0e600
/// `std::vector<int>::insert(where, value)` (identified from the code): see [`insert_one`], with
/// `_Insert_n` `00b0f410`, the advance `00b105b0` and element counts by `>> 2`.
pub fn fn_00b0e600(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    insert_one(e, this, out, proxy, position, value, &INTS)
}

// Typed from 00b0e730
/// The storage set-up (`_Buy(count)`) of the int vector (identified from the code): clears the
/// first, last and end pointers; false for a count of 0; a count of `0x40000000` or more reports a
/// length error; otherwise allocates `count` ints, sets first and last to the block and the end
/// `count * 4` bytes after it. Returns true.
pub fn fn_00b0e730(e: &mut Engine, this: Ptr<StlVector>, count: u32) -> bool {
    buy(e, this, count, (0x3FFF_FFFF, 4, 0x00b1_0830))
}

// Typed from 00b0e7f0
/// The tidy of the int vector (identified from the code; `fastcall`): frees the storage when there
/// is some and clears the first, last and end pointers.
pub fn fn_00b0e7f0(e: &mut Engine, this: Ptr<StlVector>) {
    let vector = this.addr();
    let first = e.mem.u32(vector + 0x0C);
    if first != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, first]);
    }
    e.mem.set_u32(vector + 0x0C, 0);
    e.mem.set_u32(vector + 0x10, 0);
    e.mem.set_u32(vector + 0x14, 0);
}

// Typed from 00b0e880
/// `std::vector<T>::insert(where, value)` for the 0x1C-byte element (identified from the code):
/// see [`insert_one`], with `_Insert_n` `00b0fc00`, the advance `00b104f0` and element counts by
/// division by 0x1C.
pub fn fn_00b0e880(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    insert_one(e, this, out, proxy, position, value, &STRUCTS)
}

// Typed from 00b0e9c0
/// The storage set-up (`_Buy(count)`) of the 0x1C-byte element vector (identified from the code):
/// the same as the int vector's with at most 0x9249249 elements, the allocation `00b108e0` and a
/// `count * 0x1C` end. Returns true after a nonzero count.
pub fn fn_00b0e9c0(e: &mut Engine, this: Ptr<StlVector>, count: u32) -> bool {
    buy(e, this, count, (0x0924_9249, 0x1C, 0x00b1_08e0))
}

// Typed from 00b0ea80
/// The tidy of the 0x1C-byte element vector (identified from the code; `fastcall`): when there is
/// storage, walks the elements (the element destructor is empty) and frees it; clears the first,
/// last and end pointers.
pub fn fn_00b0ea80(e: &mut Engine, this: Ptr<StlVector>) {
    let vector = this.addr();
    let first = e.mem.u32(vector + 0x0C);
    if first != 0 {
        let last = e.mem.u32(vector + 0x10);
        let mut element = e.mem.u32(vector + 0x0C);
        while element != last {
            element = element.wrapping_add(0x1C);
        }
        let storage = e.mem.u32(vector + 0x0C);
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, storage]);
    }
    e.mem.set_u32(vector + 0x0C, 0);
    e.mem.set_u32(vector + 0x10, 0);
    e.mem.set_u32(vector + 0x14, 0);
}
