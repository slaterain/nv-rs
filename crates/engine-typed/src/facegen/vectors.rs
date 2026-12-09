//! The `std::vector`s of the face data's EGM and EGT morphs and their library templates: the vector
//! of 6-byte elements (a word and a 16-bit value: a morph's vertex deltas), the byte vector (an EGT
//! morph's planes), the vector of 0x1c-byte EGM morphs (a float scale and a 6-byte vector) and the
//! vector of 0x58-byte EGT morphs (four words and three byte vectors). With them: their
//! constructors, `_Buy`, `_Tidy`, `resize`, `erase`, `clear`, `_Insert_n` (`00ab0fd0`, `00ab1800`,
//! `00ab3370`, `00ab3a40`), the copies and uninitialized copies the inserts and copy constructors
//! use, the allocators' `allocate` and `max_size`, the checked iterators' `+=`, and `_Xlen`
//! (`0065f640`). The EGM and EGT readers (`fffReadEgmFile` `00aafc80`, `fffReadEgtFile` `00ab2640`)
//! size every morph through them while a head is made, on a loading thread.
//!
//! The 6-byte vector's `_Tidy` (`0065f430`), which the vector's destructor (`0065ee70`) and the
//! records' resize and insert (`00ab0d50`, `00ab1800`) run, skips the translation's call a
//! destroyed element: about 2,500 a frame on the street while heads are made. That destroy
//! (`0065e9a0`) calls only the empty `0040fbe0`, so here nothing is called for an element that
//! goes; the range destructor (`0065ff00`), when it is called itself, still calls it for each.
//!
//! What stays by address: every callee outside this module (the checked iterators' constructors
//! and compare, `operator new` and `delete`, the face-gen memory manager's free, the CRT's vector
//! constructor and destructor iterators, `memmove_s`, the throws), with the words the exe passes.
//! The reallocation of the 6-byte `_Insert_n` walks the old elements with an empty loop; here it
//! is left out (the walk ends only on whole elements, as the vector holds). The byte vector's
//! constructor (`00657b50`), release (`00657f60`) and `_Allocate` (`0065fa30`) stay translations:
//! the SpeedTree tests' file fixture doubles them while this family is on.
//!
//! No float maths: the floats of the 0x1c-byte morphs are copied through the x87 stack
//! (`FLD`/`FSTP`), which quiets a signalling NaN ([`x87_quiet_bits`]).

use engine_core::abi::Arg;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, Engine};

/// A vector's checked-iterator proxy, allocator, first, last and end-of-storage pointers.
const PROXY: u32 = 0;
const ALLOCATOR: u32 = 8;
const FIRST: u32 = 0xc;
const LAST: u32 = 0x10;
const END: u32 = 0x14;

/// The allocator's `deallocate` (`0064df10`, `thiscall` on the allocator: the storage and its
/// element count, which it does not read).
const DEALLOCATE: u32 = 0x0064_df10;
/// `_invalid_parameter_noinfo` (no words).
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// The iterator category tag (`0065e750`, `thiscall`, two stack words it does not read; a byte).
const ITERATOR_TAG: u32 = 0x0065_e750;
/// The word a checked iterator points at (`0043b1d0`, `cdecl`, two words; reads the first).
const UNWRAP: u32 = 0x0043_b1d0;
/// `operator new` (`cdecl`: the size), `std::bad_alloc`'s constructor (`0044d6c0`, `thiscall`:
/// the message), `_CxxThrowException` (`00ec7894`: the object and its throw information) and
/// `std::bad_alloc`'s throw information.
const OPERATOR_NEW: u32 = 0x0040_1000;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;
/// The string from a C string (`0044a4c0`, `thiscall`), `std::length_error`'s constructor
/// (`0044a2e0`, `thiscall`: the string), the text `vector<T> too long` and `std::length_error`'s
/// throw information.
const STRING_FROM_C: u32 = 0x0044_a4c0;
const LENGTH_ERROR_CONSTRUCT: u32 = 0x0044_a2e0;
const VECTOR_TOO_LONG: u32 = 0x0101_73c4;
const LENGTH_ERROR_THROW_INFO: u32 = 0x0114_0cb0;
/// The checked iterator made from a vector's two words (`0065ded0`, `thiscall` on the vector: the
/// result, the owner and the pointer), `operator!=` of two (`0065dfd0`, `thiscall`: the other; a
/// byte), `begin()` (`0044a170`, `thiscall`: the result; answers it), and the checked iterator's
/// constructors `0065e000` and `0065da80` (`thiscall` on the iterator: the pointer, the vector).
const MAKE_ITERATOR: u32 = 0x0065_ded0;
const ITERATORS_DIFFER: u32 = 0x0065_dfd0;
const BEGIN: u32 = 0x0044_a170;
const ITERATOR_CONSTRUCT: u32 = 0x0065_e000;
const ITERATOR_CONSTRUCT_A: u32 = 0x0065_da80;
/// `memmove_s` (`cdecl`: destination, size, source, count).
const MEMMOVE_S: u32 = 0x00ec_7ce3;
/// Placement `operator new` (`cdecl`: the size, the place; answers the place).
const PLACEMENT_NEW: u32 = 0x006e_6da0;
/// The CRT's `eh vector copy constructor iterator` (`00ecaebb`: destination, source, size, count,
/// copy constructor, destructor), `eh vector constructor iterator` (`00ec782f`: array, size,
/// count, constructor, destructor) and `eh vector destructor iterator` (`00ec5fce`: array, size,
/// count, destructor), with the byte vector's destructor (`0065f060`).
const EH_VECTOR_COPY: u32 = 0x00ec_aebb;
const EH_VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const EH_VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
const BYTE_VECTOR_DESTRUCT: u32 = 0x0065_f060;
/// The allocator copied into a word (`0065de30`, `thiscall` on the word: the allocator), the
/// vector base's constructor (`0065d3a0`, `thiscall`: the allocator word) and the byte vector's
/// size (`0065cc50`, `thiscall`).
const ALLOCATOR_COPY: u32 = 0x0065_de30;
const VECTOR_BASE_CONSTRUCT: u32 = 0x0065_d3a0;
const BYTE_VECTOR_SIZE: u32 = 0x0065_cc50;
/// The bytes' `_Allocate` (`0065fa30`, `cdecl`: count, hint), which the SpeedTree tests' file
/// fixture doubles under this family (so it stays a translation, as do the byte vector's
/// constructor `00657b50` and release `00657f60` that fixture doubles too).
const ALLOCATE_BYTE_ELEMENTS: u32 = 0x0065_fa30;
/// The face-gen memory manager's free (`00aa4060`, `thiscall` on `011f6238`: the block).
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// The 6-byte vector's element `destroy` (`0065e9a0`, `thiscall` on the allocator: the element).
const DESTROY_SIX: u32 = 0x0065_e9a0;
/// The 0x1c-byte morph's 6-byte vector: assignment (`0065eed0`, `thiscall`: the source) and the
/// proxy's free (`0065d6e0`, `thiscall`).
const SIX_VECTOR_ASSIGN: u32 = 0x0065_eed0;
const SIX_VECTOR_FREE_PROXY: u32 = 0x0065_d6e0;
/// The 0x1c-byte morph vector's allocation (`0065e670`, `cdecl`: count, hint), its element
/// destructor (`0065eb40`, `cdecl`), its iterator `+=` (`00ad35e0`, `thiscall`: the count) and
/// erase (`0065d740`, `thiscall`: the result and both iterators).
const ALLOCATE_1C: u32 = 0x0065_e670;
const DESTRUCT_1C: u32 = 0x0065_eb40;
const ADVANCE_1C: u32 = 0x00ad_35e0;
const ERASE_1C: u32 = 0x0065_d740;
/// The byte vector's fill (`00ac3300`, `cdecl`: destination, count, value address), its fill past
/// the end (`00ad1740`, `thiscall` on the vector: destination, count, value address) and its copy
/// past the end (`00ad5e20`, `cdecl`: first, last, destination, allocator).
const FILL_BYTES: u32 = 0x00ac_3300;
const FILL_BYTES_TAIL: u32 = 0x00ad_1740;
const COPY_BYTES_TAIL: u32 = 0x00ad_5e20;
/// The 0x58-byte morph vector's allocation (`0065e700`), element destructor (`0065eb50`,
/// `cdecl`), element assignment (`0065eb90`, `thiscall`: the source) and erase (`0065d8e0`).
const ALLOCATE_58: u32 = 0x0065_e700;
const DESTRUCT_58: u32 = 0x0065_eb50;
const ASSIGN_58: u32 = 0x0065_eb90;
const ERASE_58: u32 = 0x0065_d8e0;
/// An EGT morph's three byte vectors: from +0x10, 0x18 bytes each.
const PLANES: u32 = 0x10;
const PLANE_SIZE: u32 = 0x18;

/// `base + offset`, as the exe's address arithmetic wraps.
fn at(base: u32, offset: u32) -> u32 {
    base.wrapping_add(offset)
}

/// `bytes / size`, a signed division as the exe's `IDIV` (rounded toward zero).
fn elements(bytes: u32, size: u32) -> u32 {
    (bytes as i32).wrapping_div(size as i32) as u32
}

/// The vector's element count (last minus first over the element size).
fn size_of(e: &Engine, vector: u32, size: u32) -> u32 {
    let span = e
        .mem
        .u32(at(vector, LAST))
        .wrapping_sub(e.mem.u32(at(vector, FIRST)));
    elements(span, size)
}

/// The vector's capacity (end minus first over the element size), 0 without storage.
fn capacity_of(e: &Engine, vector: u32, size: u32) -> u32 {
    let first = e.mem.u32(at(vector, FIRST));
    if first == 0 {
        return 0;
    }
    elements(e.mem.u32(at(vector, END)).wrapping_sub(first), size)
}

/// Clears the first, last and end pointers.
fn clear_pointers(e: &mut Engine, vector: u32) {
    e.mem.set_u32(at(vector, FIRST), 0);
    e.mem.set_u32(at(vector, LAST), 0);
    e.mem.set_u32(at(vector, END), 0);
}

// Typed from 0065f430
/// `_Tidy()` of the 6-byte element vector (`thiscall`): when it has storage, its elements are
/// destroyed (each destroy is empty: no call) and the storage goes to the allocator's
/// `deallocate` with its element count (end minus first, signed, over 6); then the first, last and
/// end pointers are cleared. The exe's destroy loop runs while the element pointer differs from the
/// last, so a range that is not whole elements would never end it; the vector only ever holds whole
/// elements.
pub fn tidy(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    let first = e.mem.u32(at(vector, FIRST));
    if first != 0 {
        let count = elements(e.mem.u32(at(vector, END)).wrapping_sub(first), 6);
        e.call(DEALLOCATE, &args![at(vector, ALLOCATOR), first, count]);
    }
    clear_pointers(e, vector);
}

// ---- The 6-byte vectors' members --------------------------------------------------------------

// Typed from 0065f2b0
/// `_Destroy(first, last)` of the first 6-byte vector (`thiscall`, two words): the range
/// destructor (`0065f960`) with the range and the allocator.
pub fn destroy_a(e: &mut Engine, this: Ptr, first: u32, last: u32) {
    let allocator = at(this.addr(), ALLOCATOR);
    typed_call!(
        super::FAMILY,
        0x0065_f960,
        destroy_range_a(e, first, last, allocator)
    );
}

// Typed from 0065f2e0
/// `capacity()` of the 6-byte vector (`thiscall`): 0 without storage, else end minus first over 6
/// (signed).
pub fn capacity_six(e: &mut Engine, this: Ptr) -> u32 {
    capacity_of(e, this.addr(), 6)
}

/// The shape of `clear()` (`0065f320`, `0065f4f0`), in the exe's frame of 0x2c bytes: `end()`
/// (`0065f550`) into the local at -0x10, `begin()` (`0044a170`) into -0x20, and `erase_between` of the two
/// into the result at -0x28.
fn clear_with(
    e: &mut Engine,
    this: Ptr,
    erase_between: fn(&mut Engine, Ptr, Ptr, u32, u32, u32, u32),
) {
    e.with_stack(0x2c, |e, frame| {
        let ebp = at(frame.addr(), 0x2c);
        let end = typed_call!(
            super::FAMILY,
            0x0065_f550,
            end_iterator(e, this, Ptr::new(ebp - 0x10))
        )
        .addr();
        let (end_owner, end) = (e.mem.u32(end), e.mem.u32(at(end, 4)));
        let begin = e.call(BEGIN, &args![this, ebp - 0x20]).u32();
        let (begin_owner, begin) = (e.mem.u32(begin), e.mem.u32(at(begin, 4)));
        erase_between(
            e,
            this,
            Ptr::new(ebp - 0x28),
            begin_owner,
            begin,
            end_owner,
            end,
        );
    });
}

