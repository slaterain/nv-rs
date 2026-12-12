//! The face image's colour vector (`BSFaceGenImage`'s `std::vector` of 16-byte colours, the
//! compiler's library with checked iterators) and its library helpers, `0064db00`..`0064e9c0`.
//!
//! Its `assign(count, value)` (`0064dcf0`), which the face's tint (`0065b410`, through the resize
//! `0064db50`) runs on a new image, a texel count of copies of (0, 0, 0, 0): 65,536 for a face's
//! 256 by 256 tint; and its range `erase` (`0064dc50`), which the image's destructor (`0064ce20`,
//! through its clear `0064db70`) runs on all of them. Both come every click on a preset or a hair
//! in the race menu (a 2026-11-24 profile of the menu: about 67,000 elements a click each way, 2 to
//! 3 ms together). The translation constructs each copy and destroys each element through the
//! library's helpers, one call by address an element (the placement `operator new` of
//! `_Construct`, the allocator's `destroy`); here the copies are written in one pass, and the
//! destructor, which does nothing, is not called.
//!
//! The vector keeps its proxy at +0 (the checked iterators' owner), its allocator at +8 and its
//! first, last and end-of-storage pointers at +0xC, +0x10 and +0x14; a checked iterator is two
//! words, its proxy and its element pointer.
//!
//! What stays by address: the checked iterators the exe makes (`end()` `0065f550`, `begin()`
//! `0044a170`, the copy `0065ded0`, the iterator base `0044dee0`), compares (`0065dfd0`) and checks
//! (its proxy test `005ca4f0` and owner `0060b980`), with their `_invalid_parameter_noinfo` checks;
//! `operator new` and `operator delete`; the length error; `std::bad_alloc`'s throw. Each function
//! here calls another of these at the vector's level with `typed_call!`, as the exe calls it.
//!
//! What is done in place: the library's helpers that only answer a word (the pointer and iterator
//! category tags `0065e750` and `0065fd70`, the unchecked pointer `0065fe40`, the placement
//! `operator new` `006e6da0`, the allocator's `max_size` `0064e2d0`), the element loops under the
//! copies, fills and constructions (`std::copy` `0064e380` with its forms `0064e5a0` and
//! `0064e7f0`, `copy_backward`'s forms `0064e6c0`, `0064e860`, `0064e980`, the fill's loop
//! `0064e680`, `uninitialized_fill_n` `0064e550` and its loop `0064e710`, `uninitialized_copy`
//! `0064e630` with its forms `0064e840`, `0064e920`, `0064e9c0`, and the allocator's `construct`
//! `0064e7d0` and `_Construct` `0064e8c0`), and the destroys (`_Destroy` `0064dee0`,
//! `_Destroy_range` `0064e3f0`, its loop `0064e600`): the element destructor (`0065e9a0`) calls only
//! the empty `0040fbe0`, so nothing is done for an element that goes. Each of those is registered
//! too, for a caller that calls it by address.
//!
//! No float maths: the colours are copied as words.

use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The vector's allocator, its first, last and end-of-storage pointers.
const ALLOCATOR: u32 = 8;
const FIRST: u32 = 0xc;
const LAST: u32 = 0x10;
const END: u32 = 0x14;

/// The checked iterators: `end()` (`0065f550`) and `begin()` (`0044a170`) (`thiscall`, one word:
/// the iterator they fill; they answer its address), the iterator made again from another's two
/// words (`0065ded0`, `thiscall`: the result and the words) and `operator!=` (`0065dfd0`,
/// `thiscall`: the other; answers a byte).
const VECTOR_END: u32 = 0x0065_f550;
const VECTOR_BEGIN: u32 = 0x0044_a170;
const MAKE_ITERATOR: u32 = 0x0065_ded0;
const ITERATORS_DIFFER: u32 = 0x0065_dfd0;
/// The iterator's proxy test (`005ca4f0`, `thiscall`; answers a byte), its owner (`0060b980`,
/// `thiscall`: 0 without a proxy, else the vector) and its base constructor (`0044dee0`,
/// `thiscall`).
const ITERATOR_HAS_PROXY: u32 = 0x005c_a4f0;
const ITERATOR_OWNER: u32 = 0x0060_b980;
const ITERATOR_BASE_CONSTRUCT: u32 = 0x0044_dee0;
/// `_invalid_parameter_noinfo` (no words; it reports and comes back).
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// `operator new` (cdecl: the size) and `operator delete` (cdecl: the block).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The vector's length error (`0065f640`, no words; it throws in the game).
const LENGTH_ERROR: u32 = 0x0065_f640;
/// `std::bad_alloc`'s constructor (`0044d6c0`, `thiscall`: the message, 0), its throw information
/// (`01140ef8`) and `_CxxThrowException` (`00ec7894`, the object and the throw information).
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
/// The allocator's `max_size` (`0064e2d0`), a constant.
const MAX_SIZE: u32 = 0x0fff_ffff;
/// The most copies one write puts down (64 KB).
const COPIES_A_WRITE: u32 = 0x1000;

/// The element count between two pointers (`SAR 4` of the byte distance).
fn elements(first: u32, last: u32) -> u32 {
    ((last.wrapping_sub(first) as i32) >> 4) as u32
}

