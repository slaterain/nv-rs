//! `FaceGen/fancontrols.obj`'s typed functions: `FanGenCtlsGrpC`, the face controls (the race
//! menu's sliders and a head's generation), and the pieces of the C++ library and of
//! `FR2MatrixVTC<float>` that this unit instantiates.
//!
//! A control is a matrix (a `std::vector<float>` of 0x18 bytes with its row and column counts at
//! +0x18 and +0x1c) and a label string at +0x20, 0x3c bytes in all. A control group is 0xfec
//! bytes: `initialized` (+0), five race distributions (+4, 0xa0 each), five groups of 2x2 linear
//! controls (+0x324), 5x5 race offsets (+0x644), the basis matrices (+0xd4c) and the inverse
//! attribute covariance (+0xfcc).
//!
//! Each function's own body is plain Rust over `e.mem`, with the same order of reads and writes as
//! the translation. Callees outside this batch stay calls by address, exactly as the translation
//! makes them; functions of this batch are reached through `typed_call!` (their call sites in the
//! translation are `e.call` now), so the switch, doubles and diagnostics see them.
//!
//! **Threads and floats.** The family's row is [`Threads::Both`], because other functions of it
//! run while a head is made on a loading thread; the control functions here are reached on the
//! main thread (the race menu and face generation), so floats are computed with the same x87
//! helpers as the translation, which hold the exe's precision for the running thread:
//! [`Engine`]'s control word decides, and a store rounds to a float where the exe stores one.
//!
//! [`Threads::Both`]: engine_core::typed::Threads::Both

use super::FAMILY;
use engine_core::abi::Arg;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// A matrix's words: its `std::vector<float>`'s first and last, its row and column counts.
const MATRIX_ROWS: u32 = 0x18;
const MATRIX_COLUMNS: u32 = 0x1c;
/// A vector's words: allocator, first, last, end.
const VECTOR_ALLOCATOR: u32 = 0x8;
const VECTOR_FIRST: u32 = 0xc;
const VECTOR_LAST: u32 = 0x10;
const VECTOR_END: u32 = 0x14;
/// A string's length and capacity (+0x18); its characters are inline at +4 under a capacity of
/// 0x10, else at the pointer at +4.
const STRING_LENGTH: u32 = 0x14;
const STRING_CAPACITY: u32 = 0x18;
/// A linear control: its size and the offset of its label string.
const CONTROL_SIZE: u32 = 0x3c;
const CONTROL_LABEL: u32 = 0x20;

/// `fr2Assert` (cdecl: source file name, line) and the source file names.
const FR2_ASSERT: u32 = 0x00aa_fb90;
const FAN_CONTROLS_SOURCE: u32 = 0x010a_2c5c;
const MATRIX_SOURCE: u32 = 0x0106_5830;
/// The matrix iterators: begin (thiscall: out iterator), end (thiscall: out iterator; answers
/// its address), made from a pointer and a container (thiscall on the iterator), compared
/// (thiscall: the other; answers a byte, not 0 when they differ), dereferenced (thiscall;
/// answer the element's address), post-incremented (thiscall: out copy and 0) and
/// pre-incremented (thiscall).
const MATRIX_BEGIN: u32 = 0x0044_a170;
const MATRIX_END: u32 = 0x0065_f550;
const MAKE_ITERATOR: u32 = 0x0065_da80;
const ITERATORS_DIFFER: u32 = 0x0065_dfd0;
const DEREFERENCE: u32 = 0x0064_dbd0;
const DEREFERENCE_CHECKED: u32 = 0x0064_dda0;
const POST_INCREMENT: u32 = 0x0065_90c0;
const PRE_INCREMENT: u32 = 0x0065_9190;
/// The matrix's vector constructor, its resize with a value, the matrix copy constructor, the
/// matrix destructor, the matrix times a float and what the control constructor runs on its
/// matrix after the counts.
const VECTOR_CONSTRUCT: u32 = 0x0044_9fd0;
const VECTOR_RESIZE_WITH: u32 = 0x0060_b410;
const MATRIX_COPY: u32 = 0x0065_8f30;
const MATRIX_DESTRUCT: u32 = 0x0044_9680;
const MATRIX_TIMES_FLOAT: u32 = 0x0065_8260;
const CONTROL_MATRIX_INIT: u32 = 0x0044_a0a0;
/// The product of a group's matrix with a vector (`00658360`, typed in [`super::matrix`]), the
/// element pointer of a float vector and the float vector's tidy.
const MATRIX_PRODUCT: u32 = 0x0065_8360;
const FLOAT_VECTOR_POINTER: u32 = 0x0060_b370;
const FLOAT_VECTOR_TIDY: u32 = 0x0065_f240;
/// The string's grow, the length throw, `memset`, the string copy constructor, the string tidy
/// and the string's assign from part of another.
const STRING_GROW: u32 = 0x0044_a8d0;
const STRING_THROW_LENGTH: u32 = 0x00ec_30b0;
const MEMSET: u32 = 0x00ec_61c0;
const STRING_COPY: u32 = 0x0044_a500;
const STRING_TIDY: u32 = 0x0044_a730;
const STRING_ASSIGN: u32 = 0x0044_a580;
const STRING_NPOS: u32 = 0x0101_73f0;
/// The library's failed check, the memory manager's free and the object it frees from.
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
/// The linear control's destructor and scalar deleting destructor (flags).
const CONTROL_DESTRUCT: u32 = 0x0065_93e0;
const CONTROL_DELETING_DESTRUCT: u32 = 0x0065_9380;
/// The linear control vector's helpers outside this unit: the allocation (count, hint) and
/// the uninitialized copy (six words).
const CONTROL_ALLOCATE: u32 = 0x0065_8c10;
const CONTROL_UNINITIALIZED_COPY: u32 = 0x00aa_fa80;
/// The matrix helpers the control functions call: a matrix's norm, its transpose, the matrix
/// assignment, the CRT's `sqrt(double)` and the free of a temporary's proxy.
const MATRIX_NORM: u32 = 0x0065_88a0;
const MATRIX_TRANSPOSE: u32 = 0x0065_87a0;
const MATRIX_ASSIGN: u32 = 0x0065_81e0;
const SQRT: u32 = 0x00ec_6054;
const VECTOR_FREE_PROXY: u32 = 0x0065_d6e0;
/// The smallest norm `readFromFile` accepts without asserting (`double` 0.001).
const NORM_THRESHOLD: u32 = 0x0101_e788;
/// The binary file's `read` (vtable slot +0x10: buffer, element size, count).
const FILE_READ: u32 = 0x10;

/// `FanGenCtlsGrpC`'s parts: `attr` (+0x324), `race` (+0x644), `basis` (+0xd4c) and
/// `invAttCov` (+0xfcc).
const ATTRIBUTES: u32 = 0x324;
const RACE_OFFSETS: u32 = 0x644;
const BASIS: u32 = 0xd4c;
const INVERSE_COVARIANCE: u32 = 0xfcc;

/// More matrix helpers: the element-wise `+=` (thiscall: the other matrix), the element-wise
// sum (thiscall: result, other), the zeroing of a matrix's floats, the address of a float by
// index (bounds-checked) and the other matrix's begin iterator.
const MATRIX_ADD_ASSIGN: u32 = 0x0065_86c0;
const MATRIX_SUM: u32 = 0x0065_8500;
const MATRIX_CLEAR: u32 = 0x0060_b3b0;
const MATRIX_FLOAT_AT: u32 = 0x0065_78b0;
const MATRIX_CONST_BEGIN: u32 = 0x0065_fd10;
/// A normally distributed random number (no arguments, result in `ST0`) and `memcpy`.
const RANDOM_NORMAL: u32 = 0x00ac_6360;
const MEMCPY: u32 = 0x00ec_44d0;
/// The control iterators' compare (thiscall on an iterator: the other), the controls'
/// backward copy (six words) and the length throw of the control vectors.
const CONTROL_ITERATORS_DIFFER: u32 = 0x00ac_0460;
const CONTROL_COPY_BACKWARD: u32 = 0x00aa_f9a0;
const THROW_LENGTH: u32 = 0x0065_f640;
/// The clamp bounds of the setter functions: lower 15.0 and -4.0, upper 65.0 and 4.0.
const LOWER_BOUND_0: u32 = 0x0101_e580;
const LOWER_BOUND_1: u32 = 0x0107_7848;
const UPPER_BOUND_0: u32 = 0x0102_243c;
const UPPER_BOUND_1: u32 = 0x0101_e570;
/// `double` constants: 0.01, 0.0, 1.0, 2.0 and 1.5; `float` constants: 0.01, -1.0 and 2.0.
const SMALLEST_VALUE: u32 = 0x0101_6408;
const SMALLEST_VALUE_FLOAT: u32 = 0x0101_3ea4;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_ONE_AND_A_HALF: u32 = 0x0101_6ff0;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const FLOAT_TWO: u32 = 0x0101_62c0;

/// A by-value argument of `N` words, as the exe passes a C++ object on the stack.
#[derive(Clone, Copy)]
pub struct Words<const N: usize>(pub [u32; N]);