// Typed from 0065f320
/// `clear()` of the second 6-byte vector (`thiscall`): its `erase(begin(), end())` (`0065f5a0`).
pub fn clear_b(e: &mut Engine, this: Ptr) {
    clear_with(e, this, |e, this, out, a, b, c, d| {
        typed_call!(
            super::FAMILY,
            0x0065_f5a0,
            erase_b(e, this, out, a, b, c, d)
        );
    });
}

// Typed from 0065f380
/// `_Buy(count)` of the 6-byte vector (`thiscall`; a byte): the three pointers cleared; false for
/// no count. Past `max_size()` (`0065f580`) the length error (`0065f640`, which throws in the
/// game); else `count` elements allocated (`0065f6c0`) into the first and last pointers and the end
/// set after them. True.
pub fn buy_six(e: &mut Engine, this: Ptr, count: u32) -> bool {
    let vector = this.addr();
    clear_pointers(e, vector);
    if count == 0 {
        return false;
    }
    if typed_call!(super::FAMILY, 0x0065_f580, max_size_six(e, this)) < count {
        typed_call!(super::FAMILY, 0x0065_f640, length_error(e));
    } else {
        let allocator = Ptr::new(at(vector, ALLOCATOR));
        let block = typed_call!(
            super::FAMILY,
            0x0065_f6c0,
            allocate_six(e, allocator, count)
        );
        e.mem.set_u32(at(vector, FIRST), block);
        e.mem.set_u32(at(vector, LAST), block);
        e.mem
            .set_u32(at(vector, END), count.wrapping_mul(6).wrapping_add(block));
    }
    true
}

// Typed from 0065f400
/// `_Destroy(first, last)` of the second 6-byte vector (`thiscall`, two words): the range
/// destructor (`0065f9a0`) with the range and the allocator.
pub fn destroy_b(e: &mut Engine, this: Ptr, first: u32, last: u32) {
    let allocator = at(this.addr(), ALLOCATOR);
    typed_call!(
        super::FAMILY,
        0x0065_f9a0,
        destroy_range_b(e, first, last, allocator)
    );
}

// Typed from 0065f4b0
/// `capacity()` of a byte vector (`thiscall`): 0 without storage, else end minus first.
pub fn capacity_bytes(e: &mut Engine, this: Ptr) -> u32 {
    capacity_of(e, this.addr(), 1)
}

// Typed from 0065f4f0
/// `clear()` of the first 6-byte vector (`thiscall`): its `erase(begin(), end())` (`0065f700`).
pub fn clear_a(e: &mut Engine, this: Ptr) {
    clear_with(e, this, |e, this, out, a, b, c, d| {
        typed_call!(
            super::FAMILY,
            0x0065_f700,
            erase_a(e, this, out, a, b, c, d)
        );
    });
}

// Typed from 0065f550
/// `end()` of a vector (`thiscall`, one word: the iterator it fills): the checked iterator's
/// constructor (`0065e000`) with the last pointer and the vector. Answers the iterator.
pub fn end_iterator(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let last = e.mem.u32(at(this.addr(), LAST));
    e.call(ITERATOR_CONSTRUCT, &args![out, last, this]);
    out
}

// Typed from 0065f580
/// `max_size()` of the 6-byte vector (`thiscall`): its allocator's (`0065f7c0` on +8).
pub fn max_size_six(e: &mut Engine, this: Ptr) -> u32 {
    let allocator = Ptr::new(at(this.addr(), ALLOCATOR));
    typed_call!(
        super::FAMILY,
        0x0065_f7c0,
        allocator_max_size_six(e, allocator)
    )
}

/// The shape of the range `erase(first, last)` (`0065f5a0`, `0065f700`), in the exe's frame of
/// 0x10 bytes (the last iterator at +0, the first at +8): both iterators made again (`0065ded0`);
/// when they differ (`0065dfd0`), the elements from `last` copied down to `first` (`copy`), the
/// ones past the new last destroyed (`destroy_tail`) and the last pointer moved. The result is the first
/// iterator; answers its address.
fn erase_with(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    first: [u32; 2],
    last: [u32; 2],
    copy: fn(&mut Engine, u32, u32, u32) -> u32,
    destroy_tail: fn(&mut Engine, Ptr, u32, u32),
) -> Ptr {
    let vector = this.addr();
    e.with_stack(0x10, |e, frame| {
        let (from, to) = (at(frame.addr(), 8), frame.addr());
        e.call(MAKE_ITERATOR, &args![this, from, first[0], first[1]]);
        e.call(MAKE_ITERATOR, &args![this, to, last[0], last[1]]);
        if e.call(ITERATORS_DIFFER, &args![from, to]).bool() {
            let old_last = e.mem.u32(at(vector, LAST));
            let (source, target) = (e.mem.u32(at(to, 4)), e.mem.u32(at(from, 4)));
            let new_last = copy(e, source, old_last, target);
            let old_last = e.mem.u32(at(vector, LAST));
            destroy_tail(e, this, new_last, old_last);
            e.mem.set_u32(at(vector, LAST), new_last);
        }
        let (owner, pointer) = (e.mem.u32(from), e.mem.u32(at(from, 4)));
        e.mem.set_u32(out.addr(), owner);
        e.mem.set_u32(at(out.addr(), 4), pointer);
    });
    out
}

// Typed from 0065f5a0
/// The range `erase(first, last)` of the second 6-byte vector (`thiscall`, five words: the result
/// iterator's address and the two iterators' two words each): the copy `0065f820`, the destroy
/// `0065f400`. Answers the result's address.
pub fn erase_b(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    first_owner: u32,
    first: u32,
    last_owner: u32,
    last: u32,
) -> Ptr {
    erase_with(
        e,
        this,
        out,
        [first_owner, first],
        [last_owner, last],
        |e, a, b, c| typed_call!(super::FAMILY, 0x0065_f820, copy_b(e, a, b, c)),
        |e, this, a, b| typed_call!(super::FAMILY, 0x0065_f400, destroy_b(e, this, a, b)),
    )
}

// Typed from 0065f640
/// `_Xlen()` of the vectors (no words), in the exe's frame of 0x50 bytes: the string
/// `vector<T> too long` at -0x50 (`0044a4c0`), a `std::length_error` from it at -0x34
/// (`0044a2e0`), thrown (`_CxxThrowException`, which does not come back in the game).
pub fn length_error(e: &mut Engine) {
    e.with_stack(0x50, |e, frame| {
        let ebp = at(frame.addr(), 0x50);
        let (message, error) = (ebp - 0x50, ebp - 0x34);
        e.call(STRING_FROM_C, &args![message, VECTOR_TOO_LONG]);
        e.call(LENGTH_ERROR_CONSTRUCT, &args![error, message]);
        e.call(CXX_THROW_EXCEPTION, &args![error, LENGTH_ERROR_THROW_INFO]);
    });
}

// Typed from 0065f6c0
/// The 6-byte allocator's `allocate(count)` (`thiscall`, one word; `this` is not read):
/// `_Allocate` (`0065f9e0`) with the count.
pub fn allocate_six(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_f9e0,
        allocate_six_elements(e, count, 0u32)
    )
}

// Typed from 0065f6e0
/// `max_size()` of the byte vector (`thiscall`): its allocator's (`0065f7f0` on +8).
pub fn max_size_bytes(e: &mut Engine, this: Ptr) -> u32 {
    let allocator = Ptr::new(at(this.addr(), ALLOCATOR));
    typed_call!(
        super::FAMILY,
        0x0065_f7f0,
        allocator_max_size_bytes(e, allocator)
    )
}

// Typed from 0065f700
/// The range `erase(first, last)` of the first 6-byte vector (`thiscall`, five words): the copy
/// `0065f8c0`, the destroy `0065f2b0`. Answers the result's address.
pub fn erase_a(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    first_owner: u32,
    first: u32,
    last_owner: u32,
    last: u32,
) -> Ptr {
    erase_with(
        e,
        this,
        out,
        [first_owner, first],
        [last_owner, last],
        |e, a, b, c| typed_call!(super::FAMILY, 0x0065_f8c0, copy_a(e, a, b, c)),
        |e, this, a, b| typed_call!(super::FAMILY, 0x0065_f2b0, destroy_a(e, this, a, b)),
    )
}

// Typed from 0065f7a0
/// The byte allocator's `allocate(count)` (`thiscall`, one word; `this` is not read): `_Allocate`
/// (`0065fa30`, by address) with the count.
pub fn allocate_bytes(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    e.call(ALLOCATE_BYTE_ELEMENTS, &args![count, 0u32]).u32()
}

// Typed from 0065f7c0
/// The 6-byte allocator's `max_size()` (`thiscall`): `0x2aaaaaaa`.
pub fn allocator_max_size_six(_e: &mut Engine, _this: Ptr) -> u32 {
    0x2aaa_aaaa
}

// Typed from 0065f7f0
/// The byte allocator's `max_size()` (`thiscall`): `0xffffffff`.
pub fn allocator_max_size_bytes(_e: &mut Engine, _this: Ptr) -> u32 {
    0xffff_ffff
}

/// A copy's next step (`cdecl`, six words: first, last, destination and three tag words).
type CopyStep = fn(&mut Engine, u32, u32, u32, u32, u32, u32) -> u32;

/// The checked library's `std::copy(first, last, destination)` (`0065f820`, `0065f8c0`), in the
/// exe's frame: the local word at +0 holds the category (+1), the tag (+2) and the range-checked
/// tag (+3, set to 0); the argument words follow at +4, +8 and +0xc. The pointer tag comes from
/// `0065e750` (its `this` and second word the destination word, its first the first word); the
/// category from `0065fd70` with the category byte's address; the unchecked last and first from
/// `0065fe40`; then `next` with them, the destination, the category, the tag and the checked tag.
fn checked_copy(e: &mut Engine, first: u32, last: u32, destination: u32, next: CopyStep) -> u32 {
    e.with_stack(0x10, |e, frame| {
        let local = frame.addr();
        let (category, tag, checked) = (local + 1, local + 2, local + 3);
        let (first_at, last_at, destination_at) = (local + 4, local + 8, local + 0xc);
        e.mem.set_u32(first_at, first);
        e.mem.set_u32(last_at, last);
        e.mem.set_u32(destination_at, destination);
        e.mem.set_u8(checked, 0);
        let pointer_tag = e
            .call(
                ITERATOR_TAG,
                &args![destination_at, first_at, destination_at],
            )
            .u8();
        e.mem.set_u8(tag, pointer_tag);
        let checked = u32::from(e.mem.u8(checked));
        let pointer_tag = u32::from(e.mem.u8(tag));
        let category_at = typed_call!(
            super::FAMILY,
            0x0065_fd70,
            first_word(e, category, first_at, destination_at)
        );
        let iterator_tag = u32::from(e.mem.u8(category_at));
        let destination = e.mem.u32(destination_at);
        let last = typed_call!(super::FAMILY, 0x0065_fe40, unwrap(e, last_at));
        let first = typed_call!(super::FAMILY, 0x0065_fe40, unwrap(e, first_at));
        next(
            e,
            first,
            last,
            destination,
            iterator_tag,
            pointer_tag,
            checked,
        )
    })
}

// Typed from 0065f820
/// `std::copy` of the second 6-byte vector (`cdecl`, three words): the checked copy's shape, then
/// the element copy `0065fd80`.
pub fn copy_b(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    checked_copy(e, first, last, destination, |e, a, b, c, d, f, g| {
        typed_call!(
            super::FAMILY,
            0x0065_fd80,
            copy_b_elements(e, a, b, c, d, f, g)
        )
    })
}

// Typed from 0065f890
/// `_Ucopy(first, last, destination)` of the first 6-byte vector (`thiscall`, three words): the
/// uninitialized copy `0065fde0` with the allocator.
pub fn ucopy_a(e: &mut Engine, this: Ptr, first: u32, last: u32, destination: u32) -> u32 {
    let allocator = at(this.addr(), ALLOCATOR);
    typed_call!(
        super::FAMILY,
        0x0065_fde0,
        uninitialized_copy_a(e, first, last, destination, allocator)
    )
}

// Typed from 0065f8c0
/// `std::copy` of the first 6-byte vector (`cdecl`, three words): the checked copy's shape, then
/// the byte move `0065fe60`.
pub fn copy_a(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    checked_copy(e, first, last, destination, |e, a, b, c, d, f, g| {
        typed_call!(super::FAMILY, 0x0065_fe60, move_a(e, a, b, c, d, f, g))
    })
}

// Typed from 0065f930
/// `_Ucopy(first, last, destination)` of the second 6-byte vector (`thiscall`, three words): the
/// uninitialized copy `0065fea0` with the allocator.
pub fn ucopy_b(e: &mut Engine, this: Ptr, first: u32, last: u32, destination: u32) -> u32 {
    let allocator = at(this.addr(), ALLOCATOR);
    typed_call!(
        super::FAMILY,
        0x0065_fea0,
        uninitialized_copy_b(e, first, last, destination, allocator)
    )
}

