//! The differential test of the FaceGen controls (`engine_typed::facegen::controls`, fgG) against
//! their translations, with the face family on, so each function's callees in it run as they do in
//! play.
//!
//! The group set (`FanGenCtlsGrpC`) is built whole: every distribution, linear control, race offset
//! and basis matrix a real `FR2MatrixVTC<float>` (its constructor `00449610` and resize `0060b340`)
//! of the sizes 3 and 2, the inverse norms, offsets and `invAttCov` ordinary floats; the tables of
//! 2x2 matrices hold `n` by 1 matrices, with a third row for the indices past 1 the asserts let
//! through. Indices past their bounds and groups past 4 run where they still land on matrices; a
//! group past 4 runs on an unloaded set. The binary file is a double whose `read` fills
//! deterministic floats and fails at a chosen read; `rand` is a seeded double, so the normal draws
//! run as the game's; `fr2Assert` runs as the game's and is counted through its print
//! (`005b5e40`).
//!
//! The translations reach every element through `operator[]` (`0060b370`) and the product's
//! getters; the typed functions compute those addresses in place, so the functions that reach the
//! matrix product leave the five getters out of the call comparison, and the random neighbours
//! leave out `operator[]`. Every other call, the heap and every byte of memory beside the stack
//! compare, under both control words.
//!
//! The linear control vector's functions run on real vectors of 0x3C-byte controls (a matrix and a
//! short label), allocated by the game's allocation (`00658c10`), with their container proxy:
//! growing past the capacity and within it, from the front, the middle and the end, shrinking,
//! erasing, the iterator's steps (a null proxy, past either end) and the copies and fills.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::facegen::{self, controls};

/// `FR2MatrixVTC<float>`'s constructor and resize (`thiscall`: rows, columns).
const MATRIX_CONSTRUCT: u32 = 0x0044_9610;
const MATRIX_RESIZE: u32 = 0x0060_b340;
/// The linear controls' allocation (`cdecl`: the count).
const CONTROL_ALLOCATE: u32 = 0x0065_8c10;
/// The product's per-element callees the typed functions do not call (`operator[]`, the row's
/// element, the checked element, the vector's size, the row view).
const IGNORED: [u32; 5] = [
    0x0060_b370,
    0x0062_9ab0,
    0x0065_78b0,
    0x0066_2820,
    0x004b_0680,
];
/// `operator[]` alone.
const ROW_VIEW: [u32; 1] = [0x0060_b370];

/// The test's words: `_invalid_parameter_noinfo` and `fr2Assert`'s print counts, the `rand`
/// state, and the file double's read count, the read that fails and its floats' pattern.
const INVALID: u32 = 0x0300_0000;
const ASSERTS: u32 = 0x0300_0004;
const SEED: u32 = 0x0300_0010;
const READS: u32 = 0x0300_0020;
const FAIL_AT: u32 = 0x0300_0024;
const FILE_PATTERN: u32 = 0x0300_0028;
/// The binary file (its vtable and the address its `read` slot names).
const FILE: u32 = 0x0300_0100;
const FILE_VTABLE: u32 = 0x0300_0200;
const FILE_READ: u32 = 0x0300_0f00;
/// The C runtime's thread data and the FLS getter `TlsGetValue` hands back, which answers it.
const THREAD_DATA: u32 = 0x0300_1000;
const FLS_GETTER: u32 = 0x0300_0f10;

/// The two control sizes `n[0][0]` and `n[1][0]`.
const SIZES: [u32; 2] = [3, 2];
/// The group set's size.
const SET_SIZE: u32 = 0x106c;

/// A float for element `i` of matrix `k`: ordinary values, and with pattern 1 signed zeros, a NaN
/// and a subnormal among them.
fn value(i: u32, k: u32, pattern: u32) -> u32 {
    let n = i
        .wrapping_mul(2_654_435_761)
        .wrapping_add(k.wrapping_mul(97))
        .wrapping_add(pattern * 13);
    match n % 17 {
        0 if pattern == 1 => 0x8000_0000,
        1 if pattern == 1 => 0,
        2 if pattern == 1 => 0x7fc0_0000,
        3 if pattern == 1 => 0x0000_0001,
        _ => ((n % 2001) as f32 / 211.0 - 4.5).to_bits(),
    }
}

