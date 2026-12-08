//! The FaceGen SDK's vectors of mesh records (fgD2): the `std::vector`s of `FutMesh` whose elements
//! carry a `std::string`, as the FaceGen mesh copy (`00ab46f0`) and the TRI file read (`00ab5ec0`)
//! size and fill them when a head's face data loads. Four element kinds:
//!
//! - 0x20 bytes: a word and the string at +4 (the named entries);
//! - 0x2C bytes: four words and the string at +0x10;
//! - 0x34 bytes: the string and a vector of 12-byte elements at +0x1C;
//! - 0x38 bytes: the string, a word at +0x1C and a vector of 4-byte elements at +0x20.
//!
//! For each: the checked iterator's `++` and `+=`, `resize(count, value)`, the range `erase`,
//! `_Insert_n`, the element's copy constructor and assignment, and the library's forward and
//! backward assignments, uninitialized copies and fills of a range. The vector (0x18 bytes) holds
//! its container proxy at +0, its allocator at +8 and its first, last and end pointers at +0xC,
//! +0x10 and +0x14; a checked iterator is the proxy and the element pointer. A failed debug check
//! calls `_invalid_parameter_noinfo` and the code goes on.
//!
//! What stays by address: the strings' `_Tidy` (`0044a730`) and `assign` (`0044a580`); the element
//! destructors (`0065ed70`, `0065edd0`) and range destructions (`0065dc60`, `0065dd90`); the
//! allocations (`0065e430`..`0065e5e0`) and the memory manager's free; the length error
//! (`0065f640`); the checked iterators' `!=` (`00ac0460`), the inner vectors' copy constructors
//! (`00ac0640`, `00ac08b0`) and assignments (`00ac27c0`, `00ac2ca0`), and the 0x38-byte iterator's
//! `+=` (`00ad3750`). Every call the translation makes stays, in its order; the functions of this
//! module call each other with `typed_call!`.
//!
//! The 0x34- and 0x38-byte resizes (`00abb700`, `00abbae0`) take their value by value. Their two
//! callers (`00ab46f0`, `00ab5ec0`) build it in their outgoing argument area and call the
//! translations with that area, which the call by address can't pass: those two sites keep their
//! plain calls, and the typed entries here are what a call by address reaches.
//!
//! No float maths: the elements' words are copied with `MOV`s.

use engine_core::abi::{Arg, Words};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use super::FAMILY;

/// The vector's container proxy, allocator, first, last and end pointers.
const PROXY: u32 = 0;
const ALLOCATOR: u32 = 8;
const FIRST: u32 = 0xc;
const LAST: u32 = 0x10;
const END: u32 = 0x14;

/// `_invalid_parameter_noinfo` (no words; it returns in the game).
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// `std::string`'s `_Tidy` (`thiscall`: whether to free, the new length) and `assign`
/// (`thiscall`: the other, the start, the count), and `npos` (`0x010173f0`).
const STRING_TIDY: u32 = 0x0044_a730;
const STRING_ASSIGN: u32 = 0x0044_a580;
const STRING_NPOS: u32 = 0x0101_73f0;
/// The memory manager's free (`thiscall` on the manager at `011f6238`: the block).
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// The vectors' length error (`0065f640`, no words; it throws in the game).
const LENGTH_ERROR: u32 = 0x0065_f640;
/// A checked iterator's `operator!=` (`thiscall`: the other; answers 1 when they differ).
const ITERATORS_DIFFER: u32 = 0x00ac_0460;
/// The inner vectors' copy constructors and assignments (`thiscall`: the source): 12-byte
/// elements (`00ac0640`, `00ac27c0`) and 4-byte elements (`00ac08b0`, `00ac2ca0`).
const COPY_TRIPLES: u32 = 0x00ac_0640;
const COPY_WORDS: u32 = 0x00ac_08b0;
const ASSIGN_TRIPLES: u32 = 0x00ac_27c0;
const ASSIGN_WORDS: u32 = 0x00ac_2ca0;
/// The 0x38-byte element iterator's `+=` (`00ad3750`, `thiscall`: the count).
const ADVANCE_38: u32 = 0x00ad_3750;
/// The range destructions of the 0x20- and 0x2C-byte elements (`thiscall` on the vector: from,
/// to) and the destructors of the 0x34- and 0x38-byte elements (`thiscall`).
const DESTROY_RANGE_20: u32 = 0x0065_dc60;
const DESTROY_RANGE_2C: u32 = 0x0065_dd90;
const DESTRUCT_34: u32 = 0x0065_ed70;
const DESTRUCT_38: u32 = 0x0065_edd0;
/// The elements' allocations (`cdecl`: the count and a hint).
const ALLOCATE_20: u32 = 0x0065_e430;
const ALLOCATE_2C: u32 = 0x0065_e4c0;
const ALLOCATE_34: u32 = 0x0065_e550;
const ALLOCATE_38: u32 = 0x0065_e5e0;

/// An element passed by value: its words on the stack, in memory order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueWords<const N: usize>(pub [u32; N]);

impl<const N: usize> Arg for ValueWords<N> {
    const WORDS: usize = N;

    fn take(words: &[u32], i: &mut usize) -> Self {
        Self(core::array::from_fn(|_| u32::take(words, i)))
    }

    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.0);
    }

    fn put_words(self, out: &mut Words) {
        out.extend_from_slice(&self.0);
    }
}

/// How an element count comes from a byte span: a signed shift for a power of two, a signed
/// division otherwise.
#[derive(Clone, Copy)]
enum Span {
    Shift(u32),
    Divide(u32),
}

impl Span {
    fn bytes(self) -> u32 {
        match self {
            Span::Shift(shift) => 1 << shift,
            Span::Divide(size) => size,
        }
    }

    fn count(self, span: u32) -> u32 {
        match self {
            Span::Shift(shift) => ((span as i32) >> shift) as u32,
            Span::Divide(size) => ((span as i32) / size as i32) as u32,
        }
    }
}

const SPAN_20: Span = Span::Shift(5);
const SPAN_2C: Span = Span::Divide(0x2c);
const SPAN_34: Span = Span::Divide(0x34);
const SPAN_38: Span = Span::Divide(0x38);

/// A failed debug check when `ok` is false.
fn check(e: &mut Engine, ok: bool) {
    if !ok {
        e.call(INVALID_PARAMETER, &[]);
    }
}

/// The checked iterator made for `pointer` in the vector at `vector`: the vector not null and
/// `first <= pointer <= last`. Answers the vector's proxy word.
fn checked_iterator(e: &mut Engine, vector: u32, pointer: u32) -> u32 {
    let ok = vector != 0
        && e.mem.u32(vector.wrapping_add(FIRST)) <= pointer
        && pointer <= e.mem.u32(vector.wrapping_add(LAST));
    check(e, ok);
    e.mem.u32(vector.wrapping_add(PROXY))
}

/// The vector's element count (last - first).
fn size_of(e: &Engine, vector: u32, span: Span) -> u32 {
    let last = e.mem.u32(vector.wrapping_add(LAST));
    span.count(last.wrapping_sub(e.mem.u32(vector.wrapping_add(FIRST))))
}

/// The vector's capacity (end - first), 0 without storage.
fn capacity_of(e: &Engine, vector: u32, span: Span) -> u32 {
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    if first == 0 {
        return 0;
    }
    span.count(e.mem.u32(vector.wrapping_add(END)).wrapping_sub(first))
}