/// The range destructor's shape (`0065f960`, `0065f9a0`): the range in a frame of 8 bytes, the
/// iterator tag (`0065e750`, its `this` and first word the first word's address, its second the
/// last's), then `destroy_span` with the range, the allocator and the tag byte.
fn destroy_range_with(
    e: &mut Engine,
    first: u32,
    last: u32,
    allocator: u32,
    destroy_span: fn(&mut Engine, u32, u32, u32, u32),
) {
    e.with_stack(8, |e, frame| {
        let (first_at, last_at) = (frame.addr(), at(frame.addr(), 4));
        e.mem.set_u32(first_at, first);
        e.mem.set_u32(last_at, last);
        let tag = e
            .call(ITERATOR_TAG, &args![first_at, first_at, last_at])
            .u8();
        let last = e.mem.u32(last_at);
        let first = e.mem.u32(first_at);
        destroy_span(e, first, last, allocator, u32::from(tag));
    });
}

// Typed from 0065f960
/// `_Destroy_range` of the first 6-byte vector (`cdecl`, three words): its destroy is the empty
/// `0040fbe0`, called with the four words.
pub fn destroy_range_a(e: &mut Engine, first: u32, last: u32, allocator: u32) {
    destroy_range_with(
        e,
        first,
        last,
        allocator,
        |e, first, last, allocator, tag| {
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words first, last, allocator, tag);
        },
    );
}

// Typed from 0065f9a0
/// `_Destroy_range` of the second 6-byte vector (`cdecl`, three words): its destroy is `0065ff00`.
pub fn destroy_range_b(e: &mut Engine, first: u32, last: u32, allocator: u32) {
    destroy_range_with(
        e,
        first,
        last,
        allocator,
        |e, first, last, allocator, tag| {
            typed_call!(
                super::FAMILY,
                0x0065_ff00,
                destroy_each_b(e, first, last, allocator, tag)
            );
        },
    );
}

// Typed from 0065f9e0
/// `std::_Allocate` of 6-byte elements (`cdecl`, two words; the second is not read): past
/// `0xffffffff / count` below 6 elements a `std::bad_alloc` (12 bytes in a frame of its own,
/// message 0) is made and thrown (which does not come back in the game); then `operator new` of
/// `count * 6` bytes.
pub fn allocate_six_elements(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    if count != 0 && u32::MAX / count < 6 {
        e.with_stack(0xc, |e, exception| {
            let _: Ptr = typed_call!(
                crate::lockfree::FAMILY,
                0x0044_d6c0,
                crate::lockfree::library::bad_alloc_construct(e, exception, 0)
            );
            e.call(CXX_THROW_EXCEPTION, &args![exception, BAD_ALLOC_THROW_INFO]);
        });
    }
    e.call(OPERATOR_NEW, &args![count.wrapping_mul(6)]).u32()
}

// Typed from 0065fa80
/// The 0x1c-byte EGM morph's copy constructor (`thiscall`, one word: the source): the float scale
/// copied through the x87 stack, then the 6-byte vector at +4 copy-constructed (`0065fb10`).
/// Answers `this`.
pub fn copy_construct_morph(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let scale = x87_quiet_bits(e.mem.u32(source.addr()));
    e.mem.set_u32(this.addr(), scale);
    let (to, from) = (Ptr::new(at(this.addr(), 4)), Ptr::new(at(source.addr(), 4)));
    typed_call!(super::FAMILY, 0x0065_fb10, copy_construct_a(e, to, from));
    this
}

// Typed from 0065fab0
/// The 0x58-byte EGT morph's copy constructor (`thiscall`, one word: the source): the float at +0
/// copied through the x87 stack, the words at +4, +8 and +0xc copied, then the three byte vectors
/// from +0x10 copy-constructed by the CRT's iterator (`00ecaebb`, with `0065fc10` and the
/// destructor `0065f060`). Answers `this`.
pub fn copy_construct_texture_morph(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let (to, from) = (this.addr(), source.addr());
    let value = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, value);
    for offset in [4u32, 8, 0xc] {
        let word = e.mem.u32(at(from, offset));
        e.mem.set_u32(at(to, offset), word);
    }
    e.call(
        EH_VECTOR_COPY,
        &args![
            at(to, PLANES),
            at(from, PLANES),
            PLANE_SIZE,
            3u32,
            0x0065_fc10u32,
            BYTE_VECTOR_DESTRUCT
        ],
    );
    this
}

/// A vector's copy constructor's shape (`0065fb10`, `0065fc10`): the allocator copied into a word
/// of its own (`0065de30` on the word, which holds `this` first) and passed to the base's
/// constructor (`0065d3a0`); the size of `other` bought; when that succeeds, `copy` (`this`, the
/// two words of `other`'s `begin()` and `end()` from `0065fd10` and `0065fd40` in a frame of 0x10
/// bytes, `begin()` at +0 and `end()` at +8, and the first pointer) fills the storage and its
/// answer becomes the last pointer. Answers `this`.
fn copy_construct_with(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    size_of_other: fn(&mut Engine, Ptr) -> u32,
    buy: fn(&mut Engine, Ptr, u32) -> bool,
    copy: fn(&mut Engine, Ptr, u32, u32, u32, u32, u32) -> u32,
) -> Ptr {
    let vector = this.addr();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), vector);
        e.call(ALLOCATOR_COPY, &args![slot, at(other.addr(), ALLOCATOR)]);
        let word = e.mem.u32(slot.addr());
        e.call(VECTOR_BASE_CONSTRUCT, &args![vector, word]);
    });
    let count = size_of_other(e, other);
    if buy(e, this, count) {
        e.with_stack(0x10, |e, iterators| {
            let end_at = Ptr::new(at(iterators.addr(), 8));
            let end = typed_call!(super::FAMILY, 0x0065_fd40, end_a(e, other, end_at)).addr();
            let begin =
                typed_call!(super::FAMILY, 0x0065_fd10, begin_a(e, other, iterators)).addr();
            let first = e.mem.u32(at(vector, FIRST));
            let (begin_owner, begin) = (e.mem.u32(begin), e.mem.u32(at(begin, 4)));
            let (end_owner, end) = (e.mem.u32(end), e.mem.u32(at(end, 4)));
            let last = copy(e, this, begin_owner, begin, end_owner, end, first);
            e.mem.set_u32(at(vector, LAST), last);
        });
    }
    this
}

// Typed from 0065fb10
/// The first 6-byte vector's copy constructor (`thiscall`, one word: the other): its size
/// (`00657bc0`), `_Buy` (`0065f380`) and the checked uninitialized copy `0065ff30`. Answers `this`.
pub fn copy_construct_a(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    copy_construct_with(
        e,
        this,
        other,
        |e, other| typed_call!(super::FAMILY, 0x0065_7bc0, size_six(e, other)) as u32,
        |e, this, count| typed_call!(super::FAMILY, 0x0065_f380, buy_six(e, this, count)),
        |e, this, a, b, c, d, f| {
            typed_call!(
                super::FAMILY,
                0x0065_ff30,
                ucopy_checked_a(e, this, a, b, c, d, f)
            )
        },
    )
}

// Typed from 0065fc10
/// The byte vector's copy constructor (`thiscall`, one word: the other): its size (`0065cc50`),
/// the reserve `00657ee0` and the checked uninitialized copy `0065ff60`. Answers `this`.
pub fn copy_construct_bytes(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    copy_construct_with(
        e,
        this,
        other,
        |e, other| e.call(BYTE_VECTOR_SIZE, &args![other]).u32(),
        |e, this, count| {
            typed_call!(super::FAMILY, 0x0065_7ee0, reserve_bytes(e, this, count)) != 0
        },
        |e, this, a, b, c, d, f| {
            typed_call!(
                super::FAMILY,
                0x0065_ff60,
                ucopy_checked_bytes(e, this, a, b, c, d, f)
            )
        },
    )
}

// Typed from 0065fd10
/// `begin()` of the 6-byte vector (`thiscall`, one word: the iterator it fills): the checked
/// iterator's constructor (`0065da80`) with the first pointer and the vector. Answers the iterator.
pub fn begin_a(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let first = e.mem.u32(at(this.addr(), FIRST));
    e.call(ITERATOR_CONSTRUCT_A, &args![out, first, this]);
    out
}

// Typed from 0065fd40
/// `end()` of the 6-byte vector (`thiscall`, one word: the iterator it fills): the checked
/// iterator's constructor (`0065da80`) with the last pointer and the vector. Answers the iterator.
pub fn end_a(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let last = e.mem.u32(at(this.addr(), LAST));
    e.call(ITERATOR_CONSTRUCT_A, &args![out, last, this]);
    out
}

// Typed from 0065fd70
/// The iterator category (`cdecl`; its callers push three words): its first word.
pub fn first_word(_e: &mut Engine, first: u32, _second: u32, _third: u32) -> u32 {
    first
}

// Typed from 0065fd80
/// The second 6-byte vector's element copy (`cdecl`, six words: first, last, destination and
/// three tags it does not read): the destination's unchecked pointer (`0065fe40` on a word of a
/// frame of 8 bytes) and the copy loop `00660030`, with the frame's other byte (never set: the
/// exe's frame byte is whatever was there; it is not read). Answers `destination` plus the whole
/// elements from `first` to `last` (signed).
pub fn copy_b_elements(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_0: u32,
    _tag_1: u32,
    _tag_2: u32,
) -> u32 {
    let end = elements(last.wrapping_sub(first), 6)
        .wrapping_mul(6)
        .wrapping_add(destination);
    e.with_stack(8, |e, frame| {
        let (destination_at, unset_tag) = (frame.addr(), at(frame.addr(), 4));
        e.mem.set_u32(destination_at, destination);
        let unset = u32::from(e.mem.u8(unset_tag));
        let target = typed_call!(super::FAMILY, 0x0065_fe40, unwrap(e, destination_at));
        typed_call!(
            super::FAMILY,
            0x0066_0030,
            copy_six_elements(e, first, last, target, unset, 0u32, 0u32)
        );
    });
    end
}

/// The checked uninitialized copy's shape (`0065fde0`, `0065fea0`, `0065ff90`, `0065ffe0`; `cdecl`,
/// four words), in the exe's frame: the local word below `EBP`, the argument words from `EBP + 8`.
/// The byte at `EBP-1` is set to 0; the iterator tag (`0065e750`, its `this` the destination
/// word, its words the first and destination words' addresses, or with `one_push` the destination
/// word's and the frame's local) is kept at `EBP-2`; the unchecked last and first (`0065fe40`),
/// then `next` with them, the destination, the allocator, the tag and the zero byte.
fn checked_forward(e: &mut Engine, words: [u32; 4], one_push: bool, next: CopyStep) -> u32 {
    e.with_stack(0x1c, |e, frame| {
        let ebp = at(frame.addr(), 4);
        let (first_at, last_at, destination_at, allocator_at) =
            (ebp + 8, ebp + 0xc, ebp + 0x10, ebp + 0x14);
        for (offset, word) in (0u32..).step_by(4).zip(words) {
            e.mem.set_u32(first_at + offset, word);
        }
        e.mem.set_u8(ebp - 1, 0);
        let tag = if one_push {
            let local = e.mem.u32(ebp - 4);
            e.call(ITERATOR_TAG, &args![destination_at, destination_at, local])
        } else {
            e.call(
                ITERATOR_TAG,
                &args![destination_at, first_at, destination_at],
            )
        }
        .u8();
        e.mem.set_u8(ebp - 2, tag);
        let zero = u32::from(e.mem.u8(ebp - 1));
        let tag = u32::from(e.mem.u8(ebp - 2));
        let allocator = e.mem.u32(allocator_at);
        let destination = e.mem.u32(destination_at);
        let last = typed_call!(super::FAMILY, 0x0065_fe40, unwrap(e, last_at));
        let first = typed_call!(super::FAMILY, 0x0065_fe40, unwrap(e, first_at));
        next(e, first, last, destination, allocator, tag, zero)
    })
}

// Typed from 0065fde0
/// `_Uninitialized_copy` of the first 6-byte vector (`cdecl`, four words: first, last,
/// destination, allocator): the checked shape, then the element construction `00660070`.
pub fn uninitialized_copy_a(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    let words = [first, last, destination, allocator];
    checked_forward(e, words, false, |e, a, b, c, d, f, g| {
        typed_call!(
            super::FAMILY,
            0x0066_0070,
            construct_six_elements(e, a, b, c, d, f, g)
        )
    })
}

// Typed from 0065fe40
/// A checked iterator's unchecked pointer (`cdecl`, one word: the iterator's address): `0043b1d0`
/// with the address and the byte the exe's frame left (`0043b1d0` reads only its first word; 0
/// here).
pub fn unwrap(e: &mut Engine, iterator: u32) -> u32 {
    e.call(UNWRAP, &args![iterator, 0u32]).u32()
}

// Typed from 0065fe60
/// The first 6-byte vector's plain-data copy (`cdecl`, six words; it reads the first three):
/// `memmove_s` of the `last - first` bytes when that is above 0 (signed). Answers `destination`
/// plus them.
pub fn move_a(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_0: u32,
    _tag_1: u32,
    _tag_2: u32,
) -> u32 {
    let bytes = last.wrapping_sub(first);
    if (bytes as i32) > 0 {
        e.call(MEMMOVE_S, &args![destination, bytes, first, bytes]);
    }
    destination.wrapping_add(bytes)
}