/// A `rows` by `columns` matrix at `at` (0x20 bytes), filled with `pattern`'s values for seed `k`.
fn matrix_at(e: &mut Engine, at: u32, rows: u32, columns: u32, k: u32, pattern: u32) {
    e.call(MATRIX_CONSTRUCT, &args![at]);
    let count = rows * columns;
    if count > 0 {
        e.call(MATRIX_RESIZE, &args![at, 1u32, count]);
        let data = e.mem.u32(at + 0xc);
        for i in 0..count {
            e.mem.set_u32(data + 4 * i, value(i, k, pattern));
        }
    }
    e.mem.set_u32(at + 0x18, rows);
    e.mem.set_u32(at + 0x1c, columns);
}

/// The file double's `read(buffer, size, count)`: counts the reads, fails the one at [`FAIL_AT`]
/// (none for 0), and otherwise fills `count` floats (with pattern 1 the first two reads are zeros:
/// a control of norm 0).
fn file_read(e: &mut Engine, a: &[u32]) -> Ret {
    let n = e.mem.u32(READS) + 1;
    e.mem.set_u32(READS, n);
    if n == e.mem.u32(FAIL_AT) {
        return Ret::default();
    }
    let zeros = e.mem.u32(FILE_PATTERN) == 1 && n <= 2;
    for i in 0..a[3] {
        let bits = if zeros { 0 } else { value(i, n, 0) };
        e.mem.set_u32(a[1] + 4 * i, bits);
    }
    Ret {
        eax: 1,
        ..Ret::default()
    }
}

/// The world every test needs: the counters, the constants the functions and the normal draw read,
/// a seeded `rand` and the binary file.
fn world(e: &mut Engine, seed: u32) {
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
    for (at, len) in [
        (0x0101_0000, 0x2_0000),
        (0x0103_1000, 0x1000),
        (0x0106_d000, 0x1000),
        (0x0107_7000, 0x1000),
        (0x010f_2000, 0x1000),
        (0x011c_1000, 0x1000),
        (0x011f_6000, 0x1000),
        (THREAD_DATA, 0x1000),
    ] {
        e.map(at, len);
    }
    // The C runtime's math (the normal draw's `log`, the square root) on the main thread's control
    // word loads the exe's `0x027f` (`010f2a98`) for its body; its error path sets `errno` in the
    // thread data, which `__getptd_noexit` finds through the FLS getter in the TLS slot
    // (`TlsGetValue`; the indices at `011c1cbc` and beside it), keeping the last error
    // (`GetLastError`, `SetLastError`).
    e.mem.set_u16(0x010f_2a98, 0x027f);
    e.register(0x00fd_f094, |_, _| Ret::default());
    e.register(0x00fd_f1dc, |_, _| Ret::default());
    e.register(0x00fd_f044, |_, _| Ret {
        eax: FLS_GETTER,
        ..Ret::default()
    });
    e.register_double(FLS_GETTER, |_, _| Ret {
        eax: THREAD_DATA,
        ..Ret::default()
    });
    for (at, v) in [
        (0x0101_e788, 0.001),
        (0x0101_6408, 0.01),
        (0x0101_2060, 0.0),
        (0x0101_2070, 1.0),
        (0x0101_1590, 2.0),
        (0x0101_6ff0, 1.5),
        (0x0103_1140, 32768.0),
        (0x0101_a6b0, -1.0),
        (0x0106_d4c8, -2.0),
    ] {
        e.mem.set_f64(at, v);
    }
    for (at, v) in [
        (0x0101_e580, 15.0f32),
        (0x0107_7848, -4.0),
        (0x0102_243c, 65.0),
        (0x0101_e570, 4.0),
        (0x0101_3ea4, 0.01),
        (0x0101_2054, -1.0),
        (0x0101_62c0, 2.0),
    ] {
        e.mem.set_f32(at, v);
    }
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    e.mem.set_u8(0x011f_6c78, 1);
    e.mem.set_u32(SEED, seed);
    e.register(0x00ec_adb8, |e, _| {
        let state = e
            .mem
            .u32(SEED)
            .wrapping_mul(214_013)
            .wrapping_add(2_531_011);
        e.mem.set_u32(SEED, state);
        Ret {
            eax: (state >> 16) & 0x7fff,
            ..Ret::default()
        }
    });
    e.mem.set_u32(FILE, FILE_VTABLE);
    e.mem.set_u32(FILE_VTABLE + 0x10, FILE_READ);
    e.register(FILE_READ, file_read);
}

