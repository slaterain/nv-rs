//! The differential test of the face family's coordinate sum (`engine_typed::facegen::coords`,
//! `00652af0`) against its translation, on real face coordinate blocks: each block's four
//! matrices made by their constructor (`00449610`) and sized by the game's resize (`0060b340`),
//! every helper the sum reaches the game's own translation (the copy, the assignment, the clear,
//! the storage's resize, `memcpy`, the limit's length and scale) but the square root, a double:
//! its CRT error path for a NaN or a negative length reads CRT words not mapped here.
//!
//! The translation asks the float vector's size (`00662820`), capacity (`0060b860`) and one-float
//! fill (`0060b8a0`) for each element; the typed sum reads and stores those words itself, so those
//! three are left out of the call comparison (`ignore_calls`). Every other call, every byte of
//! memory and the heap compare; `_invalid_parameter_noinfo` is a counter of the test's own (the
//! CRT's handler words are not mapped here). The cases take the shapes a face's blocks have (50 by
//! 1 and 30 by 1, as `InitFaceGenCoord` sizes them, and their transposes), matrices with one
//! dimension 0, small odd ones, a second block shorter than the first (each missing element a
//! checked element's `_invalid_parameter_noinfo`), a destination that is one of the sources, the
//! copy of row 1, a single source, limits that scale, do not, or are NaN, and values that are
//! quiet and signalling NaNs.
//!
//! The rest of the block API (`facegen_coords_` but the sum) is compared function by function with
//! the leaves named and every `typed_call!` into the face family gone by address to its translation:
//! the copy, the difference and the init on real blocks; the statistic's set and the debug sweep
//! on a manager of real statistics entries; the controls, the compare, the scale and the fills with
//! their callees in other units doubled.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::facegen::{self, coords};

/// `FR2MatrixVTC<float>`'s constructor (`thiscall`) and resize (`thiscall`: rows, columns).
const MATRIX_CONSTRUCT: u32 = 0x0044_9610;
const MATRIX_RESIZE: u32 = 0x0060_b340;

/// The per-element callees the typed sum does not call (see the module's words).
const IGNORED: [u32; 3] = [0x0066_2820, 0x0060_b860, 0x0060_b8a0];

/// The first block's four matrices' dimensions, by shape.
const SHAPES: [[(u32, u32); 4]; 5] = [
    [(50, 1), (30, 1), (50, 1), (0, 0)],
    [(1, 50), (1, 30), (1, 50), (0, 0)],
    [(1, 3), (2, 2), (0, 4), (1, 1)],
    [(3, 2), (1, 0), (2, 1), (1, 4)],
    [(1, 1), (1, 1), (1, 1), (1, 1)],
];

/// Float words a face's coefficients take, with the awkward ones among them.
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
        // A signalling NaN: the second block's word wherever the first block's is the quiet NaN
        // (its salt moves the category on by 12), so a sum meets both NaNs, the signalling one
        // quieted first: the larger payload wins.
        16 if pattern == 1 => 0x7f80_0001,
        _ => ((n % 2001) as f32 / 97.0 - 10.0).to_bits(),
    }
}

/// A block of four matrices of `shape`, each `extra` elements longer (negative: shorter, as far as
/// its count allows), filled with `pattern`'s values.
fn block(e: &mut Engine, shape: &[(u32, u32); 4], extra: i32, salt: u32, pattern: u32) -> u32 {
    let block = e.mem.alloc(0x80);
    for (k, &(rows, columns)) in (0u32..).zip(shape.iter()) {
        let matrix = block + 0x20 * k;
        e.call(MATRIX_CONSTRUCT, &args![matrix]);
        let count = (rows * columns) as i32 + extra;
        if rows != 0 && columns != 0 && count > 0 {
            // Sized by the resize, then the dimensions put back to the first block's: a longer or
            // shorter vector under the same matrix.
            e.call(MATRIX_RESIZE, &args![matrix, 1u32, count as u32]);
            e.mem.set_u32(matrix + 0x18, rows);
            e.mem.set_u32(matrix + 0x1c, columns);
            let data = e.mem.u32(matrix + 0xc);
            for i in 0..count as u32 {
                e.mem.set_u32(data + 4 * i, value(i, k + salt, pattern));
            }
        } else if rows != 0 && columns != 0 {
            // None left: storage of one element, the vector empty (a checked element past its end
            // reads that storage, as a face block always has some).
            e.call(MATRIX_RESIZE, &args![matrix, 1u32, 1u32]);
            e.mem.set_u32(matrix + 0x18, rows);
            e.mem.set_u32(matrix + 0x1c, columns);
            let data = e.mem.u32(matrix + 0xc);
            e.mem.set_u32(matrix + 0x10, data);
        } else {
            // A dimension 0: no storage, the shape's dimensions as they are (1 by 0 is not 0 by 0).
            e.mem.set_u32(matrix + 0x18, rows);
            e.mem.set_u32(matrix + 0x1c, columns);
        }
    }
    block
}

