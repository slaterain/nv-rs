//! The differential test of the face family's matrix product (`engine_typed::facegen::matrix`,
//! `00658360`) and the face shape statistic on it (`00652230`) against their translations, on real
//! `FR2MatrixVTC<float>` matrices: made by their constructor (`00449610`) and sized by the game's
//! resize (`0060b340`); the product's own matrix and its copy into the result are the game's
//! translations on both sides, its destructor (`00449680`) the family's own, its vector's
//! destructor the forms family's.
//!
//! The translation reaches every element through `operator[]` (`0060b370`, with the checked first
//! element `006578b0`, the vector's size `00662820` and the row view `004b0680`) and the row's
//! element (`00629ab0`); the typed product computes each address itself, so those five are left
//! out of the call comparison (`ignore_calls`). Every other call (`fr2Assert` for mismatched sizes,
//! the constructor, the copy, the destructor, the allocations), every byte of memory beside the
//! stack and the heap compare, under both control words. A matrix whose vector is empty fails the
//! checked element (`_invalid_parameter_noinfo`, a counter of the test's own); the Diff leaves
//! that call out with the getters, so those cases run on two engines made alike and compare the
//! counts, the answer, the heap and memory ([`both_ways`]).
//!
//! The shapes are the statistic's (an entry of 1 by 50 or 1 by 30 times a block's 50 by 1 or
//! 30 by 1) and small ones of every kind: inner sizes that differ (`fr2Assert`, then the product of
//! what is there), a dimension 0, vectors longer or shorter than their dimensions (the exe reads
//! past a short one's end). Values: signed zeros, subnormals, the largest float, infinities,
//! quiet and signalling NaNs, ordinary ones.
//!
//! The rest of the matrix (fgG, from `facegen_matrix_float_count` on) compares with the face family
//! on, so each function's callees in it run as they do in play: the constructors, copy, `=`, `==`,
//! `!=`, the float vector's count, checked float, `push_back` and insert, its iterator's steps and
//! distance, the element-wise and float operators, a block and two matrices stacked; each over
//! shapes that reach its branches (empty matrices, vectors longer and shorter than their
//! dimensions, sizes that differ, iterators at the end or with no container). The assert is
//! counted through its print (`005b5e40`), so `fr2Assert` runs as the game's.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{
    memory_differences_beside_stack, memory_digest_beside_stack, Case, Diff, Input,
};
use engine_core::typed::leaf;
use engine_typed::facegen::{self, matrix};
use engine_typed::forms::FORMS;

/// Natives of other families this file's typed code reaches with `typed_call!`; their own
/// differential tests run them.
const BATCH_NATIVES: &[u32] = &[0x0044_d670];

/// `FR2MatrixVTC<float>`'s constructor (`thiscall`) and resize (`thiscall`: rows, columns).
const MATRIX_CONSTRUCT: u32 = 0x0044_9610;
const MATRIX_RESIZE: u32 = 0x0060_b340;
/// The per-element callees the typed product does not call (see the module's words).
const IGNORED: [u32; 8] = [
    0x0060_b370, // operator[]
    0x0062_9ab0, // the row's element
    0x0065_78b0, // the checked element
    0x0066_2820, // the vector's size
    0x004b_0680, // the row view
    0x0068_15c0, // the vector's allocator, made in place by the forms family
    0x0044_a2c0, // the vector's max_size, made in place by the forms family
    0x0044_abf0, // the allocator's max_size, likewise
];
/// The test's counters: `_invalid_parameter_noinfo` and `fr2Assert`'s print.
const INVALID: u32 = 0x0300_0000;
const ASSERTS: u32 = 0x0300_0004;
/// The face generation manager's word.
const MANAGER: u32 = 0x011d_59e8;

