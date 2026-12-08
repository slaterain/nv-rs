//! The face generation matrices' product (`FR2MatrixVTC<float>`'s multiply, `00658360`) and the
//! face shape statistic built on it (`00652230`): what the race menu's slider refresh (`007b16d0`,
//! through `RaceSexMenu`'s face shape values) and the face controls (`FanControls`) compute a
//! face's slider positions with, several hundred products a click on a preset or a hair (a
//! 2026-11-24 profile of the menu put about 22,000 row and element getter calls a click under the
//! statistic).
//!
//! The translation reaches each element through `operator[]` (`0060b370`: the column count, the
//! checked first element `006578b0` with the vector's size `00662820`, the row view `004b0680`)
//! and the row's element (`00629ab0`), four calls by address for every element read or written,
//! three elements a step. Here each element's address is computed in place from the same words,
//! read in the same order and at the same points between the float reads and writes, with the
//! checked element's `_invalid_parameter_noinfo` call where it comes (a matrix with no elements).
//! The row view, which `operator[]` writes into the caller's frame and the element reads back,
//! stays in host locals. Everything else is called by address as the exe calls it: the product
//! matrix's constructor (`00659000`), the copy into the result (`00658f30`), the destructor
//! (`00449680`, typed here with the default constructor `00449610`), `fr2Assert` for mismatched sizes; the statistic's manager (`BSFaceGenManager::
//! GetInstance`, `00651b30`, when there is none yet), its entry count and checked entry
//! (`00657a30`, `00657a50`, in place: they only read the vector's words, the entry's check calls
//! `_invalid_parameter_noinfo` as it does).
//!
//! The rest of `FR2MatrixVTC<float>` (#1483, fgG): its constructors, copy, `=`, `==` and `!=`, the
//! element-wise `+`, `-`, `-=`, the float `*`, `*=` and `/`, a block and two matrices stacked; the
//! float vector's count, checked float, `push_back` and insert, and its checked iterator's steps
//! and distance (`00657880`..`00658650`, `00658f30`..`006591f0`, `00662820`, `00aadda0`..
//! `00aaf330`). They call one another directly and the iterators, the vector's storage and the C
//! runtime by address as the exe does, with the frames the exe gives them. `operator[]` in the
//! block and the stack is the in-place [`row_view`], which writes the row view where the exe's call
//! writes it.
//!
//! **Floats.** Products are made on main (the race menu) and on loading threads (an NPC's head),
//! so the family's [`Threads::Both`] holds: each step keeps the exe's `FLD`, `FMUL`, `FADD`,
//! `FSTP` with the exact x87 helpers at the running thread's precision, the sum stored to the
//! element after every step as the exe stores it.
//!
//! [`Threads::Both`]: engine_core::typed::Threads::Both

use crate::forms;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::x87::{x87_div, x87_sub};
use engine_core::{args, entry, typed_call, Engine};

/// A matrix's words: its `std::vector<float>`'s first and last, its dimensions.
const FIRST: u32 = 0xc;
const LAST: u32 = 0x10;
const ROWS: u32 = 0x18;
const COLUMNS: u32 = 0x1c;
/// The product matrix's constructor from a row and a column count (`thiscall`, two words) and the
/// copy constructor (`thiscall`, the source).
const MATRIX_CONSTRUCT: u32 = 0x0065_9000;
const MATRIX_COPY: u32 = 0x0065_8f30;
/// `fr2Assert` (cdecl: the file name, the line) with the matrix header's name and its line 0x113.
const FR2_ASSERT: u32 = 0x00aa_fb90;
const MATRIX_FILE: u32 = 0x0106_5830;
/// `_invalid_parameter_noinfo`: a checked getter's call past the end.
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// `BSFaceGenManager::GetInstance` and the manager it answers (`011d59e8`).
const GET_INSTANCE: u32 = 0x0065_1b30;
const MANAGER: u32 = 0x011d_59e8;

/// The address of element (`row`, `column`) of the matrix at `matrix`, as `operator[]` (`0060b370`)
/// and the row's element (`00629ab0`) give it: the vector's first element checked (`006578b0`:
/// `_invalid_parameter_noinfo` when the vector's size, its bytes over 4 shifted signed, is 0 as an
/// unsigned word), then `first + 4 * (row * columns) + 4 * column`, wrapping. The words are read
/// before and after the check as the exe reads them.
fn element(e: &mut Engine, matrix: u32, row: u32, column: u32) -> u32 {
    let data = first_float(e, matrix);
    let columns = e.mem.u32(matrix.wrapping_add(COLUMNS));
    data.wrapping_add(row.wrapping_mul(columns).wrapping_mul(4))
        .wrapping_add(column.wrapping_mul(4))
}

/// The checked first float of the matrix at `matrix` (`006578b0` with index 0, in place):
/// `_invalid_parameter_noinfo` when the vector's size (`00662820`) is 0, then the vector's first.
fn first_float(e: &mut Engine, matrix: u32) -> u32 {
    let begin = e.mem.u32(matrix.wrapping_add(FIRST));
    let end = e.mem.u32(matrix.wrapping_add(LAST));
    if (end.wrapping_sub(begin) as i32) >> 2 == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(matrix.wrapping_add(FIRST))
}

/// `operator[]` (`0060b370`, `thiscall`: the out view, the row) in place: the column count, the
/// checked first float ([`first_float`]), the row's start `first + row * columns * 4` (the count
/// read again), written with the column count into the view at `out` as the row view's constructor
/// (`004b0680`) writes it. Answers the row's start, the view's first word.
pub(super) fn row_view(e: &mut Engine, matrix: u32, out: u32, row: u32) -> u32 {
    let columns = e.mem.u32(matrix.wrapping_add(COLUMNS));
    let data = first_float(e, matrix);
    let start = data.wrapping_add(
        row.wrapping_mul(e.mem.u32(matrix.wrapping_add(COLUMNS)))
            .wrapping_mul(4),
    );
    e.mem.set_u32(out, start);
    e.mem.set_u32(out.wrapping_add(4), columns);
    start
}