#[test]
fn facegen_coords_sum() {
    Diff::new(entry!(
        0x0065_2af0,
        coords::sum_coordinates(u32, u32, u32, u8, f32)
    ))
    .family(&facegen::FACEGEN)
    .family(&leaf::LEAVES)
    .ignore_calls(&IGNORED)
    // The translation copies a single source plainly; the typed sum through `typed_call!`.
    .translation_calls_plainly(&[0x0065_29a0])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        // The second block's length against the first's: the same, 3 or 20 longer, one shorter.
        Input::Of(&[0, 1, 2, 3]),
        // The destination: a new block, a used one (longer, so its storage is reused), the first
        // block, the second; then no first, no second, no destination.
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Flag,
        // The limit: none, scaling, too large to scale, a NaN, negative.
        Input::Of(&[0, 0x4000_0000, 0x4f00_0000, 0x7fc0_0000, 0xbf80_0000]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        // The globals the helpers read: the limit's 0.0 and the SSE2 flag; the invalid-parameter
        // report a counter of its own (the CRT's handler words are not mapped here).
        e.map(0x0101_2000, 0x1000);
        e.mem.set_f64(0x0101_2060, 0.0);
        e.map(0x0127_0000, 0x1000);
        e.mem.set_u32(0x0127_0a6c, 1);
        e.map(0x0300_0000, 0x1000);
        // The square root (`0040_19b0`, called by address on both sides) as a double: its CRT error
        // path for a NaN or a negative length reads CRT words this test does not map.
        e.register(0x0040_19b0, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])).sqrt(),
            ..Ret::default()
        });
        e.register(0x00ec_7c56, |e, _| {
            let n = e.mem.u32(0x0300_0000);
            e.mem.set_u32(0x0300_0000, n + 1);
            Ret::default()
        });
        let shape = SHAPES[case.word(0) as usize];
        let pattern = case.word(5);
        let first = block(e, &shape, 0, 0, pattern);
        let extra = match case.word(1) {
            0 => 0,
            1 => 3,
            2 => -1,
            _ => 20,
        };
        let second = block(e, &shape, extra, 7, pattern);
        let destination = match case.word(2) {
            0 => {
                let empty = [(0, 0); 4];
                block(e, &empty, 0, 0, pattern)
            }
            1 => block(e, &[(2, 40), (1, 31), (3, 3), (1, 2)], 0, 3, pattern),
            2 => first,
            3 => second,
            _ => block(e, &[(0, 0); 4], 0, 0, pattern),
        };
        let (first, second, destination) = match case.word(2) {
            4 => (0, second, destination),
            5 => (first, 0, destination),
            6 => (first, second, 0),
            _ => (first, second, destination),
        };
        vec![first, second, destination, case.word(3), case.word(4)]
    })
    .max_cases(400)
    .max_calls(200_000)
    .run()
    .assert_same();
}

// ------------------------------------------------------------------------------------------------
// The rest of the block API (fgH2). These name the leaves only: each `typed_call!` into the face
// family goes by address to its translation on both sides (`goes_by_address`), so every function
// here is compared alone, its callees in other units doubled or run as their translations.
// ------------------------------------------------------------------------------------------------