/// The capacity `_Insert_n` grows to: half as much again, 0 when that passes `maximum`, and at
/// least `needed`.
fn grown_capacity(capacity: u32, maximum: u32, needed: u32) -> u32 {
    let grown = if maximum.wrapping_sub(capacity >> 1) < capacity {
        0
    } else {
        (capacity >> 1).wrapping_add(capacity)
    };
    grown.max(needed)
}

/// `std::string::assign(other, 0, npos)` of the string at `to` from the one at `from`.
fn assign_string(e: &mut Engine, to: u32, from: u32) {
    let npos = e.mem.u32(STRING_NPOS);
    e.call(STRING_ASSIGN, &args![to, from, 0u32, npos]);
}

/// Copies `count` words from `from` to `to`.
fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for at in (0..count).map(|i| 4 * i) {
        let word = e.mem.u32(from.wrapping_add(at));
        e.mem.set_u32(to.wrapping_add(at), word);
    }
}

/// The container a checked iterator's proxy names (its first word), 0 without a proxy.
fn container(e: &Engine, iterator: u32) -> u32 {
    match e.mem.u32(iterator) {
        0 => 0,
        proxy => e.mem.u32(proxy),
    }
}

/// A checked iterator's `++` over `bytes`-sized elements: the proxy must be set and the pointer
/// below the container's last pointer (without a proxy the container's fields are read at
/// address 0); then the pointer moves on one element.
fn step_checked(e: &mut Engine, this: Ptr, bytes: u32) -> Ptr {
    let iterator = this.addr();
    check(e, e.mem.u32(iterator) != 0);
    let owner = container(e, iterator);
    let pointer = e.mem.u32(iterator.wrapping_add(4));
    check(e, pointer < e.mem.u32(owner.wrapping_add(LAST)));
    let pointer = e.mem.u32(iterator.wrapping_add(4)).wrapping_add(bytes);
    e.mem.set_u32(iterator.wrapping_add(4), pointer);
    this
}

/// A checked iterator's `+=` over `bytes`-sized elements: the proxy must be set; the moved
/// pointer must neither pass the container's last pointer nor fall below its first (one report at
/// most). The pointer moves by `count` elements.
fn advance_checked(e: &mut Engine, this: Ptr, count: u32, bytes: u32) -> Ptr {
    let iterator = this.addr();
    let moved = |e: &Engine| {
        count
            .wrapping_mul(bytes)
            .wrapping_add(e.mem.u32(iterator.wrapping_add(4)))
    };
    check(e, e.mem.u32(iterator) != 0);
    let owner = container(e, iterator);
    if moved(e) > e.mem.u32(owner.wrapping_add(LAST)) {
        e.call(INVALID_PARAMETER, &[]);
    } else {
        let owner = container(e, iterator);
        check(e, moved(e) >= e.mem.u32(owner.wrapping_add(FIRST)));
    }
    let pointer = moved(e);
    e.mem.set_u32(iterator.wrapping_add(4), pointer);
    this
}

// Typed from 00ab9f10
/// The 0x20-byte element iterator's `++` (`thiscall`). Returns `this`.
pub fn next_20(e: &mut Engine, this: Ptr) -> Ptr {
    step_checked(e, this, 0x20)
}

// Typed from 00ab9f80
/// The 0x2C-byte element iterator's `++` (`thiscall`). Returns `this`.
pub fn next_2c(e: &mut Engine, this: Ptr) -> Ptr {
    step_checked(e, this, 0x2c)
}

// Typed from 00ab9ff0
/// The 0x34-byte element iterator's `++` (`thiscall`). Returns `this`.
pub fn next_34(e: &mut Engine, this: Ptr) -> Ptr {
    step_checked(e, this, 0x34)
}

// Typed from 00aba060
/// The 0x38-byte element iterator's `++` (`thiscall`). Returns `this`.
pub fn next_38(e: &mut Engine, this: Ptr) -> Ptr {
    step_checked(e, this, 0x38)
}

// Typed from 00ac0b80
/// The 0x20-byte element iterator's `+=` (`thiscall`, the count). Returns `this`.
pub fn advance_20(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance_checked(e, this, count, 0x20)
}

// Typed from 00ac0c40
/// The 0x2C-byte element iterator's `+=` (`thiscall`, the count). Returns `this`.
pub fn advance_2c(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance_checked(e, this, count, 0x2c)
}

// Typed from 00ac0d00
/// The 0x34-byte element iterator's `+=` (`thiscall`, the count). Returns `this`.
pub fn advance_34(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    advance_checked(e, this, count, 0x34)
}

/// The steps of a `resize(count, value)` that differ by element: `_Insert_n` (vector, where
/// proxy, where pointer, count, the value's address), the iterator's `+=` (iterator, count) and
/// the range `erase` (vector, result, first proxy, first pointer, last proxy, last pointer).
struct Resize {
    span: Span,
    insert: fn(&mut Engine, Ptr, u32, u32, u32, u32),
    advance: fn(&mut Engine, Ptr, u32),
    erase: fn(&mut Engine, Ptr, Ptr, u32, u32, u32, u32),
}

/// `resize(count, value)` with the value at `value`: grows by inserting the missing copies at the
/// end, or shrinks by erasing from `begin + count` (an iterator in a 0x10-byte frame, the erase's
/// result beside it) to the end.
fn resize_with(e: &mut Engine, this: Ptr, count: u32, value: u32, shape: &Resize) {
    let vector = this.addr();
    if size_of(e, vector, shape.span) < count {
        let last = e.mem.u32(vector.wrapping_add(LAST));
        let proxy = checked_iterator(e, vector, last);
        let missing = count.wrapping_sub(size_of(e, vector, shape.span));
        (shape.insert)(e, this, proxy, last, missing, value);
        return;
    }
    if count >= size_of(e, vector, shape.span) {
        return;
    }
    let last = e.mem.u32(vector.wrapping_add(LAST));
    let end_proxy = checked_iterator(e, vector, last);
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    let begin_proxy = checked_iterator(e, vector, first);
    e.with_stack(0x10, |e, frame| {
        let iterator = frame.addr();
        let result = iterator + 8;
        e.mem.set_u32(iterator, begin_proxy);
        e.mem.set_u32(iterator + 4, first);
        (shape.advance)(e, Ptr::new(iterator), count);
        let from_proxy = e.mem.u32(iterator);
        let from = e.mem.u32(iterator + 4);
        (shape.erase)(e, this, Ptr::new(result), from_proxy, from, end_proxy, last);
    });
}

/// The by-value element's words laid out in a slot of their own (its argument area) for `f`.
fn with_value_slot<R>(e: &mut Engine, words: &[u32], f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    let bytes = u32::try_from(4 * words.len()).expect("an element of a few words");
    e.with_stack(bytes, |e, slot| {
        for (word, at) in words.iter().zip((slot.addr()..).step_by(4)) {
            e.mem.set_u32(at, *word);
        }
        f(e, slot.addr())
    })
}

// Typed from 00ab9eb0
/// The 0x20-byte element vector's `resize(count)` (`thiscall`): the default value, a word left as
/// the 0x20-byte stack temporary holds it and an empty string at +4, passed by value to the
/// resize with a value (`00abb060`).
pub fn resize_20_default(e: &mut Engine, this: Ptr, count: u32) {
    e.with_stack(0x20, |e, value| {
        let value = value.addr();
        e.call(STRING_TIDY, &args![value + 4, 0u32, 0u32]);
        let mut words = [0u32; 8];
        for (word, at) in words.iter_mut().zip((value..).step_by(4)) {
            *word = e.mem.u32(at);
        }
        typed_call!(
            FAMILY,
            0x00ab_b060,
            resize_20(e, this, count, ValueWords(words))
        );
    });
}

