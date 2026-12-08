//! The FaceGen controls (`FanCtl` files, FanGen controls) (fgG): `FanGenCtlsGrpC` (Xbox PDB), the
//! control groups the race menu's sliders and the face presets read and set a face's shape with,
//! and the vector of its 0x3C-byte linear controls (a `FR2MatrixVTC<float>` and its label string at
//! +0x20), `fancontrols.obj` with its two copies (`run_00aaf9a0`, `run_00aafa80`):
//! - the group set's `readFromFile` (`00aaaf10`), a control's value and its setters (`00aabdb0`,
//!   `00aabf30`, `00aac170`), a value read back from a table of matrices and its setter (`00aac3f0`,
//!   `00aac820`), a race offset's value and setter (`00aacdb0`, `00aacf40`), the random face
//!   (`00aad140`, `00aad500`, `00aad6b0`), `reflect` (`00aad890`) and `tween` (`00aadac0`), the
//!   2x2 inverse and product (`00aadd20`, `00aaf2b0`);
//! - the linear control vector: `resize` (`00aadde0`, `00aadf50`), `_Insert_n` (`00aae3a0`),
//!   `erase` (`00aae200`), the iterator's `+=` (`00aaecb0`), the control's default and copy
//!   constructors (`00aade20`, `00aaec10`) and the copies and fills over controls (`00aaf6f0`..
//!   `00aafa80`).
//!
//! The matrix operations they use are [`super::matrix`]'s, called directly; `operator[]`
//! (`0060b370`) is the in-place [`matrix::row_view`]. Everything else (the norm, transpose and
//! `+=` of `run_006586c0`, the vector's storage, the label strings, the binary file's read, the
//! random draw, `fr2Assert`, the C runtime) is called by address as the exe calls it, from the
//! frames the exe gives it.
//!
//! **Floats.** As [`super::matrix`]'s: each step is the exe's x87 instruction at the running
//! thread's precision, stored where the exe stores it.

use super::matrix;
use engine_core::abi::{Arg, Words};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The vector's first and last element (+0xC, +0x10), its capacity's end (+0x14) and its
/// allocator (+0x8); a matrix's row and column counts (+0x18, +0x1C).
const VECTOR_FIRST: u32 = 0xc;
const VECTOR_LAST: u32 = 0x10;
const VECTOR_END: u32 = 0x14;
const VECTOR_ALLOCATOR: u32 = 0x8;
const MATRIX_ROWS: u32 = 0x18;
const MATRIX_COLUMNS: u32 = 0x1c;
/// The linear control's size and its label.
const CONTROL_SIZE: u32 = 0x3c;
const CONTROL_LABEL: u32 = 0x20;
/// The most linear controls a vector holds (`max_size()`).
const CONTROL_MAXIMUM: u32 = 0x0444_4444;

/// `fr2Assert` (`00aafb90`, `cdecl`: source file name, line) and the `FanControls` source file's name
/// (`010a2c5c`).
const FR2_ASSERT: u32 = 0x00aa_fb90;
const FAN_CONTROLS_SOURCE: u32 = 0x010a_2c5c;
/// `_invalid_parameter_noinfo`.
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// The memory manager's free (`00aa4060`, `thiscall` on `011f6238`, the block).
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
/// The label string's tidy (`0044a730`: `(0, 0)` empties, `(1, 0)` destroys), its assign from part
/// of another (`0044a580`: source, offset, count), its copy constructor (`0044a500`) and `npos`.
const STRING_TIDY: u32 = 0x0044_a730;
const STRING_ASSIGN: u32 = 0x0044_a580;
const STRING_COPY: u32 = 0x0044_a500;
const STRING_NPOS: u32 = 0x0101_73f0;
/// The matrix's vector constructor (`00449fd0`), its resize with a float (`0060b410`), the
/// control's matrix init after the counts (`0044a0a0`), the zeroing of a matrix (`0060b3b0`), the
/// float vector's tidy (`0065f240`) and its proxy's free (`0065d6e0`), all `thiscall`. The matrix
/// destructor (`00449680`) is typed: `matrix::matrix_drop`.
const VECTOR_CONSTRUCT: u32 = 0x0044_9fd0;
const VECTOR_RESIZE_WITH: u32 = 0x0060_b410;
const CONTROL_MATRIX_INIT: u32 = 0x0044_a0a0;
const MATRIX_CLEAR: u32 = 0x0060_b3b0;
const FLOAT_VECTOR_TIDY: u32 = 0x0065_f240;
const VECTOR_FREE_PROXY: u32 = 0x0065_d6e0;
/// `run_006586c0`'s matrix helpers: the element-wise `+=` (`006586c0`: the other), the transpose
/// (`006587a0`: the result; answers it) and the norm (`006588a0`; `ST0`), all `thiscall`.
const MATRIX_ADD_ASSIGN: u32 = 0x0065_86c0;
const MATRIX_TRANSPOSE: u32 = 0x0065_87a0;
const MATRIX_NORM: u32 = 0x0065_88a0;
/// The C runtime's `sqrt(double)` (`00ec6054`; `ST0`) and `memset` (`00ec61c0`).
const SQRT: u32 = 0x00ec_6054;
const MEMSET: u32 = 0x00ec_61c0;
/// A normally distributed random number (`00ac6360`, no arguments; `ST0`).
const RANDOM_NORMAL: u32 = 0x00ac_6360;
/// The binary file's `read` (vtable slot +0x10: buffer, element size, count).
const FILE_READ: u32 = 0x10;
/// The smallest norm `readFromFile` takes without asserting (`double` 0.001).
const NORM_THRESHOLD: u32 = 0x0101_e788;
/// The clamp bounds of the control setters: lower `15.0` and `-4.0`, upper `65.0` and `4.0`
/// (floats).
const LOWER_BOUND_0: u32 = 0x0101_e580;
const LOWER_BOUND_1: u32 = 0x0107_7848;
const UPPER_BOUND_0: u32 = 0x0102_243c;
const UPPER_BOUND_1: u32 = 0x0101_e570;
/// `double` 0.01, 0.0, 1.0, 2.0 and 1.5; `float` 0.01, -1.0 and 2.0.
const SMALLEST_VALUE: u32 = 0x0101_6408;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_ONE_AND_A_HALF: u32 = 0x0101_6ff0;
const SMALLEST_VALUE_FLOAT: u32 = 0x0101_3ea4;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const FLOAT_TWO: u32 = 0x0101_62c0;
/// The linear control's destructor (`006593e0`) and scalar deleting destructor (`00659380`:
/// flags), the controls' allocation (`00658c10`, `cdecl`: count, hint), the control iterators'
/// compare (`00ac0460`, `thiscall`: the other; not 0 when they differ) and the vector's length
/// throw (`0065f640`).
const CONTROL_DESTRUCT: u32 = 0x0065_93e0;
const CONTROL_DELETING_DESTRUCT: u32 = 0x0065_9380;
const CONTROL_ALLOCATE: u32 = 0x0065_8c10;
const CONTROL_ITERATORS_DIFFER: u32 = 0x00ac_0460;
const THROW_LENGTH: u32 = 0x0065_f640;

/// `FanGenCtlsGrpC` (Xbox PDB) on PC, 0x106C bytes: `initialized` (+0), `distrib` (+0x04, five
/// distributions of 0xA0 bytes), `attr` (+0x324, five groups of 2x2 linear controls of 0x28 bytes:
/// a matrix, its inverse norm +0x20 and its offset +0x24), `race` (+0x644, 5x5 race offset controls
/// of 0x48 bytes: two matrices, the inverse norm sum +0x40 and an offset +0x44), `basis` (+0xD4C,
/// five groups of two pairs of matrices) and `invAttCov` (+0xFCC, five groups of two 2x2 float
/// matrices).
const ATTRIBUTES: u32 = 0x324;
const RACE_OFFSETS: u32 = 0x644;
const BASIS: u32 = 0xd4c;
const INVERSE_COVARIANCE: u32 = 0xfcc;

/// A linear control passed by value: its fifteen words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlWords(pub [u32; 15]);

impl Arg for ControlWords {
    const WORDS: usize = 15;

    fn take(words: &[u32], cursor: &mut usize) -> Self {
        Self(core::array::from_fn(|_| u32::take(words, cursor)))
    }

    fn put(self, words: &mut Vec<u32>) {
        words.extend_from_slice(&self.0);
    }

    fn put_words(self, words: &mut Words) {
        words.extend_from_slice(&self.0);
    }
}

/// `fr2Assert(FanControls, line)`.
fn assert_line(e: &mut Engine, line: u32) {
    e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, line]);
}

/// `file.read(buffer, size, count)`.
fn file_read(e: &mut Engine, file: Ptr, buffer: u32, size: u32, count: u32) -> bool {
    e.vcall(file.addr(), FILE_READ, &args![buffer, size, count])
        .u8()
        != 0
}

/// Sets a matrix's counts and resizes its floats to `count` zeros (`0060b410`).
fn shape_matrix(e: &mut Engine, matrix: u32, rows: u32, columns: u32, count: u32) {
    e.mem.set_u32(matrix + MATRIX_ROWS, rows);
    e.mem.set_u32(matrix + MATRIX_COLUMNS, columns);
    e.call(VECTOR_RESIZE_WITH, &args![matrix, count, x87_store32(0.0)]);
}

/// Frees a temporary matrix: its floats (`0065f240`) and its proxy (the memory manager).
fn free_temporary(e: &mut Engine, matrix: u32) {
    e.call(FLOAT_VECTOR_TIDY, &args![matrix]);
    let proxy = e.mem.u32(matrix);
    e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, proxy]);
}

/// Frees a temporary matrix through its floats (`0065f240`) and its proxy (`0065d6e0`).
fn release_temporary(e: &mut Engine, matrix: u32) {
    e.call(FLOAT_VECTOR_TIDY, &args![matrix]);
    e.call(VECTOR_FREE_PROXY, &args![matrix]);
}

/// The matrix product `this * other` into `result` ([`matrix::product`]), answering `result`.
fn product(e: &mut Engine, this: u32, result: u32, other: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_8360,
        matrix::product(e, Ptr::new(this), Ptr::new(result), Ptr::new(other))
    )
    .addr()
}