// Typed from 00658360
/// The matrix product of `this` and `other` into `result` (`thiscall`, two words). Mismatched
/// inner sizes report `fr2Assert`. A stack matrix of this one's rows by the other's columns gets
/// each element set to 0.0 and then the sum of the products, each step stored; it is copied into
/// `result` and destroyed. The loops' bounds are read again at every test, as the exe's are.
/// Answers `result`.
pub fn product(e: &mut Engine, this: Ptr, result: Ptr, other: Ptr) -> Ptr {
    let a = this.addr();
    let b = other.addr();
    if e.mem.u32(a.wrapping_add(COLUMNS)) != e.mem.u32(b.wrapping_add(ROWS)) {
        e.call(FR2_ASSERT, &args![MATRIX_FILE, 0x113u32]);
    }
    e.with_stack(0x20, |e, product| {
        let product = product.addr();
        let rows = e.mem.u32(a.wrapping_add(ROWS));
        let columns = e.mem.u32(b.wrapping_add(COLUMNS));
        e.call(MATRIX_CONSTRUCT, &args![product, rows, columns]);
        let mut row = 0u32;
        while row < e.mem.u32(a.wrapping_add(ROWS)) {
            let mut column = 0u32;
            while column < e.mem.u32(b.wrapping_add(COLUMNS)) {
                let cell = element(e, product, row, column);
                e.mem.set_u32(cell, 0.0f32.to_bits());
                let mut inner = 0u32;
                while inner < e.mem.u32(a.wrapping_add(COLUMNS)) {
                    let cell = element(e, product, row, column);
                    let left = element(e, a, row, inner);
                    let right = element(e, b, inner, column);
                    let sum = x87_add(
                        x87_mul(x87_load32(e.mem.u32(left)), x87_m32(e.mem.u32(right))),
                        x87_m32(e.mem.u32(cell)),
                    );
                    e.mem.set_u32(cell, x87_store32(sum));
                    inner += 1;
                }
                column += 1;
            }
            row += 1;
        }
        e.call(MATRIX_COPY, &args![result, product]);
        typed_call!(super::FAMILY, 0x0044_9680, matrix_drop(e, product));
    });
    result
}

/// The manager (`BSFaceGenManager::GetInstance`, which the translation runs plainly): the word at
/// `011d59e8`, or the call that makes it when there is none yet.
fn manager(e: &mut Engine) -> u32 {
    let manager = e.mem.u32(MANAGER);
    if manager != 0 {
        manager
    } else {
        e.call(GET_INSTANCE, &args![]).u32()
    }
}

/// The manager's statistics vector for `row`, `column` (0x3c-byte entries).
fn statistics(e: &mut Engine, row: u32, column: u32) -> u32 {
    manager(e)
        .wrapping_add(row.wrapping_mul(0x30))
        .wrapping_add(0xb8)
        .wrapping_add(column.wrapping_mul(0x18))
}

/// The entry count of a statistics vector (`00657a30`): its bytes over 0x3c, signed.
fn entry_count(e: &Engine, vector: u32) -> u32 {
    let end = e.mem.u32(vector.wrapping_add(LAST)) as i32;
    let begin = e.mem.u32(vector.wrapping_add(FIRST)) as i32;
    end.wrapping_sub(begin).wrapping_div(0x3c) as u32
}

// Typed from 00652230
/// The face shape statistic `index` of the coordinate block `block` for `row`, `column` (cdecl,
/// four words; the result in `ST0`): 0.0 for a null block or an index past the manager's entries;
/// otherwise entry `index` (checked: `_invalid_parameter_noinfo` past the count, as `00657a50`
/// does) times the block's matrix ([`product`] into a stack matrix), whose element (0, 0) is
/// answered, the stack matrix then destroyed.
pub fn shape_statistic(e: &mut Engine, block: u32, row: u32, column: u32, index: u32) -> f32 {
    let mut result = 0.0f32.to_bits();
    if block != 0 {
        let entries = statistics(e, row, column);
        if index < entry_count(e, entries) {
            let matrix = block
                .wrapping_add(row.wrapping_mul(0x40))
                .wrapping_add(column.wrapping_mul(0x20));
            let entries = statistics(e, row, column);
            if index >= entry_count(e, entries) {
                e.call(INVALID_PARAMETER, &args![]);
            }
            let entry = index
                .wrapping_mul(0x3c)
                .wrapping_add(e.mem.u32(entries.wrapping_add(FIRST)));
            e.with_stack(0x20, |e, slot| {
                let made = typed_call!(
                    super::FAMILY,
                    0x0065_8360,
                    product(e, Ptr::new(entry), slot, Ptr::new(matrix))
                );
                let at = element(e, made.addr(), 0, 0);
                result = x87_quiet_bits(e.mem.u32(at));
                typed_call!(super::FAMILY, 0x0044_9680, matrix_drop(e, made.addr()));
            });
        }
    }
    f32::from_bits(result)
}

// Typed from 00449610
/// A matrix's default constructor (`thiscall`): its vector's (`00449fd0`), no rows and no columns,
/// then the vector's `clear()` (`0044a0a0`). Answers `this`.
pub fn matrix_new(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0044_9fd0,
        forms::word_vector::word_vector_construct(e, this)
    );
    e.mem.set_u32(this.wrapping_add(ROWS), 0);
    e.mem.set_u32(this.wrapping_add(COLUMNS), 0);
    typed_call!(
        forms::FAMILY,
        0x0044_a0a0,
        forms::word_vector::word_vector_clear(e, this)
    );
    this
}

// Typed from 00449680
/// A matrix's destructor (`thiscall`): its vector's (`0044a040`).
pub fn matrix_drop(e: &mut Engine, this: u32) {
    typed_call!(
        forms::FAMILY,
        0x0044_a040,
        forms::word_vector::word_vector_destruct(e, this)
    );
}