/// A float for element `i` of matrix `k`: the awkward ones among ordinary values.
fn value(i: u32, k: u32, pattern: u32) -> u32 {
    let n = i
        .wrapping_mul(2_654_435_761)
        .wrapping_add(k * 97 + pattern * 13);
    match n % 23 {
        0 => 0x8000_0000,                  // -0.0
        1 => 0,                            // 0.0
        2 => 0x0000_0001,                  // the smallest subnormal
        3 => 0x7f7f_ffff,                  // the largest float
        4 if pattern == 1 => 0x7fc0_0000,  // a quiet NaN
        5 if pattern == 1 => 0xff80_0000,  // negative infinity
        10 if pattern == 1 => 0xffc0_0042, // a quiet NaN of another payload
        16 if pattern == 1 => 0x7f80_0001, // a signalling NaN
        _ => ((n % 2001) as f32 / 97.0 - 10.0).to_bits(),
    }
}

/// A matrix of `rows` by `columns` at `at` (0x20 bytes) whose vector has `extra` elements more
/// (negative: fewer, down to none) than the dimensions say, filled with `pattern`'s values. With
/// none left under dimensions that have elements, the vector is empty over storage of one element
/// (a failing checked element then reads that storage, as the exe goes on to).
fn matrix_at(e: &mut Engine, at: u32, rows: u32, columns: u32, extra: i32, k: u32, pattern: u32) {
    e.call(MATRIX_CONSTRUCT, &args![at]);
    let count = (rows * columns) as i32 + extra;
    if count > 0 {
        e.call(MATRIX_RESIZE, &args![at, 1u32, count as u32]);
        let data = e.mem.u32(at + 0xc);
        for i in 0..count as u32 {
            e.mem.set_u32(data + 4 * i, value(i, k, pattern));
        }
    } else if rows * columns != 0 {
        e.call(MATRIX_RESIZE, &args![at, 1u32, 1u32]);
        let data = e.mem.u32(at + 0xc);
        e.mem.set_u32(data, value(0, k, pattern));
        e.mem.set_u32(at + 0x10, data);
    }
    e.mem.set_u32(at + 0x18, rows);
    e.mem.set_u32(at + 0x1c, columns);
}

/// The same in a block of its own.
fn new_matrix(e: &mut Engine, rows: u32, columns: u32, extra: i32, k: u32, pattern: u32) -> u32 {
    let at = e.mem.alloc(0x20);
    matrix_at(e, at, rows, columns, extra, k, pattern);
    at
}

/// The globals and counters every test needs: `fr2Assert`'s printer (`005b5e40`; `fr2Assert` is
/// native in this family) and `_invalid_parameter_noinfo` as counters of the test's own (the CRT's
/// handler words and the assert's log are not mapped here).
fn counters(e: &mut Engine) {
    e.map(0x0300_0000, 0x1000);
    e.register(0x00ec_7c56, |e, _| {
        let n = e.mem.u32(INVALID);
        e.mem.set_u32(INVALID, n + 1);
        Ret::default()
    });
    e.register(0x005b_5e40, |e, _| {
        let n = e.mem.u32(ASSERTS);
        e.mem.set_u32(ASSERTS, n + 1);
        Ret::default()
    });
}

/// The two matrices' shapes: (a's rows, a's columns, b's rows, b's columns).
const SHAPES: [(u32, u32, u32, u32); 9] = [
    (1, 50, 50, 1),
    (1, 30, 30, 1),
    (2, 3, 3, 2),
    (3, 1, 1, 4),
    (1, 1, 1, 1),
    (2, 3, 2, 2), // inner sizes differ: the assert, then 3 steps reading past b
    (0, 3, 3, 2), // no rows: an empty product
    (2, 0, 0, 2), // no inner size: zeros
    (2, 2, 2, 0), // no columns
];

