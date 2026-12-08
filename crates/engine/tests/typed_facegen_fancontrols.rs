//! The differential tests of `engine_typed::facegen::fancontrols` against its translations in
//! `engine-fallout-facegen`'s `units/facegen/fancontrols.rs`: the `FanGenCtlsGrpC` control set
//! (values, setters, race offsets, distributions, basis), its file reader, and the C++ helpers of
//! the control vectors and `FR2MatrixVTC<float>`.
//!
//! Each case builds its world in guest memory in `setup` (the control set, the matrices, the
//! strings and the doubles of the callees the translation reaches by address), then runs the
//! native function and its translation on it and compares the answer, every outgoing call with its
//! words, all memory and the heap, under both control words.
//!
//! The matrix product (`00658360`) is itself native ([`engine_typed::facegen::matrix`]), so its
//! translation is replaced on the typed side; the matrices it multiplies here are empty (a zero
//! row or column count), where its walk visits no element and the two make the same calls. The
//! rest of the doubles answer deterministically, so both sides see the same world.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::facegen::{self, fancontrols};

// The addresses the translations call by address (the module's constants).
const FR2_ASSERT: u32 = 0x00aa_fb90;
const STRING_NPOS: u32 = 0x0101_73f0;
const NORM_THRESHOLD: u32 = 0x0101_e788;
const MATRIX_BEGIN: u32 = 0x0044_a170;
const MATRIX_END: u32 = 0x0065_f550;
const MAKE_ITERATOR: u32 = 0x0065_da80;
const ITERATORS_DIFFER: u32 = 0x0065_dfd0;
const DEREFERENCE: u32 = 0x0064_dbd0;
const DEREFERENCE_CHECKED: u32 = 0x0064_dda0;
const POST_INCREMENT: u32 = 0x0065_90c0;
const PRE_INCREMENT: u32 = 0x0065_9190;
const VECTOR_CONSTRUCT: u32 = 0x0044_9fd0;
const VECTOR_RESIZE_WITH: u32 = 0x0060_b410;
const MATRIX_COPY: u32 = 0x0065_8f30;
const MATRIX_DESTRUCT: u32 = 0x0044_9680;
const MATRIX_TIMES_FLOAT: u32 = 0x0065_8260;
const CONTROL_MATRIX_INIT: u32 = 0x0044_a0a0;
const MATRIX_CONSTRUCT: u32 = 0x0065_9000;
const FLOAT_VECTOR_POINTER: u32 = 0x0060_b370;
const FLOAT_VECTOR_TIDY: u32 = 0x0065_f240;
const STRING_GROW: u32 = 0x0044_a8d0;
const MEMSET: u32 = 0x00ec_61c0;
const STRING_COPY: u32 = 0x0044_a500;
const STRING_TIDY: u32 = 0x0044_a730;
const STRING_ASSIGN: u32 = 0x0044_a580;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const CONTROL_DESTRUCT: u32 = 0x0065_93e0;
const CONTROL_DELETING_DESTRUCT: u32 = 0x0065_9380;
const CONTROL_ALLOCATE: u32 = 0x0065_8c10;
const CONTROL_UNINITIALIZED_COPY: u32 = 0x00aa_fa80;
const MATRIX_NORM: u32 = 0x0065_88a0;
const MATRIX_TRANSPOSE: u32 = 0x0065_87a0;
const MATRIX_ASSIGN: u32 = 0x0065_81e0;
const SQRT: u32 = 0x00ec_6054;
const VECTOR_FREE_PROXY: u32 = 0x0065_d6e0;
const MATRIX_ADD_ASSIGN: u32 = 0x0065_86c0;
const MATRIX_SUM: u32 = 0x0065_8500;
const MATRIX_CLEAR: u32 = 0x0060_b3b0;
const MATRIX_FLOAT_AT: u32 = 0x0065_78b0;
const MATRIX_CONST_BEGIN: u32 = 0x0065_fd10;
const RANDOM_NORMAL: u32 = 0x00ac_6360;
const MEMCPY: u32 = 0x00ec_44d0;
const CONTROL_ITERATORS_DIFFER: u32 = 0x00ac_0460;
const CONTROL_COPY_BACKWARD: u32 = 0x00aa_f9a0;
const THROW_LENGTH: u32 = 0x0065_f640;
const LOWER_BOUND_0: u32 = 0x0101_e580;
const LOWER_BOUND_1: u32 = 0x0107_7848;
const UPPER_BOUND_0: u32 = 0x0102_243c;
const UPPER_BOUND_1: u32 = 0x0101_e570;
const SMALLEST_VALUE: u32 = 0x0101_6408;
const SMALLEST_VALUE_FLOAT: u32 = 0x0101_3ea4;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_ONE_AND_A_HALF: u32 = 0x0101_6ff0;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const FLOAT_TWO: u32 = 0x0101_62c0;

const CONTROL_SIZE: u32 = 0x3c;
const ATTRIBUTES: u32 = 0x324;
const INVERSE_COVARIANCE: u32 = 0xfcc;

fn quiet(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

/// The `double` argument of a `cdecl` call (two words).
fn double_arg(a: &[u32]) -> f64 {
    f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32)
}

