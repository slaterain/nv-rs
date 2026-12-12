//! The differential tests of the face image's colour vector and its library helpers
//! (`engine_typed::facegen::colours`, `0064db00`..`0064e9c0`) against their translations, on real
//! vectors: each made by the image's vector constructor (`0065c750`, its proxy included) and given
//! storage by the vector's own `_Buy` (`0065d0d0`), every helper they reach the game's own
//! translation (the iterators, `operator new` and `operator delete`), but
//! `_invalid_parameter_noinfo` and the throw of the length error (`0065f640`, through
//! `_CxxThrowException`), counters of the test's own (the CRT's handler words are not mapped here;
//! the length error throws in the game), and `std::bad_alloc`'s throw, which stops the run.
//!
//! The typed functions do in place the work of the library's helpers that only answer a word (the
//! category tags `0065e750` and `0065fd70`, the unchecked pointer `0065fe40`, the placement
//! `operator new` `006e6da0`, `max_size` `0064e2d0`), of the element loops under the copies, fills
//! and constructions, and of the destroys (the element destructor `0065e9a0` is empty), so those
//! are left out of the call comparison ([`IN_PLACE`], but the function a test is of). Every other
//! call, with its words, every byte of memory and the heap compare. Each test's name starts
//! `facegen_colours_`.
//!
//! The assignment's cases: a new vector (no storage), storage empty, part full, full, and larger
//! than needed; a vector whose proxy word is 0 (the iterators' compare calls
//! `_invalid_parameter_noinfo`); counts of none, within the storage, exactly it, one past it, past
//! half again, and past `max_size`; and a value that
//! is a colour of its own or one of the vector's own elements (copied before they are erased and
//! freed). The erase's own cases: everything (the image's clear), the middle, the tail, the head,
//! nothing, and iterators outside the elements (their checks call `_invalid_parameter_noinfo`).
//! The insert's: each branch of `_Insert_n` (none, the length error, new storage with and without
//! old storage, room with fewer or more elements after the place than go in), at the start, one in
//! and the end, of a colour of its own or one of the vector's.
//!
//! Also here: the face data's 6-byte element vector's `_Tidy` (`engine_typed::facegen::vectors`,
//! `0065f430`) against its translation, which calls the range's destroy (`0065f400`: the iterator
//! tag `0065e750` and the empty element destroy `0065e9a0`, one call an element) that the typed
//! version leaves out (`ignore_calls`); the allocator's `deallocate` (`0064df10`, then `operator delete`) and its
//! words compare. The vectors: no storage (the pointers 0, or other words left in the last and
//! end), storage of 8 elements holding none, one, five or eight, its end at an odd byte (the count
//! rounded toward zero) or below the first (a negative count).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::facegen::{self, colours, vectors};

/// Natives of other families this file's typed code reaches with `typed_call!`; their own
/// differential tests run them.
const BATCH_NATIVES: &[u32] = &[
    0x0040_6ce0,
    0x0040_6d30,
    0x0040_6d50,
    0x0044_10f0,
    0x0044_d670,
    0x0044_d6c0,
];

/// The colour vector's constructor (`thiscall`) and its `_Buy` (`thiscall`: the element count).
const VECTOR_CONSTRUCT: u32 = 0x0065_c750;
const VECTOR_BUY: u32 = 0x0065_d0d0;
/// The vector's `begin()` (`thiscall`: the iterator it fills).
const VECTOR_BEGIN: u32 = 0x0044_a170;

/// The callees whose work the typed functions do in place (see the module's words).
const IN_PLACE: [u32; 24] = [
    0x0065_e750,
    0x0065_fd70,
    0x0065_fe40,
    0x006e_6da0,
    0x0065_e9a0,
    0x0064_e2d0,
    0x0064_e380,
    0x0064_dee0,
    0x0064_e550,
    0x0064_e710,
    0x0064_e7d0,
    0x0064_e8c0,
    0x0064_e5a0,
    0x0064_e7f0,
    0x0064_e3f0,
    0x0064_e600,
    0x0064_e630,
    0x0064_e840,
    0x0064_e920,
    0x0064_e9c0,
    0x0064_e680,
    0x0064_e6c0,
    0x0064_e860,
    0x0064_e980,
];

