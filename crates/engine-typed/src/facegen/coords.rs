//! The face coordinate blocks (`BSFaceGenManager`'s face coordinates: two rows of two
//! `FR2MatrixVTC<float>` matrices, `row * 0x40 + column * 0x20`) and the manager's controls on them.
//!
//! - [`sum_coordinates`]: the sum of two blocks (`00652af0`), what the race's face data and the face
//!   menu's slider refresh build a face's coordinates with. The race menu's slider refresh
//!   (`007b16d0`) runs it once a slider, about 150 times a click on a preset or a hair (a 2026-11-24
//!   profile of the menu), and each element of each matrix went through five calls by address in
//!   the translation (the vector's size in each source's checked element, then its size, capacity
//!   and uninitialised fill in the append). Here the elements of a matrix are summed and appended in
//!   one loop with plain loads and stores when nothing can differ from the exe's steps; else element
//!   by element as the exe goes. `FR2MatrixVTC<float>::operator=` (`006581e0`), the vector's checked
//!   element (`006578b0`) and its append (`006578e0`), which the translation reaches with plain Rust
//!   calls, run here in place, with the same calls by address (the assignment's two checked
//!   elements as `typed_call!`s, which that translation makes by address); the vector's size
//!   (`00662820`), capacity (`0060b860`) and one-float fill (`0060b8a0`), which only read the
//!   vector's words or copy the float, are plain loads and stores. The fill copies with
//!   `FLD`/`FSTP`, which would quiet a signalling NaN; a plain store is the same here because every
//!   float appended is an x87 sum, never a signalling NaN.
//! - The rest of the block API (fgH2): the copy (`CopyFaceGenCoord`, `006529a0`), `GetFaceGenCoord`
//!   and `InitFaceGenCoord` (`006521e0`, `006521f0`), the compare, difference and scale of blocks
//!   (`00652900`, `00652e00`, `00653000`), a statistic's set and the statistics' count (`00652320`,
//!   `006521b0`), the controls on the manager's +0x118 (`00652440`, `00652470`, `006524e0`,
//!   `00652fc0`), the debug sweep of an actor's face (`00652510`) and the float fills (`00653dc0`,
//!   `SetToZero` `00653e20`). They make the translation's calls by address in its order; the
//!   manager (`GetInstance`, which the translations run as a plain Rust call) is its word at
//!   `011d59e8`, called for only when there is none yet, as the face statistic does.
//!
//! **Floats.** The block sums are reached on main and on loading threads (a head made for an NPC),
//! so the family's [`Threads::Both`] holds: each sum keeps the translation's x87 steps (one
//! float loaded, the other added, the result stored) at the running thread's precision, and so do
//! the difference, the statistic's set and the sweep's step.
//!
//! [`Threads::Both`]: engine_core::typed::Threads::Both

// The float tests are NaN-aware as the exe's compares are (a NaN takes the `else` side).
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// A matrix's dimensions (`thiscall`: the words at `+0x18` and `+0x1c`) and its resize
/// (`thiscall`: rows, columns).
const MATRIX_ROWS: u32 = 0x0096_11e0;
const MATRIX_COLUMNS: u32 = 0x0044_1110;
const MATRIX_RESIZE: u32 = 0x0060_b340;
/// `FR2MatrixVTC<float>::operator=` (`thiscall`: the source), which the copy calls by address.
const MATRIX_ASSIGN: u32 = 0x0065_81e0;
/// The storage's resize in the assignment (`thiscall`: the count) and `memcpy` (cdecl).
const STORAGE_RESIZE: u32 = 0x0060_b3f0;
const MEMCPY: u32 = 0x0040_1460;
/// The float vector's clear (`thiscall`).
const VECTOR_CLEAR: u32 = 0x0044_a0a0;
/// The append past the capacity: the end iterator (`thiscall`: its result) and the insert
/// (`thiscall`: result, the iterator's two words, the value's address).
const VECTOR_END: u32 = 0x0065_f550;
const VECTOR_INSERT: u32 = 0x0065_7c50;
/// `_invalid_parameter_noinfo`: the checked element's call past the end.
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// The limit's steps: the matrix's length (`thiscall`, `ST0`), the square root (cdecl: a float,
/// `ST0`), the matrix's scale (`thiscall`: a float); the `double` 0.0 the limit is compared with.
const MATRIX_LENGTH: u32 = 0x0065_88a0;
const SQUARE_ROOT: u32 = 0x0040_19b0;
const MATRIX_SCALE: u32 = 0x0065_8650;
const ZERO: u32 = 0x0101_2060;

/// A matrix's words: its dimensions, and its `std::vector<float>`'s first, last and end of storage.
const ROWS: u32 = 0x18;
const COLUMNS: u32 = 0x1c;
const FIRST: u32 = 0xc;
const LAST: u32 = 0x10;
const END: u32 = 0x14;