/// The test's words: counters, what the doubles saw, the sweep's form value.
const TEST: u32 = 0x0300_0000;
const INVALID: u32 = TEST;
const ASSERTS: u32 = TEST + 4;
const CALLS: u32 = TEST + 8;
const SEEN: u32 = TEST + 0x10;
const VALUES: u32 = TEST + 0x40;
/// The sweep's actor, object and owner virtual tables and their slots (doubles).
const VTABLE: u32 = TEST + 0x400;
const SLOT_OBJECT: u32 = TEST + 0x800;
const SLOT_NOTHING: u32 = TEST + 0x804;
const SLOT_FIRST_LIST: u32 = TEST + 0x808;
const SLOT_SECOND_LIST: u32 = TEST + 0x80c;
const SLOT_MODEL: u32 = TEST + 0x810;
const SLOT_TARGET: u32 = TEST + 0x814;
/// The face generation manager's word and the sweep's globals.
const MANAGER: u32 = 0x011d_59e8;
const SWEEP_INDEX: u32 = 0x011d_59f0;
const SWEEP_DOWN: u32 = 0x011d_59e1;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn counted(e: &mut Engine, at: u32) {
    let n = e.mem.u32(at);
    e.mem.set_u32(at, n + 1);
}

/// The exe's constants these read (0.0, 1.0, the SSE2 flag), the test's words, the manager's
/// page, and `_invalid_parameter_noinfo` and `fr2Assert` as counters.
fn globals(e: &mut Engine) {
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.map(0x0127_0000, 0x1000);
    e.mem.set_u32(0x0127_0a6c, 1);
    e.map(TEST, 0x1000);
    e.map(0x011d_5000, 0x1000);
    e.register(0x00ec_7c56, |e, _| {
        counted(e, INVALID);
        Ret::default()
    });
    e.register(0x00aa_fb90, |e, _| {
        counted(e, ASSERTS);
        Ret::default()
    });
}

/// A matrix of `rows` by `columns` at `at`, filled with `pattern`'s values.
fn matrix_at(e: &mut Engine, at: u32, rows: u32, columns: u32, k: u32, pattern: u32) {
    e.call(MATRIX_CONSTRUCT, &args![at]);
    if rows * columns != 0 {
        e.call(MATRIX_RESIZE, &args![at, rows, columns]);
        let data = e.mem.u32(at + 0xc);
        for i in 0..rows * columns {
            e.mem.set_u32(data + 4 * i, value(i, k, pattern));
        }
    }
    e.mem.set_u32(at + 0x18, rows);
    e.mem.set_u32(at + 0x1c, columns);
}

/// The manager at its word: each of its four statistics vectors (`+0xb8 + row * 0x30 + column *
/// 0x18`) holds `count` entries, 1 by `length` matrices 0x3c bytes apart.
fn manager(e: &mut Engine, count: u32, length: u32, pattern: u32) -> u32 {
    let manager = e.mem.alloc(0x200);
    e.mem.set_u32(MANAGER, manager);
    for k in 0..4u32 {
        let vector = manager + 0xb8 + (k / 2) * 0x30 + (k % 2) * 0x18;
        let entries = e.mem.alloc(0x3c * count.max(1));
        for i in 0..count {
            matrix_at(e, entries + 0x3c * i, 1, length, 20 + 4 * k + i, pattern);
        }
        e.mem.set_u32(vector + 0xc, entries);
        e.mem.set_u32(vector + 0x10, entries + 0x3c * count);
    }
    manager
}

/// The doubles of a statistic's set: the entry's matrix (`006587a0`: the entry's words into the
/// stack matrix), its product with the difference (`00658260`), the add into the block
/// (`006586c0`, noted) and the destructor (`00449680`, counted; the face family's since #1485, it goes
/// by address here, where the test names no face family).
fn statistic_doubles(e: &mut Engine) {
    e.register(0x0065_87a0, |e, a| {
        for word in 0..8 {
            let v = e.mem.u32(a[0] + 4 * word);
            e.mem.set_u32(a[1] + 4 * word, v);
        }
        ret(a[1])
    });
    e.register(0x0065_8260, |e, a| {
        let data = e.mem.u32(a[0] + 0xc);
        e.mem.set_u32(a[1], a[2]);
        e.mem.set_u32(a[1] + 4, data);
        ret(a[1])
    });
    e.register(0x0065_86c0, |e, a| {
        let v = e.mem.u32(a[1]);
        e.mem.set_u32(SEEN, v);
        e.mem.set_u32(SEEN + 4, a[0]);
        counted(e, CALLS);
        Ret::default()
    });
    e.register(0x0044_9680, |e, _| {
        counted(e, CALLS + 4);
        Ret::default()
    });
}