/// The group set, every matrix of it real, its `initialized` byte `loaded`.
fn group_set(e: &mut Engine, loaded: bool, pattern: u32) -> u32 {
    let set = e.mem.alloc(SET_SIZE);
    e.mem.set_u8(set, u8::from(loaded));
    let mut k = 0u32;
    let mut matrix = |e: &mut Engine, at: u32, rows: u32, columns: u32| {
        matrix_at(e, at, rows, columns, k, pattern);
        k += 1;
    };
    let total = SIZES[0] + SIZES[1];
    for g in 0..5u32 {
        let distribution = set + 4 + g * 0xa0;
        matrix(e, distribution, SIZES[0], 1);
        matrix(e, distribution + 0x20, SIZES[1], 1);
        matrix(e, distribution + 0x40, total, total);
        matrix(e, distribution + 0x60, SIZES[0], SIZES[0]);
        matrix(e, distribution + 0x80, SIZES[1], SIZES[1]);
        for i in 0..2u32 {
            for j in 0..2u32 {
                let control = set + 0x324 + g * 0xa0 + i * 0x50 + j * 0x28;
                matrix(e, control, 1, SIZES[j as usize]);
                e.mem.set_u32(control + 0x20, value(i, 200 + g * 4 + j, 0));
                e.mem.set_u32(control + 0x24, value(j, 300 + g * 4 + i, 0));
            }
            for index in 0..2u32 {
                let basis = set + 0xd4c + g * 0x80 + i * 0x40 + index * 0x20;
                matrix(e, basis, 1, SIZES[i as usize]);
            }
        }
        for other in 0..5u32 {
            let offset = set + 0x644 + g * 0x168 + other * 0x48;
            matrix(e, offset, 1, SIZES[0]);
            matrix(e, offset + 0x20, 1, SIZES[1]);
            e.mem.set_u32(offset + 0x40, value(other, 400 + g, 0));
            e.mem.set_u32(offset + 0x44, value(other, 500 + g, 0));
        }
        for w in 0..8u32 {
            e.mem
                .set_u32(set + 0xfcc + g * 0x20 + w * 4, value(w, 600 + g, 0));
        }
    }
    set
}

/// A table of 2x2 matrices (0x40 bytes a row) with a third row for indices past 1: `[k][0]` and
/// `[k][1]` are `n[k]` by 1, the third row's 3 by 1.
fn table(e: &mut Engine, seed: u32, pattern: u32) -> u32 {
    let table = e.mem.alloc(0xc0);
    for row in 0..3u32 {
        let rows = if row < 2 { SIZES[row as usize] } else { 3 };
        for column in 0..2u32 {
            let at = table + row * 0x40 + column * 0x20;
            matrix_at(e, at, rows, 1, seed + row * 2 + column, pattern);
        }
    }
    table
}

/// A table of four constructed matrices with no floats.
fn empty_table(e: &mut Engine) -> u32 {
    let table = e.mem.alloc(0x80);
    for k in 0..4u32 {
        e.call(MATRIX_CONSTRUCT, &args![table + 0x20 * k]);
    }
    table
}

/// The comparison with the face family on.
trait Face {
    fn face(self) -> Diff;
    /// With the product's getters left out (see the module's words).
    fn face_products(self) -> Diff;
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
            .max_calls(400_000)
    }
    fn face_products(self) -> Diff {
        self.face().ignore_calls(&IGNORED)
    }
}

/// `f32` bits the cases pick.
const TEN: u32 = 0x4120_0000;
const THIRTY: u32 = 0x41f0_0000;
const SEVENTY: u32 = 0x428c_0000;
const MINUS_FIVE: u32 = 0xc0a0_0000;
const HALF: u32 = 0x3f00_0000;
const NAN: u32 = 0x7fc0_0000;

/// (the read that fails, the file's pattern, the sizes) for a read: a whole read; one at sizes 1
/// and 2 (the matrices resized down, else 3 and 2) whose first control has norm 0 (pattern 1:
/// the inverse of 0, then the basis' assert); and the second read (a control's offset), the first
/// race read and the first distribution read failing. A whole read is most of the test's time.
const READ_CASES: [(u32, u32, u32); 5] = [(0, 0, 0), (0, 1, 1), (2, 0, 0), (41, 0, 0), (101, 0, 0)];

#[test]
fn facegen_controls_read_from_file() {
    Diff::new(entry!(
        0x00aa_af10,
        controls::read_from_file(Ptr<_>, Ptr<_>, u32) -> bool
    ))
    .face_products()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let (fail_at, pattern, smaller) = READ_CASES[case.word(0) as usize];
        e.mem.set_u32(FAIL_AT, fail_at);
        e.mem.set_u32(FILE_PATTERN, pattern);
        let set = group_set(e, false, 0);
        let sizes = e.mem.alloc(0x10);
        let first = if smaller == 0 { SIZES[0] } else { 1 };
        for (i, n) in [first, 9, SIZES[1], 9].into_iter().enumerate() {
            e.mem.set_u32(sizes + 4 * i as u32, n);
        }
        vec![set, FILE, sizes]
    })
    .run()
    .assert_same();
}