// Typed from 00abb060
/// The 0x20-byte element vector's `resize(count, value)` (`thiscall`, nine words: the count and
/// the value): grows with `_Insert_n` (`00abe310`) or shrinks with the iterator's `+=`
/// (`00ac0b80`) and the erase (`00abb280`); then the value's string is destroyed.
pub fn resize_20(e: &mut Engine, this: Ptr, count: u32, value: ValueWords<8>) {
    let shape = Resize {
        span: SPAN_20,
        insert: |e, this, proxy, at, count, value| {
            typed_call!(
                FAMILY,
                0x00ab_e310,
                insert_20(e, this, proxy, at, count, value)
            );
        },
        advance: |e, iterator, count| {
            typed_call!(FAMILY, 0x00ac_0b80, advance_20(e, iterator, count));
        },
        erase: |e, this, result, a, b, c, d| {
            typed_call!(FAMILY, 0x00ab_b280, erase_20(e, this, result, a, b, c, d));
        },
    };
    with_value_slot(e, &value.0, |e, slot| {
        resize_with(e, this, count, slot, &shape);
        e.call(STRING_TIDY, &args![slot + 4, 1u32, 0u32]);
    });
}

// Typed from 00abb3c0
/// The 0x2C-byte element vector's `resize(count, value)` (`thiscall`, twelve words): grows with
/// `00abeb00` or shrinks with `00ac0c40` and `00abb5f0`; then the value's string (+0x10) is
/// destroyed.
pub fn resize_2c(e: &mut Engine, this: Ptr, count: u32, value: ValueWords<11>) {
    let shape = Resize {
        span: SPAN_2C,
        insert: |e, this, proxy, at, count, value| {
            typed_call!(
                FAMILY,
                0x00ab_eb00,
                insert_2c(e, this, proxy, at, count, value)
            );
        },
        advance: |e, iterator, count| {
            typed_call!(FAMILY, 0x00ac_0c40, advance_2c(e, iterator, count));
        },
        erase: |e, this, result, a, b, c, d| {
            typed_call!(FAMILY, 0x00ab_b5f0, erase_2c(e, this, result, a, b, c, d));
        },
    };
    with_value_slot(e, &value.0, |e, slot| {
        resize_with(e, this, count, slot, &shape);
        e.call(STRING_TIDY, &args![slot + 0x10, 1u32, 0u32]);
    });
}

// Typed from 00abb700
/// The 0x34-byte element vector's `resize(count, value)` (`thiscall`, fourteen words): grows with
/// `00abf210` or shrinks with `00ac0d00` and `00abb930`; then the value is destroyed (`0065ed70`)
/// where it lies.
pub fn resize_34(e: &mut Engine, this: Ptr, count: u32, value: ValueWords<13>) {
    let shape = Resize {
        span: SPAN_34,
        insert: |e, this, proxy, at, count, value| {
            typed_call!(
                FAMILY,
                0x00ab_f210,
                insert_34(e, this, proxy, at, count, value)
            );
        },
        advance: |e, iterator, count| {
            typed_call!(FAMILY, 0x00ac_0d00, advance_34(e, iterator, count));
        },
        erase: |e, this, result, a, b, c, d| {
            typed_call!(FAMILY, 0x00ab_b930, erase_34(e, this, result, a, b, c, d));
        },
    };
    with_value_slot(e, &value.0, |e, slot| {
        resize_with(e, this, count, slot, &shape);
        e.call(DESTRUCT_34, &args![slot]);
    });
}

// Typed from 00abbae0
/// The 0x38-byte element vector's `resize(count, value)` (`thiscall`, fifteen words): grows with
/// `00abfa90` or shrinks with `00ad3750` and `00abbd10`; then the value is destroyed (`0065edd0`)
/// where it lies.
pub fn resize_38(e: &mut Engine, this: Ptr, count: u32, value: ValueWords<14>) {
    let shape = Resize {
        span: SPAN_38,
        insert: |e, this, proxy, at, count, value| {
            typed_call!(
                FAMILY,
                0x00ab_fa90,
                insert_38(e, this, proxy, at, count, value)
            );
        },
        advance: |e, iterator, count| {
            e.call(ADVANCE_38, &args![iterator, count]);
        },
        erase: |e, this, result, a, b, c, d| {
            typed_call!(FAMILY, 0x00ab_bd10, erase_38(e, this, result, a, b, c, d));
        },
    };
    with_value_slot(e, &value.0, |e, slot| {
        resize_with(e, this, count, slot, &shape);
        e.call(DESTRUCT_38, &args![slot]);
    });
}

/// The range `erase(first, last)`: both iterators checked and made again on this vector's proxy
/// (in a 0x10-byte frame); when they differ (`00ac0460`), `finish` moves the tail down and ends
/// the vector. The result is the first iterator; returns `result`.
fn erase_range(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    first: u32,
    last: u32,
    finish: impl FnOnce(&mut Engine, u32),
) -> Ptr {
    let vector = this.addr();
    let first_proxy = checked_iterator(e, vector, first);
    let last_proxy = checked_iterator(e, vector, last);
    e.with_stack(0x10, |e, frame| {
        let from = frame.addr();
        let to = from + 8;
        e.mem.set_u32(from, first_proxy);
        e.mem.set_u32(from + 4, first);
        e.mem.set_u32(to, last_proxy);
        e.mem.set_u32(to + 4, last);
        if e.call(ITERATORS_DIFFER, &args![from, to]).u32() != 0 {
            finish(e, vector);
        }
    });
    e.mem.set_u32(result.addr(), first_proxy);
    e.mem.set_u32(result.addr().wrapping_add(4), first);
    result
}

/// The string elements' erase tail: the elements from `last` to the end assigned down to `first`
/// (`mover`: first, last, destination), the ones left over destroyed as a range
/// (`destroy_range`) and the last pointer the end of the moved block.
fn erase_strings_tail(
    e: &mut Engine,
    vector: u32,
    first: u32,
    last: u32,
    mover: fn(&mut Engine, u32, u32, u32) -> u32,
    destroy_range: u32,
) {
    let old_last = e.mem.u32(vector.wrapping_add(LAST));
    let moved = mover(e, last, old_last, first);
    let end = e.mem.u32(vector.wrapping_add(LAST));
    e.call(destroy_range, &args![vector, moved, end]);
    e.mem.set_u32(vector.wrapping_add(LAST), moved);
}

/// The 0x34- and 0x38-byte elements' erase tail: as [`erase_strings_tail`], but each element left
/// over is destroyed (`destruct`). The exe's free of each one is behind a mask its compiler folded
/// to 0, so it never runs.
fn erase_objects_tail(
    e: &mut Engine,
    vector: u32,
    first: u32,
    last: u32,
    bytes: u32,
    mover: fn(&mut Engine, u32, u32, u32) -> u32,
    destruct: u32,
) {
    let old_last = e.mem.u32(vector.wrapping_add(LAST));
    let moved = mover(e, last, old_last, first);
    let end = e.mem.u32(vector.wrapping_add(LAST));
    let mut element = moved;
    while element != end {
        e.call(destruct, &args![element]);
        element = element.wrapping_add(bytes);
    }
    e.mem.set_u32(vector.wrapping_add(LAST), moved);
}