/// The matrix times a float into `result` ([`matrix::times`]; the float's bits), answering
/// `result`.
fn times(e: &mut Engine, this: u32, result: u32, factor: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_8260,
        matrix::times(e, Ptr::new(this), Ptr::new(result), f32::from_bits(factor))
    )
    .addr()
}

/// `this = source` ([`matrix::assign`]).
fn assign(e: &mut Engine, this: u32, source: u32) {
    typed_call!(
        super::FAMILY,
        0x0065_81e0,
        matrix::assign(e, Ptr::new(this), Ptr::new(source))
    );
}

/// `this + other` into `result` ([`matrix::add`]), answering `result`.
fn sum(e: &mut Engine, this: u32, result: u32, other: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0065_8500,
        matrix::add(e, Ptr::new(this), result, other)
    )
}

/// `this - other` into `result` ([`matrix::subtract`]), answering `result`.
fn difference(e: &mut Engine, this: u32, result: u32, other: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00aa_ed70,
        matrix::subtract(e, Ptr::new(this), result, Ptr::new(other))
    )
}

/// `this -= other` ([`matrix::subtract_assign`]).
fn subtract_assign(e: &mut Engine, this: u32, other: u32) {
    typed_call!(
        super::FAMILY,
        0x00aa_ef90,
        matrix::subtract_assign(e, Ptr::new(this), Ptr::new(other))
    );
}

/// `this *= scale` ([`matrix::scale_assign`]; the float's bits).
fn scale_assign(e: &mut Engine, this: u32, scale: u32) {
    typed_call!(
        super::FAMILY,
        0x0065_8650,
        matrix::scale_assign(e, Ptr::new(this), f32::from_bits(scale))
    );
}

/// A matrix's norm through `sqrt`: the norm (`006588a0`) stored as a float, passed as a `double`
/// to `sqrt`, and the result stored as a float; it asserts (`fr2Assert(FanControls, line)`)
/// unless the result is above 0.001.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe's flag test.
fn checked_norm(e: &mut Engine, matrix: u32, line: u32) -> u32 {
    let squared = x87_store32(e.call(MATRIX_NORM, &args![matrix]).f64());
    let root = e.call(SQRT, &args![x87_load32(squared)]).f64();
    let norm = x87_quiet_bits(x87_store32(root));
    let threshold: f64 = e.global(NORM_THRESHOLD);
    if !(x87_load32(norm) > threshold) {
        assert_line(e, line);
    }
    norm
}

// Typed from 00aaaf10
/// `FanGenCtlsGrpC::readFromFile` (Xbox PDB; `thiscall`: the binary file and the 2x2 count table
/// `n`, whose first column `n[k][0]` gives the sizes). Any failed read answers false.
/// 1. For each group and each 2x2 linear control: a 1 x `n[j][0]` matrix of zeros, its floats and
///    its offset (+0x24) read, and the inverse of its norm stored (+0x20).
/// 2. For each pair of different groups: two 1 x `n[k][0]` matrices read, their norms summed, the
///    offset (+0x44) read and the inverse of the sum stored (+0x40).
/// 3. For each group's distribution: two `n[k][0]` x 1 matrices, a square matrix of the total size
///    (`n[0][0] + n[1][0]`) and two `n[k][0]` square matrices, all read.
/// 4. For each group and control `i`: the basis' first matrix becomes control `[0][i]` over its
///    norm (`sqrt`, asserting unless above 0.001; [`matrix::divide`], [`matrix::assign`]); the
///    second becomes control `[1][i]` minus the first times the first float of `[1][i] *
///    transpose(first)` (`006587a0`, [`matrix::product`], [`matrix::times`],
///    [`matrix::subtract`]), then is divided by its own norm (line 0x98; [`matrix::scale_assign`]
///    with the inverse). Every temporary is freed.
/// 5. A constant-true check (`fr2Assert` at line 0xa1 never runs). For each group and control
///    `i`, the 2x2 matrix of first floats of `[a][i] * transpose([b][i])` is summed into
///    `invAttCov` and replaced by its inverse ([`inverse_2x2`]).
///
/// Then `initialized` is set and the answer is true.
pub fn read_from_file(e: &mut Engine, this: Ptr, file: Ptr, table: u32) -> bool {
    let base = this.addr();
    let size_at = |e: &Engine, k: u32| e.mem.u32(table + k * 8);
    e.with_stack(0x100, |e, locals| {
        let out = locals.addr();
        let first_temporary = locals.addr() + 0x20;
        let second_temporary = locals.addr() + 0x40;
        let third_temporary = locals.addr() + 0x60;
        let fourth_temporary = locals.addr() + 0x80;
        let fifth_temporary = locals.addr() + 0xa0;
        let inverse = locals.addr() + 0xc0;
        let attribute = |group: u32, row: u32, column: u32| {
            base + ATTRIBUTES + group * 0xa0 + row * 0x50 + column * 0x28
        };
        for group in 0..5u32 {
            for row in 0..2u32 {
                for column in 0..2u32 {
                    let size = size_at(e, column);
                    let control = attribute(group, row, column);
                    shape_matrix(e, control, 1, size, size);
                    let floats = matrix::row_view(e, control, out, 0);
                    let count = size_at(e, column);
                    if !file_read(e, file, floats, 4, count) {
                        return false;
                    }
                    if !file_read(e, file, control + 0x24, 4, 1) {
                        return false;
                    }
                    let norm = e.call(MATRIX_NORM, &args![control]).f64();
                    e.mem
                        .set_u32(control + 0x20, x87_store32(x87_div(1.0, norm)));
                }
            }
        }
        for group in 0..5u32 {
            for other in 0..5u32 {
                if other == group {
                    continue;
                }
                let offsets = base + RACE_OFFSETS + group * 0x168 + other * 0x48;
                let mut sum = x87_store32(0.0);
                for k in 0..2u32 {
                    let size = size_at(e, k);
                    let control = offsets + k * 0x20;
                    shape_matrix(e, control, 1, size, size);
                    let floats = matrix::row_view(e, control, out, 0);
                    let count = size_at(e, k);
                    if !file_read(e, file, floats, 4, count) {
                        return false;
                    }
                    let norm = e.call(MATRIX_NORM, &args![control]).f64();
                    sum = x87_store32(x87_add(norm, x87_m32(sum)));
                }
                if !file_read(e, file, offsets + 0x44, 4, 1) {
                    return false;
                }
                let reciprocal = x87_div(1.0, x87_load32(sum));
                e.mem.set_u32(offsets + 0x40, x87_store32(reciprocal));
            }
        }
        let total = size_at(e, 0).wrapping_add(size_at(e, 1));
        for group in 0..5u32 {
            let distribution = base + 4 + group * 0xa0;
            for k in 0..2u32 {
                let size = size_at(e, k);
                let mean = distribution + k * 0x20;
                shape_matrix(e, mean, size, 1, size);
                let floats = matrix::row_view(e, mean, out, 0);
                if !file_read(e, file, floats, 4, size) {
                    return false;
                }
            }
            let covariance = base + 0x44 + group * 0xa0;
            shape_matrix(e, covariance, total, total, total.wrapping_mul(total));
            let floats = matrix::row_view(e, covariance, out, 0);
            if !file_read(e, file, floats, 4, total.wrapping_mul(total)) {
                return false;
            }
            for k in 0..2u32 {
                let size = size_at(e, k);
                let block = distribution + 0x60 + k * 0x20;
                shape_matrix(e, block, size, size, size.wrapping_mul(size));
                let floats = matrix::row_view(e, block, out, 0);
                if !file_read(e, file, floats, 4, size.wrapping_mul(size)) {
                    return false;
                }
            }
        }
        for group in 0..5u32 {
            for control_index in 0..2u32 {
                let control = base + ATTRIBUTES + group * 0xa0 + control_index * 0x28;
                let basis = base + BASIS + group * 0x80 + control_index * 0x40;
                let norm = checked_norm(e, control, 0x90);
                let divided = typed_call!(
                    super::FAMILY,
                    0x00aa_dda0,
                    matrix::divide(e, Ptr::new(control), first_temporary, f32::from_bits(norm))
                );
                assign(e, basis, divided);
                e.call(FLOAT_VECTOR_TIDY, &args![first_temporary]);
                e.call(VECTOR_FREE_PROXY, &args![first_temporary]);
                let transposed = e
                    .call(MATRIX_TRANSPOSE, &args![basis, second_temporary])
                    .u32();
                let made = product(e, control + 0x50, third_temporary, transposed);
                let floats = matrix::row_view(e, made, out, 0);
                let projection = x87_quiet_bits(e.mem.u32(floats));
                free_temporary(e, third_temporary);
                free_temporary(e, second_temporary);
                let scaled = times(e, basis, fourth_temporary, x87_quiet_bits(projection));
                let rest = difference(e, control + 0x50, fifth_temporary, scaled);
                assign(e, basis + 0x20, rest);
                free_temporary(e, fifth_temporary);
                free_temporary(e, fourth_temporary);
                let norm = checked_norm(e, basis + 0x20, 0x98);
                let reciprocal = x87_store32(x87_div(1.0, x87_load32(norm)));
                scale_assign(e, basis + 0x20, x87_quiet_bits(reciprocal));
            }
        }
        for group in 0..5u32 {
            for control_index in 0..2u32 {
                let covariance = base + INVERSE_COVARIANCE + group * 0x20 + control_index * 0x10;
                e.call(MEMSET, &args![covariance, 0u32, 0x10u32]);
                for a in 0..2u32 {
                    for b in 0..2u32 {
                        let cell = covariance + a * 8 + b * 4;
                        let transposed = e
                            .call(
                                MATRIX_TRANSPOSE,
                                &args![attribute(group, b, control_index), first_temporary],
                            )
                            .u32();
                        let made = product(
                            e,
                            attribute(group, a, control_index),
                            second_temporary,
                            transposed,
                        );
                        let floats = matrix::row_view(e, made, out, 0);
                        let sum = x87_add(x87_load32(e.mem.u32(floats)), x87_m32(e.mem.u32(cell)));
                        e.mem.set_u32(cell, x87_store32(sum));
                        free_temporary(e, second_temporary);
                        free_temporary(e, first_temporary);
                    }
                }
                let result = typed_call!(
                    super::FAMILY,
                    0x00aa_dd20,
                    inverse_2x2(e, inverse, covariance)
                );
                for i in 0..4u32 {
                    let word = e.mem.u32(result + 4 * i);
                    e.mem.set_u32(covariance + 4 * i, word);
                }
            }
        }
        e.mem.set_u8(base, 1);
        true
    })
}

