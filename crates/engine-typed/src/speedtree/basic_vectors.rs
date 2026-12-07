//! Checked byte, integer and 0x1c-byte vectors: insertion, byte resizing and erasing, storage and tidy.

use super::run_00b0eca0::CheckedIterator;
use super::{run_00b0eca0, FAMILY};
use engine_core::abi::OneWord;
use engine_core::ptr::Ptr;
use engine_core::typed_call;
use engine_core::{args, Engine};

use super::branch::{checked_iterator, INVALID_PARAMETER};
use super::parts_layout::StlVector;

const DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const INT_MAX_COUNT: u32 = 0x3FFF_FFFF;
const STRUCT_MAX_COUNT: u32 = 0x0924_9249;

// Typed from 00b0dae0
/// `std::vector<unsigned char>::push_back` (`thiscall`, `RET 4`).
pub fn append_byte(e: &mut Engine, this: Ptr<StlVector>, value: Ptr) {
    let first = e.get(this, StlVector::first);
    let last = e.get(this, StlVector::last);
    let size = last.wrapping_sub(first);
    let capacity = if first == 0 {
        0
    } else {
        e.get(this, StlVector::end).wrapping_sub(first)
    };
    if size < capacity {
        typed_call!(
            FAMILY,
            0x00b1_0cf0,
            run_00b0eca0::byte_fill_n(e, last, 1, value)
        );
        e.set(this, StlVector::last, last.wrapping_add(1));
    } else {
        let last = e.get(this, StlVector::last);
        let proxy = checked_iterator(e, this.addr(), last);
        e.with_stack(8, |e, result| {
            typed_call!(
                FAMILY,
                0x00b0_e3e0,
                insert_byte(e, this, result, proxy, last, value)
            );
        });
    }
}

/// The element counts and sizes the single-element insert differs in: how elements are
/// counted, its `_Insert_n` and its iterator advance.
struct ElementKind {
    count_between: fn(first: u32, last: u32) -> u32,
    insert: fn(&mut Engine, Ptr<StlVector>, u32, u32, Ptr),
    advance: fn(&mut Engine, Ptr<CheckedIterator>, u32),
}

fn count_bytes(first: u32, last: u32) -> u32 {
    last.wrapping_sub(first)
}

/// The executable rounds negative partial words down.
pub(super) fn count_ints(first: u32, last: u32) -> u32 {
    (last.wrapping_sub(first) as i32 >> 2) as u32
}

/// The executable truncates negative partial records toward zero.
pub(super) fn count_structs(first: u32, last: u32) -> u32 {
    (last.wrapping_sub(first) as i32 / 0x1C) as u32
}

const BYTES: ElementKind = ElementKind {
    count_between: count_bytes,
    insert: |e, this, proxy, position, value| {
        typed_call!(
            FAMILY,
            0x00b0_ecf0,
            run_00b0eca0::byte_vector_insert_n(e, this, proxy, position, 1, value)
        );
    },
    advance: |e, iterator, offset| {
        typed_call!(
            FAMILY,
            0x00b1_0670,
            run_00b0eca0::checked_iterator_advance_byte(e, iterator, offset)
        );
    },
};
const INTS: ElementKind = ElementKind {
    count_between: count_ints,
    insert: |e, this, proxy, position, value| {
        typed_call!(
            FAMILY,
            0x00b0_f410,
            run_00b0eca0::int_vector_insert_n(e, this, proxy, position, 1, value)
        );
    },
    advance: |e, iterator, offset| {
        typed_call!(
            FAMILY,
            0x00b1_05b0,
            run_00b0eca0::checked_iterator_advance_int(e, iterator, offset)
        );
    },
};
const STRUCTS: ElementKind = ElementKind {
    count_between: count_structs,
    insert: |e, this, proxy, position, value| {
        typed_call!(
            FAMILY,
            0x00b0_fc00,
            run_00b0eca0::struct_vector_insert_n(e, this, proxy, position, 1, value)
        );
    },
    advance: |e, iterator, offset| {
        typed_call!(
            FAMILY,
            0x00b1_04f0,
            run_00b0eca0::checked_iterator_advance_struct(e, iterator, offset)
        );
    },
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
    (kind.insert)(e, this, proxy, position, value);
    let first = e.mem.u32(vector + 0x0C);
    let new_proxy = checked_iterator(e, vector, first);
    e.with_stack(8, |e, iterator| {
        e.mem.set_u32(iterator.addr(), new_proxy);
        e.mem.set_u32(iterator.addr() + 4, first);
        (kind.advance)(e, iterator.cast(), offset);
        let advanced_proxy = e.mem.u32(iterator.addr());
        let advanced = e.mem.u32(iterator.addr() + 4);
        e.mem.set_u32(out.addr(), advanced_proxy);
        e.mem.set_u32(out.addr() + 4, advanced);
    });
    out
}

