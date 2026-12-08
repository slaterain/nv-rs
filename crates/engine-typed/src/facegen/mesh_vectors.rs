//! The FaceGen SDK's plain mesh vectors (fgD1): the library's `std::vector` code over elements with
//! no constructor of their own that the SDK's meshes, morphs and files instantiate: bytes, words
//! (4 bytes), float pairs (8 bytes, the texture coordinates), triples (12 bytes, the vertices) and
//! quads (16 bytes, the faces). Their `resize`, `erase`, `_Insert_n`, `insert`, `push_back`,
//! `clear`, `operator=`, copy constructors, buys and tidies, the checked iterators they make, and
//! the library helpers under them (the copies forward and backward, the null-skipping copies and
//! fills, the allocations and the length error).
//!
//! The vector is 0x18 bytes: its container proxy at +0 (a word that points back at the vector),
//! its allocator at +8, and its first, last and end pointers at +0xC, +0x10 and +0x14. A checked
//! iterator is two words, the proxy and the element pointer; a failed check calls
//! `_invalid_parameter_noinfo` and the code goes on. Element counts come from byte spans as the
//! exe makes them: a signed shift for the sizes that are powers of two, a signed division by 12
//! for the triples.
//!
//! Every function here calls the others through `typed_call!`, as the exe calls them, with the
//! words the translations pass (0 for the library's tag words, which the exe copies from
//! uninitialized stack bytes and no callee reads). What stays by address: the memory manager's
//! allocation and free (`00aa3e40`, `00aa4060`, hooks of the heap replacer), the proxy's
//! allocation (`0044d670`), the other vectors' allocations (`0065fa30`, `0065e310`, `0065e3a0`,
//! `0064e430`) and buy (`0065cfd0`), the vector bases (`0065dc90`, `00ad33c0`), the length error
//! of the other sizes (`0065f640`), `memmove_s`, `_invalid_parameter_noinfo`, and the exception's
//! construction and `_CxxThrowException`. The exe's empty walks over elements that go (the plain
//! elements' destructors are empty) are left out: the vectors only ever hold whole elements, so
//! each walk ends where it starts its last step.
//!
//! **Floats.** Nothing is computed. The float pairs' fills, null-skipping copies and the value the
//! pairs' insert reads are `FLD`/`FSTP` copies, which quiet a signalling NaN
//! ([`x87_quiet_bits`]), on every thread alike; every other copy is by words.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The vector's proxy, allocator, first, last and end pointers.
const PROXY: u32 = 0;
const ALLOCATOR: u32 = 8;
const FIRST: u32 = 0xc;
const LAST: u32 = 0x10;
const END: u32 = 0x14;

/// `_invalid_parameter_noinfo` (no words).
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// The container proxy's allocation (`cdecl`: the count and a hint).
const ALLOCATE_PROXY: u32 = 0x0044_d670;
/// The memory manager (`011f6238`), its allocation (`thiscall`: the size) and free (`thiscall`:
/// the block).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
/// The allocations of the bytes, triples, pairs and quads (`cdecl`: the count and a hint).
const ALLOCATE_BYTES: u32 = 0x0065_fa30;
const ALLOCATE_TRIPLES: u32 = 0x0065_e310;
const ALLOCATE_PAIRS: u32 = 0x0065_e3a0;
const ALLOCATE_QUADS: u32 = 0x0064_e430;
/// The triples' and the words' vector bases (`thiscall`: the allocator's word, which the exe
/// pushes as `this`) and the triples' buy (`thiscall`: the count; answers `AL`).
const TRIPLES_BASE: u32 = 0x0065_dc90;
const WORDS_BASE: u32 = 0x00ad_33c0;
const BUY_TRIPLES: u32 = 0x0065_cfd0;
/// The length error of the triples, pairs and quads (no words; it throws in the game).
const LENGTH_ERROR: u32 = 0x0065_f640;
/// `memmove_s` (`cdecl`: the destination, its size, the source, the count).
const MEMMOVE_S: u32 = 0x00ec_7ce3;
/// `std::bad_alloc` for a words count whose bytes overflow: the exception base's constructor
/// (`thiscall`: the address of the message pointer), the vtable it then gets and the throw
/// information; `_CxxThrowException` (the object and the throw information).
const EXCEPTION_CONSTRUCT: u32 = 0x00ec_78f1;
const BAD_ALLOC_VTABLE: u32 = 0x0101_76f8;
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
/// The length error's text `"vector<T> too long"`, the string's constructor from text
/// (`thiscall`: the text), the error's constructor (`thiscall`: the string's address), the vtable
/// it then gets and the throw information.
const TOO_LONG_TEXT: u32 = 0x0101_73c4;
const STRING_FROM_TEXT: u32 = 0x0044_a4c0;
const LENGTH_ERROR_CONSTRUCT: u32 = 0x0044_a310;
const LENGTH_ERROR_VTABLE: u32 = 0x0101_73dc;
const LENGTH_ERROR_THROW_INFO: u32 = 0x0114_0cb0;

/// How an element count comes from a byte span: a signed shift or a signed division.
#[derive(Clone, Copy)]
pub(super) enum Size {
    Shift(u32),
    Divide(u32),
}

const WORDS: Size = Size::Shift(2);
const PAIRS: Size = Size::Shift(3);
const TRIPLES: Size = Size::Divide(0xc);
const QUADS: Size = Size::Shift(4);

impl Size {
    pub(super) fn bytes(self) -> u32 {
        match self {
            Size::Shift(shift) => 1 << shift,
            Size::Divide(size) => size,
        }
    }

    pub(super) fn count(self, span: u32) -> u32 {
        match self {
            Size::Shift(shift) => ((span as i32) >> shift) as u32,
            Size::Divide(size) => (span as i32).wrapping_div(size as i32) as u32,
        }
    }
}

/// The word at `offset` of the vector at `vector`.
fn field(e: &Engine, vector: u32, offset: u32) -> u32 {
    e.mem.u32(vector.wrapping_add(offset))
}

fn set_field(e: &mut Engine, vector: u32, offset: u32, value: u32) {
    e.mem.set_u32(vector.wrapping_add(offset), value);
}

/// The first, last and end pointers cleared.
fn clear_pointers(e: &mut Engine, vector: u32) {
    for offset in [FIRST, LAST, END] {
        set_field(e, vector, offset, 0);
    }
}

/// A failed debug check when `ok` is false.
pub(super) fn check(e: &mut Engine, ok: bool) {
    if !ok {
        e.call(INVALID_PARAMETER, &[]);
    }
}

/// The checked iterator the exe makes for `pointer` in the vector at `vector`: the pointer must lie
/// within its elements (`first <= pointer <= last`, the vector not null). Answers the proxy word.
pub(super) fn checked(e: &mut Engine, vector: u32, pointer: u32) -> u32 {
    let ok = vector != 0 && field(e, vector, FIRST) <= pointer && pointer <= field(e, vector, LAST);
    check(e, ok);
    field(e, vector, PROXY)
}

/// The vector's size (last minus first, in elements).
pub(super) fn size_of(e: &Engine, vector: u32, size: Size) -> u32 {
    size.count(field(e, vector, LAST).wrapping_sub(field(e, vector, FIRST)))
}

/// The vector's capacity (end minus first, in elements), 0 without storage.
pub(super) fn capacity_of(e: &Engine, vector: u32, size: Size) -> u32 {
    let first = field(e, vector, FIRST);
    if first == 0 {
        return 0;
    }
    size.count(field(e, vector, END).wrapping_sub(first))
}

/// The capacity the insert grows to: half as much again, none when that passes the maximum, and
/// at least `needed`.
pub(super) fn grown_capacity(capacity: u32, maximum: u32, needed: u32) -> u32 {
    let grown = if maximum.wrapping_sub(capacity >> 1) < capacity {
        0
    } else {
        (capacity >> 1).wrapping_add(capacity)
    };
    grown.max(needed)
}

/// A new container proxy pointing back at `vector` (null when the allocation fails), stored at +0.
fn make_proxy(e: &mut Engine, vector: u32) {
    let proxy = e.call(ALLOCATE_PROXY, &args![1u32, 0u32]).u32();
    if proxy != 0 {
        e.mem.set_u32(proxy, vector);
    }
    set_field(e, vector, PROXY, proxy);
}