/// The linear control `[first][second]` of `group` (`attr`, +0x324).
fn attribute_control(this: u32, group: i32, first: i32, second: i32) -> u32 {
    this.wrapping_add(ATTRIBUTES)
        .wrapping_add((group as u32).wrapping_mul(0xa0))
        .wrapping_add((first as u32).wrapping_mul(0x50))
        .wrapping_add((second as u32).wrapping_mul(0x28))
}

/// The 2x2 float matrix `[second]` of `group`'s `invAttCov` (+0xFCC).
fn inverse_covariance(this: u32, group: i32, second: i32) -> u32 {
    this.wrapping_add(INVERSE_COVARIANCE)
        .wrapping_add((group as u32).wrapping_shl(5))
        .wrapping_add((second as u32).wrapping_shl(4))
}

/// The race offset control `[group][other]` (+0x644).
fn race_offset(this: u32, group: i32, other: i32) -> u32 {
    this.wrapping_add(RACE_OFFSETS)
        .wrapping_add((group as u32).wrapping_mul(0x168))
        .wrapping_add((other as u32).wrapping_mul(0x48))
}

/// The distribution matrix `[index]` (`0x20` bytes each) of `group` (+0x04).
fn distribution(this: u32, group: i32, index: u32) -> u32 {
    this.wrapping_add(4)
        .wrapping_add((group as u32).wrapping_mul(0xa0))
        .wrapping_add(index.wrapping_shl(5))
}

/// The basis matrix `[first][index]` of `group` (+0xD4C).
fn basis(this: u32, group: i32, first: i32, index: u32) -> u32 {
    this.wrapping_add(BASIS)
        .wrapping_add((group as u32).wrapping_shl(7))
        .wrapping_add((first as u32).wrapping_shl(6))
        .wrapping_add(index.wrapping_shl(5))
}

/// The matrix `[first][second]` of a 2x2 table of matrices (`0x40` bytes a row).
fn table_matrix(table: u32, first: u32, second: u32) -> u32 {
    table
        .wrapping_add(first.wrapping_shl(6))
        .wrapping_add(second.wrapping_shl(5))
}

/// `target += scale * transpose(source)`: the transpose (`006587a0`) into `transposed`, times the
/// float ([`matrix::times`]) into `scaled`, `006586c0` on the target, then the scaled and the
/// transposed temporary freed.
fn add_scaled_transpose(
    e: &mut Engine,
    source: u32,
    scale: u32,
    target: u32,
    transposed: u32,
    scaled: u32,
) {
    let transpose = e.call(MATRIX_TRANSPOSE, &args![source, transposed]).u32();
    let made = times(e, transpose, scaled, scale);
    e.call(MATRIX_ADD_ASSIGN, &args![target, made]);
    free_temporary(e, scaled);
    free_temporary(e, transposed);
}

/// `sqrt(norm(matrix))` as the code computes it: the norm (`006588a0`) stored as a float, passed
/// as a `double` to `sqrt`, the root stored as a float.
fn root_of_norm(e: &mut Engine, matrix: u32) -> u32 {
    let squared = x87_store32(e.call(MATRIX_NORM, &args![matrix]).f64());
    x87_store32(e.call(SQRT, &args![x87_load32(squared)]).f64())
}

/// `numerator / sqrt(count)`: `sqrt` of the `double`, stored as a float, divides the numerator
/// (`FDIVR`), and the quotient is stored as a float.
fn divided_by_root(e: &mut Engine, numerator: u32, count: f64) -> u32 {
    let root = x87_store32(e.call(SQRT, &args![count]).f64());
    x87_store32(x87_div(x87_load32(numerator), x87_load32(root)))
}

// Typed from 00aabdb0
/// One control's value (`thiscall`, four words: the group (below 5), two indices (below 2) and a
/// table of 0x40-byte vectors; `ST0`). Each bound that is not met asserts (`fr2Assert(FanControls,
/// 0xc6 / 0xc7 / 0xc8)`). An unloaded group set (byte +0 is 0) gives 0.0. Otherwise the
/// control at `+0x324 + group * 0xA0 + i * 0x50 + j * 0x28` times `table + j * 0x40`
/// ([`matrix::product`]) gives its first float, the product is freed (`0065f240` and the memory
/// manager), and the control's offset (+0x24) is added.
pub fn control_value(
    e: &mut Engine,
    this: Ptr,
    group: i32,
    first: i32,
    second: i32,
    table: u32,
) -> f32 {
    if group >= 5 {
        assert_line(e, 0xc6);
    }
    if first >= 2 {
        assert_line(e, 0xc7);
    }
    if second >= 2 {
        assert_line(e, 0xc8);
    }
    if e.mem.u8(this.addr()) == 0 {
        return 0.0;
    }
    let control = attribute_control(this.addr(), group, first, second);
    let value = e.with_stack(0x28, |e, locals| {
        let made = locals.addr();
        let out = locals.addr() + 0x20;
        let other = table.wrapping_add((second as u32).wrapping_shl(6));
        let result = product(e, control, made, other);
        let floats = matrix::row_view(e, result, out, 0);
        let value = x87_quiet_bits(e.mem.u32(floats));
        free_temporary(e, made);
        value
    });
    let offset = e.mem.u32(control.wrapping_add(0x24));
    f32::from_bits(x87_store32(x87_add(x87_load32(value), x87_m32(offset))))
}

// Typed from 00aabf30
/// Sets one control (`thiscall`, five words: the group, two indices, the wanted value and a table
/// of 0x40-byte matrices). A group of 5 or more asserts (line 0xde); nothing more happens while the
/// set is not loaded. The value is clamped to `[lower[first], upper[first]]` (15.0 and -4.0, 65.0
/// and 4.0; a lower bound above it, then an upper bound below it, replaces it) and the control's
/// current value ([`control_value`]) is subtracted. A 2-vector holding that difference at `first`
/// (zero elsewhere) times the group's `invAttCov[second]` ([`times_vector_2x2`]) gives the step:
/// `table[second]` gets the transpose of control `[first][second]` times the product's element
/// `first` added. The locals lie in the exe's frame: `first` indexes the bounds, the vector and
/// the product unchecked, so an index past 1 reads and writes the frame's other slots, as there.
#[allow(clippy::too_many_arguments)]
pub fn set_control(
    e: &mut Engine,
    this: Ptr,
    group: i32,
    first: i32,
    second: i32,
    value: f32,
    table: u32,
) {
    if group >= 5 {
        assert_line(e, 0xde);
    }
    if e.mem.u8(this.addr()) == 0 {
        return;
    }
    e.with_stack(0x78, |e, frame| {
        let ebp = frame.addr() + 0x78;
        let at = |offset: u32| ebp.wrapping_sub(offset);
        let slot = |offset: u32| at(offset).wrapping_add((first as u32).wrapping_mul(4));
        for (offset, constant) in [
            (0x18, LOWER_BOUND_0),
            (0x14, LOWER_BOUND_1),
            (0x34, UPPER_BOUND_0),
            (0x30, UPPER_BOUND_1),
        ] {
            let bits: u32 = e.global(constant);
            e.mem.set_u32(at(offset), x87_quiet_bits(bits));
        }
        e.mem.set_u32(at(0x1c), x87_quiet_bits(value.to_bits()));
        let clamped = x87_load32(e.mem.u32(at(0x1c)));
        let lower = e.mem.u32(slot(0x18));
        if x87_load32(lower) > clamped {
            e.mem.set_u32(at(0x1c), x87_quiet_bits(lower));
        }
        let clamped = x87_load32(e.mem.u32(at(0x1c)));
        let upper = e.mem.u32(slot(0x34));
        if x87_load32(upper) < clamped {
            e.mem.set_u32(at(0x1c), x87_quiet_bits(upper));
        }
        let current = typed_call!(
            super::FAMILY,
            0x00aa_bdb0,
            control_value(e, this, group, first, second, table)
        );
        let step = x87_sub(x87_m32(e.mem.u32(at(0x1c))), f64::from(current));
        e.mem.set_u32(at(0x10), x87_store32(step));
        e.mem.set_u32(at(0x24), x87_store32(0.0));
        e.mem.set_u32(at(0x20), x87_store32(0.0));
        let step = e.mem.u32(at(0x10));
        e.mem.set_u32(slot(0x24), x87_quiet_bits(step));
        let covariance = inverse_covariance(this.addr(), group, second);
        typed_call!(
            super::FAMILY,
            0x00aa_f2b0,
            times_vector_2x2(e, at(0x2c), covariance, at(0x24))
        );
        let control = attribute_control(this.addr(), group, first, second);
        let scale = x87_quiet_bits(e.mem.u32(slot(0x2c)));
        let target = table.wrapping_add((second as u32).wrapping_shl(6));
        add_scaled_transpose(e, control, scale, target, at(0x54), at(0x74));
    });
}