// Typed from 00652af0
/// Combines two coordinate blocks into `destination` (cdecl, five words: the blocks, the
/// destination, a byte and a `float` limit). Nothing without a destination or without both
/// sources; with one source it is copied (`BSFaceGenManager::CopyFaceGenCoord` with 0, 0).
/// Otherwise each of the 2 x 2 matrices takes the first source's size (or 0 by 0 when that has
/// none); row 1 with the byte set takes the first source's values, the others the element-wise
/// sums of both, each matrix then limited.
pub fn sum_coordinates(
    e: &mut Engine,
    first: u32,
    second: u32,
    destination: u32,
    copy_row_1: u8,
    limit: f32,
) {
    if destination == 0 || (first == 0 && second == 0) {
        return;
    }
    if first == 0 {
        typed_call!(
            super::FAMILY,
            0x0065_29a0,
            copy_coordinates(e, second, destination, 0, 0)
        );
        return;
    }
    if second == 0 {
        typed_call!(
            super::FAMILY,
            0x0065_29a0,
            copy_coordinates(e, first, destination, 0, 0)
        );
        return;
    }
    let limit = limit.to_bits();
    for row in 0..2u32 {
        for column in 0..2u32 {
            let offset = row * 0x40 + column * 0x20;
            let from = first.wrapping_add(offset);
            let other = second.wrapping_add(offset);
            let to = destination.wrapping_add(offset);
            let rows = e.call(MATRIX_ROWS, &args![from]).u32();
            let columns = e.call(MATRIX_COLUMNS, &args![from]).u32();
            if rows == 0 || columns == 0 {
                e.call(MATRIX_RESIZE, &args![to, 0u32, 0u32]);
                continue;
            }
            e.call(MATRIX_RESIZE, &args![to, rows, columns]);
            if row == 1 && copy_row_1 != 0 {
                assign(e, to, from);
                limit_matrix(e, to, rows, limit);
            } else {
                let count = rows.wrapping_mul(columns);
                e.call(VECTOR_CLEAR, &args![to]);
                if !sum_in_place(e, from, other, to, count) {
                    sum_by_element(e, from, other, to, count);
                }
                limit_matrix(e, to, rows, limit);
            }
        }
    }
}

// Typed from 006529a0
/// `BSFaceGenManager::CopyFaceGenCoord` (cdecl: the source block, the destination block, two
/// bytes): nothing for a null block; each matrix of `source` with both dimensions takes them in
/// `destination`, and its values (`006581e0`) when `first` is set and the row is 0, `second` is
/// set and the row is 1, or the two bytes are equal; any other matrix becomes 0 by 0.
pub fn copy_coordinates(e: &mut Engine, source: u32, destination: u32, first: u8, second: u8) {
    if source == 0 || destination == 0 {
        return;
    }
    for row in 0..2u32 {
        for column in 0..2u32 {
            let from = source + row * 0x40 + column * 0x20;
            let to = destination + row * 0x40 + column * 0x20;
            if e.call(MATRIX_ROWS, &args![from]).u32() != 0
                && e.call(MATRIX_COLUMNS, &args![from]).u32() != 0
            {
                let columns = e.call(MATRIX_COLUMNS, &args![from]).u32();
                let rows = e.call(MATRIX_ROWS, &args![from]).u32();
                e.call(MATRIX_RESIZE, &args![to, rows, columns]);
                if (first != 0 && row == 0) || (second != 0 && row == 1) || first == second {
                    e.call(MATRIX_ASSIGN, &args![to, from]);
                }
            } else {
                e.call(MATRIX_RESIZE, &args![to, 0u32, 0u32]);
            }
        }
    }
}

/// `FR2MatrixVTC<float>::operator=` (`006581e0`, called plainly here by the translation): unless
/// it is itself, `this` takes the source's dimensions, sizes its storage (`0060b3f0` with their
/// product) and copies the values (`memcpy` of the product times 4 bytes, from element 0 of each,
/// `006578b0`, which that translation calls by address).
fn assign(e: &mut Engine, this: u32, source: u32) {
    if this == source {
        return;
    }
    let rows = e.mem.u32(source.wrapping_add(ROWS));
    e.mem.set_u32(this.wrapping_add(ROWS), rows);
    let columns = e.mem.u32(source.wrapping_add(COLUMNS));
    e.mem.set_u32(this.wrapping_add(COLUMNS), columns);
    let count = e
        .mem
        .u32(this.wrapping_add(ROWS))
        .wrapping_mul(e.mem.u32(this.wrapping_add(COLUMNS)));
    e.call(STORAGE_RESIZE, &args![this, count]);
    let bytes = e
        .mem
        .u32(this.wrapping_add(ROWS))
        .wrapping_mul(e.mem.u32(this.wrapping_add(COLUMNS)))
        << 2;
    let from = typed_call!(
        super::FAMILY,
        0x0065_78b0,
        super::matrix::float_at(e, Ptr::new(source), 0)
    );
    let to = typed_call!(
        super::FAMILY,
        0x0065_78b0,
        super::matrix::float_at(e, Ptr::new(this), 0)
    );
    e.call(MEMCPY, &args![to, from, bytes]);
}

/// A float vector's element count as `00662820` computes it (signed, `SAR` by 2) and its
/// capacity as `0060b860` does (0 without storage), both as the unsigned words their callers
/// compare.
fn size_and_capacity(e: &Engine, vector: u32) -> (u32, u32) {
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    let last = e.mem.u32(vector.wrapping_add(LAST));
    let end = e.mem.u32(vector.wrapping_add(END));
    let size = ((last.wrapping_sub(first) as i32) >> 2) as u32;
    let capacity = if first == 0 {
        0
    } else {
        ((end.wrapping_sub(first) as i32) >> 2) as u32
    };
    (size, capacity)
}