/// (group, first, second, loaded) for a control: in bounds, an index past 1 (landing on the next
/// group's controls), a group past 4 on an unloaded set, an unloaded set.
const CONTROL_CASES: [(u32, u32, u32, u32); 8] = [
    (0, 0, 0, 1),
    (0, 1, 1, 1),
    (1, 0, 1, 1),
    (4, 1, 0, 1),
    (2, 2, 0, 1),
    (1, 1, 2, 1),
    (5, 0, 0, 0),
    (3, 1, 1, 0),
];

#[test]
fn facegen_controls_control_value() {
    Diff::new(entry!(
        0x00aa_bdb0,
        controls::control_value(Ptr<_>, i32, i32, i32, u32) -> f32
    ))
    .face_products()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let (group, first, second, loaded) = CONTROL_CASES[case.word(0) as usize];
        let set = group_set(e, loaded == 1, case.word(1));
        let table = table(e, 20, case.word(1));
        vec![set, group, first, second, table]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_set_control() {
    Diff::new(entry!(
        0x00aa_bf30,
        controls::set_control(Ptr<_>, i32, i32, i32, f32, u32)
    ))
    .face_products()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        // Between the bounds, below the lower ones, above the upper ones, below -4, a NaN.
        Input::Of(&[THIRTY, TEN, SEVENTY, MINUS_FIVE, HALF, NAN]),
    ])
    // Each control at the first value, each value on the first control.
    .max_cases(13)
    .setup(|e, case: &Case| {
        world(e, 1);
        let (group, first, second, loaded) = CONTROL_CASES[case.word(0) as usize];
        let set = group_set(e, loaded == 1, 0);
        let table = table(e, 20, 0);
        vec![set, group, first, second, case.word(1), table]
    })
    .run()
    .assert_same();
}

/// (group, column, loaded) for a column.
const COLUMN_CASES: [(u32, u32, u32); 6] = [
    (0, 0, 1),
    (0, 1, 1),
    (4, 1, 1),
    (1, 2, 1),
    (5, 0, 0),
    (2, 0, 0),
];

/// Pairs of wanted values: in bounds, below them, above them, a NaN.
const VALUE_PAIRS: [(u32, u32); 4] = [
    (0x41a0_0000, 0),
    (TEN, MINUS_FIVE),
    (SEVENTY, 0x40a0_0000),
    (NAN, 0x3f80_0000),
];

#[test]
fn facegen_controls_set_column() {
    Diff::new(entry!(
        0x00aa_c170,
        controls::set_column(Ptr<_>, i32, i32, u32, u32)
    ))
    .face_products()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let (group, second, loaded) = COLUMN_CASES[case.word(0) as usize];
        let set = group_set(e, loaded == 1, 0);
        let table = table(e, 20, 0);
        let (a, b) = VALUE_PAIRS[case.word(1) as usize];
        let values = e.mem.alloc(8);
        e.mem.set_u32(values, a);
        e.mem.set_u32(values + 4, b);
        vec![set, group, second, values, table]
    })
    .run()
    .assert_same();
}

/// (group, first, second, loaded) for a value read back from a table: both kinds of `second` for
/// both `first`, a `second` past 1 (the assert, then 0.0), unloaded sets.
const TABLE_CASES: [(u32, u32, u32, u32); 8] = [
    (0, 0, 0, 1),
    (0, 1, 0, 1),
    (0, 0, 1, 1),
    (4, 1, 1, 1),
    (3, 1, 0, 1),
    (1, 0, 2, 1),
    (5, 0, 0, 0),
    (0, 0, 0, 0),
];