/// One 16-byte element copied from `source` to `dest` a word at a time, each read just before its
/// write, as the exe's loops copy (an overlap of the two shows as it does there).
#[inline(always)]
fn copy_element(e: &mut Engine, dest: u32, source: u32) {
    for offset in [0u32, 4, 8, 0xc] {
        let word = e.mem.u32(source.wrapping_add(offset));
        e.mem.set_u32(dest.wrapping_add(offset), word);
    }
}

/// The elements from `first` while not at `last` copied to `dest` on, forward (`0064e7f0`'s loop);
/// with `constructing`, none at 0, as the placement `operator new` answers it (`0064e9c0`'s loop).
/// Answers the end of the copies.
fn copy_elements(e: &mut Engine, first: u32, last: u32, dest: u32, constructing: bool) -> u32 {
    let (mut source, mut target) = (first, dest);
    while source != last {
        if !constructing || target != 0 {
            copy_element(e, target, source);
        }
        target = target.wrapping_add(0x10);
        source = source.wrapping_add(0x10);
    }
    target
}

/// `std::copy` of the 16-byte elements from `first` while not at `last` to `dest` on (`0064e7f0`'s
/// loop); answers `dest` plus the whole elements from `first` to `last`, as `0064e5a0` does.
fn copy_down(e: &mut Engine, first: u32, last: u32, dest: u32) -> u32 {
    let end = (elements(first, last) << 4).wrapping_add(dest);
    copy_elements(e, first, last, dest, false);
    end
}

/// The elements from `last` down while not at `first` copied to before `dest`, backward
/// (`0064e980`'s loop); answers the start of the copies.
fn copy_elements_backward(e: &mut Engine, first: u32, last: u32, dest: u32) -> u32 {
    let (mut source, mut target) = (last, dest);
    while source != first {
        source = source.wrapping_sub(0x10);
        target = target.wrapping_sub(0x10);
        copy_element(e, target, source);
    }
    target
}

/// The value at `value` copied into each element from `first` while not at `last` (`0064e680`'s
/// loop), read again for each.
fn fill_elements(e: &mut Engine, first: u32, last: u32, value: u32) {
    let mut at = first;
    while at != last {
        copy_element(e, at, value);
        at = at.wrapping_add(0x10);
    }
}

/// Whether `[a, a + a_len)` and `[b, b + b_len)` share a byte (64-bit ends: no wrapping).
fn overlaps(a: u64, a_len: u64, b: u64, b_len: u64) -> bool {
    a_len != 0 && b_len != 0 && a < b + b_len && b < a + a_len
}

/// `count` copies of the 16-byte value at `value` constructed from `first` on (`0064e710`'s loop):
/// each through the placement `operator new`, which answers its place, and copied there unless
/// that is 0, the value read again for each. The copies go down in writes of up to
/// [`COPIES_A_WRITE`] when none is at 0, none passes 4 GB and none covers the value; else one by
/// one as the exe's loop goes. Answers whether they went in writes.
fn construct_copies(e: &mut Engine, first: u32, count: u32, value: u32) -> bool {
    let bytes = u64::from(count) * 16;
    let wraps = u64::from(first) + bytes > 1 << 32;
    let covers_value = wraps || overlaps(u64::from(first), bytes, u64::from(value), 16);
    if first != 0 && !covers_value {
        let colour = e.mem.bytes(value, 16);
        let chunk = colour.repeat(count.min(COPIES_A_WRITE) as usize);
        let (mut at, mut left) = (first, count);
        while left != 0 {
            let copies = left.min(COPIES_A_WRITE);
            e.mem.write(at, &chunk[..copies as usize * 16]);
            at = at.wrapping_add(copies << 4);
            left -= copies;
        }
        return true;
    }
    let mut at = first;
    for _ in 0..count {
        if at != 0 {
            copy_element(e, at, value);
        }
        at = at.wrapping_add(0x10);
    }
    false
}

/// The 16-byte value at `value` constructed at `pointer` (`0064e8c0`): the placement
/// `operator new` answers the pointer, and the value is copied there unless it is 0. Answers the
/// place.
fn construct_one(e: &mut Engine, pointer: u32, value: u32) -> u32 {
    if pointer != 0 {
        copy_element(e, pointer, value);
    }
    pointer
}

/// The allocator `+8` of the vector at `vector`.
fn allocator_of(vector: Ptr) -> Ptr {
    Ptr::new(vector.addr().wrapping_add(ALLOCATOR))
}

// Typed from 0064dc30
/// The vector's `size()` (`thiscall`): `(last - first) >> 4`, an arithmetic shift.
pub fn size(e: &mut Engine, this: Ptr) -> u32 {
    let first = e.mem.u32(this.addr().wrapping_add(FIRST));
    let last = e.mem.u32(this.addr().wrapping_add(LAST));
    elements(first, last)
}

// Typed from 0064e300
/// The vector's `capacity()` (`thiscall`): 0 without storage, else `(end - first) >> 4`.
pub fn capacity(e: &mut Engine, this: Ptr) -> u32 {
    let first = e.mem.u32(this.addr().wrapping_add(FIRST));
    if first == 0 {
        return 0;
    }
    elements(first, e.mem.u32(this.addr().wrapping_add(END)))
}

