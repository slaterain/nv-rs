//! The differential tests of the EGM and EGT morph data's vectors (`engine_typed::facegen::vectors`)
//! against their translations: the 6-byte element vectors, the byte vectors, the 0x1c-byte EGM
//! morphs and the 0x58-byte EGT morphs, with their library templates.
//!
//! The vectors are real: made by the translations of their own constructors (`00ab0a80`,
//! `00ab2e70`, the container proxy's allocation `0044d670`) and given storage by their own `_Buy`
//! (`0065f380`) or reserve (`00657ee0`), or by `operator new` for the morph vectors, every morph's
//! own vectors made the same way. Every helper the functions reach runs as the game's translation
//! (the checked iterators, `operator new` and `delete`, `memmove_s`, the CRT's vector iterators,
//! the morphs' constructors, destructors and assignments), but four doubles of the test's own:
//! `_invalid_parameter_noinfo` and `_CxxThrowException` count their calls (the CRT's handler words
//! are not mapped here, and a throw does not come back in the game), the face-gen memory manager's
//! free (`00aa4060`) counts and keeps the block it is given (its manager is not made here), and in
//! the allocation tests `operator new` answers a small block of its own and keeps the size asked
//! for (the sizes asked there reach gigabytes).
//!
//! The morphs' floats include a signalling NaN, which a copy through the x87 stack quiets.
//!
//! Every test's name starts with `facegen_vectors_`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;

use engine_typed::facegen::{self, vectors};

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

/// The counters: `_invalid_parameter_noinfo` (+0), `_CxxThrowException` (+4), the memory
/// manager's free (+8, the last block at +0xc), and the size `operator new` was last asked for
/// (+0x10).
const COUNTERS: u32 = 0x0300_0000;

/// `operator new` (`cdecl`: the size).
const OPERATOR_NEW: u32 = 0x0040_1000;

/// The floats of the morphs: 1, a signalling NaN, -0 and a quiet NaN with a payload.
const SCALES: [u32; 4] = [0x3f80_0000, 0x7f80_0001, 0x8000_0000, 0x7fc1_2345];

/// The 6-byte vector's range destroy (`0065f400`), which the typed `_Tidy` (`0065f430`) does in
/// place: its elements' destroy is empty.
const TIDY_DESTROY: [u32; 1] = [0x0065_f400];

/// The families every test has on.
trait Vectors {
    fn vectors(self) -> Diff;
}

impl Vectors for Diff {
    fn vectors(self) -> Diff {
        self.family(&facegen::FACEGEN)
            .family(&leaf::LEAVES)
            .max_cases(256)
    }
}

/// One more on the counter at `at`.
fn counted(e: &mut Engine, at: u32) -> Ret {
    let count = e.mem.u32(at);
    e.mem.set_u32(at, count + 1);
    Ret::default()
}

/// The doubles every test has (see the module's words), and the length error's text.
fn world(e: &mut Engine) {
    e.map(COUNTERS, 0x1000);
    e.register(0x00ec_7c56, |e, _| counted(e, COUNTERS));
    e.register(0x00ec_7894, |e, _| counted(e, COUNTERS + 4));
    e.register(0x00aa_4060, |e, a| {
        e.mem.set_u32(COUNTERS + 0xc, a[1]);
        counted(e, COUNTERS + 8)
    });
    e.map(0x0101_7000, 0x1000);
    e.mem.set_cstr(0x0101_73c4, b"vector<T> too long");
}

/// [`world`] with `operator new` answering a block of 0x20 bytes of its own.
fn small_new_world(e: &mut Engine) {
    world(e);
    e.register(OPERATOR_NEW, |e, a| {
        e.mem.set_u32(COUNTERS + 0x10, a[0]);
        Ret {
            eax: e.mem.alloc(0x20),
            ..Ret::default()
        }
    });
}

/// `bytes` bytes of a pattern from `at` on.
fn pattern(e: &mut Engine, at: u32, bytes: u32, seed: u32) {
    for i in 0..bytes {
        e.mem.set_u8(at + i, (i * 7 + seed) as u8);
    }
}

/// A block from `operator new` of `bytes` bytes (at least one), filled with a pattern.
fn block(e: &mut Engine, bytes: u32, seed: u32) -> u32 {
    let at = e.call(OPERATOR_NEW, &args![bytes.max(1)]).u32();
    pattern(e, at, bytes, seed);
    at
}

/// A vector with its three pointers as given (no proxy): for the counts and capacities.
fn raw_vector(e: &mut Engine, first: u32, last: u32, end: u32) -> u32 {
    let this = e.mem.alloc(0x18);
    for (offset, word) in [(0, 0x0700_0000), (4, 0x0700_0004), (8, 0x0700_0008)] {
        e.mem.set_u32(this + offset, word);
    }
    e.mem.set_u32(this + 0xc, first);
    e.mem.set_u32(this + 0x10, last);
    e.mem.set_u32(this + 0x14, end);
    this
}

/// The raw vectors' pointer states for elements of `size` bytes: no storage, storage of 8 elements
/// holding none, three or all, its end at an odd byte, below the first (a negative count), and the
/// pointers left as other words without a first.
fn raw_state(e: &mut Engine, state: u32, size: u32) -> u32 {
    let storage = e.mem.alloc(size * 9);
    match state {
        0 => raw_vector(e, 0, 0, 0),
        1 => raw_vector(e, storage, storage, storage + 8 * size),
        2 => raw_vector(e, storage, storage + 3 * size, storage + 8 * size),
        3 => raw_vector(e, storage, storage + 8 * size, storage + 8 * size),
        4 => raw_vector(e, storage, storage + 3 * size + 1, storage + 8 * size + 5),
        5 => raw_vector(e, storage, storage.wrapping_sub(7), storage.wrapping_sub(7)),
        _ => raw_vector(e, 0, 0x0700_1234, 0x0700_4321),
    }
}

