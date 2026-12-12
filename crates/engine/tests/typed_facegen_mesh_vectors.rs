//! The differential tests of the FaceGen SDK's plain mesh vectors
//! (`engine_typed::facegen::mesh_vectors`, fgD1) against their translations: the byte, word, float
//! pair, triple and quad vectors' members, their checked iterators and the library helpers under
//! them. Every test name starts with `mesh_vectors`.
//!
//! The vectors are built here (0x18 bytes: a proxy word that points back at the vector, or 0, the
//! allocator's words, and storage from the test heap filled with words that include signalling
//! NaNs, which the float pairs' `FLD`/`FSTP` copies quiet), in the states that matter: no storage,
//! storage empty, part full, full and roomy, with and without a proxy. Each helper the functions
//! reach runs as the game's translation (the proxy's allocation, `operator new` under the other
//! vectors' allocations and buys, the vector bases), but for counters and stand-ins of the test's
//! own: `_invalid_parameter_noinfo`, `_CxxThrowException` (it returns here, as the translations go
//! on after it), the exceptions' and the length error's string constructors, the memory manager's
//! allocation (from the test heap; nothing past 1 MB) and free, and `memmove_s` (a move of at most
//! 64 KB that fits its destination, else nothing). Page 0 is mapped only in the cases that hand the
//! code a null proxy, container or destination ([`null_page`]): the exe reads and writes through it
//! there as the translations do, and without it both stop alike.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::facegen::{self, mesh_vectors};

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

/// The counters of the stand-ins: `_invalid_parameter_noinfo`, `_CxxThrowException`, the
/// exception's constructor, the string's constructor from text, the two errors' constructors and
/// the memory manager's free.
const COUNTERS: u32 = 0x0300_0000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// One more on the counter at `at`.
fn counted(e: &mut Engine, at: u32) -> Ret {
    let count = e.mem.u32(at);
    e.mem.set_u32(at, count + 1);
    Ret::default()
}

/// Page 0, for a case that hands the code a null proxy, container or destination: the exe reads
/// and writes through it there as the translations do. Mapped nowhere else, so a native that
/// reads through a null the exe never reads stops.
fn null_page(e: &mut Engine) {
    e.map(0, 0x1000);
}

/// The stand-ins.
fn world(e: &mut Engine) {
    e.map(COUNTERS, 0x1000);
    e.register(0x00ec_7c56, |e, _| counted(e, COUNTERS));
    e.register(0x00ec_7894, |e, _| counted(e, COUNTERS + 4));
    e.register(0x00ec_78f1, |e, _| counted(e, COUNTERS + 8));
    e.register(0x0044_a4c0, |e, _| counted(e, COUNTERS + 0xc));
    e.register(0x0044_a310, |e, _| counted(e, COUNTERS + 0x10));
    e.register(0x0044_a2e0, |e, _| counted(e, COUNTERS + 0x14));
    e.register(0x00aa_4060, |e, _| counted(e, COUNTERS + 0x18));
    e.register(0x00aa_3e40, |e, a| {
        let size = a[1];
        ret(if size > 0x10_0000 {
            0
        } else {
            e.mem.alloc(size.max(4))
        })
    });
    e.register(0x00ec_7ce3, |e, a| {
        if a[3] <= a[1] && a[3] <= 0x1_0000 {
            let bytes = e.mem.bytes(a[2], a[3]);
            e.mem.write(a[0], &bytes);
        }
        Ret::default()
    });
}

/// The families every comparison here runs with.
trait Plain {
    fn plain(self) -> Diff;
}

impl Plain for Diff {
    fn plain(self) -> Diff {
        self.family(&facegen::FACEGEN).family(&leaf::LEAVES)
    }
}

/// The element sizes.
const BYTES: u32 = 1;
const WORDS: u32 = 4;
const PAIRS: u32 = 8;
const TRIPLES: u32 = 12;
const QUADS: u32 = 16;

/// The test words: signalling NaNs (both signs), a negative zero, small integers, floats.
fn word(i: u32) -> u32 {
    match i % 6 {
        0 => 0x7f80_0001,
        1 => 0x8000_0000 | i,
        2 => 1 + i,
        3 => 0x3f80_0000 + i,
        4 => 0xff80_1234,
        _ => 0x0700_0000 + i,
    }
}