// Typed from 00abb280
/// The 0x20-byte element vector's `erase(first, last)` (`thiscall`, five words: the result and
/// the two iterators): the tail assigned down (`00ac1780`), the rest destroyed (`0065dc60`).
/// Returns `result`.
pub fn erase_20(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    erase_range(e, this, result, first, last, |e, vector| {
        erase_strings_tail(
            e,
            vector,
            first,
            last,
            |e, from, to, at| {
                typed_call!(
                    FAMILY,
                    0x00ac_1780,
                    assign_forward_20(e, from, to, at, 0, 0, 0)
                )
            },
            DESTROY_RANGE_20,
        );
    })
}

// Typed from 00abb5f0
/// The 0x2C-byte element vector's `erase(first, last)`: the tail assigned down (`00ac1810`), the
/// rest destroyed (`0065dd90`). Returns `result`.
pub fn erase_2c(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    erase_range(e, this, result, first, last, |e, vector| {
        erase_strings_tail(
            e,
            vector,
            first,
            last,
            |e, from, to, at| {
                typed_call!(
                    FAMILY,
                    0x00ac_1810,
                    assign_forward_2c(e, from, to, at, 0, 0, 0)
                )
            },
            DESTROY_RANGE_2C,
        );
    })
}

// Typed from 00abb930
/// The 0x34-byte element vector's `erase(first, last)`: the tail assigned down (`00ac18c0`), each
/// element left over destroyed (`0065ed70`). Returns `result`.
pub fn erase_34(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    erase_range(e, this, result, first, last, |e, vector| {
        erase_objects_tail(
            e,
            vector,
            first,
            last,
            0x34,
            |e, from, to, at| {
                typed_call!(
                    FAMILY,
                    0x00ac_18c0,
                    assign_forward_34(e, from, to, at, 0, 0, 0)
                )
            },
            DESTRUCT_34,
        );
    })
}

// Typed from 00abbd10
/// The 0x38-byte element vector's `erase(first, last)`: the tail assigned down (`00ac1980`), each
/// element left over destroyed (`0065edd0`). Returns `result`.
pub fn erase_38(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    erase_range(e, this, result, first, last, |e, vector| {
        erase_objects_tail(
            e,
            vector,
            first,
            last,
            0x38,
            |e, from, to, at| {
                typed_call!(
                    FAMILY,
                    0x00ac_1980,
                    assign_forward_38(e, from, to, at, 0, 0, 0)
                )
            },
            DESTRUCT_38,
        );
    })
}

/// A copy of a range (first, last, destination, allocator) that answers the destination's end.
type CopyFn = fn(&mut Engine, u32, u32, u32, u32) -> u32;
/// A fill of new elements (destination, count, the value's address, allocator).
type FillFn = fn(&mut Engine, u32, u32, u32, u32);

/// The steps of an `_Insert_n` instance that differ. The copies: of the elements before `where`
/// into new storage and of the ones moved up (`copy`), of the rest into new storage
/// (`copy_rest`), of the last ones past the end (`copy_tail`); the fill of new elements, the
/// backward assignment (first, last, end) and the assignment of the value's temporary over a
/// range (first, last, temporary).
struct Insert {
    span: Span,
    maximum: u32,
    allocate: u32,
    copy: CopyFn,
    copy_rest: CopyFn,
    copy_tail: CopyFn,
    fill: FillFn,
    move_backward: fn(&mut Engine, u32, u32, u32),
    assign_range: fn(&mut Engine, u32, u32, u32),
}

/// How an `_Insert_n` instance destroys the old elements of a reallocation and makes and destroys
/// the value's temporary: the string elements as a range (`thiscall` on the vector: from, to) with
/// a temporary of their own making; the 0x34- and 0x38-byte elements one by one with their
/// destructor, the temporary made by their copy constructor (temporary, value).
enum Elements {
    Strings {
        destroy_range: u32,
        make_temporary: fn(&mut Engine, u32, u32),
        destroy_temporary: fn(&mut Engine, u32),
    },
    Objects {
        destruct: u32,
        construct: fn(&mut Engine, u32, u32),
    },
}

/// `_Insert_n(where, count, value)`: nothing for 0; the length error past the maximum. Past the
/// capacity, new storage of half as much again (at least enough) gets the elements before
/// `where`, `count` copies of the value and the rest; the old elements are destroyed and their
/// storage freed. Otherwise the value is copied into a temporary (the vector's own elements may
/// move): when fewer than `count` elements follow `where`, they are copied up, the gap past the old
/// end filled from the temporary and the rest assigned; else the last `count` are copied past the
/// end, the others moved up and `count` from `where` assigned.
fn insert_n(
    e: &mut Engine,
    this: Ptr,
    (at, count, value): (u32, u32, u32),
    shape: &Insert,
    elements: &Elements,
) {
    let vector = this.addr();
    let span = shape.span;
    let bytes = span.bytes();
    let allocator = vector.wrapping_add(ALLOCATOR);
    let capacity = capacity_of(e, vector, span);
    if count == 0 {
        return;
    }
    if shape.maximum.wrapping_sub(size_of(e, vector, span)) < count {
        e.call(LENGTH_ERROR, &[]);
        return;
    }
    if capacity < size_of(e, vector, span).wrapping_add(count) {
        let needed = size_of(e, vector, span).wrapping_add(count);
        let new_capacity = grown_capacity(capacity, shape.maximum, needed);
        let block = e.call(shape.allocate, &args![new_capacity, 0u32]).u32();
        let first = e.mem.u32(vector.wrapping_add(FIRST));
        let cursor = (shape.copy)(e, first, at, block, allocator);
        (shape.fill)(e, cursor, count, value, allocator);
        let cursor = count.wrapping_mul(bytes).wrapping_add(cursor);
        let last = e.mem.u32(vector.wrapping_add(LAST));
        (shape.copy_rest)(e, at, last, cursor, allocator);
        let new_size = size_of(e, vector, span).wrapping_add(count);
        destroy_old(e, vector, bytes, elements);
        e.mem.set_u32(
            vector.wrapping_add(END),
            new_capacity.wrapping_mul(bytes).wrapping_add(block),
        );
        e.mem.set_u32(
            vector.wrapping_add(LAST),
            new_size.wrapping_mul(bytes).wrapping_add(block),
        );
        e.mem.set_u32(vector.wrapping_add(FIRST), block);
        return;
    }
    let after = span.count(e.mem.u32(vector.wrapping_add(LAST)).wrapping_sub(at));
    e.with_stack(bytes, |e, temporary| {
        let temporary = temporary.addr();
        match elements {
            Elements::Strings { make_temporary, .. } => make_temporary(e, temporary, value),
            Elements::Objects { construct, .. } => construct(e, temporary, value),
        }
        if after < count {
            let last = e.mem.u32(vector.wrapping_add(LAST));
            (shape.copy)(
                e,
                at,
                last,
                count.wrapping_mul(bytes).wrapping_add(at),
                allocator,
            );
            let last = e.mem.u32(vector.wrapping_add(LAST));
            let missing = count.wrapping_sub(span.count(last.wrapping_sub(at)));
            (shape.fill)(e, last, missing, temporary, allocator);
            let last = count
                .wrapping_mul(bytes)
                .wrapping_add(e.mem.u32(vector.wrapping_add(LAST)));
            e.mem.set_u32(vector.wrapping_add(LAST), last);
            let end = last.wrapping_sub(count.wrapping_mul(bytes));
            (shape.assign_range)(e, at, end, temporary);
        } else {
            let old_last = e.mem.u32(vector.wrapping_add(LAST));
            let last = e.mem.u32(vector.wrapping_add(LAST));
            let tail = old_last.wrapping_sub(count.wrapping_mul(bytes));
            let new_last = (shape.copy_tail)(e, tail, old_last, last, allocator);
            e.mem.set_u32(vector.wrapping_add(LAST), new_last);
            (shape.move_backward)(e, at, tail, old_last);
            let end = count.wrapping_mul(bytes).wrapping_add(at);
            (shape.assign_range)(e, at, end, temporary);
        }
        match elements {
            Elements::Strings {
                destroy_temporary, ..
            } => destroy_temporary(e, temporary),
            Elements::Objects { destruct, .. } => {
                e.call(*destruct, &args![temporary]);
            }
        }
    });
}