impl<const N: usize> Arg for Words<N> {
    const WORDS: usize = N;
    fn take(words: &[u32], i: &mut usize) -> Self {
        let mut out = [0u32; N];
        for word in out.iter_mut() {
            *word = u32::take(words, i);
        }
        Words(out)
    }
    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.0);
    }
}

/// The characters of a `std::string`.
fn string_chars(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string.wrapping_add(STRING_CAPACITY)) < 0x10 {
        string.wrapping_add(4)
    } else {
        e.mem.u32(string.wrapping_add(4))
    }
}

/// A failed check: `_invalid_parameter_noinfo` when `ok` is false.
fn check(e: &mut Engine, ok: bool) {
    if !ok {
        e.call(INVALID_PARAMETER, &args![]);
    }
}

/// The checked iterator the code makes for `pointer` in the vector at `vector`: it must lie in
/// it; answers the vector's proxy word.
fn checked_iterator(e: &mut Engine, vector: u32, pointer: u32) -> u32 {
    let ok = vector != 0
        && e.mem.u32(vector.wrapping_add(VECTOR_FIRST)) <= pointer
        && pointer <= e.mem.u32(vector.wrapping_add(VECTOR_LAST));
    check(e, ok);
    e.mem.u32(vector)
}

/// A byte span in controls: the signed division by a control's size.
fn control_count(span: u32) -> u32 {
    ((span as i32) / CONTROL_SIZE as i32) as u32
}

/// The number of controls of the vector.
fn vector_size(e: &Engine, vector: u32) -> u32 {
    control_count(
        e.mem
            .u32(vector.wrapping_add(VECTOR_LAST))
            .wrapping_sub(e.mem.u32(vector.wrapping_add(VECTOR_FIRST))),
    )
}

/// The capacity of the vector, 0 without elements.
fn vector_capacity(e: &Engine, vector: u32) -> u32 {
    let first = e.mem.u32(vector.wrapping_add(VECTOR_FIRST));
    if first == 0 {
        return 0;
    }
    control_count(
        e.mem
            .u32(vector.wrapping_add(VECTOR_END))
            .wrapping_sub(first),
    )
}

fn max_or_one(maximum: u32) -> u32 {
    if maximum > 0 {
        maximum
    } else {
        1
    }
}

/// The capacity a growing vector takes: half as much again, 0 when that passes the maximum,
/// and at least `needed`.
fn grown_capacity(capacity: u32, maximum: u32, needed: u32) -> u32 {
    let maximum = max_or_one(maximum);
    let grown = if maximum.wrapping_sub(capacity >> 1) < capacity {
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

/// A by-value argument of `words` words placed in memory (its argument slot) for `f`.
fn with_value_slot<R>(e: &mut Engine, words: &[u32], f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(4 * words.len() as u32, |e, slot| {
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(slot.addr() + 4 * i as u32, *word);
        }
        f(e, slot.addr())
    })
}

// Typed from 00658650
/// `FR2MatrixVTC<float>::operator*=(float)` (thiscall, the float): walks the matrix from its
/// begin iterator to its end and multiplies each element by `scale`, advancing with the
/// post-increment. Returns `this`.
pub fn matrix_scale(e: &mut Engine, this: Ptr, scale: f32) -> Ptr {
    e.with_stack(0x18, |e, locals| {
        let iterator = locals.addr();
        let end = locals.addr() + 8;
        let copy = locals.addr() + 0x10;
        e.call(MATRIX_BEGIN, &args![this, iterator]);
        loop {
            let end = e.call(MATRIX_END, &args![this, end]).u32();
            if e.call(ITERATORS_DIFFER, &args![iterator, end]).u8() == 0 {
                break;
            }
            let element = e.call(DEREFERENCE, &args![iterator]).u32();
            let product = x87_mul(x87_load32(e.mem.u32(element)), x87_m32(scale.to_bits()));
            e.mem.set_u32(element, x87_store32(product));
            e.call(POST_INCREMENT, &args![iterator, copy, 0u32]);
        }
    });
    this
}

// Typed from 00aabdb0
/// Unnamed: one control's value (thiscall, four words: the group, two indices and a table of
/// 0x40-byte vectors; result in `ST0`). Bounds that are not met assert. An unloaded group set
/// (byte +0 is 0) gives 0.0. Otherwise the control's matrix is multiplied with the table's
/// matrix, the product's first float taken (the product and its proxy freed) and the control's
/// offset (+0x24) added.
pub fn control_value(
    e: &mut Engine,
    this: Ptr,
    group: i32,
    first: i32,
    second: i32,
    table: u32,
) -> f32 {
    if group >= 5 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0xc6u32]);
    }
    if first >= 2 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0xc7u32]);
    }
    if second >= 2 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0xc8u32]);
    }
    if e.mem.u8(this.addr()) == 0 {
        return 0.0;
    }
    let control = attribute_control(this.addr(), group, first, second);
    let value = e.with_stack(0x28, |e, locals| {
        let product = locals.addr();
        let out = locals.addr() + 0x20;
        let other = table.wrapping_add((second as u32).wrapping_shl(6));
        let result = typed_call!(
            FAMILY,
            0x0065_8360,
            super::matrix::product(e, Ptr::new(control), Ptr::new(product), Ptr::new(other))
        )
        .addr();
        let pointer = e
            .call(FLOAT_VECTOR_POINTER, &args![result, out, 0u32])
            .u32();
        let floats = e.mem.u32(pointer);
        let value = x87_quiet_bits(e.mem.u32(floats));
        e.call(FLOAT_VECTOR_TIDY, &args![product]);
        let proxy = e.mem.u32(product);
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, proxy]);
        value
    });
    let offset = e.mem.u32(control.wrapping_add(0x24));
    let sum = x87_add(x87_load32(value), x87_m32(offset));
    f32::from_bits(x87_store32(sum))
}

// Typed from 00aadd20
/// Unnamed (cdecl: the result and a 2x2 float matrix): the inverse. The determinant and its
/// reciprocal are stored as floats; the result is `(m3, -m1, -m2, m0)` times the reciprocal.
/// Returns `result`.
pub fn inverse_2x2(e: &mut Engine, result: u32, matrix: u32) -> u32 {
    let m: Vec<u32> = (0..4).map(|i| e.mem.u32(matrix + 4 * i)).collect();
    let a = x87_mul(x87_load32(m[0]), x87_m32(m[3]));
    let b = x87_mul(x87_load32(m[1]), x87_m32(m[2]));
    let determinant = x87_store32(x87_sub(a, b));
    let reciprocal = x87_store32(x87_div(1.0, x87_load32(determinant)));
    let scale = |value: f64| x87_store32(x87_mul(value, x87_m32(reciprocal)));
    let r0 = scale(x87_load32(m[3]));
    let r1 = scale(-x87_load32(m[1]));
    let r2 = scale(-x87_load32(m[2]));
    let r3 = scale(x87_load32(m[0]));
    for (i, word) in [r0, r1, r2, r3].iter().enumerate() {
        e.mem.set_u32(result + 4 * i as u32, *word);
    }
    result
}

// Typed from 00aadda0
/// `FR2MatrixVTC<float>::operator/(float)` (thiscall: the result and the divisor): the matrix
/// times `1 / divisor` (stored as a float). Returns `result`.
pub fn matrix_divide(e: &mut Engine, this: Ptr, result: u32, divisor: f32) -> u32 {
    let reciprocal = x87_store32(x87_div(1.0, x87_load32(divisor.to_bits())));
    let reciprocal = x87_store32(x87_load32(reciprocal));
    e.call(MATRIX_TIMES_FLOAT, &args![this, result, reciprocal]);
    result
}

// Typed from 00aadde0
/// Unnamed: the linear control vector's `resize(count)` (thiscall): builds a default control in
/// the argument area and passes it by value to the resize with a value, which works on it and
/// destroys it there.
pub fn control_resize_default(e: &mut Engine, this: Ptr, count: u32) {
    // The control is built in the outgoing argument area, which stays in place as the
    // callee's own argument (its `RET 0x40` frees it).
    e.with_stack(CONTROL_SIZE, |e, outgoing| {
        typed_call!(FAMILY, 0x00aa_de20, control_construct(e, outgoing));
        resize_from_area(e, this, count, outgoing.addr());
    });
}

// Typed from 00aade20
/// Unnamed: the linear control's default constructor: the matrix's vector, zero rows and
/// columns, the matrix init and an empty label. Returns `this`.
pub fn control_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(VECTOR_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr() + MATRIX_ROWS, 0);
    e.mem.set_u32(this.addr() + MATRIX_COLUMNS, 0);
    e.call(CONTROL_MATRIX_INIT, &args![this]);
    e.call(STRING_TIDY, &args![this.addr() + CONTROL_LABEL, 0u32, 0u32]);
    this
}