// Typed from 0064de90
/// The vector's `max_size()` (`thiscall`): its allocator's (`0064e2d0` on +8), a constant.
pub fn max_size(_e: &mut Engine, _this: Ptr) -> u32 {
    MAX_SIZE
}

// Typed from 0064e2d0
/// The allocator's `max_size()` (`thiscall`): `0x0fffffff` (the "at least 1" test the compiler
/// kept never fails).
pub fn allocator_max_size(_e: &mut Engine, _this: Ptr) -> u32 {
    MAX_SIZE
}

// Typed from 0064db00
/// The vector's `empty()` (`thiscall`): whether its `size()` (`0064dc30`) is 0.
pub fn is_empty(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(super::FAMILY, 0x0064_dc30, size(e, this)) == 0
}

// Typed from 0064db20
/// The vector's checked `operator[]` (`thiscall`, one word): `_invalid_parameter_noinfo` when
/// `index` is not below the `size()` (`0064dc30`), then the element's address either way.
pub fn element(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    if index >= typed_call!(super::FAMILY, 0x0064_dc30, size(e, this)) {
        e.call(INVALID_PARAMETER, &[]);
    }
    (index << 4).wrapping_add(e.mem.u32(this.addr().wrapping_add(FIRST)))
}

// Typed from 0064db50
/// The image's resize of its colour vector (`thiscall`, two words: the count and the fill value's
/// address): the vector's `assign` (`0064dcf0`) with them.
pub fn resize_to(e: &mut Engine, this: Ptr, count: u32, value: u32) {
    typed_call!(super::FAMILY, 0x0064_dcf0, assign(e, this, count, value));
}

// Typed from 0064db70
/// The vector's `clear()` (`thiscall`), in a frame of 0x18 bytes: its `end()` and `begin()`, each
/// read out of its result, then the range `erase` (`0064dc50`) from begin to end into a result of
/// its own.
pub fn clear(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    e.with_stack(0x18, |e, locals| {
        let end_out = locals.addr();
        let begin_out = end_out + 8;
        let result = begin_out + 8;
        let at = e.call(VECTOR_END, &args![vector, end_out]).u32();
        let end = (e.mem.u32(at), e.mem.u32(at.wrapping_add(4)));
        let at = e.call(VECTOR_BEGIN, &args![vector, begin_out]).u32();
        let begin = (e.mem.u32(at), e.mem.u32(at.wrapping_add(4)));
        typed_call!(
            super::FAMILY,
            0x0064_dc50,
            erase(e, this, result, begin.0, begin.1, end.0, end.1)
        );
    });
}

// Typed from 0064dcf0
/// `assign(count, value)` of the colour vector (`thiscall`, two words: the count and the value's
/// address). The value is copied first, so one inside the vector stays as it was; the whole range
/// is erased (both iterators from `begin()` and `end()`), and `count` copies are inserted at
/// `begin()` (`0064deb0`).
pub fn assign(e: &mut Engine, this: Ptr, count: u32, value: u32) {
    let vector = this.addr();
    e.with_stack(0x40, |e, frame| {
        // The translation's frame: the value's copy at +0, then the iterators: the end at +0x10,
        // the begin at +0x18, the erase's result at +0x20, the insert's place at +0x28.
        let frame = frame.addr();
        let copy = frame;
        copy_element(e, copy, value);
        let at = e.call(VECTOR_END, &args![vector, frame + 0x10]).u32();
        let end = (e.mem.u32(at), e.mem.u32(at.wrapping_add(4)));
        let at = e.call(VECTOR_BEGIN, &args![vector, frame + 0x18]).u32();
        let begin = (e.mem.u32(at), e.mem.u32(at.wrapping_add(4)));
        let erased = frame + 0x20;
        typed_call!(
            super::FAMILY,
            0x0064_dc50,
            erase(e, this, erased, begin.0, begin.1, end.0, end.1)
        );
        let at = e.call(VECTOR_BEGIN, &args![vector, frame + 0x28]).u32();
        let (owner, place) = (e.mem.u32(at), e.mem.u32(at.wrapping_add(4)));
        typed_call!(
            super::FAMILY,
            0x0064_deb0,
            insert(e, this, owner, place, count, copy)
        );
    });
}

