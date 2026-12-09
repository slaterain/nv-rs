//! The differential tests of the FaceGen SDK's vectors of mesh records
//! (`engine_typed::facegen::record_vectors`) against their translations, on real records: the
//! 0x20-byte (a word and a string), 0x2C-byte (four words and a string), 0x34-byte (a string and
//! a vector of 12-byte elements) and 0x38-byte (a string, a word and a vector of 4-byte elements)
//! elements, their strings made by the game's constructor (`0044a4c0`, short ones in place and long
//! ones on the heap, an empty one among them) and their inner vectors by the game's own constructors
//! and resizes (`0065c630` and `00aba7b0`, `00aba4f0` and `00aba5d0`). Every callee is the game's
//! translation but `_invalid_parameter_noinfo` and `_CxxThrowException` (the length error's throw),
//! counters of the test's own, and the memory manager's allocation and free (`00aa3e40`,
//! `00aa4060`), which take and give back blocks of the test's heap. Every call, every byte of
//! memory and the heap compare.
//!
//! The cases: vectors without storage, full, with room, and longer; resizes that do nothing, shrink
//! (the iterator's `+=` and the erase), grow in place and grow past the storage; erases of
//! everything, the middle, the tail, the head, nothing, and an empty range past the end (its checks
//! report); inserts at the start, the middle and the end of none, one, a few and more than the
//! maximum (the length error), the value a record of its own or the vector's first element; the
//! iterators inside, at the end and without a proxy (the container read at address 0, mapped
//! here); the range copies, fills and assignments over none, one and three records, the backward
//! and forward ones overlapping as the erase and the insert run them, and a null destination
//! (skipped). None of these functions does float maths, so each case runs under one control word.
//!
//! The 12- and 4-byte element vectors' copy constructors and assignments (`00ac0640`, `00ac08b0`,
//! `00ac27c0`, `00ac2ca0`) and the iterators' `!=` (`00ac0460`) are called by address on both
//! sides: the translations' step 5 for those (another unit) makes their calls `e.call`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD};
use engine_core::typed::leaf;
use engine_typed::facegen::{self, record_vectors};

/// Natives of other families this file's typed code reaches with `typed_call!`; their own
/// differential tests run them.
const BATCH_NATIVES: &[u32] = &[0x0044_d670];

/// The test's counters: `_invalid_parameter_noinfo` and `_CxxThrowException`.
const COUNTERS: u32 = 0x0300_0000;
/// The strings' texts, one every 0x40 bytes.
const TEXTS_AT: u32 = 0x0300_0100;
const TEXTS: [&[u8]; 5] = [
    b"eyes",
    b"",
    b"the long name of a mouth morph",
    b"brow",
    b"nose bridge and both cheeks",
];
/// The vector states: (elements, storage for).
const STATES: [(u32, u32); 4] = [(0, 0), (3, 3), (2, 5), (4, 4)];
/// An allocator word the copies and fills pass on and do not read.
const ALLOCATOR: u32 = 0x0700_0008;

/// One more on the counter at `at`.
fn counted(e: &mut Engine, at: u32) -> Ret {
    let count = e.mem.u32(at);
    e.mem.set_u32(at, count + 1);
    Ret::default()
}

/// The counters, the memory manager, `npos`, the length error's text and the records' texts.
fn world(e: &mut Engine) {
    e.map(COUNTERS, 0x1000);
    e.register(0x00ec_7c56, |e, _| counted(e, COUNTERS));
    e.register(0x00ec_7894, |e, _| counted(e, COUNTERS + 4));
    e.register_double(0x00aa_3e40, |e, a| Ret {
        eax: e.mem.alloc(a[1].max(4)),
        ..Ret::default()
    });
    e.register_double(0x00aa_4060, |e, a| {
        if a[1] != 0 {
            e.mem.free(a[1]);
        }
        Ret::default()
    });
    e.map(0x0101_7000, 0x1000);
    e.mem.set_cstr(0x0101_73c4, b"vector<T> too long");
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    for (at, text) in (TEXTS_AT..).step_by(0x40).zip(TEXTS) {
        e.mem.set_cstr(at, text);
    }
}