// Typed from 00aadeb0
/// `std::string::append(count, character)` (thiscall, two words): a count that reaches
/// `npos - length` calls the length throw. For a count above 0 the string grows; when it can,
/// the characters are set, the length updated and a terminating 0 written. Returns `this`.
pub fn string_append_count(e: &mut Engine, this: Ptr, count: u32, character: u8) -> Ptr {
    let string = this.addr();
    let npos: u32 = e.global(STRING_NPOS);
    if npos.wrapping_sub(e.mem.u32(string + STRING_LENGTH)) <= count {
        e.call(STRING_THROW_LENGTH, &[]);
    }
    if count == 0 {
        return this;
    }
    let new_length = e.mem.u32(string + STRING_LENGTH).wrapping_add(count);
    if e.call(STRING_GROW, &args![this, new_length, 0u32]).u8() == 0 {
        return this;
    }
    let length = e.mem.u32(string + STRING_LENGTH);
    typed_call!(
        FAMILY,
        0x00aa_e180,
        string_chassign(e, this, length, count, character)
    );
    e.mem.set_u32(string + STRING_LENGTH, new_length);
    let chars = string_chars(e, string);
    e.mem.set_u8(chars.wrapping_add(new_length), 0);
    this
}

// Typed from 00aadf50
/// Unnamed: the linear control vector's `resize(count, value)` (thiscall, sixteen words: the
/// count and the control by value): grows or shrinks through [`resize_from_area`], then the
/// value is destroyed.
pub fn control_resize_entry(e: &mut Engine, this: Ptr, count: u32, value: Words<15>) {
    with_value_slot(e, &value.0, |e, slot| {
        resize_from_area(e, this, count, slot)
    });
}