// Typed from 0064dc50
/// The range `erase(first, last)` of the colour vector (`thiscall`, five words: the result
/// iterator's address and the two iterators' two words each), in the translation's frame of 0x10
/// bytes: both iterators made again (`0065ded0`), and when they differ (`0065dfd0`), the elements
/// from `last` up to the vector's last copied down to `first` (`std::copy`, `0064e380`) and the
/// last pointer moved to the end of the copies; the elements past it have the empty destructor.
/// The result is the first iterator; answers its address.
pub fn erase(
    e: &mut Engine,
    this: Ptr,
    result: u32,
    first_owner: u32,
    first: u32,
    last_owner: u32,
    last: u32,
) -> u32 {
    let vector = this.addr();
    e.with_stack(0x10, |e, frame| {
        let from = frame.addr();
        let to = from + 8;
        e.call(MAKE_ITERATOR, &args![vector, from, first_owner, first]);
        e.call(MAKE_ITERATOR, &args![vector, to, last_owner, last]);
        if e.call(ITERATORS_DIFFER, &args![from, to]).bool() {
            let old_last = e.mem.u32(vector.wrapping_add(LAST));
            let (source, dest) = (e.mem.u32(to + 4), e.mem.u32(from + 4));
            let new_last = copy_down(e, source, old_last, dest);
            e.mem.set_u32(vector.wrapping_add(LAST), new_last);
        }
        let owner = e.mem.u32(from);
        e.mem.set_u32(result, owner);
        let pointer = e.mem.u32(from + 4);
        e.mem.set_u32(result.wrapping_add(4), pointer);
    });
    result
}

/// The checked iterator's two tests: it has a proxy (`005ca4f0`), and its pointer is before its
/// owner's (`0060b980`) last element (+0x10); each failure calls `_invalid_parameter_noinfo` and
/// goes on.
fn check_iterator(e: &mut Engine, this: Ptr) {
    if !e.call(ITERATOR_HAS_PROXY, &args![this]).bool() {
        e.call(INVALID_PARAMETER, &[]);
    }
    let owner = e.call(ITERATOR_OWNER, &args![this]).u32();
    let pointer = e.mem.u32(this.addr().wrapping_add(4));
    if pointer >= e.mem.u32(owner.wrapping_add(LAST)) {
        e.call(INVALID_PARAMETER, &[]);
    }
}

// Typed from 0064dda0
/// The checked iterator's `operator*` (`thiscall`): its tests (a proxy, the pointer before its
/// owner's last element; `_invalid_parameter_noinfo` on a failure), then its element pointer (+4).
pub fn iterator_read(e: &mut Engine, this: Ptr) -> u32 {
    check_iterator(e, this);
    e.mem.u32(this.addr().wrapping_add(4))
}

// Typed from 0064ddf0
/// The checked iterator's `operator++` (`thiscall`): the tests of `operator*`, then the element
/// pointer moves on 16 bytes. Answers `this`.
pub fn iterator_step(e: &mut Engine, this: Ptr) -> Ptr {
    check_iterator(e, this);
    let at = this.addr().wrapping_add(4);
    let pointer = e.mem.u32(at);
    e.mem.set_u32(at, pointer.wrapping_add(0x10));
    this
}

// Typed from 0064dbd0
/// The image's colour iterator's element (`thiscall`): the checked `operator*` (`0064dda0`).
pub fn iterator_element(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(super::FAMILY, 0x0064_dda0, iterator_read(e, this))
}

// Typed from 0064dbf0
/// The checked iterator's `operator++(int)` (`thiscall`, `RET 8`: the result iterator and the
/// unread `int`): its two words kept, the step (`0064ddf0`), the kept words written to the result.
/// Answers the result's address.
pub fn iterator_post_step(e: &mut Engine, this: Ptr, out: u32, _unused: u32) -> u32 {
    let proxy = e.mem.u32(this.addr());
    let pointer = e.mem.u32(this.addr().wrapping_add(4));
    typed_call!(super::FAMILY, 0x0064_ddf0, iterator_step(e, this));
    e.mem.set_u32(out, proxy);
    e.mem.set_u32(out.wrapping_add(4), pointer);
    out
}

// Typed from 0064de50
/// The checked iterator's constructor (`thiscall`): its base's (`0064de70`). Answers `this`.
pub fn iterator_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(super::FAMILY, 0x0064_de70, iterator_base_construct(e, this));
    this
}

// Typed from 0064de70
/// The checked iterator's base constructor (`thiscall`): the iterator base's (`0044dee0`).
/// Answers `this`.
pub fn iterator_base_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(ITERATOR_BASE_CONSTRUCT, &args![this]);
    this
}

// Typed from 0064deb0
/// The vector's `insert(where, count, value)` (`thiscall`, four words: the iterator's two words,
/// the count and the value's address): `_Insert_n` (`0064df50`) with them.
pub fn insert(e: &mut Engine, this: Ptr, owner: u32, place: u32, count: u32, value: u32) {
    typed_call!(
        super::FAMILY,
        0x0064_df50,
        insert_copies(e, this, owner, place, count, value)
    );
}

// Typed from 0064dee0
/// The vector's `_Destroy(first, last)` (`thiscall`, two words): `_Destroy_range` (`0064e3f0`)
/// with its allocator, which destroys each element with the empty destructor: nothing.
pub fn destroy(_e: &mut Engine, _this: Ptr, _first: u32, _last: u32) {}

// Typed from 0064df10
/// The allocator's `deallocate(pointer, count)` (`thiscall`, two words): `operator delete` of the
/// pointer (the count is not read).
pub fn deallocate(e: &mut Engine, _this: Ptr, pointer: u32, _count: u32) {
    e.call(OPERATOR_DELETE, &args![pointer]);
}