// Typed from 0065fea0
/// The plain-data copy of the second 6-byte vector (`cdecl`, four words): the checked shape, then
/// the byte move `00660270`.
pub fn uninitialized_copy_b(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    let words = [first, last, destination, allocator];
    checked_forward(e, words, false, |e, a, b, c, d, f, g| {
        typed_call!(super::FAMILY, 0x0066_0270, move_bytes(e, a, b, c, d, f, g))
    })
}

// Typed from 0065ff00
/// The second 6-byte vector's range destructor (`cdecl`; its caller pushes four words, it reads
/// three): the allocator's `destroy` (`0065e9a0`) on each element from `first` to `last`.
pub fn destroy_each_b(e: &mut Engine, first: u32, last: u32, allocator: u32, _tag: u32) {
    let mut element = first;
    while element != last {
        e.call(DESTROY_SIX, &args![allocator, element]);
        element = element.wrapping_add(6);
    }
}

// Typed from 0065ff30
/// `_Ucopy` with checked iterators of the first 6-byte vector (`thiscall`, five words: the two
/// iterators' two words each and the destination): `00660130` with them and the allocator.
pub fn ucopy_checked_a(
    e: &mut Engine,
    this: Ptr,
    first_owner: u32,
    first: u32,
    last_owner: u32,
    last: u32,
    destination: u32,
) -> u32 {
    let allocator = at(this.addr(), ALLOCATOR);
    typed_call!(
        super::FAMILY,
        0x0066_0130,
        checked_uninitialized_copy_a(
            e,
            first_owner,
            first,
            last_owner,
            last,
            destination,
            allocator
        )
    )
}

// Typed from 0065ff60
/// `_Ucopy` with checked iterators of the byte vector (`thiscall`, five words): `00660190` with
/// them and the allocator.
pub fn ucopy_checked_bytes(
    e: &mut Engine,
    this: Ptr,
    first_owner: u32,
    first: u32,
    last_owner: u32,
    last: u32,
    destination: u32,
) -> u32 {
    let allocator = at(this.addr(), ALLOCATOR);
    typed_call!(
        super::FAMILY,
        0x0066_0190,
        checked_uninitialized_copy_bytes(
            e,
            first_owner,
            first,
            last_owner,
            last,
            destination,
            allocator
        )
    )
}

// Typed from 0065ff90
/// A checked uninitialized copy of the 0x1c-byte morphs (`cdecl`, four words): the checked shape
/// with one push, then `00660210`.
pub fn uninitialized_copy_morphs(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    let words = [first, last, destination, allocator];
    checked_forward(e, words, true, |e, a, b, c, d, f, g| {
        typed_call!(
            super::FAMILY,
            0x0066_0210,
            forward_morphs(e, a, b, c, d, f, g)
        )
    })
}

// Typed from 0065ffe0
/// A checked uninitialized copy of the 0x58-byte morphs (`cdecl`, four words): the checked shape
/// with one push, then `00660230`.
pub fn uninitialized_copy_texture_morphs(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    let words = [first, last, destination, allocator];
    checked_forward(e, words, true, |e, a, b, c, d, f, g| {
        typed_call!(
            super::FAMILY,
            0x0066_0230,
            forward_texture_morphs(e, a, b, c, d, f, g)
        )
    })
}

// Typed from 00660030
/// The 6-byte element copy loop (`cdecl`, six words; the tags are not read): each element's word
/// and 16-bit value from `first` up to `last` copied to `destination` on. Answers the
/// destination's end.
pub fn copy_six_elements(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_0: u32,
    _tag_1: u32,
    _tag_2: u32,
) -> u32 {
    let (mut source, mut target) = (first, destination);
    while source != last {
        copy_six(e, source, target);
        target = target.wrapping_add(6);
        source = source.wrapping_add(6);
    }
    target
}

/// One 6-byte element (a word and a 16-bit value) from `source` to `target`.
fn copy_six(e: &mut Engine, source: u32, target: u32) {
    let word = e.mem.u32(source);
    e.mem.set_u32(target, word);
    let half = e.mem.u16(at(source, 4));
    e.mem.set_u16(at(target, 4), half);
}

/// The element loop of `_Uninitialized_copy` (`00660070`, `00660510`, `006605d0`): `copy_construct_one`
/// (the allocator, the place, the source) for each element of `element` bytes. Answers the
/// destination's end.
fn construct_each(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
    element: u32,
    copy_construct_one: fn(&mut Engine, u32, u32, u32),
) -> u32 {
    let (mut source, mut target) = (first, destination);
    while source != last {
        copy_construct_one(e, allocator, target, source);
        target = target.wrapping_add(element);
        source = source.wrapping_add(element);
    }
    target
}

// Typed from 00660070
/// `_Uninitialized_copy` of 6-byte elements (`cdecl`, six words; the tags are not read): the
/// allocator's `construct` (`006601f0`) for each.
pub fn construct_six_elements(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
    _tag_0: u32,
    _tag_1: u32,
) -> u32 {
    construct_each(e, first, last, destination, allocator, 6, |e, a, p, v| {
        typed_call!(
            super::FAMILY,
            0x0066_01f0,
            construct_six(e, Ptr::new(a), p, v)
        );
    })
}

/// The checked uninitialized copy with checked iterators (`00660130`, `00660190`; `cdecl`, six
/// words: the two iterators' two words each, the destination and the allocator), in the exe's
/// frame: the local word at +0 holds the tag (+2) and the range-checked tag (+3, set to 0), the
/// argument words follow from +4. The tag from `0065e750` (its `this` and second word the
/// destination word, its first the first iterator); the unchecked last and first (`00660250`);
/// then `next` with them, the destination, the allocator, the tag and the checked tag.
fn checked_record_copy(e: &mut Engine, words: [u32; 6], next: CopyStep) -> u32 {
    e.with_stack(0x1c, |e, frame| {
        let local = frame.addr();
        let (tag, checked) = (local + 2, local + 3);
        let (first_at, last_at) = (local + 4, local + 0xc);
        let (destination_at, allocator_at) = (local + 0x14, local + 0x18);
        for (offset, word) in (0u32..).step_by(4).zip(words) {
            e.mem.set_u32(first_at + offset, word);
        }
        e.mem.set_u8(checked, 0);
        let pointer_tag = e
            .call(
                ITERATOR_TAG,
                &args![destination_at, first_at, destination_at],
            )
            .u8();
        e.mem.set_u8(tag, pointer_tag);
        let checked = u32::from(e.mem.u8(checked));
        let pointer_tag = u32::from(e.mem.u8(tag));
        let allocator = e.mem.u32(allocator_at);
        let destination = e.mem.u32(destination_at);
        let last = typed_call!(super::FAMILY, 0x0066_0250, unwrap_checked(e, last_at));
        let first = typed_call!(super::FAMILY, 0x0066_0250, unwrap_checked(e, first_at));
        next(e, first, last, destination, allocator, pointer_tag, checked)
    })
}

// Typed from 00660130
/// The checked uninitialized copy of the first 6-byte vector (`cdecl`, six words): the checked
/// shape, then the element construction `00660070`.
pub fn checked_uninitialized_copy_a(
    e: &mut Engine,
    first_owner: u32,
    first: u32,
    last_owner: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    let words = [first_owner, first, last_owner, last, destination, allocator];
    checked_record_copy(e, words, |e, a, b, c, d, f, g| {
        typed_call!(
            super::FAMILY,
            0x0066_0070,
            construct_six_elements(e, a, b, c, d, f, g)
        )
    })
}

// Typed from 00660190
/// The checked uninitialized copy of the byte vector (`cdecl`, six words): the checked shape, then
/// the byte move `00660270`.
pub fn checked_uninitialized_copy_bytes(
    e: &mut Engine,
    first_owner: u32,
    first: u32,
    last_owner: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    let words = [first_owner, first, last_owner, last, destination, allocator];
    checked_record_copy(e, words, |e, a, b, c, d, f, g| {
        typed_call!(super::FAMILY, 0x0066_0270, move_bytes(e, a, b, c, d, f, g))
    })
}

// Typed from 006601f0
/// The 6-byte allocator's `construct(place, value)` (`thiscall`, two words; `this` is not read):
/// `_Construct` (`006602b0`).
pub fn construct_six(e: &mut Engine, _this: Ptr, place: u32, value: u32) {
    typed_call!(
        super::FAMILY,
        0x0066_02b0,
        construct_six_at(e, place, value)
    );
}

// Typed from 00660210
/// A forward of the 0x1c-byte morphs' copy (`cdecl`, six words; the last two are not read):
/// `00660340` with the first four.
pub fn forward_morphs(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
    _tag_0: u32,
    _tag_1: u32,
) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0066_0340,
        uninitialized_copy_morph_records(e, first, last, destination, allocator)
    )
}

// Typed from 00660230
/// A forward of the 0x58-byte morphs' copy (`cdecl`, six words; the last two are not read):
/// `006603a0` with the first four.
pub fn forward_texture_morphs(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
    _tag_0: u32,
    _tag_1: u32,
) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0066_03a0,
        uninitialized_copy_texture_morph_records(e, first, last, destination, allocator)
    )
}

// Typed from 00660250
/// A checked iterator's pointer (`cdecl`, one word: the iterator's address): `00660400` with the
/// address and the byte the exe's frame left (not read; 0 here).
pub fn unwrap_checked(e: &mut Engine, iterator: u32) -> u32 {
    typed_call!(super::FAMILY, 0x0066_0400, iterator_word(e, iterator, 0u32))
}

// Typed from 00660270
/// The byte vector's plain-data copy (`cdecl`, six words; it reads the first three): `memmove_s`
/// of the `last - first` bytes when that is not 0. Answers `destination` plus them.
pub fn move_bytes(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_0: u32,
    _tag_1: u32,
    _tag_2: u32,
) -> u32 {
    let bytes = last.wrapping_sub(first);
    if bytes != 0 {
        e.call(MEMMOVE_S, &args![destination, bytes, first, bytes]);
    }
    destination.wrapping_add(bytes)
}

// Typed from 006602b0
/// `_Construct(place, value)` of a 6-byte element (`cdecl`, two words): placement `operator new`
/// of 6 at the place; when that answers a place, the element copied there. Answers the place.
pub fn construct_six_at(e: &mut Engine, place: u32, value: u32) -> u32 {
    let target = e.call(PLACEMENT_NEW, &args![6u32, place]).u32();
    if target != 0 {
        copy_six(e, value, target);
    }
    target
}

// Typed from 00660300
/// The 0x1c-byte morph allocator's `construct(place, value)` (`thiscall`, two words; `this` is not
/// read): `00660410`.
pub fn construct_morph(e: &mut Engine, _this: Ptr, place: u32, value: u32) {
    typed_call!(
        super::FAMILY,
        0x0066_0410,
        construct_morph_at(e, place, value)
    );
}

// Typed from 00660320
/// The 0x58-byte morph allocator's `construct(place, value)` (`thiscall`, two words; `this` is not
/// read): `00660490`.
pub fn construct_texture_morph(e: &mut Engine, _this: Ptr, place: u32, value: u32) {
    typed_call!(
        super::FAMILY,
        0x0066_0490,
        construct_texture_morph_at(e, place, value)
    );
}

// Typed from 00660340
/// `_Uninitialized_copy` of the 0x1c-byte morphs (`cdecl`, four words): the checked shape, then
/// the construction `00660510`.
pub fn uninitialized_copy_morph_records(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    let words = [first, last, destination, allocator];
    checked_forward(e, words, false, |e, a, b, c, d, f, g| {
        typed_call!(
            super::FAMILY,
            0x0066_0510,
            construct_morphs(e, a, b, c, d, f, g)
        )
    })
}

// Typed from 006603a0
/// `_Uninitialized_copy` of the 0x58-byte morphs (`cdecl`, four words): the checked shape, then
/// the construction `006605d0`.
pub fn uninitialized_copy_texture_morph_records(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    let words = [first, last, destination, allocator];
    checked_forward(e, words, false, |e, a, b, c, d, f, g| {
        typed_call!(
            super::FAMILY,
            0x0066_05d0,
            construct_texture_morphs(e, a, b, c, d, f, g)
        )
    })
}

// Typed from 00660400
/// The word a checked iterator points at (`cdecl`, two words; it reads the first): the word at
/// +4 (`00726070`).
pub fn iterator_word(e: &mut Engine, iterator: u32, _unread: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, iterator))
}

// Typed from 00660410
/// `_Construct(place, value)` of a 0x1c-byte morph (`cdecl`, two words): placement `operator new`
/// of 0x1c at the place, then the copy constructor (`0065fa80`) there. Answers the morph, 0
/// without a place.
pub fn construct_morph_at(e: &mut Engine, place: u32, value: u32) -> u32 {
    let target = e.call(PLACEMENT_NEW, &args![0x1cu32, place]).u32();
    if target == 0 {
        return 0;
    }
    let (to, from) = (Ptr::new(target), Ptr::new(value));
    typed_call!(
        super::FAMILY,
        0x0065_fa80,
        copy_construct_morph(e, to, from)
    )
    .addr()
}