/// The `resize(count, value)` template over a control at `value`: grows with the insert-n at
/// the end, or shrinks by advancing from the start and erasing to the end; then the control
/// where it was built is destroyed.
fn resize_from_area(e: &mut Engine, this: Ptr, count: u32, value: u32) {
    let vector = this.addr();
    if vector_size(e, vector) < count {
        let last = e.mem.u32(vector + VECTOR_LAST);
        let proxy = checked_iterator(e, vector, last);
        let missing = count.wrapping_sub(vector_size(e, vector));
        typed_call!(
            FAMILY,
            0x00aa_e3a0,
            control_insert_n(e, this, proxy, last, missing, value)
        );
    } else if count < vector_size(e, vector) {
        let last = e.mem.u32(vector + VECTOR_LAST);
        let end_proxy = checked_iterator(e, vector, last);
        let first = e.mem.u32(vector + VECTOR_FIRST);
        let begin_proxy = checked_iterator(e, vector, first);
        e.with_stack(0x10, |e, locals| {
            let iterator = locals.addr();
            let result = locals.addr() + 8;
            e.mem.set_u32(iterator, begin_proxy);
            e.mem.set_u32(iterator + 4, first);
            typed_call!(
                FAMILY,
                0x00aa_ecb0,
                control_advance(e, Ptr::new(iterator), count)
            );
            let new_proxy = e.mem.u32(iterator);
            let new_pointer = e.mem.u32(iterator + 4);
            typed_call!(
                FAMILY,
                0x00aa_e200,
                control_erase(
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

// Typed from 00aae180
/// `std::string::_Chassign(offset, count, character)` (thiscall, three words): one character is
/// stored directly, more through `memset` (the character sign-extended).
pub fn string_chassign(e: &mut Engine, this: Ptr, offset: u32, count: u32, character: u8) {
    let chars = string_chars(e, this.addr());
    if count == 1 {
        e.mem.set_u8(chars.wrapping_add(offset), character);
        return;
    }
    let fill = character as i8 as i32 as u32;
    e.call(MEMSET, &args![chars.wrapping_add(offset), fill, count]);
}

// Typed from 00aae3a0
/// Unnamed: the linear control vector's `_Insert_n(where, count, value)` (thiscall, four
/// words). Nothing for 0; past the maximum (0x4444444) the length throw runs. Past the
/// capacity, a block of half as much again gets the controls before `where`, `count` copies
/// and the rest; the old controls are destroyed and their block freed. Otherwise the value is
/// copied first: when fewer than `count` controls follow `where`, they move up, the gap past
/// the old end gets copies and the rest is assigned; else the last `count` controls are
/// copied past the end, the others move up and `count` controls from `where` are assigned.
/// The copy is destroyed after.
pub fn control_insert_n(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    at: u32,
    count: u32,
    value: u32,
) {
    let vector = this.addr();
    let allocator = vector + VECTOR_ALLOCATOR;
    let capacity = vector_capacity(e, vector);
    if count == 0 {
        return;
    }
    let maximum = max_or_one(0x0444_4444);
    if maximum.wrapping_sub(vector_size(e, vector)) < count {
        e.call(THROW_LENGTH, &[]);
        return;
    }
    if capacity < vector_size(e, vector).wrapping_add(count) {
        let needed = vector_size(e, vector).wrapping_add(count);
        let new_capacity = grown_capacity(capacity, 0x0444_4444, needed);
        let block = e.call(CONTROL_ALLOCATE, &args![new_capacity, 0u32]).u32();
        let first = e.mem.u32(vector + VECTOR_FIRST);
        let mut cursor = typed_call!(
            FAMILY,
            0x00aa_fa30,
            control_uninit_copy_at(e, first, at, block, allocator)
        );
        typed_call!(
            FAMILY,
            0x00aa_f8a0,
            control_fill_copies(e, cursor, count, value, allocator, 0, 0)
        );
        cursor = count.wrapping_mul(CONTROL_SIZE).wrapping_add(cursor);
        let last = e.mem.u32(vector + VECTOR_LAST);
        typed_call!(
            FAMILY,
            0x00aa_f7e0,
            control_uninit_copy(e, at, last, cursor, allocator)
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
                FAMILY,
                0x00aa_ec10,
                control_copy_construct(e, temporary, Ptr::new(value))
            );
            let last = e.mem.u32(vector + VECTOR_LAST);
            typed_call!(
                FAMILY,
                0x00aa_fa30,
                control_uninit_copy_at(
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
                FAMILY,
                0x00aa_f8a0,
                control_fill_copies(e, last, missing, copy, allocator, 0, 0)
            );
            let last = count
                .wrapping_mul(CONTROL_SIZE)
                .wrapping_add(e.mem.u32(vector + VECTOR_LAST));
            e.mem.set_u32(vector + VECTOR_LAST, last);
            let end = last.wrapping_sub(count.wrapping_mul(CONTROL_SIZE));
            typed_call!(FAMILY, 0x00aa_f6f0, control_assign_range(e, at, end, copy));
            e.call(CONTROL_DESTRUCT, &args![copy]);
        } else {
            e.call(MATRIX_COPY, &args![copy, value]);
            e.call(
                STRING_COPY,
                &args![copy + CONTROL_LABEL, value + CONTROL_LABEL],
            );
            let old_last = e.mem.u32(vector + VECTOR_LAST);
            let last = e.mem.u32(vector + VECTOR_LAST);
            let tail = old_last.wrapping_sub(count.wrapping_mul(CONTROL_SIZE));
            let new_last = typed_call!(
                FAMILY,
                0x00aa_f7e0,
                control_uninit_copy(e, tail, old_last, last, allocator)
            );
            e.mem.set_u32(vector + VECTOR_LAST, new_last);
            let tail = old_last.wrapping_sub(count.wrapping_mul(CONTROL_SIZE));
            typed_call!(
                FAMILY,
                0x00aa_f860,
                control_copy_backward_range(e, at, tail, old_last, 0u32, 0u32, 0u32)
            );
            let end = count.wrapping_mul(CONTROL_SIZE).wrapping_add(at);
            typed_call!(FAMILY, 0x00aa_f6f0, control_assign_range(e, at, end, copy));
            e.call(STRING_TIDY, &args![copy + CONTROL_LABEL, 1u32, 0u32]);
            e.call(MATRIX_DESTRUCT, &args![copy]);
        }
    });
}

// Typed from 00aaec10
/// Unnamed: the linear control's copy constructor (thiscall, the source): the matrix's copy
/// constructor, then the label made empty and assigned the source's. Returns `this`.
pub fn control_copy_construct(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    e.call(MATRIX_COPY, &args![this, source]);
    let label = this.addr() + CONTROL_LABEL;
    e.call(STRING_TIDY, &args![label, 0u32, 0u32]);
    let npos: u32 = e.global(STRING_NPOS);
    e.call(
        STRING_ASSIGN,
        &args![label, source.addr() + CONTROL_LABEL, 0u32, npos],
    );
    this
}

// Typed from 00aaed70
/// `FR2MatrixVTC<float>::operator-` (thiscall: the result and the other matrix). Matrices of
/// different sizes assert. A temporary matrix of this one's size is filled with zeros;
/// iterators over it, this and the other walk to this one's end, storing `this - other` per
/// element and advancing all three. The result is copy-constructed from the temporary, which
/// is then destroyed. Returns `result`.
pub fn matrix_subtract(e: &mut Engine, this: Ptr, result: u32, other: Ptr) -> u32 {
    let a = this.addr();
    let b = other.addr();
    if e.mem.u32(a + MATRIX_ROWS) != e.mem.u32(b + MATRIX_ROWS)
        || e.mem.u32(a + MATRIX_COLUMNS) != e.mem.u32(b + MATRIX_COLUMNS)
    {
        e.call(FR2_ASSERT, &args![MATRIX_SOURCE, 0x1cau32]);
    }
    let columns = e.mem.u32(a + MATRIX_COLUMNS);
    let rows = e.mem.u32(a + MATRIX_ROWS);
    e.with_stack(0x40, |e, locals| {
        let temporary = locals.addr();
        let out = locals.addr() + 0x20;
        let at_out = out;
        let at_a = out + 8;
        let at_b = out + 0x10;
        let at_end = out + 0x18;
        e.call(VECTOR_CONSTRUCT, &args![temporary]);
        e.mem.set_u32(temporary + MATRIX_ROWS, rows);
        e.mem.set_u32(temporary + MATRIX_COLUMNS, columns);
        let count = e
            .mem
            .u32(temporary + MATRIX_COLUMNS)
            .wrapping_mul(e.mem.u32(temporary + MATRIX_ROWS));
        e.call(
            VECTOR_RESIZE_WITH,
            &args![temporary, count, x87_store32(0.0)],
        );
        let first = e.mem.u32(temporary + VECTOR_FIRST);
        e.call(MAKE_ITERATOR, &args![at_out, first, temporary]);
        let first = e.mem.u32(a + VECTOR_FIRST);
        e.call(MAKE_ITERATOR, &args![at_a, first, a]);
        let first = e.mem.u32(b + VECTOR_FIRST);
        e.call(MAKE_ITERATOR, &args![at_b, first, b]);
        loop {
            let last = e.mem.u32(a + VECTOR_LAST);
            e.call(MAKE_ITERATOR, &args![at_end, last, a]);
            if e.call(ITERATORS_DIFFER, &args![at_a, at_end]).u8() == 0 {
                break;
            }
            let destination = e.call(DEREFERENCE_CHECKED, &args![at_out]).u32();
            let left = e.call(DEREFERENCE_CHECKED, &args![at_a]).u32();
            let right = e.call(DEREFERENCE_CHECKED, &args![at_b]).u32();
            let difference = x87_sub(x87_load32(e.mem.u32(left)), x87_m32(e.mem.u32(right)));
            e.mem.set_u32(destination, x87_store32(difference));
            e.call(PRE_INCREMENT, &args![at_a]);
            e.call(PRE_INCREMENT, &args![at_b]);
            e.call(PRE_INCREMENT, &args![at_out]);
        }
        e.call(MATRIX_COPY, &args![result, temporary]);
        e.call(MATRIX_DESTRUCT, &args![temporary]);
    });
    result
}

// Typed from 00aaf7e0
/// Unnamed (cdecl, four words: first, last, destination, allocator): the controls'
/// uninitialized copy through `00aafa80` (with two tag words). Returns the destination's end.
pub fn control_uninit_copy(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    e.call(
        CONTROL_UNINITIALIZED_COPY,
        &args![first, last, destination, allocator, 0u32, 0u32],
    )
    .u32()
}

// Typed from 00aaf8a0
/// Unnamed (cdecl, six words: destination, count, the value's address, the allocator and two
/// tags): copy-constructs `count` controls from the value, skipping null slots.
#[allow(clippy::too_many_arguments)]
pub fn control_fill_copies(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) {
    let mut destination = destination;
    let mut count = count;
    while count > 0 {
        if destination != 0 {
            typed_call!(
                FAMILY,
                0x00aa_ec10,
                control_copy_construct(e, Ptr::new(destination), Ptr::new(value))
            );
        }
        count -= 1;
        destination = destination.wrapping_add(CONTROL_SIZE);
    }
}

// Typed from 00aafa30
/// Unnamed (cdecl, four words): the same uninitialized copy of controls as `00aaf7e0`
/// (`00aafa80`). Returns the destination's end.
pub fn control_uninit_copy_at(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    e.call(
        CONTROL_UNINITIALIZED_COPY,
        &args![first, last, destination, allocator, 0u32, 0u32],
    )
    .u32()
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

/// The address of a matrix's floats (`0060b370` with index 0, its out word at `out`).
fn matrix_floats(e: &mut Engine, matrix: u32, out: u32) -> u32 {
    let pointer = e
        .call(FLOAT_VECTOR_POINTER, &args![matrix, out, 0u32])
        .u32();
    e.mem.u32(pointer)
}

/// Frees a temporary matrix: its floats (`0065f240`) and its proxy (the memory manager).
fn free_temporary(e: &mut Engine, matrix: u32) {
    e.call(FLOAT_VECTOR_TIDY, &args![matrix]);
    let proxy = e.mem.u32(matrix);
    e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, proxy]);
}

/// A matrix's norm through `sqrt`: the norm stored as a float, passed as a `double` to `sqrt`,
/// and the result stored as a float; it asserts unless the result is above 0.001.
fn checked_norm(e: &mut Engine, matrix: u32, line: u32) -> u32 {
    let squared = x87_store32(e.call(MATRIX_NORM, &args![matrix]).f64());
    let root = e.call(SQRT, &args![x87_load32(squared)]).f64();
    let norm = x87_quiet_bits(x87_store32(root));
    let threshold: f64 = e.global(NORM_THRESHOLD);
    if !(x87_load32(norm) > threshold) {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, line]);
    }
    norm
}

// Typed from 00aaaf10
/// `FanGenCtlsGrpC::readFromFile` (thiscall: the binary file and the 2x2 count table `n`,
/// whose first column `n[k][0]` gives the sizes). Any failed read answers false. It reads the
/// linear controls and their norms' inverses, the race offsets and the inverse of their norms'
/// sums, the distributions' means, covariances and blocks, then builds the basis matrices
/// (divided by their norms, the second minus the first's projection) and sums the inverse
/// attribute covariance, replacing each 2x2 by its inverse. Then `initialized` is set and the
/// answer is true.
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
        for group in 0..5u32 {
            for row in 0..2u32 {
                for column in 0..2u32 {
                    let size = size_at(e, column);
                    let control = attribute_control(base, group as i32, row as i32, column as i32);
                    shape_matrix(e, control, 1, size, size);
                    let floats = matrix_floats(e, control, out);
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
                    let floats = matrix_floats(e, control, out);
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
                let floats = matrix_floats(e, mean, out);
                if !file_read(e, file, floats, 4, size) {
                    return false;
                }
            }
            let covariance = base + 0x44 + group * 0xa0;
            shape_matrix(e, covariance, total, total, total.wrapping_mul(total));
            let floats = matrix_floats(e, covariance, out);
            if !file_read(e, file, floats, 4, total.wrapping_mul(total)) {
                return false;
            }
            for k in 0..2u32 {
                let size = size_at(e, k);
                let block = distribution + 0x60 + k * 0x20;
                shape_matrix(e, block, size, size, size.wrapping_mul(size));
                let floats = matrix_floats(e, block, out);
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
                    FAMILY,
                    0x00aa_dda0,
                    matrix_divide(e, Ptr::new(control), first_temporary, f32::from_bits(norm))
                );
                e.call(MATRIX_ASSIGN, &args![basis, divided]);
                e.call(FLOAT_VECTOR_TIDY, &args![first_temporary]);
                e.call(VECTOR_FREE_PROXY, &args![first_temporary]);
                let transposed = e
                    .call(MATRIX_TRANSPOSE, &args![basis, second_temporary])
                    .u32();
                let product = typed_call!(
                    FAMILY,
                    0x0065_8360,
                    super::matrix::product(
                        e,
                        Ptr::new(control + 0x50),
                        Ptr::new(third_temporary),
                        Ptr::new(transposed)
                    )
                )
                .addr();
                let floats = matrix_floats(e, product, out);
                let projection = x87_quiet_bits(e.mem.u32(floats));
                free_temporary(e, third_temporary);
                free_temporary(e, second_temporary);
                let scaled = e
                    .call(
                        MATRIX_TIMES_FLOAT,
                        &args![basis, fourth_temporary, x87_quiet_bits(projection)],
                    )
                    .u32();
                let difference = typed_call!(
                    FAMILY,
                    0x00aa_ed70,
                    matrix_subtract(
                        e,
                        Ptr::new(control + 0x50),
                        fifth_temporary,
                        Ptr::new(scaled)
                    )
                );
                e.call(MATRIX_ASSIGN, &args![basis + 0x20, difference]);
                free_temporary(e, fifth_temporary);
                free_temporary(e, fourth_temporary);
                let norm = checked_norm(e, basis + 0x20, 0x98);
                let reciprocal = x87_store32(x87_div(1.0, x87_load32(norm)));
                typed_call!(
                    FAMILY,
                    0x0065_8650,
                    matrix_scale(
                        e,
                        Ptr::new(basis + 0x20),
                        f32::from_bits(x87_quiet_bits(reciprocal))
                    )
                );
            }
        }
        // The code tests a constant 1 here; its assertion (line 0xa1) never runs.
        if std::hint::black_box(1u32) == 0 {
            e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0xa1u32]);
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
                                &args![
                                    attribute_control(
                                        base,
                                        group as i32,
                                        b as i32,
                                        control_index as i32
                                    ),
                                    first_temporary
                                ],
                            )
                            .u32();
                        let product = typed_call!(
                            FAMILY,
                            0x0065_8360,
                            super::matrix::product(
                                e,
                                Ptr::new(attribute_control(
                                    base,
                                    group as i32,
                                    a as i32,
                                    control_index as i32
                                )),
                                Ptr::new(second_temporary),
                                Ptr::new(transposed)
                            )
                        )
                        .addr();
                        let floats = matrix_floats(e, product, out);
                        let sum = x87_add(x87_load32(e.mem.u32(floats)), x87_m32(e.mem.u32(cell)));
                        e.mem.set_u32(cell, x87_store32(sum));
                        free_temporary(e, second_temporary);
                        free_temporary(e, first_temporary);
                    }
                }
                let result = typed_call!(FAMILY, 0x00aa_dd20, inverse_2x2(e, inverse, covariance));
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