/// The old elements of a reallocating `_Insert_n` destroyed and their storage freed, when there
/// is storage. The exe's free of each 0x34- or 0x38-byte element is behind a mask its compiler
/// folded to 0, so it never runs.
fn destroy_old(e: &mut Engine, vector: u32, bytes: u32, elements: &Elements) {
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    if first == 0 {
        return;
    }
    let last = e.mem.u32(vector.wrapping_add(LAST));
    match elements {
        Elements::Strings { destroy_range, .. } => {
            e.call(*destroy_range, &args![vector, first, last]);
        }
        Elements::Objects { destruct, .. } => {
            let mut element = first;
            while element != last {
                e.call(*destruct, &args![element]);
                element = element.wrapping_add(bytes);
            }
        }
    }
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, first]);
}

// Typed from 00abe310
/// The 0x20-byte element vector's `_Insert_n(where, count, value)` (`thiscall`, four words: the
/// iterator's proxy and pointer, the count, the value's address), at most 0x7FFFFFF elements:
/// the allocation `0065e430`, the copies `00ac36e0` and `00ac1da0`, the fill `00ac2370`, the
/// range destruction `0065dc60` and the backward assignment `00ac1580`. The temporary is the
/// value's word and a copy of its string, assigned to each element in place.
pub fn insert_20(e: &mut Engine, this: Ptr, _where_proxy: u32, at: u32, count: u32, value: u32) {
    let shape = Insert {
        span: SPAN_20,
        maximum: 0x07ff_ffff,
        allocate: ALLOCATE_20,
        copy: |e, first, last, to, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_36e0,
                construct_range_20_again(e, first, last, to, allocator)
            )
        },
        copy_rest: |e, first, last, to, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_1da0,
                construct_range_20(e, first, last, to, allocator)
            )
        },
        copy_tail: |e, first, last, to, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_36e0,
                construct_range_20_again(e, first, last, to, allocator)
            )
        },
        fill: |e, to, count, value, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_2370,
                fill_20(e, to, count, value, allocator, 0, 0)
            );
        },
        move_backward: |e, first, last, end| {
            typed_call!(FAMILY, 0x00ac_1580, assign_back_20(e, first, last, end));
        },
        assign_range: |e, first, last, temporary| {
            let mut element = first;
            while element != last {
                let word = e.mem.u32(temporary);
                e.mem.set_u32(element, word);
                assign_string(e, element.wrapping_add(4), temporary + 4);
                element = element.wrapping_add(0x20);
            }
        },
    };
    let elements = Elements::Strings {
        destroy_range: DESTROY_RANGE_20,
        make_temporary: |e, temporary, value| {
            let word = e.mem.u32(value);
            e.mem.set_u32(temporary, word);
            e.call(STRING_TIDY, &args![temporary + 4, 0u32, 0u32]);
            assign_string(e, temporary + 4, value.wrapping_add(4));
        },
        destroy_temporary: |e, temporary| {
            e.call(STRING_TIDY, &args![temporary + 4, 1u32, 0u32]);
        },
    };
    insert_n(e, this, (at, count, value), &shape, &elements);
}

// Typed from 00abeb00
/// The 0x2C-byte element vector's `_Insert_n(where, count, value)`, at most 0x5D1745D elements:
/// the allocation `0065e4c0`, the copies `00ac3730` and `00ac1e20`, the fill `00ac2440`, the range
/// destruction `0065dd90` and the backward assignment `00ac1ea0`. The temporary is
/// copy-constructed (`00ac04c0`), assigned over the range (`00ac1600`) and its string destroyed.
pub fn insert_2c(e: &mut Engine, this: Ptr, _where_proxy: u32, at: u32, count: u32, value: u32) {
    let shape = Insert {
        span: SPAN_2C,
        maximum: 0x05d1_745d,
        allocate: ALLOCATE_2C,
        copy: |e, first, last, to, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_3730,
                construct_range_2c_again(e, first, last, to, allocator)
            )
        },
        copy_rest: |e, first, last, to, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_1e20,
                construct_range_2c(e, first, last, to, allocator)
            )
        },
        copy_tail: |e, first, last, to, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_1e20,
                construct_range_2c(e, first, last, to, allocator)
            )
        },
        fill: |e, to, count, value, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_2440,
                fill_2c(e, to, count, value, allocator, 0, 0)
            );
        },
        move_backward: |e, first, last, end| {
            typed_call!(
                FAMILY,
                0x00ac_1ea0,
                assign_back_2c(e, first, last, end, 0, 0, 0)
            );
        },
        assign_range: |e, first, last, temporary| {
            typed_call!(
                FAMILY,
                0x00ac_1600,
                assign_all_2c(e, first, last, temporary)
            );
        },
    };
    let elements = Elements::Strings {
        destroy_range: DESTROY_RANGE_2C,
        make_temporary: |e, temporary, value| {
            typed_call!(
                FAMILY,
                0x00ac_04c0,
                copy_2c(e, Ptr::new(temporary), Ptr::new(value))
            );
        },
        destroy_temporary: |e, temporary| {
            e.call(STRING_TIDY, &args![temporary + 0x10, 1u32, 0u32]);
        },
    };
    insert_n(e, this, (at, count, value), &shape, &elements);
}

// Typed from 00abf210
/// The 0x34-byte element vector's `_Insert_n(where, count, value)`, at most 0x4EC4EC4 elements:
/// the allocation `0065e550`, the copies `00ac3780` and `00ac1ee0`, the fill `00ac2540`, the
/// element's copy constructor `00ac0530` and destructor `0065ed70`, the range assignment
/// `00ac1670` and the backward assignment `00ac1f60`.
pub fn insert_34(e: &mut Engine, this: Ptr, _where_proxy: u32, at: u32, count: u32, value: u32) {
    let copy_tail: CopyFn = |e, first, last, to, allocator| {
        typed_call!(
            FAMILY,
            0x00ac_1ee0,
            construct_range_34(e, first, last, to, allocator)
        )
    };
    let shape = Insert {
        span: SPAN_34,
        maximum: 0x04ec_4ec4,
        allocate: ALLOCATE_34,
        copy: |e, first, last, to, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_3780,
                construct_range_34_again(e, first, last, to, allocator)
            )
        },
        copy_rest: copy_tail,
        copy_tail,
        fill: |e, to, count, value, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_2540,
                fill_34(e, to, count, value, allocator, 0, 0)
            );
        },
        move_backward: |e, first, last, end| {
            typed_call!(
                FAMILY,
                0x00ac_1f60,
                assign_back_34(e, first, last, end, 0, 0, 0)
            );
        },
        assign_range: |e, first, last, temporary| {
            typed_call!(
                FAMILY,
                0x00ac_1670,
                assign_all_34(e, first, last, temporary)
            );
        },
    };
    let elements = Elements::Objects {
        destruct: DESTRUCT_34,
        construct: |e, temporary, value| {
            typed_call!(
                FAMILY,
                0x00ac_0530,
                copy_34(e, Ptr::new(temporary), Ptr::new(value))
            );
        },
    };
    insert_n(e, this, (at, count, value), &shape, &elements);
}