/// `words` words of an element copied from `from` to `to`, each read and then written; as
/// `FLD`/`FSTP` when `floats`.
fn copy_element(e: &mut Engine, to: u32, from: u32, words: u32, floats: bool) {
    for i in 0..words {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        let word = if floats { x87_quiet_bits(word) } else { word };
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// The copy of the elements from `first` while not at `last` to `destination` on, by words;
/// answers `destination` plus the elements of the span.
fn copy_forward(e: &mut Engine, first: u32, last: u32, destination: u32, size: Size) -> u32 {
    let bytes = size.bytes();
    let end = size
        .count(last.wrapping_sub(first))
        .wrapping_mul(bytes)
        .wrapping_add(destination);
    let (mut from, mut to) = (first, destination);
    while from != last {
        copy_element(e, to, from, bytes / 4, false);
        to = to.wrapping_add(bytes);
        from = from.wrapping_add(bytes);
    }
    end
}

/// The copy of the elements from `last` down to `first` so they end at `destination`, by words;
/// answers `destination` less the elements of the span.
fn copy_backward(e: &mut Engine, first: u32, last: u32, destination: u32, size: Size) -> u32 {
    let bytes = size.bytes();
    let start = destination.wrapping_sub(size.count(last.wrapping_sub(first)).wrapping_mul(bytes));
    let (mut from, mut to) = (last, destination);
    while from != first {
        from = from.wrapping_sub(bytes);
        to = to.wrapping_sub(bytes);
        copy_element(e, to, from, bytes / 4, false);
    }
    start
}

/// The uninitialized copy of the elements from `first` while not at `last` to `destination` on,
/// a slot at 0 left out; answers the destination's end.
fn construct_copies(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    bytes: u32,
    floats: bool,
) -> u32 {
    let (mut from, mut to) = (first, destination);
    while from != last {
        if to != 0 {
            copy_element(e, to, from, bytes / 4, floats);
        }
        to = to.wrapping_add(bytes);
        from = from.wrapping_add(bytes);
    }
    to
}

/// `count` copies of the element at `value` constructed from `destination` on, a slot at 0 left
/// out; the value is read again for each copy.
fn construct_fill(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    bytes: u32,
    floats: bool,
) {
    let mut to = destination;
    for _ in 0..count {
        if to != 0 {
            copy_element(e, to, value, bytes / 4, floats);
        }
        to = to.wrapping_add(bytes);
    }
}

/// The words between `first` and `last` moved with `memmove_s` to `destination` when the signed
/// count is above 0 (`positive`) or not 0; answers the count.
fn memmove_words(e: &mut Engine, first: u32, last: u32, destination: u32, positive: bool) -> i32 {
    let count = (last.wrapping_sub(first) as i32) >> 2;
    if (positive && count > 0) || (!positive && count != 0) {
        let bytes = (count as u32) << 2;
        e.call(MEMMOVE_S, &args![destination, bytes, first, bytes]);
    }
    count
}

// Typed from 00abbeb0
/// A checked iterator's constructor (`thiscall`: the pointer and the vector): the proxy cleared,
/// then (the pointer must lie within the vector's elements, else `_invalid_parameter_noinfo`) the
/// vector's proxy and the pointer. Answers `this`.
pub fn make_iterator(e: &mut Engine, this: Ptr, pointer: u32, vector: u32) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    let proxy = checked(e, vector, pointer);
    e.mem.set_u32(this.addr(), proxy);
    e.mem.set_u32(this.addr().wrapping_add(4), pointer);
    this
}

/// The iterators at `this` and `other` must belong to one container (a proxy that is set and the
/// same, else `_invalid_parameter_noinfo`); answers whether their pointers are equal.
fn same_pointer(e: &mut Engine, this: u32, other: u32) -> bool {
    let proxy = e.mem.u32(this);
    if proxy == 0 || proxy != e.mem.u32(other) {
        e.call(INVALID_PARAMETER, &[]);
    }
    e.mem.u32(this.wrapping_add(4)) == e.mem.u32(other.wrapping_add(4))
}

// Typed from 00abbf00
/// A checked iterator's `operator==` (`thiscall`, the other).
pub fn iterators_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    same_pointer(e, this.addr(), other.addr())
}

// Typed from 00ac0460
/// A checked iterator's `operator!=` (`thiscall`, the other): 1 when the pointers differ, else 0.
pub fn iterators_differ(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    u32::from(!same_pointer(e, this.addr(), other.addr()))
}

/// The container a checked iterator's proxy names: the word the proxy points at, 0 without one.
pub(super) fn container(e: &Engine, iterator: u32) -> u32 {
    let proxy = e.mem.u32(iterator);
    if proxy != 0 {
        e.mem.u32(proxy)
    } else {
        0
    }
}

// Typed from 00abbf50
/// A checked iterator's `operator*` (`thiscall`): the proxy must be set and the pointer below its
/// container's last pointer, else `_invalid_parameter_noinfo` (without a proxy the exe reads the
/// container's fields at address 0). Answers the pointer.
pub fn dereference(e: &mut Engine, this: Ptr) -> u32 {
    let iterator = this.addr();
    check(e, e.mem.u32(iterator) != 0);
    let owner = container(e, iterator);
    if e.mem.u32(iterator.wrapping_add(4)) >= field(e, owner, LAST) {
        e.call(INVALID_PARAMETER, &[]);
    }
    e.mem.u32(iterator.wrapping_add(4))
}

/// A checked iterator's `operator+=` over `bytes`-sized elements (`thiscall`, the count): the
/// proxy must be set, and the moved pointer must neither pass its container's last pointer nor
/// fall below its first, else `_invalid_parameter_noinfo` (without a proxy the exe reads them at
/// address 0; both are read again after a check). Answers `this`.
fn advance(e: &mut Engine, this: Ptr, count: u32, bytes: u32) -> Ptr {
    let iterator = this.addr();
    check(e, e.mem.u32(iterator) != 0);
    let moved = |e: &Engine| {
        count
            .wrapping_mul(bytes)
            .wrapping_add(e.mem.u32(iterator.wrapping_add(4)))
    };
    let owner = container(e, iterator);
    if moved(e) > field(e, owner, LAST) {
        e.call(INVALID_PARAMETER, &[]);
    } else {
        let owner = container(e, iterator);
        if moved(e) < field(e, owner, FIRST) {
            e.call(INVALID_PARAMETER, &[]);
        }
    }
    let pointer = moved(e);
    e.mem.set_u32(iterator.wrapping_add(4), pointer);
    this
}

// Typed from 00ac1000
/// A checked word iterator's `operator+=` (`thiscall`, the count). Answers `this`.
pub fn advance_words(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance(e, this, count, 4)
}

// Typed from 00ac0f40
/// A checked float pair iterator's `operator+=` (`thiscall`, the count). Answers `this`.
pub fn advance_pairs(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance(e, this, count, 8)
}

// Typed from 00ac0dc0
/// A checked triple iterator's `operator+=` (`thiscall`, the count). Answers `this`.
pub fn advance_triples(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance(e, this, count, 0xc)
}

// Typed from 00ac0e80
/// A checked quad iterator's `operator+=` (`thiscall`, the count). Answers `this`.
pub fn advance_quads(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance(e, this, count, 0x10)
}

// Typed from 00ac0b00
/// The vectors' length error (no words): a string of `"vector<T> too long"` (`0044a4c0`) in a
/// frame of 0x50 bytes, the error made from it (`0044a310`) with its vtable, and
/// `_CxxThrowException`, which does not return in the game.
pub fn throw_too_long(e: &mut Engine) {
    e.with_stack(0x50, |e, locals| {
        let text = locals.addr();
        let exception = text + 0x1c;
        e.call(STRING_FROM_TEXT, &args![text, TOO_LONG_TEXT]);
        e.call(LENGTH_ERROR_CONSTRUCT, &args![exception, text]);
        e.mem.set_u32(exception, LENGTH_ERROR_VTABLE);
        e.call(
            CXX_THROW_EXCEPTION,
            &args![exception, LENGTH_ERROR_THROW_INFO],
        );
    });
}

// Typed from 00abc0a0
/// A vector's tidy (`thiscall`): its storage, when it has some, freed through the memory manager,
/// and the first, last and end pointers cleared.
pub fn tidy(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    let first = field(e, vector, FIRST);
    if first != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, first]);
    }
    clear_pointers(e, vector);
}

// Typed from 00abc120
/// A vector's container proxy (+0) freed through the memory manager (`thiscall`).
pub fn free_proxy(e: &mut Engine, this: Ptr) {
    let proxy = field(e, this.addr(), PROXY);
    e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, proxy]);
}

// Typed from 00ac3300
/// `count` bytes from `destination` on set to the byte at `value` (`cdecl`), read again for each.
pub fn fill_bytes(e: &mut Engine, destination: u32, count: u32, value: u32) {
    let mut to = destination;
    for _ in 0..count {
        let byte = e.mem.u8(value);
        e.mem.set_u8(to, byte);
        to = to.wrapping_add(1);
    }
}

// Typed from 00ac16e0
/// The bytes' uninitialized fill (`cdecl`, four words: the destination, the count, the byte's
/// address and the allocator's, which it does not read): [`fill_bytes`].
pub fn fill_bytes_with(e: &mut Engine, destination: u32, count: u32, value: u32, _allocator: u32) {
    typed_call!(
        FAMILY,
        0x00ac_3300,
        fill_bytes(e, destination, count, value)
    );
}