/// The vector's constructor (`00449fd0`), its resize (`0060b3f0`: the count) and its resize with a
/// value (`0060b410`: the count, the float), all `thiscall`.
const VECTOR_CONSTRUCT: u32 = 0x0044_9fd0;
const VECTOR_RESIZE: u32 = 0x0060_b3f0;
const VECTOR_RESIZE_WITH: u32 = 0x0060_b410;
/// The float vector's capacity (`0060b860`), its construct at the end (`0060b8a0`: where, count,
/// the value's address; answers the new end), its insert of a count (`0060b4d0`: where's two words,
/// count, the value's address) and the iterator moved by an offset (`0060b820`, `thiscall` on the
/// iterator: the result, the offset).
const VECTOR_CAPACITY: u32 = 0x0060_b860;
const VECTOR_CONSTRUCT_AT: u32 = 0x0060_b8a0;
const VECTOR_INSERT_N: u32 = 0x0060_b4d0;
const ITERATOR_MOVED: u32 = 0x0060_b820;
/// The iterators: begin (`0044a170`, `thiscall`: out iterator; answers it), end (`0065f550`), the
/// const begin and end (`0065fd10`, `0065fd40`), made from a pointer and a container (`0065da80`,
/// `thiscall` on the iterator: pointer, container), compared (`0065dfd0`, `thiscall`: the other;
/// not 0 when they differ), dereferenced (`0064dbd0`, `0064dda0`; the element's address), whether
/// one has a container (`005ca4f0`), whether two are compatible (`004b0460`) and an iterator's
/// container (`0060b980`).
const BEGIN: u32 = 0x0044_a170;
const END: u32 = 0x0065_f550;
const CONST_BEGIN: u32 = 0x0065_fd10;
const CONST_END: u32 = 0x0065_fd40;
const MAKE_ITERATOR: u32 = 0x0065_da80;
const ITERATORS_DIFFER: u32 = 0x0065_dfd0;
const DEREFERENCE: u32 = 0x0064_dbd0;
const DEREFERENCE_CONST: u32 = 0x0064_dda0;
const ITERATOR_HAS_CONTAINER: u32 = 0x005c_a4f0;
const ITERATORS_COMPATIBLE: u32 = 0x004b_0460;
const ITERATOR_CONTAINER: u32 = 0x0060_b980;
/// `00401460` (`cdecl`: destination, source, bytes), `memcpy` (`00ec44d0`) and `memcmp`
/// (`00ec4835`).
const MEMORY_COPY: u32 = 0x0040_1460;
const MEMCPY: u32 = 0x00ec_44d0;
const MEMCMP: u32 = 0x00ec_4835;
/// The element destructor `00659140` runs (`006a68b0`, `thiscall`) and `operator delete`
/// (`00401030`, `cdecl`).
const ELEMENT_DESTRUCT: u32 = 0x006a_68b0;
const OPERATOR_DELETE: u32 = 0x0040_1030;

// Typed from 00662820
/// The number of floats of a vector (`thiscall`, no stack words): its bytes from the first (+0xC)
/// to the last (+0x10) over 4, shifted signed.
pub fn float_count(e: &mut Engine, this: Ptr) -> i32 {
    let begin = e.mem.u32(this.addr().wrapping_add(FIRST));
    let end = e.mem.u32(this.addr().wrapping_add(LAST));
    (end.wrapping_sub(begin) as i32) >> 2
}

// Typed from 006578b0
/// The address of float `index` of the vector (`thiscall`, one word): an index past the count
/// ([`float_count`], unsigned) first reports `_invalid_parameter_noinfo`. A body other vectors of
/// 4-byte elements share.
pub fn float_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let size = typed_call!(super::FAMILY, 0x0066_2820, float_count(e, this)) as u32;
    if index >= size {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem
        .u32(this.addr().wrapping_add(FIRST))
        .wrapping_add(index.wrapping_mul(4))
}

// Typed from 006578e0
/// The float vector's `push_back` of the float at `value` (`thiscall`, one word): within the
/// capacity (`0060b860`) by `0060b8a0` at the end, the end (+0x10) set to its answer; else through
/// [`insert`] at the end (`0065f550`).
pub fn push_back(e: &mut Engine, this: Ptr, value: Ptr) {
    let base = this.addr();
    let size = typed_call!(super::FAMILY, 0x0066_2820, float_count(e, this)) as u32;
    let capacity = e.call(VECTOR_CAPACITY, &args![this]).u32();
    if size < capacity {
        let end = e.mem.u32(base.wrapping_add(LAST));
        let end = e
            .call(VECTOR_CONSTRUCT_AT, &args![this, end, 1u32, value])
            .u32();
        e.mem.set_u32(base.wrapping_add(LAST), end);
        return;
    }
    e.with_stack(0x10, |e, slots| {
        let end_slot = slots.addr();
        let result = end_slot + 8;
        let end = e.call(END, &args![this, end_slot]).u32();
        let first = e.mem.u32(end);
        let second = e.mem.u32(end.wrapping_add(4));
        typed_call!(
            super::FAMILY,
            0x0065_7c50,
            insert(e, this, Ptr::new(result), first, second, value.addr())
        );
    });
}

// Typed from 00657c50
/// The float vector's insert of the float at `value` before `where` (`thiscall`, four words: the
/// result iterator, `where`'s two words, the value's address). The offset of `where` from the
/// beginning (`0044a170`, [`iterator_distance`]; 0 for an empty vector) is kept, `0060b4d0`
/// inserts, and the result is the beginning moved by that offset (`0060b820`). Answers `result`.
pub fn insert(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    where_first: u32,
    where_second: u32,
    value: u32,
) -> Ptr {
    e.with_stack(0x18, |e, slots| {
        let place = slots.addr();
        let begin_slot = place + 8;
        let second_begin = place + 0x10;
        e.mem.set_u32(place, where_first);
        e.mem.set_u32(place + 4, where_second);
        let offset = if typed_call!(super::FAMILY, 0x0066_2820, float_count(e, this)) == 0 {
            0
        } else {
            let begin = e.call(BEGIN, &args![this, begin_slot]).u32();
            typed_call!(
                super::FAMILY,
                0x0065_80b0,
                iterator_distance(e, Ptr::new(place), Ptr::new(begin))
            )
        };
        let where_first = e.mem.u32(place);
        let where_second = e.mem.u32(place + 4);
        e.call(
            VECTOR_INSERT_N,
            &args![this, where_first, where_second, 1u32, value],
        );
        let begin = e.call(BEGIN, &args![this, second_begin]).u32();
        e.call(ITERATOR_MOVED, &args![begin, result, offset]);
    });
    result
}