/// The constants the control code reads, in mapped memory.
fn constants(e: &mut Engine) {
    e.map(0x0101_0000, 0x10000);
    e.map(0x0102_0000, 0x10000);
    e.map(0x0107_0000, 0x10000);
    e.set_global(STRING_NPOS, u32::MAX);
    e.set_global(NORM_THRESHOLD, 0.001f64);
    e.set_global(LOWER_BOUND_0, 15.0f32);
    e.set_global(LOWER_BOUND_1, -4.0f32);
    e.set_global(UPPER_BOUND_0, 65.0f32);
    e.set_global(UPPER_BOUND_1, 4.0f32);
    e.set_global(SMALLEST_VALUE, 0.01f64);
    e.set_global(SMALLEST_VALUE_FLOAT, 0.01f32);
    e.set_global(DOUBLE_ZERO, 0.0f64);
    e.set_global(DOUBLE_ONE, 1.0f64);
    e.set_global(DOUBLE_TWO, 2.0f64);
    e.set_global(DOUBLE_ONE_AND_A_HALF, 1.5f64);
    e.set_global(FLOAT_MINUS_ONE, -1.0f32);
    e.set_global(FLOAT_TWO, 2.0f32);
}

/// A matrix at `at` (0x20 bytes) whose vector holds `count` floats: rows and columns are set,
/// the floats filled from `seed`.
fn matrix_at(e: &mut Engine, at: u32, rows: u32, columns: u32, count: u32, seed: u32) -> u32 {
    let block = e.mem.alloc((4 * count).max(4));
    for i in 0..count {
        let n = i
            .wrapping_mul(2_654_435_761)
            .wrapping_add(seed.wrapping_mul(97));
        e.mem
            .set_u32(block + 4 * i, ((n % 2001) as f32 / 97.0 - 10.0).to_bits());
    }
    e.mem.set_u32(at, 0);
    e.mem.set_u32(at + 0xc, block);
    e.mem.set_u32(at + 0x10, block + 4 * count);
    e.mem.set_u32(at + 0x18, rows);
    e.mem.set_u32(at + 0x1c, columns);
    at
}

/// The same in a block of its own.
fn new_matrix(e: &mut Engine, rows: u32, columns: u32, count: u32, seed: u32) -> u32 {
    let at = e.mem.alloc(0x20);
    matrix_at(e, at, rows, columns, count, seed)
}

/// The vector and matrix doubles: a resize allocates `count` floats, the element pointer
/// gives them, the matrix constructor makes an empty vector, the copy and assign take the
/// source's words, and the operations answer their result slot.
fn vectors(e: &mut Engine) {
    e.register(VECTOR_CONSTRUCT, quiet);
    e.register(VECTOR_RESIZE_WITH, |e, a| {
        let block = e.mem.alloc((a[1] * 4).max(4));
        for i in 0..a[1] {
            e.mem.set_u32(block + 4 * i, a[2]);
        }
        e.mem.set_u32(a[0] + 0xc, block);
        e.mem.set_u32(a[0] + 0x10, block + 4 * a[1]);
        Ret::default()
    });
    e.register(FLOAT_VECTOR_POINTER, |e, a| {
        let block = e.mem.u32(a[0] + 0xc);
        let columns = e.mem.u32(a[0] + 0x1c);
        e.mem.set_u32(a[1], block + 4 * a[2] * columns.max(1));
        a[1].into_ret()
    });
    e.register(MATRIX_CONSTRUCT, |e, a| {
        let count = a[1].wrapping_mul(a[2]);
        let block = e.mem.alloc((4 * count).max(4));
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 0xc, block);
        e.mem.set_u32(a[0] + 0x10, block + 4 * count);
        e.mem.set_u32(a[0] + 0x18, a[1]);
        e.mem.set_u32(a[0] + 0x1c, a[2]);
        Ret::default()
    });
    e.register(MATRIX_COPY, |e, a| {
        for offset in [0u32, 0xc, 0x10, 0x18, 0x1c] {
            let word = e.mem.u32(a[1] + offset);
            e.mem.set_u32(a[0] + offset, word);
        }
        Ret::default()
    });
    e.register(MATRIX_ASSIGN, |e, a| {
        for offset in [0u32, 0xc, 0x10, 0x18, 0x1c] {
            let word = e.mem.u32(a[1] + offset);
            e.mem.set_u32(a[0] + offset, word);
        }
        a[0].into_ret()
    });
    e.register(MATRIX_DESTRUCT, quiet);
    e.register(MATRIX_TIMES_FLOAT, |e, a| {
        for offset in [0xc, 0x10, 0x18, 0x1c] {
            let word = e.mem.u32(a[0] + offset);
            e.mem.set_u32(a[1] + offset, word);
        }
        a[1].into_ret()
    });
    e.register(MATRIX_SUM, |e, a| {
        for offset in [0xc, 0x10, 0x18, 0x1c] {
            let word = e.mem.u32(a[2] + offset);
            e.mem.set_u32(a[1] + offset, word);
        }
        a[1].into_ret()
    });
    e.register(MATRIX_TRANSPOSE, |e, a| {
        for offset in [0xc, 0x10] {
            let word = e.mem.u32(a[0] + offset);
            e.mem.set_u32(a[1] + offset, word);
        }
        // An empty result: the products that take it keep no elements, where the typed product
        // would not make the translation's per-element getter calls.
        e.mem.set_u32(a[1] + 0x18, 0);
        e.mem.set_u32(a[1] + 0x1c, 0);
        a[1].into_ret()
    });
    e.register(MATRIX_NORM, |_, _| st0(4.0));
    e.register(SQRT, |_, a| st0(double_arg(a).sqrt()));
    e.register(MEMSET, |e, a| {
        let fill = vec![a[1] as u8; a[2] as usize];
        e.mem.write(a[0], &fill);
        Ret::default()
    });
    e.register(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        a[0].into_ret()
    });
    e.register(MATRIX_CLEAR, |e, a| {
        let block = e.mem.u32(a[0] + 0xc);
        let count = e.mem.u32(a[0] + 0x18).wrapping_mul(e.mem.u32(a[0] + 0x1c));
        for i in 0..count {
            e.mem.set_u32(block + 4 * i, 0);
        }
        Ret::default()
    });
    e.register(MATRIX_ADD_ASSIGN, quiet);
    e.register(MATRIX_FLOAT_AT, |e, a| {
        (e.mem.u32(a[0] + 0xc) + 4 * a[1]).into_ret()
    });
    e.register(MATRIX_CONST_BEGIN, quiet);
    e.register(RANDOM_NORMAL, |_, _| st0(0.5));
}