/// A 6-byte vector made at `this` (`00ab0a80`), with storage for `capacity` elements (`0065f380`)
/// when that is not 0, holding `size` of them.
fn six_vector_at(e: &mut Engine, this: u32, size: u32, capacity: u32) {
    e.call(0x00ab_0a80, &args![this]);
    if capacity != 0 {
        e.call(0x0065_f380, &args![this, capacity]);
    }
    let size = size.min(capacity);
    let first = e.mem.u32(this + 0xc);
    pattern(e, first, 6 * size, this);
    e.mem.set_u32(this + 0x10, first + 6 * size);
}

fn six_vector(e: &mut Engine, size: u32, capacity: u32) -> u32 {
    let this = e.mem.alloc(0x18);
    six_vector_at(e, this, size, capacity);
    this
}

/// A byte vector made at `this` (`00ab2e70`), with storage for `capacity` bytes (`00657ee0`) when
/// that is not 0, holding `size` of them.
fn byte_vector_at(e: &mut Engine, this: u32, size: u32, capacity: u32) {
    e.call(0x00ab_2e70, &args![this]);
    if capacity != 0 {
        e.call(0x0065_7ee0, &args![this, capacity]);
    }
    let size = size.min(capacity);
    let first = e.mem.u32(this + 0xc);
    pattern(e, first, size, this);
    e.mem.set_u32(this + 0x10, first + size);
}

fn byte_vector(e: &mut Engine, size: u32, capacity: u32) -> u32 {
    let this = e.mem.alloc(0x18);
    byte_vector_at(e, this, size, capacity);
    this
}

/// An EGM morph at `at`: a float of [`SCALES`] and a 6-byte vector of `seed % 3` elements.
fn morph_at(e: &mut Engine, at: u32, seed: u32) {
    e.mem.set_u32(at, SCALES[(seed % 4) as usize]);
    six_vector_at(e, at + 4, seed % 3, 4);
}

fn morph(e: &mut Engine, seed: u32) -> u32 {
    let at = e.mem.alloc(0x1c);
    morph_at(e, at, seed);
    at
}

/// An EGT morph at `at`: its four words (the first a float of [`SCALES`]) and three byte vectors.
fn texture_morph_at(e: &mut Engine, at: u32, seed: u32) {
    e.mem.set_u32(at, SCALES[(seed % 4) as usize]);
    for (k, word) in [(1u32, 8 + seed), (2, 3), (3, 4 - seed % 2)] {
        e.mem.set_u32(at + 4 * k, word);
    }
    for k in 0..3 {
        byte_vector_at(e, at + 0x10 + 0x18 * k, (seed + k) % 4, 4);
    }
}

fn texture_morph(e: &mut Engine, seed: u32) -> u32 {
    let at = e.mem.alloc(0x58);
    texture_morph_at(e, at, seed);
    at
}

/// A vector of `size` records of `record` bytes (each made by `make`) in storage for `capacity`
/// from `operator new`, its proxy from `0044d670`.
fn record_vector(
    e: &mut Engine,
    size: u32,
    capacity: u32,
    record: u32,
    make: fn(&mut Engine, u32, u32),
) -> u32 {
    let this = e.mem.alloc(0x18);
    let proxy = e.call(0x0044_d670, &args![1u32, 0u32]).u32();
    e.mem.set_u32(proxy, this);
    e.mem.set_u32(this, proxy);
    let size = size.min(capacity);
    let first = if capacity == 0 {
        0
    } else {
        block(e, record * capacity, 0)
    };
    e.mem.set_u32(this + 0xc, first);
    e.mem.set_u32(this + 0x10, first + record * size);
    e.mem.set_u32(this + 0x14, first + record * capacity);
    for i in 0..size {
        make(e, first + record * i, i);
    }
    this
}

fn morph_vector(e: &mut Engine, size: u32, capacity: u32) -> u32 {
    record_vector(e, size, capacity, 0x1c, morph_at)
}

fn texture_vector(e: &mut Engine, size: u32, capacity: u32) -> u32 {
    record_vector(e, size, capacity, 0x58, texture_morph_at)
}

/// The vector states of the vector tests: (elements, storage for).
const STATES: [(u32, u32); 6] = [(0, 0), (0, 4), (2, 4), (4, 4), (1, 8), (3, 3)];

/// The vector's checked iterator words for element `index` of `size`-byte elements: its proxy and
/// pointer.
fn iterator(e: &Engine, vector: u32, index: u32, size: u32) -> (u32, u32) {
    let first = e.mem.u32(vector + 0xc);
    (
        e.mem.u32(vector),
        first.wrapping_add(size.wrapping_mul(index)),
    )
}

/// A range of a vector of `count` elements by kind: everything, the middle (1 to 3), the tail
/// after the first, the head, none, and from one element before the start (a failed check).
fn range(kind: u32, count: u32) -> (u32, u32) {
    match kind {
        0 => (0, count),
        1 if count >= 3 => (1, 3),
        2 if count >= 1 => (1, count),
        3 if count >= 1 => (0, 1),
        5 => (u32::MAX, count),
        _ => (0, 0),
    }
}