/// Frees a temporary matrix through its floats (`0065f240`) and its proxy (`0065d6e0`).
fn release_temporary(e: &mut Engine, matrix: u32) {
    e.call(FLOAT_VECTOR_TIDY, &args![matrix]);
    e.call(VECTOR_FREE_PROXY, &args![matrix]);
}

/// `target += scale * transpose(source)`.
fn add_scaled_transpose(
    e: &mut Engine,
    source: u32,
    scale: u32,
    target: u32,
    transposed: u32,
    scaled: u32,
) {
    let transpose = e.call(MATRIX_TRANSPOSE, &args![source, transposed]).u32();
    let product = e
        .call(MATRIX_TIMES_FLOAT, &args![transpose, scaled, scale])
        .u32();
    e.call(MATRIX_ADD_ASSIGN, &args![target, product]);
    free_temporary(e, scaled);
    free_temporary(e, transposed);
}

/// `sqrt(norm(matrix))` as the code computes it.
fn root_of_norm(e: &mut Engine, matrix: u32) -> u32 {
    let squared = x87_store32(e.call(MATRIX_NORM, &args![matrix]).f64());
    x87_store32(e.call(SQRT, &args![x87_load32(squared)]).f64())
}

/// `numerator / sqrt(count)`, each step stored as a float.
fn divided_by_root(e: &mut Engine, numerator: u32, count: f64) -> u32 {
    let root = x87_store32(e.call(SQRT, &args![count]).f64());
    x87_store32(x87_div(x87_load32(numerator), x87_load32(root)))
}

// Typed from 00aabf30
/// Unnamed: sets one control (thiscall, five words: the group, two indices, the wanted value
/// and a table of 0x40-byte matrices). A group of 5 or more asserts; nothing more happens
/// while the set is not loaded. The value is clamped to the bounds, the control's current
/// value subtracted, the 2-vector of that difference multiplied with `invAttCov[second]`, and
/// `table[second]` gets the transpose of the control times the product's element `first`
/// added. `first` indexes the frame's slots unchecked, as in the exe.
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
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0xdeu32]);
    }
    if e.mem.u8(this.addr()) == 0 {
        return;
    }
    e.with_stack(0x78, |e, frame| {
        // `at(-0x18)` is `[EBP - 0x18]` of the exe's frame.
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
            FAMILY,
            0x00aa_bdb0,
            control_value(e, this, group, first, second, table)
        );
        let difference = x87_sub(x87_m32(e.mem.u32(at(0x1c))), f64::from(current));
        e.mem.set_u32(at(0x10), x87_store32(difference));
        e.mem.set_u32(at(0x24), x87_store32(0.0));
        e.mem.set_u32(at(0x20), x87_store32(0.0));
        let difference = e.mem.u32(at(0x10));
        e.mem.set_u32(slot(0x24), x87_quiet_bits(difference));
        let covariance = inverse_covariance(this.addr(), group, second);
        typed_call!(
            FAMILY,
            0x00aa_f2b0,
            matrix_times_vector(e, at(0x2c), covariance, at(0x24))
        );
        let control = attribute_control(this.addr(), group, first, second);
        let scale = x87_quiet_bits(e.mem.u32(slot(0x2c)));
        let target = table.wrapping_add((second as u32).wrapping_shl(6));
        add_scaled_transpose(e, control, scale, target, at(0x54), at(0x74));
    });
}

// Typed from 00aac170
/// Unnamed: sets both controls of a column (thiscall, four words: the group, the column, two
/// wanted values and a table of 0x40-byte matrices). A group of 5 or more asserts; nothing
/// more happens while the set is not loaded. Each value is clamped, the control's current
/// value subtracted, the 2-vector of differences multiplied with `invAttCov[second]`, and for
/// each `k` `table[second]` gets the transpose of control `[k][second]` times the product's
/// element `k` added.
pub fn set_column(e: &mut Engine, this: Ptr, group: i32, second: i32, values: u32, table: u32) {
    if group >= 5 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x10au32]);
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
        let product = locals.addr() + 8;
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
                FAMILY,
                0x00aa_bdb0,
                control_value(e, this, group, k as i32, second, table)
            );
            let difference = x87_sub(x87_m32(clamped), f64::from(current));
            e.mem.set_u32(differences + 4 * k, x87_store32(difference));
        }
        let covariance = inverse_covariance(this.addr(), group, second);
        typed_call!(
            FAMILY,
            0x00aa_f2b0,
            matrix_times_vector(e, product, covariance, differences)
        );
        let target = table.wrapping_add((second as u32).wrapping_shl(6));
        for k in 0..2u32 {
            let control = attribute_control(this.addr(), group, k as i32, second);
            let scale = x87_quiet_bits(e.mem.u32(product + 4 * k));
            add_scaled_transpose(e, control, scale, target, transposed, scaled);
        }
    });
}

// Typed from 00aac3f0
/// Unnamed: a control's value read back from a table of matrices (thiscall, four words: the
/// group, `first`, `second` and the table; result in `ST0`). Bounds that are not met assert;
/// an unloaded set gives 0.0. For `second` 1 it is the root of the matrix's norm over the
/// square root of its row count; for 0, the matrix minus the distribution, less each basis
/// matrix's transpose times its projection, then the root of the deviation's norm over the
/// square root of its rows minus 2. Any other `second` asserts and gives 0.0.
pub fn table_value(
    e: &mut Engine,
    this: Ptr,
    group: i32,
    first: i32,
    second: i32,
    table: u32,
) -> f32 {
    if group >= 5 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x134u32]);
    }
    if first >= 2 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x135u32]);
    }
    if second >= 2 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x136u32]);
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
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x158u32]);
        return 0.0;
    }
    e.with_stack(0xa8, |e, locals| {
        let difference = locals.addr();
        let deviation = locals.addr() + 0x20;
        let product = locals.addr() + 0x40;
        let out = locals.addr() + 0x60;
        let transposed = locals.addr() + 0x68;
        let scaled = locals.addr() + 0x88;
        let mean = distribution(this.addr(), group, first as u32);
        typed_call!(
            FAMILY,
            0x00aa_ed70,
            matrix_subtract(e, Ptr::new(matrix), difference, Ptr::new(mean))
        );
        for index in 0..2u32 {
            let direction = basis(this.addr(), group, first, index);
            let result = typed_call!(
                FAMILY,
                0x0065_8360,
                super::matrix::product(
                    e,
                    Ptr::new(direction),
                    Ptr::new(product),
                    Ptr::new(difference)
                )
            )
            .addr();
            let floats = matrix_floats(e, result, out);
            let projection = x87_quiet_bits(e.mem.u32(floats));
            release_temporary(e, product);
            let transpose = e
                .call(MATRIX_TRANSPOSE, &args![direction, transposed])
                .u32();
            let times = e
                .call(MATRIX_TIMES_FLOAT, &args![transpose, scaled, projection])
                .u32();
            typed_call!(
                FAMILY,
                0x00aa_ef90,
                matrix_subtract_assign(e, Ptr::new(difference), Ptr::new(times))
            );
            release_temporary(e, scaled);
            release_temporary(e, transposed);
        }
        let covariance = distribution(this.addr(), group, first as u32).wrapping_add(0x60);
        e.call(MATRIX_PRODUCT, &args![covariance, deviation, difference]);
        let root = root_of_norm(e, deviation);
        let rows = e.mem.u32(deviation + MATRIX_ROWS);
        let two: f64 = e.global(DOUBLE_TWO);
        let count = x87_store32(x87_sub(f64::from(rows), two));
        let value = divided_by_root(e, root, x87_load32(count));
        e.call(MATRIX_DESTRUCT, &args![deviation]);
        e.call(MATRIX_DESTRUCT, &args![difference]);
        f32::from_bits(value)
    })
}