// Typed from 00ac03a0
/// The byte vector's buy (`thiscall`, the count): the pointers cleared; none answers false;
/// otherwise `count` bytes allocated (`0065fa30`), the first and last pointers at them and the end
/// after them, and true. The maximum is 0xFFFFFFFF, which no count passes, so the exe's length
/// error never comes.
pub fn buy_bytes(e: &mut Engine, this: Ptr, count: u32) -> bool {
    let vector = this.addr();
    clear_pointers(e, vector);
    if count == 0 {
        return false;
    }
    let block = e.call(ALLOCATE_BYTES, &args![count, 0u32]).u32();
    set_field(e, vector, FIRST, block);
    let first = field(e, vector, FIRST);
    set_field(e, vector, LAST, first);
    let first = field(e, vector, FIRST);
    set_field(e, vector, END, first.wrapping_add(count));
    true
}

// Typed from 00abbfc0
/// The byte vector's construct-n (`thiscall`: the count and the byte's address): `count` bytes
/// bought and, when that answers true, filled with the byte and the last pointer moved past them.
pub fn construct_bytes(e: &mut Engine, this: Ptr, count: u32, value: u32) {
    if !typed_call!(FAMILY, 0x00ac_03a0, buy_bytes(e, this, count)) {
        return;
    }
    let vector = this.addr();
    let first = field(e, vector, FIRST);
    let allocator = vector.wrapping_add(ALLOCATOR);
    typed_call!(
        FAMILY,
        0x00ac_16e0,
        fill_bytes_with(e, first, count, value, allocator)
    );
    set_field(e, vector, LAST, first.wrapping_add(count));
}

// Typed from 00aba0d0
/// The byte vector's constructor from a count (`thiscall`): its container proxy, then `count` zero
/// bytes (the construct-n given a byte of 0 in a frame of 4 bytes). Answers `this`.
pub fn bytes_with_count(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    make_proxy(e, this.addr());
    e.with_stack(4, |e, zero| {
        e.mem.set_u8(zero.addr(), 0);
        let zero = zero.addr();
        typed_call!(FAMILY, 0x00ab_bfc0, construct_bytes(e, this, count, zero));
    });
    this
}

// Typed from 00aba1a0
/// The byte vector's destructor (`thiscall`): its storage freed ([`tidy`]), then its container
/// proxy given back to the memory manager.
pub fn destroy_bytes(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00ab_c0a0, tidy(e, this));
    let proxy = field(e, this.addr(), PROXY);
    e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, proxy]);
}

// Typed from 00ac1720
/// The words' allocation (`cdecl`: the count and a hint it does not read): `count` words from the
/// memory manager. A count whose bytes pass 32 bits throws `std::bad_alloc` first (in a frame of
/// 0x10 bytes: a null message pointer at +0, the exception at +4), which does not return in the
/// game.
pub fn allocate_words(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    if u32::MAX.checked_div(count).is_some_and(|most| most < 4) {
        e.with_stack(0x10, |e, locals| {
            let message = locals.addr();
            let exception = message + 4;
            e.mem.set_u32(message, 0);
            e.call(EXCEPTION_CONSTRUCT, &args![exception, message]);
            e.mem.set_u32(exception, BAD_ALLOC_VTABLE);
            e.call(CXX_THROW_EXCEPTION, &args![exception, BAD_ALLOC_THROW_INFO]);
        });
    }
    e.call(
        MEMORY_MANAGER_ALLOCATE,
        &args![MEMORY_MANAGER, count.wrapping_shl(2)],
    )
    .u32()
}

// Typed from 00abc260
/// The word vector's buy (`thiscall`, the count): the pointers cleared; none answers false; past
/// the maximum (0x3FFFFFFF) the length error ([`throw_too_long`]) and true; otherwise `count`
/// words allocated ([`allocate_words`]), the first and last pointers at them, the end after them,
/// and true.
pub fn buy_words(e: &mut Engine, this: Ptr, count: u32) -> bool {
    let vector = this.addr();
    clear_pointers(e, vector);
    if count == 0 {
        return false;
    }
    if 0x3fff_ffff < count {
        typed_call!(FAMILY, 0x00ac_0b00, throw_too_long(e));
        return true;
    }
    let block = typed_call!(FAMILY, 0x00ac_1720, allocate_words(e, count, 0u32));
    set_field(e, vector, FIRST, block);
    let first = field(e, vector, FIRST);
    set_field(e, vector, LAST, first);
    let first = field(e, vector, FIRST);
    set_field(e, vector, END, first.wrapping_add(count.wrapping_mul(4)));
    true
}

// Typed from 00aba4f0
/// The word vector's default constructor (`thiscall`): its container proxy, then a buy of no words,
/// which only clears the pointers. Answers `this`.
pub fn words_new(e: &mut Engine, this: Ptr) -> Ptr {
    make_proxy(e, this.addr());
    typed_call!(FAMILY, 0x00ab_c260, buy_words(e, this, 0u32));
    this
}

// Typed from 00ac3450
/// `count` words from `destination` on set to the word at `value` (`cdecl`), read again for each.
pub fn fill_words(e: &mut Engine, destination: u32, count: u32, value: u32) {
    let mut to = destination;
    for _ in 0..count {
        let word = e.mem.u32(value);
        e.mem.set_u32(to, word);
        to = to.wrapping_add(4);
    }
}

// Typed from 00ac0ab0
/// The words' uninitialized fill (`thiscall`, `this` not read; three words: the destination, the
/// count, the value's address): [`fill_words`]. Answers the destination's end.
pub fn fill_words_at(e: &mut Engine, _this: u32, destination: u32, count: u32, value: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3450,
        fill_words(e, destination, count, value)
    );
    destination.wrapping_add(count.wrapping_mul(4))
}

// Typed from 00ac13c0
/// The words from `first` to `last` moved to `destination` (`cdecl`; `memmove_s` when the signed
/// count is above 0). Answers the destination's end.
pub fn move_words(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    let count = memmove_words(e, first, last, destination, true);
    destination.wrapping_add((count as u32).wrapping_mul(4))
}

// Typed from 00ac1440
/// The words from `first` to `last` moved so they end at `destination` (`cdecl`; `memmove_s` when
/// the signed count is above 0). Answers the moved block's start.
pub fn move_words_backward(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    let count = (last.wrapping_sub(first) as i32) >> 2;
    let start = destination.wrapping_sub((count as u32).wrapping_mul(4));
    memmove_words(e, first, last, start, true);
    start
}

// Typed from 00ac35d0
/// The words' copy (`cdecl`, four words: first, last, the destination and the allocator, which it
/// does not read): moved with `memmove_s` when the count is not 0. Answers the destination's end.
pub fn move_words_to(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _allocator: u32,
) -> u32 {
    let count = memmove_words(e, first, last, destination, false);
    destination.wrapping_add((count as u32).wrapping_mul(4))
}

// Typed from 00ac2060
/// The words' copy between two checked iterators (`cdecl`, six words: the first iterator's proxy
/// and pointer, the last one's, the destination and the allocator): as [`move_words_to`] over the
/// two pointers. Answers the destination's end.
pub fn move_words_between(
    e: &mut Engine,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
    destination: u32,
    _allocator: u32,
) -> u32 {
    let count = memmove_words(e, first, last, destination, false);
    destination.wrapping_add((count as u32).wrapping_mul(4))
}

// Typed from 00ac1170
/// The triples from `first` to `last` copied forward to `destination` (`cdecl`). Answers the
/// destination's end.
pub fn copy_triples(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    copy_forward(e, first, last, destination, TRIPLES)
}

// Typed from 00ac2c20
/// The triples' forward copy with the library's three tag words (`cdecl`, six words), which it does
/// not read. Answers the destination's end.
pub fn copy_triples_tagged(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_4: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    copy_forward(e, first, last, destination, TRIPLES)
}

// Typed from 00ac1220
/// The quads from `first` to `last` copied forward to `destination` (`cdecl`). Answers the
/// destination's end.
pub fn copy_quads(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    copy_forward(e, first, last, destination, QUADS)
}

// Typed from 00ac12d0
/// The float pairs from `first` to `last` copied forward to `destination` as words (`cdecl`).
/// Answers the destination's end.
pub fn copy_pairs(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    copy_forward(e, first, last, destination, PAIRS)
}

// Typed from 00ac1a50
/// The triples from `first` to `last` copied backward so they end at `destination` (`cdecl`, six
/// words: three tags it does not read). Answers the block's new start.
pub fn copy_triples_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_4: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    copy_backward(e, first, last, destination, TRIPLES)
}