#[test]
fn facegen_controls_table_value() {
    Diff::new(entry!(
        0x00aa_c3f0,
        controls::table_value(Ptr<_>, i32, i32, i32, u32) -> f32
    ))
    .face_products()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let (group, first, second, loaded) = TABLE_CASES[case.word(0) as usize];
        let set = group_set(e, loaded == 1, case.word(1));
        let table = table(e, 30, case.word(1));
        vec![set, group, first, second, table]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_set_table_value() {
    Diff::new(entry!(
        0x00aa_c820,
        controls::set_table_value(Ptr<_>, i32, i32, i32, f32, u32)
    ))
    .face_products()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        // Ordinary (0.5, then 3), below 0.01, a NaN.
        Input::Of(&[HALF, 0x3ba3_d70a, 0x4040_0000, NAN]),
    ])
    // Each read-back case at the first value, each value on the first case.
    .max_cases(11)
    .setup(|e, case: &Case| {
        world(e, 1);
        let (group, first, second, loaded) = TABLE_CASES[case.word(0) as usize];
        let set = group_set(e, loaded == 1, 0);
        let table = table(e, 30, 0);
        vec![set, group, first, second, case.word(1), table]
    })
    .run()
    .assert_same();
}

/// (group, other, loaded) for a race offset: in bounds, equal groups, another past 4 (landing on
/// the next group's), a group past 4 on an unloaded set, an unloaded set.
const RACE_CASES: [(u32, u32, u32); 6] = [
    (0, 1, 1),
    (4, 3, 1),
    (2, 2, 1),
    (1, 5, 1),
    (5, 0, 0),
    (3, 0, 0),
];

#[test]
fn facegen_controls_race_value() {
    Diff::new(entry!(
        0x00aa_cdb0,
        controls::race_value(Ptr<_>, i32, i32, u32) -> f32
    ))
    .face_products()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let (group, other, loaded) = RACE_CASES[case.word(0) as usize];
        let set = group_set(e, loaded == 1, case.word(1));
        let table = table(e, 40, case.word(1));
        vec![set, group, other, table]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_set_race_value() {
    Diff::new(entry!(
        0x00aa_cf40,
        controls::set_race_value(Ptr<_>, i32, i32, f32, u32)
    ))
    .face_products()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 0x4020_0000, 0xc47a_0000, NAN]),
    ])
    .setup(|e, case: &Case| {
        world(e, 1);
        let (group, other, loaded) = RACE_CASES[case.word(0) as usize];
        let set = group_set(e, loaded == 1, 0);
        let table = table(e, 40, 0);
        vec![set, group, other, case.word(1), table]
    })
    .run()
    .assert_same();
}

/// (group, loaded) for the functions of a whole group.
const GROUP_CASES: [(u32, u32); 5] = [(0, 1), (3, 1), (4, 1), (5, 0), (1, 0)];