// Typed from 0064df30
/// The allocator's `allocate(count)` (`thiscall`, one word): `_Allocate` (`0064e430`) of the count.
pub fn allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    typed_call!(super::FAMILY, 0x0064_e430, allocate_elements(e, count, 0))
}

// Typed from 0064e430
/// `_Allocate(count, 0)` (cdecl, two words; the second is not read): a count whose 16-byte size
/// does not fit in 32 bits throws `std::bad_alloc` (made in a frame of 0xC bytes, `0044d6c0`, and
/// thrown, `_CxxThrowException` with `01140ef8`, which does not return); else `operator new` of
/// the count's bytes (none for no elements).
pub fn allocate_elements(e: &mut Engine, count: u32, _unused: u32) -> u32 {
    if count != 0 && u32::MAX / count < 0x10 {
        e.with_stack(0xc, |e, exception| {
            let _: Ptr = typed_call!(
                crate::lockfree::FAMILY,
                0x0044_d6c0,
                crate::lockfree::library::bad_alloc_construct(e, exception, 0)
            );
            e.call(CXX_THROW_EXCEPTION, &args![exception, BAD_ALLOC_THROW_INFO]);
        });
        unreachable!("_CxxThrowException does not return (00ec7894)");
    }
    e.call(OPERATOR_NEW, &args![count << 4]).u32()
}

// Typed from 0064df50
/// The vector's `_Insert_n(where, count, value)` (`thiscall`, four words: the iterator's proxy,
/// not read, its element pointer, the count and the value's address). Nothing for no copies; the
/// length error (`0065f640`) when they do not fit under `max_size()`. Without room for them, new
/// storage (`0064df30`) of half again the capacity (none when that passes `max_size()`), at least
/// the size with the copies, takes the elements before `where`, the copies and the elements from
/// `where` (`0064e480`, `0064e340`, `0064e480`); the old storage, when there is one, is freed
/// (`0064df10`; its elements have the empty destructor) and the three pointers set. With room, the
/// value is copied into a local first (the translation's frame of 0x10 bytes): when fewer elements
/// follow `where` than go in, those move up past the copies (`0064e480`), the copies past the old
/// last are made (`0064e340`), the last pointer moves, and the copies' place before it is filled
/// (`0064e4b0`); else the last `count` elements are copied past the end (`0064e480`), the last
/// pointer moves, the rest moves back (`0064e4e0`) and the gap is filled (`0064e4b0`).
pub fn insert_copies(e: &mut Engine, this: Ptr, _owner: u32, place: u32, count: u32, value: u32) {
    let vector = this.addr();
    let field = |offset: u32| vector.wrapping_add(offset);
    let room = typed_call!(super::FAMILY, 0x0064_e300, capacity(e, this));
    if count == 0 {
        return;
    }
    let held = typed_call!(super::FAMILY, 0x0064_dc30, size(e, this));
    if typed_call!(super::FAMILY, 0x0064_de90, max_size(e, this)).wrapping_sub(held) < count {
        e.call(LENGTH_ERROR, &[]);
        return;
    }
    if room < typed_call!(super::FAMILY, 0x0064_dc30, size(e, this)).wrapping_add(count) {
        let half = room >> 1;
        let mut new_room =
            if typed_call!(super::FAMILY, 0x0064_de90, max_size(e, this)).wrapping_sub(half) < room
            {
                0
            } else {
                half.wrapping_add(room)
            };
        let needed = typed_call!(super::FAMILY, 0x0064_dc30, size(e, this)).wrapping_add(count);
        if new_room < needed {
            new_room = typed_call!(super::FAMILY, 0x0064_dc30, size(e, this)).wrapping_add(count);
        }
        let storage = typed_call!(
            super::FAMILY,
            0x0064_df30,
            allocate(e, allocator_of(this), new_room)
        );
        let first = e.mem.u32(field(FIRST));
        let next = typed_call!(
            super::FAMILY,
            0x0064_e480,
            ucopy(e, this, first, place, storage)
        );
        let next = typed_call!(
            super::FAMILY,
            0x0064_e340,
            ufill(e, this, next, count, value)
        );
        let last = e.mem.u32(field(LAST));
        typed_call!(
            super::FAMILY,
            0x0064_e480,
            ucopy(e, this, place, last, next)
        );
        let total = typed_call!(super::FAMILY, 0x0064_dc30, size(e, this)).wrapping_add(count);
        let first = e.mem.u32(field(FIRST));
        if first != 0 {
            let end = e.mem.u32(field(END));
            typed_call!(
                super::FAMILY,
                0x0064_df10,
                deallocate(e, allocator_of(this), first, elements(first, end))
            );
        }
        e.mem
            .set_u32(field(END), (new_room << 4).wrapping_add(storage));
        e.mem
            .set_u32(field(LAST), (total << 4).wrapping_add(storage));
        e.mem.set_u32(field(FIRST), storage);
        return;
    }
    e.with_stack(0x10, |e, copy| {
        let copy = copy.addr();
        let span = count << 4;
        copy_element(e, copy, value);
        let last = e.mem.u32(field(LAST));
        if elements(place, last) < count {
            typed_call!(
                super::FAMILY,
                0x0064_e480,
                ucopy(e, this, place, last, span.wrapping_add(place))
            );
            let last = e.mem.u32(field(LAST));
            let extra = count.wrapping_sub(elements(place, last));
            typed_call!(
                super::FAMILY,
                0x0064_e340,
                ufill(e, this, last, extra, copy)
            );
            let last = e.mem.u32(field(LAST)).wrapping_add(span);
            e.mem.set_u32(field(LAST), last);
            typed_call!(
                super::FAMILY,
                0x0064_e4b0,
                fill_range(e, place, last.wrapping_sub(span), copy)
            );
        } else {
            let moved = last.wrapping_sub(span);
            let new_last = typed_call!(
                super::FAMILY,
                0x0064_e480,
                ucopy(e, this, moved, last, last)
            );
            e.mem.set_u32(field(LAST), new_last);
            typed_call!(
                super::FAMILY,
                0x0064_e4e0,
                copy_backward(e, place, moved, last)
            );
            typed_call!(
                super::FAMILY,
                0x0064_e4b0,
                fill_range(e, place, span.wrapping_add(place), copy)
            );
        }
    });
}