/// The vector's checked element (`006578b0`): `_invalid_parameter_noinfo` when `index` is not
/// below the size, then the address of float `index`.
fn element(e: &mut Engine, vector: u32, index: u32) -> u32 {
    let (size, _) = size_and_capacity(e, vector);
    if index >= size {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem
        .u32(vector.wrapping_add(FIRST))
        .wrapping_add(index.wrapping_mul(4))
}

/// The vector's append (`006578e0`) of the float at `value`: within the capacity stored at the end
/// (`0060b8a0`'s one-float fill) and the end moved past it, else inserted at the end iterator
/// (`0065f550`, `00657c50`) in the translation's frame.
fn append(e: &mut Engine, vector: u32, value: u32) {
    let (size, capacity) = size_and_capacity(e, vector);
    if size < capacity {
        let end = e.mem.u32(vector.wrapping_add(LAST));
        let float = e.mem.u32(value);
        e.mem.set_u32(end, float);
        e.mem
            .set_u32(vector.wrapping_add(LAST), end.wrapping_add(4));
        return;
    }
    e.with_stack(0x10, |e, slots| {
        let end_slot = slots.addr();
        let result = end_slot + 8;
        let end = e.call(VECTOR_END, &args![vector, end_slot]).u32();
        let first = e.mem.u32(end);
        let second = e.mem.u32(end.wrapping_add(4));
        e.call(VECTOR_INSERT, &args![vector, result, first, second, value]);
    });
}

/// One element's sum as the translation makes it: the first source's float loaded, the second's
/// added, the result stored as a float.
#[inline]
fn summed(a: u32, b: u32) -> u32 {
    x87_store32(x87_add(
        x87_load32(x87_quiet_bits(a)),
        x87_m32(x87_quiet_bits(b)),
    ))
}

/// Whether `[a, a + a_len)` and `[b, b + b_len)` share a byte (64-bit ends: no wrapping).
fn overlaps(a: u64, a_len: u64, b: u64, b_len: u64) -> bool {
    a_len != 0 && b_len != 0 && a < b + b_len && b < a + a_len
}

/// The element loop in one pass: `count` sums of the two sources' floats appended to `to`.
/// Answers false, having written nothing (it reads the three vectors' words, as the element loop
/// does), unless every checked element is within its
/// source (no `_invalid_parameter_noinfo`), every append is within `to`'s capacity (none
/// inserts), the floats it writes overlap nothing the loop reads (both sources' floats, the
/// three vectors' words) and nothing passes 4 GB.
fn sum_in_place(e: &mut Engine, from: u32, other: u32, to: u32, count: u32) -> bool {
    if count == 0 {
        return false;
    }
    let (from_size, _) = size_and_capacity(e, from);
    let (other_size, _) = size_and_capacity(e, other);
    let (to_size, to_capacity) = size_and_capacity(e, to);
    // Each append tests `size < capacity` with the size one more each time.
    if count > from_size
        || count > other_size
        || u64::from(to_size) + u64::from(count) > u64::from(to_capacity)
    {
        return false;
    }
    let bytes = 4 * u64::from(count);
    let from_data = e.mem.u32(from.wrapping_add(FIRST));
    let other_data = e.mem.u32(other.wrapping_add(FIRST));
    let written = e.mem.u32(to.wrapping_add(LAST));
    let limit = 1u64 << 32;
    if [from_data, other_data, written]
        .iter()
        .any(|&at| u64::from(at) + bytes > limit)
    {
        return false;
    }
    let read = [
        (u64::from(from_data), bytes),
        (u64::from(other_data), bytes),
        (u64::from(from.wrapping_add(FIRST)), 8),
        (u64::from(other.wrapping_add(FIRST)), 8),
        (u64::from(to.wrapping_add(FIRST)), 12),
    ];
    if read
        .iter()
        .any(|&(at, len)| overlaps(u64::from(written), bytes, at, len))
    {
        return false;
    }
    let n = count as usize;
    let mut a = vec![0u8; 4 * n];
    let mut b = vec![0u8; 4 * n];
    e.mem.read(from_data, &mut a);
    e.mem.read(other_data, &mut b);
    let mut out = vec![0u8; 4 * n];
    for ((sum, x), y) in out
        .chunks_exact_mut(4)
        .zip(a.chunks_exact(4))
        .zip(b.chunks_exact(4))
    {
        let x = u32::from_le_bytes([x[0], x[1], x[2], x[3]]);
        let y = u32::from_le_bytes([y[0], y[1], y[2], y[3]]);
        sum.copy_from_slice(&summed(x, y).to_le_bytes());
    }
    e.mem.write(written, &out);
    e.mem.set_u32(
        to.wrapping_add(LAST),
        written.wrapping_add(count.wrapping_mul(4)),
    );
    true
}

/// The element loop as the translation goes: each source's checked element, the sum, and its
/// append from a stack word.
fn sum_by_element(e: &mut Engine, from: u32, other: u32, to: u32, count: u32) {
    for index in 0..count {
        let a = element(e, from, index);
        let a = e.mem.u32(a);
        let b = element(e, other, index);
        let b = e.mem.u32(b);
        let sum = summed(a, b);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), sum);
            append(e, to, slot.addr());
        });
    }
}

/// The coordinate scaling of `00652af0`: when `limit` is above 0.0 and below the square root of
/// the matrix's length over its rows, the matrix is scaled by their quotient.
fn limit_matrix(e: &mut Engine, matrix: u32, rows: u32, limit: u32) {
    let zero: f64 = e.global(ZERO);
    if !(x87_load32(limit) > zero) {
        return;
    }
    let length = e.call(MATRIX_LENGTH, &args![matrix]).f64();
    let quotient = x87_store32(x87_div(length, f64::from(rows)));
    let root = e.call(SQUARE_ROOT, &args![quotient]).f64();
    let root = x87_store32(root);
    if x87_load32(limit) < x87_load32(root) {
        let scale = x87_store32(x87_div(x87_load32(limit), x87_m32(root)));
        e.call(MATRIX_SCALE, &args![matrix, scale]);
    }
}