// Typed from 00abfa90
/// The 0x38-byte element vector's `_Insert_n(where, count, value)`, at most 0x4924924 elements:
/// the allocation `0065e5e0`, the copies `00ac37d0` and `00ac1fa0`, the fill `00ac2650`, the
/// element's copy constructor `00ac05b0` and destructor `0065edd0`, its assignment `00ac2760` to
/// each element of the range, and the backward assignment `00ac2020`.
pub fn insert_38(e: &mut Engine, this: Ptr, _where_proxy: u32, at: u32, count: u32, value: u32) {
    let copy_tail: CopyFn = |e, first, last, to, allocator| {
        typed_call!(
            FAMILY,
            0x00ac_1fa0,
            construct_range_38(e, first, last, to, allocator)
        )
    };
    let shape = Insert {
        span: SPAN_38,
        maximum: 0x0492_4924,
        allocate: ALLOCATE_38,
        copy: |e, first, last, to, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_37d0,
                construct_range_38_again(e, first, last, to, allocator)
            )
        },
        copy_rest: copy_tail,
        copy_tail,
        fill: |e, to, count, value, allocator| {
            typed_call!(
                FAMILY,
                0x00ac_2650,
                fill_38(e, to, count, value, allocator, 0, 0)
            );
        },
        move_backward: |e, first, last, end| {
            typed_call!(
                FAMILY,
                0x00ac_2020,
                assign_back_38(e, first, last, end, 0, 0, 0)
            );
        },
        assign_range: |e, first, last, temporary| {
            let mut element = first;
            while element != last {
                typed_call!(
                    FAMILY,
                    0x00ac_2760,
                    assign_38(e, Ptr::new(element), Ptr::new(temporary))
                );
                element = element.wrapping_add(0x38);
            }
        },
    };
    let elements = Elements::Objects {
        destruct: DESTRUCT_38,
        construct: |e, temporary, value| {
            typed_call!(
                FAMILY,
                0x00ac_05b0,
                copy_38(e, Ptr::new(temporary), Ptr::new(value))
            );
        },
    };
    insert_n(e, this, (at, count, value), &shape, &elements);
}

// Typed from 00ac04c0
/// The 0x2C-byte element's copy constructor (`thiscall`, the source): its four words, then the
/// string at +0x10 made empty and assigned the source's. Returns `this`.
pub fn copy_2c(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    copy_words(e, this.addr(), source.addr(), 4);
    let string = this.addr().wrapping_add(0x10);
    e.call(STRING_TIDY, &args![string, 0u32, 0u32]);
    assign_string(e, string, source.addr().wrapping_add(0x10));
    this
}

// Typed from 00ac0530
/// The 0x34-byte element's copy constructor (`thiscall`, the source): the string made empty and
/// assigned the source's, then the 12-byte element vector at +0x1C copy-constructed
/// (`00ac0640`). Returns `this`.
pub fn copy_34(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    e.call(STRING_TIDY, &args![this, 0u32, 0u32]);
    assign_string(e, this.addr(), source.addr());
    e.call(
        COPY_TRIPLES,
        &args![
            this.addr().wrapping_add(0x1c),
            source.addr().wrapping_add(0x1c)
        ],
    );
    this
}

// Typed from 00ac05b0
/// The 0x38-byte element's copy constructor (`thiscall`, the source): the string made empty and
/// assigned the source's, the word at +0x1C copied and the 4-byte element vector at +0x20
/// copy-constructed (`00ac08b0`). Returns `this`.
pub fn copy_38(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    e.call(STRING_TIDY, &args![this, 0u32, 0u32]);
    assign_string(e, this.addr(), source.addr());
    let word = e.mem.u32(source.addr().wrapping_add(0x1c));
    e.mem.set_u32(this.addr().wrapping_add(0x1c), word);
    e.call(
        COPY_WORDS,
        &args![
            this.addr().wrapping_add(0x20),
            source.addr().wrapping_add(0x20)
        ],
    );
    this
}

// Typed from 00ac34c0
/// The 0x20-byte element constructed from `source` at `destination` when it is not null
/// (`cdecl`): the word, then the string at +4 made empty and assigned the source's.
pub fn construct_20(e: &mut Engine, destination: u32, source: u32) {
    if destination == 0 {
        return;
    }
    let word = e.mem.u32(source);
    e.mem.set_u32(destination, word);
    let string = destination.wrapping_add(4);
    e.call(STRING_TIDY, &args![string, 0u32, 0u32]);
    assign_string(e, string, source.wrapping_add(4));
}

/// The 0x20-byte element's assignment: the word, then the string at +4.
fn assign_element_20(e: &mut Engine, to: u32, from: u32) {
    let word = e.mem.u32(from);
    e.mem.set_u32(to, word);
    assign_string(e, to.wrapping_add(4), from.wrapping_add(4));
}

/// The 0x2C-byte element's assignment: four words, then the string at +0x10.
fn assign_element_2c(e: &mut Engine, to: u32, from: u32) {
    copy_words(e, to, from, 4);
    assign_string(e, to.wrapping_add(0x10), from.wrapping_add(0x10));
}

/// The 0x34-byte element's assignment: the string, then the vector at +0x1C (`00ac27c0`).
fn assign_element_34(e: &mut Engine, to: u32, from: u32) {
    assign_string(e, to, from);
    e.call(
        ASSIGN_TRIPLES,
        &args![to.wrapping_add(0x1c), from.wrapping_add(0x1c)],
    );
}

/// The 0x38-byte element's assignment: the string, the word at +0x1C, then the vector at +0x20
/// (`00ac2ca0`).
fn assign_element_38(e: &mut Engine, to: u32, from: u32) {
    assign_string(e, to, from);
    let word = e.mem.u32(from.wrapping_add(0x1c));
    e.mem.set_u32(to.wrapping_add(0x1c), word);
    e.call(
        ASSIGN_WORDS,
        &args![to.wrapping_add(0x20), from.wrapping_add(0x20)],
    );
}

// Typed from 00ac2760
/// The 0x38-byte element's `operator=` (`thiscall`, the other). Returns `this`.
pub fn assign_38(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    assign_element_38(e, this.addr(), other.addr());
    this
}

// Typed from 00ac1600
/// The 0x2C-byte value at `value` assigned to each element from `first` to `last` (`cdecl`).
pub fn assign_all_2c(e: &mut Engine, first: u32, last: u32, value: u32) {
    let mut element = first;
    while element != last {
        assign_element_2c(e, element, value);
        element = element.wrapping_add(0x2c);
    }
}

// Typed from 00ac1670
/// The 0x34-byte value at `value` assigned to each element from `first` to `last` (`cdecl`).
pub fn assign_all_34(e: &mut Engine, first: u32, last: u32, value: u32) {
    let mut element = first;
    while element != last {
        assign_element_34(e, element, value);
        element = element.wrapping_add(0x34);
    }
}

/// The elements from `first` to `last` assigned forward to the destination; answers the
/// destination's end (the count a signed shift or division of the span).
fn assign_forward(
    e: &mut Engine,
    (first, last, destination): (u32, u32, u32),
    span: Span,
    assign: fn(&mut Engine, u32, u32),
) -> u32 {
    let bytes = span.bytes();
    let end = span
        .count(last.wrapping_sub(first))
        .wrapping_mul(bytes)
        .wrapping_add(destination);
    let (mut to, mut from) = (destination, first);
    while from != last {
        assign(e, to, from);
        to = to.wrapping_add(bytes);
        from = from.wrapping_add(bytes);
    }
    end
}