// Typed from 00660490
/// `_Construct(place, value)` of a 0x58-byte morph (`cdecl`, two words): placement `operator new`
/// of 0x58 at the place, then the copy constructor (`0065fab0`) there. Answers the morph, 0
/// without a place.
pub fn construct_texture_morph_at(e: &mut Engine, place: u32, value: u32) -> u32 {
    let target = e.call(PLACEMENT_NEW, &args![0x58u32, place]).u32();
    if target == 0 {
        return 0;
    }
    let (to, from) = (Ptr::new(target), Ptr::new(value));
    typed_call!(
        super::FAMILY,
        0x0065_fab0,
        copy_construct_texture_morph(e, to, from)
    )
    .addr()
}

// Typed from 00660510
/// `_Uninitialized_copy` of 0x1c-byte morphs (`cdecl`, six words; the tags are not read): the
/// allocator's `construct` (`00660300`) for each.
pub fn construct_morphs(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
    _tag_0: u32,
    _tag_1: u32,
) -> u32 {
    construct_each(
        e,
        first,
        last,
        destination,
        allocator,
        0x1c,
        |e, a, p, v| {
            typed_call!(
                super::FAMILY,
                0x0066_0300,
                construct_morph(e, Ptr::new(a), p, v)
            );
        },
    )
}

// Typed from 006605d0
/// `_Uninitialized_copy` of 0x58-byte morphs (`cdecl`, six words; the tags are not read): the
/// allocator's `construct` (`00660320`) for each.
pub fn construct_texture_morphs(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
    _tag_0: u32,
    _tag_1: u32,
) -> u32 {
    construct_each(
        e,
        first,
        last,
        destination,
        allocator,
        0x58,
        |e, a, p, v| {
            typed_call!(
                super::FAMILY,
                0x0066_0320,
                construct_texture_morph(e, Ptr::new(a), p, v)
            );
        },
    )
}

// ---- The manager's and the model's vector members ---------------------------------------------

// Typed from 00657bc0
/// The 6-byte vector's element count (`thiscall`): last minus first over 6 (signed).
pub fn size_six(e: &mut Engine, this: Ptr) -> i32 {
    size_of(e, this.addr(), 6) as i32
}

// Typed from 00657c00
/// The 0x1c-byte morph vector's element count (`thiscall`): last minus first over 0x1c (signed).
pub fn size_morphs(e: &mut Engine, this: Ptr) -> i32 {
    size_of(e, this.addr(), 0x1c) as i32
}

// Typed from 00657c20
/// The address of the 0x1c-byte morph `index` (`thiscall`, one word); an index not below the count
/// (`00657c00`, unsigned) first calls `_invalid_parameter_noinfo`.
pub fn morph_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    if index >= typed_call!(super::FAMILY, 0x0065_7c00, size_morphs(e, this)) as u32 {
        e.call(INVALID_PARAMETER, &[]);
    }
    index
        .wrapping_mul(0x1c)
        .wrapping_add(e.mem.u32(at(this.addr(), FIRST)))
}

// Typed from 00657ee0
/// The byte vector's reserve (`thiscall`, one word: the count; a byte): the three pointers
/// cleared; 0 for no count. Past `max_size()` (`0065f6e0`) the length error (`0065f640`); else
/// `count` bytes allocated (`0065f7a0` on the allocator) into the first and last pointers and the
/// end set after them. 1.
pub fn reserve_bytes(e: &mut Engine, this: Ptr, count: u32) -> u8 {
    let vector = this.addr();
    clear_pointers(e, vector);
    if count == 0 {
        return 0;
    }
    let max_size = typed_call!(super::FAMILY, 0x0065_f6e0, max_size_bytes(e, this));
    if max_size < count {
        typed_call!(super::FAMILY, 0x0065_f640, length_error(e));
    } else {
        let allocator = Ptr::new(at(vector, ALLOCATOR));
        let block = typed_call!(
            super::FAMILY,
            0x0065_f7a0,
            allocate_bytes(e, allocator, count)
        );
        e.mem.set_u32(at(vector, FIRST), block);
        e.mem.set_u32(at(vector, LAST), block);
        e.mem.set_u32(at(vector, END), count.wrapping_add(block));
    }
    1
}

// Typed from 0065f240
/// `std::vector<unsigned long>::_Tidy` (`thiscall`; also the tidy of vectors of other 4-byte
/// elements that forms and SpeedTree hold): with storage, its range destroyed (`0065f2b0`) and the
/// storage handed to the allocator's `deallocate` with its element count (end minus first, `SAR
/// 2`); then the three pointers cleared.
pub fn tidy_words(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    if e.mem.u32(at(vector, FIRST)) != 0 {
        let first = e.mem.u32(at(vector, FIRST));
        let last = e.mem.u32(at(vector, LAST));
        typed_call!(super::FAMILY, 0x0065_f2b0, destroy_a(e, this, first, last));
        let first = e.mem.u32(at(vector, FIRST));
        let count = ((e.mem.u32(at(vector, END)).wrapping_sub(first) as i32) >> 2) as u32;
        e.call(DEALLOCATE, &args![at(vector, ALLOCATOR), first, count]);
    }
    clear_pointers(e, vector);
}

// ---- The EGM and EGT readers' vectors ---------------------------------------------------------

/// A value of `N` words passed by value (an EGM or EGT morph), in memory order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByValue<const N: usize>(pub [u32; N]);

impl<const N: usize> Arg for ByValue<N> {
    const WORDS: usize = N;
    fn take(words: &[u32], i: &mut usize) -> Self {
        ByValue(core::array::from_fn(|_| u32::take(words, i)))
    }
    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.0);
    }
}

/// The words of a by-value argument in a frame of their own (its argument slot) for `body`.
fn with_value_slot<R>(
    e: &mut Engine,
    words: &[u32],
    body: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    let bytes = u32::try_from(4 * words.len()).expect("a by-value argument of a few words");
    e.with_stack(bytes, |e, slot| {
        for (offset, word) in (0u32..).step_by(4).zip(words) {
            e.mem.set_u32(at(slot.addr(), offset), *word);
        }
        body(e, slot.addr())
    })
}

/// The checked iterator the code makes for `pointer` in the vector: `_invalid_parameter_noinfo`
/// unless the vector is not null and `first <= pointer <= last`. Answers the proxy word.
fn checked_iterator(e: &mut Engine, vector: u32, pointer: u32) -> u32 {
    let ok = vector != 0
        && e.mem.u32(at(vector, FIRST)) <= pointer
        && pointer <= e.mem.u32(at(vector, LAST));
    if !ok {
        e.call(INVALID_PARAMETER, &[]);
    }
    e.mem.u32(at(vector, PROXY))
}

/// The parts of a `resize(count, value)` that differ: the element size, `_Insert_n` (the vector,
/// the iterator's proxy and pointer, the count, the value's address), the iterator's `+=` and the
/// range `erase` (the vector, the result, both iterators' two words).
struct Resize {
    size: u32,
    insert: fn(&mut Engine, Ptr, u32, u32, u32, u32),
    advance: fn(&mut Engine, Ptr, u32),
    erase: fn(&mut Engine, Ptr, Ptr, u32, u32, u32, u32),
}

/// `resize(count, value)` over the value at `value`: grows by `_Insert_n` of the missing elements
/// at the end, or shrinks by erasing from `begin() + count` (an iterator in a frame of 0x10 bytes
/// at +0, the result at +8) to the end.
fn resize_with(e: &mut Engine, this: Ptr, count: u32, value: u32, shape: &Resize) {
    let vector = this.addr();
    if size_of(e, vector, shape.size) < count {
        let last = e.mem.u32(at(vector, LAST));
        let proxy = checked_iterator(e, vector, last);
        let missing = count.wrapping_sub(size_of(e, vector, shape.size));
        (shape.insert)(e, this, proxy, last, missing, value);
        return;
    }
    if count >= size_of(e, vector, shape.size) {
        return;
    }
    let last = e.mem.u32(at(vector, LAST));
    let end_proxy = checked_iterator(e, vector, last);
    let first = e.mem.u32(at(vector, FIRST));
    let begin_proxy = checked_iterator(e, vector, first);
    e.with_stack(0x10, |e, frame| {
        let (iterator, result) = (frame.addr(), at(frame.addr(), 8));
        e.mem.set_u32(iterator, begin_proxy);
        e.mem.set_u32(at(iterator, 4), first);
        (shape.advance)(e, Ptr::new(iterator), count);
        let (owner, pointer) = (e.mem.u32(iterator), e.mem.u32(at(iterator, 4)));
        (shape.erase)(e, this, Ptr::new(result), owner, pointer, end_proxy, last);
    });
}

/// The resize of the 0x1c-byte morphs.
const RESIZE_MORPHS: Resize = Resize {
    size: 0x1c,
    insert: |e, this, proxy, place, count, value| {
        typed_call!(
            super::FAMILY,
            0x00ab_1800,
            insert_morphs(e, this, proxy, place, count, value)
        );
    },
    advance: |e, iterator, count| {
        e.call(ADVANCE_1C, &args![iterator, count]);
    },
    erase: |e, this, result, a, b, c, d| {
        e.call(ERASE_1C, &args![this, result, a, b, c, d]);
    },
};

/// `00ab0d50`'s body over the morph value in its argument slot at `slot`: the resize, then the
/// value's 6-byte vector destroyed (`0065f430`, its proxy freed by the memory manager).
fn resize_morphs_from_slot(e: &mut Engine, this: Ptr, count: u32, slot: u32) {
    resize_with(e, this, count, slot, &RESIZE_MORPHS);
    typed_call!(super::FAMILY, 0x0065_f430, tidy(e, Ptr::new(at(slot, 4))));
    let proxy = e.mem.u32(at(slot, 4));
    e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, proxy]);
}

// Typed from 00ab0a30
/// The EGM morph vector's `resize(count)` (`thiscall`, one word): the default morph built in a
/// frame of 0x1c bytes (its float left as the frame had it, its 6-byte vector constructed by
/// `00ab0a80`) and handed by value to the resize (`00ab0d50`'s body, in place).
pub fn resize_morphs(e: &mut Engine, this: Ptr, count: u32) {
    e.with_stack(0x1c, |e, slot| {
        let slot = slot.addr();
        let elements_at = Ptr::new(at(slot, 4));
        typed_call!(
            super::FAMILY,
            0x00ab_0a80,
            construct_six_vector(e, elements_at)
        );
        resize_morphs_from_slot(e, this, count, slot);
    });
}

/// A vector's default constructor's shape (`00ab0a80`, `00ab2e70`): its container proxy (one,
/// `0044d670(1, 0)`, pointing back at the vector; 0 when the allocation fails) at +0, then `buy`
/// of 0 elements.
fn construct_with_proxy(e: &mut Engine, this: Ptr, buy: fn(&mut Engine, Ptr)) -> Ptr {
    let proxy = typed_call!(crate::lockfree::FAMILY, 0x0044_d670, crate::lockfree::library::allocate_words(e, 1); words 1u32, 0u32);
    if proxy != 0 {
        e.mem.set_u32(proxy, this.addr());
    }
    e.mem.set_u32(this.addr(), proxy);
    buy(e, this);
    this
}

// Typed from 00ab0a80
/// The 6-byte vector's default constructor (`thiscall`): its proxy, then `_Buy(0)` (`0065f380`),
/// which only clears the pointers. Answers `this`.
pub fn construct_six_vector(e: &mut Engine, this: Ptr) -> Ptr {
    construct_with_proxy(e, this, |e, this| {
        typed_call!(super::FAMILY, 0x0065_f380, buy_six(e, this, 0u32));
    })
}

// Typed from 00ab0b60
/// The 6-byte vector's `resize(count, value)` (`thiscall`, three words: the count and the value's
/// two words, in an argument slot of 8 bytes): grows with `00ab0fd0`, or shrinks with the `+=`
/// `00ab2150` and the erase `0065f5a0`.
pub fn resize_six(e: &mut Engine, this: Ptr, count: u32, value_0: u32, value_1: u32) {
    let shape = Resize {
        size: 6,
        insert: |e, this, proxy, place, count, value| {
            typed_call!(
                super::FAMILY,
                0x00ab_0fd0,
                insert_six(e, this, proxy, place, count, value)
            );
        },
        advance: |e, iterator, count| {
            typed_call!(super::FAMILY, 0x00ab_2150, advance_six(e, iterator, count));
        },
        erase: |e, this, result, a, b, c, d| {
            typed_call!(
                super::FAMILY,
                0x0065_f5a0,
                erase_b(e, this, result, a, b, c, d)
            );
        },
    };
    with_value_slot(e, &[value_0, value_1], |e, slot| {
        resize_with(e, this, count, slot, &shape);
    });
}