// Typed from 00aac170
/// Sets both controls of a column (`thiscall`, four words: the group, the column `second`, the
/// address of two wanted values and a table of 0x40-byte matrices). A group of 5 or more asserts
/// (line 0x10a); nothing more happens while the set is not loaded. Each value `k` is clamped as in
/// [`set_control`] and control `[k][second]`'s current value ([`control_value`]) subtracted; the
/// 2-vector of differences times `invAttCov[second]` ([`times_vector_2x2`]) gives the steps, and
/// for each `k` `table[second]` gets the transpose of control `[k][second]` times step `k` added.
pub fn set_column(e: &mut Engine, this: Ptr, group: i32, second: i32, values: u32, table: u32) {
    if group >= 5 {
        assert_line(e, 0x10a);
    }
    if e.mem.u8(this.addr()) == 0 {
        return;
    }
    let lower: [u32; 2] = [
        x87_quiet_bits(e.global(LOWER_BOUND_0)),
        x87_quiet_bits(e.global(LOWER_BOUND_1)),
    ];
    let upper: [u32; 2] = [
        x87_quiet_bits(e.global(UPPER_BOUND_0)),
        x87_quiet_bits(e.global(UPPER_BOUND_1)),
    ];
    e.with_stack(0x50, |e, locals| {
        let differences = locals.addr();
        let steps = locals.addr() + 8;
        let transposed = locals.addr() + 0x10;
        let scaled = locals.addr() + 0x30;
        e.mem.set_u32(differences, x87_store32(0.0));
        e.mem.set_u32(differences + 4, x87_store32(0.0));
        for k in 0..2u32 {
            let mut clamped = x87_quiet_bits(e.mem.u32(values.wrapping_add(4 * k)));
            if x87_load32(lower[k as usize]) > x87_load32(clamped) {
                clamped = lower[k as usize];
            }
            if x87_load32(upper[k as usize]) < x87_load32(clamped) {
                clamped = upper[k as usize];
            }
            let current = typed_call!(
                super::FAMILY,
                0x00aa_bdb0,
                control_value(e, this, group, k as i32, second, table)
            );
            let step = x87_sub(x87_m32(clamped), f64::from(current));
            e.mem.set_u32(differences + 4 * k, x87_store32(step));
        }
        let covariance = inverse_covariance(this.addr(), group, second);
        typed_call!(
            super::FAMILY,
            0x00aa_f2b0,
            times_vector_2x2(e, steps, covariance, differences)
        );
        let target = table.wrapping_add((second as u32).wrapping_shl(6));
        for k in 0..2u32 {
            let control = attribute_control(this.addr(), group, k as i32, second);
            let scale = x87_quiet_bits(e.mem.u32(steps + 4 * k));
            add_scaled_transpose(e, control, scale, target, transposed, scaled);
        }
    });
}

// Typed from 00aac3f0
/// A control's value read back from a table of matrices (`thiscall`, four words: the group,
/// `first`, `second` and the table; `ST0`). Bounds that are not met assert (lines 0x134, 0x135,
/// 0x136); an unloaded set gives 0.0.
/// - `second` 1: `sqrt(norm(table[first][1]))` (`006588a0`, `sqrt`) over the square root of that
///   matrix's row count.
/// - `second` 0: `table[first][0]` minus the distribution `[first]` ([`matrix::subtract`]), then
///   for both basis matrices `b` of `[first]`: minus `b`'s transpose times the first float of
///   `b * it` ([`matrix::product`], `006587a0`, [`matrix::times`], [`matrix::subtract_assign`]).
///   The answer is `sqrt(norm(d))` of `d = covariance block [first] * it` (the matrix at +0x60 of
///   the distribution) over `sqrt(rows(d) - 2.0)`.
/// - Any other `second` asserts (line 0x158) and gives 0.0.
pub fn table_value(
    e: &mut Engine,
    this: Ptr,
    group: i32,
    first: i32,
    second: i32,
    table: u32,
) -> f32 {
    if group >= 5 {
        assert_line(e, 0x134);
    }
    if first >= 2 {
        assert_line(e, 0x135);
    }
    if second >= 2 {
        assert_line(e, 0x136);
    }
    if e.mem.u8(this.addr()) == 0 {
        return 0.0;
    }
    let matrix = table_matrix(table, first as u32, second as u32);
    if second == 1 {
        let root = root_of_norm(e, matrix);
        let rows = e.mem.u32(matrix.wrapping_add(MATRIX_ROWS));
        return f32::from_bits(divided_by_root(e, root, f64::from(rows)));
    }
    if second != 0 {
        assert_line(e, 0x158);
        return 0.0;
    }
    e.with_stack(0xa8, |e, locals| {
        let rest = locals.addr();
        let deviation = locals.addr() + 0x20;
        let made = locals.addr() + 0x40;
        let out = locals.addr() + 0x60;
        let transposed = locals.addr() + 0x68;
        let scaled = locals.addr() + 0x88;
        let mean = distribution(this.addr(), group, first as u32);
        difference(e, matrix, rest, mean);
        for index in 0..2u32 {
            let direction = basis(this.addr(), group, first, index);
            let result = product(e, direction, made, rest);
            let floats = matrix::row_view(e, result, out, 0);
            let projection = x87_quiet_bits(e.mem.u32(floats));
            release_temporary(e, made);
            let transpose = e
                .call(MATRIX_TRANSPOSE, &args![direction, transposed])
                .u32();
            let along = times(e, transpose, scaled, projection);
            subtract_assign(e, rest, along);
            release_temporary(e, scaled);
            release_temporary(e, transposed);
        }
        let covariance = distribution(this.addr(), group, first as u32).wrapping_add(0x60);
        product(e, covariance, deviation, rest);
        let root = root_of_norm(e, deviation);
        let rows = e.mem.u32(deviation + MATRIX_ROWS);
        let two: f64 = e.global(DOUBLE_TWO);
        let count = x87_store32(x87_sub(f64::from(rows), two));
        let value = divided_by_root(e, root, x87_load32(count));
        typed_call!(
            super::FAMILY,
            0x0044_9680,
            super::matrix::matrix_drop(e, deviation)
        );
        typed_call!(
            super::FAMILY,
            0x0044_9680,
            super::matrix::matrix_drop(e, rest)
        );
        f32::from_bits(value)
    })
}

// Typed from 00aac820
/// Sets the value [`table_value`] reads back (`thiscall`, five words: the group, `first`,
/// `second`, the wanted value and the table). Bounds that are not met assert (lines 0x172, 0x173,
/// 0x174); nothing more happens while the set is not loaded. A value below 0.01 (`double`) becomes
/// 0.01 (`float`).
/// - `second` 1: with `s` the current value as [`table_value`] computes it, a positive `s` scales
///   `table[first][1]` by `value / s` ([`matrix::scale_assign`]).
/// - `second` 0: `d = table[first][0] - distribution[first]` ([`matrix::subtract`]); its
///   projection `p` on the two basis matrices (`p += transpose(b) * first float of (b * d)`,
///   `0060b3b0`, [`matrix::product`], `006587a0`, [`matrix::times`], `006586c0`) is subtracted from
///   `d` ([`matrix::subtract_assign`]). With `s` = [`table_value`]`(group, first, 0, table)`, a
///   positive `s` scales `d` by `value / s` and `table[first][0]` becomes `d + p +
///   distribution[first]` ([`matrix::add`], [`matrix::assign`]). Every temporary is freed.
/// - Any other `second`: nothing.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe's flag test.
pub fn set_table_value(
    e: &mut Engine,
    this: Ptr,
    group: i32,
    first: i32,
    second: i32,
    value: f32,
    table: u32,
) {
    if group >= 5 {
        assert_line(e, 0x172);
    }
    if first >= 2 {
        assert_line(e, 0x173);
    }
    if second >= 2 {
        assert_line(e, 0x174);
    }
    if e.mem.u8(this.addr()) == 0 {
        return;
    }
    let mut value = value.to_bits();
    let smallest: f64 = e.global(SMALLEST_VALUE);
    if x87_load32(value) < smallest {
        value = x87_quiet_bits(e.global(SMALLEST_VALUE_FLOAT));
    }
    let zero: f64 = e.global(DOUBLE_ZERO);
    let matrix = table_matrix(table, first as u32, second as u32);
    if second == 1 {
        let root = root_of_norm(e, matrix);
        let rows = e.mem.u32(matrix.wrapping_add(MATRIX_ROWS));
        let current = divided_by_root(e, root, f64::from(rows));
        if x87_load32(current) > zero {
            let scale = x87_store32(x87_div(x87_load32(value), x87_m32(current)));
            scale_assign(e, matrix, x87_quiet_bits(scale));
        }
        return;
    }
    if second != 0 {
        return;
    }
    e.with_stack(0x100, |e, locals| {
        let rest = locals.addr();
        let projection = locals.addr() + 0x20;
        let made = locals.addr() + 0x40;
        let out = locals.addr() + 0x60;
        let transposed = locals.addr() + 0x68;
        let scaled = locals.addr() + 0x88;
        let partial = locals.addr() + 0xa8;
        let total = locals.addr() + 0xc8;
        let mean = distribution(this.addr(), group, first as u32);
        difference(e, matrix, rest, mean);
        let columns = e.mem.u32(matrix.wrapping_add(MATRIX_COLUMNS));
        let rows = e.mem.u32(matrix.wrapping_add(MATRIX_ROWS));
        e.call(VECTOR_CONSTRUCT, &args![projection]);
        e.mem.set_u32(projection + MATRIX_ROWS, rows);
        e.mem.set_u32(projection + MATRIX_COLUMNS, columns);
        let count = e
            .mem
            .u32(projection + MATRIX_COLUMNS)
            .wrapping_mul(e.mem.u32(projection + MATRIX_ROWS));
        e.call(
            VECTOR_RESIZE_WITH,
            &args![projection, count, x87_store32(0.0)],
        );
        e.call(MATRIX_CLEAR, &args![projection]);
        for index in 0..2u32 {
            let direction = basis(this.addr(), group, first, index);
            let result = product(e, direction, made, rest);
            let floats = matrix::row_view(e, result, out, 0);
            let along = x87_quiet_bits(e.mem.u32(floats));
            release_temporary(e, made);
            let transpose = e
                .call(MATRIX_TRANSPOSE, &args![direction, transposed])
                .u32();
            let step = times(e, transpose, scaled, along);
            e.call(MATRIX_ADD_ASSIGN, &args![projection, step]);
            release_temporary(e, scaled);
            release_temporary(e, transposed);
        }
        subtract_assign(e, rest, projection);
        let current = typed_call!(
            super::FAMILY,
            0x00aa_c3f0,
            table_value(e, this, group, first, second, table)
        )
        .to_bits();
        if !(x87_load32(current) > zero) {
            release_temporary(e, projection);
            release_temporary(e, rest);
            return;
        }
        let scale = x87_store32(x87_div(x87_load32(value), x87_m32(current)));
        scale_assign(e, rest, x87_quiet_bits(scale));
        let part = sum(e, rest, partial, projection);
        let whole = sum(e, part, total, mean);
        assign(e, matrix, whole);
        release_temporary(e, total);
        release_temporary(e, partial);
        release_temporary(e, projection);
        typed_call!(
            super::FAMILY,
            0x0044_9680,
            super::matrix::matrix_drop(e, rest)
        );
    });
}