/// `BSFaceGenManager::GetInstance`.
const GET_INSTANCE: u32 = 0x0065_1b30;
/// The manager's controls (`FanGenCtlsGrpC`, +0x118): a control's value (`thiscall`: 0, two
/// indices, a table; `ST0`), the set of a column's controls (`thiscall`: 0, the column, the
/// values, the table) and the random step (`thiscall`: a float, two tables).
const CONTROLS: u32 = 0x118;
const CONTROL_VALUE: u32 = 0x00aa_bdb0;
const SET_CONTROLS: u32 = 0x00aa_c170;
const CONTROLS_STEP: u32 = 0x00aa_d6b0;
/// The matrices' operations: the statistic's matrix of an entry (`thiscall`: the result), the
/// product with a float (`thiscall`: the result, the float), the sum into (`thiscall`: the other),
/// whether two differ (`thiscall`: the other), the constructor and destructor.
const STATISTIC_MATRIX: u32 = 0x0065_87a0;
const MATRIX_TIMES: u32 = 0x0065_8260;
const MATRIX_ADD: u32 = 0x0065_86c0;
const MATRICES_DIFFER: u32 = 0x0065_7880;
const MATRIX_CONSTRUCT: u32 = 0x0044_9610;
const MATRIX_DESTRUCT: u32 = 0x0044_9680;
/// The float vector's checked element (`thiscall`: the index) and append (`thiscall`: the float's
/// address).
const VECTOR_ELEMENT: u32 = 0x0065_78b0;
const VECTOR_APPEND: u32 = 0x0065_78e0;
/// The exception-aware array constructor iterator (stdcall: block, size, count, constructor,
/// destructor) and its destructor iterator (stdcall: block, size, count, destructor).
const ARRAY_CONSTRUCT: u32 = 0x00ec_782f;
const ARRAY_DESTRUCT: u32 = 0x00ec_5fce;
/// The sweep: `TESNPC::GetFaceCoord` (`thiscall`: the block), the list's count and item
/// (`thiscall`), the owner of a model (cdecl), the form's face block (`thiscall`), its sex
/// (`thiscall`), the race's coordinates for a sex (`thiscall`: the sex); the index (`011d59f0`)
/// and direction byte (`011d59e1`); the `double`s 0.1, 10.0, -10.0 and 1.0.
const FACE_COORD: u32 = 0x0060_3ad0;
const LIST_COUNT: u32 = 0x0043_b480;
const LIST_ITEM: u32 = 0x0043_b4a0;
const OBJECT_OF: u32 = 0x0060_7310;
const FORM_FACE: u32 = 0x0060_1800;
const FORM_SEX: u32 = 0x005f_0cc0;
const RACE_COORDINATES: u32 = 0x005d_9fb0;
const SWEEP_INDEX: u32 = 0x011d_59f0;
const SWEEP_DOWN: u32 = 0x011d_59e1;
const SWEEP_STEP: u32 = 0x0101_ffa0;
const SWEEP_TOP: u32 = 0x0102_0758;
const SWEEP_BOTTOM: u32 = 0x0106_5770;
const ONE: u32 = 0x0101_2070;
/// The fill (cdecl: block, byte, count) and the `float` the plain fill copies.
const FILL: u32 = 0x0040_3d30;
const FILL_VALUE: u32 = 0x0101_6970;

/// The manager (`BSFaceGenManager::GetInstance`).
fn manager(e: &mut Engine) -> u32 {
    typed_call!(super::FAMILY, 0x0065_1b30, super::manager::get_instance(e))
}

/// The manager's statistics vector for `row`, `column` (+0xb8, `row * 0x30 + column * 0x18`).
fn statistics(e: &mut Engine, row: u32, column: u32) -> Ptr {
    Ptr::new(
        manager(e)
            .wrapping_add(row.wrapping_mul(0x30))
            .wrapping_add(0xb8)
            .wrapping_add(column.wrapping_mul(0x18)),
    )
}

/// The matrix (`row`, `column`) of the block at `block`.
fn matrix_of(block: u32, row: u32, column: u32) -> u32 {
    block
        .wrapping_add(row.wrapping_shl(6))
        .wrapping_add(column.wrapping_shl(5))
}

// Typed from 006521b0
/// The number of statistics for `row`, `column` (cdecl, two words) minus one.
pub fn last_statistic(e: &mut Engine, row: u32, column: u32) -> i32 {
    let entries = statistics(e, row, column);
    typed_call!(
        super::FAMILY,
        0x0065_7a30,
        super::model_files::statistic_count(e, entries)
    )
    .wrapping_sub(1)
}

// Typed from 006521e0
/// `BSFaceGenManager::GetFaceGenCoord` (no arguments): the coordinate block 8 bytes into the
/// manager (`GetInstance`, called by address as the exe calls it).
pub fn face_coordinates(e: &mut Engine) -> u32 {
    e.call(GET_INSTANCE, &args![]).u32().wrapping_add(8)
}