// Typed from 00ab0d50
/// The EGM morph vector's `resize(count, value)` (`thiscall`, eight words: the count and the morph
/// by value, a float and a 6-byte vector): grows with `00ab1800`, or shrinks with `00ad35e0` and
/// the erase `0065d740`; then the value's vector is destroyed (`0065f430`, its proxy freed).
pub fn resize_morphs_by_value(e: &mut Engine, this: Ptr, count: u32, value: ByValue<7>) {
    with_value_slot(e, &value.0, |e, slot| {
        resize_morphs_from_slot(e, this, count, slot);
    });
}

/// The parts of the `_Insert_n` reallocation that differ: the element size and maximum, the
/// allocation (the count), the copies before and after the place (first, last, destination,
/// allocator), the fill (destination, count, value, allocator) and the old elements' destructor.
struct Reallocate {
    size: u32,
    maximum: u32,
    allocate: fn(&mut Engine, u32) -> u32,
    copy_before: fn(&mut Engine, u32, u32, u32, u32) -> u32,
    fill: fn(&mut Engine, u32, u32, u32, u32),
    copy_after: fn(&mut Engine, u32, u32, u32, u32) -> u32,
    destroy: Option<fn(&mut Engine, u32)>,
}

/// The capacity `_Insert_n` grows to: half as much again (none when that passes the maximum), at
/// least `needed`.
fn grown_capacity(capacity: u32, maximum: u32, needed: u32) -> u32 {
    let grown = if maximum.wrapping_sub(capacity >> 1) < capacity {
        0
    } else {
        (capacity >> 1).wrapping_add(capacity)
    };
    grown.max(needed)
}

/// `_Insert_n`'s reallocation: new storage, the elements before `place` copied into it, `count`
/// copies of the value, the rest; the old elements destroyed (when the element has a destructor)
/// and the old storage freed (the memory manager); the three pointers set.
fn reallocate(e: &mut Engine, vector: u32, place: u32, count: u32, value: u32, shape: &Reallocate) {
    let allocator = at(vector, ALLOCATOR);
    let capacity = capacity_of(e, vector, shape.size);
    let needed = size_of(e, vector, shape.size).wrapping_add(count);
    let new_capacity = grown_capacity(capacity, shape.maximum, needed);
    let block = (shape.allocate)(e, new_capacity);
    let first = e.mem.u32(at(vector, FIRST));
    let cursor = (shape.copy_before)(e, first, place, block, allocator);
    (shape.fill)(e, cursor, count, value, allocator);
    let cursor = count.wrapping_mul(shape.size).wrapping_add(cursor);
    let last = e.mem.u32(at(vector, LAST));
    (shape.copy_after)(e, place, last, cursor, allocator);
    let new_size = size_of(e, vector, shape.size).wrapping_add(count);
    let first = e.mem.u32(at(vector, FIRST));
    if first != 0 {
        if let Some(destroy_one) = shape.destroy {
            let last = e.mem.u32(at(vector, LAST));
            let mut element = first;
            while element != last {
                destroy_one(e, element);
                element = element.wrapping_add(shape.size);
            }
        }
        let first = e.mem.u32(at(vector, FIRST));
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, first]);
    }
    e.mem.set_u32(
        at(vector, END),
        new_capacity.wrapping_mul(shape.size).wrapping_add(block),
    );
    e.mem.set_u32(
        at(vector, LAST),
        new_size.wrapping_mul(shape.size).wrapping_add(block),
    );
    e.mem.set_u32(at(vector, FIRST), block);
}

/// `_Insert_n`'s start: nothing for no count; past the maximum the length error (`0065f640`);
/// past the capacity the reallocation. Whether the insert goes on in place.
fn insert_start(
    e: &mut Engine,
    vector: u32,
    place: u32,
    count: u32,
    value: u32,
    shape: &Reallocate,
) -> bool {
    let capacity = capacity_of(e, vector, shape.size);
    if count == 0 {
        return false;
    }
    if shape.maximum.wrapping_sub(size_of(e, vector, shape.size)) < count {
        typed_call!(super::FAMILY, 0x0065_f640, length_error(e));
        return false;
    }
    if capacity < size_of(e, vector, shape.size).wrapping_add(count) {
        reallocate(e, vector, place, count, value, shape);
        return false;
    }
    true
}

/// The 6-byte `_Insert_n`'s reallocation. The exe walks the old elements with an empty loop body
/// before freeing them; that walk is left out.
const REALLOCATE_SIX: Reallocate = Reallocate {
    size: 6,
    maximum: 0x2aaa_aaaa,
    allocate: |e, count| {
        typed_call!(
            super::FAMILY,
            0x0065_f9e0,
            allocate_six_elements(e, count, 0u32)
        )
    },
    copy_before: copy_six_a,
    fill: |e, destination, count, value, allocator| {
        typed_call!(
            super::FAMILY,
            0x00ab_23c0,
            fill_six(e, destination, count, value, allocator, 0u32, 0u32)
        );
    },
    copy_after: copy_six_a,
    destroy: None,
};

/// The first 6-byte vector's uninitialized copy (`0065fde0`).
fn copy_six_a(e: &mut Engine, first: u32, last: u32, destination: u32, allocator: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_fde0,
        uninitialized_copy_a(e, first, last, destination, allocator)
    )
}

// Typed from 00ab0fd0
/// The 6-byte vector's `_Insert_n(where, count, value)` (`thiscall`, four words: the iterator's
/// proxy and pointer, the count, the value's address). Past the capacity: the reallocation. Else,
/// the value copied first: when fewer than `count` elements follow `where`, they move up
/// (`0065fde0`), copies fill the gap past the old end (`00ab23c0`, of the value's copy in a frame
/// of 8 bytes) and the elements from `where` to the old end are set; else the last `count`
/// elements are copied past the end (`00ab2260`), the others move up (`00ab2210`) and the `count`
/// from `where` are set.
pub fn insert_six(e: &mut Engine, this: Ptr, _proxy: u32, place: u32, count: u32, value: u32) {
    let vector = this.addr();
    if !insert_start(e, vector, place, count, value, &REALLOCATE_SIX) {
        return;
    }
    let allocator = at(vector, ALLOCATOR);
    let after = elements(e.mem.u32(at(vector, LAST)).wrapping_sub(place), 6);
    let copy = (e.mem.u32(value), e.mem.u16(at(value, 4)));
    let set = |e: &mut Engine, element: u32| {
        e.mem.set_u32(element, copy.0);
        e.mem.set_u16(at(element, 4), copy.1);
    };
    let span = count.wrapping_mul(6);
    if after < count {
        e.with_stack(8, |e, local| {
            let local = local.addr();
            set(e, local);
            let last = e.mem.u32(at(vector, LAST));
            copy_six_a(e, place, last, place.wrapping_add(span), allocator);
            let last = e.mem.u32(at(vector, LAST));
            let missing = count.wrapping_sub(elements(last.wrapping_sub(place), 6));
            typed_call!(
                super::FAMILY,
                0x00ab_23c0,
                fill_six(e, last, missing, local, allocator, 0u32, 0u32)
            );
        });
        let last = span.wrapping_add(e.mem.u32(at(vector, LAST)));
        e.mem.set_u32(at(vector, LAST), last);
        let mut element = place;
        while element != last.wrapping_sub(span) {
            set(e, element);
            element = element.wrapping_add(6);
        }
    } else {
        let old_last = e.mem.u32(at(vector, LAST));
        let tail = old_last.wrapping_sub(span);
        let new_last = typed_call!(
            super::FAMILY,
            0x00ab_2260,
            copy_six_past_end(e, tail, old_last, old_last, allocator)
        );
        e.mem.set_u32(at(vector, LAST), new_last);
        typed_call!(
            super::FAMILY,
            0x00ab_2210,
            move_back_six(e, place, tail, old_last)
        );
        let mut element = place;
        while element != place.wrapping_add(span) {
            set(e, element);
            element = element.wrapping_add(6);
        }
    }
}

/// The 0x1c-byte morphs' `_Insert_n` reallocation: their copies (`00660340`, `0065ff90`), fill
/// (`00ab2490`) and destructor (`0065eb40`).
const REALLOCATE_MORPHS: Reallocate = Reallocate {
    size: 0x1c,
    maximum: 0x0924_9249,
    allocate: |e, count| e.call(ALLOCATE_1C, &args![count, 0u32]).u32(),
    copy_before: |e, first, last, destination, allocator| {
        typed_call!(
            super::FAMILY,
            0x0066_0340,
            uninitialized_copy_morph_records(e, first, last, destination, allocator)
        )
    },
    fill: |e, destination, count, value, allocator| {
        typed_call!(
            super::FAMILY,
            0x00ab_2490,
            fill_morphs(e, destination, count, value, allocator, 0u32, 0u32)
        );
    },
    copy_after: copy_morphs_after,
    destroy: Some(destruct_morph),
};

/// The 0x1c-byte morph's destructor (`0065eb40`), on an old element of a reallocation.
fn destruct_morph(e: &mut Engine, element: u32) {
    e.call(DESTRUCT_1C, &args![element]);
}

/// The 0x1c-byte morphs' uninitialized copy after the place (`0065ff90`).
fn copy_morphs_after(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_ff90,
        uninitialized_copy_morphs(e, first, last, destination, allocator)
    )
}

/// A 0x1c-byte morph set from the one at `source`: its float through the x87 stack, its 6-byte
/// vector by assignment (`0065eed0`).
fn assign_morph(e: &mut Engine, target: u32, source: u32) {
    let scale = x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(target, scale);
    e.call(SIX_VECTOR_ASSIGN, &args![at(target, 4), at(source, 4)]);
}

// Typed from 00ab1800
/// The 0x1c-byte morph vector's `_Insert_n(where, count, value)` (`thiscall`, four words), as
/// `00ab0fd0` with its own helpers. Without a reallocation the value is first copied into a
/// temporary in a frame of 0x1c bytes (the float through the x87 stack, the vector by its copy
/// constructor `0065fb10`), the elements are set by the float and the vector's assignment, and the
/// temporary's vector is destroyed after (`0065f430`, then the proxy's free: `0065d6e0` on the
/// first way, the memory manager's free on the other).
pub fn insert_morphs(e: &mut Engine, this: Ptr, _proxy: u32, place: u32, count: u32, value: u32) {
    let vector = this.addr();
    if !insert_start(e, vector, place, count, value, &REALLOCATE_MORPHS) {
        return;
    }
    let allocator = at(vector, ALLOCATOR);
    let after = elements(e.mem.u32(at(vector, LAST)).wrapping_sub(place), 0x1c);
    let span = count.wrapping_mul(0x1c);
    e.with_stack(0x1c, |e, temporary| {
        let temporary = temporary.addr();
        let scale = x87_quiet_bits(e.mem.u32(value));
        e.mem.set_u32(temporary, scale);
        let (to, from) = (Ptr::new(at(temporary, 4)), Ptr::new(at(value, 4)));
        typed_call!(super::FAMILY, 0x0065_fb10, copy_construct_a(e, to, from));
        let set = |e: &mut Engine, from: u32, to: u32| {
            let mut element = from;
            while element != to {
                assign_morph(e, element, temporary);
                element = element.wrapping_add(0x1c);
            }
        };
        if after < count {
            let last = e.mem.u32(at(vector, LAST));
            (REALLOCATE_MORPHS.copy_before)(e, place, last, place.wrapping_add(span), allocator);
            let last = e.mem.u32(at(vector, LAST));
            let missing = count.wrapping_sub(elements(last.wrapping_sub(place), 0x1c));
            typed_call!(
                super::FAMILY,
                0x00ab_2490,
                fill_morphs(e, last, missing, temporary, allocator, 0u32, 0u32)
            );
            let last = span.wrapping_add(e.mem.u32(at(vector, LAST)));
            e.mem.set_u32(at(vector, LAST), last);
            set(e, place, last.wrapping_sub(span));
            typed_call!(
                super::FAMILY,
                0x0065_f430,
                tidy(e, Ptr::new(at(temporary, 4)))
            );
            e.call(SIX_VECTOR_FREE_PROXY, &args![at(temporary, 4)]);
        } else {
            let old_last = e.mem.u32(at(vector, LAST));
            let tail = old_last.wrapping_sub(span);
            let new_last = copy_morphs_after(e, tail, old_last, old_last, allocator);
            e.mem.set_u32(at(vector, LAST), new_last);
            typed_call!(
                super::FAMILY,
                0x00ab_2380,
                move_back_morphs(e, place, tail, old_last, 0u32, 0u32, 0u32)
            );
            set(e, place, place.wrapping_add(span));
            typed_call!(
                super::FAMILY,
                0x0065_f430,
                tidy(e, Ptr::new(at(temporary, 4)))
            );
            let proxy = e.mem.u32(at(temporary, 4));
            e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, proxy]);
        }
    });
}