#[test]
fn facegen_matrix_product() {
    Diff::new(entry!(
        0x0065_8360,
        matrix::product(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .ignore_calls(&IGNORED)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
        // Each vector against its dimensions: as long, 3 longer, one shorter (not below one).
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        // The result: a block of its own, or a's or b's own words (the product copied over them).
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        counters(e);
        let (ar, ac, br, bc) = SHAPES[case.word(0) as usize];
        let pattern = case.word(4);
        let extra = |w: u32, n: u32| match w {
            0 => 0,
            1 => 3,
            _ => -i32::from(n > 1),
        };
        let a = new_matrix(e, ar, ac, extra(case.word(1), ar * ac), 0, pattern);
        let b = new_matrix(e, br, bc, extra(case.word(2), br * bc), 7, pattern);
        let result = match case.word(3) {
            0 => e.mem.alloc(0x20),
            1 => a,
            _ => b,
        };
        vec![a, result, b]
    })
    .max_cases(520)
    .max_calls(200_000)
    .run()
    .assert_same();
}

/// The statistic's shapes: (an entry's rows and columns, the block matrix's rows and columns).
const STATISTIC_SHAPES: [(u32, u32, u32, u32); 4] = [
    (1, 50, 50, 1),
    (1, 30, 30, 1),
    (2, 3, 3, 2), // a 2 by 2 product: its element (0, 0) answered
    (1, 3, 2, 1), // inner sizes differ: the assert
];

/// The manager (a block of its own at the manager's word) with `count` entries of `shape` in each
/// of its four statistics vectors (`+0xb8 + row * 0x30 + column * 0x18`, 0x3c-byte entries).
fn manager(e: &mut Engine, shape: (u32, u32), count: u32, pattern: u32) {
    e.map(0x011d_5000, 0x1000);
    let manager = e.mem.alloc(0x200);
    e.mem.set_u32(MANAGER, manager);
    for k in 0..4u32 {
        let vector = manager + 0xb8 + (k / 2) * 0x30 + (k % 2) * 0x18;
        let entries = e.mem.alloc(0x3c * count.max(1));
        for i in 0..count {
            matrix_at(
                e,
                entries + 0x3c * i,
                shape.0,
                shape.1,
                0,
                20 + 4 * k + i,
                pattern,
            );
        }
        e.mem.set_u32(vector + 0xc, entries);
        e.mem.set_u32(vector + 0x10, entries + 0x3c * count);
    }
}

/// A coordinate block: its four matrices (`+ row * 0x40 + column * 0x20`) of `shape`.
fn block(e: &mut Engine, shape: (u32, u32), pattern: u32) -> u32 {
    let block = e.mem.alloc(0x80);
    for k in 0..4u32 {
        matrix_at(e, block + 0x20 * k, shape.0, shape.1, 0, 40 + k, pattern);
    }
    block
}

#[test]
fn facegen_matrix_shape_statistic() {
    Diff::new(entry!(
        0x0065_2230,
        matrix::shape_statistic(u32, u32, u32, u32) -> f32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .ignore_calls(&IGNORED)
    // The statistics' count, which the checked entry (`00657a50`) calls and the typed version
    // reads in place.
    .ignore_calls(&[0x0065_7a30])
    .translation_calls_plainly(&[0x0065_8360])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        // No block, or one.
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        // The index: the first, the last of three, one past, far past (an unsigned compare).
        Input::Of(&[0, 2, 3, 0xffff_ffff]),
        // Three entries, or none.
        Input::Of(&[3, 0]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        counters(e);
        let (er, ec, br, bc) = STATISTIC_SHAPES[case.word(0) as usize];
        let pattern = case.word(6);
        manager(e, (er, ec), case.word(5), pattern);
        let block = if case.word(1) == 1 {
            block(e, (br, bc), pattern)
        } else {
            0
        };
        vec![block, case.word(2), case.word(3), case.word(4)]
    })
    .max_cases(520)
    .max_calls(200_000)
    .run()
    .assert_same();
}

/// Runs the translation at `typed.0` and, on a second engine made alike, the typed version, on the
/// words `setup` answers, and compares what the Diff cannot when a checked element fails (the
/// translation's invalid-parameter calls lie under the getters the Diff leaves out): the answer,
/// how many invalid-parameter and assert calls each made (at least one invalid), the heap and
/// every byte of memory beside the stack. Under both control words.
fn both_ways(typed: (u32, AbiFn), setup: impl Fn(&mut Engine) -> Vec<u32>) {
    for word in [0x027fu16, 0x007f] {
        let mut sides = Vec::new();
        for typed_side in [false, true] {
            let mut e = Engine::new_untyped_for_test();
            engine_core::x87::set_control_word(word);
            let words = setup(&mut e);
            counters(&mut e);
            // The stack for locals made before the call, as the Diff makes it.
            e.with_stack(4, |_, _| ());
            if typed_side {
                e.register(typed.0, typed.1);
            }
            let answer = e.call(typed.0, &words);
            sides.push((e, answer.eax, answer.st0.to_bits()));
        }
        let (a, b) = (&sides[0].0, &sides[1].0);
        assert_eq!(
            (sides[0].1, sides[0].2),
            (sides[1].1, sides[1].2),
            "the answer, control word {word:04x}"
        );
        assert!(
            a.mem.u32(INVALID) > 0,
            "a failing case that does not tests nothing"
        );
        assert_eq!(
            (a.mem.u32(INVALID), a.mem.u32(ASSERTS)),
            (b.mem.u32(INVALID), b.mem.u32(ASSERTS)),
            "invalid-parameter and assert calls"
        );
        assert_eq!(
            (a.mem.heap_top(), a.mem.heap_available()),
            (b.mem.heap_top(), b.mem.heap_available()),
            "the heap"
        );
        let differences = memory_differences_beside_stack(a, b, 8);
        assert!(
            differences.is_empty(),
            "memory differs at {differences:08x?}, control word {word:04x}"
        );
        assert_eq!(memory_digest_beside_stack(a), memory_digest_beside_stack(b));
    }
    engine_core::x87::set_control_word(engine_core::x87::DEFAULT_CONTROL_WORD);
}

/// Matrices whose vectors are empty under dimensions that say otherwise: each element read of
/// one is a failing checked element (it then reads the storage's word 0, a null vector's 0).
#[test]
fn facegen_matrix_failing_checks() {
    let product = || {
        entry!(
            0x0065_8360,
            matrix::product(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
        )
    };
    // a's vector empty under 1 by 3; b's under 3 by 2; both.
    for empty in [1u32, 2, 3] {
        both_ways(product(), move |e| {
            let a = new_matrix(e, 1, 3, if empty & 1 != 0 { -3 } else { 0 }, 0, 1);
            let b = new_matrix(e, 3, 2, if empty & 2 != 0 { -6 } else { 0 }, 7, 1);
            vec![a, e.mem.alloc(0x20), b]
        });
    }
    // The statistic over a block whose matrix's vector is empty under 50 by 1.
    both_ways(
        entry!(
            0x0065_2230,
            matrix::shape_statistic(u32, u32, u32, u32) -> f32
        ),
        |e| {
            manager(e, (1, 50), 3, 0);
            let block = block(e, (50, 1), 0);
            let at = block + 0x20;
            matrix_at(e, at, 50, 1, -50, 3, 0);
            vec![block, 0, 1, 2]
        },
    );
}

/// The constructor on a stale block: the vector made, no rows or columns, the vector cleared.
#[test]
fn facegen_matrix_new() {
    Diff::new(entry!(0x0044_9610, matrix::matrix_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .ignore_calls(&IGNORED)
        .inputs(&[])
        .setup(|e, _| {
            let at = e.mem.alloc(0x20);
            for k in 0..8 {
                e.mem.set_u32(at + 4 * k, 0x6b6b_6b6b);
            }
            vec![at]
        })
        .run()
        .assert_same();
}

/// The rest of `FR2MatrixVTC<float>` (fgG): the comparison with the face family on, against the
/// game's translations, on real matrices, iterators and vectors.
trait Face {
    fn face(self) -> Diff;
}

/// The forms family's word vector made, cleared and destroyed (`00449fd0`, `0044a0a0`, `0044a040`):
/// the face family's matrix constructor and destructor (`00449610`, `00449680`, since #1485) reach
/// them by address, as they run in the forms family's own tests.
const MATRIX_VECTOR: &[u32] = &[0x0044_9fd0, 0x0044_a0a0, 0x0044_a040];

impl Face for Diff {
    fn face(self) -> Diff {
        self.family(&facegen::FACEGEN)
            .family(&leaf::LEAVES)
            .goes_by_address(MATRIX_VECTOR)
            .max_calls(200_000)
    }
}

/// One matrix's shapes: (rows, columns, the vector's extra elements; see [`matrix_at`]).
const ONE: [(u32, u32, i32); 6] = [
    (2, 3, 0),
    (1, 1, 0),
    (3, 1, 2),  // a vector longer than its dimensions
    (0, 3, 0),  // no rows: no floats
    (2, 2, -1), // a vector shorter than its dimensions
    (2, 2, -4), // no floats under dimensions that have some
];

/// A matrix of shape `ONE[shape]` with seed `k`.
fn one(e: &mut Engine, shape: u32, k: u32, pattern: u32) -> u32 {
    let (rows, columns, extra) = ONE[shape as usize];
    new_matrix(e, rows, columns, extra, k, pattern)
}

/// An iterator (proxy, pointer) over `matrix`'s floats at `index`, in a block of its own.
fn iterator_at(e: &mut Engine, matrix: u32, index: u32) -> u32 {
    let iterator = e.mem.alloc(8);
    let proxy = e.mem.u32(matrix);
    let first = e.mem.u32(matrix + 0xc);
    e.mem.set_u32(iterator, proxy);
    e.mem.set_u32(iterator + 4, first + 4 * index);
    iterator
}

#[test]
fn facegen_matrix_float_count() {
    Diff::new(entry!(0x0066_2820, matrix::float_count(Ptr<_>) -> i32))
        .goes_by_address(BATCH_NATIVES)
        .face()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case: &Case| {
            counters(e);
            if case.word(0) == 6 {
                // A last below the first, by a span that is no multiple of 4.
                let m = e.mem.alloc(0x20);
                e.mem.set_u32(m + 0xc, 0x0100_0010);
                e.mem.set_u32(m + 0x10, 0x0100_0003);
                return vec![m];
            }
            vec![one(e, case.word(0), 1, 0)]
        })
        .run()
        .assert_same();
}

/// The destructor on matrices of no elements, one, and fifty.
#[test]
fn facegen_matrix_drop() {
    Diff::new(entry!(0x0044_9680, matrix::matrix_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .ignore_calls(&IGNORED)
        .inputs(&[Input::Of(&[0, 1, 50])])
        .setup(|e, case| {
            let at = e.mem.alloc(0x20);
            matrix_at(e, at, 1, case.word(0), 0, 0, 0);
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_matrix_float_at() {
    Diff::new(entry!(0x0065_78b0, matrix::float_at(Ptr<_>, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .face()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 5]),
            // The first, the last of six, one past, far past (an unsigned compare).
            Input::Of(&[0, 5, 6, 0xffff_ffff]),
        ])
        .setup(|e, case: &Case| {
            counters(e);
            vec![one(e, case.word(0), 1, 0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// A float vector of six with room for none more (0), two more (1), or a constructed one with no
/// block (2).
fn vector_kind(e: &mut Engine, kind: u32) -> u32 {
    match kind {
        0 => new_matrix(e, 2, 3, 0, 2, 0),
        1 => {
            let m = new_matrix(e, 2, 3, 2, 2, 0);
            let last = e.mem.u32(m + 0x10);
            e.mem.set_u32(m + 0x10, last - 8);
            m
        }
        _ => {
            let m = e.mem.alloc(0x20);
            e.call(MATRIX_CONSTRUCT, &args![m]);
            m
        }
    }
}

/// A float in a block of its own.
fn float_cell(e: &mut Engine, bits: u32) -> u32 {
    let cell = e.mem.alloc(4);
    e.mem.set_u32(cell, bits);
    cell
}

#[test]
fn facegen_matrix_push_back() {
    Diff::new(entry!(0x0065_78e0, matrix::push_back(Ptr<_>, Ptr<_>)))
        .goes_by_address(BATCH_NATIVES)
        .face()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0x3fc0_0000, 0x7f80_0001, 0x8000_0000]),
        ])
        .setup(|e, case: &Case| {
            counters(e);
            let vector = vector_kind(e, case.word(0));
            vec![vector, float_cell(e, case.word(1))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_matrix_insert() {
    Diff::new(entry!(
        0x0065_7c50,
        matrix::insert(Ptr<_>, Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        // Before the first, the third, at the end.
        Input::Of(&[0, 2, 6]),
    ])
    .setup(|e, case: &Case| {
        counters(e);
        let vector = vector_kind(e, case.word(0));
        let index = if case.word(0) == 2 { 0 } else { case.word(1) };
        let place = iterator_at(e, vector, index);
        let result = e.mem.alloc(8);
        let value = float_cell(e, 0x4120_0000);
        vec![
            vector,
            result,
            e.mem.u32(place),
            e.mem.u32(place + 4),
            value,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_matrix_iterator_distance() {
    Diff::new(entry!(
        0x0065_80b0,
        matrix::iterator_distance(Ptr<_>, Ptr<_>) -> i32
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[
        Input::Of(&[0, 2, 5]),
        Input::Of(&[0, 4]),
        // The same vector; another (not compatible); this one with no container.
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| {
        counters(e);
        let a = new_matrix(e, 2, 3, 0, 1, 0);
        let b = if case.word(2) == 1 {
            new_matrix(e, 2, 3, 0, 2, 0)
        } else {
            a
        };
        let this = iterator_at(e, a, case.word(0));
        let other = iterator_at(e, b, case.word(1));
        if case.word(2) == 2 {
            e.mem.set_u32(this, 0);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

/// Pairs of shapes for the comparisons and the element-wise operations: (a's rows and columns,
/// b's rows and columns).
const PAIRS: [(u32, u32, u32, u32); 6] = [
    (2, 3, 2, 3),
    (1, 1, 1, 1),
    (2, 3, 3, 2), // the same count, other sizes: the assert
    (0, 3, 0, 3),
    (2, 0, 2, 0),
    (2, 3, 2, 2), // b shorter
];

/// The pair `PAIRS[pair]`, b with seed `k` (a's is 1).
fn pair(e: &mut Engine, pair: u32, k: u32, pattern: u32) -> (u32, u32) {
    let (ar, ac, br, bc) = PAIRS[pair as usize];
    let a = new_matrix(e, ar, ac, 0, 1, pattern);
    let b = new_matrix(e, br, bc, 0, k, pattern);
    (a, b)
}

#[test]
fn facegen_matrix_equal() {
    Diff::new(entry!(0x0065_8160, matrix::equals(Ptr<_>, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .face()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            // The same floats, or others.
            Input::Of(&[1, 2]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case: &Case| {
            counters(e);
            let (a, b) = pair(e, case.word(0), case.word(1), case.word(2));
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_matrix_differ() {
    Diff::new(entry!(0x0065_7880, matrix::differs(Ptr<_>, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .face()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 5]), Input::Of(&[1, 2])])
        .setup(|e, case: &Case| {
            counters(e);
            let (a, b) = pair(e, case.word(0), case.word(1), 0);
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_matrix_assign() {
    Diff::new(entry!(
        0x0065_81e0,
        matrix::assign(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        // A 1 by 1 matrix, a 3 by 3 one, or the source itself.
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        counters(e);
        let source = one(e, case.word(0), 3, case.word(2));
        let this = match case.word(1) {
            0 => new_matrix(e, 1, 1, 0, 4, 0),
            1 => new_matrix(e, 3, 3, 0, 4, 0),
            _ => source,
        };
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_matrix_times() {
    Diff::new(entry!(
        0x0065_8260,
        matrix::times(Ptr<_>, Ptr<_>, f32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        // The result in a block of its own, or over this matrix.
        Input::Of(&[0, 1]),
        Input::F32,
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        counters(e);
        let this = one(e, case.word(0), 5, case.word(3));
        let result = if case.word(1) == 0 {
            e.mem.alloc(0x20)
        } else {
            this
        };
        vec![this, result, case.f32(2).to_bits()]
    })
    // Every float on the first shape and every shape, result and pattern on 1.0 (31 cases), and
    // some mixed; the floats elementwise do not depend on the shape.
    .max_cases(48)
    .float_sweep(32)
    .run()
    .assert_same();
}

#[test]
fn facegen_matrix_add() {
    Diff::new(entry!(0x0065_8500, matrix::add(Ptr<_>, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .face()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            // The result in a block of its own, over a, over b.
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case: &Case| {
            counters(e);
            let (a, b) = pair(e, case.word(0), 2, case.word(2));
            let result = match case.word(1) {
                0 => e.mem.alloc(0x20),
                1 => a,
                _ => b,
            };
            vec![a, result, b]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_matrix_scale_assign() {
    Diff::new(entry!(
        0x0065_8650,
        matrix::scale_assign(Ptr<_>, f32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::F32, Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        counters(e);
        vec![one(e, case.word(0), 6, case.word(2)), case.f32(1).to_bits()]
    })
    // Every float on the first shape and every shape and pattern on 1.0, and some mixed.
    .max_cases(40)
    .float_sweep(32)
    .run()
    .assert_same();
}

#[test]
fn facegen_matrix_copy_construct() {
    Diff::new(entry!(
        0x0065_8f30,
        matrix::copy_construct(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        counters(e);
        let source = one(e, case.word(0), 7, case.word(1));
        vec![e.mem.alloc(0x20), source]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_matrix_construct() {
    Diff::new(entry!(
        0x0065_9000,
        matrix::construct(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 2, 5])])
    .setup(|e, case: &Case| {
        counters(e);
        vec![e.mem.alloc(0x20), case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The element destructor `00659140` runs (`006a68b0`) and `operator delete` (`00401030`) as
/// doubles that count and keep their word (they belong to other families).
fn destroy_doubles(e: &mut Engine) {
    e.map(0x0300_1000, 0x1000);
    for (addr, at) in [(0x006a_68b0u32, 0x0300_1000u32), (0x0040_1030, 0x0300_1008)] {
        e.register_double(addr, move |e, a| {
            let n = e.mem.u32(at);
            e.mem.set_u32(at, n + 1);
            e.mem.set_u32(at + 4, a[0]);
            Ret::default()
        });
    }
}

#[test]
fn facegen_matrix_delete_element() {
    Diff::new(entry!(
        0x0065_9080,
        matrix::delete_element(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[Input::Flag])
    .setup(|e, case: &Case| {
        counters(e);
        destroy_doubles(e);
        let element = if case.word(0) == 1 {
            e.mem.alloc(0x10)
        } else {
            0
        };
        vec![0x0300_1800, element]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_matrix_scalar_deleting_destruct() {
    Diff::new(entry!(
        0x0065_9140,
        matrix::scalar_deleting_destruct(Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        counters(e);
        destroy_doubles(e);
        vec![e.mem.alloc(0x10), case.word(0)]
    })
    .run()
    .assert_same();
}

/// An iterator over a 2 by 3 matrix's floats at the first, the third, the last, the end (a failed
/// check), or with no container (a failed check that reads the null proxy's container: page 0 is
/// mapped for it).
fn stepped_iterator(e: &mut Engine, at: u32) -> u32 {
    let m = new_matrix(e, 2, 3, 0, 1, 0);
    let iterator = iterator_at(e, m, at.min(6));
    if at == 7 {
        e.map(0, 0x1000);
        e.mem.set_u32(iterator, 0);
    }
    iterator
}

/// Where [`stepped_iterator`] starts.
const STEPS: &[u32] = &[0, 2, 5, 6, 7];

#[test]
fn facegen_matrix_post_increment() {
    Diff::new(entry!(
        0x0065_90c0,
        matrix::post_increment(Ptr<_>, Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[Input::Of(STEPS)])
    .setup(|e, case: &Case| {
        counters(e);
        let iterator = stepped_iterator(e, case.word(0));
        vec![iterator, e.mem.alloc(8), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_matrix_post_increment_direct() {
    Diff::new(entry!(
        0x0065_9100,
        matrix::post_increment_direct(Ptr<_>, Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[Input::Of(STEPS)])
    .setup(|e, case: &Case| {
        counters(e);
        let iterator = stepped_iterator(e, case.word(0));
        vec![iterator, e.mem.alloc(8), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_matrix_pre_increment_returning() {
    Diff::new(entry!(
        0x0065_9170,
        matrix::pre_increment_returning(Ptr<_>) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[Input::Of(STEPS)])
    .setup(|e, case: &Case| {
        counters(e);
        vec![stepped_iterator(e, case.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_matrix_pre_increment() {
    Diff::new(entry!(0x0065_9190, matrix::pre_increment(Ptr<_>) -> Ptr<_>))
        .goes_by_address(BATCH_NATIVES)
        .face()
        .inputs(&[Input::Of(STEPS)])
        .setup(|e, case: &Case| {
            counters(e);
            vec![stepped_iterator(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_matrix_square() {
    Diff::new(entry!(0x0065_91f0, matrix::square(f32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .face()
        .inputs(&[Input::F32])
        .float_sweep(64)
        .run()
        .assert_same();
}

#[test]
fn facegen_matrix_divide() {
    Diff::new(entry!(0x00aa_dda0, matrix::divide(Ptr<_>, u32, f32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .face()
        .inputs(&[Input::Of(&[0, 1, 3]), Input::F32])
        .setup(|e, case: &Case| {
            counters(e);
            let this = one(e, case.word(0), 8, 0);
            vec![this, e.mem.alloc(0x20), case.f32(1).to_bits()]
        })
        // Every float on the first shape and every shape on 1.0, and some mixed.
        .max_cases(36)
        .float_sweep(32)
        .run()
        .assert_same();
}

#[test]
fn facegen_matrix_subtract() {
    Diff::new(entry!(
        0x00aa_ed70,
        matrix::subtract(Ptr<_>, u32, Ptr<_>) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        // The result in a block of its own, over a, over b.
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        counters(e);
        let (a, b) = pair(e, case.word(0), 2, case.word(2));
        let result = match case.word(1) {
            0 => e.mem.alloc(0x20),
            1 => a,
            _ => b,
        };
        vec![a, result, b]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_matrix_subtract_assign() {
    Diff::new(entry!(
        0x00aa_ef90,
        matrix::subtract_assign(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 5]), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        counters(e);
        let (a, b) = pair(e, case.word(0), 2, case.word(1));
        vec![a, b]
    })
    .run()
    .assert_same();
}

/// `operator[]` (`0060b370`), which the block and the stack compute in place: left out of the
/// translation's calls with what it calls (the checked first float, the row view).
const ROW_VIEW: [u32; 1] = [0x0060_b370];

/// The blocks of a 4 by 3 matrix: (first row, first column, rows, columns).
const BLOCKS: [(u32, u32, u32, u32); 7] = [
    (0, 0, 4, 3),
    (1, 1, 2, 2),
    (0, 2, 3, 1),
    (3, 0, 1, 3),
    (0, 0, 0, 2), // no rows: nothing copied
    (2, 1, 0, 0),
    (3, 2, 1, 1), // the last float
];

#[test]
fn facegen_matrix_block() {
    Diff::new(entry!(
        0x00aa_f110,
        matrix::block(Ptr<_>, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .face()
    .ignore_calls(&ROW_VIEW)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        // As listed, or one row more (past the matrix for the blocks that end at its last row).
        Input::Flag,
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        counters(e);
        // Two rows more than the matrix says, so a block one row past it reads floats it has.
        let m = new_matrix(e, 4, 3, 6, 9, case.word(2));
        let (row, column, rows, columns) = BLOCKS[case.word(0) as usize];
        vec![
            m,
            e.mem.alloc(0x20),
            row,
            column,
            rows + case.word(1),
            columns,
        ]
    })
    .run()
    .assert_same();
}

/// The stacks: (top's rows and columns, bottom's rows and columns).
const STACKS: [(u32, u32, u32, u32); 7] = [
    (0, 0, 0, 0), // both empty
    (0, 2, 3, 2), // top empty: a copy of the bottom
    (2, 1, 0, 0), // bottom empty: a copy of the top
    (2, 1, 3, 1),
    (2, 2, 1, 2),
    (1, 3, 2, 3),
    (2, 2, 1, 1), // the columns differ: the assert
];

#[test]
fn facegen_matrix_stack() {
    Diff::new(entry!(0x00aa_f330, matrix::stack(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .face()
        .ignore_calls(&ROW_VIEW)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            counters(e);
            let (tr, tc, br, bc) = STACKS[case.word(0) as usize];
            let top = new_matrix(e, tr, tc, 0, 10, case.word(1));
            let bottom = new_matrix(e, br, bc, 0, 11, case.word(1));
            vec![e.mem.alloc(0x20), top, bottom]
        })
        .run()
        .assert_same();
}