// Typed from 00ac1bf0
/// The quads' backward copy (`cdecl`, six words: three tags it does not read). Answers the block's
/// new start.
pub fn copy_quads_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_4: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    copy_backward(e, first, last, destination, QUADS)
}

// Typed from 00ac1d10
/// The float pairs' backward copy as words (`cdecl`, six words: three tags it does not read).
/// Answers the block's new start.
pub fn copy_pairs_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_4: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    copy_backward(e, first, last, destination, PAIRS)
}

// Typed from 00ac1370
/// The triples' backward move (`cdecl`: first, last, the destination's end): [`copy_triples_backward`]
/// with its tag words. Answers its result.
pub fn move_triples_backward(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_1a50,
        copy_triples_backward(e, first, last, destination, 0u32, 0u32, 0u32)
    )
}

// Typed from 00ac14e0
/// The quads' backward move (`cdecl`, three words): [`copy_quads_backward`]. Answers its result.
pub fn move_quads_backward(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_1bf0,
        copy_quads_backward(e, first, last, destination, 0u32, 0u32, 0u32)
    )
}

// Typed from 00ac1530
/// The float pairs' backward move (`cdecl`, three words): [`copy_pairs_backward`]. Answers its
/// result.
pub fn move_pairs_backward(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_1d10,
        copy_pairs_backward(e, first, last, destination, 0u32, 0u32, 0u32)
    )
}

// Typed from 00ac3370
/// The triples' uninitialized copy (`cdecl`, six words: first, last, the destination, the allocator
/// and two tags, none of the last three read): each slot that is not at 0 gets its triple. Answers
/// the destination's end.
pub fn construct_triples(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    construct_copies(e, first, last, destination, 0xc, false)
}

// Typed from 00ac3820
/// The quads' uninitialized copy (`cdecl`, six words), a slot at 0 left out. Answers the
/// destination's end.
pub fn construct_quads(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    construct_copies(e, first, last, destination, 0x10, false)
}

// Typed from 00ac3900
/// The float pairs' uninitialized copy (`cdecl`, six words) by `FLD`/`FSTP`, a slot at 0 left out.
/// Answers the destination's end.
pub fn construct_pairs(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    construct_copies(e, first, last, destination, 8, true)
}

// Typed from 00ac3580
/// The triples' uninitialized copy (`cdecl`, four words): [`construct_triples`] with its tag
/// words. Answers the destination's end.
pub fn construct_triples_into(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3370,
        construct_triples(e, first, last, destination, allocator, 0u32, 0u32)
    )
}

// Typed from 00ac1af0
/// The triples' uninitialized copy past the end (`cdecl`, four words): [`construct_triples`].
/// Answers the destination's end.
pub fn construct_triples_past(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3370,
        construct_triples(e, first, last, destination, allocator, 0u32, 0u32)
    )
}

// Typed from 00ac3640
/// The quads' uninitialized copy (`cdecl`, four words): [`construct_quads`]. Answers the
/// destination's end.
pub fn construct_quads_into(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3820,
        construct_quads(e, first, last, destination, allocator, 0u32, 0u32)
    )
}

// Typed from 00ac1b70
/// The quads' uninitialized copy past the end (`cdecl`, four words): [`construct_quads`]. Answers
/// the destination's end.
pub fn construct_quads_past(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3820,
        construct_quads(e, first, last, destination, allocator, 0u32, 0u32)
    )
}

// Typed from 00ac3690
/// The float pairs' uninitialized copy (`cdecl`, four words): [`construct_pairs`]. Answers the
/// destination's end.
pub fn construct_pairs_into(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3900,
        construct_pairs(e, first, last, destination, allocator, 0u32, 0u32)
    )
}

// Typed from 00ac1c90
/// The float pairs' uninitialized copy past the end (`cdecl`, four words): [`construct_pairs`].
/// Answers the destination's end.
pub fn construct_pairs_past(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3900,
        construct_pairs(e, first, last, destination, allocator, 0u32, 0u32)
    )
}

// Typed from 00ac20d0
/// `count` copies of the triple at `value` constructed from `destination` on (`cdecl`, six words:
/// the allocator and two tags not read), a slot at 0 left out.
pub fn fill_triples(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) {
    construct_fill(e, destination, count, value, 0xc, false);
}

// Typed from 00ac21b0
/// `count` copies of the quad at `value` constructed from `destination` on (`cdecl`, six words), a
/// slot at 0 left out.
pub fn fill_quads(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) {
    construct_fill(e, destination, count, value, 0x10, false);
}

// Typed from 00ac2290
/// `count` copies of the float pair at `value` constructed from `destination` on by `FLD`/`FSTP`
/// (`cdecl`, six words), a slot at 0 left out.
pub fn fill_pairs(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) {
    construct_fill(e, destination, count, value, 8, true);
}

/// The `erase(first, last)` of the plain elements (`thiscall`: the result and the two iterators'
/// words), in a frame of 0x10 bytes: both iterators checked and made again on this vector's proxy;
/// when they differ ([`iterators_differ`]), the elements from `last` to the vector's last move down
/// to `first` (`mover`) and the last pointer becomes the end of the moved block. The result is the
/// first iterator; answers `result`.
fn erase(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    first: u32,
    last: u32,
    mover: fn(&mut Engine, u32, u32, u32) -> u32,
) -> Ptr {
    let vector = this.addr();
    let first_proxy = checked(e, vector, first);
    let last_proxy = checked(e, vector, last);
    e.with_stack(0x10, |e, iterators| {
        let begin = iterators.addr();
        let end = begin + 8;
        e.mem.set_u32(begin, first_proxy);
        e.mem.set_u32(begin + 4, first);
        e.mem.set_u32(end, last_proxy);
        e.mem.set_u32(end + 4, last);
        let (begin, end) = (Ptr::new(begin), Ptr::new(end));
        if typed_call!(FAMILY, 0x00ac_0460, iterators_differ(e, begin, end)) != 0 {
            let old_last = field(e, vector, LAST);
            let moved = mover(e, last, old_last, first);
            set_field(e, vector, LAST, moved);
        }
    });
    e.mem.set_u32(result.addr(), first_proxy);
    e.mem.set_u32(result.addr().wrapping_add(4), first);
    result
}

// Typed from 00abc180
/// The word vector's `erase(first, last)` (`thiscall`, five words), the tail moved by
/// [`move_words`]. Answers `result`.
pub fn erase_words(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    erase(e, this, result, first, last, |e, from, to, destination| {
        typed_call!(FAMILY, 0x00ac_13c0, move_words(e, from, to, destination))
    })
}

// Typed from 00aba9a0
/// The triple vector's `erase(first, last)` (`thiscall`, five words), the tail copied by
/// [`copy_triples`]. Answers `result`.
pub fn erase_triples(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    erase(e, this, result, first, last, |e, from, to, destination| {
        typed_call!(FAMILY, 0x00ac_1170, copy_triples(e, from, to, destination))
    })
}

// Typed from 00abac80
/// The quad vector's `erase(first, last)` (`thiscall`, five words), the tail copied by
/// [`copy_quads`]. Answers `result`.
pub fn erase_quads(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    erase(e, this, result, first, last, |e, from, to, destination| {
        typed_call!(FAMILY, 0x00ac_1220, copy_quads(e, from, to, destination))
    })
}

// Typed from 00abaf60
/// The float pair vector's `erase(first, last)` (`thiscall`, five words), the tail copied by
/// [`copy_pairs`]. Answers `result`.
pub fn erase_pairs(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    erase(e, this, result, first, last, |e, from, to, destination| {
        typed_call!(FAMILY, 0x00ac_12d0, copy_pairs(e, from, to, destination))
    })
}

/// The `clear()` of a vector (`thiscall`): the end iterator, then the begin one, checked, and the
/// range between them erased (`erase`) with a result of 8 bytes.
fn clear(e: &mut Engine, this: Ptr, erase: fn(&mut Engine, Ptr, Ptr, u32, u32, u32, u32)) {
    let vector = this.addr();
    let last = field(e, vector, LAST);
    let last_proxy = checked(e, vector, last);
    let first = field(e, vector, FIRST);
    let first_proxy = checked(e, vector, first);
    e.with_stack(8, |e, result| {
        erase(e, this, result, first_proxy, first, last_proxy, last);
    });
}

// Typed from 00ac2f70
/// The word vector's `clear()` (`thiscall`), through [`erase_words`].
pub fn clear_words(e: &mut Engine, this: Ptr) {
    clear(e, this, |e, this, result, a, b, c, d| {
        typed_call!(
            FAMILY,
            0x00ab_c180,
            erase_words(e, this, result, a, b, c, d)
        );
    });
}