/// The controls' doubles: a value (`00aabdb0`: from the indices and the table, too large for a
/// float for 1 and 5, a NaN for a second index 1), the set (`00aac170`: the two floats noted, an
/// answer from the column) and the random step (`00aad6b0`, its words noted).
fn control_doubles(e: &mut Engine) {
    e.register(0x00aa_bdb0, |e, a| {
        e.mem.set_u32(SEEN, a[0]);
        let st0 = match (a[2], a[3]) {
            (1, 5) => 1e300,
            (_, 1) => f64::NAN,
            (x, y) => f64::from(x) * 2.5 - f64::from(y) + f64::from(a[4] & 0xff) / 8.0,
        };
        Ret {
            st0,
            ..Ret::default()
        }
    });
    e.register(0x00aa_c170, |e, a| {
        let (x, y) = (e.mem.u32(a[3]), e.mem.u32(a[3] + 4));
        e.mem.set_u32(SEEN + 4, x);
        e.mem.set_u32(SEEN + 8, y);
        e.mem.set_u32(SEEN + 0xc, a[0] ^ a[4]);
        ret(a[2] + 0x40)
    });
    e.register(0x00aa_d6b0, |e, a| {
        for (i, w) in (0u32..).zip(a.iter().take(4)) {
            e.mem.set_u32(SEEN + 4 * i, *w);
        }
        Ret::default()
    });
}

#[test]
fn facegen_coords_last_statistic() {
    Diff::new(entry!(0x0065_21b0, coords::last_statistic(u32, u32) -> i32))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0065_1b30, 0x0065_7a30])
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 3]),
        ])
        .setup(|e, case: &Case| {
            globals(e);
            manager(e, case.word(2), 0, 0);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_coords_face_coordinates() {
    Diff::new(entry!(0x0065_21e0, coords::face_coordinates() -> u32))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0x2000_0000, 0xffff_fffc])])
        .setup(|e, case: &Case| {
            globals(e);
            e.mem.set_u32(MANAGER, case.word(0));
            e.register(0x0065_1b30, |e, _| ret(e.mem.u32(MANAGER)));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_coords_init() {
    Diff::new(entry!(0x0065_21f0, coords::init_coordinates(u32)))
        .family(&leaf::LEAVES)
        // No block, a new one, one already sized otherwise.
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            globals(e);
            let block = match case.word(0) {
                0 => 0,
                1 => block(e, &[(0, 0); 4], 0, 0, 0),
                _ => block(e, &SHAPES[3], 0, 0, 0),
            };
            vec![block]
        })
        .max_calls(200_000)
        .run()
        .assert_same();
}

#[test]
fn facegen_coords_set_statistic() {
    Diff::new(entry!(
        0x0065_2320,
        coords::set_statistic(u32, u32, u32, u32, f32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0065_1b30,
        0x0065_7a30,
        0x0065_2230,
        0x0065_7a50,
        0x0044_9680,
    ])
    .translation_calls_plainly(&[0x0065_2230])
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        // The first entry, the last of three, one past, far past (an unsigned compare).
        Input::Of(&[0, 2, 3, 0xffff_ffff]),
        Input::Of(&[0, 0x3f80_0000, 0xc120_0000, 0x7fc0_0000, 0x7f80_0001]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        globals(e);
        statistic_doubles(e);
        let pattern = case.word(5);
        manager(e, 3, 3, pattern);
        let block = if case.word(0) == 1 {
            block(e, &[(3, 1); 4], 0, 5, pattern)
        } else {
            0
        };
        vec![
            block,
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4),
        ]
    })
    .max_cases(300)
    .max_calls(200_000)
    .run()
    .assert_same();
}