// Typed from 00aac820
/// Unnamed: the inverse of `00aac3f0`, setting the value read back from a table of matrices
/// (thiscall, five words: the group, `first`, `second`, the wanted value and the table).
/// Bounds that are not met assert; nothing more happens while the set is not loaded. A value
// below 0.01 becomes 0.01. For `second` 1 a positive current value scales the matrix; for 0
/// the distribution is projected out, the difference scaled and the table set to
/// `d + p + distribution`. Any other `second` does nothing.
#[allow(clippy::too_many_arguments)]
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
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x172u32]);
    }
    if first >= 2 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x173u32]);
    }
    if second >= 2 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x174u32]);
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
            typed_call!(
                FAMILY,
                0x0065_8650,
                matrix_scale(e, Ptr::new(matrix), f32::from_bits(x87_quiet_bits(scale)))
            );
        }
        return;
    }
    if second != 0 {
        return;
    }
    e.with_stack(0x100, |e, locals| {
        let difference = locals.addr();
        let projection = locals.addr() + 0x20;
        let product = locals.addr() + 0x40;
        let out = locals.addr() + 0x60;
        let transposed = locals.addr() + 0x68;
        let scaled = locals.addr() + 0x88;
        let sum = locals.addr() + 0xa8;
        let total = locals.addr() + 0xc8;
        let mean = distribution(this.addr(), group, first as u32);
        typed_call!(
            FAMILY,
            0x00aa_ed70,
            matrix_subtract(e, Ptr::new(matrix), difference, Ptr::new(mean))
        );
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
            let result = e
                .call(MATRIX_PRODUCT, &args![direction, product, difference])
                .u32();
            let floats = matrix_floats(e, result, out);
            let along = x87_quiet_bits(e.mem.u32(floats));
            release_temporary(e, product);
            let transpose = e
                .call(MATRIX_TRANSPOSE, &args![direction, transposed])
                .u32();
            let times = e
                .call(MATRIX_TIMES_FLOAT, &args![transpose, scaled, along])
                .u32();
            e.call(MATRIX_ADD_ASSIGN, &args![projection, times]);
            release_temporary(e, scaled);
            release_temporary(e, transposed);
        }
        typed_call!(
            FAMILY,
            0x00aa_ef90,
            matrix_subtract_assign(e, Ptr::new(difference), Ptr::new(projection))
        );
        let current = typed_call!(
            FAMILY,
            0x00aa_c3f0,
            table_value(e, this, group, first, second, table)
        )
        .to_bits();
        if !(x87_load32(current) > zero) {
            release_temporary(e, projection);
            release_temporary(e, difference);
            return;
        }
        let scale = x87_store32(x87_div(x87_load32(value), x87_m32(current)));
        typed_call!(
            FAMILY,
            0x0065_8650,
            matrix_scale(
                e,
                Ptr::new(difference),
                f32::from_bits(x87_quiet_bits(scale))
            )
        );
        let partial = e
            .call(MATRIX_SUM, &args![difference, sum, projection])
            .u32();
        let whole = e.call(MATRIX_SUM, &args![partial, total, mean]).u32();
        e.call(MATRIX_ASSIGN, &args![matrix, whole]);
        release_temporary(e, total);
        release_temporary(e, sum);
        release_temporary(e, projection);
        e.call(MATRIX_DESTRUCT, &args![difference]);
    });
}

// Typed from 00aacdb0
/// Unnamed: a race offset control's value (thiscall, three words: the group, the other group
/// and a table of 0x40-byte matrices; result in `ST0`). Groups of 5 or more and equal groups
/// assert; an unloaded set gives 0.0. Otherwise the first floats of the control's matrices
/// times the table's are summed (as floats) and the control's offset (+0x44) added.
pub fn race_offset_value(e: &mut Engine, this: Ptr, group: i32, other: i32, table: u32) -> f32 {
    if group >= 5 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x1b4u32]);
    }
    if other >= 5 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x1b5u32]);
    }
    if group == other {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x1b6u32]);
    }
    if e.mem.u8(this.addr()) == 0 {
        return 0.0;
    }
    let control = race_offset(this.addr(), group, other);
    let mut sum = x87_store32(0.0);
    e.with_stack(0x28, |e, locals| {
        let product = locals.addr();
        let out = locals.addr() + 0x20;
        for k in 0..2u32 {
            let matrix = control.wrapping_add(k << 5);
            let other_matrix = table.wrapping_add(k << 6);
            let result = e
                .call(MATRIX_PRODUCT, &args![matrix, product, other_matrix])
                .u32();
            let floats = matrix_floats(e, result, out);
            sum = x87_store32(x87_add(x87_load32(e.mem.u32(floats)), x87_m32(sum)));
            free_temporary(e, product);
        }
    });
    let offset = e.mem.u32(control.wrapping_add(0x44));
    f32::from_bits(x87_store32(x87_add(x87_load32(sum), x87_m32(offset))))
}

// Typed from 00aacf40
/// Unnamed: sets a race offset control (thiscall, four words: the group, the other group, the
/// wanted value and a table of 0x40-byte matrices). The bounds assert as in `00aacdb0`;
/// nothing more happens while the set is not loaded. The step `(value - current) * inverse
/// norm sum` times the transpose of the control's matrices is added to `table[k]` for `k` 0
/// and 1.
pub fn set_race_offset(e: &mut Engine, this: Ptr, group: i32, other: i32, value: f32, table: u32) {
    if group >= 5 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x1d4u32]);
    }
    if other >= 5 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x1d5u32]);
    }
    if group == other {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x1d6u32]);
    }
    if e.mem.u8(this.addr()) == 0 {
        return;
    }
    let current = typed_call!(
        FAMILY,
        0x00aa_cdb0,
        race_offset_value(e, this, group, other, table)
    );
    let control = race_offset(this.addr(), group, other);
    let difference = x87_sub(x87_m32(value.to_bits()), f64::from(current));
    let weight = e.mem.u32(control.wrapping_add(0x40));
    let step = x87_quiet_bits(x87_store32(x87_mul(difference, x87_m32(weight))));
    e.with_stack(0x40, |e, locals| {
        let transposed = locals.addr();
        let scaled = locals.addr() + 0x20;
        for k in 0..2u32 {
            let matrix = control.wrapping_add(k << 5);
            let target = table.wrapping_add(k << 6);
            add_scaled_transpose(e, matrix, step, target, transposed, scaled);
        }
    });
}

// Typed from 00aad140
/// Unnamed: random values for a group (thiscall, two words: the group and a table of 2x2
/// matrices). A group of 5 or more asserts; nothing more happens while the set is not
/// loaded. Each matrix's floats get normally distributed values; the two column matrices are
/// stacked and multiplied by the group's covariance block, then each table column becomes a
/// block of that plus its mean.
pub fn random_group(e: &mut Engine, this: Ptr, group: i32, table: u32) {
    if group >= 5 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x1f2u32]);
    }
    if e.mem.u8(this.addr()) == 0 {
        return;
    }
    e.with_stack(0xe0, |e, locals| {
        let out = locals.addr();
        let stacked = locals.addr() + 8;
        let product = locals.addr() + 0x28;
        let upper = locals.addr() + 0x48;
        let upper_sum = locals.addr() + 0x68;
        let lower = locals.addr() + 0x88;
        let lower_sum = locals.addr() + 0xa8;
        for first in 0..2u32 {
            for second in 0..2u32 {
                let matrix = table_matrix(table, first, second);
                let mut index = 0u32;
                while index < e.mem.u32(matrix.wrapping_add(MATRIX_ROWS)) {
                    let pointer = e
                        .call(FLOAT_VECTOR_POINTER, &args![matrix, out, index])
                        .u32();
                    let element = e.mem.u32(pointer);
                    let random = e.call(RANDOM_NORMAL, &[]).f64();
                    e.mem.set_u32(element, x87_store32(random));
                    index = index.wrapping_add(1);
                }
            }
        }
        typed_call!(
            FAMILY,
            0x00aa_f330,
            matrix_stack(e, stacked, table, table.wrapping_add(0x40))
        );
        let covariance = this
            .addr()
            .wrapping_add((group as u32).wrapping_mul(0xa0))
            .wrapping_add(0x44);
        let result = e
            .call(MATRIX_PRODUCT, &args![covariance, product, stacked])
            .u32();
        e.call(MATRIX_ASSIGN, &args![stacked, result]);
        release_temporary(e, product);
        let first_rows = e.mem.u32(table.wrapping_add(MATRIX_ROWS));
        let second_rows = e.mem.u32(table.wrapping_add(0x40 + MATRIX_ROWS));
        let part = typed_call!(
            FAMILY,
            0x00aa_f110,
            matrix_block(e, Ptr::new(stacked), upper, 0, 0, first_rows, 1)
        );
        let mean = distribution(this.addr(), group, 0);
        let sum = e.call(MATRIX_SUM, &args![part, upper_sum, mean]).u32();
        e.call(MATRIX_ASSIGN, &args![table, sum]);
        free_temporary(e, upper_sum);
        free_temporary(e, upper);
        let part = typed_call!(
            FAMILY,
            0x00aa_f110,
            matrix_block(e, Ptr::new(stacked), lower, first_rows, 0, second_rows, 1)
        );
        let mean = distribution(this.addr(), group, 1);
        let sum = e.call(MATRIX_SUM, &args![part, lower_sum, mean]).u32();
        e.call(MATRIX_ASSIGN, &args![table.wrapping_add(0x40), sum]);
        free_temporary(e, lower_sum);
        free_temporary(e, lower);
        e.call(MATRIX_DESTRUCT, &args![stacked]);
    });
}

/// The random fill of `00aad500` and `00aad6b0` for one element: `source[row][column]` plus
/// `random * scale * 1.5` (kept as a `double`) stored as a float in `destination[row][column]`.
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
    let pointer = e
        .call(FLOAT_VECTOR_POINTER, &args![source, outs, row])
        .u32();
    let element = e.mem.u32(pointer).wrapping_add(column.wrapping_mul(4));
    let pointer = e
        .call(FLOAT_VECTOR_POINTER, &args![destination, outs + 8, row])
        .u32();
    let sum = x87_store32(x87_add(x87_load32(e.mem.u32(element)), step));
    let target = e.mem.u32(pointer).wrapping_add(column.wrapping_mul(4));
    e.mem.set_u32(target, x87_quiet_bits(sum));
}