// Typed from 00ab9cd0
/// The triple vector's `clear()` (`thiscall`), through [`erase_triples`].
pub fn clear_triples(e: &mut Engine, this: Ptr) {
    clear(e, this, |e, this, result, a, b, c, d| {
        typed_call!(
            FAMILY,
            0x00ab_a9a0,
            erase_triples(e, this, result, a, b, c, d)
        );
    });
}

// Typed from 00ab9dc0
/// The quad vector's `clear()` (`thiscall`), through [`erase_quads`].
pub fn clear_quads(e: &mut Engine, this: Ptr) {
    clear(e, this, |e, this, result, a, b, c, d| {
        typed_call!(
            FAMILY,
            0x00ab_ac80,
            erase_quads(e, this, result, a, b, c, d)
        );
    });
}

/// What differs between the `_Insert_n` instances over plain elements.
struct Insert {
    size: Size,
    maximum: u32,
    /// The words of an element, and whether they are read as floats (`FLD`/`FSTP`).
    words: u32,
    floats: bool,
    too_long: fn(&mut Engine),
    allocate: fn(&mut Engine, u32) -> u32,
    /// The copy into new storage and up past `where` (first, last, destination, allocator).
    copy: fn(&mut Engine, u32, u32, u32, u32) -> u32,
    /// The fill of new elements (vector, destination, count, the value's address) in new storage,
    /// and past the old end.
    fill: fn(&mut Engine, u32, u32, u32, u32),
    fill_past: fn(&mut Engine, u32, u32, u32, u32),
    /// The copy of the last `count` elements past the end (first, last, destination, allocator).
    copy_past: fn(&mut Engine, u32, u32, u32, u32) -> u32,
    /// The backward move of the rest (first, last, the destination's end).
    move_backward: fn(&mut Engine, u32, u32, u32) -> u32,
}

/// `_Insert_n(where, count, value)` over plain elements. Nothing for no elements; the length error
/// when they would pass the maximum. Past the capacity, new storage of half as much again (at
/// least enough) gets the elements before `where`, the copies and the rest; the old storage is
/// freed and the pointers set. Otherwise the value is read first; when fewer than `count` elements
/// follow `where`, they move up, the gap past the old end is filled from a copy of the value in a
/// frame of one element, and the elements from `where` to the old end are set; else the last
/// `count` elements are copied past the end, the rest move up and `count` elements from `where`
/// are set.
fn insert_n(e: &mut Engine, this: Ptr, at: u32, count: u32, value: u32, shape: &Insert) {
    let vector = this.addr();
    let size = shape.size;
    let bytes = size.bytes();
    let allocator = vector.wrapping_add(ALLOCATOR);
    let capacity = capacity_of(e, vector, size);
    if count == 0 {
        return;
    }
    if shape.maximum.wrapping_sub(size_of(e, vector, size)) < count {
        (shape.too_long)(e);
        return;
    }
    let needed = size_of(e, vector, size).wrapping_add(count);
    if capacity < needed {
        let new_capacity = grown_capacity(capacity, shape.maximum, needed);
        let block = (shape.allocate)(e, new_capacity);
        let first = field(e, vector, FIRST);
        let cursor = (shape.copy)(e, first, at, block, allocator);
        (shape.fill)(e, vector, cursor, count, value);
        let cursor = cursor.wrapping_add(count.wrapping_mul(bytes));
        let last = field(e, vector, LAST);
        (shape.copy)(e, at, last, cursor, allocator);
        let new_size = size_of(e, vector, size).wrapping_add(count);
        let first = field(e, vector, FIRST);
        if first != 0 {
            e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, first]);
        }
        set_field(
            e,
            vector,
            END,
            block.wrapping_add(new_capacity.wrapping_mul(bytes)),
        );
        set_field(
            e,
            vector,
            LAST,
            block.wrapping_add(new_size.wrapping_mul(bytes)),
        );
        set_field(e, vector, FIRST, block);
        return;
    }
    let after = size.count(field(e, vector, LAST).wrapping_sub(at));
    let mut element = [0u32; 4];
    for (i, word) in (0..shape.words).zip(element.iter_mut()) {
        let bits = e.mem.u32(value.wrapping_add(4 * i));
        *word = if shape.floats {
            x87_quiet_bits(bits)
        } else {
            bits
        };
    }
    let element = &element[..shape.words as usize];
    let store = |e: &mut Engine, from: u32, to: u32| {
        let mut at = from;
        while at != to {
            for (i, word) in (0u32..).zip(element) {
                e.mem.set_u32(at.wrapping_add(4 * i), *word);
            }
            at = at.wrapping_add(bytes);
        }
    };
    let span = count.wrapping_mul(bytes);
    if after < count {
        e.with_stack(bytes, |e, temporary| {
            let temporary = temporary.addr();
            for (i, word) in (0u32..).zip(element) {
                e.mem.set_u32(temporary + 4 * i, *word);
            }
            let last = field(e, vector, LAST);
            (shape.copy)(e, at, last, at.wrapping_add(span), allocator);
            let last = field(e, vector, LAST);
            let missing = count.wrapping_sub(size.count(last.wrapping_sub(at)));
            (shape.fill_past)(e, vector, last, missing, temporary);
        });
        let last = field(e, vector, LAST).wrapping_add(span);
        set_field(e, vector, LAST, last);
        store(e, at, last.wrapping_sub(span));
    } else {
        let old_last = field(e, vector, LAST);
        let tail = old_last.wrapping_sub(span);
        let new_last = (shape.copy_past)(e, tail, old_last, old_last, allocator);
        set_field(e, vector, LAST, new_last);
        (shape.move_backward)(e, at, tail, old_last);
        store(e, at, at.wrapping_add(span));
    }
}

// Typed from 00abc320
/// The word vector's `_Insert_n(where, count, value)` (`thiscall`, four words: the iterator's proxy
/// and pointer, the count and the value's address): the maximum 0x3FFFFFFF ([`throw_too_long`]),
/// the allocation [`allocate_words`], the copies [`move_words_to`], the fills [`fill_words`] and
/// [`fill_words_at`], the move [`move_words_backward`].
pub fn insert_words(e: &mut Engine, this: Ptr, _proxy: u32, at: u32, count: u32, value: u32) {
    let shape = Insert {
        size: WORDS,
        maximum: 0x3fff_ffff,
        words: 1,
        floats: false,
        too_long: |e| typed_call!(FAMILY, 0x00ac_0b00, throw_too_long(e)),
        allocate: |e, count| typed_call!(FAMILY, 0x00ac_1720, allocate_words(e, count, 0u32)),
        copy: |e, first, last, destination, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_35d0,
                move_words_to(e, first, last, destination, allocator)
            )
        },
        fill: |e, _, destination, count, value| {
            typed_call!(
                FAMILY,
                0x00ac_3450,
                fill_words(e, destination, count, value)
            );
        },
        fill_past: |e, vector, destination, count, value| {
            typed_call!(
                FAMILY,
                0x00ac_0ab0,
                fill_words_at(e, vector, destination, count, value)
            );
        },
        copy_past: |e, first, last, destination, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_35d0,
                move_words_to(e, first, last, destination, allocator)
            )
        },
        move_backward: |e, first, last, destination| {
            typed_call!(
                FAMILY,
                0x00ac_1440,
                move_words_backward(e, first, last, destination)
            )
        },
    };
    insert_n(e, this, at, count, value, &shape);
}

// Typed from 00abca90
/// The triple vector's `_Insert_n(where, count, value)` (`thiscall`, four words): the maximum
/// 0x15555555 (`0065f640`), the allocation `0065e310`, the copies [`construct_triples_into`], the
/// fills [`fill_triples`], the copy past the end [`construct_triples_past`] and the move
/// [`move_triples_backward`].
pub fn insert_triples(e: &mut Engine, this: Ptr, _proxy: u32, at: u32, count: u32, value: u32) {
    let shape = Insert {
        size: TRIPLES,
        maximum: 0x1555_5555,
        words: 3,
        floats: false,
        too_long: |e| {
            e.call(LENGTH_ERROR, &[]);
        },
        allocate: |e, count| e.call(ALLOCATE_TRIPLES, &args![count, 0u32]).u32(),
        copy: |e, first, last, destination, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_3580,
                construct_triples_into(e, first, last, destination, allocator)
            )
        },
        fill: |e, vector, destination, count, value| {
            let allocator = vector.wrapping_add(ALLOCATOR);
            typed_call!(
                FAMILY,
                0x00ac_20d0,
                fill_triples(e, destination, count, value, allocator, 0u32, 0u32)
            );
        },
        fill_past: |e, vector, destination, count, value| {
            let allocator = vector.wrapping_add(ALLOCATOR);
            typed_call!(
                FAMILY,
                0x00ac_20d0,
                fill_triples(e, destination, count, value, allocator, 0u32, 0u32)
            );
        },
        copy_past: |e, first, last, destination, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_1af0,
                construct_triples_past(e, first, last, destination, allocator)
            )
        },
        move_backward: |e, first, last, destination| {
            typed_call!(
                FAMILY,
                0x00ac_1370,
                move_triples_backward(e, first, last, destination)
            )
        },
    };
    insert_n(e, this, at, count, value, &shape);
}