/// The checked iterator's `+=` (`thiscall`, the count) for `size`-byte elements: a null proxy
/// fails a check; the moved pointer must lie within the container (the proxy's first word, read
/// at 0 when the proxy is null: `first <= moved <= last`, unsigned) or the check fails. The
/// pointer (+4) moves.
fn advance_checked(e: &mut Engine, iterator: u32, count: u32, size: u32) {
    let container = |e: &Engine| {
        let proxy = e.mem.u32(iterator);
        if proxy == 0 {
            0
        } else {
            e.mem.u32(proxy)
        }
    };
    let moved = |e: &Engine| {
        count
            .wrapping_mul(size)
            .wrapping_add(e.mem.u32(at(iterator, 4)))
    };
    if e.mem.u32(iterator) == 0 {
        e.call(INVALID_PARAMETER, &[]);
    }
    let owner = container(e);
    let mut ok = moved(e) <= e.mem.u32(at(owner, LAST));
    if ok {
        let owner = container(e);
        ok = e.mem.u32(at(owner, FIRST)) <= moved(e);
    }
    if !ok {
        e.call(INVALID_PARAMETER, &[]);
    }
    let pointer = moved(e);
    e.mem.set_u32(at(iterator, 4), pointer);
}

// Typed from 00ab2150
/// The 6-byte iterator's `+=` (`thiscall`, the count). Answers `this`.
pub fn advance_six(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance_checked(e, this.addr(), count, 6);
    this
}

// Typed from 00ab2210
/// The 6-byte elements' backward copy (`cdecl`: first, last, end): `00ab22e0` with three tags (0).
pub fn move_back_six(e: &mut Engine, first: u32, last: u32, end: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00ab_22e0,
        copy_back_six(e, first, last, end, 0u32, 0u32, 0u32)
    )
}

// Typed from 00ab2260
/// The 6-byte elements' uninitialized copy past the end (`cdecl`: first, last, destination,
/// allocator): `00660070` with two tags (0).
pub fn copy_six_past_end(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0066_0070,
        construct_six_elements(e, first, last, destination, allocator, 0u32, 0u32)
    )
}

/// The start of a backward copy: `end` less the whole elements from `first` to `last` (signed).
fn backward_start(first: u32, last: u32, end: u32, size: u32) -> u32 {
    end.wrapping_sub(elements(last.wrapping_sub(first), size).wrapping_mul(size))
}

// Typed from 00ab22e0
/// The 6-byte elements' backward copy (`cdecl`, six words: first, last, the destination's end and
/// three tags it does not read): from the back, each element before `last` down to `first` to the
/// slots before `end`. Answers the destination's start.
pub fn copy_back_six(
    e: &mut Engine,
    first: u32,
    last: u32,
    end: u32,
    _tag_0: u32,
    _tag_1: u32,
    _tag_2: u32,
) -> u32 {
    let start = backward_start(first, last, end, 6);
    let (mut source, mut target) = (last, end);
    while source != first {
        source = source.wrapping_sub(6);
        target = target.wrapping_sub(6);
        copy_six(e, source, target);
    }
    start
}

// Typed from 00ab2380
/// The 0x1c-byte morphs' backward copy (`cdecl`, six words: first, last, end and three tags, of
/// which the first byte is passed on): `00ab2580` with it and two zeros.
pub fn move_back_morphs(
    e: &mut Engine,
    first: u32,
    last: u32,
    end: u32,
    tag: u32,
    _tag_1: u32,
    _tag_2: u32,
) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00ab_2580,
        copy_back_morphs(e, first, last, end, tag & 0xff, 0u32, 0u32)
    )
}

// Typed from 00ab23c0
/// `count` copies of the 6-byte value at `value` from `destination` on (`cdecl`, six words; the
/// last three are not read). A copy at 0 is left out (the place still steps).
pub fn fill_six(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag_0: u32,
    _tag_1: u32,
) {
    let mut target = destination;
    for _ in 0..count {
        if target != 0 {
            copy_six(e, value, target);
        }
        target = target.wrapping_add(6);
    }
}

// Typed from 00ab2490
/// `count` copies of the 0x1c-byte morph at `value` from `destination` on (`cdecl`, six words; the
/// last three are not read): its float through the x87 stack, its vector by the copy constructor
/// (`0065fb10`). A copy at 0 is left out (the place still steps).
pub fn fill_morphs(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag_0: u32,
    _tag_1: u32,
) {
    let mut target = destination;
    for _ in 0..count {
        if target != 0 {
            let scale = x87_quiet_bits(e.mem.u32(value));
            e.mem.set_u32(target, scale);
            let (to, from) = (Ptr::new(at(target, 4)), Ptr::new(at(value, 4)));
            typed_call!(super::FAMILY, 0x0065_fb10, copy_construct_a(e, to, from));
        }
        target = target.wrapping_add(0x1c);
    }
}

// Typed from 00ab2580
/// The 0x1c-byte morphs' backward copy (`cdecl`, six words: first, last, the destination's end and
/// three tags it does not read): from the back, each morph's float through the x87 stack and its
/// vector by assignment (`0065eed0`). Answers the destination's start.
pub fn copy_back_morphs(
    e: &mut Engine,
    first: u32,
    last: u32,
    end: u32,
    _tag_0: u32,
    _tag_1: u32,
    _tag_2: u32,
) -> u32 {
    let start = backward_start(first, last, end, 0x1c);
    let (mut source, mut target) = (last, end);
    while source != first {
        source = source.wrapping_sub(0x1c);
        target = target.wrapping_sub(0x1c);
        assign_morph(e, target, source);
    }
    start
}

// Typed from 00ab2e40
/// The EGT morph's constructor (`thiscall`): its three byte vectors from +0x10 by the CRT's
/// iterator (`00ec782f`, with the constructor `00ab2e70` and the destructor `0065f060`); the first
/// 0x10 bytes stay as they are. Answers `this`.
pub fn construct_texture_morph_planes(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(
        EH_VECTOR_CONSTRUCT,
        &args![
            at(this.addr(), PLANES),
            PLANE_SIZE,
            3u32,
            0x00ab_2e70u32,
            BYTE_VECTOR_DESTRUCT
        ],
    );
    this
}

// Typed from 00ab2e70
/// The byte vector's default constructor (`thiscall`): its proxy, then the reserve of 0
/// (`00657ee0`), which only clears the pointers. Answers `this`.
pub fn construct_byte_vector(e: &mut Engine, this: Ptr) -> Ptr {
    construct_with_proxy(e, this, |e, this| {
        typed_call!(super::FAMILY, 0x0065_7ee0, reserve_bytes(e, this, 0u32));
    })
}

// Typed from 00ab2f50
/// The byte vector's `resize(count, value)` (`thiscall`, two words: the count and the byte in a
/// word, its argument slot of 4 bytes): grows with `00ab3370`, or shrinks with the `+=` `00ab43d0`
/// and the erase `0065f700`.
pub fn resize_bytes(e: &mut Engine, this: Ptr, count: u32, value: u32) {
    let shape = Resize {
        size: 1,
        insert: |e, this, proxy, place, count, value| {
            typed_call!(
                super::FAMILY,
                0x00ab_3370,
                insert_bytes(e, this, proxy, place, count, value)
            );
        },
        advance: |e, iterator, count| {
            typed_call!(
                super::FAMILY,
                0x00ab_43d0,
                advance_bytes(e, iterator, count)
            );
        },
        erase: |e, this, result, a, b, c, d| {
            typed_call!(
                super::FAMILY,
                0x0065_f700,
                erase_a(e, this, result, a, b, c, d)
            );
        },
    };
    with_value_slot(e, &[value], |e, slot| {
        resize_with(e, this, count, slot, &shape);
    });
}

// Typed from 00ab3130
/// The EGT morph vector's `resize(count, value)` (`thiscall`, 23 words: the count and the 0x58-byte
/// morph by value): grows with `00ab3a40`, or shrinks with the `+=` `00ab4310` and the erase
/// `0065d8e0`; then the value's byte vectors are destroyed (`00ec5fce` with `0065f060`).
pub fn resize_texture_morphs(e: &mut Engine, this: Ptr, count: u32, value: ByValue<22>) {
    with_value_slot(e, &value.0, |e, slot| {
        resize_texture_morphs_from_slot(e, this, count, slot);
    });
}

/// `00ab3130`'s body over the morph value in its argument slot at `slot`: what `fffReadEgtFile`
/// (`00ab2640`) runs on the default morph it builds in its outgoing argument area, so the proxies of
/// the morph's byte vectors still name the vectors the resize copies and destroys.
pub(super) fn resize_texture_morphs_from_slot(e: &mut Engine, this: Ptr, count: u32, slot: u32) {
    let shape = Resize {
        size: 0x58,
        insert: |e, this, proxy, place, count, value| {
            typed_call!(
                super::FAMILY,
                0x00ab_3a40,
                insert_texture_morphs(e, this, proxy, place, count, value)
            );
        },
        advance: |e, iterator, count| {
            typed_call!(
                super::FAMILY,
                0x00ab_4310,
                advance_texture_morphs(e, iterator, count)
            );
        },
        erase: |e, this, result, a, b, c, d| {
            e.call(ERASE_58, &args![this, result, a, b, c, d]);
        },
    };
    resize_with(e, this, count, slot, &shape);
    destroy_planes(e, slot);
}

/// An EGT morph's three byte vectors destroyed (`00ec5fce` with `0065f060`).
fn destroy_planes(e: &mut Engine, morph: u32) {
    e.call(
        EH_VECTOR_DESTRUCT,
        &args![at(morph, PLANES), PLANE_SIZE, 3u32, BYTE_VECTOR_DESTRUCT],
    );
}

/// The byte `_Insert_n`'s reallocation: no destructor, no walk.
const REALLOCATE_BYTES: Reallocate = Reallocate {
    size: 1,
    maximum: 0xffff_ffff,
    allocate: |e, count| e.call(ALLOCATE_BYTE_ELEMENTS, &args![count, 0u32]).u32(),
    copy_before: copy_bytes,
    fill: |e, destination, count, value, _allocator| {
        e.call(FILL_BYTES, &args![destination, count, value]);
    },
    copy_after: copy_bytes,
    destroy: None,
};

/// The byte vector's uninitialized copy (`0065fea0`).
fn copy_bytes(e: &mut Engine, first: u32, last: u32, destination: u32, allocator: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_fea0,
        uninitialized_copy_b(e, first, last, destination, allocator)
    )
}

// Typed from 00ab3370
/// The byte vector's `_Insert_n(where, count, value)` (`thiscall`, four words), as `00ab0fd0` over
/// bytes: the gap past the old end filled by `00ad1740` (the byte in a frame of 4 bytes), the bytes
/// past the end copied by `00ad5e20`, the others moved up by `00ab4490`.
pub fn insert_bytes(e: &mut Engine, this: Ptr, _proxy: u32, place: u32, count: u32, value: u32) {
    let vector = this.addr();
    if !insert_start(e, vector, place, count, value, &REALLOCATE_BYTES) {
        return;
    }
    let allocator = at(vector, ALLOCATOR);
    let after = e.mem.u32(at(vector, LAST)).wrapping_sub(place);
    let byte = e.mem.u8(value);
    if after < count {
        e.with_stack(4, |e, local| {
            e.mem.set_u8(local.addr(), byte);
            let last = e.mem.u32(at(vector, LAST));
            copy_bytes(e, place, last, place.wrapping_add(count), allocator);
            let last = e.mem.u32(at(vector, LAST));
            let missing = count.wrapping_sub(last.wrapping_sub(place));
            e.call(FILL_BYTES_TAIL, &args![this, last, missing, local]);
        });
        let last = e.mem.u32(at(vector, LAST)).wrapping_add(count);
        e.mem.set_u32(at(vector, LAST), last);
        let mut element = place;
        while element != last.wrapping_sub(count) {
            e.mem.set_u8(element, byte);
            element = element.wrapping_add(1);
        }
    } else {
        let old_last = e.mem.u32(at(vector, LAST));
        let tail = old_last.wrapping_sub(count);
        let new_last = e
            .call(COPY_BYTES_TAIL, &args![tail, old_last, old_last, allocator])
            .u32();
        e.mem.set_u32(at(vector, LAST), new_last);
        typed_call!(
            super::FAMILY,
            0x00ab_4490,
            move_back_bytes(e, place, tail, old_last)
        );
        let mut element = place;
        while element != place.wrapping_add(count) {
            e.mem.set_u8(element, byte);
            element = element.wrapping_add(1);
        }
    }
}

/// The 0x58-byte morphs' `_Insert_n` reallocation: their copies (`006603a0`, `0065ffe0`), fill
/// (`00ab45f0`) and destructor (`0065eb50`).
const REALLOCATE_TEXTURE_MORPHS: Reallocate = Reallocate {
    size: 0x58,
    maximum: 0x02e8_ba2e,
    allocate: |e, count| e.call(ALLOCATE_58, &args![count, 0u32]).u32(),
    copy_before: copy_texture_morphs_before,
    fill: |e, destination, count, value, allocator| {
        typed_call!(
            super::FAMILY,
            0x00ab_45f0,
            fill_texture_morphs(e, destination, count, value, allocator, 0u32, 0u32)
        );
    },
    copy_after: copy_texture_morphs_after,
    destroy: Some(destruct_texture_morph),
};