// Typed from 00aacdb0
/// A race offset control's value (`thiscall`, three words: the group, the other group and a table
/// of 0x40-byte matrices; `ST0`). Groups of 5 or more and equal groups assert (lines 0x1b4, 0x1b5,
/// 0x1b6); an unloaded set gives 0.0. Otherwise the first floats of `race[group][other].m[k] *
/// table[k]` ([`matrix::product`]) for `k` 0 and 1 are summed (as floats) and the control's offset
/// (+0x44) added.
pub fn race_value(e: &mut Engine, this: Ptr, group: i32, other: i32, table: u32) -> f32 {
    if group >= 5 {
        assert_line(e, 0x1b4);
    }
    if other >= 5 {
        assert_line(e, 0x1b5);
    }
    if group == other {
        assert_line(e, 0x1b6);
    }
    if e.mem.u8(this.addr()) == 0 {
        return 0.0;
    }
    let control = race_offset(this.addr(), group, other);
    let mut total = x87_store32(0.0);
    e.with_stack(0x28, |e, locals| {
        let made = locals.addr();
        let out = locals.addr() + 0x20;
        for k in 0..2u32 {
            let result = product(
                e,
                control.wrapping_add(k << 5),
                made,
                table.wrapping_add(k << 6),
            );
            let floats = matrix::row_view(e, result, out, 0);
            total = x87_store32(x87_add(x87_load32(e.mem.u32(floats)), x87_m32(total)));
            free_temporary(e, made);
        }
    });
    let offset = e.mem.u32(control.wrapping_add(0x44));
    f32::from_bits(x87_store32(x87_add(x87_load32(total), x87_m32(offset))))
}

// Typed from 00aacf40
/// Sets a race offset control (`thiscall`, four words: the group, the other group, the wanted
/// value and a table of 0x40-byte matrices). The bounds assert as in [`race_value`] (lines 0x1d4,
/// 0x1d5, 0x1d6); nothing more happens while the set is not loaded. The step `(value - current) *
/// inverse norm sum` ([`race_value`], the control's +0x40) times the transpose of
/// `race[group][other].m[k]` is added to `table[k]` for `k` 0 and 1.
pub fn set_race_value(e: &mut Engine, this: Ptr, group: i32, other: i32, value: f32, table: u32) {
    if group >= 5 {
        assert_line(e, 0x1d4);
    }
    if other >= 5 {
        assert_line(e, 0x1d5);
    }
    if group == other {
        assert_line(e, 0x1d6);
    }
    if e.mem.u8(this.addr()) == 0 {
        return;
    }
    let current = typed_call!(
        super::FAMILY,
        0x00aa_cdb0,
        race_value(e, this, group, other, table)
    );
    let control = race_offset(this.addr(), group, other);
    let change = x87_sub(x87_m32(value.to_bits()), f64::from(current));
    let weight = e.mem.u32(control.wrapping_add(0x40));
    let step = x87_quiet_bits(x87_store32(x87_mul(change, x87_m32(weight))));
    e.with_stack(0x40, |e, locals| {
        let transposed = locals.addr();
        let scaled = locals.addr() + 0x20;
        for k in 0..2u32 {
            let source = control.wrapping_add(k << 5);
            let target = table.wrapping_add(k << 6);
            add_scaled_transpose(e, source, step, target, transposed, scaled);
        }
    });
}

// Typed from 00aad140
/// Random values for a group (`thiscall`, two words: the group and a table of 2x2 matrices). A
/// group of 5 or more asserts (line 0x1f2); nothing more happens while the set is not loaded. Each
/// matrix's floats (as many as its row count) get normally distributed values (`00ac6360`). The
/// column matrices `[0][0]` and `[1][0]` are stacked ([`matrix::stack`]) and multiplied by the
/// group's covariance block (+0x44 of the distribution, [`matrix::product`], [`matrix::assign`]);
/// then `table[0][0]` becomes its first `n0` rows plus the distribution's first mean and
/// `table[1][0]` its next `n1` rows plus the second ([`matrix::block`], [`matrix::add`],
/// [`matrix::assign`]; `n0`, `n1` the row counts of `table[0][0]` and `table[1][0]`).
pub fn randomize(e: &mut Engine, this: Ptr, group: i32, table: u32) {
    if group >= 5 {
        assert_line(e, 0x1f2);
    }
    if e.mem.u8(this.addr()) == 0 {
        return;
    }
    e.with_stack(0xe0, |e, locals| {
        let out = locals.addr();
        let stacked = locals.addr() + 8;
        let made = locals.addr() + 0x28;
        let upper = locals.addr() + 0x48;
        let upper_sum = locals.addr() + 0x68;
        let lower = locals.addr() + 0x88;
        let lower_sum = locals.addr() + 0xa8;
        for first in 0..2u32 {
            for second in 0..2u32 {
                let matrix = table_matrix(table, first, second);
                let mut index = 0u32;
                while index < e.mem.u32(matrix.wrapping_add(MATRIX_ROWS)) {
                    let element = matrix::row_view(e, matrix, out, index);
                    let random = e.call(RANDOM_NORMAL, &[]).f64();
                    e.mem.set_u32(element, x87_store32(random));
                    index = index.wrapping_add(1);
                }
            }
        }
        typed_call!(
            super::FAMILY,
            0x00aa_f330,
            matrix::stack(e, stacked, table, table.wrapping_add(0x40))
        );
        let covariance = this
            .addr()
            .wrapping_add((group as u32).wrapping_mul(0xa0))
            .wrapping_add(0x44);
        let result = product(e, covariance, made, stacked);
        assign(e, stacked, result);
        release_temporary(e, made);
        let first_rows = e.mem.u32(table.wrapping_add(MATRIX_ROWS));
        let second_rows = e.mem.u32(table.wrapping_add(0x40 + MATRIX_ROWS));
        let part = typed_call!(
            super::FAMILY,
            0x00aa_f110,
            matrix::block(e, Ptr::new(stacked), upper, 0u32, 0u32, first_rows, 1u32)
        );
        let mean = distribution(this.addr(), group, 0);
        let whole = sum(e, part, upper_sum, mean);
        assign(e, table, whole);
        free_temporary(e, upper_sum);
        free_temporary(e, upper);
        let part = typed_call!(
            super::FAMILY,
            0x00aa_f110,
            matrix::block(
                e,
                Ptr::new(stacked),
                lower,
                first_rows,
                0u32,
                second_rows,
                1u32
            )
        );
        let mean = distribution(this.addr(), group, 1);
        let whole = sum(e, part, lower_sum, mean);
        assign(e, table.wrapping_add(0x40), whole);
        free_temporary(e, lower_sum);
        free_temporary(e, lower);
        typed_call!(
            super::FAMILY,
            0x0044_9680,
            super::matrix::matrix_drop(e, stacked)
        );
    });
}

/// The random fill of [`jitter`] and [`jitter_first_column`] for one element: `source[row][column]`
/// plus `random * scale * 1.5` (kept as a `double`) stored as a float in
/// `destination[row][column]` ([`matrix::row_view`] of both rows, the views at `outs` and
/// `outs + 8`).
fn add_random(
    e: &mut Engine,
    scale: f32,
    source: u32,
    destination: u32,
    row: u32,
    column: u32,
    outs: u32,
) {
    let random = e.call(RANDOM_NORMAL, &[]).f64();
    let factor: f64 = e.global(DOUBLE_ONE_AND_A_HALF);
    let step = x87_mul(x87_mul(random, x87_m32(scale.to_bits())), factor);
    let element = matrix::row_view(e, source, outs, row).wrapping_add(column.wrapping_mul(4));
    let start = matrix::row_view(e, destination, outs + 8, row);
    let total = x87_store32(x87_add(x87_load32(e.mem.u32(element)), step));
    e.mem.set_u32(
        start.wrapping_add(column.wrapping_mul(4)),
        x87_quiet_bits(total),
    );
}

/// Shapes `destination[first][second]` like `source[first][second]` (rows and columns, the floats
/// resized to zeros) and calls `element(second, from, to, row, column)` for each element, the
/// counts read again at each step.
fn for_each_shaped(
    e: &mut Engine,
    source: u32,
    destination: u32,
    mut element: impl FnMut(&mut Engine, u32, u32, u32, u32, u32),
) {
    for first in 0..2u32 {
        for second in 0..2u32 {
            let from = table_matrix(source, first, second);
            let to = table_matrix(destination, first, second);
            let columns = e.mem.u32(from.wrapping_add(MATRIX_COLUMNS));
            let rows = e.mem.u32(from.wrapping_add(MATRIX_ROWS));
            e.mem.set_u32(to.wrapping_add(MATRIX_ROWS), rows);
            e.mem.set_u32(to.wrapping_add(MATRIX_COLUMNS), columns);
            e.call(
                VECTOR_RESIZE_WITH,
                &args![to, rows.wrapping_mul(columns), x87_store32(0.0)],
            );
            let mut row = 0u32;
            while row < e.mem.u32(from.wrapping_add(MATRIX_ROWS)) {
                let mut column = 0u32;
                while column < e.mem.u32(from.wrapping_add(MATRIX_COLUMNS)) {
                    element(e, second, from, to, row, column);
                    column = column.wrapping_add(1);
                }
                row = row.wrapping_add(1);
            }
        }
    }
}

// Typed from 00aad500
/// Random neighbours of a table (`thiscall`, three words: a scale and two tables of 2x2 matrices;
/// `this` is not read): every matrix of `destination` takes the shape of its `source` matrix
/// (zeros, `0060b410`), and each element becomes the source's plus a normally distributed random
/// number (`00ac6360`) times `scale * 1.5`.
pub fn jitter(e: &mut Engine, _this: Ptr, scale: f32, source: u32, destination: u32) {
    e.with_stack(0x10, |e, outs| {
        let outs = outs.addr();
        for_each_shaped(e, source, destination, |e, _, from, to, row, column| {
            add_random(e, scale, from, to, row, column, outs);
        });
    });
}