// ---- Counts, capacities and tiny members ------------------------------------------------------

#[test]
fn facegen_vectors_counts() {
    Diff::new(entry!(0x0065_f2e0, vectors::capacity_six(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case: &Case| vec![raw_state(e, case.word(0), 6)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_f4b0, vectors::capacity_bytes(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case: &Case| vec![raw_state(e, case.word(0), 1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_7bc0, vectors::size_six(Ptr) -> i32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case: &Case| vec![raw_state(e, case.word(0), 6)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_7c00, vectors::size_morphs(Ptr) -> i32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case: &Case| vec![raw_state(e, case.word(0), 0x1c)])
        .run()
        .assert_same();
    // The index: the first, the last of three, one past, far past, and -1.
    Diff::new(entry!(0x0065_7c20, vectors::morph_at(Ptr, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 2, 3, 9, u32::MAX]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            vec![raw_state(e, case.word(0), 0x1c), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_vectors_max_sizes() {
    Diff::new(entry!(0x0065_f7c0, vectors::allocator_max_size_six(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_f7f0, vectors::allocator_max_size_bytes(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_f580, vectors::max_size_six(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0x1000, 0x0700_0000])])
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_f6e0, vectors::max_size_bytes(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0x1000, 0x0700_0000])])
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_fd70, vectors::first_word(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Word, Input::Of(&[0, 7]), Input::Of(&[0, 9])])
        .run()
        .assert_same();
}

/// A checked iterator in memory: the proxy of a real vector (or 0) and a pointer into it.
fn iterator_in_memory(e: &mut Engine, proxy: bool, index: u32) -> u32 {
    let vector = six_vector(e, 3, 4);
    let (owner, pointer) = iterator(e, vector, index, 6);
    let at = e.mem.alloc(8);
    e.mem.set_u32(at, if proxy { owner } else { 0 });
    e.mem.set_u32(at + 4, pointer);
    at
}

#[test]
fn facegen_vectors_unwraps() {
    Diff::new(entry!(0x0065_fe40, vectors::unwrap(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Flag, Input::Of(&[0, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            vec![iterator_in_memory(e, case.word(0) != 0, case.word(1))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_0250, vectors::unwrap_checked(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Flag, Input::Of(&[0, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            vec![iterator_in_memory(e, case.word(0) != 0, case.word(1))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_0400, vectors::iterator_word(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Flag, Input::Of(&[0, 0x5a])])
        .setup(|e, case: &Case| {
            world(e);
            vec![iterator_in_memory(e, case.word(0) != 0, 1), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_vectors_iterators() {
    // The vectors: none, empty storage, some elements; the result's place.
    Diff::new(entry!(0x0065_f550, vectors::end_iterator(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            let (size, capacity) = STATES[case.word(0) as usize];
            let this = six_vector(e, size, capacity);
            vec![this, e.mem.alloc(8)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_fd10, vectors::begin_a(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            let (size, capacity) = STATES[case.word(0) as usize];
            let this = six_vector(e, size, capacity);
            vec![this, e.mem.alloc(8)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_fd40, vectors::end_a(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            let (size, capacity) = STATES[case.word(0) as usize];
            let this = six_vector(e, size, capacity);
            vec![this, e.mem.alloc(8)]
        })
        .run()
        .assert_same();
}

/// An iterator to advance: a real vector's proxy (or 0, with page 0 mapped for the container the
/// code then reads there) and a pointer at element 1 of four, `size` bytes each.
fn advance_world(e: &mut Engine, proxy: bool, size: u32) -> u32 {
    world(e);
    let vector = match size {
        6 => six_vector(e, 4, 4),
        1 => byte_vector(e, 4, 4),
        _ => texture_vector(e, 4, 4),
    };
    let (owner, pointer) = iterator(e, vector, 1, size);
    if !proxy {
        e.map(0, 0x1000);
    }
    let at = e.mem.alloc(8);
    e.mem.set_u32(at, if proxy { owner } else { 0 });
    e.mem.set_u32(at + 4, pointer);
    at
}

/// The counts an iterator moves by: none, to the last, to the end, past it, back to the first,
/// before it.
const ADVANCES: [u32; 6] = [0, 2, 3, 4, u32::MAX, 0xffff_fffe];

#[test]
fn facegen_vectors_advances() {
    Diff::new(entry!(0x00ab_2150, vectors::advance_six(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Flag, Input::Of(&ADVANCES)])
        .setup(|e, case: &Case| vec![advance_world(e, case.word(0) != 0, 6), case.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_43d0, vectors::advance_bytes(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Flag, Input::Of(&ADVANCES)])
        .setup(|e, case: &Case| vec![advance_world(e, case.word(0) != 0, 1), case.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_4310, vectors::advance_texture_morphs(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Flag, Input::Of(&ADVANCES)])
        .setup(|e, case: &Case| vec![advance_world(e, case.word(0) != 0, 0x58), case.word(1)])
        .run()
        .assert_same();
}

// ---- Tidy, destroy and release -----------------------------------------------------------------

/// A 4-byte element vector for its `_Tidy` (a folded body forms and SpeedTree reach too): no
/// storage, or storage of 8 from `operator new` holding `size`, its end whole, at an odd byte, or
/// below the first (a negative count that is no multiple of 4: `SAR` and a division differ).
fn word_vector(e: &mut Engine, state: u32, size: u32) -> u32 {
    if state == 0 {
        return raw_vector(e, 0, 0x0700_1234, 0x0700_2345);
    }
    let storage = block(e, 4 * 9, 5);
    let end = match state {
        1 => storage + 4 * 8,
        2 => storage + 4 * 8 + 3,
        _ => storage.wrapping_sub(7),
    };
    raw_vector(e, storage, storage + 4 * size, end)
}

#[test]
fn facegen_vectors_tidy_words() {
    Diff::new(entry!(0x0065_f240, vectors::tidy_words(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 8])])
        .setup(|e, case: &Case| {
            world(e);
            vec![word_vector(e, case.word(0), case.word(1))]
        })
        .run()
        .assert_same();
}

/// A range of `count` 6-byte elements in a block of its own: its first and last.
fn six_range(e: &mut Engine, count: u32) -> (u32, u32) {
    let first = block(e, 6 * count, 1);
    (first, first + 6 * count)
}

#[test]
fn facegen_vectors_destroys() {
    // `this`'s allocator and a range the empty destroy only passes on.
    Diff::new(entry!(0x0065_f2b0, vectors::destroy_a(Ptr, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[
            Input::Of(&[0x0700_0000, 0x0700_1000]),
            Input::Of(&[0, 0x100]),
            Input::Of(&[0, 0x106, 0x101]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_f960, vectors::destroy_range_a(u32, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[
            Input::Of(&[0, 0x100]),
            Input::Of(&[0, 0x106]),
            Input::Of(&[0x0700_0008, 7]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            case.words()
        })
        .run()
        .assert_same();
    // Ranges of none, one and three elements: one destroy an element.
    Diff::new(entry!(0x0065_f400, vectors::destroy_b(Ptr, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let this = six_vector(e, 0, 0);
            let (first, last) = six_range(e, case.word(0));
            vec![this, first, last]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_f9a0, vectors::destroy_range_b(u32, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let allocator = six_vector(e, 0, 0) + 8;
            let (first, last) = six_range(e, case.word(0));
            vec![first, last, allocator]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_ff00,
        vectors::destroy_each_b(u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 0x5a])])
    .setup(|e, case: &Case| {
        world(e);
        let allocator = six_vector(e, 0, 0) + 8;
        let (first, last) = six_range(e, case.word(0));
        vec![first, last, allocator, case.word(1)]
    })
    .run()
    .assert_same();
}

// ---- Allocation, buy and reserve ----------------------------------------------------------------

/// The element counts of the allocations: none, one, some, the most 6-byte elements, one more
/// (`0xffffffff / count` below 6), a size that wraps, and all ones.
const ALLOCATIONS: [u32; 7] = [0, 1, 7, 0x2aaa_aaaa, 0x2aaa_aaab, 0x3000_0000, u32::MAX];

#[test]
fn facegen_vectors_allocate() {
    Diff::new(entry!(0x0065_f9e0, vectors::allocate_six_elements(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&ALLOCATIONS), Input::Of(&[0, 0x1234])])
        .setup(|e, case: &Case| {
            small_new_world(e);
            case.words()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_f6c0, vectors::allocate_six(Ptr, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0x0700_0000]), Input::Of(&ALLOCATIONS)])
        .setup(|e, case: &Case| {
            small_new_world(e);
            case.words()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_f7a0, vectors::allocate_bytes(Ptr, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0x0700_0000]), Input::Of(&ALLOCATIONS)])
        .setup(|e, case: &Case| {
            small_new_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

/// A vector of 0x18 bytes of other words, for a buy or reserve that clears them.
fn dirty_vector(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x18);
    pattern(e, this, 0x18, 0x40);
    this
}

#[test]
fn facegen_vectors_buy_and_reserve() {
    // The count: none, one, some, the most, one past it (the length error, which comes back here).
    Diff::new(entry!(0x0065_f380, vectors::buy_six(Ptr, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 5, 0x2aaa_aaaa, 0x2aaa_aaab, u32::MAX])])
        .setup(|e, case: &Case| {
            small_new_world(e);
            vec![dirty_vector(e), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_7ee0, vectors::reserve_bytes(Ptr, u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x8000_0000, u32::MAX])])
        .setup(|e, case: &Case| {
            small_new_world(e);
            vec![dirty_vector(e), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_vectors_length_error() {
    Diff::new(entry!(0x0065_f640, vectors::length_error()))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

// ---- Erase and clear -------------------------------------------------------------------------

/// The words of an erase of the 6-byte vector of state `state` over the range of `kind`: the
/// vector, the result's place and both iterators.
fn erase_world(e: &mut Engine, state: u32, kind: u32) -> Vec<u32> {
    world(e);
    let (size, capacity) = STATES[state as usize];
    let this = six_vector(e, size, capacity);
    let (from, to) = range(kind, size.min(capacity));
    let (first_owner, first) = iterator(e, this, from, 6);
    let (last_owner, last) = iterator(e, this, to, 6);
    let result = e.mem.alloc(8);
    vec![this, result, first_owner, first, last_owner, last]
}

#[test]
fn facegen_vectors_erase_and_clear() {
    Diff::new(entry!(
        0x0065_f5a0,
        vectors::erase_b(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[
        Input::Of(&[2, 0, 1, 3, 4, 5]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
    ])
    .setup(|e, case: &Case| erase_world(e, case.word(0), case.word(1)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_f700,
        vectors::erase_a(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[
        Input::Of(&[2, 0, 1, 3, 4, 5]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
    ])
    .setup(|e, case: &Case| erase_world(e, case.word(0), case.word(1)))
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_f320, vectors::clear_b(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case: &Case| {
            world(e);
            let (size, capacity) = STATES[case.word(0) as usize];
            vec![six_vector(e, size, capacity)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_f4f0, vectors::clear_a(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case: &Case| {
            world(e);
            let (size, capacity) = STATES[case.word(0) as usize];
            vec![six_vector(e, size, capacity)]
        })
        .run()
        .assert_same();
}

// ---- Copies of 6-byte elements and bytes ----------------------------------------------------------

/// A source of 4 elements of `size` bytes and the copy's range and destination by kind: all four
/// to a block of their own, none, two down by one element (overlapping), two up by one element
/// (overlapping), one to a block of its own; and with `backward` a range whose last is below its
/// first (a negative count).
fn copy_world(e: &mut Engine, kind: u32, size: u32) -> (u32, u32, u32) {
    world(e);
    let source = block(e, 6 * size, 2);
    let other = block(e, 6 * size, 9);
    let at = |i: u32| source + size * i;
    match kind {
        0 => (at(1), at(5), other),
        1 => (at(1), at(1), other),
        2 => (at(2), at(4), at(1)),
        3 => (at(1), at(3), at(2)),
        4 => (at(0), at(1), other + 1),
        _ => (at(3), at(1), other),
    }
}

#[test]
fn facegen_vectors_copies() {
    // A backward range runs the element loop (`00660030`) on until it writes past memory, as the
    // exe's does.
    Diff::new(entry!(0x0065_f820, vectors::copy_b(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .expect_stops(|case| case.word(0) == 5)
        .setup(|e, case: &Case| {
            let (first, last, destination) = copy_world(e, case.word(0), 6);
            vec![first, last, destination]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_f8c0, vectors::copy_a(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case: &Case| {
            let (first, last, destination) = copy_world(e, case.word(0), 6);
            vec![first, last, destination]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_fd80,
        vectors::copy_b_elements(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 0x5a])])
    .setup(|e, case: &Case| {
        let (first, last, destination) = copy_world(e, case.word(0), 6);
        vec![first, last, destination, case.word(1), 1, 2]
    })
    .run()
    .assert_same();
    // The byte moves: a negative count moves nothing in `0065fe60`.
    Diff::new(entry!(
        0x0065_fe60,
        vectors::move_a(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 0x5a])])
    .setup(|e, case: &Case| {
        let (first, last, destination) = copy_world(e, case.word(0), 6);
        vec![first, last, destination, case.word(1), 1, 2]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_0270,
        vectors::move_bytes(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 0x5a])])
    .setup(|e, case: &Case| {
        let (first, last, destination) = copy_world(e, case.word(0), 1);
        vec![first, last, destination, case.word(1), 1, 2]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_0030,
        vectors::copy_six_elements(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 0x5a])])
    .setup(|e, case: &Case| {
        let (first, last, destination) = copy_world(e, case.word(0), 6);
        vec![first, last, destination, case.word(1), 1, 2]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_vectors_uninitialized_copies() {
    // Into storage of a 6-byte vector (its allocator) from a block of elements.
    Diff::new(entry!(0x0065_f890, vectors::ucopy_a(Ptr, u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case: &Case| {
            let (first, last, destination) = copy_world(e, case.word(0), 6);
            vec![six_vector(e, 0, 0), first, last, destination]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_f930, vectors::ucopy_b(Ptr, u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case: &Case| {
            let (first, last, destination) = copy_world(e, case.word(0), 1);
            vec![byte_vector(e, 0, 0), first, last, destination]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_fde0,
        vectors::uninitialized_copy_a(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| {
        let (first, last, destination) = copy_world(e, case.word(0), 6);
        vec![first, last, destination, six_vector(e, 0, 0) + 8]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_fea0,
        vectors::uninitialized_copy_b(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| {
        let (first, last, destination) = copy_world(e, case.word(0), 1);
        vec![first, last, destination, byte_vector(e, 0, 0) + 8]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_0070,
        vectors::construct_six_elements(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 0x5a])])
    .setup(|e, case: &Case| {
        let (first, last, destination) = copy_world(e, case.word(0), 6);
        vec![
            first,
            last,
            destination,
            six_vector(e, 0, 0) + 8,
            case.word(1),
            0,
        ]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_2260,
        vectors::copy_six_past_end(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| {
        let (first, last, destination) = copy_world(e, case.word(0), 6);
        vec![first, last, destination, six_vector(e, 0, 0) + 8]
    })
    .run()
    .assert_same();
}

/// The checked iterators of a copy of the 6-byte vector (or byte vector with `bytes`) of four
/// elements: from `from` to `to`, into a block, with that vector's allocator.
fn checked_copy_world(e: &mut Engine, bytes: bool, from: u32, to: u32) -> Vec<u32> {
    world(e);
    let (vector, size) = if bytes {
        (byte_vector(e, 4, 4), 1)
    } else {
        (six_vector(e, 4, 4), 6)
    };
    let (first_owner, first) = iterator(e, vector, from, size);
    let (last_owner, last) = iterator(e, vector, to, size);
    let destination = block(e, 4 * size, 7);
    vec![
        first_owner,
        first,
        last_owner,
        last,
        destination,
        vector + 8,
    ]
}

/// The copied ranges: all, none, the middle two, the last.
const COPIED: [(u32, u32); 4] = [(0, 4), (2, 2), (1, 3), (3, 4)];

#[test]
fn facegen_vectors_checked_copies() {
    Diff::new(entry!(
        0x0066_0130,
        vectors::checked_uninitialized_copy_a(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        let (from, to) = COPIED[case.word(0) as usize];
        checked_copy_world(e, false, from, to)
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_0190,
        vectors::checked_uninitialized_copy_bytes(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        let (from, to) = COPIED[case.word(0) as usize];
        checked_copy_world(e, true, from, to)
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_ff30,
        vectors::ucopy_checked_a(Ptr, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        let (from, to) = COPIED[case.word(0) as usize];
        let words = checked_copy_world(e, false, from, to);
        let mut all = vec![words[5] - 8];
        all.extend_from_slice(&words[..5]);
        all
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_ff60,
        vectors::ucopy_checked_bytes(Ptr, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        let (from, to) = COPIED[case.word(0) as usize];
        let words = checked_copy_world(e, true, from, to);
        let mut all = vec![words[5] - 8];
        all.extend_from_slice(&words[..5]);
        all
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_vectors_construct_six() {
    // The place: a block, or 0 (placement `new` answers it, so nothing is copied).
    Diff::new(entry!(0x0066_02b0, vectors::construct_six_at(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            let value = block(e, 6, 3);
            let place = if case.word(0) != 0 { block(e, 6, 8) } else { 0 };
            vec![place, value]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_01f0, vectors::construct_six(Ptr, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            let value = block(e, 6, 3);
            let place = if case.word(0) != 0 { block(e, 6, 8) } else { 0 };
            vec![0x0700_0000, place, value]
        })
        .run()
        .assert_same();
}

// ---- Copy constructors and the record copies ---------------------------------------------------

#[test]
fn facegen_vectors_copy_constructors() {
    // The other vector: none, empty storage, some, full.
    Diff::new(entry!(0x0065_fb10, vectors::copy_construct_a(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let (size, capacity) = STATES[case.word(0) as usize];
            let other = six_vector(e, size, capacity);
            vec![dirty_vector(e), other]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_fc10, vectors::copy_construct_bytes(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let (size, capacity) = STATES[case.word(0) as usize];
            let other = byte_vector(e, size, capacity);
            vec![dirty_vector(e), other]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_fa80, vectors::copy_construct_morph(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let source = morph(e, case.word(0));
            vec![e.mem.alloc(0x1c), source]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_fab0,
        vectors::copy_construct_texture_morph(Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        world(e);
        let source = texture_morph(e, case.word(0));
        vec![e.mem.alloc(0x58), source]
    })
    .run()
    .assert_same();
}

/// A morph (or with `texture` an EGT morph) of `seed` and a place for its copy, or 0.
fn record_construct_world(e: &mut Engine, texture: bool, place: bool, seed: u32) -> (u32, u32) {
    world(e);
    let (value, size) = if texture {
        (texture_morph(e, seed), 0x58)
    } else {
        (morph(e, seed), 0x1c)
    };
    let place = if place { block(e, size, 4) } else { 0 };
    (place, value)
}

#[test]
fn facegen_vectors_record_constructs() {
    Diff::new(entry!(0x0066_0410, vectors::construct_morph_at(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            let (place, value) = record_construct_world(e, false, case.word(0) != 0, case.word(1));
            vec![place, value]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_0490, vectors::construct_texture_morph_at(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            let (place, value) = record_construct_world(e, true, case.word(0) != 0, case.word(1));
            vec![place, value]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_0300, vectors::construct_morph(Ptr, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Flag, Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            let (place, value) = record_construct_world(e, false, case.word(0) != 0, case.word(1));
            vec![0x0700_0000, place, value]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_0320,
        vectors::construct_texture_morph(Ptr, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        let (place, value) = record_construct_world(e, true, case.word(0) != 0, case.word(1));
        vec![0x0700_0000, place, value]
    })
    .run()
    .assert_same();
}

/// A range of `count` morphs (or EGT morphs) of a vector of three, the place for their copies
/// and the allocator: `[first, last, destination, allocator]`.
fn records_world(e: &mut Engine, texture: bool, count: u32) -> Vec<u32> {
    world(e);
    let (vector, size) = if texture {
        (texture_vector(e, 3, 3), 0x58)
    } else {
        (morph_vector(e, 3, 3), 0x1c)
    };
    let first = e.mem.u32(vector + 0xc);
    let destination = block(e, size * 3, 6);
    vec![first, first + size * count, destination, vector + 8]
}

#[test]
fn facegen_vectors_record_copies() {
    Diff::new(entry!(
        0x0065_ff90,
        vectors::uninitialized_copy_morphs(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case: &Case| records_world(e, false, case.word(0)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_ffe0,
        vectors::uninitialized_copy_texture_morphs(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case: &Case| records_world(e, true, case.word(0)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_0340,
        vectors::uninitialized_copy_morph_records(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case: &Case| records_world(e, false, case.word(0)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_03a0,
        vectors::uninitialized_copy_texture_morph_records(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case: &Case| records_world(e, true, case.word(0)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_0210,
        vectors::forward_morphs(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 0x5a])])
    .setup(|e, case: &Case| {
        let mut words = records_world(e, false, case.word(0));
        words.extend([case.word(1), 1]);
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_0230,
        vectors::forward_texture_morphs(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 0x5a])])
    .setup(|e, case: &Case| {
        let mut words = records_world(e, true, case.word(0));
        words.extend([case.word(1), 1]);
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_0510,
        vectors::construct_morphs(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 0x5a])])
    .setup(|e, case: &Case| {
        let mut words = records_world(e, false, case.word(0));
        words.extend([case.word(1), 1]);
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_05d0,
        vectors::construct_texture_morphs(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 0x5a])])
    .setup(|e, case: &Case| {
        let mut words = records_world(e, true, case.word(0));
        words.extend([case.word(1), 1]);
        words
    })
    .run()
    .assert_same();
}

// ---- Fills and backward copies -----------------------------------------------------------------

/// A fill's words: the place (a block of `count` records of `size` bytes, or 0 with page 0 mapped:
/// the copy at 0 is left out, the ones after it land there), the count, the value, the allocator
/// and two tags.
fn fill_world(e: &mut Engine, size: u32, place: bool, count: u32) -> Vec<u32> {
    world(e);
    let value = match size {
        6 => block(e, 6, 3),
        0x1c => morph(e, 1),
        _ => texture_morph(e, 2),
    };
    let place = if place {
        block(e, size * count, 8)
    } else {
        e.map(0, 0x1000);
        0
    };
    vec![place, count, value, 0x0700_0008, 0x5a, 0]
}

#[test]
fn facegen_vectors_fills() {
    Diff::new(entry!(
        0x00ab_23c0,
        vectors::fill_six(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 3])])
    .setup(|e, case: &Case| fill_world(e, 6, case.word(0) != 0, case.word(1)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_2490,
        vectors::fill_morphs(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| fill_world(e, 0x1c, case.word(0) != 0, case.word(1)))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_45f0,
        vectors::fill_texture_morphs(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| fill_world(e, 0x58, case.word(0) != 0, case.word(1)))
    .run()
    .assert_same();
}

/// A backward copy's first, last and end over four records of `size` bytes (made by `make` when
/// they are morphs): all but the last up by one, none, the first two to the end, and a last below
/// the first (a negative count: nothing moves).
fn backward_world(e: &mut Engine, kind: u32, size: u32) -> Vec<u32> {
    world(e);
    let first = match size {
        0x1c => {
            let vector = morph_vector(e, 4, 4);
            e.mem.u32(vector + 0xc)
        }
        0x58 => {
            let vector = texture_vector(e, 4, 4);
            e.mem.u32(vector + 0xc)
        }
        _ => block(e, 4 * size, 5),
    };
    let at = |i: u32| first + size * i;
    match kind {
        0 => vec![at(0), at(3), at(4)],
        1 => vec![at(2), at(2), at(4)],
        2 => vec![at(0), at(2), at(4)],
        _ => vec![at(2), at(1), at(4)],
    }
}

#[test]
fn facegen_vectors_backward_copies() {
    Diff::new(entry!(0x00ab_2210, vectors::move_back_six(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| backward_world(e, case.word(0), 6))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ab_22e0,
        vectors::copy_back_six(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 0x5a])])
    .setup(|e, case: &Case| {
        let mut words = backward_world(e, case.word(0), 6);
        words.extend([case.word(1), 1, 2]);
        words
    })
    .run()
    .assert_same();
    // The bytes: a negative count moves nothing.
    Diff::new(entry!(0x00ab_4490, vectors::move_back_bytes(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| backward_world(e, case.word(0), 1))
        .run()
        .assert_same();
    // The tag word's high bits do not go on.
    Diff::new(entry!(
        0x00ab_2380,
        vectors::move_back_morphs(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 0x1234_565a])])
    .setup(|e, case: &Case| {
        let mut words = backward_world(e, case.word(0), 0x1c);
        words.extend([case.word(1), 1, 2]);
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_2580,
        vectors::copy_back_morphs(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 0x5a])])
    .setup(|e, case: &Case| {
        let mut words = backward_world(e, case.word(0), 0x1c);
        words.extend([case.word(1), 1, 2]);
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_4520,
        vectors::copy_back_texture_morphs(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 0x5a])])
    .setup(|e, case: &Case| {
        let mut words = backward_world(e, case.word(0), 0x58);
        words.extend([case.word(1), 1, 2]);
        words
    })
    .run()
    .assert_same();
}

// ---- Constructors ----------------------------------------------------------------------------

/// `0044d670` failing (no proxy) when `fail`.
fn proxy_world(e: &mut Engine, fail: bool) -> Vec<u32> {
    world(e);
    if fail {
        e.register(0x0044_d670, |_, _| Ret::default());
    }
    vec![dirty_vector(e)]
}

#[test]
fn facegen_vectors_constructors() {
    Diff::new(entry!(0x00ab_0a80, vectors::construct_six_vector(Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| proxy_world(e, case.word(0) != 0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_2e70, vectors::construct_byte_vector(Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| proxy_world(e, case.word(0) != 0))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ab_2e40,
        vectors::construct_texture_morph_planes(Ptr) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        let this = e.mem.alloc(0x58);
        pattern(e, this, 0x58, 0x11);
        vec![this]
    })
    .run()
    .assert_same();
}

// ---- Insert and resize -------------------------------------------------------------------------

/// The places of an insert by kind: the start, after the first element, the end.
fn place(e: &Engine, vector: u32, kind: u32, size: u32) -> (u32, u32) {
    let count = (e.mem.u32(vector + 0x10) - e.mem.u32(vector + 0xc)) / size;
    let index = match kind {
        0 => 0,
        1 => count.min(1),
        _ => count,
    };
    iterator(e, vector, index, size)
}

/// The counts of an insert: none, one, two, five (past every capacity here), and past the maximum
/// (the length error, which comes back here).
const INSERTS: [u32; 5] = [0, 1, 2, 5, u32::MAX];

/// An insert's words: the vector of `state`, the place of `kind`, the count, and a value of its own
/// or, with `inside`, the vector's first element (copied before anything moves).
fn insert_world(e: &mut Engine, size: u32, case: &Case) -> Vec<u32> {
    world(e);
    let (count, capacity) = STATES[case.word(0) as usize];
    let vector = match size {
        6 => six_vector(e, count, capacity),
        1 => byte_vector(e, count, capacity),
        0x1c => morph_vector(e, count, capacity),
        _ => texture_vector(e, count, capacity),
    };
    let (proxy, at) = place(e, vector, case.word(1), size);
    let first = e.mem.u32(vector + 0xc);
    let value = if case.word(3) != 0 && count.min(capacity) != 0 {
        first
    } else {
        match size {
            6 => block(e, 6, 3),
            1 => block(e, 1, 0x77),
            0x1c => morph(e, 1),
            _ => texture_morph(e, 2),
        }
    };
    vec![vector, proxy, at, case.word(2), value]
}

#[test]
fn facegen_vectors_inserts() {
    Diff::new(entry!(
        0x00ab_0fd0,
        vectors::insert_six(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .inputs(&[
        Input::Of(&[2, 0, 1, 3, 4, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&INSERTS),
        Input::Flag,
    ])
    .setup(|e, case: &Case| insert_world(e, 6, case))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_3370,
        vectors::insert_bytes(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    // Into an empty byte vector every count fits under `max_size`, so the largest asks
    // `operator new` for 4 GiB, past what the heap here can give: both sides stop there.
    .expect_stops(|case| case.word(0) <= 1 && case.word(2) == u32::MAX)
    .inputs(&[
        Input::Of(&[2, 0, 1, 3, 4, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&INSERTS),
        Input::Flag,
    ])
    .setup(|e, case: &Case| insert_world(e, 1, case))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_1800,
        vectors::insert_morphs(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .ignore_calls(&TIDY_DESTROY)
    .inputs(&[
        Input::Of(&[2, 0, 1, 3, 4, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&INSERTS),
        Input::Flag,
    ])
    .setup(|e, case: &Case| insert_world(e, 0x1c, case))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_3a40,
        vectors::insert_texture_morphs(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .ignore_calls(&TIDY_DESTROY)
    .inputs(&[
        Input::Of(&[2, 0, 1, 3, 4, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&INSERTS),
        Input::Flag,
    ])
    .setup(|e, case: &Case| insert_world(e, 0x58, case))
    .run()
    .assert_same();
}

/// The sizes a resize asks for: none, one, the same as before for most states, six (past every
/// capacity here).
const RESIZES: [u32; 4] = [0, 1, 3, 6];

/// The words of a record value of `words` words built by `make` in a block of its own.
fn value_words(e: &mut Engine, words: u32, make: fn(&mut Engine, u32, u32), seed: u32) -> Vec<u32> {
    let at = e.mem.alloc(4 * words);
    make(e, at, seed);
    (0..words).map(|i| e.mem.u32(at + 4 * i)).collect()
}

#[test]
fn facegen_vectors_resizes() {
    Diff::new(entry!(0x00ab_0b60, vectors::resize_six(Ptr, u32, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[
            Input::Of(&[2, 0, 1, 3, 4, 5]),
            Input::Of(&RESIZES),
            Input::Of(&[0, 0x2222_1111]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            let (size, capacity) = STATES[case.word(0) as usize];
            let this = six_vector(e, size, capacity);
            vec![this, case.word(1), case.word(2), 0x4444_3333]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_2f50, vectors::resize_bytes(Ptr, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .inputs(&[
            Input::Of(&[2, 0, 1, 3, 4, 5]),
            Input::Of(&RESIZES),
            Input::Of(&[0, 0x1234_565a]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            let (size, capacity) = STATES[case.word(0) as usize];
            let this = byte_vector(e, size, capacity);
            vec![this, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_0a30, vectors::resize_morphs(Ptr, u32)))
        .goes_by_address(BATCH_NATIVES)
        .vectors()
        .ignore_calls(&TIDY_DESTROY)
        .inputs(&[Input::Of(&[2, 0, 1, 3, 4, 5]), Input::Of(&RESIZES)])
        .setup(|e, case: &Case| {
            world(e);
            let (size, capacity) = STATES[case.word(0) as usize];
            let this = morph_vector(e, size, capacity);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ab_0d50,
        vectors::resize_morphs_by_value(Ptr, u32, vectors::ByValue<7>)
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .ignore_calls(&TIDY_DESTROY)
    .inputs(&[
        Input::Of(&[2, 0, 1, 3, 4, 5]),
        Input::Of(&RESIZES),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let (size, capacity) = STATES[case.word(0) as usize];
        let this = morph_vector(e, size, capacity);
        let mut words = vec![this, case.word(1)];
        words.extend(value_words(e, 7, morph_at, case.word(2)));
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_3130,
        vectors::resize_texture_morphs(Ptr, u32, vectors::ByValue<22>)
    ))
    .goes_by_address(BATCH_NATIVES)
    .vectors()
    .ignore_calls(&TIDY_DESTROY)
    .inputs(&[
        Input::Of(&[2, 0, 1, 3, 4, 5]),
        Input::Of(&RESIZES),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let (size, capacity) = STATES[case.word(0) as usize];
        let this = texture_vector(e, size, capacity);
        let mut words = vec![this, case.word(1)];
        words.extend(value_words(e, 22, texture_morph_at, case.word(2)));
        words
    })
    .run()
    .assert_same();
}