/// A string made from text `k` at `at`.
fn string_at(e: &mut Engine, at: u32, k: u32) {
    e.call(0x0044_a4c0, &args![at, TEXTS_AT + 0x40 * (k % 5)]);
}

/// Record `k` of `bytes` built at `at`.
fn record(e: &mut Engine, bytes: u32, at: u32, k: u32) {
    match bytes {
        0x20 => {
            e.mem.set_u32(at, 0x100 + k);
            string_at(e, at + 4, k);
        }
        0x2c => {
            for i in 0..4 {
                e.mem
                    .set_u32(at + 4 * i, (k + 1).wrapping_mul(0x0101_0101) ^ i);
            }
            string_at(e, at + 0x10, k);
        }
        0x34 => {
            string_at(e, at, k);
            e.call(0x0065_c630, &args![at + 0x1c]);
            if k % 3 != 0 {
                e.call(0x00ab_a7b0, &args![at + 0x1c, k % 3 + 1, k, k + 1, k + 2]);
            }
        }
        _ => {
            string_at(e, at, k);
            e.mem.set_u32(at + 0x1c, 0x200 + k);
            e.call(0x00ab_a4f0, &args![at + 0x20]);
            if k % 3 != 0 {
                e.call(0x00ab_a5d0, &args![at + 0x20, k % 3, 0x300 + k]);
            }
        }
    }
}

/// Record `k` of `bytes` in a block of its own.
fn new_record(e: &mut Engine, bytes: u32, k: u32) -> u32 {
    let at = e.mem.alloc(bytes);
    record(e, bytes, at, k);
    at
}

/// `count` records of `bytes` from `k` on, in a block of their own (none: a block of one, empty).
fn records_block(e: &mut Engine, bytes: u32, count: u32, k: u32) -> u32 {
    let at = e.mem.alloc(bytes * count.max(1));
    for i in 0..count {
        record(e, bytes, at + bytes * i, k + i);
    }
    at
}

/// A vector of `size` records of `bytes` in storage for `capacity` (none: no storage), its proxy
/// pointing back at it.
fn records(e: &mut Engine, bytes: u32, (size, capacity): (u32, u32)) -> u32 {
    let vector = bare_vector(e, bytes, (0, 0));
    if capacity != 0 {
        let first = e.mem.alloc(bytes * capacity);
        for i in 0..size {
            record(e, bytes, first + bytes * i, i);
        }
        e.mem.set_u32(vector + 0xc, first);
        e.mem.set_u32(vector + 0x10, first + bytes * size);
        e.mem.set_u32(vector + 0x14, first + bytes * capacity);
    }
    vector
}

/// A vector whose storage holds no records (for the iterators, which only read its pointers).
fn bare_vector(e: &mut Engine, bytes: u32, (size, capacity): (u32, u32)) -> u32 {
    let vector = e.mem.alloc(0x18);
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, vector);
    e.mem.set_u32(vector, proxy);
    if capacity != 0 {
        let first = e.mem.alloc(bytes * capacity);
        e.mem.set_u32(vector + 0xc, first);
        e.mem.set_u32(vector + 0x10, first + bytes * size);
        e.mem.set_u32(vector + 0x14, first + bytes * capacity);
    }
    vector
}

/// The words of record `k` of `bytes` built in a block of its own (an element passed by value).
fn value_words(e: &mut Engine, bytes: u32, k: u32) -> Vec<u32> {
    let at = new_record(e, bytes, k);
    (at..at + bytes).step_by(4).map(|a| e.mem.u32(a)).collect()
}

/// The cases of each kind of function, on a vector of records of `bytes`.
trait Records {
    /// The functions' common settings: the face family (and the leaves the translations reach), one
    /// control word (no float maths), and a case count that keeps the string-heavy runs short.
    fn common(self) -> Diff;

    /// An iterator's `++`: inside the vector, at its end (reported), without a proxy (reported, the
    /// container read at address 0).
    fn steps(self, bytes: u32) -> Diff;