// Typed from 0064e340
/// The vector's `_Ufill(first, count, value)` (`thiscall`, three words): `count` copies of the
/// value constructed from `first` on (`uninitialized_fill_n`, `0064e550`). Answers the end of the
/// copies.
pub fn ufill(e: &mut Engine, _this: Ptr, first: u32, count: u32, value: u32) -> u32 {
    construct_copies(e, first, count, value);
    (count << 4).wrapping_add(first)
}

// Typed from 0064e550
/// `uninitialized_fill_n(first, count, value, allocator)` (cdecl, four words): its fill loop
/// (`0064e710`) after the pointer category tag, which it does not read.
pub fn uninitialized_fill_n(e: &mut Engine, first: u32, count: u32, value: u32, _allocator: u32) {
    construct_copies(e, first, count, value);
}

// Typed from 0064e710
/// The fill loop of `uninitialized_fill_n` (cdecl, six words; the two tags are not read): `count`
/// copies of the value constructed from `first` on, each with the allocator's `construct`
/// (`0064e7d0`).
pub fn fill_n_loop(
    e: &mut Engine,
    first: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag: u32,
    _checked: u32,
) {
    construct_copies(e, first, count, value);
}

// Typed from 0064e7d0
/// The allocator's `construct(pointer, value)` (`thiscall`, two words): `_Construct` (`0064e8c0`).
/// Answers its place.
pub fn construct(e: &mut Engine, _this: Ptr, pointer: u32, value: u32) -> u32 {
    construct_one(e, pointer, value)
}

// Typed from 0064e8c0
/// `_Construct(pointer, value)` (cdecl, two words): the placement `operator new` (`006e6da0`),
/// which answers the pointer; unless that is 0, the 16-byte value copied there. Answers the place.
pub fn construct_at(e: &mut Engine, pointer: u32, value: u32) -> u32 {
    construct_one(e, pointer, value)
}

// Typed from 0064e380
/// `std::copy(first, last, dest)` of the checked library (cdecl, three words): after the tags and
/// the unchecked pointers, which answer what they are given, its random-access form (`0064e5a0`).
/// Answers `dest` plus the whole elements from `first` to `last`.
pub fn copy(e: &mut Engine, first: u32, last: u32, dest: u32) -> u32 {
    copy_down(e, first, last, dest)
}

// Typed from 0064e5a0
/// The copy's random-access form (cdecl, six words: first, last, dest and three tags that are not
/// read): the copy loop (`0064e7f0`) into `dest`. Answers `dest` plus the whole elements from
/// `first` to `last`.
pub fn copy_random_access(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _category: u32,
    _tag: u32,
    _checked: u32,
) -> u32 {
    copy_down(e, first, last, dest)
}

// Typed from 0064e7f0
/// The copy loop (cdecl, six words; the three tags are not read): each 16-byte element from
/// `first` while not at `last` copied to `dest` on. Answers the end of the copies.
pub fn copy_loop(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _category: u32,
    _tag: u32,
    _checked: u32,
) -> u32 {
    copy_elements(e, first, last, dest, false)
}

// Typed from 0064e3f0
/// `_Destroy_range(first, last, allocator)` (cdecl, three words): its loop (`0064e600`) after the
/// pointer category tag; every element's destructor is empty, so nothing.
pub fn destroy_range(_e: &mut Engine, _first: u32, _last: u32, _allocator: u32) {}

// Typed from 0064e600
/// The destroy loop (cdecl, four words; the tag is not read): the allocator's `destroy`
/// (`0065e9a0`, which calls only the empty `0040fbe0`) of each element: nothing.
pub fn destroy_loop(_e: &mut Engine, _first: u32, _last: u32, _allocator: u32, _tag: u32) {}

// Typed from 0064e480
/// The vector's `_Ucopy(first, last, dest)` (`thiscall`, three words): `uninitialized_copy`
/// (`0064e630`) with its allocator. Answers the end of the copies.
pub fn ucopy(e: &mut Engine, _this: Ptr, first: u32, last: u32, dest: u32) -> u32 {
    copy_elements(e, first, last, dest, true)
}