// Typed from 00aad6b0
/// As [`jitter`] (`thiscall`, three words, `this` not read) for the first column of matrices
/// (`[k][0]`); the elements of the second column (`[k][1]`) are set to 0.0.
pub fn jitter_first_column(e: &mut Engine, _this: Ptr, scale: f32, source: u32, destination: u32) {
    e.with_stack(0x18, |e, outs| {
        let outs = outs.addr();
        for_each_shaped(
            e,
            source,
            destination,
            |e, second, from, to, row, column| {
                if second == 0 {
                    add_random(e, scale, from, to, row, column, outs);
                } else {
                    let start = matrix::row_view(e, to, outs + 0x10, row);
                    e.mem
                        .set_u32(start.wrapping_add(column.wrapping_mul(4)), x87_store32(0.0));
                }
            },
        );
    });
}

// Typed from 00aad890
/// `FanGenCtlsGrpC::reflect` (`thiscall`, two words: the group and a table of 2x2 matrices). A
/// group of 5 or more asserts (line 0x275); nothing more happens while the set is not loaded. For
/// `k` 0 and 1: `table[k][1]` is negated (times the float -1.0, [`matrix::times`],
/// [`matrix::assign`]) and `table[k][0]` becomes `2.0 * distribution[k] - table[k][0]`
/// ([`matrix::times`], [`matrix::subtract`], [`matrix::assign`]).
pub fn reflect(e: &mut Engine, this: Ptr, group: i32, table: u32) {
    if group >= 5 {
        assert_line(e, 0x275);
    }
    if e.mem.u8(this.addr()) == 0 {
        return;
    }
    e.with_stack(0x60, |e, locals| {
        let negated = locals.addr();
        let doubled = locals.addr() + 0x20;
        let reflected = locals.addr() + 0x40;
        for k in 0..2u32 {
            let second = table_matrix(table, k, 1);
            let minus_one = x87_quiet_bits(e.global(FLOAT_MINUS_ONE));
            let result = times(e, second, negated, minus_one);
            assign(e, second, result);
            free_temporary(e, negated);
            let mean = distribution(this.addr(), group, k);
            let two = x87_quiet_bits(e.global(FLOAT_TWO));
            let twice = times(e, mean, doubled, two);
            let first = table_matrix(table, k, 0);
            let result = difference(e, twice, reflected, first);
            assign(e, first, result);
            free_temporary(e, reflected);
            free_temporary(e, doubled);
        }
    });
}

// Typed from 00aadac0
/// `FanGenCtlsGrpC::tween` (`thiscall`, six words: `first`, `second`, the weight `t` and three
/// tables of 2x2 matrices `a`, `b` and `out`). With `va` and `vb` the values of `a` and `b` read
/// back by [`table_value`] (group 0), the wanted value is `vb` for `t < 0`, `va` for `t > 1` and
/// `va * t + (1 - t) * vb` otherwise (and for NaN). `out[first][second]` becomes
/// `a[first][second] * t + b[first][second] * (1 - t)` ([`matrix::times`], [`matrix::add`],
/// [`matrix::assign`]), then the wanted value is set on `out` ([`set_table_value`], group 0).
#[allow(clippy::too_many_arguments)]
pub fn tween(
    e: &mut Engine,
    this: Ptr,
    first: i32,
    second: i32,
    weight: f32,
    a: u32,
    b: u32,
    out: u32,
) {
    let value_a = typed_call!(
        super::FAMILY,
        0x00aa_c3f0,
        table_value(e, this, 0i32, first, second, a)
    );
    let value_a = x87_store32(f64::from(value_a));
    let value_b = typed_call!(
        super::FAMILY,
        0x00aa_c3f0,
        table_value(e, this, 0i32, first, second, b)
    );
    let value_b = x87_store32(f64::from(value_b));
    let t = weight.to_bits();
    let zero: f64 = e.global(DOUBLE_ZERO);
    let one: f64 = e.global(DOUBLE_ONE);
    let wanted = if x87_load32(t) < zero {
        x87_quiet_bits(value_b)
    } else if x87_load32(t) > one {
        x87_quiet_bits(value_a)
    } else {
        let left = x87_mul(x87_load32(value_a), x87_m32(t));
        let right = x87_mul(x87_sub(1.0, x87_load32(t)), x87_m32(value_b));
        x87_store32(x87_add(left, right))
    };
    let complement = x87_quiet_bits(x87_store32(x87_sub(1.0, x87_load32(t))));
    e.with_stack(0x60, |e, locals| {
        let scaled_a = locals.addr();
        let scaled_b = locals.addr() + 0x20;
        let total = locals.addr() + 0x40;
        let from_b = table_matrix(b, first as u32, second as u32);
        let part_b = times(e, from_b, scaled_b, complement);
        let from_a = table_matrix(a, first as u32, second as u32);
        let part_a = times(e, from_a, scaled_a, x87_quiet_bits(t));
        let whole = sum(e, part_a, total, part_b);
        let target = table_matrix(out, first as u32, second as u32);
        assign(e, target, whole);
        free_temporary(e, total);
        free_temporary(e, scaled_a);
        free_temporary(e, scaled_b);
    });
    typed_call!(
        super::FAMILY,
        0x00aa_c820,
        set_table_value(
            e,
            this,
            0i32,
            first,
            second,
            f32::from_bits(x87_quiet_bits(wanted)),
            out
        )
    );
}

// Typed from 00aadd20
/// The inverse of a 2x2 float matrix into `result` (`cdecl`: the result, the matrix). The
/// determinant `m0 * m3 - m1 * m2` and its reciprocal are stored as floats; the result is
/// `(m3, -m1, -m2, m0)` times the reciprocal (`FCHS` before the multiply). Answers `result`.
pub fn inverse_2x2(e: &mut Engine, result: u32, matrix: u32) -> u32 {
    let m: [u32; 4] = [0u32, 4, 8, 12].map(|offset| e.mem.u32(matrix.wrapping_add(offset)));
    let a = x87_mul(x87_load32(m[0]), x87_m32(m[3]));
    let b = x87_mul(x87_load32(m[1]), x87_m32(m[2]));
    let determinant = x87_store32(x87_sub(a, b));
    let reciprocal = x87_store32(x87_div(1.0, x87_load32(determinant)));
    let scale = |value: f64| x87_store32(x87_mul(value, x87_m32(reciprocal)));
    let words = [
        scale(x87_load32(m[3])),
        scale(-x87_load32(m[1])),
        scale(-x87_load32(m[2])),
        scale(x87_load32(m[0])),
    ];
    for (i, word) in (0u32..).zip(words) {
        e.mem.set_u32(result.wrapping_add(4 * i), word);
    }
    result
}

// Typed from 00aaf2b0
/// A 2x2 float matrix times a 2-vector into `result` (`cdecl`: the result, the matrix, the
/// vector): `(m0 * v0 + m1 * v1, m2 * v0 + m3 * v1)`, each sum stored as a float. Answers `result`.
pub fn times_vector_2x2(e: &mut Engine, result: u32, matrix: u32, vector: u32) -> u32 {
    let m = |e: &Engine, i: u32| e.mem.u32(matrix.wrapping_add(4 * i));
    let v = |e: &Engine, i: u32| e.mem.u32(vector.wrapping_add(4 * i));
    let first = x87_store32(x87_add(
        x87_mul(x87_load32(m(e, 0)), x87_m32(v(e, 0))),
        x87_mul(x87_load32(m(e, 1)), x87_m32(v(e, 1))),
    ));
    let second = x87_store32(x87_add(
        x87_mul(x87_load32(m(e, 2)), x87_m32(v(e, 0))),
        x87_mul(x87_load32(m(e, 3)), x87_m32(v(e, 1))),
    ));
    e.mem.set_u32(result, x87_quiet_bits(first));
    e.mem
        .set_u32(result.wrapping_add(4), x87_quiet_bits(second));
    result
}

/// The number of controls in `[first, first + span)`: a signed division by 0x3C.
fn control_count(span: u32) -> u32 {
    ((span as i32) / CONTROL_SIZE as i32) as u32
}

/// The vector's size in controls.
fn vector_size(e: &Engine, vector: u32) -> u32 {
    control_count(
        e.mem
            .u32(vector + VECTOR_LAST)
            .wrapping_sub(e.mem.u32(vector + VECTOR_FIRST)),
    )
}

/// The vector's capacity in controls, 0 without a block.
fn vector_capacity(e: &Engine, vector: u32) -> u32 {
    let first = e.mem.u32(vector + VECTOR_FIRST);
    if first == 0 {
        return 0;
    }
    control_count(e.mem.u32(vector + VECTOR_END).wrapping_sub(first))
}

/// The capacity the insert grows to: half as much again, 0 when that passes the maximum, and at
/// least `needed`.
fn grown_capacity(capacity: u32, needed: u32) -> u32 {
    let grown = if CONTROL_MAXIMUM.wrapping_sub(capacity >> 1) < capacity {
        0
    } else {
        (capacity >> 1).wrapping_add(capacity)
    };
    if grown < needed {
        needed
    } else {
        grown
    }
}

/// `00aadf50`'s body over the control in its argument area at `value` (where [`resize_to`] builds
/// it): grows with [`insert_copies`] at the end, or shrinks by erasing from `begin + count`
/// ([`advance`], [`erase`]); then the control there is destroyed in place (`006593e0`).
fn resize_from_area(e: &mut Engine, this: Ptr, count: u32, value: u32) {
    let vector = this.addr();
    if vector_size(e, vector) < count {
        let last = e.mem.u32(vector + VECTOR_LAST);
        let proxy = matrix::checked_iterator(e, vector, last);
        let missing = count.wrapping_sub(vector_size(e, vector));
        typed_call!(
            super::FAMILY,
            0x00aa_e3a0,
            insert_copies(e, this, proxy, last, missing, value)
        );
    } else if count < vector_size(e, vector) {
        let last = e.mem.u32(vector + VECTOR_LAST);
        let end_proxy = matrix::checked_iterator(e, vector, last);
        let first = e.mem.u32(vector + VECTOR_FIRST);
        let begin_proxy = matrix::checked_iterator(e, vector, first);
        e.with_stack(0x10, |e, locals| {
            let iterator = locals.addr();
            let result = locals.addr() + 8;
            e.mem.set_u32(iterator, begin_proxy);
            e.mem.set_u32(iterator + 4, first);
            typed_call!(
                super::FAMILY,
                0x00aa_ecb0,
                advance(e, Ptr::new(iterator), count)
            );
            let new_proxy = e.mem.u32(iterator);
            let new_pointer = e.mem.u32(iterator + 4);
            typed_call!(
                super::FAMILY,
                0x00aa_e200,
                erase(
                    e,
                    this,
                    Ptr::new(result),
                    new_proxy,
                    new_pointer,
                    end_proxy,
                    last
                )
            );
        });
    }
    e.call(CONTROL_DESTRUCT, &args![value]);
}