    /// An iterator's `+=` from the second of three elements: to the end, nowhere, by one, past the end,
    /// back to the first, below it, and by a count whose bytes wrap; with and without a proxy.
    fn advances(self, bytes: u32) -> Diff;

    /// A `resize(count, value)` of a vector of `bytes` records: the counts keep, shrink, grow within
    /// the storage and grow past it; the value one of three records (`with_value`), or none for the
    /// default resize.
    fn resizes(self, bytes: u32, with_value: bool) -> Diff;

    /// A range `erase` of a vector of records (never empty, so each kind has its elements).
    fn erases(self, bytes: u32) -> Diff;

    /// An `_Insert_n` into a vector of records: at its start, middle and end; none, one, two, four, or
    /// one more than `maximum` (the length error); the value a record of its own or the vector's first
    /// element (copied before anything moves).
    fn inserts(self, bytes: u32, too_many: &'static [u32]) -> Diff;

    /// An element's copy constructor: each of five records into a new block.
    fn copies(self, bytes: u32) -> Diff;

    /// A value assigned over none, one or three records, the value a record of its own or the first
    /// of the range.
    fn assigns_all(self, bytes: u32) -> Diff;

    /// A forward assignment of none, one or three records into records of their own, or down by one
    /// record over themselves (as the erase runs it); three tag words it doesn't read.
    fn forwards(self, bytes: u32) -> Diff;

    /// A backward assignment of none, one or three records into records of their own, or up by one
    /// record over themselves (as the insert runs it); then the tag words (`tags` of them: none for the
    /// three-word forwarder, a byte and two words, or three words).
    fn backwards(self, bytes: u32, tags: usize) -> Diff;

    /// An uninitialized copy of none, one or three records into a new block, or of one record to a
    /// null destination (skipped); with the allocator word and, for the six-word copies, two tags.
    fn constructs(self, bytes: u32, six_words: bool) -> Diff;

    /// A fill of none, one or three copies of a record into a new block, or of one to a null
    /// destination (skipped).
    fn fills(self, bytes: u32) -> Diff;
}

impl Records for Diff {
    fn common(self) -> Diff {
        self.family(&facegen::FACEGEN)
            .family(&leaf::LEAVES)
            .control_words(&[MAIN_THREAD])
            .max_cases(48)
    }

    fn steps(self, bytes: u32) -> Diff {
        self.common()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(move |e, case: &Case| {
                world(e);
                let state = case.word(0);
                if state == 2 {
                    e.map(0, 0x1000);
                }
                let vector = bare_vector(e, bytes, (3, 4));
                let first = e.mem.u32(vector + 0xc);
                let iterator = e.mem.alloc(8);
                let proxy = if state == 2 { 0 } else { e.mem.u32(vector) };
                e.mem.set_u32(iterator, proxy);
                let at = if state == 1 { 3 } else { 1 };
                e.mem.set_u32(iterator + 4, first + bytes * at);
                vec![iterator]
            })
    }

    fn advances(self, bytes: u32) -> Diff {
        self.common()
            .inputs(&[
                Input::Flag,
                Input::Of(&[2, 0, 1, 3, u32::MAX, 0xffff_fffd, 0x4000_0001]),
            ])
            .setup(move |e, case: &Case| {
                world(e);
                let proxied = case.word(0) != 0;
                if !proxied {
                    e.map(0, 0x1000);
                }
                let vector = bare_vector(e, bytes, (3, 4));
                let first = e.mem.u32(vector + 0xc);
                let iterator = e.mem.alloc(8);
                let proxy = if proxied { e.mem.u32(vector) } else { 0 };
                e.mem.set_u32(iterator, proxy);
                e.mem.set_u32(iterator + 4, first + bytes);
                vec![iterator, case.word(1)]
            })
    }