// Typed from 0064e630
/// `uninitialized_copy(first, last, dest, allocator)` (cdecl, four words): after the tag and the
/// unchecked pointers, its dispatch (`0064e840`). Answers the end of the copies.
pub fn uninitialized_copy(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _allocator: u32,
) -> u32 {
    copy_elements(e, first, last, dest, true)
}

// Typed from 0064e840
/// The uninitialized copy's dispatch (cdecl, six words; the two tags are not read): the checked
/// form (`0064e920`) of the first four. Answers the end of the copies.
pub fn uninitialized_copy_dispatch(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _allocator: u32,
    _tag: u32,
    _checked: u32,
) -> u32 {
    copy_elements(e, first, last, dest, true)
}

// Typed from 0064e920
/// The checked library's `uninitialized_copy` (cdecl, four words): after the tag and the unchecked
/// pointers, its loop (`0064e9c0`). Answers the end of the copies.
pub fn uninitialized_copy_checked(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _allocator: u32,
) -> u32 {
    copy_elements(e, first, last, dest, true)
}

// Typed from 0064e9c0
/// The uninitialized copy loop (cdecl, six words; the two tags are not read): a copy of each
/// element from `first` while not at `last` constructed at `dest` on (the allocator's `construct`,
/// `0064e7d0`: none at 0). Answers the end of the copies.
pub fn uninitialized_copy_loop(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _allocator: u32,
    _tag: u32,
    _checked: u32,
) -> u32 {
    copy_elements(e, first, last, dest, true)
}

// Typed from 0064e4b0
/// `std::fill(first, last, value)` of the checked library (cdecl, three words): after the unchecked
/// pointers, its loop (`0064e680`).
pub fn fill_range(e: &mut Engine, first: u32, last: u32, value: u32) {
    fill_elements(e, first, last, value);
}

// Typed from 0064e680
/// The fill loop (cdecl, three words): the 16-byte value copied into each element from `first`
/// while not at `last`, read again for each.
pub fn fill_loop(e: &mut Engine, first: u32, last: u32, value: u32) {
    fill_elements(e, first, last, value);
}

// Typed from 0064e4e0
/// `std::copy_backward(first, last, dest)` of the checked library (cdecl, three words): after the
/// tags and the unchecked pointers, its dispatch (`0064e6c0`): the elements from `last` down to
/// `first` copied to before `dest`.
pub fn copy_backward(e: &mut Engine, first: u32, last: u32, dest: u32) {
    copy_elements_backward(e, first, last, dest);
}

// Typed from 0064e6c0
/// The backward copy's dispatch (cdecl, six words: first, last, dest, the category byte and two
/// tags, not read): after the tag, its random-access form (`0064e860`).
pub fn copy_backward_dispatch(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _category: u32,
    _tag: u32,
    _checked: u32,
) {
    copy_elements_backward(e, first, last, dest);
}

// Typed from 0064e860
/// The backward copy's random-access form (cdecl, six words; the three tags are not read): the
/// backward loop (`0064e980`) to before `dest`. Answers `dest` less the whole elements from
/// `first` to `last`.
pub fn copy_backward_random_access(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _category: u32,
    _tag: u32,
    _checked: u32,
) -> u32 {
    let start = dest.wrapping_sub(elements(first, last) << 4);
    copy_elements_backward(e, first, last, dest);
    start
}