// Typed from 006521f0
/// `BSFaceGenManager::InitFaceGenCoord` (cdecl, one word): sizes a block's matrices 50 by 1, 30 by
/// 1 (+0x20) and 50 by 1 (+0x40); nothing for null.
pub fn init_coordinates(e: &mut Engine, block: u32) {
    if block == 0 {
        return;
    }
    e.call(MATRIX_RESIZE, &args![block, 0x32u32, 1u32]);
    e.call(
        MATRIX_RESIZE,
        &args![block.wrapping_add(0x20), 0x1eu32, 1u32],
    );
    e.call(
        MATRIX_RESIZE,
        &args![block.wrapping_add(0x40), 0x32u32, 1u32],
    );
}

// Typed from 00652320
/// Sets statistic `index` of the block's matrix (`row`, `column`) to `value` (cdecl, five words):
/// for a block and an index below the statistics' count (unsigned), the statistic's matrix
/// (`006587a0` of the entry into a stack matrix) times `value` minus the statistic now
/// ([`super::matrix::shape_statistic`]; `00658260` into a second stack matrix) is added to the
/// block's matrix (`006586c0`); both stack matrices are destroyed.
pub fn set_statistic(e: &mut Engine, block: u32, row: u32, column: u32, index: u32, value: f32) {
    if block == 0 {
        return;
    }
    let entries = statistics(e, row, column);
    let count = typed_call!(
        super::FAMILY,
        0x0065_7a30,
        super::model_files::statistic_count(e, entries)
    );
    if index >= count as u32 {
        return;
    }
    let current = typed_call!(
        super::FAMILY,
        0x0065_2230,
        super::matrix::shape_statistic(e, block, row, column, index)
    )
    .to_bits();
    let difference = x87_store32(x87_sub(x87_load32(value.to_bits()), x87_m32(current)));
    e.with_stack(0x40, |e, matrices| {
        let product = matrices.addr();
        let statistic = product + 0x20;
        let entries = statistics(e, row, column);
        let entry = typed_call!(
            super::FAMILY,
            0x0065_7a50,
            super::model_files::statistic_at(e, entries, index)
        );
        let made = e.call(STATISTIC_MATRIX, &args![entry, statistic]).u32();
        let scaled = e
            .call(
                MATRIX_TIMES,
                &args![made, product, x87_quiet_bits(difference)],
            )
            .u32();
        e.call(MATRIX_ADD, &args![matrix_of(block, row, column), scaled]);
        typed_call!(
            super::FAMILY,
            0x0044_9680,
            super::matrix::matrix_drop(e, product)
        );
        typed_call!(
            super::FAMILY,
            0x0044_9680,
            super::matrix::matrix_drop(e, statistic)
        );
    });
}

// Typed from 00652440
/// A control's value on the manager's controls (cdecl, three words: the table, two indices; the
/// result in `ST0`): `00aabdb0` with 0, the indices and the table.
pub fn control_value(e: &mut Engine, table: u32, first: u32, second: u32) -> f64 {
    let controls = manager(e).wrapping_add(CONTROLS);
    e.call(CONTROL_VALUE, &args![controls, 0u32, first, second, table])
        .f64()
}

// Typed from 00652470
/// Sets one of a column's two controls (cdecl, four words: the table, the slot, the column, the
/// value): two stack floats, the slot's the value and the other's its control's value now
/// ([`control_value`], stored as a float), given to [`set_controls`], whose answer is answered.
pub fn set_control(e: &mut Engine, table: u32, slot: u32, column: u32, value: f32) -> u32 {
    e.with_stack(8, |e, values| {
        for index in 0..2u32 {
            let word = if index == slot {
                x87_quiet_bits(value.to_bits())
            } else {
                x87_store32(typed_call!(
                    super::FAMILY,
                    0x0065_2440,
                    control_value(e, table, index, column)
                ))
            };
            e.mem.set_u32(values.addr() + 4 * index, word);
        }
        let values = values.addr();
        typed_call!(
            super::FAMILY,
            0x0065_24e0,
            set_controls(e, table, column, values)
        )
    })
}

// Typed from 006524e0
/// Sets a column's controls on the manager's controls (cdecl, three words: the table, the column,
/// the values): `00aac170` with 0, the column, the values and the table; its `EAX` answered.
pub fn set_controls(e: &mut Engine, table: u32, column: u32, values: u32) -> u32 {
    let controls = manager(e).wrapping_add(CONTROLS);
    e.call(SET_CONTROLS, &args![controls, 0u32, column, values, table])
        .u32()
}