// Typed from 00abd2e0
/// The quad vector's `_Insert_n(where, count, value)` (`thiscall`, four words): the maximum
/// 0xFFFFFFF (`0065f640`), the allocation `0064e430`, the copies [`construct_quads_into`], the
/// fills [`fill_quads`], the copy past the end [`construct_quads_past`] and the move
/// [`move_quads_backward`].
pub fn insert_quads(e: &mut Engine, this: Ptr, _proxy: u32, at: u32, count: u32, value: u32) {
    let shape = Insert {
        size: QUADS,
        maximum: 0x0fff_ffff,
        words: 4,
        floats: false,
        too_long: |e| {
            e.call(LENGTH_ERROR, &[]);
        },
        allocate: |e, count| e.call(ALLOCATE_QUADS, &args![count, 0u32]).u32(),
        copy: |e, first, last, destination, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_3640,
                construct_quads_into(e, first, last, destination, allocator)
            )
        },
        fill: |e, vector, destination, count, value| {
            let allocator = vector.wrapping_add(ALLOCATOR);
            typed_call!(
                FAMILY,
                0x00ac_21b0,
                fill_quads(e, destination, count, value, allocator, 0u32, 0u32)
            );
        },
        fill_past: |e, vector, destination, count, value| {
            let allocator = vector.wrapping_add(ALLOCATOR);
            typed_call!(
                FAMILY,
                0x00ac_21b0,
                fill_quads(e, destination, count, value, allocator, 0u32, 0u32)
            );
        },
        copy_past: |e, first, last, destination, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_1b70,
                construct_quads_past(e, first, last, destination, allocator)
            )
        },
        move_backward: |e, first, last, destination| {
            typed_call!(
                FAMILY,
                0x00ac_14e0,
                move_quads_backward(e, first, last, destination)
            )
        },
    };
    insert_n(e, this, at, count, value, &shape);
}

// Typed from 00abdb10
/// The float pair vector's `_Insert_n(where, count, value)` (`thiscall`, four words): the maximum
/// 0x1FFFFFFF (`0065f640`), the allocation `0065e3a0`, the copies [`construct_pairs_into`], the
/// fills [`fill_pairs`], the copy past the end [`construct_pairs_past`] and the move
/// [`move_pairs_backward`]; the value is read with `FLD`/`FSTP`.
pub fn insert_pairs(e: &mut Engine, this: Ptr, _proxy: u32, at: u32, count: u32, value: u32) {
    let shape = Insert {
        size: PAIRS,
        maximum: 0x1fff_ffff,
        words: 2,
        floats: true,
        too_long: |e| {
            e.call(LENGTH_ERROR, &[]);
        },
        allocate: |e, count| e.call(ALLOCATE_PAIRS, &args![count, 0u32]).u32(),
        copy: |e, first, last, destination, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_3690,
                construct_pairs_into(e, first, last, destination, allocator)
            )
        },
        fill: |e, vector, destination, count, value| {
            let allocator = vector.wrapping_add(ALLOCATOR);
            typed_call!(
                FAMILY,
                0x00ac_2290,
                fill_pairs(e, destination, count, value, allocator, 0u32, 0u32)
            );
        },
        fill_past: |e, vector, destination, count, value| {
            let allocator = vector.wrapping_add(ALLOCATOR);
            typed_call!(
                FAMILY,
                0x00ac_2290,
                fill_pairs(e, destination, count, value, allocator, 0u32, 0u32)
            );
        },
        copy_past: |e, first, last, destination, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_1c90,
                construct_pairs_past(e, first, last, destination, allocator)
            )
        },
        move_backward: |e, first, last, destination| {
            typed_call!(
                FAMILY,
                0x00ac_1530,
                move_pairs_backward(e, first, last, destination)
            )
        },
    };
    insert_n(e, this, at, count, value, &shape);
}

// Typed from 00aba3c0
/// The triple vector's `insert(where, value)` (`thiscall`, four words: the result, the iterator's
/// proxy and pointer, the value's address). The offset of `where` from the begin iterator (none
/// for an empty vector; else the iterator's proxy must be set and the begin iterator's, and the
/// offset is the signed element count), one copy inserted ([`insert_triples`]), and the result the
/// new begin iterator advanced by the offset in a frame of 8 bytes. Answers `result`.
pub fn insert_triple(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    proxy: u32,
    at: u32,
    value: u32,
) -> Ptr {
    let vector = this.addr();
    let offset = if size_of(e, vector, TRIPLES) == 0 {
        0
    } else {
        let first = field(e, vector, FIRST);
        let begin_proxy = checked(e, vector, first);
        check(e, proxy != 0 && proxy == begin_proxy);
        TRIPLES.count(at.wrapping_sub(first))
    };
    typed_call!(
        FAMILY,
        0x00ab_ca90,
        insert_triples(e, this, proxy, at, 1u32, value)
    );
    let first = field(e, vector, FIRST);
    let begin_proxy = checked(e, vector, first);
    e.with_stack(8, |e, iterator| {
        e.mem.set_u32(iterator.addr(), begin_proxy);
        e.mem.set_u32(iterator.addr() + 4, first);
        typed_call!(FAMILY, 0x00ac_0dc0, advance_triples(e, iterator, offset));
        let proxy = e.mem.u32(iterator.addr());
        let pointer = e.mem.u32(iterator.addr() + 4);
        e.mem.set_u32(result.addr(), proxy);
        e.mem.set_u32(result.addr().wrapping_add(4), pointer);
    });
    result
}

// Typed from 00ab9bc0
/// The triple vector's `push_back` (`thiscall`, the value's address). With room left (the size
/// below the capacity, none without storage) the value is constructed at the last pointer
/// ([`fill_triples`], one copy) and the last pointer moves past it; else it is inserted at the end
/// ([`insert_triple`], the end iterator checked first, the result in a frame of 8 bytes).
pub fn push_back_triple(e: &mut Engine, this: Ptr, value: u32) {
    let vector = this.addr();
    let size = size_of(e, vector, TRIPLES);
    let capacity = capacity_of(e, vector, TRIPLES);
    let last = field(e, vector, LAST);
    if size < capacity {
        let allocator = vector.wrapping_add(ALLOCATOR);
        typed_call!(
            FAMILY,
            0x00ac_20d0,
            fill_triples(e, last, 1u32, value, allocator, 0u32, 0u32)
        );
        set_field(e, vector, LAST, last.wrapping_add(0xc));
        return;
    }
    let proxy = checked(e, vector, last);
    e.with_stack(8, |e, result| {
        typed_call!(
            FAMILY,
            0x00ab_a3c0,
            insert_triple(e, this, result, proxy, last, value)
        );
    });
}

/// What differs between the `resize(count, value)` instances: the element size, the insert (the
/// vector, the end iterator's proxy and pointer, the count, the value), the iterator's advance and
/// the erase (the vector, the result, the two iterators' words).
#[derive(Clone, Copy)]
struct Resize {
    size: Size,
    insert: fn(&mut Engine, Ptr, u32, u32, u32, u32),
    advance: fn(&mut Engine, Ptr, u32),
    erase: fn(&mut Engine, Ptr, Ptr, u32, u32, u32, u32),
}

/// The `resize(count, value)` of the plain elements, the value at `value` (the exe's argument
/// slot): grows by inserting copies at the end (`insert`: the vector, the end iterator's proxy and
/// pointer, the count missing, the value), or shrinks by erasing from the begin iterator advanced
/// by `count` (`advance`, an iterator in a frame of 0x10 bytes with the result after it) to the end
/// (`erase`).
fn resize(e: &mut Engine, this: Ptr, count: u32, value: u32, shape: &Resize) {
    let Resize {
        size,
        insert: grow_by_copies,
        advance,
        erase,
    } = *shape;
    let vector = this.addr();
    if size_of(e, vector, size) < count {
        let last = field(e, vector, LAST);
        let proxy = checked(e, vector, last);
        let missing = count.wrapping_sub(size_of(e, vector, size));
        grow_by_copies(e, this, proxy, last, missing, value);
        return;
    }
    if count >= size_of(e, vector, size) {
        return;
    }
    let last = field(e, vector, LAST);
    let end_proxy = checked(e, vector, last);
    let first = field(e, vector, FIRST);
    let begin_proxy = checked(e, vector, first);
    e.with_stack(0x10, |e, locals| {
        let iterator = locals.addr();
        let result = iterator + 8;
        e.mem.set_u32(iterator, begin_proxy);
        e.mem.set_u32(iterator + 4, first);
        advance(e, Ptr::new(iterator), count);
        let proxy = e.mem.u32(iterator);
        let pointer = e.mem.u32(iterator + 4);
        erase(e, this, Ptr::new(result), proxy, pointer, end_proxy, last);
    });
}