// Typed from 0064e980
/// The backward copy loop (cdecl, six words; the three tags are not read): each element from
/// `last` down while not at `first` copied to before `dest`. Answers the start of the copies.
pub fn copy_backward_loop(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _category: u32,
    _tag: u32,
    _checked: u32,
) -> u32 {
    copy_elements_backward(e, first, last, dest)
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0064_dc30, size(Ptr) -> u32),
        entry!(0x0064_e300, capacity(Ptr) -> u32),
        entry!(0x0064_de90, max_size(Ptr) -> u32),
        entry!(0x0064_e2d0, allocator_max_size(Ptr) -> u32),
        entry!(0x0064_db00, is_empty(Ptr) -> bool),
        entry!(0x0064_db20, element(Ptr, u32) -> u32),
        entry!(0x0064_db50, resize_to(Ptr, u32, u32)),
        entry!(0x0064_db70, clear(Ptr)),
        entry!(0x0064_dda0, iterator_read(Ptr) -> u32),
        entry!(0x0064_ddf0, iterator_step(Ptr) -> Ptr),
        entry!(0x0064_dbd0, iterator_element(Ptr) -> u32),
        entry!(0x0064_dbf0, iterator_post_step(Ptr, u32, u32) -> u32),
        entry!(0x0064_de50, iterator_construct(Ptr) -> Ptr),
        entry!(0x0064_de70, iterator_base_construct(Ptr) -> Ptr),
        entry!(0x0064_deb0, insert(Ptr, u32, u32, u32, u32)),
        entry!(0x0064_dee0, destroy(Ptr, u32, u32)),
        entry!(0x0064_df10, deallocate(Ptr, u32, u32)),
        entry!(0x0064_df30, allocate(Ptr, u32) -> u32),
        entry!(0x0064_e430, allocate_elements(u32, u32) -> u32),
        entry!(0x0064_df50, insert_copies(Ptr, u32, u32, u32, u32)),
        entry!(0x0064_e340, ufill(Ptr, u32, u32, u32) -> u32),
        entry!(0x0064_e550, uninitialized_fill_n(u32, u32, u32, u32)),
        entry!(0x0064_e710, fill_n_loop(u32, u32, u32, u32, u32, u32)),
        entry!(0x0064_e7d0, construct(Ptr, u32, u32) -> u32),
        entry!(0x0064_e8c0, construct_at(u32, u32) -> u32),
        entry!(0x0064_e380, copy(u32, u32, u32) -> u32),
        entry!(0x0064_e5a0, copy_random_access(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0064_e7f0, copy_loop(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0064_e3f0, destroy_range(u32, u32, u32)),
        entry!(0x0064_e600, destroy_loop(u32, u32, u32, u32)),
        entry!(0x0064_e480, ucopy(Ptr, u32, u32, u32) -> u32),
        entry!(0x0064_e630, uninitialized_copy(u32, u32, u32, u32) -> u32),
        entry!(0x0064_e840, uninitialized_copy_dispatch(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0064_e920, uninitialized_copy_checked(u32, u32, u32, u32) -> u32),
        entry!(0x0064_e9c0, uninitialized_copy_loop(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0064_e4b0, fill_range(u32, u32, u32)),
        entry!(0x0064_e680, fill_loop(u32, u32, u32)),
        entry!(0x0064_e4e0, copy_backward(u32, u32, u32)),
        entry!(0x0064_e6c0, copy_backward_dispatch(u32, u32, u32, u32, u32, u32)),
        entry!(0x0064_e860, copy_backward_random_access(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0064_e980, copy_backward_loop(u32, u32, u32, u32, u32, u32) -> u32),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The test colour's four words.
    const WORDS: [u32; 4] = [0x3f80_0000, 0x7fc0_1234, 0x8000_0000, 1];

    /// The test colour at `at`.
    fn put_colour(e: &mut Engine, at: u32) {
        for (k, word) in (0u32..).zip(WORDS) {
            e.mem.set_u32(at + 4 * k, word);
        }
    }

    /// The words from `first` on, `count` copies' worth.
    fn copies(e: &Engine, first: u32, count: u32) -> Vec<u32> {
        (0..4 * count)
            .map(|k| e.mem.u32(first.wrapping_add(4 * k)))
            .collect()
    }

    /// The copies go down in writes unless one would be at 0, pass 4 GB or cover the value: each of
    /// those alone, with the copies the exe's loop makes either way.
    #[test]
    fn the_copies_go_down_in_writes_unless_a_guard_says_not() {
        // The plain cases: more than one write's worth, fewer, one.
        for count in [COPIES_A_WRITE * 3 + 5, 7, 1] {
            let mut e = Engine::new();
            let value = e.mem.alloc(16);
            put_colour(&mut e, value);
            let first = e.mem.alloc(16 * count);
            assert!(construct_copies(&mut e, first, count, value));
            assert_eq!(copies(&e, first, count), WORDS.repeat(count as usize));
        }
        // The value inside the first copy's second half: the first copy writes the colour's first
        // half over it, and each later copy is that (one by one).
        let mut e = Engine::new();
        let first = e.mem.alloc(16 * 4);
        let value = first + 8;
        put_colour(&mut e, value);
        assert!(!construct_copies(&mut e, first, 4, value));
        let mut expected = WORDS.to_vec();
        for _ in 1..4 {
            expected.extend([WORDS[2], WORDS[3], WORDS[2], WORDS[3]]);
        }
        assert_eq!(copies(&e, first, 4), expected);
        // The value half before the first copy: each word read just before its write, so the
        // first copy's second half is its own first half.
        let mut e = Engine::new();
        let block = e.mem.alloc(16 * 4);
        let (value, first) = (block, block + 8);
        put_colour(&mut e, value);
        assert!(!construct_copies(&mut e, first, 2, value));
        assert_eq!(copies(&e, first, 2), [WORDS[0], WORDS[1]].repeat(4));
        // A copy at 0 is left out, the others made one by one.
        let mut e = Engine::new();
        let value = e.mem.alloc(16);
        put_colour(&mut e, value);
        e.map(0, 0x1000);
        assert!(!construct_copies(&mut e, 0, 3, value));
        assert_eq!(copies(&e, 0, 1), vec![0; 4]);
        assert_eq!(copies(&e, 0x10, 2), WORDS.repeat(2));
        // Copies past 4 GB wrap to 0, which is left out, one by one.
        let mut e = Engine::new();
        let value = e.mem.alloc(16);
        put_colour(&mut e, value);
        e.map(0xffff_f000, 0x1000);
        e.map(0, 0x1000);
        assert!(!construct_copies(&mut e, 0xffff_fff0, 3, value));
        assert_eq!(copies(&e, 0xffff_fff0, 1), WORDS.to_vec());
        assert_eq!(copies(&e, 0, 1), vec![0; 4]);
        assert_eq!(copies(&e, 0x10, 1), WORDS.to_vec());
    }
}