/// The elements from `last` down to `first` assigned backward, ending at `destination`; answers
/// the block's new start.
fn assign_backward(
    e: &mut Engine,
    (first, last, destination): (u32, u32, u32),
    span: Span,
    assign: fn(&mut Engine, u32, u32),
) -> u32 {
    let bytes = span.bytes();
    let start = destination.wrapping_sub(span.count(last.wrapping_sub(first)).wrapping_mul(bytes));
    let (mut to, mut from) = (destination, last);
    while first != from {
        to = to.wrapping_sub(bytes);
        from = from.wrapping_sub(bytes);
        assign(e, to, from);
    }
    start
}

// Typed from 00ac1780
/// The 0x20-byte elements assigned forward (`cdecl`, six words: first, last, destination and three
/// tags it doesn't read). Returns the destination's end.
pub fn assign_forward_20(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_4: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    assign_forward(e, (first, last, destination), SPAN_20, assign_element_20)
}

// Typed from 00ac1810
/// The 0x2C-byte elements assigned forward (`cdecl`, six words). Returns the destination's end.
pub fn assign_forward_2c(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_4: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    assign_forward(e, (first, last, destination), SPAN_2C, assign_element_2c)
}

// Typed from 00ac18c0
/// The 0x34-byte elements assigned forward (`cdecl`, six words). Returns the destination's end.
pub fn assign_forward_34(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_4: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    assign_forward(e, (first, last, destination), SPAN_34, assign_element_34)
}

// Typed from 00ac1980
/// The 0x38-byte elements assigned forward (`cdecl`, six words). Returns the destination's end.
pub fn assign_forward_38(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_4: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    assign_forward(e, (first, last, destination), SPAN_38, assign_element_38)
}

// Typed from 00ac3030
/// The 0x20-byte elements assigned backward (`cdecl`, six words: first, last, the destination's
/// end and three tags it doesn't read). Returns the block's new start.
pub fn assign_backward_20(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_4: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    assign_backward(e, (first, last, destination), SPAN_20, assign_element_20)
}

// Typed from 00ac30c0
/// The 0x2C-byte elements assigned backward (`cdecl`, six words). Returns the block's new start.
pub fn assign_backward_2c(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_4: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    assign_backward(e, (first, last, destination), SPAN_2C, assign_element_2c)
}

// Typed from 00ac3170
/// The 0x34-byte elements assigned backward (`cdecl`, six words). Returns the block's new start.
pub fn assign_backward_34(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_4: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    assign_backward(e, (first, last, destination), SPAN_34, assign_element_34)
}

// Typed from 00ac3230
/// The 0x38-byte elements assigned backward (`cdecl`, six words). Returns the block's new start.
pub fn assign_backward_38(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_4: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    assign_backward(e, (first, last, destination), SPAN_38, assign_element_38)
}

// Typed from 00ac1580
/// The 0x20-byte elements' backward assignment (`cdecl`, three words) through `00ac3030`.
/// Returns its result.
pub fn assign_back_20(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3030,
        assign_backward_20(e, first, last, destination, 0, 0, 0)
    )
}

// Typed from 00ac1ea0
/// The 0x2C-byte elements' backward assignment (`cdecl`, six words: first, last, the end, a byte
/// tag passed on zero-extended and two words it doesn't read) through `00ac30c0`. Returns its
/// result.
pub fn assign_back_2c(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    tag: u8,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_30c0,
        assign_backward_2c(e, first, last, destination, u32::from(tag), 0, 0)
    )
}

// Typed from 00ac1f60
/// The 0x34-byte elements' backward assignment (`cdecl`, six words) through `00ac3170`. Returns
/// its result.
pub fn assign_back_34(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    tag: u8,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3170,
        assign_backward_34(e, first, last, destination, u32::from(tag), 0, 0)
    )
}

// Typed from 00ac2020
/// The 0x38-byte elements' backward assignment (`cdecl`, six words) through `00ac3230`. Returns
/// its result.
pub fn assign_back_38(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    tag: u8,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3230,
        assign_backward_38(e, first, last, destination, u32::from(tag), 0, 0)
    )
}

// Typed from 00ac39e0
/// The 0x20-byte elements from `first` to `last` constructed at the destination (`00ac34c0`, which
/// skips a null slot; `cdecl`, six words: first, last, destination, allocator, two tags). Returns
/// the destination's end.
pub fn construct_all_20(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    let (mut from, mut to) = (first, destination);
    while from != last {
        typed_call!(FAMILY, 0x00ac_34c0, construct_20(e, to, from));
        to = to.wrapping_add(0x20);
        from = from.wrapping_add(0x20);
    }
    to
}

// Typed from 00ac3ac0
/// The 0x2C-byte elements from `first` to `last` copy-constructed at the destination (`00ac04c0`),
/// skipping null slots (`cdecl`, six words). Returns the destination's end.
pub fn construct_all_2c(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    let (mut from, mut to) = (first, destination);
    while from != last {
        if to != 0 {
            typed_call!(
                FAMILY,
                0x00ac_04c0,
                copy_2c(e, Ptr::new(to), Ptr::new(from))
            );
        }
        to = to.wrapping_add(0x2c);
        from = from.wrapping_add(0x2c);
    }
    to
}

// Typed from 00ac3bd0
/// The 0x34-byte elements from `first` to `last` copy-constructed at the destination (`00ac0530`),
/// skipping null slots (`cdecl`, six words). Returns the destination's end.
pub fn construct_all_34(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    let (mut from, mut to) = (first, destination);
    while from != last {
        if to != 0 {
            typed_call!(
                FAMILY,
                0x00ac_0530,
                copy_34(e, Ptr::new(to), Ptr::new(from))
            );
        }
        to = to.wrapping_add(0x34);
        from = from.wrapping_add(0x34);
    }
    to
}

// Typed from 00ac3ce0
/// The 0x38-byte elements from `first` to `last` copy-constructed at the destination (`00ac05b0`),
/// skipping null slots (`cdecl`, six words). Returns the destination's end.
pub fn construct_all_38(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) -> u32 {
    let (mut from, mut to) = (first, destination);
    while from != last {
        if to != 0 {
            typed_call!(
                FAMILY,
                0x00ac_05b0,
                copy_38(e, Ptr::new(to), Ptr::new(from))
            );
        }
        to = to.wrapping_add(0x38);
        from = from.wrapping_add(0x38);
    }
    to
}

// Typed from 00ac1da0
/// The 0x20-byte elements' uninitialized copy (`cdecl`, four words: first, last, destination,
/// allocator) through `00ac39e0`. Returns the destination's end.
pub fn construct_range_20(e: &mut Engine, first: u32, last: u32, to: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_39e0,
        construct_all_20(e, first, last, to, allocator, 0, 0)
    )
}

// Typed from 00ac36e0
/// The same copy as `00ac1da0`, a second instance the exe keeps (`cdecl`, four words). Returns the
/// destination's end.
pub fn construct_range_20_again(
    e: &mut Engine,
    first: u32,
    last: u32,
    to: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_39e0,
        construct_all_20(e, first, last, to, allocator, 0, 0)
    )
}

// Typed from 00ac1e20
/// The 0x2C-byte elements' uninitialized copy (`cdecl`, four words) through `00ac3ac0`. Returns
/// the destination's end.
pub fn construct_range_2c(e: &mut Engine, first: u32, last: u32, to: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3ac0,
        construct_all_2c(e, first, last, to, allocator, 0, 0)
    )
}