/// `words` laid down in a frame of their own (the exe's argument slot) for `f`, given its address.
fn with_value(e: &mut Engine, words: &[u32], f: impl FnOnce(&mut Engine, u32)) {
    let size = words.iter().fold(0u32, |size, _| size + 4);
    e.with_stack(size, |e, slot| {
        let slot = slot.addr();
        for (i, word) in (0u32..).zip(words) {
            e.mem.set_u32(slot + 4 * i, *word);
        }
        f(e, slot);
    });
}

// Typed from 00aba5d0
/// The word vector's `resize(count, value)` (`thiscall`, two words): [`insert_words`],
/// [`advance_words`] and [`erase_words`].
pub fn resize_words(e: &mut Engine, this: Ptr, count: u32, value: u32) {
    with_value(e, &[value], |e, slot| {
        resize(
            e,
            this,
            count,
            slot,
            &Resize {
                size: WORDS,
                insert: |e, this, proxy, at, count, value| {
                    typed_call!(
                        FAMILY,
                        0x00ab_c320,
                        insert_words(e, this, proxy, at, count, value)
                    );
                },
                advance: |e, iterator, count| {
                    typed_call!(FAMILY, 0x00ac_1000, advance_words(e, iterator, count));
                },
                erase: |e, this, result, a, b, c, d| {
                    typed_call!(
                        FAMILY,
                        0x00ab_c180,
                        erase_words(e, this, result, a, b, c, d)
                    );
                },
            },
        );
    });
}

// Typed from 00aba7b0
/// The triple vector's `resize(count, value)` (`thiscall`, four words: the count and the value's
/// three): [`insert_triples`], [`advance_triples`] and [`erase_triples`].
pub fn resize_triples(e: &mut Engine, this: Ptr, count: u32, x: u32, y: u32, z: u32) {
    with_value(e, &[x, y, z], |e, slot| {
        resize(
            e,
            this,
            count,
            slot,
            &Resize {
                size: TRIPLES,
                insert: |e, this, proxy, at, count, value| {
                    typed_call!(
                        FAMILY,
                        0x00ab_ca90,
                        insert_triples(e, this, proxy, at, count, value)
                    );
                },
                advance: |e, iterator, count| {
                    typed_call!(FAMILY, 0x00ac_0dc0, advance_triples(e, iterator, count));
                },
                erase: |e, this, result, a, b, c, d| {
                    typed_call!(
                        FAMILY,
                        0x00ab_a9a0,
                        erase_triples(e, this, result, a, b, c, d)
                    );
                },
            },
        );
    });
}

// Typed from 00abaaa0
/// The quad vector's `resize(count, value)` (`thiscall`, five words: the count and the value's
/// four): [`insert_quads`], [`advance_quads`] and [`erase_quads`].
pub fn resize_quads(e: &mut Engine, this: Ptr, count: u32, a: u32, b: u32, c: u32, d: u32) {
    with_value(e, &[a, b, c, d], |e, slot| {
        resize(
            e,
            this,
            count,
            slot,
            &Resize {
                size: QUADS,
                insert: |e, this, proxy, at, count, value| {
                    typed_call!(
                        FAMILY,
                        0x00ab_d2e0,
                        insert_quads(e, this, proxy, at, count, value)
                    );
                },
                advance: |e, iterator, count| {
                    typed_call!(FAMILY, 0x00ac_0e80, advance_quads(e, iterator, count));
                },
                erase: |e, this, result, a, b, c, d| {
                    typed_call!(
                        FAMILY,
                        0x00ab_ac80,
                        erase_quads(e, this, result, a, b, c, d)
                    );
                },
            },
        );
    });
}

// Typed from 00abad80
/// The float pair vector's `resize(count, value)` (`thiscall`, three words: the count and the
/// pair): [`insert_pairs`], [`advance_pairs`] and [`erase_pairs`].
pub fn resize_pairs(e: &mut Engine, this: Ptr, count: u32, x: u32, y: u32) {
    with_value(e, &[x, y], |e, slot| {
        resize(
            e,
            this,
            count,
            slot,
            &Resize {
                size: PAIRS,
                insert: |e, this, proxy, at, count, value| {
                    typed_call!(
                        FAMILY,
                        0x00ab_db10,
                        insert_pairs(e, this, proxy, at, count, value)
                    );
                },
                advance: |e, iterator, count| {
                    typed_call!(FAMILY, 0x00ac_0f40, advance_pairs(e, iterator, count));
                },
                erase: |e, this, result, a, b, c, d| {
                    typed_call!(
                        FAMILY,
                        0x00ab_af60,
                        erase_pairs(e, this, result, a, b, c, d)
                    );
                },
            },
        );
    });
}

/// The checked end and begin iterators of `source` the copy constructors make (the end first):
/// the begin and end pointers.
fn source_range(e: &mut Engine, source: u32) -> (u32, u32, u32, u32) {
    let last = field(e, source, LAST);
    let end_proxy = checked(e, source, last);
    let first = field(e, source, FIRST);
    let begin_proxy = checked(e, source, first);
    (begin_proxy, first, end_proxy, last)
}

// Typed from 00ac0640
/// The triple vector's copy constructor (`thiscall`, the source): the vector base (`0065dc90`,
/// given `this` as the allocator's word) and room bought for the source's count (`0065cfd0`);
/// when that answers true, the source's iterators are checked and its triples constructed at the
/// new first pointer ([`construct_triples`]), which sets the last pointer. Answers `this`.
pub fn copy_triples_vector(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let vector = this.addr();
    e.call(TRIPLES_BASE, &args![vector, vector]);
    let count = size_of(e, source.addr(), TRIPLES);
    if e.call(BUY_TRIPLES, &args![vector, count]).u8() == 0 {
        return this;
    }
    let (_, begin, _, end) = source_range(e, source.addr());
    let destination = field(e, vector, FIRST);
    let allocator = vector.wrapping_add(ALLOCATOR);
    let last = typed_call!(
        FAMILY,
        0x00ac_3370,
        construct_triples(e, begin, end, destination, allocator, 0u32, 0u32)
    );
    set_field(e, vector, LAST, last);
    this
}

// Typed from 00ac08b0
/// The word vector's copy constructor (`thiscall`, the source): the vector base (`00ad33c0`, given
/// `this` as the allocator's word) and room bought for the source's count ([`buy_words`]); when
/// that answers true, the source's iterators are checked and its words copied to the new first
/// pointer ([`move_words_between`]), which sets the last pointer. Answers `this`.
pub fn copy_words_vector(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let vector = this.addr();
    e.call(WORDS_BASE, &args![vector, vector]);
    let count = size_of(e, source.addr(), WORDS);
    if !typed_call!(FAMILY, 0x00ab_c260, buy_words(e, this, count)) {
        return this;
    }
    let (begin_proxy, begin, end_proxy, end) = source_range(e, source.addr());
    let destination = field(e, vector, FIRST);
    let allocator = vector.wrapping_add(ALLOCATOR);
    let last = typed_call!(
        FAMILY,
        0x00ac_2060,
        move_words_between(
            e,
            begin_proxy,
            begin,
            end_proxy,
            end,
            destination,
            allocator
        )
    );
    set_field(e, vector, LAST, last);
    this
}