// Typed from 00652510
/// The debug sweep of an actor's face (cdecl, one word). The base form (`007af430`) and the
/// actor's slot 0x1d0 (then that object's slot 0xc). Three stack blocks of four matrices are made;
/// the first two take the form's face coordinates (`TESNPC::GetFaceCoord`). The statistic at
/// `011d59f0` of the first moves by 0.1, up or down by the byte at `011d59e1` (turning once not
/// below 10.0, or at -10.0 or below), and is set in the second ([`set_statistic`]); the third
/// takes the difference ([`difference`]). Over the actor's two lists (slots 0x1ac and 0x1b0) each
/// item's model (slot 0x1c) whose owner (`00607310`) answers slot 0x94 gets the third block
/// (`0065a970`). Last the race's coordinates for the form's sex (`005d9fb0` on the form's +0x10c
/// list's first) and the second block give their difference to the form's face block
/// (`00601800`); the blocks are destroyed, last first.
pub fn debug_sweep(e: &mut Engine, actor: u32) {
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
    let object = e.vcall(actor, 0x1d0, &args![]).u32();
    if object != 0 {
        e.vcall(object, 0xc, &args![]);
    }
    e.with_stack(0x180, |e, blocks| {
        let first = blocks.addr();
        let second = first + 0x80;
        let third = first + 0x100;
        for block in [first, second, third] {
            e.call(
                ARRAY_CONSTRUCT,
                &args![block, 0x20u32, 4u32, MATRIX_CONSTRUCT, MATRIX_DESTRUCT],
            );
        }
        e.call(FACE_COORD, &args![form, first]);
        e.call(FACE_COORD, &args![form, second]);
        let index = e.global::<u32>(SWEEP_INDEX);
        let mut value = typed_call!(
            super::FAMILY,
            0x0065_2230,
            super::matrix::shape_statistic(e, first, 0, 0, index)
        )
        .to_bits();
        if e.global::<u8>(SWEEP_DOWN) != 0 {
            value = x87_store32(x87_add(x87_load32(value), e.global::<f64>(SWEEP_STEP)));
            if x87_load32(value) >= e.global::<f64>(SWEEP_TOP) {
                e.set_global(SWEEP_DOWN, 0u8);
            }
        } else {
            value = x87_store32(x87_sub(x87_load32(value), e.global::<f64>(SWEEP_STEP)));
            if x87_load32(value) <= e.global::<f64>(SWEEP_BOTTOM) {
                e.set_global(SWEEP_DOWN, 1u8);
            }
        }
        let index = e.global::<u32>(SWEEP_INDEX);
        let value = f32::from_bits(x87_quiet_bits(value));
        typed_call!(
            super::FAMILY,
            0x0065_2320,
            set_statistic(e, second, 0, 0, index, value)
        );
        typed_call!(
            super::FAMILY,
            0x0065_2e00,
            difference(e, first, second, third, 0)
        );
        let mut list = e.vcall(actor, 0x1ac, &args![0u32]).u32();
        for _ in 0..2 {
            let count = e.call(LIST_COUNT, &args![list]).u32();
            for item in 0..count {
                let entry = e.call(LIST_ITEM, &args![list, item]).u32();
                let model = if entry == 0 {
                    0
                } else {
                    e.vcall(entry, 0x1c, &args![]).u32()
                };
                if model == 0 {
                    continue;
                }
                let owner = e.call(OBJECT_OF, &args![model]).u32();
                let target = if owner == 0 {
                    0
                } else {
                    e.vcall(owner, 0x94, &args![]).u32()
                };
                if target != 0 {
                    typed_call!(
                        super::FAMILY,
                        0x0065_a970,
                        super::head::apply_coordinates(e, Ptr::new(target), third, model, 0)
                    );
                }
            }
            list = e.vcall(actor, 0x1b0, &args![0u32]).u32();
        }
        let face = e.call(FORM_FACE, &args![form]).u32();
        let sex = e.call(FORM_SEX, &args![form]).u32();
        let holder = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, form.wrapping_add(0x10c))
        );
        let source = e.call(RACE_COORDINATES, &args![holder, sex]).u32();
        typed_call!(
            super::FAMILY,
            0x0065_2e00,
            difference(e, source, second, face, 0)
        );
        for block in [third, second, first] {
            e.call(
                ARRAY_DESTRUCT,
                &args![block, 0x20u32, 4u32, MATRIX_DESTRUCT],
            );
        }
    });
}

// Typed from 00652900
/// Whether two blocks differ (cdecl, two words): true for two null blocks (as the exe answers),
/// false when only one is null, otherwise whether any pair of their four matrices differs
/// (`00657880`).
pub fn coordinates_differ(e: &mut Engine, first: u32, second: u32) -> bool {
    if first == 0 && second == 0 {
        return true;
    }
    if first == 0 || second == 0 {
        return false;
    }
    for row in 0..2u32 {
        for column in 0..2u32 {
            let this = matrix_of(first, row, column);
            let other = matrix_of(second, row, column);
            if e.call(MATRICES_DIFFER, &args![this, other]).bool() {
                return true;
            }
        }
    }
    false
}

// Typed from 00652e00
/// The difference of two blocks into `result` (cdecl, four words: two blocks, the result, a
/// flag): nothing unless all three are set. Each result matrix takes the first block's dimensions
/// (0 by 0 when one is 0); row 1 with the flag set copies the first block's matrix (`006581e0`),
/// any other is emptied (`0044a0a0`) and gets `second - first` for each element (the checked
/// element `006578b0` of each, the difference appended from a stack float, `006578e0`).
pub fn difference(e: &mut Engine, first: u32, second: u32, result: u32, flag: u8) {
    if first == 0 || second == 0 || result == 0 {
        return;
    }
    for row in 0..2u32 {
        for column in 0..2u32 {
            let a = matrix_of(first, row, column);
            let b = matrix_of(second, row, column);
            let out = matrix_of(result, row, column);
            let rows = e.call(MATRIX_ROWS, &args![a]).u32();
            let columns = e.call(MATRIX_COLUMNS, &args![a]).u32();
            if rows == 0 || columns == 0 {
                e.call(MATRIX_RESIZE, &args![out, 0u32, 0u32]);
                continue;
            }
            e.call(MATRIX_RESIZE, &args![out, rows, columns]);
            if row == 1 && flag != 0 {
                e.call(MATRIX_ASSIGN, &args![out, a]);
                continue;
            }
            let count = rows.wrapping_mul(columns);
            e.call(VECTOR_CLEAR, &args![out]);
            for index in 0..count {
                let from = e.call(VECTOR_ELEMENT, &args![a, index]).u32();
                let low = x87_quiet_bits(e.mem.u32(from));
                let to = e.call(VECTOR_ELEMENT, &args![b, index]).u32();
                let high = x87_quiet_bits(e.mem.u32(to));
                let step = x87_store32(x87_sub(x87_load32(high), x87_m32(low)));
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), step);
                    e.call(VECTOR_APPEND, &args![out, slot]);
                });
            }
        }
    }
}