/// Shapes `destination[first][second]` like `source[first][second]` (rows and columns, the
/// floats resized to zeros) and calls `element(second, from, to, row, column)` for each
/// element, the counts read again at each step.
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
/// Unnamed (thiscall, three words: a scale and two tables of 2x2 matrices; `this` is not
/// used): every matrix of `destination` takes the shape of its source matrix, and each
/// element becomes the source's plus a normally distributed random number times
/// `scale * 1.5`.
pub fn random_offsets(e: &mut Engine, _this: Ptr, scale: f32, source: u32, destination: u32) {
    e.with_stack(0x10, |e, outs| {
        let outs = outs.addr();
        for_each_shaped(e, source, destination, |e, _, from, to, row, column| {
            add_random(e, scale, from, to, row, column, outs);
        });
    });
}

// Typed from 00aad6b0
/// Unnamed (thiscall, three words, `this` not used): as `00aad500` for the first column of
/// matrices (`[k][0]`); the elements of the second column (`[k][1]`) are set to 0.0.
pub fn random_offsets_column(
    e: &mut Engine,
    _this: Ptr,
    scale: f32,
    source: u32,
    destination: u32,
) {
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
                    let pointer = e
                        .call(FLOAT_VECTOR_POINTER, &args![to, outs + 0x10, row])
                        .u32();
                    let target = e.mem.u32(pointer).wrapping_add(column.wrapping_mul(4));
                    e.mem.set_u32(target, x87_store32(0.0));
                }
            },
        );
    });
}

// Typed from 00aad890
/// `FanGenCtlsGrpC::reflect` (thiscall, two words: the group and a table of 2x2 matrices). A
/// group of 5 or more asserts; nothing more happens while the set is not loaded. For `k` 0
/// and 1, `table[k][1]` is negated and `table[k][0]` becomes `2.0 * distribution[k] -
/// table[k][0]`.
pub fn reflect(e: &mut Engine, this: Ptr, group: i32, table: u32) {
    if group >= 5 {
        e.call(FR2_ASSERT, &args![FAN_CONTROLS_SOURCE, 0x275u32]);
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
            let result = e
                .call(MATRIX_TIMES_FLOAT, &args![second, negated, minus_one])
                .u32();
            e.call(MATRIX_ASSIGN, &args![second, result]);
            free_temporary(e, negated);
            let mean = distribution(this.addr(), group, k);
            let two = x87_quiet_bits(e.global(FLOAT_TWO));
            let twice = e.call(MATRIX_TIMES_FLOAT, &args![mean, doubled, two]).u32();
            let first = table_matrix(table, k, 0);
            let result = typed_call!(
                FAMILY,
                0x00aa_ed70,
                matrix_subtract(e, Ptr::new(twice), reflected, Ptr::new(first))
            );
            e.call(MATRIX_ASSIGN, &args![first, result]);
            free_temporary(e, reflected);
            free_temporary(e, doubled);
        }
    });
}

// Typed from 00aadac0
/// `FanGenCtlsGrpC::tween` (thiscall, six words: `first`, `second`, the weight `t` and three
/// tables of 2x2 matrices `a`, `b` and `out`). With `va` and `vb` the values of `a` and `b`,
/// the wanted value is `vb` for `t < 0`, `va` for `t > 1` and `va * t + (1 - t) * vb`
/// otherwise (and for NaN). `out[first][second]` becomes `a * t + b * (1 - t)`, then the
/// wanted value is set on `out`.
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
    let value_a = x87_store32(f64::from(typed_call!(
        FAMILY,
        0x00aa_c3f0,
        table_value(e, this, 0, first, second, a)
    )));
    let value_b = x87_store32(f64::from(typed_call!(
        FAMILY,
        0x00aa_c3f0,
        table_value(e, this, 0, first, second, b)
    )));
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
        let sum = locals.addr() + 0x40;
        let from_b = table_matrix(b, first as u32, second as u32);
        let part_b = e
            .call(MATRIX_TIMES_FLOAT, &args![from_b, scaled_b, complement])
            .u32();
        let from_a = table_matrix(a, first as u32, second as u32);
        let part_a = e
            .call(
                MATRIX_TIMES_FLOAT,
                &args![from_a, scaled_a, x87_quiet_bits(t)],
            )
            .u32();
        let total = e.call(MATRIX_SUM, &args![part_a, sum, part_b]).u32();
        let target = table_matrix(out, first as u32, second as u32);
        e.call(MATRIX_ASSIGN, &args![target, total]);
        free_temporary(e, sum);
        free_temporary(e, scaled_a);
        free_temporary(e, scaled_b);
    });
    typed_call!(
        FAMILY,
        0x00aa_c820,
        set_table_value(
            e,
            this,
            0,
            first,
            second,
            f32::from_bits(x87_quiet_bits(wanted)),
            out
        )
    );
}