// Typed from 00ac27c0
/// The triple vector's `operator=` (`thiscall`, the other). Nothing for itself; an empty other
/// clears it ([`clear_triples`]). When the other is not larger, its triples are copied over the
/// first ones ([`copy_triples_tagged`]) and the last pointer set; when it fits the capacity, the
/// first ones are copied ([`copy_triples`]) and the rest constructed after them
/// ([`construct_triples`]); otherwise the old storage is freed, room bought (`0065cfd0`) and, when
/// that answers true, the triples constructed. Answers `this`.
pub fn assign_triples(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (vector, source) = (this.addr(), other.addr());
    if vector == source {
        return this;
    }
    if size_of(e, source, TRIPLES) == 0 {
        typed_call!(FAMILY, 0x00ab_9cd0, clear_triples(e, this));
        return this;
    }
    let allocator = vector.wrapping_add(ALLOCATOR);
    if size_of(e, source, TRIPLES) <= size_of(e, vector, TRIPLES) {
        let first = field(e, vector, FIRST);
        let (from, to) = (field(e, source, FIRST), field(e, source, LAST));
        typed_call!(
            FAMILY,
            0x00ac_2c20,
            copy_triples_tagged(e, from, to, first, 0u32, 0u32, 0u32)
        );
        let last = size_of(e, source, TRIPLES)
            .wrapping_mul(0xc)
            .wrapping_add(field(e, vector, FIRST));
        set_field(e, vector, LAST, last);
        return this;
    }
    if size_of(e, source, TRIPLES) <= capacity_of(e, vector, TRIPLES) {
        let middle = size_of(e, vector, TRIPLES)
            .wrapping_mul(0xc)
            .wrapping_add(field(e, source, FIRST));
        let first = field(e, vector, FIRST);
        let from = field(e, source, FIRST);
        typed_call!(FAMILY, 0x00ac_1170, copy_triples(e, from, middle, first));
        let last = field(e, vector, LAST);
        let to = field(e, source, LAST);
        let end = typed_call!(
            FAMILY,
            0x00ac_3370,
            construct_triples(e, middle, to, last, allocator, 0u32, 0u32)
        );
        set_field(e, vector, LAST, end);
        return this;
    }
    let first = field(e, vector, FIRST);
    if first != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, first]);
    }
    let wanted = size_of(e, source, TRIPLES);
    if e.call(BUY_TRIPLES, &args![vector, wanted]).u8() == 0 {
        return this;
    }
    let first = field(e, vector, FIRST);
    let (from, to) = (field(e, source, FIRST), field(e, source, LAST));
    let end = typed_call!(
        FAMILY,
        0x00ac_3370,
        construct_triples(e, from, to, first, allocator, 0u32, 0u32)
    );
    set_field(e, vector, LAST, end);
    this
}

// Typed from 00ac2ca0
/// The word vector's `operator=` (`thiscall`, the other), as [`assign_triples`] with the clear
/// [`clear_words`], the moves [`move_words`] (over the first words) and [`move_words_to`] (after
/// them) and the buy [`buy_words`]. Answers `this`.
pub fn assign_words(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (vector, source) = (this.addr(), other.addr());
    if vector == source {
        return this;
    }
    if size_of(e, source, WORDS) == 0 {
        typed_call!(FAMILY, 0x00ac_2f70, clear_words(e, this));
        return this;
    }
    let allocator = vector.wrapping_add(ALLOCATOR);
    if size_of(e, source, WORDS) <= size_of(e, vector, WORDS) {
        let first = field(e, vector, FIRST);
        let (from, to) = (field(e, source, FIRST), field(e, source, LAST));
        typed_call!(FAMILY, 0x00ac_13c0, move_words(e, from, to, first));
        let last = size_of(e, source, WORDS)
            .wrapping_mul(4)
            .wrapping_add(field(e, vector, FIRST));
        set_field(e, vector, LAST, last);
        return this;
    }
    if size_of(e, source, WORDS) <= capacity_of(e, vector, WORDS) {
        let middle = size_of(e, vector, WORDS)
            .wrapping_mul(4)
            .wrapping_add(field(e, source, FIRST));
        let first = field(e, vector, FIRST);
        let from = field(e, source, FIRST);
        typed_call!(FAMILY, 0x00ac_13c0, move_words(e, from, middle, first));
        let last = field(e, vector, LAST);
        let to = field(e, source, LAST);
        let end = typed_call!(
            FAMILY,
            0x00ac_35d0,
            move_words_to(e, middle, to, last, allocator)
        );
        set_field(e, vector, LAST, end);
        return this;
    }
    let first = field(e, vector, FIRST);
    if first != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, first]);
    }
    let wanted = size_of(e, source, WORDS);
    if !typed_call!(FAMILY, 0x00ab_c260, buy_words(e, this, wanted)) {
        return this;
    }
    let first = field(e, vector, FIRST);
    let (from, to) = (field(e, source, FIRST), field(e, source, LAST));
    let end = typed_call!(
        FAMILY,
        0x00ac_35d0,
        move_words_to(e, from, to, first, allocator)
    );
    set_field(e, vector, LAST, end);
    this
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ab_beb0, make_iterator(Ptr, u32, u32) -> Ptr),
        entry!(0x00ab_bf00, iterators_equal(Ptr, Ptr) -> bool),
        entry!(0x00ac_0460, iterators_differ(Ptr, Ptr) -> u32),
        entry!(0x00ab_bf50, dereference(Ptr) -> u32),
        entry!(0x00ac_1000, advance_words(Ptr, u32) -> Ptr),
        entry!(0x00ac_0f40, advance_pairs(Ptr, u32) -> Ptr),
        entry!(0x00ac_0dc0, advance_triples(Ptr, u32) -> Ptr),
        entry!(0x00ac_0e80, advance_quads(Ptr, u32) -> Ptr),
        entry!(0x00ac_0b00, throw_too_long()),
        entry!(0x00ab_c0a0, tidy(Ptr)),
        entry!(0x00ab_c120, free_proxy(Ptr)),
        entry!(0x00ac_3300, fill_bytes(u32, u32, u32)),
        entry!(0x00ac_16e0, fill_bytes_with(u32, u32, u32, u32)),
        entry!(0x00ac_03a0, buy_bytes(Ptr, u32) -> bool),
        entry!(0x00ab_bfc0, construct_bytes(Ptr, u32, u32)),
        entry!(0x00ab_a0d0, bytes_with_count(Ptr, u32) -> Ptr),
        entry!(0x00ab_a1a0, destroy_bytes(Ptr)),
        entry!(0x00ac_1720, allocate_words(u32, u32) -> u32),
        entry!(0x00ab_c260, buy_words(Ptr, u32) -> bool),
        entry!(0x00ab_a4f0, words_new(Ptr) -> Ptr),
        entry!(0x00ac_3450, fill_words(u32, u32, u32)),
        entry!(0x00ac_0ab0, fill_words_at(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_13c0, move_words(u32, u32, u32) -> u32),
        entry!(0x00ac_1440, move_words_backward(u32, u32, u32) -> u32),
        entry!(0x00ac_35d0, move_words_to(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_2060, move_words_between(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1170, copy_triples(u32, u32, u32) -> u32),
        entry!(0x00ac_2c20, copy_triples_tagged(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1220, copy_quads(u32, u32, u32) -> u32),
        entry!(0x00ac_12d0, copy_pairs(u32, u32, u32) -> u32),
        entry!(0x00ac_1a50, copy_triples_backward(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1bf0, copy_quads_backward(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1d10, copy_pairs_backward(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1370, move_triples_backward(u32, u32, u32) -> u32),
        entry!(0x00ac_14e0, move_quads_backward(u32, u32, u32) -> u32),
        entry!(0x00ac_1530, move_pairs_backward(u32, u32, u32) -> u32),
        entry!(0x00ac_3370, construct_triples(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_3820, construct_quads(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_3900, construct_pairs(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_3580, construct_triples_into(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1af0, construct_triples_past(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_3640, construct_quads_into(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1b70, construct_quads_past(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_3690, construct_pairs_into(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1c90, construct_pairs_past(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_20d0, fill_triples(u32, u32, u32, u32, u32, u32)),
        entry!(0x00ac_21b0, fill_quads(u32, u32, u32, u32, u32, u32)),
        entry!(0x00ac_2290, fill_pairs(u32, u32, u32, u32, u32, u32)),
        entry!(0x00ab_c180, erase_words(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ab_a9a0, erase_triples(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ab_ac80, erase_quads(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ab_af60, erase_pairs(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ac_2f70, clear_words(Ptr)),
        entry!(0x00ab_9cd0, clear_triples(Ptr)),
        entry!(0x00ab_9dc0, clear_quads(Ptr)),
        entry!(0x00ab_c320, insert_words(Ptr, u32, u32, u32, u32)),
        entry!(0x00ab_ca90, insert_triples(Ptr, u32, u32, u32, u32)),
        entry!(0x00ab_d2e0, insert_quads(Ptr, u32, u32, u32, u32)),
        entry!(0x00ab_db10, insert_pairs(Ptr, u32, u32, u32, u32)),
        entry!(0x00ab_a3c0, insert_triple(Ptr, Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ab_9bc0, push_back_triple(Ptr, u32)),
        entry!(0x00ab_a5d0, resize_words(Ptr, u32, u32)),
        entry!(0x00ab_a7b0, resize_triples(Ptr, u32, u32, u32, u32)),
        entry!(0x00ab_aaa0, resize_quads(Ptr, u32, u32, u32, u32, u32)),
        entry!(0x00ab_ad80, resize_pairs(Ptr, u32, u32, u32)),
        entry!(0x00ac_0640, copy_triples_vector(Ptr, Ptr) -> Ptr),
        entry!(0x00ac_08b0, copy_words_vector(Ptr, Ptr) -> Ptr),
        entry!(0x00ac_27c0, assign_triples(Ptr, Ptr) -> Ptr),
        entry!(0x00ac_2ca0, assign_words(Ptr, Ptr) -> Ptr),
    ]
}