#[test]
fn facegen_coords_control_value() {
    Diff::new(entry!(
        0x0065_2440,
        coords::control_value(u32, u32, u32) -> f64
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0065_1b30])
    .inputs(&[
        Input::Of(&[0x100, 0x7000]),
        Input::Of(&[0, 1, 5]),
        Input::Of(&[0, 1, 5]),
    ])
    .setup(|e, case: &Case| {
        globals(e);
        manager(e, 0, 0, 0);
        control_doubles(e);
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_coords_set_control() {
    Diff::new(entry!(
        0x0065_2470,
        coords::set_control(u32, u32, u32, f32) -> u32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0065_2440, 0x0065_24e0])
    .inputs(&[
        Input::Of(&[0x100, 0x7003]),
        // Either slot, or neither (both values asked).
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 5]),
        Input::Of(&[0x3f80_0000, 0x7f80_0001, 0xff80_0000, 0x8000_0000]),
    ])
    .setup(|e, case: &Case| {
        globals(e);
        manager(e, 0, 0, 0);
        control_doubles(e);
        case.words()
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_coords_set_controls() {
    Diff::new(entry!(
        0x0065_24e0,
        coords::set_controls(u32, u32, u32) -> u32
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0065_1b30])
    .inputs(&[Input::Of(&[0x100, 0x7003]), Input::Of(&[0, 3])])
    .setup(|e, case: &Case| {
        globals(e);
        manager(e, 0, 0, 0);
        control_doubles(e);
        e.mem.set_u32(VALUES, 0x3fc0_0000);
        e.mem.set_u32(VALUES + 4, 0x7f80_0001);
        vec![case.word(0), case.word(1), VALUES]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_coords_controls_step() {
    Diff::new(entry!(0x0065_2fc0, coords::controls_step(f32, u32, u32)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0065_1b30])
        .inputs(&[
            Input::Of(&[0, 0x3f00_0000, 0x7f80_0001]),
            Input::Of(&[0, 0x100]),
            Input::Of(&[0, 0x200]),
        ])
        .setup(|e, case: &Case| {
            globals(e);
            manager(e, 0, 0, 0);
            control_doubles(e);
            case.words()
        })
        .run()
        .assert_same();
}

/// The sweep's form value (the doubled `GetFaceCoord`'s first element) by case.
const FORM_VALUES: [u32; 5] = [
    0x4040_0000,
    0x411f_3333,
    0xc11f_3333,
    0x4120_0000,
    0x7fc0_0000,
];

/// The doubles of the debug sweep's callees: the actor's virtual slots (its object, the object's
/// slot 0xc counted, the two lists), the lists' count and items, an item's model, the model's
/// owner (`00607310`) and its target, the head's apply (`0065a970`, noted), the array constructor
/// (each matrix by the real constructor) and destructor (counted), `GetFaceCoord` (each matrix 1 by
/// 1, the form's value plus its index), the form's face block and sex, and the race's coordinates
/// (the holder's word).
fn sweep_doubles(e: &mut Engine) {
    e.register(SLOT_OBJECT, |e, a| ret(e.mem.u32(a[0] + 0x24)));
    e.register(SLOT_NOTHING, |e, _| {
        counted(e, CALLS + 8);
        Ret::default()
    });
    e.register(SLOT_FIRST_LIST, |e, a| ret(e.mem.u32(a[0] + 0x28)));
    e.register(SLOT_SECOND_LIST, |e, a| ret(e.mem.u32(a[0] + 0x2c)));
    e.register(SLOT_MODEL, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(SLOT_TARGET, |e, a| ret(e.mem.u32(a[0] + 4)));
    for (slot, at) in [
        (0x1d0, SLOT_OBJECT),
        (0xc, SLOT_NOTHING),
        (0x1ac, SLOT_FIRST_LIST),
        (0x1b0, SLOT_SECOND_LIST),
        (0x1c, SLOT_MODEL),
        (0x94, SLOT_TARGET),
    ] {
        e.mem.set_u32(VTABLE + slot, at);
    }
    e.register(0x0043_b480, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0043_b4a0, |e, a| ret(e.mem.u32(a[0] + 4 + 4 * a[1])));
    e.register(0x0060_7310, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0065_a970, |e, a| {
        counted(e, CALLS + 0xc);
        let seen = e.mem.u32(SEEN + 8);
        e.mem.set_u32(SEEN + 8, seen ^ a[0] ^ a[1] ^ a[2] ^ a[3]);
        Ret::default()
    });
    e.register(0x00ec_782f, |e, a| {
        for k in 0..a[2] {
            e.call(a[3], &args![a[0] + k * a[1]]);
        }
        ret(a[0])
    });
    e.register(0x00ec_5fce, |e, _| {
        counted(e, CALLS + 0x10);
        Ret::default()
    });
    e.register(0x0060_3ad0, |e, a| {
        let value = f32::from_bits(e.mem.u32(a[0] + 0x30));
        for k in 0..4u32 {
            let matrix = a[1] + 0x20 * k;
            e.call(MATRIX_RESIZE, &args![matrix, 1u32, 1u32]);
            let data = e.mem.u32(matrix + 0xc);
            e.mem.set_f32(data, value + k as f32);
        }
        Ret::default()
    });
    e.register(0x0060_1800, |e, a| ret(e.mem.u32(a[0] + 0x34)));
    e.register(0x005f_0cc0, |_, _| ret(1));
    e.register(0x005d_9fb0, |e, a| ret(e.mem.u32(a[0])));
}

/// An item of a sweep list: none, or one whose model is missing (`how` 1), has no owner (2), an
/// owner with no target (3), or all of them (4).
fn sweep_item(e: &mut Engine, how: u32) -> u32 {
    if how == 0 {
        return 0;
    }
    let item = e.mem.alloc(8);
    e.mem.set_u32(item, VTABLE);
    if how == 1 {
        return item;
    }
    let model = e.mem.alloc(8);
    e.mem.set_u32(item + 4, model);
    if how == 2 {
        return item;
    }
    let owner = e.mem.alloc(8);
    e.mem.set_u32(model, owner);
    e.mem.set_u32(owner, VTABLE);
    if how == 4 {
        let target = e.mem.alloc(4);
        e.mem.set_u32(owner + 4, target);
    }
    item
}

/// A sweep list of the items `how` says.
fn sweep_list(e: &mut Engine, how: &[u32]) -> u32 {
    let list = e.mem.alloc(4 + 4 * how.len() as u32);
    e.mem.set_u32(list, how.len() as u32);
    for (i, h) in (0u32..).zip(how) {
        let item = sweep_item(e, *h);
        e.mem.set_u32(list + 4 + 4 * i, item);
    }
    list
}

/// The debug sweep's cases: (the form's value of [`FORM_VALUES`], going down, the statistic, the
/// actor's object, its lists, the race's coordinates). Every value going either way, on the first
/// statistic (one entry), an object, empty lists and a block; then from there the statistic past
/// the entries, no object, the lists with every kind of item, no block.
const SWEEP_CASES: [[u32; 6]; 16] = [
    [0, 0, 0, 1, 0, 1],
    [0, 1, 0, 1, 0, 1],
    [1, 0, 0, 1, 0, 1],
    [1, 1, 0, 1, 0, 1],
    [2, 0, 0, 1, 0, 1],
    [2, 1, 0, 1, 0, 1],
    [3, 0, 0, 1, 0, 1],
    [3, 1, 0, 1, 0, 1],
    [4, 0, 0, 1, 0, 1],
    [4, 1, 0, 1, 0, 1],
    [0, 0, 1, 1, 0, 1],
    [3, 1, 1, 1, 0, 1],
    [0, 0, 0, 0, 0, 1],
    [0, 0, 0, 1, 1, 1],
    [1, 1, 0, 0, 1, 0],
    [0, 0, 0, 1, 0, 0],
];

#[test]
fn facegen_coords_debug_sweep() {
    Diff::new(entry!(0x0065_2510, coords::debug_sweep(u32)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0065_2230, 0x0065_2320, 0x0065_2e00, 0x0065_a970])
        .translation_calls_plainly(&[0x0065_2230])
        .inputs(&[Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
        ])])
        .setup(|e, case: &Case| {
            let [value, down, index, object, lists, race] = SWEEP_CASES[case.word(0) as usize];
            globals(e);
            statistic_doubles(e);
            sweep_doubles(e);
            e.map(0x0101_f000, 0x2000);
            e.mem.set_f64(0x0101_ffa0, 0.1);
            e.mem.set_f64(0x0102_0758, 10.0);
            e.map(0x0106_5000, 0x1000);
            e.mem.set_f64(0x0106_5770, -10.0);
            let manager = manager(e, 1, 1, 0);
            let entries = e.mem.u32(manager + 0xb8 + 0xc);
            let data = e.mem.u32(entries + 0xc);
            e.mem.set_f32(data, 1.0);
            e.mem.set_u32(SWEEP_INDEX, index);
            e.mem.set_u8(SWEEP_DOWN, down as u8);
            let form = e.mem.alloc(0x120);
            e.mem.set_u32(form + 0x30, FORM_VALUES[value as usize]);
            let face = block(e, &[(0, 0); 4], 0, 0, 0);
            e.mem.set_u32(form + 0x34, face);
            let holder = e.mem.alloc(4);
            e.mem.set_u32(form + 0x110, holder);
            if race == 1 {
                let source = block(e, &[(1, 1); 4], 0, 9, 0);
                e.mem.set_u32(holder, source);
            }
            let actor = e.mem.alloc(0x30);
            e.mem.set_u32(actor, VTABLE);
            e.mem.set_u32(actor + 0x20, form);
            if object == 1 {
                let object = e.mem.alloc(4);
                e.mem.set_u32(object, VTABLE);
                e.mem.set_u32(actor + 0x24, object);
            }
            let (first, second) = if lists == 1 {
                (sweep_list(e, &[0, 1, 2, 3, 4]), sweep_list(e, &[4]))
            } else {
                (sweep_list(e, &[]), sweep_list(e, &[]))
            };
            e.mem.set_u32(actor + 0x28, first);
            e.mem.set_u32(actor + 0x2c, second);
            vec![actor]
        })
        .max_calls(200_000)
        .run()
        .assert_same();
}

#[test]
fn facegen_coords_differ() {
    Diff::new(entry!(
        0x0065_2900,
        coords::coordinates_differ(u32, u32) -> bool
    ))
    .family(&leaf::LEAVES)
    // No first block, or one; no second, the same words, or one matrix of four differing.
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case: &Case| {
        globals(e);
        e.register(0x0065_7880, |e, a| {
            ret(u32::from(e.mem.u32(a[0] + 0x18) != e.mem.u32(a[1] + 0x18)))
        });
        let words = |e: &mut Engine, differs: Option<u32>| {
            let block = e.mem.alloc(0x80);
            for k in 0..4u32 {
                e.mem
                    .set_u32(block + 0x20 * k + 0x18, 3 + u32::from(differs == Some(k)));
            }
            block
        };
        let first = if case.word(0) == 1 { words(e, None) } else { 0 };
        let second = match case.word(1) {
            0 => 0,
            1 => words(e, None),
            k => words(e, Some(k - 2)),
        };
        vec![first, second]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_coords_difference() {
    Diff::new(entry!(0x0065_2e00, coords::difference(u32, u32, u32, u8)))
        .family(&leaf::LEAVES)
        .inputs(&[
            Input::Of(&[0, 2, 3, 4]),
            // The second block's length against the first's: the same, longer, one shorter.
            Input::Of(&[0, 1, 2]),
            // All three blocks, or no first, second or result.
            Input::Of(&[0, 1, 2, 3]),
            // The result: a new block, or the second.
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case: &Case| {
            globals(e);
            let shape = SHAPES[case.word(0) as usize];
            let pattern = case.word(5);
            let first = block(e, &shape, 0, 0, pattern);
            let extra = match case.word(1) {
                0 => 0,
                1 => 3,
                _ => -1,
            };
            let second = block(e, &shape, extra, 7, pattern);
            let result = if case.word(3) == 1 {
                second
            } else {
                block(e, &[(0, 0); 4], 0, 0, pattern)
            };
            let (first, second, result) = match case.word(2) {
                1 => (0, second, result),
                2 => (first, 0, result),
                3 => (first, second, 0),
                _ => (first, second, result),
            };
            vec![first, second, result, case.word(4)]
        })
        .max_cases(300)
        .max_calls(200_000)
        .run()
        .assert_same();
}

#[test]
fn facegen_coords_copy() {
    Diff::new(entry!(
        0x0065_29a0,
        coords::copy_coordinates(u32, u32, u8, u8)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 2, 3]),
        // Both blocks, no source, no destination.
        Input::Of(&[0, 1, 2]),
        // The destination: new, or used (its storage reused).
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        globals(e);
        let source = block(e, &SHAPES[case.word(0) as usize], 0, 0, 0);
        let destination = if case.word(2) == 1 {
            block(e, &[(2, 40), (1, 31), (3, 3), (1, 2)], 0, 3, 0)
        } else {
            block(e, &[(0, 0); 4], 0, 0, 0)
        };
        let (source, destination) = match case.word(1) {
            1 => (0, destination),
            2 => (source, 0),
            _ => (source, destination),
        };
        vec![source, destination, case.word(3), case.word(4)]
    })
    .max_calls(200_000)
    .run()
    .assert_same();
}

#[test]
fn facegen_coords_scale() {
    Diff::new(entry!(0x0065_3000, coords::scale_coordinates(f32, u32, u8)))
        .family(&leaf::LEAVES)
        .inputs(&[
            // 0.0, 0.5, 1.0, just above 1.0, -1.0, -0.0, a quiet and a signalling NaN.
            Input::Of(&[
                0,
                0x3f00_0000,
                0x3f80_0000,
                0x3f80_0001,
                0xbf80_0000,
                0x8000_0000,
                0x7fc0_0000,
                0x7f80_0001,
            ]),
            // No block, or blocks with and without dimensions.
            Input::Of(&[0, 1, 2]),
            Input::Flag,
        ])
        .setup(|e, case: &Case| {
            globals(e);
            e.register(0x0065_8650, |e, a| {
                counted(e, CALLS);
                let seen = e.mem.u32(SEEN);
                e.mem.set_u32(SEEN, seen ^ a[0]);
                e.mem.set_u32(SEEN + 4, a[1]);
                Ret::default()
            });
            let block = match case.word(1) {
                0 => 0,
                1 => block(e, &SHAPES[0], 0, 0, 0),
                _ => block(e, &SHAPES[3], 0, 0, 0),
            };
            vec![case.word(0), block, case.word(2)]
        })
        .run()
        .assert_same();
}

/// `00403d30` (`memset`: buffer, byte, count) as a double.
fn fill_double(e: &mut Engine) {
    e.register(0x0040_3d30, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        ret(a[0])
    });
}

#[test]
fn facegen_coords_fill_values() {
    Diff::new(entry!(0x0065_3dc0, coords::fill_values(u32, u32, u8)))
        .family(&leaf::LEAVES)
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 3]),
            Input::Flag,
            // The fill: 7.5, a signalling NaN, -0.0.
            Input::Of(&[0x40f0_0000, 0x7f80_0001, 0x8000_0000]),
        ])
        .setup(|e, case: &Case| {
            globals(e);
            fill_double(e);
            e.map(0x0101_6000, 0x1000);
            e.mem.set_u32(0x0101_6970, case.word(3));
            for i in 0..4 {
                e.mem.set_u32(VALUES + 4 * i, 0xdead_0000 + i);
            }
            let values = if case.word(0) == 1 { VALUES } else { 0 };
            vec![values, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_coords_set_to_zero() {
    Diff::new(entry!(0x0065_3e20, coords::set_to_zero(u32, u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 3])])
        .setup(|e, case: &Case| {
            globals(e);
            fill_double(e);
            for i in 0..4 {
                e.mem.set_u32(VALUES + 4 * i, 0xdead_0000 + i);
            }
            let values = if case.word(0) == 1 { VALUES } else { 0 };
            vec![values, case.word(1)]
        })
        .run()
        .assert_same();
}