// Typed from 00aae200
/// Unnamed: the linear control vector's `erase(first, last)` (thiscall, five words: the
/// result iterator and the two iterators). Both pointers are checked to lie in the vector.
/// When they differ, the controls from `last` on are assigned down to `first`, the controls
/// past the new end are destroyed and the end moves. The result is the iterator at `first`.
/// Returns `result`.
pub fn control_erase(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    _unused_2: u32,
    first: u32,
    _unused_4: u32,
    last: u32,
) -> Ptr {
    let vector = this.addr();
    e.with_stack(0x10, |e, iterators| {
        let first_iterator = iterators.addr();
        let last_iterator = iterators.addr() + 8;
        let first_proxy = checked_iterator(e, vector, first);
        e.mem.set_u32(first_iterator, first_proxy);
        e.mem.set_u32(first_iterator + 4, first);
        let last_proxy = checked_iterator(e, vector, last);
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
            // The three tag words are bytes the callee never reads.
            let new_last = typed_call!(
                FAMILY,
                0x00aa_f750,
                control_move_range(e, last, end, first, 0, 0, 0)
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

// Typed from 00aaecb0
/// Unnamed: the linear control iterator's `+=` (thiscall, the count). A null proxy fails a
/// check; the moved pointer must lie within the container or the check fails. The pointer
/// (+4) moves. Returns `this`.
pub fn control_advance(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    let iterator = this.addr();
    let container = |e: &mut Engine| {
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

// Typed from 00aaef90
/// `FR2MatrixVTC<float>::operator-=` (thiscall, the other matrix). Matrices of different
/// sizes assert. Iterators over this and the other walk until either reaches its end, each
/// element of this losing the other's, both advancing. Returns `this`.
pub fn matrix_subtract_assign(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let a = this.addr();
    let b = other.addr();
    if e.mem.u32(a + MATRIX_ROWS) != e.mem.u32(b + MATRIX_ROWS)
        || e.mem.u32(a + MATRIX_COLUMNS) != e.mem.u32(b + MATRIX_COLUMNS)
    {
        e.call(FR2_ASSERT, &args![MATRIX_SOURCE, 0x29eu32]);
    }
    e.with_stack(0x20, |e, locals| {
        let at_a = locals.addr();
        let at_b = locals.addr() + 8;
        let end_a = locals.addr() + 0x10;
        let end_b = locals.addr() + 0x18;
        let first = e.mem.u32(a + VECTOR_FIRST);
        e.call(MAKE_ITERATOR, &args![at_a, first, a]);
        e.call(MATRIX_CONST_BEGIN, &args![b, at_b]);
        loop {
            let last = e.mem.u32(a + VECTOR_LAST);
            let proxy = checked_iterator(e, a, last);
            e.mem.set_u32(end_a, proxy);
            e.mem.set_u32(end_a + 4, last);
            if e.call(ITERATORS_DIFFER, &args![at_a, end_a]).u8() == 0 {
                break;
            }
            let last = e.mem.u32(b + VECTOR_LAST);
            let proxy = checked_iterator(e, b, last);
            e.mem.set_u32(end_b, proxy);
            e.mem.set_u32(end_b + 4, last);
            if e.call(ITERATORS_DIFFER, &args![at_b, end_b]).u8() == 0 {
                break;
            }
            let target = e.call(DEREFERENCE_CHECKED, &args![at_a]).u32();
            let source = e.call(DEREFERENCE_CHECKED, &args![at_b]).u32();
            let difference = x87_sub(x87_m32(e.mem.u32(target)), x87_load32(e.mem.u32(source)));
            e.mem.set_u32(target, x87_store32(difference));
            e.call(PRE_INCREMENT, &args![at_a]);
            e.call(PRE_INCREMENT, &args![at_b]);
        }
    });
    this
}

// Typed from 00aaf110
/// Unnamed: a block of this matrix (thiscall, five words: the result, the first row and
/// column, the row and column counts). The "below 0" checks are unsigned (they never
/// assert); a block past the matrix asserts. A temporary of `rows x columns` zeros gets each
/// row's `columns` floats copied; the result is copy-constructed from it and it is destroyed.
/// Returns `result`.
#[allow(unused_comparisons, clippy::absurd_extreme_comparisons)]
pub fn matrix_block(
    e: &mut Engine,
    this: Ptr,
    result: u32,
    row: u32,
    column: u32,
    rows: u32,
    columns: u32,
) -> u32 {
    let matrix = this.addr();
    if column < 0 || row < 0 {
        e.call(FR2_ASSERT, &args![MATRIX_SOURCE, 0x425u32]);
    }
    if column.wrapping_add(columns) > e.mem.u32(matrix + MATRIX_COLUMNS)
        || row.wrapping_add(rows) > e.mem.u32(matrix + MATRIX_ROWS)
    {
        e.call(FR2_ASSERT, &args![MATRIX_SOURCE, 0x427u32]);
    }
    e.with_stack(0x30, |e, locals| {
        let block = locals.addr();
        let out_source = locals.addr() + 0x20;
        let out_block = locals.addr() + 0x28;
        e.call(VECTOR_CONSTRUCT, &args![block]);
        e.mem.set_u32(block + MATRIX_ROWS, rows);
        e.mem.set_u32(block + MATRIX_COLUMNS, columns);
        e.call(
            VECTOR_RESIZE_WITH,
            &args![block, columns.wrapping_mul(rows), x87_store32(0.0)],
        );
        if rows > 0 && columns > 0 {
            let mut index = 0u32;
            while index < e.mem.u32(block + MATRIX_ROWS) {
                let width = e.mem.u32(block + MATRIX_COLUMNS);
                let pointer = e
                    .call(
                        FLOAT_VECTOR_POINTER,
                        &args![matrix, out_source, index.wrapping_add(row)],
                    )
                    .u32();
                let source = e.mem.u32(pointer).wrapping_add(column.wrapping_mul(4));
                let pointer = e
                    .call(FLOAT_VECTOR_POINTER, &args![block, out_block, index])
                    .u32();
                let destination = e.mem.u32(pointer);
                e.call(MEMCPY, &args![destination, source, width.wrapping_shl(2)]);
                index = index.wrapping_add(1);
            }
        }
        e.call(MATRIX_COPY, &args![result, block]);
        e.call(MATRIX_DESTRUCT, &args![block]);
    });
    result
}

// Typed from 00aaf2b0
/// Unnamed (cdecl: the result, a 2x2 float matrix and a 2-vector): the product
/// `(m0 * v0 + m1 * v1, m2 * v0 + m3 * v1)`, each sum stored as a float. Returns `result`.
pub fn matrix_times_vector(e: &mut Engine, result: u32, matrix: u32, vector: u32) -> u32 {
    let m = |e: &Engine, i: u32| e.mem.u32(matrix.wrapping_add(4 * i));
    let v = |e: &Engine, i: u32| e.mem.u32(vector.wrapping_add(4 * i));
    let first = x87_add(
        x87_mul(x87_load32(m(e, 0)), x87_m32(v(e, 0))),
        x87_mul(x87_load32(m(e, 1)), x87_m32(v(e, 1))),
    );
    let first = x87_store32(first);
    let second = x87_add(
        x87_mul(x87_load32(m(e, 2)), x87_m32(v(e, 0))),
        x87_mul(x87_load32(m(e, 3)), x87_m32(v(e, 1))),
    );
    let second = x87_store32(second);
    e.mem.set_u32(result, x87_quiet_bits(first));
    e.mem
        .set_u32(result.wrapping_add(4), x87_quiet_bits(second));
    result
}

// Typed from 00aaf330
/// Unnamed (cdecl: the result and two matrices): `top` stacked on `bottom`. When both are
/// empty the result is an empty 0 x 0 matrix; when one is empty the result is a copy of the
/// other. Otherwise different column counts assert, and a temporary of the summed rows gets
/// `top`'s floats at its start and `bottom`'s from row `rows(top)`; the result is
/// copy-constructed from it and it is destroyed. Returns `result`.
pub fn matrix_stack(e: &mut Engine, result: u32, top: u32, bottom: u32) -> u32 {
    let empty = |e: &Engine, m: u32| {
        e.mem.u32(m.wrapping_add(MATRIX_ROWS)) == 0
            || e.mem.u32(m.wrapping_add(MATRIX_COLUMNS)) == 0
    };
    let top_empty = empty(e, top);
    let bottom_empty = empty(e, bottom);
    if top_empty && bottom_empty {
        e.call(VECTOR_CONSTRUCT, &args![result]);
        e.mem.set_u32(result.wrapping_add(MATRIX_ROWS), 0);
        e.mem.set_u32(result.wrapping_add(MATRIX_COLUMNS), 0);
        let count = e
            .mem
            .u32(result.wrapping_add(MATRIX_COLUMNS))
            .wrapping_mul(e.mem.u32(result.wrapping_add(MATRIX_ROWS)));
        e.call(VECTOR_RESIZE_WITH, &args![result, count, x87_store32(0.0)]);
        return result;
    }
    if top_empty {
        e.call(MATRIX_COPY, &args![result, bottom]);
        return result;
    }
    if bottom_empty {
        e.call(MATRIX_COPY, &args![result, top]);
        return result;
    }
    if e.mem.u32(top.wrapping_add(MATRIX_COLUMNS)) != e.mem.u32(bottom.wrapping_add(MATRIX_COLUMNS))
    {
        e.call(FR2_ASSERT, &args![MATRIX_SOURCE, 0x4feu32]);
    }
    let columns = e.mem.u32(top.wrapping_add(MATRIX_COLUMNS));
    let top_rows = e.mem.u32(top.wrapping_add(MATRIX_ROWS));
    let bottom_rows = e.mem.u32(bottom.wrapping_add(MATRIX_ROWS));
    e.with_stack(0x30, |e, locals| {
        let stacked = locals.addr();
        let out_bottom = locals.addr() + 0x20;
        let out_stacked = locals.addr() + 0x28;
        e.call(VECTOR_CONSTRUCT, &args![stacked]);
        e.mem
            .set_u32(stacked + MATRIX_ROWS, top_rows.wrapping_add(bottom_rows));
        e.mem.set_u32(stacked + MATRIX_COLUMNS, columns);
        let count = e
            .mem
            .u32(stacked + MATRIX_COLUMNS)
            .wrapping_mul(e.mem.u32(stacked + MATRIX_ROWS));
        e.call(VECTOR_RESIZE_WITH, &args![stacked, count, x87_store32(0.0)]);
        let rows = e.mem.u32(top.wrapping_add(MATRIX_ROWS));
        let width = e.mem.u32(top.wrapping_add(MATRIX_COLUMNS));
        let source = e.call(MATRIX_FLOAT_AT, &args![top, 0u32]).u32();
        let destination = e.call(MATRIX_FLOAT_AT, &args![stacked, 0u32]).u32();
        e.call(
            MEMCPY,
            &args![
                destination,
                source,
                rows.wrapping_mul(width).wrapping_shl(2)
            ],
        );
        let rows = e.mem.u32(bottom.wrapping_add(MATRIX_ROWS));
        let width = e.mem.u32(bottom.wrapping_add(MATRIX_COLUMNS));
        let pointer = e
            .call(FLOAT_VECTOR_POINTER, &args![bottom, out_bottom, 0u32])
            .u32();
        let source = e.mem.u32(pointer);
        let offset = e.mem.u32(top.wrapping_add(MATRIX_ROWS));
        let pointer = e
            .call(FLOAT_VECTOR_POINTER, &args![stacked, out_stacked, offset])
            .u32();
        let destination = e.mem.u32(pointer);
        e.call(
            MEMCPY,
            &args![
                destination,
                source,
                rows.wrapping_mul(width).wrapping_shl(2)
            ],
        );
        e.call(MATRIX_COPY, &args![result, stacked]);
        e.call(MATRIX_DESTRUCT, &args![stacked]);
    });
    result
}

/// One control assigned from another: the matrix (`006581e0`) and the label (`0044a580` with
/// offset 0 and `npos`).
fn assign_control(e: &mut Engine, destination: u32, source: u32) {
    e.call(MATRIX_ASSIGN, &args![destination, source]);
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
/// Unnamed (cdecl: first, last and a control): assigns the control to each control from
/// `first` to `last` (matrix `006581e0`, label `0044a580`).
pub fn control_assign_range(e: &mut Engine, first: u32, last: u32, value: u32) {
    let mut element = first;
    while element != last {
        assign_control(e, element, value);
        element = element.wrapping_add(CONTROL_SIZE);
    }
}

// Typed from 00aaf750
/// Unnamed (cdecl, six words: first, last, destination and three tag words it does not read):
/// assigns the controls from `first` to `last` to those from `destination` on, in order.
/// Returns the destination's end, `destination + (last - first) / 0x3C * 0x3C` (a signed
/// division).
pub fn control_move_range(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let end = ((last.wrapping_sub(first) as i32 / CONTROL_SIZE as i32) as u32)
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

// Typed from 00aaf860
/// Unnamed (cdecl, six words: first, last, end and three tag bytes, of which only the first is
/// read): the controls' backward copy through `00aaf9a0` with the first tag byte, a byte of
/// its own and 0. Answers what `00aaf9a0` answers (left in `EAX`).
pub fn control_copy_backward_range(
    e: &mut Engine,
    first: u32,
    last: u32,
    end: u32,
    tag: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    // The second tag pushed is an uninitialized stack byte; `00aaf9a0` reads none of the three.
    e.call(
        CONTROL_COPY_BACKWARD,
        &args![first, last, end, tag & 0xff, 0u32, 0u32],
    )
    .u32()
}