// Typed from 00ac3730
/// The same copy as `00ac1e20`, a second instance (`cdecl`, four words). Returns the destination's
/// end.
pub fn construct_range_2c_again(
    e: &mut Engine,
    first: u32,
    last: u32,
    to: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3ac0,
        construct_all_2c(e, first, last, to, allocator, 0, 0)
    )
}

// Typed from 00ac1ee0
/// The 0x34-byte elements' uninitialized copy (`cdecl`, four words) through `00ac3bd0`. Returns
/// the destination's end.
pub fn construct_range_34(e: &mut Engine, first: u32, last: u32, to: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3bd0,
        construct_all_34(e, first, last, to, allocator, 0, 0)
    )
}

// Typed from 00ac3780
/// The same copy as `00ac1ee0`, a second instance (`cdecl`, four words). Returns the destination's
/// end.
pub fn construct_range_34_again(
    e: &mut Engine,
    first: u32,
    last: u32,
    to: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3bd0,
        construct_all_34(e, first, last, to, allocator, 0, 0)
    )
}

// Typed from 00ac1fa0
/// The 0x38-byte elements' uninitialized copy (`cdecl`, four words) through `00ac3ce0`. Returns
/// the destination's end.
pub fn construct_range_38(e: &mut Engine, first: u32, last: u32, to: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3ce0,
        construct_all_38(e, first, last, to, allocator, 0, 0)
    )
}

// Typed from 00ac37d0
/// The same copy as `00ac1fa0`, a second instance (`cdecl`, four words). Returns the destination's
/// end.
pub fn construct_range_38_again(
    e: &mut Engine,
    first: u32,
    last: u32,
    to: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00ac_3ce0,
        construct_all_38(e, first, last, to, allocator, 0, 0)
    )
}

// Typed from 00ac2370
/// `count` 0x20-byte copies of the value constructed from the destination on (`00ac34c0`, which
/// skips a null slot; `cdecl`, six words: destination, count, the value's address, the allocator
/// and two tags).
pub fn fill_20(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) {
    let mut to = destination;
    for _ in 0..count {
        typed_call!(FAMILY, 0x00ac_34c0, construct_20(e, to, value));
        to = to.wrapping_add(0x20);
    }
}

// Typed from 00ac2440
/// `count` 0x2C-byte copies of the value copy-constructed from the destination on (`00ac04c0`),
/// skipping null slots (`cdecl`, six words).
pub fn fill_2c(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) {
    let mut to = destination;
    for _ in 0..count {
        if to != 0 {
            typed_call!(
                FAMILY,
                0x00ac_04c0,
                copy_2c(e, Ptr::new(to), Ptr::new(value))
            );
        }
        to = to.wrapping_add(0x2c);
    }
}

// Typed from 00ac2540
/// `count` 0x34-byte copies of the value copy-constructed from the destination on (`00ac0530`),
/// skipping null slots (`cdecl`, six words).
pub fn fill_34(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) {
    let mut to = destination;
    for _ in 0..count {
        if to != 0 {
            typed_call!(
                FAMILY,
                0x00ac_0530,
                copy_34(e, Ptr::new(to), Ptr::new(value))
            );
        }
        to = to.wrapping_add(0x34);
    }
}

// Typed from 00ac2650
/// `count` 0x38-byte copies of the value copy-constructed from the destination on (`00ac05b0`),
/// skipping null slots (`cdecl`, six words).
pub fn fill_38(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag_5: u32,
    _tag_6: u32,
) {
    let mut to = destination;
    for _ in 0..count {
        if to != 0 {
            typed_call!(
                FAMILY,
                0x00ac_05b0,
                copy_38(e, Ptr::new(to), Ptr::new(value))
            );
        }
        to = to.wrapping_add(0x38);
    }
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ab_9eb0, resize_20_default(Ptr, u32)),
        entry!(0x00ab_9f10, next_20(Ptr) -> Ptr),
        entry!(0x00ab_9f80, next_2c(Ptr) -> Ptr),
        entry!(0x00ab_9ff0, next_34(Ptr) -> Ptr),
        entry!(0x00ab_a060, next_38(Ptr) -> Ptr),
        entry!(0x00ab_b060, resize_20(Ptr, u32, ValueWords<8>)),
        entry!(0x00ab_b280, erase_20(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ab_b3c0, resize_2c(Ptr, u32, ValueWords<11>)),
        entry!(0x00ab_b5f0, erase_2c(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ab_b700, resize_34(Ptr, u32, ValueWords<13>)),
        entry!(0x00ab_b930, erase_34(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ab_bae0, resize_38(Ptr, u32, ValueWords<14>)),
        entry!(0x00ab_bd10, erase_38(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ab_e310, insert_20(Ptr, u32, u32, u32, u32)),
        entry!(0x00ab_eb00, insert_2c(Ptr, u32, u32, u32, u32)),
        entry!(0x00ab_f210, insert_34(Ptr, u32, u32, u32, u32)),
        entry!(0x00ab_fa90, insert_38(Ptr, u32, u32, u32, u32)),
        entry!(0x00ac_04c0, copy_2c(Ptr, Ptr) -> Ptr),
        entry!(0x00ac_0530, copy_34(Ptr, Ptr) -> Ptr),
        entry!(0x00ac_05b0, copy_38(Ptr, Ptr) -> Ptr),
        entry!(0x00ac_0b80, advance_20(Ptr, u32) -> Ptr),
        entry!(0x00ac_0c40, advance_2c(Ptr, u32) -> Ptr),
        entry!(0x00ac_0d00, advance_34(Ptr, u32) -> Ptr),
        entry!(0x00ac_1580, assign_back_20(u32, u32, u32) -> u32),
        entry!(0x00ac_1600, assign_all_2c(u32, u32, u32)),
        entry!(0x00ac_1670, assign_all_34(u32, u32, u32)),
        entry!(0x00ac_1780, assign_forward_20(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1810, assign_forward_2c(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_18c0, assign_forward_34(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1980, assign_forward_38(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1da0, construct_range_20(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1e20, construct_range_2c(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1ea0, assign_back_2c(u32, u32, u32, u8, u32, u32) -> u32),
        entry!(0x00ac_1ee0, construct_range_34(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_1f60, assign_back_34(u32, u32, u32, u8, u32, u32) -> u32),
        entry!(0x00ac_1fa0, construct_range_38(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_2020, assign_back_38(u32, u32, u32, u8, u32, u32) -> u32),
        entry!(0x00ac_2370, fill_20(u32, u32, u32, u32, u32, u32)),
        entry!(0x00ac_2440, fill_2c(u32, u32, u32, u32, u32, u32)),
        entry!(0x00ac_2540, fill_34(u32, u32, u32, u32, u32, u32)),
        entry!(0x00ac_2650, fill_38(u32, u32, u32, u32, u32, u32)),
        entry!(0x00ac_2760, assign_38(Ptr, Ptr) -> Ptr),
        entry!(0x00ac_3030, assign_backward_20(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_30c0, assign_backward_2c(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_3170, assign_backward_34(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_3230, assign_backward_38(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_34c0, construct_20(u32, u32)),
        entry!(0x00ac_36e0, construct_range_20_again(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_3730, construct_range_2c_again(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_3780, construct_range_34_again(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_37d0, construct_range_38_again(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_39e0, construct_all_20(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_3ac0, construct_all_2c(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_3bd0, construct_all_34(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_3ce0, construct_all_38(u32, u32, u32, u32, u32, u32) -> u32),
    ]
}