// Typed from 006580b0
/// The distance in floats from the iterator `other` to this one (`thiscall`, one word): their
/// pointers' (+4) difference shifted right by 2 (signed), after `_invalid_parameter_noinfo` when
/// this one has no container (`005ca4f0`) or the two are not compatible (`004b0460`).
pub fn iterator_distance(e: &mut Engine, this: Ptr, other: Ptr) -> i32 {
    if !e.call(ITERATOR_HAS_CONTAINER, &args![this]).bool()
        || !e.call(ITERATORS_COMPATIBLE, &args![this, other]).bool()
    {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let mine = e.mem.i32(this.addr().wrapping_add(4));
    let theirs = e.mem.i32(other.addr().wrapping_add(4));
    mine.wrapping_sub(theirs) >> 2
}

// Typed from 00658160
/// Whether two matrices are equal (`thiscall`, the other): the same row and column counts and,
/// when both are set, the same `rows * 4 * columns` bytes from each one's float 0 ([`float_at`],
/// the other's first; `memcmp`).
pub fn equals(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let base = this.addr();
    if e.mem.u32(other.wrapping_add(ROWS)) != e.mem.u32(base.wrapping_add(ROWS))
        || e.mem.u32(other.wrapping_add(COLUMNS)) != e.mem.u32(base.wrapping_add(COLUMNS))
    {
        return false;
    }
    if e.mem.u32(base.wrapping_add(ROWS)) == 0 || e.mem.u32(base.wrapping_add(COLUMNS)) == 0 {
        return true;
    }
    let size = e
        .mem
        .u32(base.wrapping_add(ROWS))
        .wrapping_shl(2)
        .wrapping_mul(e.mem.u32(base.wrapping_add(COLUMNS)));
    let theirs = typed_call!(
        super::FAMILY,
        0x0065_78b0,
        float_at(e, Ptr::new(other), 0u32)
    );
    let own = typed_call!(super::FAMILY, 0x0065_78b0, float_at(e, this, 0u32));
    e.call(MEMCMP, &args![own, theirs, size]).u32() == 0
}

// Typed from 00657880
/// Whether two matrices differ (`thiscall`, the other): not [`equals`].
pub fn differs(e: &mut Engine, this: Ptr, other: u32) -> bool {
    !typed_call!(super::FAMILY, 0x0065_8160, equals(e, this, other))
}

// Typed from 006581e0
/// `FR2MatrixVTC<float>::operator=` (`thiscall`, the source): unless it is itself, takes the
/// source's row and column counts, sizes its floats to their product (`0060b3f0`) and copies
/// `rows * columns * 4` bytes from the source's float 0 to its own ([`float_at`], `00401460`).
/// Answers `this`.
pub fn assign(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    if this == source {
        return this;
    }
    let base = this.addr();
    let rows = e.mem.u32(source.addr().wrapping_add(ROWS));
    e.mem.set_u32(base.wrapping_add(ROWS), rows);
    let columns = e.mem.u32(source.addr().wrapping_add(COLUMNS));
    e.mem.set_u32(base.wrapping_add(COLUMNS), columns);
    let count = e
        .mem
        .u32(base.wrapping_add(ROWS))
        .wrapping_mul(e.mem.u32(base.wrapping_add(COLUMNS)));
    e.call(VECTOR_RESIZE, &args![this, count]);
    let bytes = e
        .mem
        .u32(base.wrapping_add(ROWS))
        .wrapping_mul(e.mem.u32(base.wrapping_add(COLUMNS)))
        << 2;
    let from = typed_call!(super::FAMILY, 0x0065_78b0, float_at(e, source, 0u32));
    let to = typed_call!(super::FAMILY, 0x0065_78b0, float_at(e, this, 0u32));
    e.call(MEMORY_COPY, &args![to, from, bytes]);
    this
}

// Typed from 00658260
/// `FR2MatrixVTC<float>::operator*(float)` (`thiscall`: the result, the float): a stack matrix of
/// this one's size ([`construct`]) gets each float times `factor` (`FLD`, `FMUL`, `FSTP`), walked
/// with the const iterators over this one (`0065fd10`, `0065fd40`, `0065dfd0`, `0064dda0`,
/// [`post_increment_direct`]) and an iterator over the copy (`0044a170`, `0064dbd0`,
/// [`post_increment`]); `result` is copy-constructed from it ([`copy_construct`]) and it is
/// destroyed (`00449680`). Answers `result`.
pub fn times(e: &mut Engine, this: Ptr, result: Ptr, factor: f32) -> Ptr {
    let base = this.addr();
    e.with_stack(0x50, |e, slots| {
        let copy = slots.addr();
        let source_it = copy + 0x20;
        let copy_it = copy + 0x28;
        let end_slot = copy + 0x30;
        let step_a = copy + 0x38;
        let step_b = copy + 0x40;
        let rows = e.mem.u32(base.wrapping_add(ROWS));
        let columns = e.mem.u32(base.wrapping_add(COLUMNS));
        typed_call!(
            super::FAMILY,
            0x0065_9000,
            construct(e, Ptr::new(copy), rows, columns)
        );
        e.call(CONST_BEGIN, &args![this, source_it]);
        e.call(BEGIN, &args![copy, copy_it]);
        loop {
            let end = e.call(CONST_END, &args![this, end_slot]).u32();
            if !e.call(ITERATORS_DIFFER, &args![source_it, end]).bool() {
                break;
            }
            let from = e.call(DEREFERENCE_CONST, &args![source_it]).u32();
            let value = x87_store32(x87_mul(
                x87_load32(e.mem.u32(from)),
                x87_m32(factor.to_bits()),
            ));
            let to = e.call(DEREFERENCE, &args![copy_it]).u32();
            e.mem.set_u32(to, value);
            typed_call!(
                super::FAMILY,
                0x0065_9100,
                post_increment_direct(e, Ptr::new(source_it), Ptr::new(step_a), 0u32)
            );
            typed_call!(
                super::FAMILY,
                0x0065_90c0,
                post_increment(e, Ptr::new(copy_it), Ptr::new(step_b), 0u32)
            );
        }
        typed_call!(
            super::FAMILY,
            0x0065_8f30,
            copy_construct(e, result, Ptr::new(copy))
        );
        typed_call!(super::FAMILY, 0x0044_9680, matrix_drop(e, copy));
    });
    result
}

// Typed from 00658500
/// `FR2MatrixVTC<float>::operator+` (`thiscall`: the result, the other): `fr2Assert`
/// (`matrixVT`, line 0x16D) when the sizes differ; a stack matrix of this one's size
/// ([`construct`]) gets each `this + other` float (`FLD`, `FADD`, `FSTP`) through an iterator over
/// it (`0044a170`, `0064dbd0`, [`post_increment`]) and const iterators over the two (`0065fd10`,
/// `0065fd40` and `0065dfd0` on this one's, `0064dda0`, [`post_increment_direct`]); `result` is
/// copy-constructed from it and it is destroyed (`00449680`). The locals keep the exe's frame.
/// Answers `result`.
pub fn add(e: &mut Engine, this: Ptr, result: u32, other: u32) -> u32 {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(ROWS)) != e.mem.u32(other.wrapping_add(ROWS))
        || e.mem.u32(base.wrapping_add(COLUMNS)) != e.mem.u32(other.wrapping_add(COLUMNS))
    {
        e.call(FR2_ASSERT, &args![MATRIX_FILE, 0x16du32]);
    }
    e.with_stack(0x68, |e, frame| {
        let at = |x: u32| frame.addr() + 0x74 - x;
        let sum = at(0x3c);
        let (own, theirs, out) = (at(0x44), at(0x1c), at(0x14));
        let rows = e.mem.u32(base.wrapping_add(ROWS));
        let columns = e.mem.u32(base.wrapping_add(COLUMNS));
        typed_call!(
            super::FAMILY,
            0x0065_9000,
            construct(e, Ptr::new(sum), rows, columns)
        );
        e.call(BEGIN, &args![sum, out]);
        e.call(CONST_BEGIN, &args![this, own]);
        e.call(CONST_BEGIN, &args![other, theirs]);
        loop {
            let end = e.call(CONST_END, &args![this, at(0x64)]).u32();
            if !e.call(ITERATORS_DIFFER, &args![own, end]).bool() {
                break;
            }
            let a = e.call(DEREFERENCE_CONST, &args![own]).u32();
            let b = e.call(DEREFERENCE_CONST, &args![theirs]).u32();
            let value = x87_store32(x87_add(x87_load32(e.mem.u32(a)), x87_m32(e.mem.u32(b))));
            let slot = e.call(DEREFERENCE, &args![out]).u32();
            e.mem.set_u32(slot, x87_quiet_bits(value));
            typed_call!(
                super::FAMILY,
                0x0065_9100,
                post_increment_direct(e, Ptr::new(own), Ptr::new(at(0x4c)), 0u32)
            );
            typed_call!(
                super::FAMILY,
                0x0065_9100,
                post_increment_direct(e, Ptr::new(theirs), Ptr::new(at(0x54)), 0u32)
            );
            typed_call!(
                super::FAMILY,
                0x0065_90c0,
                post_increment(e, Ptr::new(out), Ptr::new(at(0x5c)), 0u32)
            );
        }
        typed_call!(
            super::FAMILY,
            0x0065_8f30,
            copy_construct(e, Ptr::new(result), Ptr::new(sum))
        );
        typed_call!(super::FAMILY, 0x0044_9680, matrix_drop(e, sum));
    });
    result
}