/// `in_place` but `own`, the function under test.
fn in_place_but(in_place: &[u32], own: u32) -> Vec<u32> {
    in_place.iter().copied().filter(|a| *a != own).collect()
}

/// The counters of `_invalid_parameter_noinfo` and of the length error's throw.
const COUNTERS: u32 = 0x0300_0000;

/// The vector states: (elements, storage for, proxy word kept).
const STATES: [(u32, u32, bool); 8] = [
    (0, 0, true),
    (0, 4, true),
    (3, 4, true),
    (4, 4, true),
    (2, 8, true),
    (6, 6, true),
    (0, 0, false),
    (3, 4, false),
];

/// One more on the counter at `at`.
fn counted(e: &mut Engine, at: u32) -> Ret {
    let count = e.mem.u32(at);
    e.mem.set_u32(at, count + 1);
    Ret::default()
}

/// The counters, `_invalid_parameter_noinfo` and the length error's throw counting, and the length
/// error's text.
fn counters(e: &mut Engine) {
    e.map(COUNTERS, 0x1000);
    e.register(0x00ec_7c56, |e, _| counted(e, COUNTERS));
    e.register(0x00ec_7894, |e, _| counted(e, COUNTERS + 4));
    e.map(0x0101_7000, 0x1000);
    e.mem.set_cstr(0x0101_73c4, b"vector<T> too long");
}

/// A colour's words: floats, a NaN, a negative zero and a subnormal among them (copied as words).
fn word(i: u32, k: u32) -> u32 {
    match (i + k) % 5 {
        0 => 0x7fc0_1234,
        1 => 0x8000_0000,
        2 => 0x0000_0001,
        3 => (i as f32 * 0.25 - 1.0).to_bits(),
        _ => 0xbf80_0000 ^ i,
    }
}

/// A colour of its own (the words of element 7).
fn own_colour(e: &mut Engine) -> u32 {
    let value = e.mem.alloc(16);
    for k in 0..4 {
        e.mem.set_u32(value + 4 * k, word(7, k));
    }
    value
}

/// A colour vector of `size` elements in storage for `capacity`, its proxy word cleared unless
/// `proxy`.
fn vector(e: &mut Engine, size: u32, capacity: u32, proxy: bool) -> u32 {
    let this = e.mem.alloc(0x18);
    e.call(VECTOR_CONSTRUCT, &args![this]);
    if capacity != 0 {
        e.call(VECTOR_BUY, &args![this, capacity]);
    }
    let first = e.mem.u32(this + 0xc);
    for i in 0..size {
        for k in 0..4 {
            e.mem.set_u32(first + 16 * i + 4 * k, word(i, k));
        }
    }
    e.mem.set_u32(this + 0x10, first + 16 * size);
    if !proxy {
        e.mem.set_u32(this, 0);
    }
    this
}

/// A vector of 0x18 bytes holding only the first, last and end words of `RAW[kind]`.
fn raw_vector(e: &mut Engine, kind: u32) -> u32 {
    let (first, last, end) = RAW[kind as usize];
    let this = e.mem.alloc(0x18);
    e.mem.set_u32(this + 0xc, first);
    e.mem.set_u32(this + 0x10, last);
    e.mem.set_u32(this + 0x14, end);
    this
}

/// First, last and end words: none; whole elements; a byte past them; the last below the first;
/// no first with other words; across the sign bit.
const RAW: [(u32, u32, u32); 6] = [
    (0, 0, 0),
    (0x100, 0x130, 0x150),
    (0x100, 0x135, 0x157),
    (0x130, 0x100, 0x110),
    (0, 0x40, 0x80),
    (0x8000_0000, 0x7fff_fff0, 0),
];