/// The storage set-up of a vector of ints or structs: first, last and end cleared, a count of 0
/// gives false; a count above `max` reports a length error (`00b0fb80`); otherwise the storage
/// (`allocate_backing_block`, `cdecl` with the count and a hint) becomes first and last, `count * size` bytes
/// after it the end. Returns true after any nonzero count.
fn buy(
    e: &mut Engine,
    this: Ptr<StlVector>,
    count: u32,
    (max, size): (u32, u32),
    allocate_backing_block: impl FnOnce(&mut Engine, u32) -> u32,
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
        let storage = allocate_backing_block(e, count);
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

/// Frees the block the object's first word points at (identified from the code; `fastcall`:
/// `MemoryManager::Deallocate` of `*this`, the container proxy of a vector).
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b0e1a0
pub fn free_proxy(e: &mut Engine, this: Ptr) {
    let block = e.mem.u32(this.addr());
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

/// `std::vector<char>::resize(new_size, value)` (identified from the code; the value is a byte
/// passed by value and handed on by address): a larger size inserts the missing bytes at the end
/// (`_Insert_n`, `00b0ecf0`); a smaller size erases the bytes from `first + new_size` to the end
/// (`00b0e510`); an equal size does nothing. The iterators are checked.
// Typed from 00b0e200
pub fn resize_bytes(e: &mut Engine, this: Ptr<StlVector>, new_size: u32, value: u8) {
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
                super::run_00b0eca0::byte_vector_insert_n(
                    e,
                    this.cast(),
                    proxy,
                    last,
                    missing,
                    Ptr::new(OneWord::one_word(slot))
                )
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
                super::run_00b0eca0::checked_iterator_advance_byte(
                    e,
                    Ptr::new(OneWord::one_word(iterator)),
                    new_size
                )
            );
            let proxy = e.mem.u32(iterator.addr());
            let position = e.mem.u32(iterator.addr() + 4);
            e.with_stack(8, |e, result| {
                typed_call!(
                    FAMILY,
                    0x00b0_e510,
                    erase_bytes(e, this, result, proxy, position, last_proxy, last)
                );
            });
        });
    }
}

/// `std::vector<char>::insert(where, value)` (identified from the code; `thiscall`: the result
/// iterator slot, the iterator's proxy and position and the value's address): see
/// [`insert_one`], with `_Insert_n` `00b0ecf0` and the advance `00b10670`.
// Typed from 00b0e3e0
pub fn insert_byte(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    insert_one(e, this, out, proxy, position, value, &BYTES)
}

/// The range erase of the byte vector (identified from the code; `thiscall`: a result slot, the
/// first iterator's proxy and position and the end iterator's proxy and position; the proxies
/// are not read): both positions must be inside `[first, last]` of the vector (the
/// invalid-parameter path otherwise); when the iterators differ (`00b10490`) the bytes from the
/// end position on are copied down to the first position (`00b10730`) and the last pointer
/// lowered. Writes the first iterator (the vector's proxy and the first position) to the
/// result slot and returns it.
// Typed from 00b0e510
pub fn erase_bytes(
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
            super::run_00b0eca0::checked_iterator_ne(
                e,
                Ptr::new(OneWord::one_word(iterators)),
                iterators.byte_add(8).cast()
            )
        )
    });
    if moved {
        let last = e.mem.u32(vector + 0x10);
        let new_last = typed_call!(
            FAMILY,
            0x00b1_0730,
            super::run_00b0eca0::byte_copy(e, last_position, last, first_position)
        );
        e.mem.set_u32(vector + 0x10, new_last);
    }
    e.mem.set_u32(out.addr(), first_proxy);
    e.mem.set_u32(out.addr() + 4, first_position);
    out
}

/// `std::vector<int>::insert(where, value)` (identified from the code): see [`insert_one`], with
/// `_Insert_n` `00b0f410`, the advance `00b105b0` and element counts by `>> 2`.
// Typed from 00b0e600
pub fn insert_int(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    insert_one(e, this, out, proxy, position, value, &INTS)
}

/// The storage set-up (`_Buy(count)`) of the int vector (identified from the code): clears the
/// first, last and end pointers; false for a count of 0; a count of `0x40000000` or more reports
/// a length error (`00b0fb80`); otherwise allocates `count` ints (`00b10830`), sets first and
/// last to the block and the end `count * 4` bytes after it. Returns true.
// Typed from 00b0e730
pub fn buy_ints(e: &mut Engine, this: Ptr<StlVector>, count: u32) -> bool {
    buy(e, this, count, (INT_MAX_COUNT, 4), |e, count| {
        typed_call!(FAMILY, 0x00b1_0830, run_00b0eca0::int_allocate(e, count, 0))
    })
}

/// The tidy of the int vector (identified from the code; `fastcall`): frees the storage when
/// there is some and clears the first, last and end pointers.
// Typed from 00b0e7f0
pub fn tidy_ints(e: &mut Engine, this: Ptr<StlVector>) {
    let vector = this.addr();
    let first = e.mem.u32(vector + 0x0C);
    if first != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, first]);
    }
    e.mem.set_u32(vector + 0x0C, 0);
    e.mem.set_u32(vector + 0x10, 0);
    e.mem.set_u32(vector + 0x14, 0);
}

/// `std::vector<T>::insert(where, value)` for the 0x1C-byte element (identified from the code):
/// see [`insert_one`], with `_Insert_n` `00b0fc00`, the advance `00b104f0` and element counts by
/// division by 0x1C.
// Typed from 00b0e880
pub fn insert_struct(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    insert_one(e, this, out, proxy, position, value, &STRUCTS)
}

/// The storage set-up (`_Buy(count)`) of the 0x1C-byte element vector (identified from the code):
/// the same as the int vector's (`00b0e730`) with at most 0x9249249 elements, the allocation
/// `00b108e0` and a `count * 0x1C` end. Returns true after a nonzero count.
// Typed from 00b0e9c0
pub fn buy_structs(e: &mut Engine, this: Ptr<StlVector>, count: u32) -> bool {
    buy(e, this, count, (STRUCT_MAX_COUNT, 0x1C), |e, count| {
        typed_call!(
            FAMILY,
            0x00b1_08e0,
            run_00b0eca0::struct_allocate(e, count, 0)
        )
    })
}

/// The tidy of the 0x1C-byte element vector (identified from the code; `fastcall`): when there is
/// storage, walks the elements (the element destructor is empty) and frees it; clears the first,
/// last and end pointers.
// Typed from 00b0ea80
pub fn tidy_structs(e: &mut Engine, this: Ptr<StlVector>) {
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