/// `len` bytes of test words from `at` on (bytes when `len` is not whole words).
fn pattern(e: &mut Engine, at: u32, len: u32, seed: u32) {
    if len % 4 == 0 {
        for k in 0..len / 4 {
            e.mem.set_u32(at + 4 * k, word(seed + k));
        }
    } else {
        for k in 0..len {
            e.mem.set_u8(at + k, (seed + 7 * k) as u8);
        }
    }
}

/// The vector states: (elements, storage for, proxy kept).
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
const STATE: Input = Input::Of(&[2, 0, 1, 3, 4, 5, 6, 7]);

/// A vector of `bytes`-sized elements in the state `state`.
fn vector(e: &mut Engine, bytes: u32, state: u32) -> u32 {
    let (size, capacity, proxy) = STATES[state as usize];
    if !proxy {
        null_page(e);
    }
    let this = e.mem.alloc(0x18);
    let back = e.mem.alloc(4);
    e.mem.set_u32(back, this);
    e.mem.set_u32(this, if proxy { back } else { 0 });
    e.mem.set_u32(this + 4, 0x0700_0004);
    e.mem.set_u32(this + 8, 0x0700_0008);
    let first = if capacity == 0 {
        0
    } else {
        let first = e.mem.alloc((bytes * capacity).max(4));
        pattern(e, first, bytes * capacity, 0x10 * state);
        first
    };
    e.mem.set_u32(this + 0xc, first);
    e.mem.set_u32(this + 0x10, first + bytes * size);
    e.mem.set_u32(this + 0x14, first + bytes * capacity);
    this
}

/// 0x18 bytes of other words, for a constructor.
fn raw(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x18);
    pattern(e, this, 0x18, 0x40);
    this
}

/// A value of `bytes` of its own (kind 0), or the vector's first (1) or last (2) element when it
/// has one.
fn value(e: &mut Engine, this: u32, bytes: u32, kind: u32) -> u32 {
    let (first, last) = (e.mem.u32(this + 0xc), e.mem.u32(this + 0x10));
    match kind {
        1 if first != last => first,
        2 if first != last => last - bytes,
        _ => {
            let value = e.mem.alloc(bytes.max(4));
            pattern(e, value, bytes, 0x31);
            value
        }
    }
}