#[test]
fn facegen_colours_sizes() {
    let raw = |e: &mut Engine, case: &Case| vec![raw_vector(e, case.word(0))];
    let kinds = [Input::Of(&[0, 1, 2, 3, 4, 5])];
    Diff::new(entry!(0x0064_dc30, colours::size(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&kinds)
        .setup(raw)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_e300, colours::capacity(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&kinds)
        .setup(raw)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_de90, colours::max_size(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .ignore_calls(&IN_PLACE)
        .inputs(&kinds)
        .setup(raw)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_e2d0, colours::allocator_max_size(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&kinds)
        .setup(raw)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_db00, colours::is_empty(Ptr) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&kinds)
        .setup(raw)
        .run()
        .assert_same();
}

#[test]
fn facegen_colours_element() {
    Diff::new(entry!(0x0064_db20, colours::element(Ptr, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[2, 0, 4]),
            // The index: the first, the last there is, at the size, past it, the largest.
            Input::Of(&[0, 2, 3, 6, u32::MAX]),
        ])
        .setup(|e, case: &Case| {
            counters(e);
            let (size, capacity, proxy) = STATES[case.word(0) as usize];
            vec![vector(e, size, capacity, proxy), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_colours_assign() {
    Diff::new(entry!(0x0064_dcf0, colours::assign(Ptr, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .family(&leaf::LEAVES)
        .ignore_calls(&IN_PLACE)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            // The count: none, within, exactly, one past, past half again, past `max_size`. More
            // than one write of copies is `facegen_colours_constructions`' `_Ufill` case.
            Input::Of(&[3, 0, 1, 4, 5, 9, 0x1000_0000]),
            // The value: a colour of its own, the vector's first element, its last.
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case: &Case| {
            counters(e);
            let (size, capacity, proxy) = STATES[case.word(0) as usize];
            let this = vector(e, size, capacity, proxy);
            let first = e.mem.u32(this + 0xc);
            let value = match case.word(2) {
                1 if size != 0 => first,
                2 if size != 0 => first + 16 * (size - 1),
                _ => own_colour(e),
            };
            vec![this, case.word(1), value]
        })
        .max_cases(200)
        .run()
        .assert_same();
}

#[test]
fn facegen_colours_resize_and_clear() {
    Diff::new(entry!(0x0064_db50, colours::resize_to(Ptr, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .ignore_calls(&IN_PLACE)
        .inputs(&[Input::Of(&[0, 2, 3, 5]), Input::Of(&[3, 0, 9])])
        .setup(|e, case: &Case| {
            counters(e);
            let (size, capacity, proxy) = STATES[case.word(0) as usize];
            let this = vector(e, size, capacity, proxy);
            let value = own_colour(e);
            vec![this, case.word(1), value]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_db70, colours::clear(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .ignore_calls(&IN_PLACE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case: &Case| {
            counters(e);
            let (size, capacity, proxy) = STATES[case.word(0) as usize];
            vec![vector(e, size, capacity, proxy)]
        })
        .run()
        .assert_same();
}

/// The erased range of a vector of `size` elements at `first` with its last at `last`, by kind:
/// everything, the middle (1 to 3), none at the start, the tail after the first, the head, from
/// one element before the start to the end (`_invalid_parameter_noinfo`), none past the end (each
/// iterator's check calls it). A vector too short for a kind takes everything or nothing.
fn range(kind: u32, size: u32, first: u32, last: u32) -> (u32, u32) {
    let at = |i: u32| first.wrapping_add(16 * i);
    match kind {
        0 => (first, last),
        1 if size >= 3 => (at(1), at(3)),
        1 => (first, last),
        3 if size >= 1 => (at(1), last),
        4 if size >= 1 => (first, at(1)),
        5 => (first.wrapping_sub(16), last),
        6 => (last.wrapping_add(16), last.wrapping_add(16)),
        _ => (first, first),
    }
}

#[test]
fn facegen_colours_erase() {
    Diff::new(entry!(
        0x0064_dc50,
        colours::erase(Ptr, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .family(&leaf::LEAVES)
    .ignore_calls(&IN_PLACE)
    .inputs(&[
        Input::Of(&[2, 0, 1, 3, 4, 5, 6, 7]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        // The iterators' owner words: the vector's proxy as `begin()` gives it, or another word
        // (the erase makes both iterators again from the vector, so it reads neither).
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        counters(e);
        let (size, capacity, proxy) = STATES[case.word(0) as usize];
        let this = vector(e, size, capacity, proxy);
        let (first, last) = (e.mem.u32(this + 0xc), e.mem.u32(this + 0x10));
        let (from, to) = range(case.word(1), size, first, last);
        let owner = if case.word(2) != 0 {
            e.mem.u32(this)
        } else {
            0x0700_1234
        };
        let result = e.mem.alloc(8);
        vec![this, result, owner, from, owner, to]
    })
    .run()
    .assert_same();
}

/// The insert's vector (a state of [`STATES`]), place (0 the start, 1 one element in, 2 the end)
/// and value (0 a colour of its own, 1 the vector's first element): the call's words but the count
/// (`count`).
fn insert_words(e: &mut Engine, state: u32, place: u32, value: u32, count: u32) -> Vec<u32> {
    counters(e);
    let (size, capacity, proxy) = STATES[state as usize];
    let this = vector(e, size, capacity, proxy);
    let (first, last) = (e.mem.u32(this + 0xc), e.mem.u32(this + 0x10));
    let at = match place {
        0 => first,
        1 if size >= 1 => first + 16,
        _ => last,
    };
    let value = if value == 1 && size != 0 {
        first
    } else {
        own_colour(e)
    };
    vec![this, e.mem.u32(this), at, count, value]
}

/// The insert's inputs: the vector (no storage, storage empty, part full, full, room for more,
/// full and longer), the place, the count (none, one, three, five, past `max_size`), the value.
const INSERT_INPUTS: [Input; 4] = [
    Input::Of(&[2, 0, 1, 3, 4, 5]),
    Input::Of(&[0, 1, 2]),
    Input::Of(&[1, 0, 3, 5, 0x1000_0000]),
    Input::Of(&[0, 1]),
];

#[test]
fn facegen_colours_insert() {
    Diff::new(entry!(
        0x0064_df50,
        colours::insert_copies(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .family(&leaf::LEAVES)
    .ignore_calls(&IN_PLACE)
    .inputs(&INSERT_INPUTS)
    .setup(|e, case: &Case| insert_words(e, case.word(0), case.word(1), case.word(3), case.word(2)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_deb0,
        colours::insert(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .family(&leaf::LEAVES)
    .ignore_calls(&IN_PLACE)
    .inputs(&[
        Input::Of(&[4, 0, 5]),
        Input::Of(&[0, 1]),
        Input::Of(&[1, 3, 0x1000_0000]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| insert_words(e, case.word(0), case.word(1), case.word(3), case.word(2)))
    .run()
    .assert_same();
}

/// An iterator (8 bytes) over a vector of four elements in storage for six: at the first element
/// (kind 0), at the last (1), at the vector's last pointer (2: its check fails), past it (3), or
/// at the first without a proxy (4: the owner is 0, whose last is read at 0x10 of a mapped page
/// 0, and both checks fail).
fn iterator(e: &mut Engine, kind: u32) -> u32 {
    let this = vector(e, 4, 6, true);
    let first = e.mem.u32(this + 0xc);
    let iterator = e.mem.alloc(8);
    e.call(VECTOR_BEGIN, &args![this, iterator]);
    let at = match kind {
        1 => first + 0x30,
        2 => first + 0x40,
        3 => first + 0x50,
        _ => first,
    };
    e.mem.set_u32(iterator + 4, at);
    if kind == 4 {
        e.map(0, 0x1000);
        e.mem.set_u32(iterator, 0);
    }
    iterator
}

#[test]
fn facegen_colours_iterators() {
    let kinds = [Input::Of(&[0, 1, 2, 3, 4])];
    let one = |e: &mut Engine, case: &Case| {
        counters(e);
        vec![iterator(e, case.word(0))]
    };
    Diff::new(entry!(0x0064_dda0, colours::iterator_read(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .family(&leaf::LEAVES)
        .inputs(&kinds)
        .setup(one)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_ddf0, colours::iterator_step(Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .family(&leaf::LEAVES)
        .inputs(&kinds)
        .setup(one)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_dbd0, colours::iterator_element(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .family(&leaf::LEAVES)
        .inputs(&kinds)
        .setup(one)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0064_dbf0,
        colours::iterator_post_step(Ptr, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .family(&leaf::LEAVES)
    .inputs(&[kinds[0], Input::Of(&[0, 0x1234])])
    .setup(|e, case: &Case| {
        counters(e);
        let iterator = iterator(e, case.word(0));
        let out = e.mem.alloc(8);
        vec![iterator, out, case.word(1)]
    })
    .run()
    .assert_same();
    // The constructors, over an iterator's words left as they were.
    let words = |e: &mut Engine, _: &Case| {
        let iterator = e.mem.alloc(8);
        e.mem.set_u32(iterator, 0x0700_1234);
        e.mem.set_u32(iterator + 4, 0x0700_5678);
        vec![iterator]
    };
    Diff::new(entry!(0x0064_de50, colours::iterator_construct(Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .setup(words)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_de70, colours::iterator_base_construct(Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .setup(words)
        .run()
        .assert_same();
}

/// `std::bad_alloc`'s constructor (a stand-in answering its object) and its throw, which stops
/// the run.
fn throws(e: &mut Engine) {
    e.register(0x0044_d6c0, |_, a| a[0].into_ret());
    e.register(0x00ec_7894, |_, _| panic!("bad_alloc"));
}

/// The counts the allocations take: none, one, five, the first past 4 GB of bytes, the largest.
const ALLOCATED: [u32; 5] = [0, 1, 5, 0x1000_0000, u32::MAX];

#[test]
fn facegen_colours_storage() {
    Diff::new(entry!(0x0064_df30, colours::allocate(Ptr, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&ALLOCATED)])
        .setup(|e, case: &Case| {
            throws(e);
            vec![e.mem.alloc(4), case.word(0)]
        })
        .expect_stops(|case| case.word(0) >= 0x1000_0000)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_e430, colours::allocate_elements(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&ALLOCATED), Input::Of(&[0, 7])])
        .setup(|e, case: &Case| {
            throws(e);
            vec![case.word(0), case.word(1)]
        })
        .expect_stops(|case| case.word(0) >= 0x1000_0000)
        .run()
        .assert_same();
    // A block of `operator new`'s, or none, with a count not read.
    Diff::new(entry!(0x0064_df10, colours::deallocate(Ptr, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Flag, Input::Of(&[3, 0])])
        .setup(|e, case: &Case| {
            let block = if case.word(0) != 0 {
                e.call(0x0040_1000, &args![0x30u32]).u32()
            } else {
                0
            };
            vec![e.mem.alloc(4), block, case.word(1)]
        })
        .run()
        .assert_same();
}

/// A block of 0x20 elements at a fresh address, each word its own.
fn block(e: &mut Engine) -> u32 {
    let at = e.mem.alloc(0x200);
    for k in 0..0x80 {
        e.mem.set_u32(at + 4 * k, word(k / 4 + 3, k % 4) ^ (k << 8));
    }
    at
}

/// Where a destination is page 0 (mapped).
const ZERO: u32 = u32::MAX;

/// The copies' ranges, as byte offsets in a [`block`] (`ZERO`: the destination is address 0):
/// disjoint above and below, overlapping one element up and one down, empty, half an element up
/// (the word order shows), to address 0.
const COPY_RANGES: [(u32, u32, u32); 7] = [
    (0x00, 0x30, 0x60),
    (0x40, 0x70, 0x10),
    (0x00, 0x30, 0x10),
    (0x20, 0x50, 0x10),
    (0x10, 0x10, 0x40),
    (0x00, 0x20, 0x08),
    (0x00, 0x30, ZERO),
];

/// The backward copies' ranges (the destination is where the copies end): disjoint above,
/// overlapping one element up and one down, empty, half an element up.
const BACKWARD_RANGES: [(u32, u32, u32); 5] = [
    (0x00, 0x30, 0x90),
    (0x00, 0x30, 0x40),
    (0x40, 0x70, 0x50),
    (0x10, 0x10, 0x40),
    (0x00, 0x20, 0x28),
];

/// The first, last and destination words of `ranges[kind]` in a new [`block`].
fn copy_words(e: &mut Engine, ranges: &[(u32, u32, u32)], kind: u32) -> [u32; 3] {
    let (first, last, dest) = ranges[kind as usize];
    let at = block(e);
    let dest = if dest == ZERO {
        e.map(0, 0x1000);
        0
    } else {
        at + dest
    };
    [at + first, at + last, dest]
}

#[test]
fn facegen_colours_copies() {
    let kinds = [Input::Of(&[0, 1, 2, 3, 4, 5, 6])];
    let three = |e: &mut Engine, case: &Case| copy_words(e, &COPY_RANGES, case.word(0)).to_vec();
    // The library's forms with tags: the words are not read.
    let six = |e: &mut Engine, case: &Case| {
        let mut words = copy_words(e, &COPY_RANGES, case.word(0)).to_vec();
        words.extend([0x0700_0001, 0x0700_0002, 0x0700_0003]);
        words
    };
    let with_allocator = |e: &mut Engine, case: &Case| {
        let mut words = copy_words(e, &COPY_RANGES, case.word(0)).to_vec();
        words.push(e.mem.alloc(4));
        words
    };
    let with_allocator_and_tags = |e: &mut Engine, case: &Case| {
        let mut words = copy_words(e, &COPY_RANGES, case.word(0)).to_vec();
        words.extend([e.mem.alloc(4), 0x0700_0002, 0x0700_0003]);
        words
    };
    let ignored = in_place_but(&IN_PLACE, 0x0064_e380);
    Diff::new(entry!(0x0064_e380, colours::copy(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .ignore_calls(&ignored)
        .inputs(&kinds)
        .setup(three)
        .run()
        .assert_same();
    let ignored = in_place_but(&IN_PLACE, 0x0064_e5a0);
    Diff::new(entry!(
        0x0064_e5a0,
        colours::copy_random_access(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .ignore_calls(&ignored)
    .inputs(&kinds)
    .setup(six)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_e7f0,
        colours::copy_loop(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&kinds)
    .setup(six)
    .run()
    .assert_same();
    Diff::new(entry!(0x0064_e480, colours::ucopy(Ptr, u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .ignore_calls(&IN_PLACE)
        .inputs(&kinds)
        .setup(|e, case: &Case| {
            let mut words = vec![e.mem.alloc(0x18)];
            words.extend(copy_words(e, &COPY_RANGES, case.word(0)));
            words
        })
        .run()
        .assert_same();
    let ignored = in_place_but(&IN_PLACE, 0x0064_e630);
    Diff::new(entry!(
        0x0064_e630,
        colours::uninitialized_copy(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .ignore_calls(&ignored)
    .inputs(&kinds)
    .setup(with_allocator)
    .run()
    .assert_same();
    let ignored = in_place_but(&IN_PLACE, 0x0064_e840);
    Diff::new(entry!(
        0x0064_e840,
        colours::uninitialized_copy_dispatch(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .ignore_calls(&ignored)
    .inputs(&kinds)
    .setup(with_allocator_and_tags)
    .run()
    .assert_same();
    let ignored = in_place_but(&IN_PLACE, 0x0064_e920);
    Diff::new(entry!(
        0x0064_e920,
        colours::uninitialized_copy_checked(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .ignore_calls(&ignored)
    .inputs(&kinds)
    .setup(with_allocator)
    .run()
    .assert_same();
    let ignored = in_place_but(&IN_PLACE, 0x0064_e9c0);
    Diff::new(entry!(
        0x0064_e9c0,
        colours::uninitialized_copy_loop(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .ignore_calls(&ignored)
    .inputs(&kinds)
    .setup(with_allocator_and_tags)
    .run()
    .assert_same();
}

#[test]
fn facegen_colours_backward_copies() {
    let kinds = [Input::Of(&[0, 1, 2, 3, 4])];
    let six = |e: &mut Engine, case: &Case| {
        let mut words = copy_words(e, &BACKWARD_RANGES, case.word(0)).to_vec();
        // The category byte, as the dispatch passes it on, among other bits; two tags.
        words.extend([0x0700_1207, 0x0700_0002, 0x0700_0003]);
        words
    };
    Diff::new(entry!(0x0064_e4e0, colours::copy_backward(u32, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .ignore_calls(&IN_PLACE)
        .inputs(&kinds)
        .setup(|e, case: &Case| copy_words(e, &BACKWARD_RANGES, case.word(0)).to_vec())
        .run()
        .assert_same();
    let ignored = in_place_but(&IN_PLACE, 0x0064_e6c0);
    Diff::new(entry!(
        0x0064_e6c0,
        colours::copy_backward_dispatch(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .ignore_calls(&ignored)
    .inputs(&kinds)
    .setup(six)
    .run()
    .assert_same();
    let ignored = in_place_but(&IN_PLACE, 0x0064_e860);
    Diff::new(entry!(
        0x0064_e860,
        colours::copy_backward_random_access(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .ignore_calls(&ignored)
    .inputs(&kinds)
    .setup(six)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_e980,
        colours::copy_backward_loop(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&kinds)
    .setup(six)
    .run()
    .assert_same();
}

/// The fills' ranges and values, as byte offsets in a [`block`] (`ZERO` for the value: a colour
/// of its own): a colour of its own, the range's second element (overwritten on the way), half an
/// element into the first (read again for each), an empty range.
const FILL_RANGES: [(u32, u32, u32); 4] = [
    (0x00, 0x40, ZERO),
    (0x00, 0x40, 0x10),
    (0x00, 0x40, 0x08),
    (0x20, 0x20, ZERO),
];

/// The first, last and value words of `FILL_RANGES[kind]` in a new [`block`].
fn fill_words(e: &mut Engine, kind: u32) -> Vec<u32> {
    let (first, last, value) = FILL_RANGES[kind as usize];
    let at = block(e);
    let value = if value == ZERO {
        own_colour(e)
    } else {
        at + value
    };
    vec![at + first, at + last, value]
}

#[test]
fn facegen_colours_fills() {
    let kinds = [Input::Of(&[0, 1, 2, 3])];
    Diff::new(entry!(0x0064_e4b0, colours::fill_range(u32, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .ignore_calls(&IN_PLACE)
        .inputs(&kinds)
        .setup(|e, case: &Case| fill_words(e, case.word(0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_e680, colours::fill_loop(u32, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&kinds)
        .setup(|e, case: &Case| fill_words(e, case.word(0)))
        .run()
        .assert_same();
}

/// The constructions' destination (0 storage for more than 0x1001 copies, 1 address 0 on mapped
/// pages from 0) and value (0 a colour of its own, 1 half an element before the destination, 2
/// half an element into it): the destination and value words. The words around the destination
/// are the test's own.
fn construct_words(e: &mut Engine, dest: u32, value: u32) -> [u32; 2] {
    let dest = if dest == 1 {
        e.map(0, 0x11000);
        0
    } else {
        e.mem.alloc(0x10040) + 0x20
    };
    let around = dest.saturating_sub(0x10);
    for k in 0..0x10 {
        e.mem.set_u32(around + 4 * k, word(k / 4 + 9, k % 4));
    }
    let value = match value {
        1 if dest != 0 => dest - 8,
        2 => dest + 8,
        _ => own_colour(e),
    };
    [dest, value]
}

#[test]
fn facegen_colours_constructions() {
    // The destination, the value and the count of copies: none, one, three.
    let inputs = [
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[1, 0, 3]),
    ];
    let ufill = |inputs: &[Input]| {
        Diff::new(entry!(0x0064_e340, colours::ufill(Ptr, u32, u32, u32) -> u32))
            .goes_by_address(BATCH_NATIVES)
            .family(&facegen::FACEGEN)
            .ignore_calls(&IN_PLACE)
            .inputs(inputs)
            .setup(|e, case: &Case| {
                let [dest, value] = construct_words(e, case.word(0), case.word(1));
                vec![e.mem.alloc(0x18), dest, case.word(2), value]
            })
            .run()
            .assert_same();
    };
    ufill(&inputs);
    // Past one write of the typed side's, which only storage and a colour of its own take.
    ufill(&[Input::Of(&[0]), Input::Of(&[0]), Input::Of(&[0x1001])]);
    let ignored = in_place_but(&IN_PLACE, 0x0064_e550);
    Diff::new(entry!(
        0x0064_e550,
        colours::uninitialized_fill_n(u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .ignore_calls(&ignored)
    .inputs(&inputs)
    .setup(|e, case: &Case| {
        let [dest, value] = construct_words(e, case.word(0), case.word(1));
        vec![dest, case.word(2), value, e.mem.alloc(4)]
    })
    .run()
    .assert_same();
    let ignored = in_place_but(&IN_PLACE, 0x0064_e710);
    Diff::new(entry!(
        0x0064_e710,
        colours::fill_n_loop(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .ignore_calls(&ignored)
    .inputs(&inputs)
    .setup(|e, case: &Case| {
        let [dest, value] = construct_words(e, case.word(0), case.word(1));
        vec![dest, case.word(2), value, e.mem.alloc(4), 0x0700_0001, 0]
    })
    .run()
    .assert_same();
    let ignored = in_place_but(&IN_PLACE, 0x0064_e7d0);
    Diff::new(entry!(0x0064_e7d0, colours::construct(Ptr, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .ignore_calls(&ignored)
        .inputs(&inputs[..2])
        .setup(|e, case: &Case| {
            let [dest, value] = construct_words(e, case.word(0), case.word(1));
            vec![e.mem.alloc(4), dest, value]
        })
        .run()
        .assert_same();
    let ignored = in_place_but(&IN_PLACE, 0x0064_e8c0);
    Diff::new(entry!(0x0064_e8c0, colours::construct_at(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .ignore_calls(&ignored)
        .inputs(&inputs[..2])
        .setup(|e, case: &Case| construct_words(e, case.word(0), case.word(1)).to_vec())
        .run()
        .assert_same();
}

#[test]
fn facegen_colours_destroys() {
    // A range of three elements, or none; the destroys call only the empty destructor.
    let inputs = [Input::Of(&[0x30, 0])];
    let ignored = in_place_but(&IN_PLACE, 0x0064_dee0);
    Diff::new(entry!(0x0064_dee0, colours::destroy(Ptr, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .ignore_calls(&ignored)
        .inputs(&inputs)
        .setup(|e, case: &Case| {
            let at = block(e);
            vec![e.mem.alloc(0x18), at, at + case.word(0)]
        })
        .run()
        .assert_same();
    let ignored = in_place_but(&IN_PLACE, 0x0064_e3f0);
    Diff::new(entry!(0x0064_e3f0, colours::destroy_range(u32, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .ignore_calls(&ignored)
        .inputs(&inputs)
        .setup(|e, case: &Case| {
            let at = block(e);
            vec![at, at + case.word(0), e.mem.alloc(4)]
        })
        .run()
        .assert_same();
    let ignored = in_place_but(&IN_PLACE, 0x0064_e600);
    Diff::new(entry!(
        0x0064_e600,
        colours::destroy_loop(u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .ignore_calls(&ignored)
    .inputs(&inputs)
    .setup(|e, case: &Case| {
        let at = block(e);
        vec![at, at + case.word(0), e.mem.alloc(4), 0x0700_0001]
    })
    .run()
    .assert_same();
}

/// The callee the typed `_Tidy` of the 6-byte element vector does not call: the range's destroy
/// (`0065f400`), with the iterator tag and the empty element destroys under it.
const TIDY_IGNORED: [u32; 1] = [0x0065_f400];

/// A 6-byte element vector (0x18 bytes) by its storage state: none (the three pointers 0 or left
/// with other words), storage of 8 elements holding `size` of them (at most 8), end of storage at
/// an odd byte (a count rounded toward zero), or below the first (a negative count). The storage
/// comes from `operator new`, so the deallocate's `operator delete` frees a real block.
fn six_vector(e: &mut Engine, state: u32, size: u32) -> u32 {
    let this = e.mem.alloc(0x18);
    e.mem.set_u32(this, 0x0700_0000);
    e.mem.set_u32(this + 4, 0x0700_0004);
    e.mem.set_u32(this + 8, 0x0700_0008);
    if state < 2 {
        let other = if state == 1 { 0x0700_1234 } else { 0 };
        e.mem.set_u32(this + 0x10, other);
        e.mem.set_u32(this + 0x14, other.wrapping_mul(3));
        return this;
    }
    let storage = e.call(0x0040_1000, &args![6 * 9]).u32();
    for i in 0..6 * 9 {
        e.mem.set_u8(storage + i, (i * 7 + 3) as u8);
    }
    let size = size.min(8);
    let end = match state {
        2 => storage + 6 * 8,
        3 => storage + 6 * 8 + 5,
        _ => storage.wrapping_sub(7),
    };
    e.mem.set_u32(this + 0xc, storage);
    e.mem.set_u32(this + 0x10, storage + 6 * size);
    e.mem.set_u32(this + 0x14, end);
    this
}

#[test]
fn facegen_six_vector_tidy() {
    Diff::new(entry!(0x0065_f430, vectors::tidy(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .family(&leaf::LEAVES)
        .ignore_calls(&TIDY_IGNORED)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            // The elements: none, one, some, the storage full.
            Input::Of(&[0, 1, 5, 8]),
        ])
        .setup(|e, case: &Case| vec![six_vector(e, case.word(0), case.word(1))])
        .run()
        .assert_same();
}