// Typed from 00aadde0
/// The linear control vector's `resize(count)` (`thiscall`): a default control
/// ([`default_construct`]) built in the outgoing argument area and passed by value to the resize
/// with a value (`00aadf50`'s body), which works on it and destroys it there: the matrix's proxy
/// names that area.
pub fn resize_to(e: &mut Engine, this: Ptr, count: u32) {
    e.with_stack(CONTROL_SIZE, |e, outgoing| {
        typed_call!(super::FAMILY, 0x00aa_de20, default_construct(e, outgoing));
        resize_from_area(e, this, count, outgoing.addr());
    });
}

// Typed from 00aade20
/// The linear control's default constructor: the matrix's vector (`00449fd0`), zero rows and
/// columns, `0044a0a0` on the matrix, and an empty label. Answers `this`.
pub fn default_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(VECTOR_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr() + MATRIX_ROWS, 0);
    e.mem.set_u32(this.addr() + MATRIX_COLUMNS, 0);
    e.call(CONTROL_MATRIX_INIT, &args![this]);
    e.call(STRING_TIDY, &args![this.addr() + CONTROL_LABEL, 0u32, 0u32]);
    this
}

// Typed from 00aadf50
/// The linear control vector's `resize(count, value)` (`thiscall`, sixteen words: the count and
/// the control by value): grows with [`insert_copies`], or shrinks with [`advance`] and [`erase`]; then
/// the value is destroyed where it lies (`006593e0`).
pub fn resize_with(e: &mut Engine, this: Ptr, count: u32, value: ControlWords) {
    e.with_stack(CONTROL_SIZE, |e, slot| {
        for (i, word) in (0u32..).zip(value.0) {
            e.mem.set_u32(slot.addr() + 4 * i, word);
        }
        resize_from_area(e, this, count, slot.addr());
    });
}

// Typed from 00aae200
/// The linear control vector's `erase(first, last)` (`thiscall`, five words: the result iterator
/// and the two iterators; their proxy words are not read). Both pointers are checked to lie in the
/// vector. When they differ (`00ac0460`), the controls from `last` on are assigned down to `first`
/// ([`copy_assign`]), the controls past the new end are destroyed (`006593e0`) and the end moves.
/// The result is the iterator at `first`. Answers `result`.
pub fn erase(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    let vector = this.addr();
    e.with_stack(0x10, |e, iterators| {
        let first_iterator = iterators.addr();
        let last_iterator = iterators.addr() + 8;
        let first_proxy = matrix::checked_iterator(e, vector, first);
        e.mem.set_u32(first_iterator, first_proxy);
        e.mem.set_u32(first_iterator + 4, first);
        let last_proxy = matrix::checked_iterator(e, vector, last);
        e.mem.set_u32(last_iterator, last_proxy);
        e.mem.set_u32(last_iterator + 4, last);
        let differ = e
            .call(
                CONTROL_ITERATORS_DIFFER,
                &args![first_iterator, last_iterator],
            )
            .u8();
        if differ != 0 {
            let end = e.mem.u32(vector + VECTOR_LAST);
            let new_last = typed_call!(
                super::FAMILY,
                0x00aa_f750,
                copy_assign(e, last, end, first, 0u32, 0u32, 0u32)
            );
            let end = e.mem.u32(vector + VECTOR_LAST);
            let mut element = new_last;
            while element != end {
                e.call(CONTROL_DESTRUCT, &args![element]);
                element = element.wrapping_add(CONTROL_SIZE);
            }
            e.mem.set_u32(vector + VECTOR_LAST, new_last);
        }
        e.mem.set_u32(result.addr(), first_proxy);
        e.mem.set_u32(result.addr() + 4, first);
    });
    result
}

// Typed from 00aae3a0
/// The linear control vector's `_Insert_n(where, count, value)` (`thiscall`, four words: where's
/// proxy, where, the count, the value's address). Nothing for 0; past the maximum (0x4444444)
/// `0065f640` throws. Past the capacity, a block of half as much again (at least enough;
/// `00658c10`) gets the controls before `where` ([`uninitialized_copy_after`]), `count` copies
/// ([`fill_construct`]) and the rest ([`uninitialized_copy`]); the old controls are destroyed
/// (`00659380` with flag 0) and their block freed. Otherwise the value is copied first: when fewer
/// than `count` controls follow `where`, they move up ([`uninitialized_copy_after`]), the gap past
/// the old end gets copies ([`fill_construct`]) and the rest is assigned ([`fill_assign`]); else
/// the last `count` controls are copied past the end ([`uninitialized_copy`]), the others move up
/// ([`move_backward`]) and `count` controls from `where` are assigned. The copy is destroyed
/// after.
pub fn insert_copies(e: &mut Engine, this: Ptr, _proxy: u32, at: u32, count: u32, value: u32) {
    let vector = this.addr();
    let allocator = vector + VECTOR_ALLOCATOR;
    let capacity = vector_capacity(e, vector);
    if count == 0 {
        return;
    }
    if CONTROL_MAXIMUM.wrapping_sub(vector_size(e, vector)) < count {
        e.call(THROW_LENGTH, &[]);
        return;
    }
    if capacity < vector_size(e, vector).wrapping_add(count) {
        let needed = vector_size(e, vector).wrapping_add(count);
        let new_capacity = grown_capacity(capacity, needed);
        let block = e.call(CONTROL_ALLOCATE, &args![new_capacity, 0u32]).u32();
        let first = e.mem.u32(vector + VECTOR_FIRST);
        let mut cursor = typed_call!(
            super::FAMILY,
            0x00aa_fa30,
            uninitialized_copy_after(e, first, at, block, allocator)
        );
        typed_call!(
            super::FAMILY,
            0x00aa_f8a0,
            fill_construct(e, cursor, count, value, allocator, 0u32, 0u32)
        );
        cursor = count.wrapping_mul(CONTROL_SIZE).wrapping_add(cursor);
        let last = e.mem.u32(vector + VECTOR_LAST);
        typed_call!(
            super::FAMILY,
            0x00aa_f7e0,
            uninitialized_copy(e, at, last, cursor, allocator)
        );
        let new_size = vector_size(e, vector).wrapping_add(count);
        let first = e.mem.u32(vector + VECTOR_FIRST);
        if first != 0 {
            let last = e.mem.u32(vector + VECTOR_LAST);
            let mut element = first;
            while element != last {
                e.call(CONTROL_DELETING_DESTRUCT, &args![element, 0u32]);
                element = element.wrapping_add(CONTROL_SIZE);
            }
            let first = e.mem.u32(vector + VECTOR_FIRST);
            e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, first]);
        }
        e.mem.set_u32(
            vector + VECTOR_END,
            new_capacity.wrapping_mul(CONTROL_SIZE).wrapping_add(block),
        );
        e.mem.set_u32(
            vector + VECTOR_LAST,
            new_size.wrapping_mul(CONTROL_SIZE).wrapping_add(block),
        );
        e.mem.set_u32(vector + VECTOR_FIRST, block);
        return;
    }
    let after = control_count(e.mem.u32(vector + VECTOR_LAST).wrapping_sub(at));
    e.with_stack(CONTROL_SIZE, |e, temporary| {
        let copy = temporary.addr();
        if after < count {
            typed_call!(
                super::FAMILY,
                0x00aa_ec10,
                copy_construct(e, temporary, Ptr::new(value))
            );
            let last = e.mem.u32(vector + VECTOR_LAST);
            typed_call!(
                super::FAMILY,
                0x00aa_fa30,
                uninitialized_copy_after(
                    e,
                    at,
                    last,
                    count.wrapping_mul(CONTROL_SIZE).wrapping_add(at),
                    allocator
                )
            );
            let last = e.mem.u32(vector + VECTOR_LAST);
            let missing = count.wrapping_sub(control_count(last.wrapping_sub(at)));
            typed_call!(
                super::FAMILY,
                0x00aa_f8a0,
                fill_construct(e, last, missing, copy, allocator, 0u32, 0u32)
            );
            let last = count
                .wrapping_mul(CONTROL_SIZE)
                .wrapping_add(e.mem.u32(vector + VECTOR_LAST));
            e.mem.set_u32(vector + VECTOR_LAST, last);
            let end = last.wrapping_sub(count.wrapping_mul(CONTROL_SIZE));
            typed_call!(super::FAMILY, 0x00aa_f6f0, fill_assign(e, at, end, copy));
            e.call(CONTROL_DESTRUCT, &args![copy]);
        } else {
            typed_call!(
                super::FAMILY,
                0x0065_8f30,
                matrix::copy_construct(e, temporary, Ptr::new(value))
            );
            e.call(
                STRING_COPY,
                &args![copy + CONTROL_LABEL, value + CONTROL_LABEL],
            );
            let old_last = e.mem.u32(vector + VECTOR_LAST);
            let last = e.mem.u32(vector + VECTOR_LAST);
            let tail = old_last.wrapping_sub(count.wrapping_mul(CONTROL_SIZE));
            let new_last = typed_call!(
                super::FAMILY,
                0x00aa_f7e0,
                uninitialized_copy(e, tail, old_last, last, allocator)
            );
            e.mem.set_u32(vector + VECTOR_LAST, new_last);
            let tail = old_last.wrapping_sub(count.wrapping_mul(CONTROL_SIZE));
            typed_call!(
                super::FAMILY,
                0x00aa_f860,
                move_backward(e, at, tail, old_last, 0u32, 0u32, 0u32)
            );
            let end = count.wrapping_mul(CONTROL_SIZE).wrapping_add(at);
            typed_call!(super::FAMILY, 0x00aa_f6f0, fill_assign(e, at, end, copy));
            e.call(STRING_TIDY, &args![copy + CONTROL_LABEL, 1u32, 0u32]);
            typed_call!(
                super::FAMILY,
                0x0044_9680,
                super::matrix::matrix_drop(e, copy)
            );
        }
    });
}