// Typed from 00652fc0
/// The controls' random step (`00aad6b0` on the manager's +0x118 with the float and the two
/// blocks; cdecl, three words) when both blocks are set.
pub fn controls_step(e: &mut Engine, value: f32, first: u32, second: u32) {
    if second == 0 || first == 0 {
        return;
    }
    let controls = manager(e).wrapping_add(CONTROLS);
    e.call(
        CONTROLS_STEP,
        &args![controls, x87_quiet_bits(value.to_bits()), first, second],
    );
}

// Typed from 00653000
/// Scales a block (cdecl, three words: a float, the block, a flag): for a block and a value not
/// below 0.0 and not above 1.0 (a NaN passes both), each matrix with both dimensions is scaled
/// (`00658650`; the exe's test of the row and the flag lets every matrix through).
pub fn scale_coordinates(e: &mut Engine, value: f32, block: u32, _flag: u8) {
    if block == 0 {
        return;
    }
    let loaded = x87_load32(value.to_bits());
    if loaded < e.global::<f64>(ZERO) || loaded > e.global::<f64>(ONE) {
        return;
    }
    for row in 0..2u32 {
        for column in 0..2u32 {
            let matrix = matrix_of(block, row, column);
            if e.call(MATRIX_ROWS, &args![matrix]).u32() == 0 {
                continue;
            }
            if e.call(MATRIX_COLUMNS, &args![matrix]).u32() == 0 {
                continue;
            }
            e.call(
                MATRIX_SCALE,
                &args![matrix, x87_quiet_bits(value.to_bits())],
            );
        }
    }
}

// Typed from 00653dc0
/// Fills `count` floats at `values` (cdecl, three words): with `clear` every byte 0 (`00403d30`),
/// else each with the `float` at `01016970`; nothing for a null buffer or no count.
pub fn fill_values(e: &mut Engine, values: u32, count: u32, clear: u8) {
    if values == 0 || count == 0 {
        return;
    }
    if clear != 0 {
        e.call(FILL, &args![values, 0u32, count << 2]);
        return;
    }
    for index in 0..count {
        let fill = x87_quiet_bits(e.mem.u32(FILL_VALUE));
        e.mem
            .set_u32(values.wrapping_add(index.wrapping_mul(4)), fill);
    }
}