    fn resizes(self, bytes: u32, with_value: bool) -> Diff {
        let values = if with_value { 3 } else { 2 };
        let inputs = [
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 3, 5]),
            Input::Of(&[0, 1, 2]),
        ];
        self.common()
            .inputs(&inputs[..values])
            .setup(move |e, case: &Case| {
                world(e);
                let vector = records(e, bytes, STATES[case.word(0) as usize]);
                let mut words = vec![vector, case.word(1)];
                if with_value {
                    words.extend(value_words(e, bytes, 10 + case.word(2)));
                }
                words
            })
    }

    fn erases(self, bytes: u32) -> Diff {
        self.common()
            .inputs(&[Input::Of(&[1, 2, 3]), Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(move |e, case: &Case| {
                world(e);
                let state = STATES[case.word(0) as usize];
                let vector = records(e, bytes, state);
                let span = (e.mem.u32(vector + 0xc), e.mem.u32(vector + 0x10));
                let (from, to) = erased(case.word(1), state.0, span, bytes);
                let proxy = e.mem.u32(vector);
                let result = e.mem.alloc(8);
                vec![vector, result, proxy, from, proxy, to]
            })
    }

    fn inserts(self, bytes: u32, too_many: &'static [u32]) -> Diff {
        self.common()
            .max_cases(64)
            .inputs(&[
                Input::Of(&[1, 0, 2, 3]),
                Input::Of(&[0, 1, 2]),
                Input::Of(too_many),
                Input::Flag,
            ])
            .setup(move |e, case: &Case| {
                world(e);
                let state = STATES[case.word(0) as usize];
                let vector = records(e, bytes, state);
                let (first, last) = (e.mem.u32(vector + 0xc), e.mem.u32(vector + 0x10));
                let at = match case.word(1) {
                    0 => first,
                    1 => first + bytes * (state.0 / 2),
                    _ => last,
                };
                let value = if case.word(3) != 0 && state.0 != 0 {
                    first
                } else {
                    new_record(e, bytes, 20)
                };
                vec![vector, e.mem.u32(vector), at, case.word(2), value]
            })
    }

    fn copies(self, bytes: u32) -> Diff {
        self.common()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
            .setup(move |e, case: &Case| {
                world(e);
                let source = new_record(e, bytes, case.word(0));
                vec![e.mem.alloc(bytes), source]
            })
    }

    fn assigns_all(self, bytes: u32) -> Diff {
        self.common()
            .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
            .setup(move |e, case: &Case| {
                world(e);
                let count = case.word(0);
                let first = records_block(e, bytes, count, 0);
                let value = if case.word(1) != 0 && count != 0 {
                    first
                } else {
                    new_record(e, bytes, 7)
                };
                vec![first, first + bytes * count, value]
            })
    }

    fn forwards(self, bytes: u32) -> Diff {
        self.common()
            .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
            .setup(move |e, case: &Case| {
                world(e);
                let count = case.word(0);
                let (first, destination) = if case.word(1) != 0 {
                    let block = records_block(e, bytes, count + 1, 0);
                    (block + bytes, block)
                } else {
                    let to = records_block(e, bytes, count, 5);
                    (records_block(e, bytes, count, 0), to)
                };
                vec![first, first + bytes * count, destination, 0x11, 0x22, 0x33]
            })
    }

    fn backwards(self, bytes: u32, tags: usize) -> Diff {
        self.common()
            .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
            .setup(move |e, case: &Case| {
                world(e);
                let count = case.word(0);
                let (first, end) = if case.word(1) != 0 {
                    let block = records_block(e, bytes, count + 1, 0);
                    (block, block + bytes * (count + 1))
                } else {
                    let to = records_block(e, bytes, count, 5);
                    (records_block(e, bytes, count, 0), to + bytes * count)
                };
                let mut words = vec![first, first + bytes * count, end];
                words.extend([0x1ff, 0x22, 0x33].into_iter().take(tags));
                words
            })
    }

    fn constructs(self, bytes: u32, six_words: bool) -> Diff {
        self.common()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, case: &Case| {
                world(e);
                let kind = case.word(0);
                let count = [0, 1, 3, 1][kind as usize];
                let first = records_block(e, bytes, count, 0);
                let destination = if kind == 3 {
                    0
                } else {
                    e.mem.alloc(bytes * count.max(1))
                };
                let mut words = vec![first, first + bytes * count, destination, ALLOCATOR];
                if six_words {
                    words.extend([0x55, 0x66]);
                }
                words
            })
    }

    fn fills(self, bytes: u32) -> Diff {
        self.common()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, case: &Case| {
                world(e);
                let kind = case.word(0);
                let count = [0, 1, 3, 1][kind as usize];
                let value = new_record(e, bytes, 2);
                let destination = if kind == 3 {
                    0
                } else {
                    e.mem.alloc(bytes * count.max(1))
                };
                vec![destination, count, value, ALLOCATOR, 0x55, 0x66]
            })
    }
}