// Typed from 00aaec10
/// The linear control's copy constructor (`thiscall`, the source): the matrix's
/// ([`matrix::copy_construct`]), then the label made empty and assigned the source's. Answers
/// `this`.
pub fn copy_construct(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0065_8f30,
        matrix::copy_construct(e, this, source)
    );
    let label = this.addr() + CONTROL_LABEL;
    e.call(STRING_TIDY, &args![label, 0u32, 0u32]);
    let npos: u32 = e.global(STRING_NPOS);
    e.call(
        STRING_ASSIGN,
        &args![label, source.addr() + CONTROL_LABEL, 0u32, npos],
    );
    this
}

// Typed from 00aaecb0
/// The linear control iterator's `+=` (`thiscall`, the count). A null proxy fails a check; the
/// moved pointer must lie within the container (`first <= pointer + count * 0x3C <= last`,
/// unsigned; the container is the proxy's first word, read at 0 when the proxy is null) or the
/// check fails. The pointer (+4) moves. Answers `this`.
pub fn advance(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    let iterator = this.addr();
    let container = |e: &Engine| {
        let proxy = e.mem.u32(iterator);
        if proxy == 0 {
            0
        } else {
            e.mem.u32(proxy)
        }
    };
    if e.mem.u32(iterator) == 0 {
        e.call(INVALID_PARAMETER, &[]);
    }
    let moved = |e: &Engine| {
        count
            .wrapping_mul(CONTROL_SIZE)
            .wrapping_add(e.mem.u32(iterator + 4))
    };
    let owner = container(e);
    let mut ok = moved(e) <= e.mem.u32(owner.wrapping_add(VECTOR_LAST));
    if ok {
        let owner = container(e);
        ok = e.mem.u32(owner.wrapping_add(VECTOR_FIRST)) <= moved(e);
    }
    if !ok {
        e.call(INVALID_PARAMETER, &[]);
    }
    let pointer = moved(e);
    e.mem.set_u32(iterator + 4, pointer);
    this
}

/// One control assigned from another: the matrix ([`matrix::assign`]) and the label (`0044a580`
/// with offset 0 and `npos`).
fn assign_control(e: &mut Engine, destination: u32, source: u32) {
    assign(e, destination, source);
    let npos: u32 = e.global(STRING_NPOS);
    e.call(
        STRING_ASSIGN,
        &args![
            destination.wrapping_add(CONTROL_LABEL),
            source.wrapping_add(CONTROL_LABEL),
            0u32,
            npos
        ],
    );
}

// Typed from 00aaf6f0
/// The control at `value` assigned to each control from `first` to `last` (`cdecl`).
pub fn fill_assign(e: &mut Engine, first: u32, last: u32, value: u32) {
    let mut element = first;
    while element != last {
        assign_control(e, element, value);
        element = element.wrapping_add(CONTROL_SIZE);
    }
}

// Typed from 00aaf750
/// The controls from `first` to `last` assigned to those from `destination` on, in order (`cdecl`,
/// six words: first, last, destination and three tag words it does not read). Answers the
/// destination's end, `destination + (last - first) / 0x3C * 0x3C` (a signed division).
pub fn copy_assign(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag_3: u32,
    _tag_4: u32,
    _tag_5: u32,
) -> u32 {
    let end = control_count(last.wrapping_sub(first))
        .wrapping_mul(CONTROL_SIZE)
        .wrapping_add(destination);
    let mut target = destination;
    let mut element = first;
    while element != last {
        assign_control(e, target, element);
        target = target.wrapping_add(CONTROL_SIZE);
        element = element.wrapping_add(CONTROL_SIZE);
    }
    end
}

// Typed from 00aaf7e0
/// The controls' uninitialized copy (`cdecl`, four words: first, last, destination, allocator)
/// through [`uninitialized_copy_each`] with two tag words. Answers the destination's end.
pub fn uninitialized_copy(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00aa_fa80,
        uninitialized_copy_each(e, first, last, destination, allocator, 0u32, 0u32)
    )
}

// Typed from 00aaf860
/// The controls' backward copy (`cdecl`, six words: first, last, end and three tag bytes, of which
/// only the first is read) through [`copy_backward`] with the first tag byte and two zeros (the
/// exe's second is a stack byte its callee never reads). Answers what that answers.
pub fn move_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    end: u32,
    tag: u32,
    _tag_4: u32,
    _tag_5: u32,
) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00aa_f9a0,
        copy_backward(e, first, last, end, tag & 0xff, 0u32, 0u32)
    )
}

// Typed from 00aaf8a0
/// `count` controls copy-constructed ([`copy_construct`]) from the one at `value` from
/// `destination` on, null slots skipped (`cdecl`, six words: destination, count, the value's
/// address, the allocator and two tags).
pub fn fill_construct(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag_4: u32,
    _tag_5: u32,
) {
    let mut destination = destination;
    let mut count = count;
    while count > 0 {
        if destination != 0 {
            typed_call!(
                super::FAMILY,
                0x00aa_ec10,
                copy_construct(e, Ptr::new(destination), Ptr::new(value))
            );
        }
        count -= 1;
        destination = destination.wrapping_add(CONTROL_SIZE);
    }
}

// Typed from 00aaf9a0
/// The linear controls' backward copy (`cdecl`, six words: first, last, the destination's end and
/// three tag words it does not read). From the back, each control before `last` down to `first`
/// is assigned to the one before the destination's end ([`assign_control`]). Answers the
/// destination's new start, `end - (last - first) / 0x3C * 0x3C` (a signed division).
pub fn copy_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    end: u32,
    _tag_3: u32,
    _tag_4: u32,
    _tag_5: u32,
) -> u32 {
    let start =
        end.wrapping_sub(control_count(last.wrapping_sub(first)).wrapping_mul(CONTROL_SIZE));
    let mut target = end;
    let mut source = last;
    while first != source {
        source = source.wrapping_sub(CONTROL_SIZE);
        target = target.wrapping_sub(CONTROL_SIZE);
        assign_control(e, target, source);
    }
    start
}

// Typed from 00aafa30
/// The same uninitialized copy of controls as [`uninitialized_copy`] (`cdecl`, four words), the
/// instance `_Insert_n` uses for the controls before `where`. Answers the destination's end.
pub fn uninitialized_copy_after(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00aa_fa80,
        uninitialized_copy_each(e, first, last, destination, allocator, 0u32, 0u32)
    )
}

// Typed from 00aafa80
/// The controls from `first` to `last` copy-constructed ([`copy_construct`]) from `destination`
/// on, null slots skipped (`cdecl`, six words: first, last, destination, allocator and two tags).
/// Answers the destination's end.
pub fn uninitialized_copy_each(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _allocator: u32,
    _tag_4: u32,
    _tag_5: u32,
) -> u32 {
    let mut first = first;
    let mut destination = destination;
    while first != last {
        if destination != 0 {
            typed_call!(
                super::FAMILY,
                0x00aa_ec10,
                copy_construct(e, Ptr::new(destination), Ptr::new(first))
            );
        }
        destination = destination.wrapping_add(CONTROL_SIZE);
        first = first.wrapping_add(CONTROL_SIZE);
    }
    destination
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_af10, read_from_file(Ptr, Ptr, u32) -> bool),
        entry!(0x00aa_bdb0, control_value(Ptr, i32, i32, i32, u32) -> f32),
        entry!(0x00aa_bf30, set_control(Ptr, i32, i32, i32, f32, u32)),
        entry!(0x00aa_c170, set_column(Ptr, i32, i32, u32, u32)),
        entry!(0x00aa_c3f0, table_value(Ptr, i32, i32, i32, u32) -> f32),
        entry!(0x00aa_c820, set_table_value(Ptr, i32, i32, i32, f32, u32)),
        entry!(0x00aa_cdb0, race_value(Ptr, i32, i32, u32) -> f32),
        entry!(0x00aa_cf40, set_race_value(Ptr, i32, i32, f32, u32)),
        entry!(0x00aa_d140, randomize(Ptr, i32, u32)),
        entry!(0x00aa_d500, jitter(Ptr, f32, u32, u32)),
        entry!(0x00aa_d6b0, jitter_first_column(Ptr, f32, u32, u32)),
        entry!(0x00aa_d890, reflect(Ptr, i32, u32)),
        entry!(0x00aa_dac0, tween(Ptr, i32, i32, f32, u32, u32, u32)),
        entry!(0x00aa_dd20, inverse_2x2(u32, u32) -> u32),
        entry!(0x00aa_dde0, resize_to(Ptr, u32)),
        entry!(0x00aa_de20, default_construct(Ptr) -> Ptr),
        entry!(0x00aa_df50, resize_with(Ptr, u32, ControlWords)),
        entry!(0x00aa_e200, erase(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00aa_e3a0, insert_copies(Ptr, u32, u32, u32, u32)),
        entry!(0x00aa_ec10, copy_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00aa_ecb0, advance(Ptr, u32) -> Ptr),
        entry!(0x00aa_f2b0, times_vector_2x2(u32, u32, u32) -> u32),
        entry!(0x00aa_f6f0, fill_assign(u32, u32, u32)),
        entry!(0x00aa_f750, copy_assign(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00aa_f7e0, uninitialized_copy(u32, u32, u32, u32) -> u32),
        entry!(0x00aa_f860, move_backward(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00aa_f8a0, fill_construct(u32, u32, u32, u32, u32, u32)),
        entry!(0x00aa_f9a0, copy_backward(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00aa_fa30, uninitialized_copy_after(u32, u32, u32, u32) -> u32),
        entry!(0x00aa_fa80, uninitialized_copy_each(u32, u32, u32, u32, u32, u32) -> u32),
    ]
}