/// The C++ helpers' doubles: strings, the memory manager, the control vector's allocation and
/// uninitialized copy.
fn cxx(e: &mut Engine) {
    e.register(FR2_ASSERT, quiet);
    e.register(INVALID_PARAMETER, quiet);
    e.register(MEMORY_MANAGER_FREE, quiet);
    e.register(FLOAT_VECTOR_TIDY, quiet);
    e.register(VECTOR_FREE_PROXY, quiet);
    e.register(STRING_TIDY, quiet);
    e.register(STRING_ASSIGN, quiet);
    e.register(STRING_COPY, quiet);
    e.register(CONTROL_MATRIX_INIT, quiet);
    e.register(CONTROL_DESTRUCT, quiet);
    e.register(CONTROL_DELETING_DESTRUCT, quiet);
    e.register(CONTROL_ALLOCATE, |e, a| {
        e.mem.alloc((a[0] * CONTROL_SIZE).max(4)).into_ret()
    });
    e.register(CONTROL_UNINITIALIZED_COPY, |e, a| {
        let bytes = e.mem.bytes(a[0], a[1].wrapping_sub(a[0]));
        if a[2] != 0 && !bytes.is_empty() {
            e.mem.write(a[2], &bytes);
        }
        (a[2] + a[1].wrapping_sub(a[0])).into_ret()
    });
    e.register(CONTROL_COPY_BACKWARD, |_, _| 0x1234u32.into_ret());
    e.register(THROW_LENGTH, quiet);
    e.register(0x00ec_30b0, quiet); // the string length throw
}

/// Both sets of doubles and the constants.
fn world(e: &mut Engine) {
    constants(e);
    vectors(e);
    cxx(e);
}