// Typed from 00658650
/// `FR2MatrixVTC<float>::operator*=(float)` (`thiscall`, the float): from its begin iterator
/// (`0044a170`) to its end (`0065f550`, `0065dfd0`) each float (`0064dbd0`) times `scale` (`FLD`,
/// `FMUL`, `FSTP`), advancing with [`post_increment`]. Answers `this`.
pub fn scale_assign(e: &mut Engine, this: Ptr, scale: f32) -> Ptr {
    e.with_stack(0x18, |e, locals| {
        let iterator = locals.addr();
        let end = locals.addr() + 8;
        let copy = locals.addr() + 0x10;
        e.call(BEGIN, &args![this, iterator]);
        loop {
            let end = e.call(END, &args![this, end]).u32();
            if e.call(ITERATORS_DIFFER, &args![iterator, end]).u8() == 0 {
                break;
            }
            let element = e.call(DEREFERENCE, &args![iterator]).u32();
            let product = x87_mul(x87_load32(e.mem.u32(element)), x87_m32(scale.to_bits()));
            e.mem.set_u32(element, x87_store32(product));
            typed_call!(
                super::FAMILY,
                0x0065_90c0,
                post_increment(e, Ptr::new(iterator), Ptr::new(copy), 0u32)
            );
        }
    });
    this
}

// Typed from 00658f30
/// `FR2MatrixVTC<float>`'s copy constructor (`thiscall`, the source): the vector (`00449fd0`),
/// the row and column counts, the floats sized to their product (`0060b3f0`) and, when both vectors
/// have floats ([`float_count`]), `rows * columns` of them copied from the source's float 0 to this
/// one's ([`float_at`], `00401460`). Answers `this`.
pub fn copy_construct(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let base = this.addr();
    e.call(VECTOR_CONSTRUCT, &args![this]);
    let rows = e.mem.u32(source.addr().wrapping_add(ROWS));
    e.mem.set_u32(base.wrapping_add(ROWS), rows);
    let columns = e.mem.u32(source.addr().wrapping_add(COLUMNS));
    e.mem.set_u32(base.wrapping_add(COLUMNS), columns);
    let count = e
        .mem
        .u32(base.wrapping_add(ROWS))
        .wrapping_mul(e.mem.u32(base.wrapping_add(COLUMNS)));
    e.call(VECTOR_RESIZE, &args![this, count]);
    if typed_call!(super::FAMILY, 0x0066_2820, float_count(e, this)) != 0
        && typed_call!(super::FAMILY, 0x0066_2820, float_count(e, source)) != 0
    {
        let bytes = e
            .mem
            .u32(base.wrapping_add(ROWS))
            .wrapping_mul(e.mem.u32(base.wrapping_add(COLUMNS)))
            .wrapping_shl(2);
        let from = typed_call!(super::FAMILY, 0x0065_78b0, float_at(e, source, 0u32));
        let to = typed_call!(super::FAMILY, 0x0065_78b0, float_at(e, this, 0u32));
        e.call(MEMORY_COPY, &args![to, from, bytes]);
    }
    this
}

// Typed from 00659000
/// `FR2MatrixVTC<float>`'s constructor from a row and a column count (`thiscall`, two words): the
/// vector (`00449fd0`), the counts, the floats sized to `columns * rows` (`0060b3f0`). Answers
/// `this`.
pub fn construct(e: &mut Engine, this: Ptr, rows: u32, columns: u32) -> Ptr {
    let base = this.addr();
    e.call(VECTOR_CONSTRUCT, &args![this]);
    e.mem.set_u32(base.wrapping_add(ROWS), rows);
    e.mem.set_u32(base.wrapping_add(COLUMNS), columns);
    let count = e
        .mem
        .u32(base.wrapping_add(COLUMNS))
        .wrapping_mul(e.mem.u32(base.wrapping_add(ROWS)));
    e.call(VECTOR_RESIZE, &args![this, count]);
    this
}

// Typed from 00659080
/// Deletes `element` (`thiscall`, one word; `this` is not read) through its scalar deleting
/// destructor ([`scalar_deleting_destruct`] with flag 1) when it is not null. Answers what that
/// answers, or the null element.
pub fn delete_element(e: &mut Engine, _this: Ptr, element: Ptr) -> Ptr {
    if element.is_null() {
        return element;
    }
    typed_call!(
        super::FAMILY,
        0x0065_9140,
        scalar_deleting_destruct(e, element, 1u32)
    )
}