// Typed from 00653e20
/// `BSFaceGenManager::SetToZero` (cdecl: the floats, their count): clears them (`00403d30`);
/// nothing for a null buffer or no count.
pub fn set_to_zero(e: &mut Engine, values: u32, count: u32) {
    if values == 0 || count == 0 {
        return;
    }
    e.call(FILL, &args![values, 0u32, count << 2]);
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0065_21b0, last_statistic(u32, u32) -> i32),
        entry!(0x0065_21e0, face_coordinates() -> u32),
        entry!(0x0065_21f0, init_coordinates(u32)),
        entry!(0x0065_2320, set_statistic(u32, u32, u32, u32, f32)),
        entry!(0x0065_2440, control_value(u32, u32, u32) -> f64),
        entry!(0x0065_2470, set_control(u32, u32, u32, f32) -> u32),
        entry!(0x0065_24e0, set_controls(u32, u32, u32) -> u32),
        entry!(0x0065_2510, debug_sweep(u32)),
        entry!(0x0065_2900, coordinates_differ(u32, u32) -> bool),
        entry!(0x0065_29a0, copy_coordinates(u32, u32, u8, u8)),
        entry!(0x0065_2e00, difference(u32, u32, u32, u8)),
        entry!(0x0065_2fc0, controls_step(f32, u32, u32)),
        entry!(0x0065_3000, scale_coordinates(f32, u32, u8)),
        entry!(0x0065_3dc0, fill_values(u32, u32, u8)),
        entry!(0x0065_3e20, set_to_zero(u32, u32)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A float vector (a matrix's words) of `size` floats at `data` in storage of `capacity`.
    fn vector_at(e: &mut Engine, matrix: u32, data: u32, size: u32, capacity: u32) -> u32 {
        for i in 0..size {
            e.mem
                .set_f32(data.wrapping_add(4 * i), i as f32 * 0.5 - 3.0);
        }
        e.mem.set_u32(matrix + FIRST, data);
        e.mem.set_u32(matrix + LAST, data.wrapping_add(4 * size));
        e.mem.set_u32(matrix + END, data.wrapping_add(4 * capacity));
        matrix
    }

    /// The same with the matrix and its storage in blocks of their own.
    fn vector(e: &mut Engine, size: u32, capacity: u32) -> u32 {
        let matrix = e.mem.alloc(0x20);
        let data = e.mem.alloc(4 * capacity.max(1));
        vector_at(e, matrix, data, size, capacity)
    }

    /// `to`'s words and its storage, below 4 GB.
    fn destination(e: &Engine, to: u32) -> (Vec<u8>, Vec<u8>) {
        let first = e.mem.u32(to + FIRST);
        let end = e.mem.u32(to + END);
        // Its storage as far as the top of memory (every destination here has storage).
        let len = end.wrapping_sub(first).min(first.wrapping_neg());
        (e.mem.bytes(to, 0x20), e.mem.bytes(first, len))
    }

    /// Runs the one pass and answers whether it was taken; a refused one must have written nothing.
    fn taken(e: &mut Engine, from: u32, other: u32, to: u32, count: u32) -> bool {
        let before = destination(e, to);
        let answer = sum_in_place(e, from, other, to, count);
        if !answer {
            assert_eq!(destination(e, to), before, "a refused pass wrote");
        }
        answer
    }

    /// The one pass runs only when the element loop's result cannot differ: a face's block takes
    /// it, and each guard that sends a matrix back to the element loop does, alone.
    #[test]
    fn the_one_pass_sum_steps_aside_for_each_guard() {
        // A face's 50 by 1 matrix into an emptied destination with room: the pass, with the sums.
        let mut e = Engine::new();
        let (from, other, to) = (
            vector(&mut e, 50, 50),
            vector(&mut e, 50, 50),
            vector(&mut e, 0, 50),
        );
        assert!(taken(&mut e, from, other, to, 50), "a face's matrix");
        let data = e.mem.u32(to + FIRST);
        assert_eq!(e.mem.u32(to + LAST), data + 200);
        assert_eq!(e.mem.f32(data + 4 * 7), 7.0 - 6.0);
        // Either source shorter than the count.
        for (from_size, other_size) in [(49, 50), (50, 49)] {
            let mut e = Engine::new();
            let from = vector(&mut e, from_size, 50);
            let other = vector(&mut e, other_size, 50);
            let to = vector(&mut e, 0, 50);
            assert!(
                !taken(&mut e, from, other, to, 50),
                "{from_size} {other_size}"
            );
        }
        // The destination's room short by one: no storage left, or one element already there.
        for (size, capacity) in [(0, 49), (1, 50)] {
            let mut e = Engine::new();
            let (from, other) = (vector(&mut e, 50, 50), vector(&mut e, 50, 50));
            let to = vector(&mut e, size, capacity);
            assert!(
                !taken(&mut e, from, other, to, 50),
                "room {size} {capacity}"
            );
        }
        // The destination's storage over either source's floats (three different vectors).
        for over_other in [false, true] {
            let mut e = Engine::new();
            let shared = e.mem.alloc(4 * 120);
            let (source, to) = (e.mem.alloc(0x20), e.mem.alloc(0x20));
            let source = vector_at(&mut e, source, shared, 50, 50);
            let to = vector_at(&mut e, to, shared + 8, 0, 50);
            let plain = vector(&mut e, 50, 50);
            let (from, other) = if over_other {
                (plain, source)
            } else {
                (source, plain)
            };
            assert!(
                !taken(&mut e, from, other, to, 50),
                "over the floats {over_other}"
            );
        }
        // A vector's words inside the floats written: either source's, or the destination's own.
        for which in 0..3 {
            let mut e = Engine::new();
            let storage = e.mem.alloc(4 * 60);
            let inside = storage + 40 - FIRST;
            let mut vectors = [vector(&mut e, 50, 50), vector(&mut e, 50, 50), 0];
            if which < 2 {
                let data = e.mem.u32(vectors[which] + FIRST);
                vectors[which] = vector_at(&mut e, inside, data, 50, 50);
                let to = e.mem.alloc(0x20);
                vectors[2] = vector_at(&mut e, to, storage, 0, 60);
            } else {
                vectors[2] = vector_at(&mut e, inside, storage, 0, 60);
            }
            let [from, other, to] = vectors;
            assert!(!taken(&mut e, from, other, to, 50), "the words of {which}");
        }
        // Only a vector's last word read inside the floats written, the others just below them: a
        // source's LAST (its FIRST below), or the destination's END (its FIRST and LAST below).
        for which in 0..3 {
            let mut e = Engine::new();
            let block = e.mem.alloc(0x20 + 4 * 60);
            let storage = block + 0x20;
            let mut vectors = [vector(&mut e, 50, 50), vector(&mut e, 50, 50), 0];
            if which < 2 {
                let data = e.mem.u32(vectors[which] + FIRST);
                vectors[which] = vector_at(&mut e, storage - LAST, data, 50, 50);
                let to = e.mem.alloc(0x20);
                vectors[2] = vector_at(&mut e, to, storage, 0, 60);
            } else {
                vectors[2] = vector_at(&mut e, storage - END, storage, 0, 60);
            }
            let [from, other, to] = vectors;
            assert!(
                !taken(&mut e, from, other, to, 50),
                "the last word of {which}"
            );
        }
        // Floats read or written past 4 GB: either source's, or the destination's.
        for which in 0..3 {
            let mut e = Engine::new();
            e.map(0xffff_f000, 0x1000);
            let top = 0xffff_ffc0;
            let mut vectors = [vector(&mut e, 50, 50), vector(&mut e, 50, 50), 0];
            if which < 2 {
                let matrix = e.mem.alloc(0x20);
                e.mem.set_u32(matrix + FIRST, top);
                e.mem.set_u32(matrix + LAST, top.wrapping_add(200));
                e.mem.set_u32(matrix + END, top.wrapping_add(200));
                vectors[which] = matrix;
                vectors[2] = vector(&mut e, 0, 50);
            } else {
                let matrix = e.mem.alloc(0x20);
                e.mem.set_u32(matrix + FIRST, top);
                e.mem.set_u32(matrix + LAST, top);
                e.mem.set_u32(matrix + END, top.wrapping_add(200));
                vectors[2] = matrix;
            }
            let [from, other, to] = vectors;
            assert!(!taken(&mut e, from, other, to, 50), "past 4 GB {which}");
        }
    }
}