#[test]
fn facegen_fancontrols_matrix_scale() {
    Diff::new(entry!(
        0x0065_8650,
        fancontrols::matrix_scale(Ptr<_>, f32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0]), Input::F32])
    .setup(|e, case: &Case| {
        world(e);
        let floats = e.mem.alloc(8);
        e.mem.set_f32(floats, 1.5);
        e.mem.set_f32(floats + 4, -2.0);
        e.register_double(MATRIX_BEGIN, move |e, a| {
            e.mem.set_u32(a[1] + 4, floats);
            Ret::default()
        });
        e.register(MATRIX_END, |_, a| a[1].into_ret());
        e.register_double(ITERATORS_DIFFER, move |e, a| {
            u32::from(e.mem.u32(a[0] + 4) != floats + 8).into_ret()
        });
        e.register(DEREFERENCE, |e, a| e.mem.u32(a[0] + 4).into_ret());
        e.register(POST_INCREMENT, |e, a| {
            let pointer = e.mem.u32(a[0] + 4);
            e.mem.set_u32(a[0] + 4, pointer + 4);
            Ret::default()
        });
        let matrix = e.mem.alloc(0x20);
        vec![matrix, case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_control_value() {
    Diff::new(entry!(
        0x00aa_bdb0,
        fancontrols::control_value(Ptr<_>, i32, i32, i32, u32) -> f32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 2, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let this = e.mem.alloc(0x1200);
        e.mem.set_u8(this, case.word(0) as u8);
        for group in 0..6u32 {
            for first in 0..2u32 {
                for second in 0..2u32 {
                    let control = this + ATTRIBUTES + group * 0xa0 + first * 0x50 + second * 0x28;
                    e.mem
                        .set_f32(control + 0x24, (group + first + second) as f32 * 0.25);
                }
            }
        }
        let table = e.mem.alloc(0x80);
        vec![this, case.word(1), case.word(2), case.word(3), table]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_inverse_2x2() {
    const PATTERNS: [[f32; 4]; 6] = [
        [4.0, 7.0, 2.0, 6.0],
        [0.0, 0.0, 0.0, 0.0],
        [1.0, -2.0, 3.5, 0.25],
        [-0.0, 1.0, 1.0, -0.0],
        [1e30, 1e30, 1e30, 1e30],
        [f32::INFINITY, f32::NAN, -1.0, 2.0],
    ];
    Diff::new(entry!(0x00aa_dd20, fancontrols::inverse_2x2(u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case: &Case| {
            let matrix = e.mem.alloc(16);
            for (i, value) in PATTERNS[case.word(1) as usize].iter().enumerate() {
                e.mem.set_f32(matrix + 4 * i as u32, *value);
            }
            let result = e.mem.alloc(16);
            vec![result, matrix]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_fancontrols_matrix_divide() {
    Diff::new(entry!(
        0x00aa_dda0,
        fancontrols::matrix_divide(Ptr<_>, u32, f32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0]), Input::F32])
    .setup(|e, case: &Case| {
        e.map(0x0101_0000, 0x10000);
        let record = e.mem.alloc(4);
        e.register_double(MATRIX_TIMES_FLOAT, move |e, a| {
            e.mem.set_u32(record, a[2]);
            a[1].into_ret()
        });
        let matrix = e.mem.alloc(0x20);
        vec![matrix, case.word(1), case.f32(2).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_control_construct() {
    Diff::new(entry!(
        0x00aa_de20,
        fancontrols::control_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        world(e);
        let control = e.mem.alloc(CONTROL_SIZE);
        e.mem.set_u32(control + 0x18, 5);
        e.mem.set_u32(control + 0x1c, 7);
        vec![control]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_string_append_count() {
    Diff::new(entry!(
        0x00aa_deb0,
        fancontrols::string_append_count(Ptr<_>, u32, u8) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0, 1, 3, 0xffff_fffe, 0xffff_ffff]),
        Input::Of(&[b'x' as u32, 0x80]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        e.register(STRING_GROW, |e, a| {
            let length = e.mem.u32(a[0] + 0x14);
            let capacity = e.mem.u32(a[0] + 0x18);
            u32::from(a[1] >= length && a[1] <= capacity).into_ret()
        });
        let string = e.mem.alloc(0x1c);
        e.mem.write(string + 4, b"ab\0");
        e.mem.set_u32(string + 0x14, 2);
        e.mem.set_u32(string + 0x18, 15);
        vec![string, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_string_chassign() {
    Diff::new(entry!(
        0x00aa_e180,
        fancontrols::string_chassign(Ptr<_>, u32, u32, u8)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[b'x' as u32, 0x80]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let string = e.mem.alloc(0x1c);
        e.mem.write(string + 4, b"abcdefgh\0");
        e.mem.set_u32(string + 0x14, 8);
        e.mem.set_u32(string + 0x18, 15);
        vec![string, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_control_copy_construct() {
    Diff::new(entry!(
        0x00aa_ec10,
        fancontrols::control_copy_construct(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0])])
    .setup(|e, _| {
        world(e);
        let source = e.mem.alloc(CONTROL_SIZE);
        e.mem.set_u32(source + 0x18, 3);
        e.mem.set_u32(source + 0x1c, 4);
        e.mem.set_u32(source + 0x20, 0x1234);
        let control = e.mem.alloc(CONTROL_SIZE);
        vec![control, source]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_control_advance() {
    Diff::new(entry!(
        0x00aa_ecb0,
        fancontrols::control_advance(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case: &Case| {
        world(e);
        let vector = e.mem.alloc(0x18);
        let block = e.mem.alloc(3 * CONTROL_SIZE);
        let proxy = e.mem.alloc(4);
        e.mem.set_u32(proxy, vector);
        e.mem.set_u32(vector + 0xc, block);
        e.mem.set_u32(vector + 0x10, block + 2 * CONTROL_SIZE);
        e.mem.set_u32(vector + 0x14, block + 3 * CONTROL_SIZE);
        let iterator = e.mem.alloc(8);
        e.mem.set_u32(iterator, proxy);
        e.mem.set_u32(iterator + 4, block);
        vec![iterator, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The player's file reader for `readFromFile`: every read succeeds (zero bytes) until
/// `fail_at` reads, norms are 4.0, the transpose answers its result, the product is native (its
/// matrices empty).
fn reader(e: &mut Engine, fail_at: usize) {
    world(e);
    iterators(e);
    let mut reads = 0usize;
    e.register_double(0x0040_8000, move |e, a| {
        reads += 1;
        if reads == fail_at {
            return Ret::default();
        }
        let zeros = vec![0u8; (a[2] * a[3]) as usize];
        e.mem.write(a[1], &zeros);
        1u32.into_ret()
    });
    e.register(0x0062_9ab0, |_, a| (a[0] + 4 * a[1]).into_ret());
    e.put_vtable(0x0090_b000, &[0, 0, 0, 0, 0x0040_8000]);
}

#[test]
fn facegen_fancontrols_read_from_file() {
    Diff::new(entry!(
        0x00aa_af10,
        fancontrols::read_from_file(Ptr<_>, Ptr<_>, u32) -> bool
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 41, 43, 101, 103]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ])
    .setup(|e, case: &Case| {
        reader(e, case.word(0) as usize);
        let file = e.mem.alloc(8);
        e.mem.set_u32(file, 0x0090_b000);
        let this = e.mem.alloc(0x1200);
        let table = e.mem.alloc(0x10);
        e.mem.set_u32(table, 1);
        e.mem.set_u32(table + 8, 2);
        vec![this, file, table]
    })
    .max_calls(400_000)
    .run()
    .assert_same();
}

/// A vector of controls at a fresh 0x18-byte object with `capacity` slots, `tags` controls in
/// it (each slot's first word).
fn control_vector(e: &mut Engine, tags: &[u32], capacity: u32) -> u32 {
    let vector = e.mem.alloc(0x18);
    e.mem.set_u32(vector, vector);
    let block = e.mem.alloc((capacity * CONTROL_SIZE).max(4));
    for (i, tag) in tags.iter().enumerate() {
        e.mem.set_u32(block + CONTROL_SIZE * i as u32, *tag);
    }
    e.mem.set_u32(vector + 0xc, block);
    e.mem
        .set_u32(vector + 0x10, block + CONTROL_SIZE * tags.len() as u32);
    e.mem
        .set_u32(vector + 0x14, block + CONTROL_SIZE * capacity);
    vector
}

#[test]
fn facegen_fancontrols_control_resize_default() {
    Diff::new(entry!(
        0x00aa_dde0,
        fancontrols::control_resize_default(Ptr<_>, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 3, 6])])
    .setup(|e, case: &Case| {
        world(e);
        e.register(CONTROL_ITERATORS_DIFFER, |e, a| {
            u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
        });
        let vector = control_vector(e, &[1, 2], 4);
        vec![vector, case.word(1)]
    })
    .max_calls(200_000)
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_control_resize_entry() {
    Diff::new(entry!(
        0x00aa_df50,
        fancontrols::control_resize_entry(Ptr<_>, u32, fancontrols::Words<15>)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        e.register(CONTROL_ITERATORS_DIFFER, |e, a| {
            u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
        });
        let vector = control_vector(e, &[1, 2], 4);
        let mut words = vec![vector, case.word(1)];
        words.extend((7..22).map(|i| i + case.word(1)));
        words
    })
    .max_calls(200_000)
    .run()
    .assert_same();
}

/// The scenarios of `control_insert_n`: (controls, capacity, where, count).
const INSERT_SCENARIOS: [(u32, u32, u32, u32); 5] = [
    (2, 2, 1, 1),           // past the capacity: a new block
    (2, 8, 0, 1),           // in place, the tail moved up
    (2, 8, 2, 2),           // in place at the end: copies fill the gap
    (2, 8, 1, 0),           // nothing
    (2, 8, 1, 0x0444_4444), // past the maximum: the length throw
];

#[test]
fn facegen_fancontrols_control_insert_n() {
    Diff::new(entry!(
        0x00aa_e3a0,
        fancontrols::control_insert_n(Ptr<_>, u32, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let (controls, capacity, where_, count) = INSERT_SCENARIOS[case.word(0) as usize];
        let vector = control_vector(e, &[1, 2][..controls as usize], capacity);
        let first = e.mem.u32(vector + 0xc);
        let value = e.mem.alloc(CONTROL_SIZE);
        e.mem.set_u32(value, 9);
        e.mem.set_u32(value + 0x18, 2);
        e.mem.set_u32(value + 0x1c, 1);
        vec![vector, 0, first + where_ * CONTROL_SIZE, count, value]
    })
    .max_calls(200_000)
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_control_erase() {
    Diff::new(entry!(
        0x00aa_e200,
        fancontrols::control_erase(Ptr<_>, Ptr<_>, u32, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        e.register(CONTROL_ITERATORS_DIFFER, |e, a| {
            u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
        });
        let vector = control_vector(e, &[1, 2, 3], 4);
        e.mem.set_u32(vector, 0x77);
        let first = e.mem.u32(vector + 0xc);
        let result = e.mem.alloc(8);
        vec![
            vector,
            result,
            0,
            first + case.word(3).min(2) * CONTROL_SIZE,
            0,
            first + 2 * CONTROL_SIZE,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_matrix_subtract() {
    Diff::new(entry!(
        0x00aa_ed70,
        fancontrols::matrix_subtract(Ptr<_>, u32, Ptr<_>) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0]), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        world(e);
        let a = new_matrix(e, 1, 2, 2, 1);
        let b = new_matrix(e, 1, 2, 2, 7);
        if case.word(2) == 1 {
            e.mem.set_u32(b + 0x18, 2);
        }
        e.register(MAKE_ITERATOR, |e, a| {
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        e.register(ITERATORS_DIFFER, |e, a| {
            u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
        });
        e.register(DEREFERENCE_CHECKED, |e, a| e.mem.u32(a[0] + 4).into_ret());
        e.register(PRE_INCREMENT, |e, a| {
            let pointer = e.mem.u32(a[0] + 4);
            e.mem.set_u32(a[0] + 4, pointer + 4);
            Ret::default()
        });
        let result = e.mem.alloc(0x20);
        vec![a, result, b]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_control_uninit_copy() {
    Diff::new(entry!(
        0x00aa_f7e0,
        fancontrols::control_uninit_copy(u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let source = e.mem.alloc(3 * CONTROL_SIZE);
        for i in 0..9u32 {
            e.mem.set_u32(source + 4 * i, i + 1);
        }
        let destination = e.mem.alloc(3 * CONTROL_SIZE);
        vec![
            source,
            source + case.word(1) * CONTROL_SIZE,
            destination,
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_control_uninit_copy_at() {
    Diff::new(entry!(
        0x00aa_fa30,
        fancontrols::control_uninit_copy_at(u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let source = e.mem.alloc(3 * CONTROL_SIZE);
        for i in 0..9u32 {
            e.mem.set_u32(source + 4 * i, i + 1);
        }
        let destination = e.mem.alloc(3 * CONTROL_SIZE);
        vec![
            source,
            source + case.word(1) * CONTROL_SIZE,
            destination,
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_control_fill_copies() {
    Diff::new(entry!(
        0x00aa_f8a0,
        fancontrols::control_fill_copies(u32, u32, u32, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let destination = e.mem.alloc(3 * CONTROL_SIZE);
        let value = e.mem.alloc(CONTROL_SIZE);
        e.mem.set_u32(value, 7);
        vec![destination, case.word(1), value, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_matrix_subtract_assign() {
    Diff::new(entry!(
        0x00aa_ef90,
        fancontrols::matrix_subtract_assign(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        world(e);
        let a = new_matrix(e, 1, 2, 2, 1);
        let b = new_matrix(e, 1, 2, 2, 7);
        if case.word(1) == 1 {
            e.mem.set_u32(b + 0x18, 2);
        }
        e.register(MAKE_ITERATOR, |e, a| {
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        e.register(MATRIX_CONST_BEGIN, |e, a| {
            let first = e.mem.u32(a[0] + 0xc);
            e.mem.set_u32(a[1], a[0]);
            e.mem.set_u32(a[1] + 4, first);
            Ret::default()
        });
        e.register(ITERATORS_DIFFER, |e, a| {
            u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
        });
        e.register(DEREFERENCE_CHECKED, |e, a| e.mem.u32(a[0] + 4).into_ret());
        e.register(PRE_INCREMENT, |e, a| {
            let pointer = e.mem.u32(a[0] + 4);
            e.mem.set_u32(a[0] + 4, pointer + 4);
            Ret::default()
        });
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_matrix_block() {
    Diff::new(entry!(
        0x00aa_f110,
        fancontrols::matrix_block(Ptr<_>, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let source = new_matrix(e, 3, 3, 12, 3);
        let result = e.mem.alloc(0x20);
        vec![
            source,
            result,
            case.word(2).min(2),
            case.word(3).min(2),
            case.word(4).min(2),
            case.word(5).min(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_matrix_stack() {
    const SHAPES: [(u32, u32, u32, u32); 5] = [
        (1, 2, 2, 2),
        (2, 2, 1, 2),
        (0, 2, 2, 2), // top empty
        (2, 2, 0, 0), // bottom empty
        (1, 2, 2, 1), // different columns: the assert
    ];
    Diff::new(entry!(
        0x00aa_f330,
        fancontrols::matrix_stack(u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let (tr, tc, br, bc) = SHAPES[case.word(0) as usize];
        let top = new_matrix(e, tr, tc, tr * tc, 1);
        let bottom = new_matrix(e, br, bc, br * bc, 2);
        let result = e.mem.alloc(0x20);
        vec![result, top, bottom]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_control_assign_range() {
    Diff::new(entry!(
        0x00aa_f6f0,
        fancontrols::control_assign_range(u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2]), Input::Of(&[0])])
    .setup(|e, case: &Case| {
        world(e);
        let block = e.mem.alloc(3 * CONTROL_SIZE);
        let value = e.mem.alloc(CONTROL_SIZE);
        e.mem.set_u32(value, 7);
        let count = case.word(1).min(2);
        vec![block, block + count * CONTROL_SIZE, value]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_control_move_range() {
    Diff::new(entry!(
        0x00aa_f750,
        fancontrols::control_move_range(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let source = e.mem.alloc(3 * CONTROL_SIZE);
        let destination = e.mem.alloc(3 * CONTROL_SIZE);
        let count = case.word(1).min(2);
        vec![source, source + count * CONTROL_SIZE, destination, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_control_copy_backward_range() {
    Diff::new(entry!(
        0x00aa_f860,
        fancontrols::control_copy_backward_range(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0, 1, 0x1ff, 0xffff_ffff]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let block = e.mem.alloc(3 * CONTROL_SIZE);
        vec![
            block,
            block + CONTROL_SIZE,
            block + 2 * CONTROL_SIZE,
            case.word(3),
            9,
            9,
        ]
    })
    .run()
    .assert_same();
}

/// The matrix iterators as doubles: begin and end write the vector's first and last into the
/// iterator's +4, the compare looks at +4, the dereference answers it, and the increments move it.
fn iterators(e: &mut Engine) {
    e.register(MATRIX_BEGIN, |e, a| {
        e.mem.set_u32(a[1] + 4, e.mem.u32(a[0] + 0xc));
        Ret::default()
    });
    e.register(MATRIX_END, |e, a| {
        e.mem.set_u32(a[1] + 4, e.mem.u32(a[0] + 0x10));
        a[1].into_ret()
    });
    e.register(ITERATORS_DIFFER, |e, a| {
        u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
    });
    e.register(DEREFERENCE, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register(POST_INCREMENT, |e, a| {
        let pointer = e.mem.u32(a[0] + 4);
        e.mem.set_u32(a[0] + 4, pointer + 4);
        Ret::default()
    });
    e.register(MAKE_ITERATOR, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register(MATRIX_CONST_BEGIN, |e, a| {
        let first = e.mem.u32(a[0] + 0xc);
        e.mem.set_u32(a[1], a[0]);
        e.mem.set_u32(a[1] + 4, first);
        Ret::default()
    });
    e.register(DEREFERENCE_CHECKED, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register(PRE_INCREMENT, |e, a| {
        let pointer = e.mem.u32(a[0] + 4);
        e.mem.set_u32(a[0] + 4, pointer + 4);
        Ret::default()
    });
}

#[test]
fn facegen_fancontrols_set_control() {
    Diff::new(entry!(
        0x00aa_bf30,
        fancontrols::set_control(Ptr<_>, i32, i32, i32, f32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 5]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::F32,
        Input::Of(&[0]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        iterators(e);
        let this = e.mem.alloc(0x1200);
        e.mem.set_u8(this, case.word(0) as u8);
        for group in 0..6u32 {
            for first in 0..2u32 {
                for second in 0..2u32 {
                    let control = this + ATTRIBUTES + group * 0xa0 + first * 0x50 + second * 0x28;
                    e.mem
                        .set_f32(control + 0x24, (first + second + group) as f32 * 0.5);
                }
            }
        }
        for i in 0..4u32 {
            e.mem
                .set_f32(this + INVERSE_COVARIANCE + 4 * i, 1.0 + i as f32);
        }
        let table = e.mem.alloc(0x80);
        vec![
            this,
            case.word(1),
            case.word(2),
            case.word(3),
            case.f32(4).to_bits(),
            table,
        ]
    })
    .max_calls(200_000)
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_set_column() {
    Diff::new(entry!(
        0x00aa_c170,
        fancontrols::set_column(Ptr<_>, i32, i32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 1]),
        Input::Of(&[0]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        iterators(e);
        let this = e.mem.alloc(0x1200);
        e.mem.set_u8(this, case.word(0) as u8);
        for group in 0..6u32 {
            for first in 0..2u32 {
                for second in 0..2u32 {
                    let control = this + ATTRIBUTES + group * 0xa0 + first * 0x50 + second * 0x28;
                    e.mem
                        .set_f32(control + 0x24, (first + second + group) as f32 * 0.5);
                }
            }
        }
        for i in 0..4u32 {
            e.mem
                .set_f32(this + INVERSE_COVARIANCE + 4 * i, 1.0 + i as f32);
        }
        let values = e.mem.alloc(8);
        e.mem.set_f32(values, 100.0);
        e.mem.set_f32(values + 4, -10.0);
        let table = e.mem.alloc(0x80);
        vec![this, case.word(1), case.word(2), values, table]
    })
    .max_calls(200_000)
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_table_value() {
    Diff::new(entry!(
        0x00aa_c3f0,
        fancontrols::table_value(Ptr<_>, i32, i32, i32, u32) -> f32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        iterators(e);
        let this = e.mem.alloc(0x1200);
        e.mem.set_u8(this, case.word(0) as u8);
        for group in 0..6u32 {
            for k in 0..2u32 {
                let mean = this + 4 + group * 0xa0 + 0x20 * k;
                matrix_at(e, mean, 2, 2, 4, group + k + 1);
            }
        }
        let table = e.mem.alloc(0x100);
        for k in 0..4u32 {
            let matrix = table + 0x20 * k;
            e.mem.set_u32(matrix + 0x18, 2);
            e.mem.set_u32(matrix + 0x1c, 2);
            let block = e.mem.alloc(8);
            e.mem.set_u32(matrix + 0xc, block);
            e.mem.set_u32(matrix + 0x10, block + 8);
        }
        vec![this, case.word(1), case.word(2), case.word(3), table]
    })
    .max_calls(200_000)
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_set_table_value() {
    Diff::new(entry!(
        0x00aa_c820,
        fancontrols::set_table_value(Ptr<_>, i32, i32, i32, f32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::F32,
    ])
    .setup(|e, case: &Case| {
        world(e);
        iterators(e);
        let this = e.mem.alloc(0x1200);
        e.mem.set_u8(this, case.word(0) as u8);
        for group in 0..6u32 {
            for k in 0..2u32 {
                let mean = this + 4 + group * 0xa0 + 0x20 * k;
                matrix_at(e, mean, 2, 2, 4, group + k + 1);
            }
        }
        let table = e.mem.alloc(0x100);
        for k in 0..4u32 {
            let matrix = table + 0x20 * k;
            e.mem.set_u32(matrix + 0x18, 4);
            e.mem.set_u32(matrix + 0x1c, 1);
            let block = e.mem.alloc(16);
            e.mem.set_u32(matrix + 0xc, block);
            e.mem.set_u32(matrix + 0x10, block + 16);
        }
        vec![
            this,
            case.word(1),
            case.word(2),
            case.word(3),
            case.f32(4).to_bits(),
            table,
        ]
    })
    .max_calls(200_000)
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_race_offset_value() {
    Diff::new(entry!(
        0x00aa_cdb0,
        fancontrols::race_offset_value(Ptr<_>, i32, i32, u32) -> f32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 5]),
        Input::Of(&[0, 1, 2, 5]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let this = e.mem.alloc(0x1200);
        e.mem.set_u8(this, case.word(0) as u8);
        for group in 0..6u32 {
            for other in 0..5u32 {
                if group == other {
                    continue;
                }
                let control = this + 0x644 + group * 0x168 + other * 0x48;
                e.mem.set_f32(control + 0x44, 0.25);
            }
        }
        let table = e.mem.alloc(0x80);
        vec![this, case.word(1), case.word(2), table]
    })
    .max_calls(200_000)
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_set_race_offset() {
    Diff::new(entry!(
        0x00aa_cf40,
        fancontrols::set_race_offset(Ptr<_>, i32, i32, f32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 5]),
        Input::Of(&[0, 1, 2]),
        Input::F32,
    ])
    .setup(|e, case: &Case| {
        world(e);
        let this = e.mem.alloc(0x1200);
        e.mem.set_u8(this, case.word(0) as u8);
        for group in 0..6u32 {
            for other in 0..5u32 {
                if group == other {
                    continue;
                }
                let control = this + 0x644 + group * 0x168 + other * 0x48;
                e.mem.set_f32(control + 0x44, 0.25);
                e.mem.set_f32(control + 0x40, 0.5);
            }
        }
        let table = e.mem.alloc(0x80);
        vec![
            this,
            case.word(1),
            case.word(2),
            case.f32(3).to_bits(),
            table,
        ]
    })
    .max_calls(200_000)
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_random_group() {
    Diff::new(entry!(
        0x00aa_d140,
        fancontrols::random_group(Ptr<_>, i32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 5])])
    .setup(|e, case: &Case| {
        world(e);
        let this = e.mem.alloc(0x1200);
        e.mem.set_u8(this, case.word(0) as u8);
        for k in 0..2u32 {
            let mean = this + 4 + 0x20 * k;
            matrix_at(e, mean, 2, 2, 4, k + 1);
        }
        let table = e.mem.alloc(0x80);
        for k in 0..4u32 {
            matrix_at(e, table + 0x20 * k, 1, 2, 2, k + 1);
        }
        vec![this, case.word(1), table]
    })
    .max_calls(300_000)
    .run()
    .assert_same();
}

/// The world of the two offset randomizers: a source table of 1 by 2 matrices and an empty
/// destination table.
fn offsets_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let source = e.mem.alloc(0x80);
    let destination = e.mem.alloc(0x80);
    for k in 0..4u32 {
        matrix_at(e, source + 0x20 * k, 1, 2, 2, k + 1);
    }
    let this = e.mem.alloc(4);
    vec![this, case.f32(1).to_bits(), source, destination]
}

#[test]
fn facegen_fancontrols_random_offsets() {
    Diff::new(entry!(
        0x00aa_d500,
        fancontrols::random_offsets(Ptr<_>, f32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0]), Input::F32])
    .setup(offsets_setup)
    .max_calls(200_000)
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_random_offsets_column() {
    Diff::new(entry!(
        0x00aa_d6b0,
        fancontrols::random_offsets_column(Ptr<_>, f32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0]), Input::F32])
    .setup(offsets_setup)
    .max_calls(200_000)
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_reflect() {
    Diff::new(entry!(0x00aa_d890, fancontrols::reflect(Ptr<_>, i32, u32)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 6])])
        .setup(|e, case: &Case| {
            world(e);
            iterators(e);
            let this = e.mem.alloc(0x1200);
            e.mem.set_u8(this, case.word(0) as u8);
            let table = e.mem.alloc(0x80);
            for k in 0..4u32 {
                matrix_at(e, table + 0x20 * k, 1, 2, 2, k + 1);
            }
            vec![this, case.word(1), table]
        })
        .max_calls(200_000)
        .run()
        .assert_same();
}

#[test]
fn facegen_fancontrols_tween() {
    const WEIGHTS: [u32; 5] = [
        0xbf80_0000, // -1.0
        0x0000_0000, // 0.0
        0x3e80_0000, // 0.25
        0x4000_0000, // 2.0
        0x7fc0_0000, // NaN
    ];
    Diff::new(entry!(
        0x00aa_dac0,
        fancontrols::tween(Ptr<_>, i32, i32, f32, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&WEIGHTS),
    ])
    .setup(|e, case: &Case| {
        world(e);
        iterators(e);
        let this = e.mem.alloc(0x1200);
        e.mem.set_u8(this, case.word(0) as u8);
        for group in 0..6u32 {
            for k in 0..2u32 {
                let mean = this + 4 + group * 0xa0 + 0x20 * k;
                matrix_at(e, mean, 2, 2, 4, group + k + 1);
            }
        }
        let a = e.mem.alloc(0x100);
        let b = e.mem.alloc(0x100);
        let out = e.mem.alloc(0x100);
        for table in [a, b, out] {
            for k in 0..4u32 {
                matrix_at(e, table + 0x20 * k, 4, 1, 4, k + 1);
            }
        }
        vec![this, case.word(1), case.word(2), case.word(3), a, b, out]
    })
    .max_calls(400_000)
    .run()
    .assert_same();
}

#[test]
fn facegen_fancontrols_matrix_times_vector() {
    const VALUES: [[f32; 6]; 3] = [
        [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
        [0.0, -0.0, 1e30, -1e30, 0.5, -2.0],
        [f32::INFINITY, f32::NAN, -1.0, 2.0, 0.0, 0.0],
    ];
    Diff::new(entry!(
        0x00aa_f2b0,
        fancontrols::matrix_times_vector(u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        let values = VALUES[case.word(0) as usize];
        let matrix = e.mem.alloc(16);
        let vector = e.mem.alloc(8);
        for i in 0..4u32 {
            e.mem.set_f32(matrix + 4 * i, values[i as usize]);
        }
        for i in 0..2u32 {
            e.mem.set_f32(vector + 4 * i, values[4 + i as usize]);
        }
        let result = e.mem.alloc(8);
        vec![result, matrix, vector]
    })
    .run()
    .assert_same();
}