#[test]
fn mesh_vectors_iterators() {
    Diff::new(entry!(0x00ab_beb0, mesh_vectors::make_iterator(Ptr, u32, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        // The vector's state, or none (8).
        .inputs(&[
            Input::Of(&[2, 0, 1, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            let vector = match case.word(0) {
                8 => {
                    null_page(e);
                    0
                }
                state => vector(e, WORDS, state),
            };
            let (first, last) = if vector == 0 {
                (0x50, 0x60)
            } else {
                (e.mem.u32(vector + 0xc), e.mem.u32(vector + 0x10))
            };
            let pointer = match case.word(1) {
                0 => first,
                1 => first.wrapping_add(4),
                2 => last,
                3 => first.wrapping_sub(4),
                _ => last.wrapping_add(4),
            };
            let iterator = e.mem.alloc(8);
            pattern(e, iterator, 8, 3);
            vec![iterator, pointer, vector]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_bf00, mesh_vectors::iterators_equal(Ptr, Ptr) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(iterator_pair)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_0460, mesh_vectors::iterators_differ(Ptr, Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(iterator_pair)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_bf50, mesh_vectors::dereference(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[STATE, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let vector = vector(e, WORDS, case.word(0));
            let (first, last) = (e.mem.u32(vector + 0xc), e.mem.u32(vector + 0x10));
            let pointer = match case.word(1) {
                0 => first,
                1 => last.wrapping_sub(4),
                2 => last,
                _ => last.wrapping_add(4),
            };
            let iterator = e.mem.alloc(8);
            let proxy = e.mem.u32(vector);
            e.mem.set_u32(iterator, proxy);
            e.mem.set_u32(iterator + 4, pointer);
            vec![iterator]
        })
        .run()
        .assert_same();
}

/// Two iterators: the same proxy (kind 0), two proxies (1), the first's 0 (2), both 0 (3); the
/// same pointer or not.
fn iterator_pair(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let (a, b) = (e.mem.alloc(8), e.mem.alloc(8));
    let proxies = match case.word(0) {
        0 => (0x0700_0010, 0x0700_0010),
        1 => (0x0700_0010, 0x0700_0020),
        2 => (0, 0x0700_0010),
        _ => (0, 0),
    };
    e.mem.set_u32(a, proxies.0);
    e.mem.set_u32(b, proxies.1);
    e.mem.set_u32(a + 4, 0x0700_0100);
    e.mem.set_u32(b + 4, 0x0700_0100 + 4 * case.word(1));
    vec![a, b]
}

/// An iterator over a vector of `bytes` elements in the case's state (word 0), at its first or
/// last pointer (word 1), and the count (word 2): none, one, two, five or minus one.
fn advance_setup(bytes: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e);
        let vector = vector(e, bytes, case.word(0));
        let at = e
            .mem
            .u32(vector + if case.word(1) == 0 { 0xc } else { 0x10 });
        let iterator = e.mem.alloc(8);
        let proxy = e.mem.u32(vector);
        e.mem.set_u32(iterator, proxy);
        e.mem.set_u32(iterator + 4, at);
        vec![iterator, case.word(2)]
    }
}

const ADVANCE: [Input; 3] = [STATE, Input::Flag, Input::Of(&[1, 0, 2, 5, 0xffff_ffff])];

#[test]
fn mesh_vectors_advance() {
    Diff::new(entry!(0x00ac_1000, mesh_vectors::advance_words(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&ADVANCE)
        .setup(advance_setup(WORDS))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_0f40, mesh_vectors::advance_pairs(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&ADVANCE)
        .setup(advance_setup(PAIRS))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_0dc0, mesh_vectors::advance_triples(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&ADVANCE)
        .setup(advance_setup(TRIPLES))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_0e80, mesh_vectors::advance_quads(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&ADVANCE)
        .setup(advance_setup(QUADS))
        .run()
        .assert_same();
}

#[test]
fn mesh_vectors_storage() {
    Diff::new(entry!(0x00ac_0b00, mesh_vectors::throw_too_long()))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .setup(|e, _: &Case| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_c0a0, mesh_vectors::tidy(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[STATE])
        .setup(|e, case: &Case| {
            world(e);
            vec![vector(e, WORDS, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_c120, mesh_vectors::free_proxy(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[STATE])
        .setup(|e, case: &Case| {
            world(e);
            vec![vector(e, WORDS, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_03a0, mesh_vectors::buy_bytes(Ptr, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[STATE, Input::Of(&[1, 0, 100])])
        .setup(|e, case: &Case| {
            world(e);
            vec![vector(e, BYTES, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ab_bfc0,
        mesh_vectors::construct_bytes(Ptr, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&[STATE, Input::Of(&[3, 0, 64]), Input::Flag])
    .setup(|e, case: &Case| {
        world(e);
        let this = vector(e, BYTES, case.word(0));
        let first = e.mem.u32(this + 0xc);
        let byte = if case.word(2) != 0 && first != 0 {
            first
        } else {
            let byte = e.mem.alloc(4);
            e.mem.set_u8(byte, 0xa5);
            byte
        };
        vec![this, case.word(1), byte]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00ab_a0d0, mesh_vectors::bytes_with_count(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[Input::Of(&[7, 0, 300])])
        .setup(|e, case: &Case| {
            world(e);
            vec![raw(e), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_a1a0, mesh_vectors::destroy_bytes(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[STATE])
        .setup(|e, case: &Case| {
            world(e);
            vec![vector(e, BYTES, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_1720, mesh_vectors::allocate_words(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[
            Input::Of(&[1, 0, 100, 0x4000_0000, 0xffff_ffff]),
            Input::Of(&[0, 5]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            case.words()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_c260, mesh_vectors::buy_words(Ptr, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[STATE, Input::Of(&[3, 0, 0x3fff_ffff, 0x4000_0000])])
        .setup(|e, case: &Case| {
            world(e);
            vec![vector(e, WORDS, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_a4f0, mesh_vectors::words_new(Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .setup(|e, _: &Case| {
            world(e);
            vec![raw(e)]
        })
        .run()
        .assert_same();
}

/// A block of test words, a span of `n` elements of `bytes` in it (word 0: none, one, three, or
/// minus one element), and a destination (word 1): apart, one element up, one element down, or 0.
/// For a backward copy the destination is where the copies end.
fn span(e: &mut Engine, case: &Case, bytes: u32, backward: bool) -> (u32, u32, u32) {
    world(e);
    let block = e.mem.alloc(0x300);
    pattern(e, block, 0x300, 9);
    let first = block + 0x80;
    let last = first.wrapping_add(case.word(0).wrapping_mul(bytes));
    let n = case.word(0);
    let apart = block + 0x180;
    let destination = match (case.word(1), backward) {
        (0, false) => apart,
        (0, true) => apart + bytes * n.min(8),
        (1, false) => first + bytes,
        (1, true) => last.wrapping_add(bytes),
        (2, false) => first - bytes,
        (2, true) => last.wrapping_sub(bytes),
        (_, false) => {
            null_page(e);
            0
        }
        (_, true) => apart,
    };
    (first, last, destination)
}

/// The words' moves: also a span of minus one and minus two words.
const MOVES: [Input; 2] = [
    Input::Of(&[3, 0, 1, 0xffff_ffff, 0xffff_fffe]),
    Input::Of(&[0, 1, 2]),
];

#[test]
fn mesh_vectors_word_moves() {
    Diff::new(entry!(0x00ac_13c0, mesh_vectors::move_words(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&MOVES)
        .setup(|e, case: &Case| {
            let (first, last, to) = span(e, case, WORDS, false);
            vec![first, last, to]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_1440, mesh_vectors::move_words_backward(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&MOVES)
        .setup(|e, case: &Case| {
            let (first, last, to) = span(e, case, WORDS, true);
            vec![first, last, to]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_35d0, mesh_vectors::move_words_to(u32, u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&MOVES)
        .setup(|e, case: &Case| {
            let (first, last, to) = span(e, case, WORDS, false);
            vec![first, last, to, 0x0700_0008]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ac_2060,
        mesh_vectors::move_words_between(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&MOVES)
    .setup(|e, case: &Case| {
        let (first, last, to) = span(e, case, WORDS, false);
        vec![0x0700_0010, first, 0x0700_0020, last, to, 0x0700_0008]
    })
    .run()
    .assert_same();
}

/// The element copies: spans of none, one or three elements; the destination apart, up, down or 0
/// (a backward copy apart instead of 0).
const COPIES: [Input; 2] = [Input::Of(&[3, 0, 1]), Input::Of(&[0, 1, 2, 3])];

/// The words of a forward copy of `bytes` elements, with `extra` words after the destination.
fn forward(bytes: u32, extra: usize) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        let (first, last, to) = span(e, case, bytes, false);
        let mut words = vec![first, last, to];
        words.extend([0x0700_0008, 0x11, 0x22][..extra].iter());
        words
    }
}

/// The words of a backward copy of `bytes` elements, with `extra` words after the destination.
fn backward(bytes: u32, extra: usize) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        let (first, last, to) = span(e, case, bytes, true);
        let mut words = vec![first, last, to];
        words.extend([0x0700_0008, 0x11, 0x22][..extra].iter());
        words
    }
}

#[test]
fn mesh_vectors_copies() {
    Diff::new(entry!(0x00ac_1170, mesh_vectors::copy_triples(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&COPIES)
        .setup(forward(TRIPLES, 0))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ac_2c20,
        mesh_vectors::copy_triples_tagged(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&COPIES)
    .setup(forward(TRIPLES, 3))
    .run()
    .assert_same();
    Diff::new(entry!(0x00ac_1220, mesh_vectors::copy_quads(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&COPIES)
        .setup(forward(QUADS, 0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_12d0, mesh_vectors::copy_pairs(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&COPIES)
        .setup(forward(PAIRS, 0))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ac_1a50,
        mesh_vectors::copy_triples_backward(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&COPIES)
    .setup(backward(TRIPLES, 3))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1bf0,
        mesh_vectors::copy_quads_backward(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&COPIES)
    .setup(backward(QUADS, 3))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1d10,
        mesh_vectors::copy_pairs_backward(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&COPIES)
    .setup(backward(PAIRS, 3))
    .run()
    .assert_same();
    Diff::new(entry!(0x00ac_1370, mesh_vectors::move_triples_backward(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&COPIES)
        .setup(backward(TRIPLES, 0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_14e0, mesh_vectors::move_quads_backward(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&COPIES)
        .setup(backward(QUADS, 0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_1530, mesh_vectors::move_pairs_backward(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&COPIES)
        .setup(backward(PAIRS, 0))
        .run()
        .assert_same();
}

#[test]
fn mesh_vectors_constructs() {
    Diff::new(entry!(
        0x00ac_3370,
        mesh_vectors::construct_triples(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&COPIES)
    .setup(forward(TRIPLES, 3))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_3820,
        mesh_vectors::construct_quads(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&COPIES)
    .setup(forward(QUADS, 3))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_3900,
        mesh_vectors::construct_pairs(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&COPIES)
    .setup(forward(PAIRS, 3))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_3580,
        mesh_vectors::construct_triples_into(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&COPIES)
    .setup(forward(TRIPLES, 1))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1af0,
        mesh_vectors::construct_triples_past(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&COPIES)
    .setup(forward(TRIPLES, 1))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_3640,
        mesh_vectors::construct_quads_into(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&COPIES)
    .setup(forward(QUADS, 1))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1b70,
        mesh_vectors::construct_quads_past(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&COPIES)
    .setup(forward(QUADS, 1))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_3690,
        mesh_vectors::construct_pairs_into(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&COPIES)
    .setup(forward(PAIRS, 1))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_1c90,
        mesh_vectors::construct_pairs_past(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&COPIES)
    .setup(forward(PAIRS, 1))
    .run()
    .assert_same();
}

/// A fill of `bytes` elements: the count (word 0: none, one, four), the value (word 1: apart, the
/// second element filled, the first) and the destination (word 2: a block, or 0).
fn fill(e: &mut Engine, case: &Case, bytes: u32) -> (u32, u32, u32) {
    world(e);
    let block = e.mem.alloc(0x200);
    pattern(e, block, 0x200, 5);
    let destination = if case.word(2) == 0 {
        block + 0x40
    } else {
        null_page(e);
        0
    };
    let value = match case.word(1) {
        0 => block + 0x180,
        1 => destination + bytes,
        _ => destination,
    };
    (destination, case.word(0), value)
}

const FILLS: [Input; 3] = [Input::Of(&[4, 0, 1]), Input::Of(&[0, 1, 2]), Input::Flag];

/// The words of a six-word fill of `bytes` elements.
fn fill6(bytes: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        let (to, count, value) = fill(e, case, bytes);
        vec![to, count, value, 0x0700_0008, 0x11, 0x22]
    }
}

#[test]
fn mesh_vectors_fills() {
    Diff::new(entry!(0x00ac_3300, mesh_vectors::fill_bytes(u32, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[
            Input::Of(&[7, 0, 1, 300]),
            Input::Of(&[0, 1, 2]),
            Input::Flag,
        ])
        .setup(|e, case: &Case| {
            let (to, count, value) = fill(e, case, 3);
            vec![to, count, value]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ac_16e0,
        mesh_vectors::fill_bytes_with(u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&[
        Input::Of(&[7, 0, 1, 300]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        let (to, count, value) = fill(e, case, 3);
        vec![to, count, value, 0x0700_0008]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00ac_3450, mesh_vectors::fill_words(u32, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&FILLS)
        .setup(|e, case: &Case| {
            let (to, count, value) = fill(e, case, WORDS);
            vec![to, count, value]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_0ab0, mesh_vectors::fill_words_at(u32, u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&FILLS)
        .setup(|e, case: &Case| {
            let (to, count, value) = fill(e, case, WORDS);
            vec![0x0700_1000, to, count, value]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ac_20d0,
        mesh_vectors::fill_triples(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&FILLS)
    .setup(fill6(TRIPLES))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_21b0,
        mesh_vectors::fill_quads(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&FILLS)
    .setup(fill6(QUADS))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_2290,
        mesh_vectors::fill_pairs(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&FILLS)
    .setup(fill6(PAIRS))
    .run()
    .assert_same();
}

/// The erased range of a vector of `bytes` elements, by kind: everything, the second and third
/// (everything when shorter), none at the start, the tail after the first, the head, from one
/// element before the start to the end, none past the end (the last two fail the checks).
fn range(kind: u32, bytes: u32, first: u32, last: u32) -> (u32, u32) {
    let at = |i: u32| first.wrapping_add(bytes * i);
    let size = last.wrapping_sub(first) / bytes;
    match kind {
        0 => (first, last),
        1 if size >= 3 => (at(1), at(3)),
        1 => (first, last),
        3 if size >= 1 => (at(1), last),
        4 if size >= 1 => (first, at(1)),
        5 => (first.wrapping_sub(bytes), last),
        6 => (last.wrapping_add(bytes), last.wrapping_add(bytes)),
        _ => (first, first),
    }
}

/// The words of an erase of a vector of `bytes` elements: the state (word 0), the range (word 1)
/// and whether the iterators' proxies are the vector's (word 2; the erase makes them again).
fn erase(bytes: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e);
        let this = vector(e, bytes, case.word(0));
        let (first, last) = (e.mem.u32(this + 0xc), e.mem.u32(this + 0x10));
        let (from, to) = range(case.word(1), bytes, first, last);
        let owner = if case.word(2) != 0 {
            e.mem.u32(this)
        } else {
            0x0700_1234
        };
        let result = e.mem.alloc(8);
        vec![this, result, owner, from, owner, to]
    }
}

const ERASES: [Input; 3] = [STATE, Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Flag];

/// The words of a clear of a vector of `bytes` elements in the case's state.
fn clear(bytes: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e);
        vec![vector(e, bytes, case.word(0))]
    }
}

#[test]
fn mesh_vectors_erase_and_clear() {
    Diff::new(entry!(
        0x00ab_c180,
        mesh_vectors::erase_words(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&ERASES)
    .setup(erase(WORDS))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_a9a0,
        mesh_vectors::erase_triples(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&ERASES)
    .setup(erase(TRIPLES))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_ac80,
        mesh_vectors::erase_quads(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&ERASES)
    .setup(erase(QUADS))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_af60,
        mesh_vectors::erase_pairs(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&ERASES)
    .setup(erase(PAIRS))
    .run()
    .assert_same();
    Diff::new(entry!(0x00ac_2f70, mesh_vectors::clear_words(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[STATE])
        .setup(clear(WORDS))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_9cd0, mesh_vectors::clear_triples(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[STATE])
        .setup(clear(TRIPLES))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ab_9dc0, mesh_vectors::clear_quads(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[STATE])
        .setup(clear(QUADS))
        .run()
        .assert_same();
}

/// The words of an `_Insert_n` into a vector of `bytes` elements: the state (word 0), the place
/// (word 1: the first element, the second, the end), the count (word 2: none, one, two, three,
/// seven, or `too_long`, past the maximum) and the value (word 3, [`value`]).
fn insert(bytes: u32, too_long: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e);
        let this = vector(e, bytes, case.word(0));
        let (first, last) = (e.mem.u32(this + 0xc), e.mem.u32(this + 0x10));
        let at = match case.word(1) {
            0 => first,
            1 if last.wrapping_sub(first) >= 2 * bytes => first + bytes,
            _ => last,
        };
        let count = match case.word(2) {
            6 => too_long,
            count => [0, 1, 2, 3, 7][count as usize],
        };
        let value = value(e, this, bytes, case.word(3));
        let proxy = e.mem.u32(this);
        vec![this, proxy, at, count, value]
    }
}

const INSERTS: [Input; 4] = [
    STATE,
    Input::Of(&[0, 1, 2]),
    Input::Of(&[3, 0, 1, 2, 4, 6]),
    Input::Of(&[0, 1, 2]),
];

#[test]
fn mesh_vectors_inserts() {
    Diff::new(entry!(
        0x00ab_c320,
        mesh_vectors::insert_words(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&INSERTS)
    .setup(insert(WORDS, 0x4000_0000))
    .max_cases(160)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_ca90,
        mesh_vectors::insert_triples(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&INSERTS)
    .setup(insert(TRIPLES, 0x1555_5556))
    .max_cases(160)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_d2e0,
        mesh_vectors::insert_quads(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&INSERTS)
    .setup(insert(QUADS, 0x1000_0000))
    .max_cases(160)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_db10,
        mesh_vectors::insert_pairs(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&INSERTS)
    .setup(insert(PAIRS, 0x2000_0000))
    .max_cases(160)
    .run()
    .assert_same();
}

#[test]
fn mesh_vectors_triple_members() {
    Diff::new(entry!(
        0x00ab_a3c0,
        mesh_vectors::insert_triple(Ptr, Ptr, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    // The state, the place (first, second, end), the iterator's proxy (the vector's, another, 0)
    // and the value.
    .inputs(&[
        STATE,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let this = vector(e, TRIPLES, case.word(0));
        let (first, last) = (e.mem.u32(this + 0xc), e.mem.u32(this + 0x10));
        let at = match case.word(1) {
            0 => first,
            1 if last.wrapping_sub(first) >= 2 * TRIPLES => first + TRIPLES,
            _ => last,
        };
        let proxy = match case.word(2) {
            0 => e.mem.u32(this),
            1 => 0x0700_1234,
            _ => 0,
        };
        let value = value(e, this, TRIPLES, case.word(3));
        let result = e.mem.alloc(8);
        vec![this, result, proxy, at, value]
    })
    .max_cases(160)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_9bc0,
        mesh_vectors::push_back_triple(Ptr, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&[STATE, Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        world(e);
        let this = vector(e, TRIPLES, case.word(0));
        let value = value(e, this, TRIPLES, case.word(1));
        vec![this, value]
    })
    .run()
    .assert_same();
}

/// The words of a `resize` of a vector of `bytes` elements in the case's state (word 0) to the
/// case's count (word 1), then the value's words.
fn resize(bytes: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e);
        let this = vector(e, bytes, case.word(0));
        let mut words = vec![this, case.word(1)];
        words.extend((0..bytes / 4).map(|k| word(0x24 + 5 * k)));
        words
    }
}

const RESIZES: [Input; 2] = [STATE, Input::Of(&[3, 0, 1, 2, 4, 5, 9])];

#[test]
fn mesh_vectors_resize() {
    Diff::new(entry!(
        0x00ab_a5d0,
        mesh_vectors::resize_words(Ptr, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&RESIZES)
    .setup(resize(WORDS))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_a7b0,
        mesh_vectors::resize_triples(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&RESIZES)
    .setup(resize(TRIPLES))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_aaa0,
        mesh_vectors::resize_quads(Ptr, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&RESIZES)
    .setup(resize(QUADS))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ab_ad80,
        mesh_vectors::resize_pairs(Ptr, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .plain()
    .inputs(&RESIZES)
    .setup(resize(PAIRS))
    .run()
    .assert_same();
}

/// The words of an assignment of vectors of `bytes` elements: the target's state (word 0) and the
/// source's (word 1; 8: the target itself).
fn assign(bytes: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e);
        let this = vector(e, bytes, case.word(0));
        let other = match case.word(1) {
            8 => this,
            state => vector(e, bytes, state),
        };
        vec![this, other]
    }
}

/// The words of a copy construction from a vector of `bytes` elements in the case's state.
fn copy(bytes: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e);
        let source = vector(e, bytes, case.word(0));
        vec![raw(e), source]
    }
}

const ASSIGNS: [Input; 2] = [STATE, Input::Of(&[2, 0, 1, 3, 4, 5, 6, 7, 8])];

#[test]
fn mesh_vectors_copy_and_assign() {
    Diff::new(entry!(0x00ac_0640, mesh_vectors::copy_triples_vector(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[STATE])
        .setup(copy(TRIPLES))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_08b0, mesh_vectors::copy_words_vector(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&[STATE])
        .setup(copy(WORDS))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_27c0, mesh_vectors::assign_triples(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&ASSIGNS)
        .setup(assign(TRIPLES))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_2ca0, mesh_vectors::assign_words(Ptr, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .plain()
        .inputs(&ASSIGNS)
        .setup(assign(WORDS))
        .run()
        .assert_same();
}