/// The 0x58-byte morph's destructor (`0065eb50`), on an old element of a reallocation.
fn destruct_texture_morph(e: &mut Engine, element: u32) {
    e.call(DESTRUCT_58, &args![element]);
}

/// The 0x58-byte morphs' uninitialized copies before (`006603a0`) and after (`0065ffe0`) the place.
fn copy_texture_morphs_before(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0066_03a0,
        uninitialized_copy_texture_morph_records(e, first, last, destination, allocator)
    )
}

fn copy_texture_morphs_after(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_ffe0,
        uninitialized_copy_texture_morphs(e, first, last, destination, allocator)
    )
}

// Typed from 00ab3a40
/// The 0x58-byte morph vector's `_Insert_n(where, count, value)` (`thiscall`, four words), as
/// `00ab0fd0` with its own helpers. Without a reallocation the value is first copied into a
/// temporary in a frame of 0x58 bytes (`0065fab0`), the elements are set by assignment
/// (`0065eb90`) and the temporary's byte vectors are destroyed after.
pub fn insert_texture_morphs(
    e: &mut Engine,
    this: Ptr,
    _proxy: u32,
    place: u32,
    count: u32,
    value: u32,
) {
    let vector = this.addr();
    if !insert_start(e, vector, place, count, value, &REALLOCATE_TEXTURE_MORPHS) {
        return;
    }
    let allocator = at(vector, ALLOCATOR);
    let after = elements(e.mem.u32(at(vector, LAST)).wrapping_sub(place), 0x58);
    let span = count.wrapping_mul(0x58);
    e.with_stack(0x58, |e, temporary| {
        let temporary = temporary.addr();
        let (to, from) = (Ptr::new(temporary), Ptr::new(value));
        typed_call!(
            super::FAMILY,
            0x0065_fab0,
            copy_construct_texture_morph(e, to, from)
        );
        let set = |e: &mut Engine, from: u32, to: u32| {
            let mut element = from;
            while element != to {
                e.call(ASSIGN_58, &args![element, temporary]);
                element = element.wrapping_add(0x58);
            }
        };
        if after < count {
            let last = e.mem.u32(at(vector, LAST));
            copy_texture_morphs_before(e, place, last, place.wrapping_add(span), allocator);
            let last = e.mem.u32(at(vector, LAST));
            let missing = count.wrapping_sub(elements(last.wrapping_sub(place), 0x58));
            typed_call!(
                super::FAMILY,
                0x00ab_45f0,
                fill_texture_morphs(e, last, missing, temporary, allocator, 0u32, 0u32)
            );
            let last = span.wrapping_add(e.mem.u32(at(vector, LAST)));
            e.mem.set_u32(at(vector, LAST), last);
            set(e, place, last.wrapping_sub(span));
        } else {
            let old_last = e.mem.u32(at(vector, LAST));
            let tail = old_last.wrapping_sub(span);
            let new_last = copy_texture_morphs_after(e, tail, old_last, old_last, allocator);
            e.mem.set_u32(at(vector, LAST), new_last);
            typed_call!(
                super::FAMILY,
                0x00ab_4520,
                copy_back_texture_morphs(e, place, tail, old_last, 0u32, 0u32, 0u32)
            );
            set(e, place, place.wrapping_add(span));
        }
        destroy_planes(e, temporary);
    });
}

// Typed from 00ab4310
/// The 0x58-byte iterator's `+=` (`thiscall`, the count). Answers `this`.
pub fn advance_texture_morphs(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance_checked(e, this.addr(), count, 0x58);
    this
}

// Typed from 00ab43d0
/// The byte iterator's `+=` (`thiscall`, the count). Answers `this`.
pub fn advance_bytes(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance_checked(e, this.addr(), count, 1);
    this
}

// Typed from 00ab4490
/// The bytes' backward move (`cdecl`: first, last, end): for a positive (signed) `last - first`,
/// `memmove_s` of them to just before `end`. Answers `end` less them.
pub fn move_back_bytes(e: &mut Engine, first: u32, last: u32, end: u32) -> u32 {
    let count = last.wrapping_sub(first);
    let start = end.wrapping_sub(count);
    if (count as i32) > 0 {
        e.call(MEMMOVE_S, &args![start, count, first, count]);
    }
    start
}

// Typed from 00ab4520
/// The 0x58-byte morphs' backward copy (`cdecl`, six words: first, last, the destination's end and
/// three tags it does not read): from the back, each by assignment (`0065eb90`). Answers the
/// destination's start.
pub fn copy_back_texture_morphs(
    e: &mut Engine,
    first: u32,
    last: u32,
    end: u32,
    _tag_0: u32,
    _tag_1: u32,
    _tag_2: u32,
) -> u32 {
    let start = backward_start(first, last, end, 0x58);
    let (mut source, mut target) = (last, end);
    while source != first {
        source = source.wrapping_sub(0x58);
        target = target.wrapping_sub(0x58);
        e.call(ASSIGN_58, &args![target, source]);
    }
    start
}

// Typed from 00ab45f0
/// `count` copies of the 0x58-byte morph at `value` from `destination` on (`cdecl`, six words; the
/// last three are not read), each by the copy constructor (`0065fab0`). A copy at 0 is left out
/// (the place still steps).
pub fn fill_texture_morphs(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag_0: u32,
    _tag_1: u32,
) {
    let mut target = destination;
    for _ in 0..count {
        if target != 0 {
            let (to, from) = (Ptr::new(target), Ptr::new(value));
            typed_call!(
                super::FAMILY,
                0x0065_fab0,
                copy_construct_texture_morph(e, to, from)
            );
        }
        target = target.wrapping_add(0x58);
    }
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x0065_f2b0, destroy_a(Ptr, u32, u32)),
        entry!(0x0065_f2e0, capacity_six(Ptr) -> u32),
        entry!(0x0065_f320, clear_b(Ptr)),
        entry!(0x0065_f380, buy_six(Ptr, u32) -> bool),
        entry!(0x0065_f400, destroy_b(Ptr, u32, u32)),
        entry!(0x0065_f4b0, capacity_bytes(Ptr) -> u32),
        entry!(0x0065_f4f0, clear_a(Ptr)),
        entry!(0x0065_f550, end_iterator(Ptr, Ptr) -> Ptr),
        entry!(0x0065_f580, max_size_six(Ptr) -> u32),
        entry!(0x0065_f5a0, erase_b(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x0065_f640, length_error()),
        entry!(0x0065_f6c0, allocate_six(Ptr, u32) -> u32),
        entry!(0x0065_f6e0, max_size_bytes(Ptr) -> u32),
        entry!(0x0065_f700, erase_a(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x0065_f7a0, allocate_bytes(Ptr, u32) -> u32),
        entry!(0x0065_f7c0, allocator_max_size_six(Ptr) -> u32),
        entry!(0x0065_f7f0, allocator_max_size_bytes(Ptr) -> u32),
        entry!(0x0065_f820, copy_b(u32, u32, u32) -> u32),
        entry!(0x0065_f890, ucopy_a(Ptr, u32, u32, u32) -> u32),
        entry!(0x0065_f8c0, copy_a(u32, u32, u32) -> u32),
        entry!(0x0065_f930, ucopy_b(Ptr, u32, u32, u32) -> u32),
        entry!(0x0065_f960, destroy_range_a(u32, u32, u32)),
        entry!(0x0065_f9a0, destroy_range_b(u32, u32, u32)),
        entry!(0x0065_f9e0, allocate_six_elements(u32, u32) -> u32),
        entry!(0x0065_fa80, copy_construct_morph(Ptr, Ptr) -> Ptr),
        entry!(0x0065_fab0, copy_construct_texture_morph(Ptr, Ptr) -> Ptr),
        entry!(0x0065_fb10, copy_construct_a(Ptr, Ptr) -> Ptr),
        entry!(0x0065_fc10, copy_construct_bytes(Ptr, Ptr) -> Ptr),
        entry!(0x0065_fd10, begin_a(Ptr, Ptr) -> Ptr),
        entry!(0x0065_fd40, end_a(Ptr, Ptr) -> Ptr),
        entry!(0x0065_fd70, first_word(u32, u32, u32) -> u32),
        entry!(0x0065_fd80, copy_b_elements(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0065_fde0, uninitialized_copy_a(u32, u32, u32, u32) -> u32),
        entry!(0x0065_fe40, unwrap(u32) -> u32),
        entry!(0x0065_fe60, move_a(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0065_fea0, uninitialized_copy_b(u32, u32, u32, u32) -> u32),
        entry!(0x0065_ff00, destroy_each_b(u32, u32, u32, u32)),
        entry!(0x0065_ff30, ucopy_checked_a(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0065_ff60, ucopy_checked_bytes(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0065_ff90, uninitialized_copy_morphs(u32, u32, u32, u32) -> u32),
        entry!(0x0065_ffe0, uninitialized_copy_texture_morphs(u32, u32, u32, u32) -> u32),
        entry!(0x0066_0030, copy_six_elements(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0066_0070, construct_six_elements(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0066_0130, checked_uninitialized_copy_a(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0066_0190, checked_uninitialized_copy_bytes(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0066_01f0, construct_six(Ptr, u32, u32)),
        entry!(0x0066_0210, forward_morphs(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0066_0230, forward_texture_morphs(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0066_0250, unwrap_checked(u32) -> u32),
        entry!(0x0066_0270, move_bytes(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0066_02b0, construct_six_at(u32, u32) -> u32),
        entry!(0x0066_0300, construct_morph(Ptr, u32, u32)),
        entry!(0x0066_0320, construct_texture_morph(Ptr, u32, u32)),
        entry!(0x0066_0340, uninitialized_copy_morph_records(u32, u32, u32, u32) -> u32),
        entry!(0x0066_03a0, uninitialized_copy_texture_morph_records(u32, u32, u32, u32) -> u32),
        entry!(0x0066_0400, iterator_word(u32, u32) -> u32),
        entry!(0x0066_0410, construct_morph_at(u32, u32) -> u32),
        entry!(0x0066_0490, construct_texture_morph_at(u32, u32) -> u32),
        entry!(0x0066_0510, construct_morphs(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0066_05d0, construct_texture_morphs(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0065_7bc0, size_six(Ptr) -> i32),
        entry!(0x0065_7c00, size_morphs(Ptr) -> i32),
        entry!(0x0065_7c20, morph_at(Ptr, u32) -> u32),
        entry!(0x0065_7ee0, reserve_bytes(Ptr, u32) -> u8),
        entry!(0x0065_f240, tidy_words(Ptr)),
        entry!(0x00ab_0a30, resize_morphs(Ptr, u32)),
        entry!(0x00ab_0a80, construct_six_vector(Ptr) -> Ptr),
        entry!(0x00ab_0b60, resize_six(Ptr, u32, u32, u32)),
        entry!(0x00ab_0d50, resize_morphs_by_value(Ptr, u32, ByValue<7>)),
        entry!(0x00ab_0fd0, insert_six(Ptr, u32, u32, u32, u32)),
        entry!(0x00ab_1800, insert_morphs(Ptr, u32, u32, u32, u32)),
        entry!(0x00ab_2150, advance_six(Ptr, u32) -> Ptr),
        entry!(0x00ab_2210, move_back_six(u32, u32, u32) -> u32),
        entry!(0x00ab_2260, copy_six_past_end(u32, u32, u32, u32) -> u32),
        entry!(0x00ab_22e0, copy_back_six(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ab_2380, move_back_morphs(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ab_23c0, fill_six(u32, u32, u32, u32, u32, u32)),
        entry!(0x00ab_2490, fill_morphs(u32, u32, u32, u32, u32, u32)),
        entry!(0x00ab_2580, copy_back_morphs(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ab_2e40, construct_texture_morph_planes(Ptr) -> Ptr),
        entry!(0x00ab_2e70, construct_byte_vector(Ptr) -> Ptr),
        entry!(0x00ab_2f50, resize_bytes(Ptr, u32, u32)),
        entry!(0x00ab_3130, resize_texture_morphs(Ptr, u32, ByValue<22>)),
        entry!(0x00ab_3370, insert_bytes(Ptr, u32, u32, u32, u32)),
        entry!(0x00ab_3a40, insert_texture_morphs(Ptr, u32, u32, u32, u32)),
        entry!(0x00ab_4310, advance_texture_morphs(Ptr, u32) -> Ptr),
        entry!(0x00ab_43d0, advance_bytes(Ptr, u32) -> Ptr),
        entry!(0x00ab_4490, move_back_bytes(u32, u32, u32) -> u32),
        entry!(0x00ab_4520, copy_back_texture_morphs(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ab_45f0, fill_texture_morphs(u32, u32, u32, u32, u32, u32)),
    ]
}