#[test]
fn facegen_controls_randomize() {
    Diff::new(entry!(0x00aa_d140, controls::randomize(Ptr<_>, i32, u32)))
        .face_products()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[1, 77])])
        .setup(|e, case: &Case| {
            world(e, case.word(1));
            let (group, loaded) = GROUP_CASES[case.word(0) as usize];
            let set = group_set(e, loaded == 1, 0);
            let table = table(e, 50, 0);
            vec![set, group, table]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_controls_jitter() {
    Diff::new(entry!(0x00aa_d500, controls::jitter(Ptr<_>, f32, u32, u32)))
        .face()
        .ignore_calls(&ROW_VIEW)
        .inputs(&[
            Input::Of(&[0, HALF, 0xc000_0000, NAN]),
            // The destination's matrices empty, or of other shapes.
            Input::Flag,
            Input::Of(&[1, 77]),
        ])
        .setup(|e, case: &Case| {
            world(e, case.word(2));
            let source = table(e, 60, 0);
            let destination = if case.word(1) == 0 {
                empty_table(e)
            } else {
                table(e, 70, 1)
            };
            vec![0, case.word(0), source, destination]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_controls_jitter_first_column() {
    Diff::new(entry!(
        0x00aa_d6b0,
        controls::jitter_first_column(Ptr<_>, f32, u32, u32)
    ))
    .face()
    .ignore_calls(&ROW_VIEW)
    .inputs(&[
        Input::Of(&[0, HALF, 0xc000_0000, NAN]),
        Input::Flag,
        Input::Of(&[1, 77]),
    ])
    .setup(|e, case: &Case| {
        world(e, case.word(2));
        let source = table(e, 60, 0);
        let destination = if case.word(1) == 0 {
            empty_table(e)
        } else {
            table(e, 70, 1)
        };
        vec![0, case.word(0), source, destination]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_reflect() {
    Diff::new(entry!(0x00aa_d890, controls::reflect(Ptr<_>, i32, u32)))
        .face()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            world(e, 1);
            let (group, loaded) = GROUP_CASES[case.word(0) as usize];
            let set = group_set(e, loaded == 1, case.word(1));
            let table = table(e, 80, case.word(1));
            vec![set, group, table]
        })
        .run()
        .assert_same();
}

/// (first, second, weight, loaded) for a tween: each weight (below 0, between, above 1, a NaN) on
/// a loaded set, the indices each way round, and an unloaded set.
const TWEEN_CASES: [(u32, u32, u32, u32); 6] = [
    (0, 0, 0xbf00_0000, 1),
    (0, 1, 0x3e80_0000, 1),
    (1, 0, 0x3fc0_0000, 1),
    (1, 1, NAN, 1),
    (1, 0, 0x3e80_0000, 1),
    (0, 1, 0x3e80_0000, 0),
];

#[test]
fn facegen_controls_tween() {
    Diff::new(entry!(
        0x00aa_dac0,
        controls::tween(Ptr<_>, i32, i32, f32, u32, u32, u32)
    ))
    .face_products()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let (first, second, weight, loaded) = TWEEN_CASES[case.word(0) as usize];
        let set = group_set(e, loaded == 1, 0);
        let a = table(e, 90, 0);
        let b = table(e, 100, 0);
        let out = table(e, 110, 0);
        vec![set, first, second, weight, a, b, out]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_inverse_2x2() {
    Diff::new(entry!(
        0x00aa_dd20,
        controls::inverse_2x2(u32, u32) -> u32
    ))
    .face()
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        // The result in a block of its own, or over the matrix.
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        world(e, 1);
        let m = e.mem.alloc(0x10);
        for i in 0..4 {
            e.mem.set_u32(m + 4 * i as u32, case.f32(i).to_bits());
        }
        let result = if case.word(4) == 0 {
            e.mem.alloc(0x10)
        } else {
            m
        };
        vec![result, m]
    })
    .max_cases(256)
    .float_sweep(64)
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_times_vector_2x2() {
    Diff::new(entry!(
        0x00aa_f2b0,
        controls::times_vector_2x2(u32, u32, u32) -> u32
    ))
    .face()
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        // The result in a block of its own, over the vector, over the matrix.
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| {
        world(e, 1);
        let m = e.mem.alloc(0x10);
        for i in 0..4 {
            e.mem.set_u32(m + 4 * i as u32, case.f32(i).to_bits());
        }
        let v = e.mem.alloc(8);
        e.mem.set_u32(v, case.f32(4).to_bits());
        e.mem.set_u32(v + 4, case.f32(5).to_bits());
        let result = match case.word(6) {
            0 => e.mem.alloc(8),
            1 => v,
            _ => m,
        };
        vec![result, m, v]
    })
    .max_cases(256)
    .float_sweep(64)
    .run()
    .assert_same();
}

/// The controls' shapes and labels, by seed.
const CONTROL_SHAPES: [(u32, u32); 4] = [(1, 3), (2, 2), (0, 0), (3, 1)];
const LABELS: [&[u8]; 4] = [b"", b"nose", b"jaw width", b"fifteen chars!!"];

/// A linear control at `at`: a matrix of `CONTROL_SHAPES[k % 4]` and a short label (in the
/// string's own buffer).
fn control_at(e: &mut Engine, at: u32, k: u32) {
    let (rows, columns) = CONTROL_SHAPES[(k % 4) as usize];
    matrix_at(e, at, rows, columns, k, 0);
    let label = at + 0x20;
    let text = LABELS[((k + 1) % 4) as usize];
    e.mem.set_u32(label, 0);
    for (i, b) in (0u32..).zip(text) {
        e.mem.set_u8(label + 4 + i, *b);
    }
    let n = text.len() as u32;
    e.mem.set_u8(label + 4 + n, 0);
    e.mem.set_u32(label + 0x14, n);
    e.mem.set_u32(label + 0x18, 0xf);
}

/// A control in a block of its own.
fn new_control(e: &mut Engine, k: u32) -> u32 {
    let at = e.mem.alloc(0x3c);
    control_at(e, at, k);
    at
}

/// A vector of `count` controls with room for `room` more (no block for neither), its container
/// proxy (+0) naming it.
fn control_vector(e: &mut Engine, count: u32, room: u32, seed: u32) -> u32 {
    let vector = e.mem.alloc(0x18);
    let proxy = e.mem.alloc(8);
    e.mem.set_u32(proxy, vector);
    e.mem.set_u32(vector, proxy);
    if count + room > 0 {
        let block = e.call(CONTROL_ALLOCATE, &args![count + room]).u32();
        for i in 0..count {
            control_at(e, block + 0x3c * i, seed + i);
        }
        e.mem.set_u32(vector + 0xc, block);
        e.mem.set_u32(vector + 0x10, block + 0x3c * count);
        e.mem.set_u32(vector + 0x14, block + 0x3c * (count + room));
    }
    vector
}

/// The control at `index` of `vector`.
fn element(e: &Engine, vector: u32, index: u32) -> u32 {
    e.mem.u32(vector + 0xc) + 0x3c * index
}

/// The vectors: (controls, room): none, full, room for four.
const VECTORS: [(u32, u32); 3] = [(0, 0), (3, 0), (3, 4)];

#[test]
fn facegen_controls_resize() {
    Diff::new(entry!(0x00aa_dde0, controls::resize_to(Ptr<_>, u32)))
        .face()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 3, 5])])
        .setup(|e, case: &Case| {
            world(e, 1);
            let (count, room) = VECTORS[case.word(0) as usize];
            vec![control_vector(e, count, room, 1), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_controls_default_construct() {
    Diff::new(entry!(
        0x00aa_de20,
        controls::default_construct(Ptr<_>) -> Ptr<_>
    ))
    .face()
    .inputs(&[Input::Flag])
    .setup(|e, case: &Case| {
        world(e, 1);
        let at = e.mem.alloc(0x3c);
        if case.word(0) == 1 {
            for i in 0..0x3c {
                e.mem.set_u8(at + i, 0xcd);
            }
        }
        vec![at]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_resize_with() {
    Diff::new(entry!(
        0x00aa_df50,
        controls::resize_with(Ptr<_>, u32, controls::ControlWords)
    ))
    .face()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 3, 5]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        world(e, 1);
        let (count, room) = VECTORS[case.word(0) as usize];
        let vector = control_vector(e, count, room, 1);
        let value = new_control(e, 8 + case.word(2));
        let mut words = vec![vector, case.word(1)];
        words.extend((0..15).map(|i| e.mem.u32(value + 4 * i)));
        words
    })
    .run()
    .assert_same();
}

/// The erased ranges of a vector of five: empty, from the front, the middle, to the end, all, at
/// the end.
const ERASED: [(u32, u32); 6] = [(0, 0), (0, 2), (1, 3), (3, 5), (0, 5), (5, 5)];

#[test]
fn facegen_controls_erase() {
    Diff::new(entry!(
        0x00aa_e200,
        controls::erase(Ptr<_>, Ptr<_>, u32, u32, u32, u32) -> Ptr<_>
    ))
    .face()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let vector = control_vector(e, 5, 1, 1);
        let proxy = e.mem.u32(vector);
        let (first, last) = ERASED[case.word(0) as usize];
        vec![
            vector,
            e.mem.alloc(8),
            proxy,
            element(e, vector, first),
            proxy,
            element(e, vector, last),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_insert_n() {
    Diff::new(entry!(
        0x00aa_e3a0,
        controls::insert_copies(Ptr<_>, u32, u32, u32, u32)
    ))
    .face()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        // Where: the front, after the first, the end (no further than the end).
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 2, 5]),
    ])
    .setup(|e, case: &Case| {
        world(e, 1);
        let (count, room) = VECTORS[case.word(0) as usize];
        let vector = control_vector(e, count, room, 1);
        let at = element(e, vector, case.word(1).min(count));
        let value = new_control(e, 9);
        let proxy = e.mem.u32(vector);
        vec![vector, proxy, at, case.word(2), value]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_copy_construct() {
    Diff::new(entry!(
        0x00aa_ec10,
        controls::copy_construct(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .face()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let source = new_control(e, case.word(0));
        vec![e.mem.alloc(0x3c), source]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_advance() {
    Diff::new(entry!(
        0x00aa_ecb0,
        controls::advance(Ptr<_>, u32) -> Ptr<_>
    ))
    .face()
    .inputs(&[
        // From the first, the third, the end, or with a null proxy (page 0 mapped for its
        // container's words).
        Input::Of(&[0, 2, 4, 5]),
        Input::Of(&[0, 1, 2, 0xffff_ffff]),
    ])
    .setup(|e, case: &Case| {
        world(e, 1);
        let vector = control_vector(e, 4, 0, 1);
        let iterator = e.mem.alloc(8);
        let index = case.word(0);
        e.mem.set_u32(iterator, e.mem.u32(vector));
        e.mem
            .set_u32(iterator + 4, element(e, vector, index.min(4)));
        if index == 5 {
            e.map(0, 0x1000);
            e.mem.set_u32(iterator, 0);
        }
        vec![iterator, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_fill_assign() {
    Diff::new(entry!(0x00aa_f6f0, controls::fill_assign(u32, u32, u32)))
        .face()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            // A control of its own, or the vector's second (inside the ranges that are not empty).
            Input::Flag,
        ])
        .setup(|e, case: &Case| {
            world(e, 1);
            let vector = control_vector(e, 4, 0, 1);
            let (first, last) = [(0, 0), (0, 2), (1, 4)][case.word(0) as usize];
            let value = if case.word(1) == 0 {
                new_control(e, 10)
            } else {
                element(e, vector, 1)
            };
            vec![element(e, vector, first), element(e, vector, last), value]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_controls_copy_assign() {
    Diff::new(entry!(
        0x00aa_f750,
        controls::copy_assign(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .face()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 0xffff_ffff])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let vector = control_vector(e, 6, 0, 1);
        // (first, last, destination): down over the front, past the source, empty, the back half.
        let (first, last, to) = [(2, 5, 0), (0, 3, 3), (1, 1, 0), (3, 6, 0)][case.word(0) as usize];
        let tag = case.word(1);
        vec![
            element(e, vector, first),
            element(e, vector, last),
            element(e, vector, to),
            tag,
            tag,
            tag,
        ]
    })
    .run()
    .assert_same();
}

/// The source ranges of a vector of three for the uninitialized copies: all, one, none.
const COPIED: [(u32, u32); 3] = [(0, 3), (1, 2), (0, 0)];

#[test]
fn facegen_controls_uninitialized_copy() {
    Diff::new(entry!(
        0x00aa_f7e0,
        controls::uninitialized_copy(u32, u32, u32, u32) -> u32
    ))
    .face()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let vector = control_vector(e, 3, 0, 1);
        let (first, last) = COPIED[case.word(0) as usize];
        vec![
            element(e, vector, first),
            element(e, vector, last),
            e.mem.alloc(3 * 0x3c),
            vector + 8,
        ]
    })
    .run()
    .assert_same();
}

/// (first, last, the destination's end) for the backward copies of a vector of six: the front
/// half to the back, overlapping by two, empty, up by one.
const BACKWARD: [(u32, u32, u32); 4] = [(0, 3, 6), (1, 4, 6), (2, 2, 4), (0, 2, 3)];

#[test]
fn facegen_controls_move_backward() {
    Diff::new(entry!(
        0x00aa_f860,
        controls::move_backward(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .face()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 0x1ff])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let vector = control_vector(e, 6, 0, 1);
        let (first, last, end) = BACKWARD[case.word(0) as usize];
        vec![
            element(e, vector, first),
            element(e, vector, last),
            element(e, vector, end),
            case.word(1),
            0x5151_5151,
            0x5151_5151,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_fill_construct() {
    Diff::new(entry!(
        0x00aa_f8a0,
        controls::fill_construct(u32, u32, u32, u32, u32, u32)
    ))
    .face()
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        // A block, or a null destination (one control: the null slot skipped).
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        world(e, 1);
        let value = new_control(e, 11);
        let (destination, count) = if case.word(1) == 0 {
            (e.mem.alloc(3 * 0x3c), case.word(0))
        } else {
            (0, case.word(0).min(1))
        };
        vec![destination, count, value, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_copy_backward() {
    Diff::new(entry!(
        0x00aa_f9a0,
        controls::copy_backward(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .face()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let vector = control_vector(e, 6, 0, 1);
        let (first, last, end) = BACKWARD[case.word(0) as usize];
        vec![
            element(e, vector, first),
            element(e, vector, last),
            element(e, vector, end),
            0,
            0,
            0,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_uninitialized_copy_after() {
    Diff::new(entry!(
        0x00aa_fa30,
        controls::uninitialized_copy_after(u32, u32, u32, u32) -> u32
    ))
    .face()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let vector = control_vector(e, 3, 0, 1);
        let (first, last) = COPIED[case.word(0) as usize];
        vec![
            element(e, vector, first),
            element(e, vector, last),
            e.mem.alloc(3 * 0x3c),
            vector + 8,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_controls_uninitialized_copy_each() {
    Diff::new(entry!(
        0x00aa_fa80,
        controls::uninitialized_copy_each(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .face()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        world(e, 1);
        let vector = control_vector(e, 3, 0, 1);
        let (first, last) = COPIED[case.word(0) as usize];
        vec![
            element(e, vector, first),
            element(e, vector, last),
            e.mem.alloc(3 * 0x3c),
            vector + 8,
            0,
            0,
        ]
    })
    .run()
    .assert_same();
}