#[test]
fn record_vectors_iterator_steps() {
    Diff::new(entry!(0x00ab_9f10, record_vectors::next_20(Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .steps(0x20)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_9f80, record_vectors::next_2c(Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .steps(0x2c)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_9ff0, record_vectors::next_34(Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .steps(0x34)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_a060, record_vectors::next_38(Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .steps(0x38)
        .run()
        .assert_same();
}

#[test]
fn record_vectors_iterator_advances() {
    Diff::new(entry!(0x00ac_0b80, record_vectors::advance_20(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .advances(0x20)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_0c40, record_vectors::advance_2c(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .advances(0x2c)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_0d00, record_vectors::advance_34(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .advances(0x34)
        .run()
        .assert_same();
}

#[test]
fn record_vectors_resizes() {
    Diff::new(entry!(
        0x00ab_9eb0,
        record_vectors::resize_20_default(Ptr, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .resizes(0x20, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_b060,
        record_vectors::resize_20(Ptr, u32, record_vectors::ValueWords<8>)
    ))
    .goes_by_address(BATCH_NATIVES)
    .resizes(0x20, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_b3c0,
        record_vectors::resize_2c(Ptr, u32, record_vectors::ValueWords<11>)
    ))
    .goes_by_address(BATCH_NATIVES)
    .resizes(0x2c, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_b700,
        record_vectors::resize_34(Ptr, u32, record_vectors::ValueWords<13>)
    ))
    .goes_by_address(BATCH_NATIVES)
    .resizes(0x34, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_bae0,
        record_vectors::resize_38(Ptr, u32, record_vectors::ValueWords<14>)
    ))
    .goes_by_address(BATCH_NATIVES)
    .resizes(0x38, true)
    .run()
    .assert_same();
}

/// The erased range of a vector of `size` records at `first` with its last at `last`, by kind:
/// everything, the middle (1 to 3), the tail after the first, the head, nothing at the start, and
/// an empty range past the end (both checks report). A vector too short for a kind takes
/// everything.
fn erased(kind: u32, size: u32, (first, last): (u32, u32), bytes: u32) -> (u32, u32) {
    let at = |i: u32| first + bytes * i;
    match kind {
        1 if size >= 3 => (at(1), at(3)),
        2 => (at(1), last),
        3 => (first, at(1)),
        4 => (first, first),
        5 => (last + bytes, last + bytes),
        _ => (first, last),
    }
}

#[test]
fn record_vectors_erases() {
    Diff::new(entry!(
        0x00ab_b280,
        record_vectors::erase_20(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .erases(0x20)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_b5f0,
        record_vectors::erase_2c(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .erases(0x2c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_b930,
        record_vectors::erase_34(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .erases(0x34)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_bd10,
        record_vectors::erase_38(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .erases(0x38)
    .run()
    .assert_same();
}

#[test]
fn record_vectors_inserts() {
    Diff::new(entry!(
        0x00ab_e310,
        record_vectors::insert_20(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .inserts(0x20, &[1, 0, 2, 4, 0x0800_0000])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_eb00,
        record_vectors::insert_2c(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .inserts(0x2c, &[1, 0, 2, 4, 0x05d1_745e])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_f210,
        record_vectors::insert_34(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .inserts(0x34, &[1, 0, 2, 4, 0x04ec_4ec5])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_fa90,
        record_vectors::insert_38(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .inserts(0x38, &[1, 0, 2, 4, 0x0492_4925])
    .run()
    .assert_same();
}

#[test]
fn record_vectors_copies() {
    Diff::new(entry!(0x00ac_04c0, record_vectors::copy_2c(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .copies(0x2c)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_0530, record_vectors::copy_34(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .copies(0x34)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_05b0, record_vectors::copy_38(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .copies(0x38)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_34c0, record_vectors::construct_20(u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            let source = new_record(e, 0x20, case.word(0));
            let destination = if case.word(1) != 0 {
                e.mem.alloc(0x20)
            } else {
                0
            };
            vec![destination, source]
        })
        .run()
        .assert_same();
}

#[test]
fn record_vectors_assignments() {
    // The 0x38-byte element's `operator=`: records with none, one and two inner words, and itself.
    Diff::new(entry!(0x00ac_2760, record_vectors::assign_38(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .common()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let this = new_record(e, 0x38, case.word(0));
            let other = match case.word(1) {
                3 => this,
                k => new_record(e, 0x38, 4 + k),
            };
            vec![this, other]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ac_1600,
        record_vectors::assign_all_2c(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .assigns_all(0x2c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1670,
        record_vectors::assign_all_34(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .assigns_all(0x34)
    .run()
    .assert_same();
}

#[test]
fn record_vectors_forward_assignments() {
    Diff::new(entry!(
        0x00ac_1780,
        record_vectors::assign_forward_20(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .forwards(0x20)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1810,
        record_vectors::assign_forward_2c(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .forwards(0x2c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_18c0,
        record_vectors::assign_forward_34(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .forwards(0x34)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1980,
        record_vectors::assign_forward_38(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .forwards(0x38)
    .run()
    .assert_same();
}

#[test]
fn record_vectors_backward_assignments() {
    Diff::new(entry!(
        0x00ac_3030,
        record_vectors::assign_backward_20(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .backwards(0x20, 3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_30c0,
        record_vectors::assign_backward_2c(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .backwards(0x2c, 3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_3170,
        record_vectors::assign_backward_34(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .backwards(0x34, 3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_3230,
        record_vectors::assign_backward_38(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .backwards(0x38, 3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1580,
        record_vectors::assign_back_20(u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .backwards(0x20, 0)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1ea0,
        record_vectors::assign_back_2c(u32, u32, u32, u8, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .backwards(0x2c, 3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1f60,
        record_vectors::assign_back_34(u32, u32, u32, u8, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .backwards(0x34, 3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_2020,
        record_vectors::assign_back_38(u32, u32, u32, u8, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .backwards(0x38, 3)
    .run()
    .assert_same();
}

#[test]
fn record_vectors_constructs() {
    Diff::new(entry!(
        0x00ac_39e0,
        record_vectors::construct_all_20(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .constructs(0x20, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_3ac0,
        record_vectors::construct_all_2c(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .constructs(0x2c, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_3bd0,
        record_vectors::construct_all_34(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .constructs(0x34, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_3ce0,
        record_vectors::construct_all_38(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .constructs(0x38, true)
    .run()
    .assert_same();
}

#[test]
fn record_vectors_construct_forwarders() {
    Diff::new(entry!(
        0x00ac_1da0,
        record_vectors::construct_range_20(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .constructs(0x20, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_36e0,
        record_vectors::construct_range_20_again(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .constructs(0x20, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1e20,
        record_vectors::construct_range_2c(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .constructs(0x2c, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_3730,
        record_vectors::construct_range_2c_again(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .constructs(0x2c, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1ee0,
        record_vectors::construct_range_34(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .constructs(0x34, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_3780,
        record_vectors::construct_range_34_again(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .constructs(0x34, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1fa0,
        record_vectors::construct_range_38(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .constructs(0x38, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_37d0,
        record_vectors::construct_range_38_again(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .constructs(0x38, false)
    .run()
    .assert_same();
}

#[test]
fn record_vectors_fills() {
    Diff::new(entry!(
        0x00ac_2370,
        record_vectors::fill_20(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .fills(0x20)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_2440,
        record_vectors::fill_2c(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .fills(0x2c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_2540,
        record_vectors::fill_34(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .fills(0x34)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_2650,
        record_vectors::fill_38(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .fills(0x38)
    .run()
    .assert_same();
}