// Typed from 00659140
/// A scalar deleting destructor (`thiscall`, the flags): the destructor `006a68b0` and, with bit 0
/// of `flags`, `operator delete`. Answers `this`.
pub fn scalar_deleting_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(ELEMENT_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006590c0
/// A float iterator's post-increment (`thiscall`: the result and `operator++(int)`'s unused word):
/// the iterator's two words copied, the iterator advanced ([`pre_increment_returning`]), the copy
/// written to `result`. Answers `result`.
pub fn post_increment(e: &mut Engine, this: Ptr, result: Ptr, _unused: u32) -> Ptr {
    let first = e.mem.u32(this.addr());
    let second = e.mem.u32(this.addr().wrapping_add(4));
    typed_call!(super::FAMILY, 0x0065_9170, pre_increment_returning(e, this));
    e.mem.set_u32(result.addr(), first);
    e.mem.set_u32(result.addr().wrapping_add(4), second);
    result
}

// Typed from 00659100
/// [`post_increment`] advancing with [`pre_increment`] directly.
pub fn post_increment_direct(e: &mut Engine, this: Ptr, result: Ptr, _unused: u32) -> Ptr {
    let first = e.mem.u32(this.addr());
    let second = e.mem.u32(this.addr().wrapping_add(4));
    typed_call!(super::FAMILY, 0x0065_9190, pre_increment(e, this));
    e.mem.set_u32(result.addr(), first);
    e.mem.set_u32(result.addr().wrapping_add(4), second);
    result
}

// Typed from 00659170
/// The iterator's pre-increment ([`pre_increment`]), answering `this`.
pub fn pre_increment_returning(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(super::FAMILY, 0x0065_9190, pre_increment(e, this));
    this
}

// Typed from 00659190
/// A checked float iterator's pre-increment (`thiscall`): it must have a container (`005ca4f0`)
/// and its pointer (+4) must be below the container's last (+0x10, the container from
/// `0060b980`); a failed check calls `_invalid_parameter_noinfo` and goes on. The pointer moves by
/// 4. Answers `this`.
pub fn pre_increment(e: &mut Engine, this: Ptr) -> Ptr {
    if e.call(ITERATOR_HAS_CONTAINER, &args![this]).u8() == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let container = e.call(ITERATOR_CONTAINER, &args![this]).u32();
    if e.mem.u32(this.addr().wrapping_add(4)) >= e.mem.u32(container.wrapping_add(LAST)) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let pointer = e.mem.u32(this.addr().wrapping_add(4));
    e.mem
        .set_u32(this.addr().wrapping_add(4), pointer.wrapping_add(4));
    this
}

// Typed from 006591f0
/// The square of a float (`cdecl`; `ST0`): `value * value` stored as a float.
pub fn square(_e: &mut Engine, value: f32) -> f32 {
    let bits = value.to_bits();
    f32::from_bits(x87_store32(x87_mul(x87_load32(bits), x87_m32(bits))))
}

// Typed from 00aadda0
/// `FR2MatrixVTC<float>::operator/(float)` (`thiscall`: the result, the divisor): [`times`] the
/// reciprocal `1 / divisor`, stored as a float (twice, as the exe stores and reloads it). Answers
/// `result`.
pub fn divide(e: &mut Engine, this: Ptr, result: u32, divisor: f32) -> u32 {
    let reciprocal = x87_store32(x87_div(1.0, x87_load32(divisor.to_bits())));
    let reciprocal = f32::from_bits(x87_store32(x87_load32(reciprocal)));
    typed_call!(
        super::FAMILY,
        0x0065_8260,
        times(e, this, Ptr::new(result), reciprocal)
    );
    result
}

// Typed from 00aaed70
/// `FR2MatrixVTC<float>::operator-` (`thiscall`: the result, the other). Different sizes assert
/// (`fr2Assert(matrixVT, 0x1ca)`). A stack matrix of this one's size gets zeros (`00449fd0`,
/// `0060b410`); iterators over it, this and the other (`0065da80`) walk to this one's end
/// (`0065dfd0`), storing `this - other` (`0064dda0`; `FLD`, `FSUB`, `FSTP`) and advancing this
/// one's, the other's and the stack matrix's ([`pre_increment`]). `result` is copy-constructed from
/// it ([`copy_construct`]) and it is destroyed (`00449680`). Answers `result`.
pub fn subtract(e: &mut Engine, this: Ptr, result: u32, other: Ptr) -> u32 {
    let a = this.addr();
    let b = other.addr();
    if e.mem.u32(a.wrapping_add(ROWS)) != e.mem.u32(b.wrapping_add(ROWS))
        || e.mem.u32(a.wrapping_add(COLUMNS)) != e.mem.u32(b.wrapping_add(COLUMNS))
    {
        e.call(FR2_ASSERT, &args![MATRIX_FILE, 0x1cau32]);
    }
    let columns = e.mem.u32(a.wrapping_add(COLUMNS));
    let rows = e.mem.u32(a.wrapping_add(ROWS));
    e.with_stack(0x40, |e, locals| {
        let temporary = locals.addr();
        let at_out = temporary + 0x20;
        let at_a = temporary + 0x28;
        let at_b = temporary + 0x30;
        let at_end = temporary + 0x38;
        e.call(VECTOR_CONSTRUCT, &args![temporary]);
        e.mem.set_u32(temporary + ROWS, rows);
        e.mem.set_u32(temporary + COLUMNS, columns);
        let count = e
            .mem
            .u32(temporary + COLUMNS)
            .wrapping_mul(e.mem.u32(temporary + ROWS));
        e.call(
            VECTOR_RESIZE_WITH,
            &args![temporary, count, x87_store32(0.0)],
        );
        let first = e.mem.u32(temporary + FIRST);
        e.call(MAKE_ITERATOR, &args![at_out, first, temporary]);
        let first = e.mem.u32(a.wrapping_add(FIRST));
        e.call(MAKE_ITERATOR, &args![at_a, first, a]);
        let first = e.mem.u32(b.wrapping_add(FIRST));
        e.call(MAKE_ITERATOR, &args![at_b, first, b]);
        loop {
            let last = e.mem.u32(a.wrapping_add(LAST));
            e.call(MAKE_ITERATOR, &args![at_end, last, a]);
            if e.call(ITERATORS_DIFFER, &args![at_a, at_end]).u8() == 0 {
                break;
            }
            let destination = e.call(DEREFERENCE_CONST, &args![at_out]).u32();
            let left = e.call(DEREFERENCE_CONST, &args![at_a]).u32();
            let right = e.call(DEREFERENCE_CONST, &args![at_b]).u32();
            let difference = x87_sub(x87_load32(e.mem.u32(left)), x87_m32(e.mem.u32(right)));
            e.mem.set_u32(destination, x87_store32(difference));
            for iterator in [at_a, at_b, at_out] {
                typed_call!(
                    super::FAMILY,
                    0x0065_9190,
                    pre_increment(e, Ptr::new(iterator))
                );
            }
        }
        typed_call!(
            super::FAMILY,
            0x0065_8f30,
            copy_construct(e, Ptr::new(result), Ptr::new(temporary))
        );
        typed_call!(super::FAMILY, 0x0044_9680, matrix_drop(e, temporary));
    });
    result
}

/// The checked iterator the code makes for `pointer` in the vector at `vector`: `pointer` must lie
/// within it (`first <= pointer <= last`, the vector not null), or `_invalid_parameter_noinfo`.
/// Answers the vector's proxy word (+0).
pub(super) fn checked_iterator(e: &mut Engine, vector: u32, pointer: u32) -> u32 {
    let ok = vector != 0
        && e.mem.u32(vector.wrapping_add(FIRST)) <= pointer
        && pointer <= e.mem.u32(vector.wrapping_add(LAST));
    if !ok {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(vector)
}

// Typed from 00aaef90
/// `FR2MatrixVTC<float>::operator-=` (`thiscall`, the other). Different sizes assert
/// (`fr2Assert(matrixVT, 0x29e)`). Iterators over this (`0065da80`) and the other (`0065fd10`)
/// walk until either reaches its end (each end made checked against its vector, `0065dfd0`); each
/// float of this loses the other's (`0064dda0`; `FLD`, `FSUBR`, `FSTP`) and both advance
/// ([`pre_increment`]). Answers `this`.
pub fn subtract_assign(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let a = this.addr();
    let b = other.addr();
    if e.mem.u32(a.wrapping_add(ROWS)) != e.mem.u32(b.wrapping_add(ROWS))
        || e.mem.u32(a.wrapping_add(COLUMNS)) != e.mem.u32(b.wrapping_add(COLUMNS))
    {
        e.call(FR2_ASSERT, &args![MATRIX_FILE, 0x29eu32]);
    }
    e.with_stack(0x20, |e, locals| {
        let at_a = locals.addr();
        let at_b = locals.addr() + 8;
        let end_a = locals.addr() + 0x10;
        let end_b = locals.addr() + 0x18;
        let first = e.mem.u32(a.wrapping_add(FIRST));
        e.call(MAKE_ITERATOR, &args![at_a, first, a]);
        e.call(CONST_BEGIN, &args![b, at_b]);
        loop {
            let last = e.mem.u32(a.wrapping_add(LAST));
            let proxy = checked_iterator(e, a, last);
            e.mem.set_u32(end_a, proxy);
            e.mem.set_u32(end_a + 4, last);
            if e.call(ITERATORS_DIFFER, &args![at_a, end_a]).u8() == 0 {
                break;
            }
            let last = e.mem.u32(b.wrapping_add(LAST));
            let proxy = checked_iterator(e, b, last);
            e.mem.set_u32(end_b, proxy);
            e.mem.set_u32(end_b + 4, last);
            if e.call(ITERATORS_DIFFER, &args![at_b, end_b]).u8() == 0 {
                break;
            }
            let target = e.call(DEREFERENCE_CONST, &args![at_a]).u32();
            let source = e.call(DEREFERENCE_CONST, &args![at_b]).u32();
            let difference = x87_sub(x87_m32(e.mem.u32(target)), x87_load32(e.mem.u32(source)));
            e.mem.set_u32(target, x87_store32(difference));
            typed_call!(super::FAMILY, 0x0065_9190, pre_increment(e, Ptr::new(at_a)));
            typed_call!(super::FAMILY, 0x0065_9190, pre_increment(e, Ptr::new(at_b)));
        }
    });
    this
}

// Typed from 00aaf110
/// A block of this matrix (`thiscall`, five words: the result, the first row and column, the row
/// and column counts). The code's "below 0" checks of the first row and column are unsigned and
/// never assert (line 0x425); a block past the matrix asserts (`fr2Assert(matrixVT, 0x427)`).
/// A stack matrix of `rows x columns` zeros (`00449fd0`, `0060b410`) gets each row's `columns`
/// floats copied ([`row_view`] of both, `memcpy`) when both counts are above 0; `result` is
/// copy-constructed from it ([`copy_construct`]) and it is destroyed (`00449680`). Answers
/// `result`.
pub fn block(
    e: &mut Engine,
    this: Ptr,
    result: u32,
    row: u32,
    column: u32,
    rows: u32,
    columns: u32,
) -> u32 {
    let matrix = this.addr();
    if column.wrapping_add(columns) > e.mem.u32(matrix.wrapping_add(COLUMNS))
        || row.wrapping_add(rows) > e.mem.u32(matrix.wrapping_add(ROWS))
    {
        e.call(FR2_ASSERT, &args![MATRIX_FILE, 0x427u32]);
    }
    e.with_stack(0x30, |e, locals| {
        let part = locals.addr();
        let out_source = locals.addr() + 0x20;
        let out_part = locals.addr() + 0x28;
        e.call(VECTOR_CONSTRUCT, &args![part]);
        e.mem.set_u32(part + ROWS, rows);
        e.mem.set_u32(part + COLUMNS, columns);
        e.call(
            VECTOR_RESIZE_WITH,
            &args![part, columns.wrapping_mul(rows), x87_store32(0.0)],
        );
        if rows > 0 && columns > 0 {
            let mut index = 0u32;
            while index < e.mem.u32(part + ROWS) {
                let width = e.mem.u32(part + COLUMNS);
                let source = row_view(e, matrix, out_source, index.wrapping_add(row))
                    .wrapping_add(column.wrapping_mul(4));
                let destination = row_view(e, part, out_part, index);
                e.call(MEMCPY, &args![destination, source, width.wrapping_shl(2)]);
                index = index.wrapping_add(1);
            }
        }
        typed_call!(
            super::FAMILY,
            0x0065_8f30,
            copy_construct(e, Ptr::new(result), Ptr::new(part))
        );
        typed_call!(super::FAMILY, 0x0044_9680, matrix_drop(e, part));
    });
    result
}

// Typed from 00aaf330
/// `top` stacked on `bottom` into `result` (`cdecl`, three words). Both empty (no rows or no
/// columns): `result` an empty 0 x 0 matrix (`00449fd0`, `0060b410`); one empty: `result` a copy
/// of the other ([`copy_construct`]). Otherwise different column counts assert
/// (`fr2Assert(matrixVT, 0x4fe)`), and a stack matrix of `rows(top) + rows(bottom)` rows gets
/// `top`'s floats at its start ([`float_at`], `memcpy`) and `bottom`'s from row `rows(top)`
/// ([`row_view`], `memcpy`); `result` is copy-constructed from it and it is destroyed
/// (`00449680`). Answers `result`.
pub fn stack(e: &mut Engine, result: u32, top: u32, bottom: u32) -> u32 {
    let empty = |e: &Engine, m: u32| {
        e.mem.u32(m.wrapping_add(ROWS)) == 0 || e.mem.u32(m.wrapping_add(COLUMNS)) == 0
    };
    let top_empty = empty(e, top);
    let bottom_empty = empty(e, bottom);
    if top_empty && bottom_empty {
        e.call(VECTOR_CONSTRUCT, &args![result]);
        e.mem.set_u32(result.wrapping_add(ROWS), 0);
        e.mem.set_u32(result.wrapping_add(COLUMNS), 0);
        let count = e
            .mem
            .u32(result.wrapping_add(COLUMNS))
            .wrapping_mul(e.mem.u32(result.wrapping_add(ROWS)));
        e.call(VECTOR_RESIZE_WITH, &args![result, count, x87_store32(0.0)]);
        return result;
    }
    if top_empty || bottom_empty {
        let source = if top_empty { bottom } else { top };
        typed_call!(
            super::FAMILY,
            0x0065_8f30,
            copy_construct(e, Ptr::new(result), Ptr::new(source))
        );
        return result;
    }
    if e.mem.u32(top.wrapping_add(COLUMNS)) != e.mem.u32(bottom.wrapping_add(COLUMNS)) {
        e.call(FR2_ASSERT, &args![MATRIX_FILE, 0x4feu32]);
    }
    let columns = e.mem.u32(top.wrapping_add(COLUMNS));
    let top_rows = e.mem.u32(top.wrapping_add(ROWS));
    let bottom_rows = e.mem.u32(bottom.wrapping_add(ROWS));
    e.with_stack(0x30, |e, locals| {
        let stacked = locals.addr();
        let out_bottom = locals.addr() + 0x20;
        let out_stacked = locals.addr() + 0x28;
        e.call(VECTOR_CONSTRUCT, &args![stacked]);
        e.mem
            .set_u32(stacked + ROWS, top_rows.wrapping_add(bottom_rows));
        e.mem.set_u32(stacked + COLUMNS, columns);
        let count = e
            .mem
            .u32(stacked + COLUMNS)
            .wrapping_mul(e.mem.u32(stacked + ROWS));
        e.call(VECTOR_RESIZE_WITH, &args![stacked, count, x87_store32(0.0)]);
        let rows = e.mem.u32(top.wrapping_add(ROWS));
        let width = e.mem.u32(top.wrapping_add(COLUMNS));
        let source = typed_call!(super::FAMILY, 0x0065_78b0, float_at(e, Ptr::new(top), 0u32));
        let destination = typed_call!(
            super::FAMILY,
            0x0065_78b0,
            float_at(e, Ptr::new(stacked), 0u32)
        );
        e.call(
            MEMCPY,
            &args![
                destination,
                source,
                rows.wrapping_mul(width).wrapping_shl(2)
            ],
        );
        let rows = e.mem.u32(bottom.wrapping_add(ROWS));
        let width = e.mem.u32(bottom.wrapping_add(COLUMNS));
        let source = row_view(e, bottom, out_bottom, 0);
        let offset = e.mem.u32(top.wrapping_add(ROWS));
        let destination = row_view(e, stacked, out_stacked, offset);
        e.call(
            MEMCPY,
            &args![
                destination,
                source,
                rows.wrapping_mul(width).wrapping_shl(2)
            ],
        );
        typed_call!(
            super::FAMILY,
            0x0065_8f30,
            copy_construct(e, Ptr::new(result), Ptr::new(stacked))
        );
        typed_call!(super::FAMILY, 0x0044_9680, matrix_drop(e, stacked));
    });
    result
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x0065_7880, differs(Ptr, u32) -> bool),
        entry!(0x0065_78b0, float_at(Ptr, u32) -> u32),
        entry!(0x0065_78e0, push_back(Ptr, Ptr)),
        entry!(0x0065_7c50, insert(Ptr, Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0065_80b0, iterator_distance(Ptr, Ptr) -> i32),
        entry!(0x0065_8160, equals(Ptr, u32) -> bool),
        entry!(0x0065_81e0, assign(Ptr, Ptr) -> Ptr),
        entry!(0x0065_8260, times(Ptr, Ptr, f32) -> Ptr),
        entry!(0x0065_8500, add(Ptr, u32, u32) -> u32),
        entry!(0x0065_8650, scale_assign(Ptr, f32) -> Ptr),
        entry!(0x0065_8f30, copy_construct(Ptr, Ptr) -> Ptr),
        entry!(0x0065_9000, construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0065_9080, delete_element(Ptr, Ptr) -> Ptr),
        entry!(0x0065_90c0, post_increment(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0065_9100, post_increment_direct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0065_9140, scalar_deleting_destruct(Ptr, u32) -> Ptr),
        entry!(0x0065_9170, pre_increment_returning(Ptr) -> Ptr),
        entry!(0x0065_9190, pre_increment(Ptr) -> Ptr),
        entry!(0x0065_91f0, square(f32) -> f32),
        entry!(0x0066_2820, float_count(Ptr) -> i32),
        entry!(0x00aa_dda0, divide(Ptr, u32, f32) -> u32),
        entry!(0x00aa_ed70, subtract(Ptr, u32, Ptr) -> u32),
        entry!(0x00aa_ef90, subtract_assign(Ptr, Ptr) -> Ptr),
        entry!(0x00aa_f110, block(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00aa_f330, stack(u32, u32, u32) -> u32),
    ]
}
