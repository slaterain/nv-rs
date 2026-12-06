//! SpeedTreeRT's branch builder (the Xbox PDB unit `SpeedTree/branch`): the `CVec3` and `CRotTransform` maths it
//! uses, `CIdvBranch` (its construction and destruction, the vertices, the rings, the flares, the
//! buds and the leaves) and the `std::vector` code that lives in this unit.
//!
//! The objects stay in guest memory where the game made them. The PC's `std::vector` is 0x18 bytes
//! (the checked-iterator proxy at `+0`, the first, last and end pointers at `+0xc`, `+0x10`,
//! `+0x14`), so every class that holds one is 8 bytes larger per vector than the Xbox PDB says.
//! Locals whose address the exe passes to a callee are kept in a frame of the translation's layout.
//!
//! The x87 steps go through engine-core's x87 helpers, in the exe's order, each rounded at the
//! running thread's precision (24 bits on main, 53 on the others) and stored as a float where the
//! exe stores one. A float the exe copies through the x87 stack is quieted.

use super::{frondengine, geometry, idv_random, spline, FAMILY};
use crate::{crt, scene};
use engine_core::abi::OneWord;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

pub(super) const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `_invalid_parameter_noinfo`: where the checked `std::vector` code goes on a bad index.
pub(super) const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// The C runtime's `cos`, `sin`, `acos` (all `cdecl`, one double), `pow` (base, exponent) and the
/// `fabs`-style helper `00ec6cde`; `sqrt`, `_ftol2`, `rand` and `memcpy` are the crt family's.
const COS: u32 = 0x00ec_9f30;
const SIN: u32 = 0x00ec_a060;
const ACOS: u32 = 0x00ec_a190;
const POW: u32 = 0x00ec_9ac0;
const ABSOLUTE_VALUE: u32 = 0x00ec_6cde;
/// The static generator (`CIdvBranch::m_cRandom`, Xbox PDB).
const RANDOM_GENERATOR: Ptr = Ptr::new(0x011f_8c05);
/// The frond engine (`011f8c00`) and what the branch asks it: whether it builds a frond guide and
/// from which level (a flag and a level getter), and the guide's begin, point and end.
const FROND_ENGINE: u32 = 0x011f_8c00;

/// `CIdvBranch`'s statics (Xbox PDB names): `m_pLeafInfo`, the blossom and other leaf texture
/// indices, `m_vBranchInfo`, `m_vLocalLeaves`, the bud axis, the angle period and the ring angle
/// offset; the running branch counter, the up vector, the wind blend flag and the expand flag.
const LEAF_INFO: u32 = 0x011f_8bf4;
const BLOSSOM_INDICES: u32 = 0x011f_8c68;
const NON_BLOSSOM_INDICES: u32 = 0x011f_8c18;
const BRANCH_INFO_LIST: u32 = 0x011f_8c50;
const LOCAL_LEAVES: u32 = 0x011f_8c80;
const BUD_AXIS: u32 = 0x011f_8c40;
const ANGLE_PERIOD: u32 = 0x011f_8c14;
const RING_ANGLE_OFFSET: u32 = 0x011f_8c30;
const BRANCH_COUNTER: u32 = 0x011f_8bfc;
const UP_VECTOR: u32 = 0x011f_8c08;
const WIND_BLEND_FLAG: u32 = 0x011f_8c04;
const EXPAND_LAST_FLAG: u32 = 0x011a_d148;
/// The level whose branches take a fresh wind group (a global word).
const LEVEL_MARKER: u32 = 0x011a_d14c;
/// The double the rotations divide an angle by (degrees per radian).
const ANGLE_DIVISOR: u32 = 0x010a_4d90;
/// The exe's constants these functions read from memory (doubles unless said): -1, 1 (a float
/// and a double), 0, 0.5, 90, the bud's random angle range (floats), the bud's minimum length
/// (float), the bud's Y angle (float), the leaf textures' random ranges (floats), the shade
/// scale (float), the flare limit (float), the radius cap scale (float), the near-zero length,
/// the colour scale, the `rand` divisor and the child spread factors (floats).
const MINUS_ONE: u32 = 0x0101_a6b0;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const ONE: u32 = 0x0101_2070;
const ZERO: u32 = 0x0101_2060;
const HALF: u32 = 0x0101_1588;
const NINETY: u32 = 0x0106_6808;
const BUD_ANGLE_LOW: u32 = 0x010a_54a0;
const BUD_ANGLE_HIGH: u32 = 0x0106_b158;
const BUD_MINIMUM: u32 = 0x0101_3ea4;
const BUD_Y_ANGLE: u32 = 0x0103_4294;
const BLOSSOM_RANGE: u32 = 0x0101_7130;
const LEAF_RANGE: u32 = 0x0108_cb00;
const TEXTURE_RANGE: u32 = 0x0102_2958;
const SHADE_SCALE: u32 = 0x010a_5498;
const FLARE_LIMIT: u32 = 0x010a_5494;
const RADIUS_CAP: u32 = 0x010a_549c;
const NEAR_ZERO: u32 = 0x0103_0f28;
const COLOR_SCALE: u32 = 0x0101_e568;
const RAND_DIVISOR: u32 = 0x0102_9790;
const FIRST_CHILD_HIGH: u32 = 0x0101_ffc0;
const FIRST_CHILD_LOW: u32 = 0x0101_9de0;
const RESEED_RANGE: u32 = 0x0101_6410;

/// `CIdvBranch` (Xbox PDB; the PC offsets after the children vector are 8 higher): the parent, the
/// percent of the parent, the children vector, the vertices and their count, the cross-section
/// segments (a word), the starting offset, the volume and the flare vector.
const PARENT: u32 = 0x00;
const PERCENT_OF_PARENT: u32 = 0x04;
const CHILDREN: u32 = 0x08;
const VERTICES: u32 = 0x20;
const VERTEX_COUNT: u32 = 0x24;
const SEGMENTS: u32 = 0x28;
const STARTING_OFFSET: u32 = 0x2c;
const VOLUME: u32 = 0x30;
const FUZZY_VOLUME: u32 = 0x34;
const FLARES: u32 = 0x38;
/// `SIdvBranchVertex` (Xbox PDB), 0x48 bytes: the direction, the position, the radius, the
/// transform (nine floats), the running length and the wind weight.
const VERTEX_SIZE: u32 = 0x48;
const POSITION: u32 = 0x0c;
const RADIUS: u32 = 0x18;
const TRANSFORM: u32 = 0x1c;
const RUNNING_LENGTH: u32 = 0x40;
const WIND_WEIGHT: u32 = 0x44;
/// The `std::vector` fields.
const FIRST: u32 = 0x0c;
const LAST: u32 = 0x10;
const END: u32 = 0x14;

/// `FLD dword`: a float in memory as the x87 value.
#[inline]
pub(super) fn ld(e: &Engine, at: u32) -> f64 {
    x87_load32(e.mem.u32(at))
}

/// A float in memory as the memory operand of an x87 arithmetic instruction.
#[inline]
pub(super) fn m32(e: &Engine, at: u32) -> f64 {
    x87_m32(e.mem.u32(at))
}

/// `FSTP dword`: the x87 value stored as a float.
#[inline]
pub(super) fn st(e: &mut Engine, at: u32, value: f64) {
    e.mem.set_u32(at, x87_store32(value));
}

/// The float an `FSTP dword` leaves.
#[inline]
pub(super) fn narrow(value: f64) -> f32 {
    f32::from_bits(x87_store32(value))
}

/// A float local as the x87 value it holds.
#[inline]
pub(super) fn wide(value: f32) -> f64 {
    f64::from(value)
}

/// `FLD dword; FSTP dword`: a float copied through the x87 stack (a signalling NaN quieted).
#[inline]
pub(super) fn copy_float(e: &mut Engine, to: u32, from: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

/// `MOV` and `MOVSD` word copies.
#[inline]
pub(super) fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// A word read as a signed integer (the same bits).
#[inline]
fn signed(value: u32) -> i32 {
    i32::from_ne_bytes(value.to_ne_bytes())
}

/// A signed integer as its word (the same bits).
#[inline]
fn unsigned(value: i32) -> u32 {
    u32::from_ne_bytes(value.to_ne_bytes())
}

/// The low word of an integer, as the exe stores a `WORD`.
#[allow(clippy::cast_possible_truncation)]
#[inline]
fn low16(value: u32) -> u16 {
    value as u16
}

/// The low byte of a word, as the exe stores a `BYTE`.
#[allow(clippy::cast_possible_truncation)]
#[inline]
fn low8(value: u32) -> u8 {
    value as u8
}

/// An element count of the `std::vector` at `vector` whose elements are `size` bytes: `(last -
/// first) / size` by the compiler's signed `IDIV` (an arithmetic shift for a power of two).
#[inline]
pub(super) fn vector_len(e: &Engine, vector: u32, size: i32) -> u32 {
    let bytes = e
        .mem
        .u32(vector.wrapping_add(LAST))
        .wrapping_sub(e.mem.u32(vector.wrapping_add(FIRST))) as i32;
    if size.count_ones() == 1 {
        (bytes >> size.trailing_zeros()) as u32
    } else {
        (bytes / size) as u32
    }
}

/// The checked `operator[]`: element `index`'s address, after the invalid-parameter call when the
/// index is not below the count.
#[inline]
pub(super) fn vector_at(e: &mut Engine, vector: u32, index: u32, size: u32) -> u32 {
    if index >= vector_len(e, vector, size as i32) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    index
        .wrapping_mul(size)
        .wrapping_add(e.mem.u32(vector.wrapping_add(FIRST)))
}

/// A checked iterator at `position` of the vector at `vector`: the invalid-parameter call unless
/// the vector exists and `first <= position <= last`; the vector's proxy, which the iterator holds.
#[inline]
pub(super) fn checked_iterator(e: &mut Engine, vector: u32, position: u32) -> u32 {
    if vector == 0
        || e.mem.u32(vector.wrapping_add(FIRST)) > position
        || position > e.mem.u32(vector.wrapping_add(LAST))
    {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(vector)
}

/// `std::vector::push_back` for word elements: the element constructed at the end by `construct`
/// and the end advanced, or the checked insert `insert` at the end when there is no spare room
/// (its result iterator in an 8-byte local).
fn push_word_element(e: &mut Engine, vector: u32, value: u32) {
    let size = vector_len(e, vector, 4);
    let capacity = if e.mem.u32(vector.wrapping_add(FIRST)) == 0 {
        0
    } else {
        let bytes = e
            .mem
            .u32(vector.wrapping_add(END))
            .wrapping_sub(e.mem.u32(vector.wrapping_add(FIRST))) as i32;
        (bytes >> 2) as u32
    };
    let last = e.mem.u32(vector.wrapping_add(LAST));
    if size < capacity {
        typed_call!(
            FAMILY,
            0x00b3_6b10,
            super::run_00b32410::word_fill_n(e, last, 1u32, value)
        );
        e.mem
            .set_u32(vector.wrapping_add(LAST), last.wrapping_add(4));
    } else {
        let proxy = checked_iterator(e, vector, last);
        e.with_stack(8, |e, out| {
            typed_call!(
                FAMILY,
                0x00b1_56b0,
                super::flare_vectors::insert_word(
                    e,
                    Ptr::new(vector),
                    out,
                    proxy,
                    last,
                    Ptr::new(value)
                )
            );
        });
    }
}

/// `[m_pLeafInfo]`, read afresh each time as the exe does.
#[inline]
fn leaf_info(e: &Engine) -> u32 {
    e.mem.u32(LEAF_INFO)
}

/// `_ftol2` of an x87 value (the crt family's), its low word.
#[inline]
pub(super) fn ftol(e: &mut Engine, value: f64) -> i32 {
    let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value));
    signed(crt::low_word(whole))
}

/// `FISTP qword` under the truncating rounding control, its low word: what `(unsigned)value`
/// reads (the integer indefinite has a zero low word).
#[inline]
pub(super) fn truncate_low(value: f64) -> u32 {
    crate::pathing::low_word(engine_core::x87::fistp_chop64(value))
}

/// `trig(angle / divisor)` as the rotations compute it: `FLD angle; FDIV qword divisor` stored as a
/// float, passed as a double to `cos` or `sin`, the result stored as a float.
pub(super) fn scaled_trig(e: &mut Engine, function: u32, angle: f32) -> f32 {
    let divisor = double(e, ANGLE_DIVISOR);
    let argument = narrow(x87_div(x87_load32(angle.to_bits()), divisor));
    e.call(function, &args![wide(argument)]).f32()
}

/// Draws a float from the branch builder's shared generator.
fn uniform(e: &mut Engine, low: f32, high: f32) -> f32 {
    typed_call!(
        FAMILY,
        0x00b3_f130,
        idv_random::cidv_random_get_uniform(e, RANDOM_GENERATOR, low, high)
    )
}

/// `CIdvBezierSpline::Evaluate` at `t`: the value the exe keeps on the x87 stack.
#[inline]
fn spline_value(e: &mut Engine, spline: u32, t: f32) -> f64 {
    wide(typed_call!(
        FAMILY,
        0x00b3_7ad0,
        spline::cidv_bezier_spline_evaluate(e, Ptr::new(spline), x87_quiet(t))
    ))
}

/// A double the exe reads from memory (as `FMUL qword` and the like read it).
#[inline]
fn double(e: &Engine, at: u32) -> f64 {
    e.mem.f64(at)
}

// Typed from 00b10dc0
/// `CIdvBranch::CIdvBranch` (Xbox PDB; `thiscall(this, parent)`): the parent, a zero percent, the
/// children vector (`00b1e3e0`), no vertices, the vertex count and the starting offset -1, no
/// segments, zero volumes and the flare vector (`00b31270`). Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr, parent: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(PARENT), parent.addr());
    e.mem.set_u32(base.wrapping_add(PERCENT_OF_PARENT), 0);
    typed_call!(
        FAMILY,
        0x00b1_e3e0,
        super::vector_storage::construct_triples(e, Ptr::new(base.wrapping_add(CHILDREN)))
    );
    e.mem.set_u32(base.wrapping_add(VERTICES), 0);
    e.mem.set_u32(base.wrapping_add(VERTEX_COUNT), u32::MAX);
    e.mem.set_u16(base.wrapping_add(SEGMENTS), 0);
    e.mem.set_u32(base.wrapping_add(STARTING_OFFSET), u32::MAX);
    e.mem.set_u32(base.wrapping_add(VOLUME), 0);
    e.mem.set_u32(base.wrapping_add(FUZZY_VOLUME), 0);
    typed_call!(
        FAMILY,
        0x00b3_1270,
        super::strip_vectors::construct_rows(e, Ptr::new(base.wrapping_add(FLARES)))
    );
    this
}

// Typed from 00b10e90
/// `CIdvBranch::~CIdvBranch` (Xbox PDB): frees the vertices, destroys and frees each child branch
/// (clearing its pointer), then empties the flare vector (`00b15600`) and frees its proxy, and
/// tears down the children vector (`00b1fca0`) and frees its proxy.
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let vertices = e.mem.u32(base.wrapping_add(VERTICES));
    e.call(OPERATOR_DELETE, &args![vertices]);
    e.mem.set_u32(base.wrapping_add(VERTICES), 0);
    let children = base.wrapping_add(CHILDREN);
    let mut index = 0u32;
    while index < vector_len(e, children, 0x0c) {
        let entry = vector_at(e, children, index, 0x0c);
        let child = e.mem.u32(entry.wrapping_add(8));
        if child != 0 {
            typed_call!(FAMILY, 0x00b1_0e90, destruct(e, Ptr::new(child)));
            e.call(OPERATOR_DELETE, &args![child]);
        }
        let entry = vector_at(e, children, index, 0x0c);
        e.mem.set_u32(entry.wrapping_add(8), 0);
        index += 1;
    }
    let flares = base.wrapping_add(FLARES);
    typed_call!(FAMILY, 0x00b1_5600, clear_flares(e, Ptr::new(flares)));
    let flare_proxy = e.mem.u32(flares);
    e.call(OPERATOR_DELETE, &args![flare_proxy]);
    typed_call!(
        FAMILY,
        0x00b1_fca0,
        super::vector_storage::tidy_triples(e, Ptr::new(OneWord::one_word(children)))
    );
    let children_proxy = e.mem.u32(children);
    e.call(OPERATOR_DELETE, &args![children_proxy]);
}

// Typed from 00b12720
/// `CVec3::AngleBetween` (Xbox PDB): the arc cosine of the dot product (`00b2a180`) of `this` and
/// `other`, clamped to [-1, 1] first (a NaN is not clamped; the low bound is the float at
/// `01012054`).
pub fn angle_between(e: &mut Engine, this: Ptr, other: Ptr) -> f32 {
    let mut cosine = typed_call!(
        FAMILY,
        0x00b2_a180,
        super::frond_leaf_geometry::dot(e, this, other)
    );
    if wide(cosine) < double(e, MINUS_ONE) {
        cosine = f32::from_bits(x87_quiet_bits(e.mem.u32(MINUS_ONE_FLOAT)));
    }
    if wide(cosine) > double(e, ONE) {
        cosine = 1.0;
    }
    e.call(ACOS, &args![wide(cosine)]).f32()
}

// Typed from 00b12790
/// `CVec3::Normalize` (Xbox PDB): `this` scaled by `1 / sqrt(x*x + y*y + z*z)`, the sum, the root
/// and the reciprocal each stored as a float (a zero vector gives infinities and NaNs as the exe's).
pub fn normalize(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let square = |e: &Engine, at: u32| x87_mul(ld(e, at), m32(e, at));
    let sum = narrow(x87_add(
        x87_add(square(e, base), square(e, base.wrapping_add(4))),
        square(e, base.wrapping_add(8)),
    ));
    let root = narrow(typed_call!(
        crt::FAMILY,
        0x00ec_6054,
        crt::math::sqrt(e, wide(sum))
    ));
    let inverse = wide(narrow(x87_div(1.0, wide(root))));
    for at in [base, base.wrapping_add(4), base.wrapping_add(8)] {
        st(e, at, x87_mul(ld(e, at), inverse));
    }
}

// Typed from 00b12810
/// `CVec3::operator%` (Xbox PDB): the cross product of `this` and `other` into `out`, all three
/// components computed before any is stored. Returns `out`.
pub fn cross(e: &mut Engine, this: Ptr, out: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    // `FLD other[i]; FMUL this[j]`, then `FSUBRP`.
    let product =
        |e: &Engine, i: u32, j: u32| x87_mul(ld(e, o.wrapping_add(i)), m32(e, t.wrapping_add(j)));
    let x = x87_sub(product(e, 8, 4), product(e, 4, 8));
    let y = x87_sub(product(e, 0, 8), product(e, 8, 0));
    let z = x87_sub(product(e, 4, 0), product(e, 0, 4));
    let to = out.addr();
    st(e, to, x);
    st(e, to.wrapping_add(4), y);
    st(e, to.wrapping_add(8), z);
    out
}

// Typed from 00b12890
/// `CVec3::operator*` by a matrix (Xbox PDB): component `j` of `out` is
/// `(this[0] * m[j] + this[1] * m[3 + j]) + this[2] * m[6 + j]`. Returns `out`.
pub fn vector_times_matrix(e: &mut Engine, this: Ptr, out: Ptr, matrix: Ptr) -> Ptr {
    let (t, m) = (this.addr(), matrix.addr());
    let mut result = [0.0f64; 3];
    for (j, slot) in (0u32..).zip(result.iter_mut()) {
        // `FLD matrix[..]; FMUL this[..]`, two `FADDP`.
        let product = |row: u32, lane: u32| {
            x87_mul(
                ld(e, m.wrapping_add(row + 4 * j)),
                m32(e, t.wrapping_add(lane)),
            )
        };
        *slot = x87_add(product(0x18, 8), x87_add(product(0x0c, 4), product(0, 0)));
    }
    for (j, value) in (0u32..).zip(result) {
        st(e, out.addr().wrapping_add(4 * j), value);
    }
    out
}

/// The nine floats of a matrix as x87 values: loaded (`FLD dword`, a signalling NaN quieted) or,
/// with `operand`, as the memory operands of `FMUL` (a signalling NaN still signalling, for the
/// x87's choice between two NaNs).
fn matrix(e: &Engine, base: u32, operand: bool) -> [f64; 9] {
    let mut m = [0.0; 9];
    for (i, slot) in (0u32..).zip(m.iter_mut()) {
        let at = base.wrapping_add(4 * i);
        *slot = if operand { m32(e, at) } else { ld(e, at) };
    }
    m
}

// Typed from 00b12940
/// `CRotTransform::operator*` (Xbox PDB): `this * other`, built in an identity temporary
/// (`00b12af0`) and copied to `out`. Returns `out`.
pub fn matrix_product(e: &mut Engine, this: Ptr, out: Ptr, other: Ptr) -> Ptr {
    e.with_stack(0x24, |e, temp| {
        typed_call!(FAMILY, 0x00b1_2af0, identity(e, temp));
        // `FLD this[..]; FMUL other[..]`.
        let a = matrix(e, this.addr(), false);
        let b = matrix(e, other.addr(), true);
        for (row, offset_row) in (0..3usize).zip([0u32, 12, 24]) {
            for (col, offset_col) in (0..3usize).zip([0u32, 4, 8]) {
                let value = x87_add(
                    x87_add(
                        x87_mul(a[3 * row], b[col]),
                        x87_mul(a[3 * row + 1], b[3 + col]),
                    ),
                    x87_mul(a[3 * row + 2], b[6 + col]),
                );
                let at = temp.addr() + offset_row + offset_col;
                st(e, at, value);
            }
        }
        copy_words(e, out.addr(), temp.addr(), 9);
    });
    out
}

// Typed from 00b12af0
/// `CRotTransform::CRotTransform` (Xbox PDB): the identity. Returns `this`.
pub fn identity(e: &mut Engine, this: Ptr) -> Ptr {
    for i in 0..9u32 {
        let value: f32 = if i % 4 == 0 { 1.0 } else { 0.0 };
        e.mem.set_f32(this.addr().wrapping_add(4 * i), value);
    }
    this
}

// Typed from 00b12b50
/// `CRotTransform::operator*` by a vector (Xbox PDB): component `j` of `out` is
/// `(other[0] * this[3j] + other[1] * this[3j + 1]) + other[2] * this[3j + 2]`. Returns `out`.
pub fn matrix_times_vector(e: &mut Engine, this: Ptr, out: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    let mut result = [0.0f64; 3];
    for (j, slot) in (0u32..).zip(result.iter_mut()) {
        // `FLD other[..]; FMUL this[..]`, two `FADDP`.
        let product = |lane: u32| {
            x87_mul(
                ld(e, o.wrapping_add(lane)),
                m32(e, t.wrapping_add(12 * j + lane)),
            )
        };
        *slot = x87_add(product(8), x87_add(product(4), product(0)));
    }
    for (j, value) in (0u32..).zip(result) {
        st(e, out.addr().wrapping_add(4 * j), value);
    }
    out
}

/// `this = rotation * this` through the matrix product (`00b12940`) into a temporary, then the
/// nine words copied back.
fn multiply_on_the_left(e: &mut Engine, this: Ptr, rotation: Ptr) {
    e.with_stack(0x24, |e, product| {
        typed_call!(
            FAMILY,
            0x00b1_2940,
            matrix_product(e, rotation, product, this)
        );
        copy_words(e, this.addr(), product.addr(), 9);
    });
}

// Typed from 00b12c00
/// `CRotTransform::RotateYZ` (Xbox PDB): `this = R * this` with
/// `R = [ca*cb, ca*sb, -sa; -sb, cb, 0; sa*cb, sa*sb, ca]`, `a` and `b` the angles divided by the
/// angle divisor (cosine before sine, `a` before `b`).
pub fn rotate_yz(e: &mut Engine, this: Ptr, angle_a: f32, angle_b: f32) {
    e.with_stack(0x24, |e, rotation| {
        typed_call!(FAMILY, 0x00b1_2af0, identity(e, rotation));
        let cos_a = scaled_trig(e, COS, angle_a);
        let sin_a = scaled_trig(e, SIN, angle_a);
        let cos_b = scaled_trig(e, COS, angle_b);
        let sin_b = scaled_trig(e, SIN, angle_b);
        let r = rotation.addr();
        let (ca, sa, cb, sb) = (wide(cos_a), wide(sin_a), wide(cos_b), wide(sin_b));
        st(e, r, x87_mul(ca, cb));
        st(e, r + 4, x87_mul(ca, sb));
        e.mem.set_f32(r + 8, -sin_a);
        e.mem.set_f32(r + 12, -sin_b);
        e.mem.set_f32(r + 16, cos_b);
        e.mem.set_f32(r + 20, 0.0);
        st(e, r + 24, x87_mul(sa, cb));
        st(e, r + 28, x87_mul(sa, sb));
        e.mem.set_f32(r + 32, cos_a);
        multiply_on_the_left(e, this, rotation);
    });
}

/// The rotation of `angle` about `axis` (`RotateAxis`, `RotateAxisFromIdentity`): the sine before
/// the cosine, `m = 1 - c`, and the nine entries in matrix order, each `m * a * b` plus `c` or
/// plus or minus a sine product.
fn axis_rotation(e: &mut Engine, angle: f32, axis: [f32; 3]) -> [f32; 9] {
    let s = scaled_trig(e, SIN, angle);
    let c = scaled_trig(e, COS, angle);
    let m = narrow(x87_sub(1.0, wide(c)));
    let [ax, ay, az] = axis.map(|v| wide(x87_quiet(v)));
    let (c, s, m) = (wide(c), wide(s), wide(m));
    let mm = |a: f64, b: f64| x87_mul(x87_mul(m, a), b);
    [
        narrow(x87_add(mm(ax, ax), c)),
        narrow(x87_add(mm(ax, ay), x87_mul(s, az))),
        narrow(x87_sub(mm(ax, az), x87_mul(s, ay))),
        narrow(x87_sub(mm(ax, ay), x87_mul(s, az))),
        narrow(x87_add(mm(ay, ay), c)),
        narrow(x87_add(mm(ay, az), x87_mul(s, ax))),
        narrow(x87_add(mm(ax, az), x87_mul(s, ay))),
        narrow(x87_sub(mm(ay, az), x87_mul(s, ax))),
        narrow(x87_add(mm(az, az), c)),
    ]
}

// Typed from 00b12d50
/// `CRotTransform::RotateAxis` (Xbox PDB): `this = R * this` with `R` the rotation of `angle` about
/// `(x, y, z)`, built in an identity temporary.
pub fn rotate_axis(e: &mut Engine, this: Ptr, angle: f32, x: f32, y: f32, z: f32) {
    e.with_stack(0x24, |e, rotation| {
        typed_call!(FAMILY, 0x00b1_2af0, identity(e, rotation));
        let values = axis_rotation(e, angle, [x, y, z]);
        for (i, value) in (0u32..).zip(values) {
            e.mem.set_f32(rotation.addr() + 4 * i, value);
        }
        multiply_on_the_left(e, this, rotation);
    });
}

// Typed from 00b12ec0
/// `CRotTransform::RotateAxisFromIdentity` (Xbox PDB): `this` the rotation of `angle` about
/// `(x, y, z)`.
pub fn rotate_axis_from_identity(e: &mut Engine, this: Ptr, angle: f32, x: f32, y: f32, z: f32) {
    let values = axis_rotation(e, angle, [x, y, z]);
    for (i, value) in (0u32..).zip(values) {
        e.mem.set_f32(this.addr().wrapping_add(4 * i), value);
    }
}

// Typed from 00b13000
/// `VecInterpolate` (Xbox PDB, `cdecl`): `out = a + (b - a) * t` through the difference
/// (`00b13040`), the scale and the sum. Returns `out`.
pub fn interpolate(e: &mut Engine, out: Ptr, a: Ptr, b: Ptr, t: f32) -> Ptr {
    e.with_stack(0x18, |e, frame| {
        let difference = frame;
        let scaled: Ptr = Ptr::new(frame.addr() + 0x0c);
        typed_call!(FAMILY, 0x00b1_3040, difference_of(e, b, difference, a));
        typed_call!(
            FAMILY,
            0x00b0_cff0,
            geometry::scale_vec3(e, difference, scaled, x87_quiet(t))
        );
        typed_call!(FAMILY, 0x00b0_cf90, geometry::add_vec3(e, a, out, scaled));
    });
    out
}

// Typed from 00b13040
/// The `CVec3` difference: `out = this - other` (`FLD other; FSUBR this`), all three computed
/// before any is stored. Returns `out`.
pub fn difference_of(e: &mut Engine, this: Ptr, out: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    let values = [0u32, 4, 8].map(|k| x87_sub(m32(e, t.wrapping_add(k)), ld(e, o.wrapping_add(k))));
    for (k, value) in (0u32..).zip(values) {
        st(e, out.addr().wrapping_add(4 * k), value);
    }
    out
}

// Typed from 00b130a0
/// `SIdvBranchVertex::SIdvBranchVertex` (Xbox PDB): zero direction and position (in the exe's
/// order), the identity transform (`00b12af0`). Returns `this`.
pub fn vertex_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for offset in [8, 4, 0, 0x14, 0x10, 0x0c] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    typed_call!(
        FAMILY,
        0x00b1_2af0,
        identity(e, Ptr::new(base.wrapping_add(TRANSFORM)))
    );
    this
}

// Typed from 00b134d0
/// `CRotTransform::RotateY` (Xbox PDB): `this = R * this` with `R = [c, 0, -s; 0, 1, 0; s, 0, c]`.
pub fn rotate_y(e: &mut Engine, this: Ptr, angle: f32) {
    e.with_stack(0x24, |e, rotation| {
        typed_call!(FAMILY, 0x00b1_2af0, identity(e, rotation));
        let cosine = scaled_trig(e, COS, angle);
        let sine = scaled_trig(e, SIN, angle);
        let r = rotation.addr();
        for (offset, value) in [
            (0, cosine),
            (4, 0.0),
            (8, -sine),
            (12, 0.0),
            (16, 1.0),
            (20, 0.0),
            (24, sine),
            (28, 0.0),
            (32, cosine),
        ] {
            e.mem.set_f32(r + offset, value);
        }
        multiply_on_the_left(e, this, rotation);
    });
}

// Typed from 00b13100
/// `CIdvBranch::ComputeBud` (Xbox PDB): the bud's two vertices. The first (at `position`, with
/// `matrix` rotated about `matrix * axis` by a random angle and then about Y by the bud's fixed
/// angle) points along `BUD_AXIS * transform`; the second lies the bud length along it (the length
/// spline at `lerp` times `size`, divided by the segment count of branch info `info_index`, at
/// least the minimum). Then the leaf at the second vertex (`MakeLeaf`, `00b13c10`) with the
/// direction from the first vertex and the direction from the parent's (or an ancestor's) first
/// vertex. The frame is the translation's: `ebp` at `+0x200` of 0x210 bytes.
#[allow(clippy::too_many_arguments)]
pub fn compute_bud(
    e: &mut Engine,
    this: Ptr,
    parent: Ptr,
    size: f32,
    info_index: u32,
    position: Ptr,
    lerp: f32,
    matrix: Ptr,
    axis: Ptr,
    leaves: Ptr,
    wind_weight: f32,
    wind_group: i32,
) {
    e.with_stack(0x210, |e, frame| {
        let ebp = frame.addr() + 0x200;
        let at = |offset: u32| ebp.wrapping_sub(offset);
        if info_index >= vector_len(e, BRANCH_INFO_LIST, 4) {
            e.call(INVALID_PARAMETER, &args![]);
        }
        let info = e.mem.u32(
            info_index
                .wrapping_mul(4)
                .wrapping_add(e.mem.u32(BRANCH_INFO_LIST + FIRST)),
        );
        let y_angle = f32::from_bits(x87_quiet_bits(e.mem.u32(BUD_Y_ANGLE)));
        let first = at(0xc0);
        let second = at(0x78);
        typed_call!(FAMILY, 0x00b1_30a0, vertex_construct(e, Ptr::new(first)));
        typed_call!(FAMILY, 0x00b1_30a0, vertex_construct(e, Ptr::new(second)));
        let length_spline = e.mem.u32(info.wrapping_add(0x60));
        let length = narrow(x87_mul(
            spline_value(e, length_spline, lerp),
            x87_m32(size.to_bits()),
        ));
        let minimum = f32::from_bits(x87_quiet_bits(e.mem.u32(BUD_MINIMUM)));
        // `FILD segments; FDIVR length`.
        let per_segment = narrow(x87_div(
            x87_m32(length.to_bits()),
            f64::from(e.mem.i32(info.wrapping_add(4))),
        ));
        let bud_length = x87_quiet(if wide(minimum) > wide(per_segment) {
            minimum
        } else {
            per_segment
        });
        let low = f32::from_bits(x87_quiet_bits(e.mem.u32(BUD_ANGLE_LOW)));
        let high = f32::from_bits(x87_quiet_bits(e.mem.u32(BUD_ANGLE_HIGH)));
        let angle = uniform(e, low, high);
        typed_call!(
            FAMILY,
            0x00b1_2b50,
            matrix_times_vector(e, matrix, Ptr::new(at(0x10)), axis)
        );
        copy_words(e, first + POSITION, position.addr(), 3);
        copy_words(e, first + TRANSFORM, matrix.addr(), 9);
        let [ax, ay, az] = [0x10, 0x0c, 0x08].map(|offset| e.mem.f32(at(offset)));
        let transform = Ptr::new(first + TRANSFORM);
        typed_call!(
            FAMILY,
            0x00b1_2d50,
            rotate_axis(e, transform, angle, ax, ay, az)
        );
        typed_call!(FAMILY, 0x00b1_34d0, rotate_y(e, transform, y_angle));
        typed_call!(
            FAMILY,
            0x00b1_2890,
            vector_times_matrix(e, Ptr::new(BUD_AXIS), Ptr::new(at(0x100)), transform)
        );
        copy_words(e, first, at(0x100), 3);
        // The second vertex lies `bud_length` along the direction.
        let scaled = typed_call!(
            FAMILY,
            0x00b0_cff0,
            geometry::scale_vec3(e, Ptr::new(first), Ptr::new(at(0x10c)), bud_length)
        );
        let sum = typed_call!(
            FAMILY,
            0x00b0_cf90,
            geometry::add_vec3(e, Ptr::new(first + POSITION), Ptr::new(at(0x118)), scaled)
        );
        copy_words(e, second + POSITION, sum.addr(), 3);
        let start = Ptr::new(at(0x20));
        typed_call!(
            FAMILY,
            0x00b1_3040,
            difference_of(
                e,
                Ptr::new(second + POSITION),
                start,
                Ptr::new(first + POSITION)
            )
        );
        typed_call!(FAMILY, 0x00b1_2790, normalize(e, start));
        let wide_direction = at(0xd0);
        for offset in [8, 4, 0] {
            e.mem.set_u32(wide_direction + offset, 0);
        }
        let parent_base = parent.addr();
        if parent_base == 0 || e.mem.u32(parent_base.wrapping_add(VERTEX_COUNT)) == 0 {
            copy_words(e, wide_direction, start.addr(), 3);
        } else {
            let vertices = e.mem.u32(parent_base.wrapping_add(VERTICES));
            copy_words(e, at(0xe4), vertices.wrapping_add(POSITION), 3);
            if e.mem.u32(leaf_info(e).wrapping_add(0x34)) != 0 {
                let mut depth = 0i32;
                let mut ancestor = parent_base;
                while ancestor != 0 && depth < e.mem.i32(leaf_info(e).wrapping_add(0x34)) {
                    ancestor = e.mem.u32(ancestor);
                    depth += 1;
                }
                if ancestor != 0 {
                    let vertices = e.mem.u32(ancestor.wrapping_add(VERTICES));
                    copy_words(e, at(0xe4), vertices.wrapping_add(POSITION), 3);
                }
            }
            let difference = typed_call!(
                FAMILY,
                0x00b1_3040,
                difference_of(
                    e,
                    Ptr::new(second + POSITION),
                    Ptr::new(at(0x124)),
                    Ptr::new(at(0xe4))
                )
            );
            copy_words(e, wide_direction, difference.addr(), 3);
        }
        typed_call!(FAMILY, 0x00b1_2790, normalize(e, Ptr::new(wide_direction)));
        typed_call!(
            FAMILY,
            0x00b1_3c10,
            make_leaf(
                e,
                this,
                Ptr::new(second + POSITION),
                x87_quiet(lerp),
                this,
                start,
                Ptr::new(wide_direction),
                x87_quiet(wind_weight),
                wind_group,
                leaves
            )
        );
    });
}

// Typed from 00b135a0
/// The triangle-strip indices of a branch's cross-section rings: nothing with fewer than two
/// segments; otherwise `(vertexCount - 1) * (2 * segments + 4)` 16-bit indices are allocated,
/// registered as a strip of detail level `ring_length` (`00b2fdc0`), filled ring by ring from the
/// running position (a float stepped by `segments / segments`, truncated by `_ftol2`), and the
/// geometry's strip counter (`+0x26`) incremented.
pub fn build_strips(e: &mut Engine, this: Ptr, ring_length: u16, geometry: Ptr) {
    let base = this.addr();
    let segments = u32::from(e.mem.u16(base.wrapping_add(SEGMENTS)));
    let n = segments as i32;
    if n < 2 {
        return;
    }
    // `FILD segments; FIDIV n`, a double, stored as a float.
    let step = narrow(x87_div(f64::from(n), f64::from(n)));
    let rows = e.mem.i32(base.wrapping_add(VERTEX_COUNT));
    let count = rows
        .wrapping_sub(1)
        .wrapping_mul(n.wrapping_mul(2).wrapping_add(4));
    let bytes = (count as u32).saturating_mul(2);
    let buffer = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, bytes)
    )
    .addr();
    typed_call!(
        FAMILY,
        0x00b2_fdc0,
        super::indexedgeometry::add_strip(e, geometry, ring_length, buffer, low16(count as u32))
    );
    let offset = e.mem.i32(base.wrapping_add(STARTING_OFFSET));
    let ring_base = offset.wrapping_add(n).wrapping_add(1);
    let mut written = 0u32;
    let mut put = |e: &mut Engine, value: i32| {
        e.mem
            .set_u16(buffer.wrapping_add(written * 2), low16(unsigned(value)));
        written += 1;
    };
    let mut position = 0.0f32;
    let mut ring = 0i32;
    while ring < rows.wrapping_sub(1) {
        let t = ftol(e, wide(position));
        let value = ring_base.wrapping_add(ftol(e, wide(position)));
        put(e, value);
        let value = ftol(e, wide(position)).wrapping_add(offset);
        put(e, value);
        position = narrow(x87_add(wide(position), wide(step)));
        let mut segment = 1i32;
        while segment < n {
            let value = ring_base.wrapping_add(ftol(e, wide(position)));
            put(e, value);
            let value = ftol(e, wide(position)).wrapping_add(offset);
            put(e, value);
            position = narrow(x87_add(wide(position), wide(step)));
            segment += 1;
        }
        put(e, ring_base.wrapping_add(t).wrapping_add(n));
        put(e, offset.wrapping_add(t).wrapping_add(n));
        // `FILD t + segments + 1; FSTP dword`.
        position = narrow(f64::from(t.wrapping_add(n).wrapping_add(1)));
        put(e, ring_base.wrapping_add(t));
        put(e, ring_base.wrapping_add(t));
        ring += 1;
    }
    let strips = geometry.addr().wrapping_add(0x26);
    let counter = e.mem.u16(strips);
    e.mem.set_u16(strips, counter.wrapping_add(1));
}

/// `push_back` of a word onto the int vector at `vector` through a 4-byte local, as the exe passes
/// it (the address of a local holding the value).
fn push_value(e: &mut Engine, vector: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        typed_call!(FAMILY, 0x00b1_5390, push_int(e, Ptr::new(vector), slot));
    });
}

// Typed from 00b13820
/// Appends `this` and then, recursively, every descendant branch (in child order) to the int
/// vector at `list`.
pub fn collect_branches(e: &mut Engine, this: Ptr, list: Ptr) {
    push_value(e, list.addr(), this.addr());
    let children = this.addr().wrapping_add(CHILDREN);
    let mut index = 0u32;
    while index < vector_len(e, children, 0x0c) {
        let entry = vector_at(e, children, index, 0x0c);
        let child = e.mem.u32(entry.wrapping_add(8));
        typed_call!(
            FAMILY,
            0x00b1_3820,
            collect_branches(e, Ptr::new(child), list)
        );
        index += 1;
    }
}

// Typed from 00b138c0
/// The checked range operation (`00b16950`, a zero flag) on the whole of the int vector at
/// `vector` (`cdecl`): the last iterator built before the first, each checked. Returns its `EAX`.
pub fn whole_int_range(e: &mut Engine, vector: Ptr) -> u32 {
    let base = vector.addr();
    let last = e.mem.u32(base.wrapping_add(LAST));
    let last_proxy = checked_iterator(e, base, last);
    let first = e.mem.u32(base.wrapping_add(FIRST));
    let first_proxy = checked_iterator(e, base, first);
    typed_call!(
        FAMILY,
        0x00b1_6950,
        int_range(e, first_proxy, first, last_proxy, last, 0)
    )
}

// Typed from 00b13970
/// `CTreeFileAccess::ParseBranchParameter` (Xbox PDB): a 0x84-byte spline built from the file's
/// next string (`00b3ee40`, `00b37660`), the string tidied after; null when the allocation failed.
pub fn parse_branch_parameter(e: &mut Engine, this: Ptr) -> Ptr {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x84u32)
    )
    .addr();
    if memory == 0 {
        return Ptr::NULL;
    }
    e.with_stack(0x1c, |e, text| {
        let parsed = typed_call!(
            FAMILY,
            0x00b3_ee40,
            super::file_access::parse_string(e, this.cast(), Ptr::new(OneWord::one_word(text)))
        )
        .addr();
        let spline = typed_call!(
            FAMILY,
            0x00b3_7660,
            spline::cidv_bezier_spline_constructor(e, Ptr::new(memory), Ptr::new(parsed))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a730,
            crate::forms::debug_string::tidy(e, text.addr(), true, 0)
        );
        spline.cast()
    })
}

// Typed from 00b13a40
/// `CIdvBranch::BuildBlossomVectors` (Xbox PDB): both static index vectors emptied, then for each
/// leaf texture (0x54 bytes each, the leaf info's `+0x10` vector) the indices `2i` and `2i + 1`
/// appended to the blossom vector when the texture's first byte is set, to the other otherwise.
pub fn build_blossom_vectors(e: &mut Engine, _this: Ptr) {
    typed_call!(
        FAMILY,
        0x00b3_2350,
        clear_ints(e, Ptr::new(BLOSSOM_INDICES))
    );
    typed_call!(
        FAMILY,
        0x00b3_2350,
        clear_ints(e, Ptr::new(NON_BLOSSOM_INDICES))
    );
    let mut index = 0u32;
    while index < vector_len(e, leaf_info(e).wrapping_add(0x10), 0x54) {
        let texture = vector_at(e, leaf_info(e).wrapping_add(0x10), index, 0x54);
        let target = if e.mem.u8(texture) != 0 {
            BLOSSOM_INDICES
        } else {
            NON_BLOSSOM_INDICES
        };
        push_value(e, target, index << 1);
        push_value(e, target, (index << 1).wrapping_add(1));
        index += 1;
    }
}

// Typed from 00b13b50
/// `CIdvBranch::IsBlossom` (Xbox PDB): with a zero blossom level (`+0x34`) the percent is the
/// node's own percent of its parent (the walk up the parents before it needs a level above 1, so
/// it never moves). When the blossom distance (`+0x2c`) is below the percent, a uniform number in
/// [0, 1] is drawn and the leaf is a blossom when the weighting (`+0x30`) is not below it.
pub fn is_blossom(e: &mut Engine, _this: Ptr, node: Ptr, percent: f32) -> bool {
    let mut factor = x87_quiet(percent);
    if e.mem.u32(leaf_info(e).wrapping_add(0x34)) == 0 {
        let mut level = 1i32;
        let mut cursor = node.addr();
        while cursor != 0
            && e.mem.u32(cursor) != 0
            && level < e.mem.i32(leaf_info(e).wrapping_add(0x34))
        {
            cursor = e.mem.u32(cursor);
            level += 1;
        }
        if cursor != 0 {
            factor = f32::from_bits(x87_quiet_bits(e.mem.u32(cursor.wrapping_add(4))));
        }
    }
    if ld(e, leaf_info(e).wrapping_add(0x2c)) < wide(factor) {
        let random = wide(uniform(e, 0.0, 1.0));
        if ld(e, leaf_info(e).wrapping_add(0x30)) >= random {
            return true;
        }
    }
    false
}

// Typed from 00b14230
/// A fast approximate length of the `CVec3` `this`: `z*z + (y*y + x*x)` stored as a float, its bits
/// shifted right once (arithmetic) and offset by `0x1fc00000`, read back as the result.
pub fn fast_length(e: &mut Engine, this: Ptr) -> f32 {
    let base = this.addr();
    let square = |at: u32| x87_mul(ld(e, at), m32(e, at));
    let sum = x87_add(
        square(base.wrapping_add(8)),
        x87_add(square(base.wrapping_add(4)), square(base)),
    );
    let bits = unsigned((signed(x87_store32(sum)) >> 1).wrapping_add(0x1fc0_0000));
    x87_quiet(f32::from_bits(bits))
}

// Typed from 00b14280
/// Whether a leaf at `point` keeps clear of the leaves in `list` (leaf pointers): false when the
/// leaf info has no textures; otherwise the larger of texture `texture_index`'s two sizes (`+0x48`,
/// `+0x4c`) times the spacing tolerance (`+0x28`) is a half-width, and the answer is false once the
/// point lies strictly inside the box of that half-width around a leaf's position (`leaf + 4`),
/// each bound `position ± half` compared unrounded.
pub fn leaf_is_clear(
    e: &mut Engine,
    _this: Ptr,
    point: Ptr,
    texture_index: u32,
    list: Ptr,
) -> bool {
    let mut clear = true;
    let textures = leaf_info(e).wrapping_add(0x10);
    if vector_len(e, textures, 0x54) == 0 {
        return false;
    }
    let textures = leaf_info(e).wrapping_add(0x10);
    let texture = vector_at(e, textures, texture_index, 0x54);
    let first = ld(e, texture.wrapping_add(0x48));
    let second = ld(e, texture.wrapping_add(0x4c));
    let larger = if second < first { first } else { second };
    let larger = wide(narrow(larger));
    let half = narrow(x87_mul(larger, m32(e, leaf_info(e).wrapping_add(0x28))));
    let half = x87_m32(half.to_bits());
    let p = point.addr();
    let mut index = 0u32;
    while index < vector_len(e, list.addr(), 4) && clear {
        let entry = vector_at(e, list.addr(), index, 4);
        let other = e.mem.u32(entry).wrapping_add(4);
        let inside = |e: &Engine, axis: u32| {
            let at = p.wrapping_add(axis);
            let centre = other.wrapping_add(axis);
            ld(e, at) < x87_add(ld(e, centre), half) && ld(e, at) > x87_sub(ld(e, centre), half)
        };
        if inside(e, 0) && inside(e, 4) && inside(e, 8) {
            clear = false;
        }
        index += 1;
    }
    clear
}

// Typed from 00b13c10
/// `CIdvBranch::MakeLeaf` (Xbox PDB): a leaf texture index (a random entry of the blossom index
/// vector when `IsBlossom` says so, else of the other one), the leaf info's collision rule (`+0xc`:
/// 1 against the local leaves, 2 against `leaves`, `00b14280`), then a billboard leaf (0x4c bytes,
/// `00b40070`) at `position` whose colour scale comes from the (optionally dimmed) percent,
/// appended to `leaves` (and to the local leaves under rule 1); its normal, tangent and binormal
/// from `start` and `direction`, and a random colour offset (`SetColor`, `00b404c0`).
#[allow(clippy::too_many_arguments)]
pub fn make_leaf(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    percent: f32,
    node: Ptr,
    start: Ptr,
    direction: Ptr,
    wind_weight: f32,
    wind_group: i32,
    leaves: Ptr,
) {
    if vector_len(e, leaf_info(e).wrapping_add(0x10), 0x54) == 0 {
        return;
    }
    let is_blossom = vector_len(e, BLOSSOM_INDICES, 4) != 0
        && typed_call!(
            FAMILY,
            0x00b1_3b50,
            is_blossom(e, this, node, x87_quiet(percent))
        );
    let chosen = if is_blossom {
        let mut index = 0u32;
        let count = vector_len(e, BLOSSOM_INDICES, 4);
        if count > 1 {
            let upper = f32::from_bits(x87_quiet_bits(e.mem.u32(BLOSSOM_RANGE)));
            let random = wide(uniform(e, 0.0, upper));
            index = truncate_low(random) % count;
        }
        let entry = vector_at(e, BLOSSOM_INDICES, index, 4);
        e.mem.i32(entry)
    } else {
        let count = vector_len(e, NON_BLOSSOM_INDICES, 4);
        if count > 1 {
            let upper = f32::from_bits(x87_quiet_bits(e.mem.u32(LEAF_RANGE)));
            let random = uniform(e, 0.0, upper);
            let index = truncate_low(wide(random)) % vector_len(e, NON_BLOSSOM_INDICES, 4);
            let entry = vector_at(e, NON_BLOSSOM_INDICES, index, 4);
            e.mem.i32(entry)
        } else {
            if count == 0 {
                return;
            }
            // One entry here, so the checked `[0]` never calls the invalid-parameter path.
            if vector_len(e, NON_BLOSSOM_INDICES, 4) == 0 {
                e.call(INVALID_PARAMETER, &args![]);
            }
            let first = e.mem.u32(NON_BLOSSOM_INDICES + FIRST);
            e.mem.i32(first)
        }
    };
    let texture_index = (chosen / 2) as u32;
    let kept = match e.mem.u32(leaf_info(e).wrapping_add(0x0c)) {
        1 => typed_call!(
            FAMILY,
            0x00b1_4280,
            leaf_is_clear(e, this, position, texture_index, Ptr::new(LOCAL_LEAVES))
        ),
        2 => typed_call!(
            FAMILY,
            0x00b1_4280,
            leaf_is_clear(e, this, position, texture_index, leaves)
        ),
        _ => true,
    };
    if !kept {
        return;
    }
    let scale = if e.mem.u8(leaf_info(e)) != 0 {
        let parent_percent = typed_call!(FAMILY, 0x00b1_5110, blended_percent(e, node));
        // `FLD p; FLD1; FSUBRP; FMUL percent; FADD p`.
        let p = wide(parent_percent);
        let blended = wide(narrow(x87_add(
            x87_mul(x87_sub(1.0, p), x87_m32(percent.to_bits())),
            p,
        )));
        let cubed = wide(narrow(x87_mul(x87_mul(blended, blended), blended)));
        let remaining = wide(narrow(x87_sub(1.0, ld(e, leaf_info(e).wrapping_add(4)))));
        // `FLD remaining; FLD cubed; FLD1; FSUBRP; FMULP; FADD cubed`.
        narrow(x87_add(x87_mul(remaining, x87_sub(1.0, cubed)), cubed))
    } else {
        1.0
    };
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
    )
    .addr();
    let leaf = if memory != 0 {
        let upper = f32::from_bits(x87_quiet_bits(e.mem.u32(TEXTURE_RANGE)));
        let random = wide(uniform(e, 0.0, upper));
        let random_index = ftol(e, random);
        let textures = e.mem.i32(leaf_info(e).wrapping_add(0x40));
        let remainder = random_index % textures;
        let scaled = x87_mul(wide(scale), double(e, COLOR_SCALE));
        let colour_scale = low16(unsigned(ftol(e, scaled)));
        typed_call!(
            FAMILY,
            0x00b4_0070,
            super::camera::construct_billboard_leaf(
                e,
                Ptr::new(OneWord::one_word(memory)),
                position.cast(),
                u32::from(colour_scale),
                remainder,
                x87_quiet(wind_weight),
                wind_group as u32
            )
        )
        .addr()
    } else {
        0
    };
    push_value(e, leaves.addr(), leaf);
    if e.mem.u32(leaf_info(e).wrapping_add(0x0c)) == 1 {
        push_value(e, LOCAL_LEAVES, leaf);
    }
    let texture = vector_at(e, leaf_info(e).wrapping_add(0x10), texture_index, 0x54);
    e.mem.set_u8(leaf.wrapping_add(0x40), low8(chosen as u32));
    e.with_stack(0x60, |e, frame| {
        let normal = frame.addr();
        let tangent = frame.addr() + 0x0c;
        let binormal = frame.addr() + 0x18;
        let difference = frame.addr() + 0x24;
        let scaled = frame.addr() + 0x30;
        let sum = frame.addr() + 0x3c;
        let colour = frame.addr() + 0x48;
        for offset in [8, 4, 0] {
            e.mem.set_u32(normal + offset, 0);
        }
        let length = typed_call!(FAMILY, 0x00b1_4230, fast_length(e, start));
        if wide(length) < double(e, NEAR_ZERO) {
            copy_words(e, normal, direction.addr(), 3);
        } else {
            let radius = f32::from_bits(x87_quiet_bits(e.mem.u32(texture.wrapping_add(0x10))));
            let offset = typed_call!(
                FAMILY,
                0x00b1_3040,
                difference_of(e, start, Ptr::new(difference), direction)
            );
            let scaled_offset = typed_call!(
                FAMILY,
                0x00b0_cff0,
                geometry::scale_vec3(e, offset, Ptr::new(scaled), radius)
            );
            typed_call!(
                FAMILY,
                0x00b0_cf90,
                geometry::add_vec3(e, direction, Ptr::new(sum), scaled_offset)
            );
            copy_words(e, normal, sum, 3);
        }
        typed_call!(FAMILY, 0x00b1_2790, normalize(e, Ptr::new(normal)));
        copy_words(e, leaf.wrapping_add(0x1c), normal, 3);
        copy_words(e, tangent, normal, 3);
        copy_words(e, leaf.wrapping_add(0x28), tangent, 3);
        typed_call!(
            FAMILY,
            0x00b1_2810,
            cross(e, Ptr::new(tangent), Ptr::new(binormal), Ptr::new(normal))
        );
        typed_call!(FAMILY, 0x00b1_2790, normalize(e, Ptr::new(binormal)));
        copy_words(e, leaf.wrapping_add(0x34), binormal, 3);
        let high = f32::from_bits(x87_quiet_bits(e.mem.u32(texture.wrapping_add(0x10))));
        let low = -high;
        let jitter = uniform(e, low, high);
        for k in 0..3 {
            let channel = x87_add(wide(jitter), m32(e, texture.wrapping_add(4 + 4 * k)));
            st(e, colour + 4 * k, channel);
        }
        typed_call!(
            FAMILY,
            0x00b4_04c0,
            super::billboardleaf::set_color(e, Ptr::new(leaf), Ptr::new(colour), 1)
        );
    });
}

/// `cos` or `sin` of a float angle as the ring code calls them: the angle as a double, the result
/// stored as a float and copied through the x87 stack.
fn ring_trig(e: &mut Engine, function: u32, angle: f32) -> f32 {
    x87_quiet(e.call(function, &args![wide(angle)]).f32())
}

/// `cos * row2 + sin * row3` of the vertex transform (`vertex + 0x28`, `vertex + 0x34`), per
/// component, each stored as a float.
fn ring_basis(e: &Engine, vertex: u32, cosine: f32, sine: f32) -> [f32; 3] {
    [0u32, 4, 8].map(|k| {
        narrow(x87_add(
            x87_mul(wide(cosine), m32(e, vertex.wrapping_add(0x28 + k))),
            x87_mul(wide(sine), m32(e, vertex.wrapping_add(0x34 + k))),
        ))
    })
}

// Typed from 00b14450
/// The ring of vertices of one branch segment into `geometry`: for each of `segments + 1` steps
/// around the ring (an angle of the period times the running fraction) the texture coordinates
/// from `profile` (`00b301f0`), the tangent (`00b305f0`, the ring direction from the transform's
/// rows at the angle plus the ring offset) and the binormal (`00b30660`, that crossed with the
/// ring direction), the position (the direction times the radius, scaled by one plus the flares'
/// `00b14980` sum, and then the normalised displacement as the direction) with `00b300c0`, the
/// colour (the leaf info's shade from the percents, or one) with `00b30020`, the wind data when
/// the geometry weights its vertices (`+8`, `00b30560`: `texture_coord` and the wind group's low
/// byte), and the vertex counter (`+0x22`) incremented. `wind_flag` is the word the caller pushes.
#[allow(clippy::too_many_arguments)]
pub fn emit_ring(
    e: &mut Engine,
    this: Ptr,
    vertex: Ptr,
    percent: f32,
    parent_percent: f32,
    segments: i32,
    geometry: Ptr,
    profile: Ptr,
    texture_coord: f32,
    wind_flag: u32,
    offset: f32,
    squared: i32,
) {
    let vertex = vertex.addr();
    let profile = profile.addr();
    let geometry_base = geometry.addr();
    let mut position = 0.0f32;
    // `FILD segments; FLD1; FDIVRP`.
    let increment = narrow(x87_div(1.0, f64::from(segments)));
    let shade = if leaf_info(e) == 0 {
        1.0f32
    } else {
        // `FLD p; FLD1; FSUBRP; FMUL percent; FADD p`.
        let p = parent_percent.to_bits();
        let blended = narrow(x87_add(
            x87_mul(x87_sub(1.0, x87_load32(p)), x87_m32(percent.to_bits())),
            x87_m32(p),
        ));
        let level = if squared == 0 {
            narrow(x87_mul(wide(blended), wide(blended)))
        } else {
            blended
        };
        // `FLD level; FMUL s; FLD s; FLD1; FSUBRP; FADDP`.
        let info = leaf_info(e);
        narrow(x87_add(
            x87_mul(wide(level), m32(e, info.wrapping_add(8))),
            x87_sub(1.0, ld(e, info.wrapping_add(8))),
        ))
    };
    e.with_stack(0x60, |e, frame| {
        let texture = frame.addr();
        let ring = frame.addr() + 0x08;
        let rotated = frame.addr() + 0x14;
        let normal = frame.addr() + 0x20;
        let point = frame.addr() + 0x2c;
        let moved = frame.addr() + 0x38;
        let colour = frame.addr() + 0x44;
        for k in 0..3 {
            e.mem.set_f32(colour + 4 * k, x87_quiet(shade));
        }
        let mut step = 0i32;
        while step <= segments {
            let angle = narrow(x87_mul(ld(e, ANGLE_PERIOD), wide(position)));
            let first = narrow(x87_mul(wide(position), m32(e, profile)));
            let first = narrow(x87_add(
                x87_mul(ld(e, profile.wrapping_add(8)), x87_m32(percent.to_bits())),
                wide(first),
            ));
            e.mem.set_f32(texture, first);
            let second = narrow(x87_mul(
                x87_add(x87_load32(percent.to_bits()), x87_m32(offset.to_bits())),
                m32(e, profile.wrapping_add(4)),
            ));
            e.mem.set_f32(texture + 4, second);
            typed_call!(
                FAMILY,
                0x00b3_01f0,
                super::indexedgeometry::add_tex_coords(e, geometry, Ptr::new(texture), -1)
            );
            let cosine = ring_trig(e, COS, angle);
            let sine = ring_trig(e, SIN, angle);
            for (k, value) in (0u32..).zip(ring_basis(e, vertex, cosine, sine)) {
                e.mem.set_f32(ring + 4 * k, value);
            }
            let shifted = narrow(x87_add(ld(e, RING_ANGLE_OFFSET), wide(angle)));
            let cosine = ring_trig(e, COS, shifted);
            let sine = ring_trig(e, SIN, shifted);
            for (k, value) in (0u32..).zip(ring_basis(e, vertex, cosine, sine)) {
                e.mem.set_f32(rotated + 4 * k, value);
            }
            typed_call!(
                FAMILY,
                0x00b3_05f0,
                super::indexedgeometry::add_tangent(e, geometry, Ptr::new(rotated))
            );
            let crossed = typed_call!(
                FAMILY,
                0x00b1_2810,
                cross(e, Ptr::new(rotated), Ptr::new(normal), Ptr::new(ring))
            );
            typed_call!(
                FAMILY,
                0x00b3_0660,
                super::indexedgeometry::add_binormal(e, geometry, crossed)
            );
            let mut sum = 0.0f32;
            let mut index = 0u32;
            let flares = this.addr().wrapping_add(FLARES);
            while index < vector_len(e, flares, 0x18) {
                let flare = vector_at(e, flares, index, 0x18);
                let value = typed_call!(
                    FAMILY,
                    0x00b1_4980,
                    flare_influence(e, Ptr::new(flare), x87_quiet(angle), x87_quiet(percent))
                );
                // The flare's value on the x87 stack, `FADD sum`.
                sum = narrow(x87_add(wide(value), wide(sum)));
                index += 1;
            }
            let factor = narrow(x87_add(1.0, wide(sum)));
            for k in 0..3 {
                // `FLD ring; FMUL radius; FADD position`.
                let value = x87_add(
                    x87_mul(ld(e, ring + 4 * k), m32(e, vertex.wrapping_add(RADIUS))),
                    m32(e, vertex.wrapping_add(POSITION + 4 * k)),
                );
                st(e, point + 4 * k, value);
            }
            if wide(factor) != double(e, ONE) {
                for k in 0..3 {
                    let value = x87_add(
                        x87_mul(
                            x87_mul(ld(e, ring + 4 * k), m32(e, vertex.wrapping_add(RADIUS))),
                            wide(factor),
                        ),
                        m32(e, vertex.wrapping_add(POSITION + 4 * k)),
                    );
                    st(e, moved + 4 * k, value);
                }
                for k in 0..3 {
                    // `FLD point; FSUBR moved`.
                    let delta = x87_sub(m32(e, moved + 4 * k), ld(e, point + 4 * k));
                    st(e, normal + 4 * k, delta);
                }
                typed_call!(FAMILY, 0x00b1_2790, normalize(e, Ptr::new(normal)));
                copy_words(e, ring, normal, 3);
                typed_call!(
                    crt::FAMILY,
                    0x00ec_44d0,
                    crt::mem::memcpy(e, point, moved, 0x0c)
                );
            }
            typed_call!(
                FAMILY,
                0x00b3_00c0,
                super::indexedgeometry::add_position(e, geometry, Ptr::new(point))
            );
            typed_call!(
                FAMILY,
                0x00b3_0020,
                super::indexedgeometry::add_color(e, geometry, Ptr::new(colour))
            );
            if e.mem.u8(geometry_base.wrapping_add(8)) != 0 {
                typed_call!(
                    FAMILY,
                    0x00b3_0560,
                    super::indexedgeometry::add_wind(
                        e,
                        geometry,
                        x87_quiet(texture_coord),
                        low8(wind_flag)
                    )
                );
            }
            let counter = e.mem.u16(geometry_base.wrapping_add(0x22));
            e.mem
                .set_u16(geometry_base.wrapping_add(0x22), counter.wrapping_add(1));
            position = narrow(x87_add(wide(position), wide(increment)));
            step += 1;
        }
    });
}

// Typed from 00b14980
/// A flare's influence (`this` an `SIdvBranchFlare`) at a ring `angle` and a fraction `param`
/// along the branch: zero unless the angular distance to the flare (the shorter way round the
/// period when the plain distance is above the limit at `010a5494`) is below the radial influence
/// (`+4`) and `distance - param` (`+0xc`) is above zero; then
/// `influence * pow(1 - angular / radial, radialExponent) * pow(remaining / distance,
/// lengthExponent)`.
pub fn flare_influence(e: &mut Engine, this: Ptr, angle: f32, param: f32) -> f32 {
    let base = this.addr();
    let mut result = 0.0f32;
    let mut flare_angle = f32::from_bits(x87_quiet_bits(e.mem.u32(base)));
    let mut angle = angle;
    // `FLD flare; FSUBR angle`.
    let difference = narrow(x87_sub(x87_m32(angle.to_bits()), wide(flare_angle)));
    let distance = x87_quiet(e.call(ABSOLUTE_VALUE, &args![wide(difference)]).f32());
    if ld(e, FLARE_LIMIT) < wide(distance) {
        // `FLD a; FADD dword period`.
        if wide(flare_angle) > wide(angle) {
            angle = narrow(x87_add(x87_load32(angle.to_bits()), m32(e, ANGLE_PERIOD)));
        } else {
            flare_angle = narrow(x87_add(wide(flare_angle), m32(e, ANGLE_PERIOD)));
        }
    }
    let difference = narrow(x87_sub(x87_m32(angle.to_bits()), wide(flare_angle)));
    let distance = x87_quiet(e.call(ABSOLUTE_VALUE, &args![wide(difference)]).f32());
    if wide(distance) < ld(e, base.wrapping_add(4)) {
        let remaining = narrow(x87_sub(
            ld(e, base.wrapping_add(0x0c)),
            x87_m32(param.to_bits()),
        ));
        if wide(remaining) > double(e, ZERO) {
            // `FLD distance; FDIV radial; FLD1; FSUBRP`.
            let ratio = narrow(x87_sub(
                1.0,
                x87_div(wide(distance), m32(e, base.wrapping_add(4))),
            ));
            let exponent = f32::from_bits(x87_quiet_bits(e.mem.u32(base.wrapping_add(8))));
            let radial_power = e.call(POW, &args![wide(ratio), wide(exponent)]).f32();
            let along = narrow(x87_div(wide(remaining), m32(e, base.wrapping_add(0x0c))));
            let exponent = f32::from_bits(x87_quiet_bits(e.mem.u32(base.wrapping_add(0x10))));
            let length_power = e.call(POW, &args![wide(along), wide(exponent)]).f32();
            result = narrow(x87_mul(
                x87_mul(ld(e, base.wrapping_add(0x14)), wide(radial_power)),
                wide(length_power),
            ));
        }
    }
    x87_quiet(result)
}

// Typed from 00b14ae0
/// One, or `1 - a * b` when `marker` is the marker level (`011ad14c`). `this` is not read.
pub fn wind_at_marker(e: &mut Engine, _this: Ptr, marker: i32, a: f32, b: f32) -> f32 {
    let mut result = 1.0f32;
    if marker == e.mem.i32(LEVEL_MARKER) {
        // `FLD a; FMUL b; FSUBR one`.
        result = narrow(x87_sub(
            1.0,
            x87_mul(x87_load32(a.to_bits()), x87_m32(b.to_bits())),
        ));
    }
    x87_quiet(result)
}

// Typed from 00b14b10
/// `(0 - a) * b + a`. `this` is not read.
pub fn wind_blend(_e: &mut Engine, _this: Ptr, a: f32, b: f32) -> f32 {
    // `FLD b; FLD a; FLDZ; FSUBRP; FMULP; FADD a`.
    let (a, b) = (a.to_bits(), b.to_bits());
    let product = x87_mul(x87_load32(b), x87_sub(0.0, x87_load32(a)));
    x87_quiet(narrow(x87_add(product, x87_m32(a))))
}

// Typed from 00b14b40
/// `CIdvBranch::ComputeVolume` (Xbox PDB): with vertices and at least two of them, the volume
/// (`+0x30`) the sum over consecutive pairs of `(radius0 + radius1) * distance` (`CVec3::Distance`,
/// `00b04d40`, between the positions), stored after each pair.
pub fn compute_volume(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(VERTICES)) == 0
        || e.mem.i32(base.wrapping_add(VERTEX_COUNT)) <= 1
    {
        return;
    }
    e.mem.set_u32(base.wrapping_add(VOLUME), 0);
    let mut index = 0i32;
    while index < e.mem.i32(base.wrapping_add(VERTEX_COUNT)) - 1 {
        let first = (index as u32)
            .wrapping_mul(VERTEX_SIZE)
            .wrapping_add(e.mem.u32(base.wrapping_add(VERTICES)));
        let second = (index as u32)
            .wrapping_mul(VERTEX_SIZE)
            .wrapping_add(e.mem.u32(base.wrapping_add(VERTICES)))
            .wrapping_add(VERTEX_SIZE);
        let distance = typed_call!(
            scene::FAMILY,
            0x00b0_4d40,
            scene::speedtree::distance(
                e,
                Ptr::new(first.wrapping_add(POSITION)),
                Ptr::new(second.wrapping_add(POSITION)),
            )
        );
        // `FLD r0; FADD r1; FMUL distance; FADD volume`.
        let total = x87_add(
            x87_mul(
                x87_add(
                    ld(e, first.wrapping_add(RADIUS)),
                    m32(e, second.wrapping_add(RADIUS)),
                ),
                wide(distance),
            ),
            m32(e, base.wrapping_add(VOLUME)),
        );
        st(e, base.wrapping_add(VOLUME), total);
        index += 1;
    }
}

// Typed from 00b14be0
/// `CIdvBranch::FillBranch` (Xbox PDB): with vertices and at least two of them, the segment
/// holding the running length `length` (the vertex before the first whose running length is above
/// it; index 0 when none is) to `out`, and the fraction of the way through it to `out + 4`.
pub fn fill_branch(e: &mut Engine, this: Ptr, out: Ptr, length: f32) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(VERTICES)) == 0 || e.mem.i32(base.wrapping_add(VERTEX_COUNT)) < 2
    {
        return;
    }
    let out = out.addr();
    e.mem.set_u32(out, 0);
    let vertex_at = |e: &Engine, index: i32| {
        (index as u32)
            .wrapping_mul(VERTEX_SIZE)
            .wrapping_add(e.mem.u32(base.wrapping_add(VERTICES)))
    };
    let mut index = 1i32;
    while index < e.mem.i32(base.wrapping_add(VERTEX_COUNT)) {
        if wide(length) < ld(e, vertex_at(e, index).wrapping_add(RUNNING_LENGTH)) {
            e.mem.set_i32(out, index - 1);
            break;
        }
        index += 1;
    }
    let found = e.mem.i32(out);
    let lower = vertex_at(e, found).wrapping_add(RUNNING_LENGTH);
    let upper = vertex_at(e, found.wrapping_add(1)).wrapping_add(RUNNING_LENGTH);
    let along = x87_sub(x87_load32(length.to_bits()), m32(e, lower));
    let span = x87_sub(ld(e, upper), m32(e, lower));
    st(e, out.wrapping_add(4), x87_div(along, span));
}

// Typed from 00b14ca0
/// A branch's flares from its branch info `info`: with a nonzero flare count (`+0x28`), from a
/// random start angle in [0, period) one `SIdvBranchFlare` per flare is pushed onto the flare
/// vector (`00b15280`): the angle spaced by `period / count` with a random factor (`00b14e90`),
/// wrapped below the period; the radial influence random around `+0x30` (spread `+0x34`) in
/// radians; the exponents from `+0x38` and `+0x4c`; the length influence random around `+0x44`
/// (spread `+0x48`) and the distance around `+0x3c` (spread `+0x40`).
pub fn build_flares(e: &mut Engine, this: Ptr, info: Ptr) {
    let info = info.addr();
    if e.mem.i32(info.wrapping_add(0x28)) == 0 {
        return;
    }
    let period = f32::from_bits(x87_quiet_bits(e.mem.u32(ANGLE_PERIOD)));
    let start = typed_call!(FAMILY, 0x00b1_4e90, random_between(e, 0.0, period));
    let count = e.mem.i32(info.wrapping_add(0x28));
    // `FILD count; FDIVR period`.
    let spacing = narrow(x87_div(m32(e, ANGLE_PERIOD), f64::from(count)));
    let flares = Ptr::new(this.addr().wrapping_add(FLARES));
    e.with_stack(0x18, |e, flare| {
        let base = flare.addr();
        let mut index = 0i32;
        while index < e.mem.i32(info.wrapping_add(0x28)) {
            for (offset, value) in [
                (0u32, 0.0f32),
                (4, 0.0),
                (8, 1.0),
                (0x0c, 0.0),
                (0x10, 1.0),
                (0x14, 0.0),
            ] {
                e.mem.set_f32(base + offset, value);
            }
            let low = narrow(x87_mul(ld(e, info.wrapping_add(0x2c)), wide(spacing)));
            let factor = typed_call!(
                FAMILY,
                0x00b1_4e90,
                random_between(e, x87_quiet(low), x87_quiet(spacing))
            );
            // The factor on the x87 stack, `FMUL qword index; FADD start`.
            let mut angle = narrow(x87_add(
                x87_mul(wide(factor), f64::from(index)),
                wide(start),
            ));
            if ld(e, ANGLE_PERIOD) < wide(angle) {
                angle = narrow(x87_sub(wide(angle), m32(e, ANGLE_PERIOD)));
            }
            e.mem.set_f32(base, angle);
            copy_float(e, base + 8, info.wrapping_add(0x38));
            copy_float(e, base + 0x10, info.wrapping_add(0x4c));
            // `FLD a; FADD b` and `FLD a; FSUB b` (`FLD b; FSUBR a` for the radial influence).
            let sum = |e: &Engine, a: u32, b: u32| {
                narrow(x87_add(
                    ld(e, info.wrapping_add(a)),
                    m32(e, info.wrapping_add(b)),
                ))
            };
            let difference = |e: &Engine, a: u32, b: u32| {
                narrow(x87_sub(
                    ld(e, info.wrapping_add(a)),
                    m32(e, info.wrapping_add(b)),
                ))
            };
            let high = sum(e, 0x34, 0x30);
            let low = narrow(x87_sub(
                m32(e, info.wrapping_add(0x30)),
                ld(e, info.wrapping_add(0x34)),
            ));
            let random = typed_call!(
                FAMILY,
                0x00b1_4e90,
                random_between(e, x87_quiet(low), x87_quiet(high))
            );
            e.mem.set_f32(
                base + 4,
                narrow(x87_div(wide(random), double(e, ANGLE_DIVISOR))),
            );
            let high = sum(e, 0x44, 0x48);
            let low = difference(e, 0x44, 0x48);
            let random = typed_call!(
                FAMILY,
                0x00b1_4e90,
                random_between(e, x87_quiet(low), x87_quiet(high))
            );
            e.mem.set_f32(base + 0x0c, random);
            let high = sum(e, 0x3c, 0x40);
            let low = difference(e, 0x3c, 0x40);
            let random = typed_call!(
                FAMILY,
                0x00b1_4e90,
                random_between(e, x87_quiet(low), x87_quiet(high))
            );
            e.mem.set_f32(base + 0x14, random);
            typed_call!(FAMILY, 0x00b1_5280, push_flare(e, flares, flare));
            index += 1;
        }
    });
}

// Typed from 00b14e90
/// A random float between `low` and `high` (`cdecl`): `rand()` divided by the double at
/// `01029790`, times `high - low`, plus `low`, each step stored as a float.
pub fn random_between(e: &mut Engine, low: f32, high: f32) -> f32 {
    let random = typed_call!(crt::FAMILY, 0x00ec_adb8, crt::math::rand(e));
    // `FILD random; FDIV qword divisor`.
    let unit = narrow(x87_div(f64::from(random), double(e, RAND_DIVISOR)));
    let span = narrow(x87_sub(x87_load32(high.to_bits()), x87_m32(low.to_bits())));
    x87_quiet(narrow(x87_add(
        x87_mul(wide(unit), wide(span)),
        x87_m32(low.to_bits()),
    )))
}

// Typed from 00b14ed0
/// The normals of a branch's rings into `geometry`: for each vertex (`+0x24`) and each of the
/// `ring_length + 1` points of its ring, the positions (`00b30f80`, at the index plus the starting
/// offset `+0x2c`) of the neighbouring points around the ring (wrapping) and of the same point on
/// the previous and next ring (clamped); the normalised difference around the ring crossed with
/// the one along the branch is added (`00b30190`) and the vertex counter (`+0x22`) incremented.
pub fn emit_normals(e: &mut Engine, this: Ptr, geometry: Ptr, ring_length: u16) {
    let base = this.addr();
    let width = i32::from(ring_length);
    let start = |e: &Engine| e.mem.i32(base.wrapping_add(STARTING_OFFSET));
    let count = |e: &Engine| e.mem.i32(base.wrapping_add(VERTEX_COUNT));
    e.with_stack(0x30, |e, frame| {
        let around = frame.addr();
        let along = frame.addr() + 0x0c;
        let normal = frame.addr() + 0x18;
        let mut ring = 0i32;
        while ring < count(e) {
            let row = (width + 1).wrapping_mul(ring);
            let mut point = 0i32;
            while point <= width {
                let previous = if point == 0 {
                    row.wrapping_add(width).wrapping_sub(1)
                } else {
                    row.wrapping_add(point).wrapping_sub(1)
                };
                let next = if point == width {
                    row.wrapping_add(1)
                } else {
                    row.wrapping_add(point).wrapping_add(1)
                };
                let previous = previous.wrapping_add(start(e));
                let next = next.wrapping_add(start(e));
                let from = typed_call!(
                    FAMILY,
                    0x00b3_0f80,
                    super::geometry_access::coordinates(e, geometry.cast(), previous as u32)
                );
                let to = typed_call!(
                    FAMILY,
                    0x00b3_0f80,
                    super::geometry_access::coordinates(e, geometry.cast(), next as u32)
                );
                difference_into(e, around, from, to);
                typed_call!(FAMILY, 0x00b1_2790, normalize(e, Ptr::new(around)));
                let before = if ring == 0 {
                    row.wrapping_add(point)
                } else {
                    (ring - 1).wrapping_mul(width + 1).wrapping_add(point)
                };
                let after = if ring == count(e) - 1 {
                    row.wrapping_add(point)
                } else {
                    (ring + 1).wrapping_mul(width + 1).wrapping_add(point)
                };
                let before = before.wrapping_add(start(e));
                let after = after.wrapping_add(start(e));
                let from = typed_call!(
                    FAMILY,
                    0x00b3_0f80,
                    super::geometry_access::coordinates(e, geometry.cast(), before as u32)
                );
                let to = typed_call!(
                    FAMILY,
                    0x00b3_0f80,
                    super::geometry_access::coordinates(e, geometry.cast(), after as u32)
                );
                difference_into(e, along, from, to);
                typed_call!(FAMILY, 0x00b1_2790, normalize(e, Ptr::new(along)));
                typed_call!(
                    FAMILY,
                    0x00b1_2810,
                    cross(e, Ptr::new(around), Ptr::new(normal), Ptr::new(along))
                );
                typed_call!(
                    FAMILY,
                    0x00b3_0190,
                    super::indexedgeometry::add_normal(e, geometry, Ptr::new(normal))
                );
                let counter = geometry.addr().wrapping_add(0x22);
                let value = e.mem.u16(counter);
                e.mem.set_u16(counter, value.wrapping_add(1));
                point += 1;
            }
            ring += 1;
        }
    });
}

/// `to - from` per component (`FLD from; FSUBR to`), each stored to `out`.
fn difference_into(e: &mut Engine, out: u32, from: u32, to: u32) {
    for k in 0..3 {
        let delta = x87_sub(
            m32(e, to.wrapping_add(4 * k)),
            ld(e, from.wrapping_add(4 * k)),
        );
        st(e, out + 4 * k, delta);
    }
}

// Typed from 00b15110
/// A branch's blended percent within its ancestors (`cdecl`): zero for no branch or one without a
/// parent; otherwise, with `p` the parent's value, `(1 - p) * percentOfParent + p`.
pub fn blended_percent(e: &mut Engine, branch: Ptr) -> f32 {
    let base = branch.addr();
    if base == 0 {
        return 0.0;
    }
    let parent = e.mem.u32(base);
    if parent == 0 {
        return 0.0;
    }
    let parent_value = typed_call!(FAMILY, 0x00b1_5110, blended_percent(e, Ptr::new(parent)));
    let percent = f32::from_bits(x87_quiet_bits(
        e.mem.u32(base.wrapping_add(PERCENT_OF_PARENT)),
    ));
    // `FLD p; FLD1; FSUBRP; FMUL percent; FADD p`.
    let p = wide(parent_value);
    x87_quiet(narrow(x87_add(x87_mul(x87_sub(1.0, p), wide(percent)), p)))
}

// Typed from 00b15170
/// The checked `operator[]` of a byte vector: `first + index`, after the invalid-parameter call
/// when `index` is not below `last - first`.
pub fn byte_vector_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let base = this.addr();
    let bytes = e
        .mem
        .u32(base.wrapping_add(LAST))
        .wrapping_sub(e.mem.u32(base.wrapping_add(FIRST)));
    if index >= bytes {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(base.wrapping_add(FIRST)).wrapping_add(index)
}

// Typed from 00b151a0
/// A `std::vector` destructor: the elements torn down (`00b1fca0`), then the proxy freed.
pub fn destroy_vector(e: &mut Engine, this: Ptr) {
    typed_call!(
        FAMILY,
        0x00b1_fca0,
        super::vector_storage::tidy_triples(e, this.cast())
    );
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00b15210
/// The flare vector's destructor: emptied (`00b15600`), then the proxy freed.
pub fn destroy_flare_vector(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00b1_5600, clear_flares(e, this));
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00b15280
/// The flare vector's `push_back` (0x18-byte elements): with spare room the element at `value`
/// constructed at the end (`00b16cd0`: the end, one, the value, the allocator; the two tag words
/// after it are bytes the callee never reads, the exe's one zero and one left over, both zero
/// here as in the translation) and the end advanced; otherwise the checked insert (`00b154d0`) at
/// the end.
pub fn push_flare(e: &mut Engine, this: Ptr, value: Ptr) {
    let base = this.addr();
    let size = vector_len(e, base, 0x18);
    let capacity = if e.mem.u32(base.wrapping_add(FIRST)) == 0 {
        0
    } else {
        let bytes = e
            .mem
            .u32(base.wrapping_add(END))
            .wrapping_sub(e.mem.u32(base.wrapping_add(FIRST))) as i32;
        (bytes / 0x18) as u32
    };
    let last = e.mem.u32(base.wrapping_add(LAST));
    if size < capacity {
        typed_call!(
            FAMILY,
            0x00b1_6cd0,
            super::branch_sort::fill_six_words(
                e,
                last,
                1u32,
                value.addr(),
                base.wrapping_add(8),
                0u32,
                0u32
            )
        );
        e.mem
            .set_u32(base.wrapping_add(LAST), last.wrapping_add(0x18));
    } else {
        let proxy = checked_iterator(e, base, last);
        e.with_stack(8, |e, out| {
            typed_call!(
                FAMILY,
                0x00b1_54d0,
                insert_flare(e, this, out, proxy, last, value)
            );
        });
    }
}

// Typed from 00b15390
/// `std::vector<int>::push_back`: with spare room the int at `value` constructed at the end
/// (`00b36b10`) and the end advanced; otherwise the checked insert (`00b156b0`) at the end.
pub fn push_int(e: &mut Engine, this: Ptr, value: Ptr) {
    push_word_element(e, this.addr(), value.addr());
}

// Typed from 00b154d0
/// The flare vector's checked insert: the element at `value` inserted before the iterator
/// (`proxy`, `position`) with `00b157e0`, and the iterator of the element at the same index
/// (`00b16890` advancing one from the start) written to `out`. Returns `out`.
pub fn insert_flare(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    let base = this.addr();
    let offset = if vector_len(e, base, 0x18) == 0 {
        0
    } else {
        let first = e.mem.u32(base.wrapping_add(FIRST));
        let first_proxy = checked_iterator(e, base, first);
        if proxy == 0 || proxy != first_proxy {
            e.call(INVALID_PARAMETER, &args![]);
        }
        (position.wrapping_sub(first) as i32) / 0x18
    };
    typed_call!(
        FAMILY,
        0x00b1_57e0,
        super::flare_vectors::insert_flares(e, this.cast(), proxy, position, 1, value)
    );
    let first = e.mem.u32(base.wrapping_add(FIRST));
    let first_proxy = checked_iterator(e, base, first);
    e.with_stack(8, |e, iterator| {
        e.mem.set_u32(iterator.addr(), first_proxy);
        e.mem.set_u32(iterator.addr() + 4, first);
        typed_call!(
            FAMILY,
            0x00b1_6890,
            super::flare_vectors::advance_flares(e, iterator, unsigned(offset))
        );
        let proxy_out = e.mem.u32(iterator.addr());
        let address_out = e.mem.u32(iterator.addr() + 4);
        e.mem.set_u32(out.addr(), proxy_out);
        e.mem.set_u32(out.addr().wrapping_add(4), address_out);
    });
    out
}

// Typed from 00b15600
/// Empties the flare vector: with storage, the elements walked (nothing to destroy) and the block
/// freed; then the first, last and end pointers zeroed.
pub fn clear_flares(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(FIRST)) != 0 {
        let last = e.mem.u32(base.wrapping_add(LAST));
        let mut cursor = e.mem.u32(base.wrapping_add(FIRST));
        while cursor != last {
            cursor = cursor.wrapping_add(0x18);
        }
        let block = e.mem.u32(base.wrapping_add(FIRST));
        e.call(OPERATOR_DELETE, &args![block]);
    }
    for offset in [FIRST, LAST, END] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
}

// Typed from 00b16950
/// A checked range operation on an int vector (`cdecl`): the two iterators must share a nonzero
/// proxy (else the invalid-parameter call), then `00b16b60` with the range, its element count and
/// `flag`.
pub fn int_range(
    e: &mut Engine,
    first_proxy: u32,
    first: u32,
    last_proxy: u32,
    last: u32,
    flag: u8,
) -> u32 {
    if last_proxy == 0 || last_proxy != first_proxy {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let count = (last.wrapping_sub(first) as i32) >> 2;
    {
        typed_call!(
            FAMILY,
            0x00b1_6b60,
            super::branch_sort::sort_branches(
                e,
                first,
                last,
                OneWord::one_word(count) as i32,
                flag
            )
        );
        0
    }
}

// Typed from 00b32350
/// `std::vector<int>::clear`: the whole range erased (`00b335c0`), from the checked iterator at
/// the first element to the one at the last (the last built first).
pub fn clear_ints(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let last = e.mem.u32(base.wrapping_add(LAST));
    let last_proxy = checked_iterator(e, base, last);
    let first = e.mem.u32(base.wrapping_add(FIRST));
    let first_proxy = checked_iterator(e, base, first);
    e.with_stack(8, |e, out| {
        typed_call!(
            FAMILY,
            0x00b3_35c0,
            super::run_00b32410::word_vector_erase(
                e,
                this.cast(),
                out.cast(),
                first_proxy,
                first,
                last_proxy,
                last
            )
        );
    });
}

/// `CIdvBezierSpline::ScaledVariance` at `t`, stored as a float.
fn scaled_variance(e: &mut Engine, spline: u32, t: f32) -> f32 {
    typed_call!(
        FAMILY,
        0x00b3_7fa0,
        spline::cidv_bezier_spline_scaled_variance(e, Ptr::new(spline), x87_quiet(t))
    )
}

/// The angle in degrees between a vertex direction and the up vector (`AngleBetween`, `00b12720`),
/// and the shade from it, `1 - |90 - degrees| * k` (`k` the float at `010a5498`).
fn vertex_shade(e: &mut Engine, vertex: u32) -> (f32, f32) {
    let angle = typed_call!(
        FAMILY,
        0x00b1_2720,
        angle_between(e, Ptr::new(vertex), Ptr::new(UP_VECTOR))
    );
    let degrees = narrow(x87_mul(wide(angle), double(e, ANGLE_DIVISOR)));
    // `FLD degrees; FSUBR qword 90`.
    let off = narrow(x87_sub(double(e, NINETY), wide(degrees)));
    let distance = x87_quiet(e.call(ABSOLUTE_VALUE, &args![wide(off)]).f32());
    // `FLD distance; FMUL dword k; FLD1; FSUBRP`.
    let shade = narrow(x87_sub(1.0, x87_mul(wide(distance), m32(e, SHADE_SCALE))));
    (degrees, shade)
}

/// Bends a vertex's transform (`vertex + 0x1c`) by gravity: about the normalised cross of the
/// vertex direction and the up vector, by `turn * gravity * degrees * shade` with `turn` the angle
/// profile spline (`info + 0x70`) at `t` mapped from [0, 1] to [1, -1]; the rotation is built in
/// place from an identity written inline (`scratch` holds the axis, the rotation and the product,
/// 0x54 bytes) and the transform becomes `transform * rotation`.
fn bend_vertex(e: &mut Engine, scratch: u32, vertex: u32, info: u32, t: f32, gravity: f32) {
    let axis = scratch;
    let rotation = scratch + 0x0c;
    let product = scratch + 0x30;
    let (degrees, shade) = vertex_shade(e, vertex);
    typed_call!(
        FAMILY,
        0x00b1_2810,
        cross(e, Ptr::new(vertex), Ptr::new(axis), Ptr::new(UP_VECTOR))
    );
    typed_call!(FAMILY, 0x00b1_2790, normalize(e, Ptr::new(axis)));
    let profile = e.mem.u32(info.wrapping_add(0x70));
    let sample = spline_value(e, profile, t);
    // The sample on the x87 stack: `FSUB qword 0.5; FADD ST0,ST0; FMUL qword -1`.
    let half = x87_sub(sample, double(e, HALF));
    let turn = narrow(x87_mul(x87_add(half, half), double(e, MINUS_ONE)));
    for k in 0..9 {
        let value: f32 = if k % 4 == 0 { 1.0 } else { 0.0 };
        e.mem.set_f32(rotation + 4 * k, value);
    }
    let angle = narrow(x87_mul(
        x87_mul(x87_mul(wide(turn), wide(gravity)), wide(degrees)),
        wide(shade),
    ));
    let [x, y, z] = [0, 4, 8].map(|k| e.mem.f32(axis + k));
    typed_call!(
        FAMILY,
        0x00b1_2ec0,
        rotate_axis_from_identity(e, Ptr::new(rotation), x87_quiet(angle), x, y, z)
    );
    let result = typed_call!(
        FAMILY,
        0x00b1_2940,
        matrix_product(
            e,
            Ptr::new(vertex + TRANSFORM),
            Ptr::new(product),
            Ptr::new(rotation)
        )
    );
    copy_words(e, vertex + TRANSFORM, result.addr(), 9);
}

/// The vertex's direction as `BUD_AXIS` times its transform (`00b12890`, into `out`), copied in.
fn aim(e: &mut Engine, vertex: u32, out: u32) {
    let aimed = typed_call!(
        FAMILY,
        0x00b1_2890,
        vector_times_matrix(
            e,
            Ptr::new(BUD_AXIS),
            Ptr::new(out),
            Ptr::new(vertex + TRANSFORM)
        )
    );
    copy_words(e, vertex, aimed.addr(), 3);
}

/// Hands one vertex to the frond engine (`00b18a60`): the position (three words), the transform
/// (nine words), the wind weight and the wind group, all by value.
fn frond_add_point(e: &mut Engine, vertex: u32, weight: f32, wind_group: i32) {
    let frond = Ptr::new(e.mem.u32(FROND_ENGINE));
    let [x, y, z] = [0, 4, 8].map(|offset| e.mem.u32(vertex + POSITION + offset));
    let [m0, m1, m2, m3, m4, m5, m6, m7, m8] =
        [0, 4, 8, 12, 16, 20, 24, 28, 32].map(|offset| e.mem.u32(vertex + TRANSFORM + offset));
    typed_call!(
        FAMILY,
        0x00b1_8a60,
        frondengine::add_point(
            e,
            frond,
            x,
            y,
            z,
            m0,
            m1,
            m2,
            m3,
            m4,
            m5,
            m6,
            m7,
            m8,
            x87_quiet(weight),
            wind_group as u32
        )
    );
}

/// Whether the frond engine builds a frond guide at `level` (its flag, then its level).
fn frond_guide_at(e: &mut Engine, level: i32) -> bool {
    let frond = Ptr::new(e.mem.u32(FROND_ENGINE));
    if typed_call!(FAMILY, 0x00b1_8320, frondengine::enabled(e, frond)) == 0 {
        return false;
    }
    let frond = Ptr::new(e.mem.u32(FROND_ENGINE));
    level >= typed_call!(FAMILY, 0x00b1_8300, frondengine::level(e, frond)) as i32
}

/// The wind weight of a vertex: `wind_at_marker` (`00b14ae0`) at or below the marker level, the
/// blend (`00b14b10`) above it when the blend flag is set, each stored to the vertex and read
/// back; otherwise `wind_weight`.
fn vertex_wind_weight(
    e: &mut Engine,
    base: u32,
    vertex: u32,
    level: i32,
    t: f32,
    flexibility: f32,
    wind_weight: f32,
) -> f32 {
    let value = if level <= e.mem.i32(LEVEL_MARKER) {
        typed_call!(
            FAMILY,
            0x00b1_4ae0,
            wind_at_marker(
                e,
                Ptr::new(base),
                level,
                x87_quiet(t),
                x87_quiet(flexibility)
            )
        )
    } else if e.mem.u8(WIND_BLEND_FLAG) != 0 {
        typed_call!(
            FAMILY,
            0x00b1_4b10,
            wind_blend(
                e,
                Ptr::new(base),
                x87_quiet(wind_weight),
                x87_quiet(flexibility)
            )
        )
    } else {
        return x87_quiet(wind_weight);
    };
    e.mem.set_f32(vertex + WIND_WEIGHT, value);
    f32::from_bits(x87_quiet_bits(e.mem.u32(vertex + WIND_WEIGHT)))
}

// Typed from 00b11050
/// `CIdvBranch::Compute` (Xbox PDB): the branch of level `level` (an index into the branch info
/// list): its vertices (`info->segments + 1`) along the length spline with the packing exponent,
/// each turned by the start angle, the random variance, the gravity bend and the twist, with its
/// radius, wind weight and running length; each vertex's ring (`00b14450`, or the frond engine's
/// guide) and then the normals (`00b14ed0`); then for each child (the frequency scaled by the
/// length) its place along the branch (`FillBranch`) and either a bud (`ComputeBud`, at the last
/// level) or a new branch computed in turn and appended to the children (or destroyed when the
/// frond engine takes that level). Last the local leaves are cleared (last level) and the volume
/// computed. The frame is the translation's 0x200 bytes.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub fn compute(
    e: &mut Engine,
    this: Ptr,
    seed: i32,
    size: f32,
    level: i32,
    position: Ptr,
    percent: f32,
    parent_percent: f32,
    matrix: Ptr,
    direction: Ptr,
    geometry: Ptr,
    leaves: Ptr,
    wind_weight: f32,
    wind_group: i32,
    max_radius: f32,
) {
    let base = this.addr();
    let geometry_base = geometry.addr();
    let mut seed = seed;
    let mut level = level;
    let mut wind_group = wind_group;
    let is_frond = frond_guide_at(e, level);
    if level == e.mem.i32(LEVEL_MARKER) {
        wind_group = e.mem.i32(BRANCH_COUNTER);
        let counter = e.mem.i32(BRANCH_COUNTER);
        e.mem.set_i32(BRANCH_COUNTER, counter.wrapping_add(1));
    }
    if level == 0 {
        typed_call!(FAMILY, 0x00b1_3a40, build_blossom_vectors(e, this));
    }
    let info = {
        let entry = vector_at(e, BRANCH_INFO_LIST, level as u32, 4);
        e.mem.u32(entry)
    };
    if !is_frond {
        let offset = u32::from(e.mem.u16(geometry_base.wrapping_add(0x22)));
        e.mem.set_u32(base.wrapping_add(STARTING_OFFSET), offset);
    }
    e.mem
        .set_f32(base.wrapping_add(PERCENT_OF_PARENT), x87_quiet(percent));
    if !is_frond {
        typed_call!(FAMILY, 0x00b1_4ca0, build_flares(e, this, Ptr::new(info)));
    }
    let size_operand = x87_m32(size.to_bits());
    let length = narrow(x87_mul(
        spline_value(e, e.mem.u32(info.wrapping_add(0x60)), percent),
        size_operand,
    ));
    // The exe divides the length by the segment count here and never uses the quotient.
    let low = f32::from_bits(x87_quiet_bits(e.mem.u32(BUD_ANGLE_LOW)));
    let high = f32::from_bits(x87_quiet_bits(e.mem.u32(BUD_ANGLE_HIGH)));
    let start_variance = uniform(e, low, high);
    let start_angle = narrow(spline_value(e, e.mem.u32(info.wrapping_add(0x6c)), percent));
    let gravity = narrow(spline_value(e, e.mem.u32(info.wrapping_add(0x54)), percent));
    let mut radius = narrow(x87_mul(
        spline_value(e, e.mem.u32(info.wrapping_add(0x64)), percent),
        size_operand,
    ));
    let flexibility = narrow(spline_value(e, e.mem.u32(info.wrapping_add(0x58)), percent));
    let segments = e.mem.u16(info);
    e.mem.set_u16(base.wrapping_add(SEGMENTS), segments);
    let texture_offset = if e.mem.u8(info.wrapping_add(0x1e)) != 0 {
        // `FLD variance; FADD qword 0.5; FADD percent`, kept as a double, then stored as a float.
        let sum = x87_add(wide(start_variance), double(e, HALF));
        narrow(x87_add(sum, x87_m32(percent.to_bits())))
    } else {
        0.0
    };
    let child_count = vector_len(e, base.wrapping_add(CHILDREN), 0x0c);
    let twist_bits = x87_quiet_bits(e.mem.u32(info.wrapping_add(0x20)));
    let twist = if child_count.wrapping_add(seed as u32) % 2 == 0 {
        f32::from_bits(twist_bits)
    } else {
        -f32::from_bits(twist_bits)
    };
    let t_tile = if e.mem.u8(info.wrapping_add(0x1d)) != 0 {
        ld(e, info.wrapping_add(0x18))
    } else {
        x87_mul(
            x87_div(wide(length), size_operand),
            m32(e, info.wrapping_add(0x18)),
        )
    };
    let s_tile = if e.mem.u8(info.wrapping_add(0x1c)) != 0 {
        ld(e, info.wrapping_add(0x14))
    } else {
        x87_mul(
            x87_mul(ld(e, info.wrapping_add(0x14)), wide(radius)),
            m32(e, ANGLE_PERIOD),
        )
    };
    e.with_stack(0x200, |e, frame| {
        let profile = frame.addr();
        let scratch = frame.addr() + 0x10;
        let direction_out = frame.addr() + 0x70;
        let child_entry = frame.addr() + 0xc0;
        let interpolated = frame.addr() + 0xd0;
        let word_buffer = frame.addr() + 0x100;
        e.mem.set_f32(profile, narrow(s_tile));
        e.mem.set_f32(profile + 4, narrow(t_tile));
        e.mem.set_f32(profile + 8, twist);
        let mut first_radius = narrow(x87_mul(
            spline_value(e, e.mem.u32(info.wrapping_add(0x68)), 0.0),
            wide(radius),
        ));
        if wide(max_radius) > double(e, ZERO) {
            // `FLD max; FMUL dword k`, compared unrounded.
            let capped = x87_mul(x87_load32(max_radius.to_bits()), m32(e, RADIUS_CAP));
            if wide(first_radius) > capped {
                first_radius = narrow(capped);
                radius = first_radius;
            }
        }
        let vertex_count = e.mem.i32(info.wrapping_add(4)).wrapping_add(1);
        e.mem.set_i32(base.wrapping_add(VERTEX_COUNT), vertex_count);
        if vertex_count < 2 {
            return;
        }
        let bytes = (vertex_count as u32).saturating_mul(VERTEX_SIZE);
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, bytes)
        )
        .addr();
        if memory != 0 {
            let mut cursor = memory;
            let mut remaining = vertex_count;
            loop {
                remaining = remaining.wrapping_sub(1);
                if remaining < 0 {
                    break;
                }
                typed_call!(FAMILY, 0x00b1_30a0, vertex_construct(e, Ptr::new(cursor)));
                cursor = cursor.wrapping_add(VERTEX_SIZE);
            }
        }
        e.mem.set_u32(base.wrapping_add(VERTICES), memory);
        if !is_frond {
            add_ring_strips(e, base, info, geometry);
        }
        let first = e.mem.u32(base.wrapping_add(VERTICES));
        copy_words(e, first + POSITION, position.addr(), 3);
        let variance_a = scaled_variance(e, e.mem.u32(info.wrapping_add(0x50)), 0.0);
        let variance_b = scaled_variance(e, e.mem.u32(info.wrapping_add(0x50)), 0.0);
        copy_words(e, first + TRANSFORM, matrix.addr(), 9);
        typed_call!(
            FAMILY,
            0x00b1_2b50,
            matrix_times_vector(e, matrix, Ptr::new(word_buffer), direction)
        );
        let [x, y, z] = [0, 4, 8].map(|k| e.mem.f32(word_buffer + k));
        let transform = Ptr::new(first + TRANSFORM);
        typed_call!(
            FAMILY,
            0x00b1_2d50,
            rotate_axis(e, transform, x87_quiet(start_variance), x, y, z)
        );
        let yaw = narrow(x87_add(wide(start_angle), wide(variance_b)));
        typed_call!(
            FAMILY,
            0x00b1_2c00,
            rotate_yz(e, transform, x87_quiet(yaw), x87_quiet(variance_a))
        );
        aim(e, first, direction_out);
        let first_scale = narrow(x87_mul(
            spline_value(e, e.mem.u32(info.wrapping_add(0x68)), 0.0),
            wide(radius),
        ));
        e.mem.set_f32(first + RADIUS, first_scale);
        let flex_scale = narrow(x87_mul(
            spline_value(e, e.mem.u32(info.wrapping_add(0x5c)), 0.0),
            wide(flexibility),
        ));
        bend_vertex(e, scratch, first, info, 0.0, gravity);
        aim(e, first, direction_out);
        if geometry_base != 0 && level == 0 {
            // `FLD r; FADD ST0,ST0`.
            let diameter = narrow(x87_add(ld(e, first + RADIUS), ld(e, first + RADIUS)));
            e.mem.set_f32(geometry_base.wrapping_add(0x18), diameter);
            let reach = narrow(x87_mul(wide(length), m32(e, info.wrapping_add(8))));
            e.mem.set_f32(geometry_base.wrapping_add(0x1c), reach);
        }
        let weight = vertex_wind_weight(e, base, first, level, 0.0, flex_scale, wind_weight);
        let ring_segments = i32::from(e.mem.u16(base.wrapping_add(SEGMENTS)));
        if !is_frond {
            let ring_parent = if level != 0 {
                x87_quiet(parent_percent)
            } else {
                0.0
            };
            typed_call!(
                FAMILY,
                0x00b1_4450,
                emit_ring(
                    e,
                    this,
                    Ptr::new(first),
                    0.0,
                    ring_parent,
                    ring_segments,
                    geometry,
                    Ptr::new(profile),
                    weight,
                    wind_group as u32,
                    x87_quiet(texture_offset),
                    level
                )
            );
        } else {
            let frond = Ptr::new(e.mem.u32(FROND_ENGINE));
            typed_call!(FAMILY, 0x00b1_88d0, frondengine::begin_guide(e, frond));
            frond_add_point(e, first, weight, wind_group);
        }
        let mut running = 0.0f32;
        let vertices = e.mem.u32(base.wrapping_add(VERTICES));
        e.mem.set_u32(vertices.wrapping_add(RUNNING_LENGTH), 0);
        let mut previous = first;
        let mut index = 1i32;
        while index < e.mem.i32(base.wrapping_add(VERTEX_COUNT)) {
            let vertex = (index as u32)
                .wrapping_mul(VERTEX_SIZE)
                .wrapping_add(e.mem.u32(base.wrapping_add(VERTICES)));
            // `FILD index; FIDIV count - 1`.
            let along = narrow(x87_div(
                f64::from(index),
                f64::from(e.mem.i32(base.wrapping_add(VERTEX_COUNT)).wrapping_sub(1)),
            ));
            let exponent = f32::from_bits(x87_quiet_bits(e.mem.u32(info.wrapping_add(0x24))));
            let packed = e.call(POW, &args![wide(along), wide(exponent)]).f32();
            let step = narrow(x87_sub(x87_mul(wide(packed), wide(length)), wide(running)));
            let vertex_radius = narrow(x87_mul(
                spline_value(e, e.mem.u32(info.wrapping_add(0x68)), packed),
                wide(radius),
            ));
            e.mem.set_f32(vertex + RADIUS, vertex_radius);
            let vertex_flex = narrow(x87_mul(
                spline_value(e, e.mem.u32(info.wrapping_add(0x5c)), packed),
                wide(flexibility),
            ));
            copy_words(e, vertex + TRANSFORM, previous + TRANSFORM, 9);
            aim(e, vertex, direction_out);
            bend_vertex(e, scratch, vertex, info, packed, gravity);
            let variance_a = scaled_variance(e, e.mem.u32(info.wrapping_add(0x50)), packed);
            let variance_b = scaled_variance(e, e.mem.u32(info.wrapping_add(0x50)), packed);
            typed_call!(
                FAMILY,
                0x00b1_2c00,
                rotate_yz(
                    e,
                    Ptr::new(vertex + TRANSFORM),
                    x87_quiet(variance_b),
                    x87_quiet(variance_a)
                )
            );
            aim(e, vertex, direction_out);
            // `previous` is never null here (it starts as the first vertex); the exe still tests it.
            let source = if previous == 0 {
                position.addr()
            } else {
                for k in 0..3 {
                    let moved = x87_mul(wide(step), m32(e, previous + 4 * k));
                    st(e, interpolated + 4 * k, moved);
                }
                for k in 0..3 {
                    let moved = x87_add(
                        ld(e, interpolated + 4 * k),
                        m32(e, previous + POSITION + 4 * k),
                    );
                    st(e, interpolated + 0x10 + 4 * k, moved);
                }
                interpolated + 0x10
            };
            copy_words(e, vertex + POSITION, source, 3);
            let vertex_weight =
                vertex_wind_weight(e, base, vertex, level, packed, vertex_flex, wind_weight);
            if !is_frond {
                let ring_parent = if level == 0 {
                    let knee = x87_quiet(e.mem.f32(info.wrapping_add(8)));
                    if wide(packed) < wide(knee) {
                        1.0
                    } else {
                        // `FLD k; FMUL qword -1; FLD k; FLD1; FSUBRP; FDIVP`.
                        narrow(x87_div(
                            x87_mul(ld(e, info.wrapping_add(8)), double(e, MINUS_ONE)),
                            x87_sub(1.0, ld(e, info.wrapping_add(8))),
                        ))
                    }
                } else {
                    parent_percent
                };
                typed_call!(
                    FAMILY,
                    0x00b1_4450,
                    emit_ring(
                        e,
                        this,
                        Ptr::new(vertex),
                        x87_quiet(packed),
                        x87_quiet(ring_parent),
                        ring_segments,
                        geometry,
                        Ptr::new(profile),
                        vertex_weight,
                        wind_group as u32,
                        x87_quiet(texture_offset),
                        level
                    )
                );
            } else {
                frond_add_point(e, vertex, vertex_weight, wind_group);
            }
            previous = vertex;
            running = narrow(x87_add(wide(running), wide(step)));
            let vertices = e.mem.u32(base.wrapping_add(VERTICES));
            e.mem.set_f32(
                (index as u32)
                    .wrapping_mul(VERTEX_SIZE)
                    .wrapping_add(vertices)
                    .wrapping_add(RUNNING_LENGTH),
                running,
            );
            index += 1;
        }
        if is_frond {
            let frond = Ptr::new(e.mem.u32(FROND_ENGINE));
            typed_call!(
                FAMILY,
                0x00b1_8b70,
                frondengine::end_guide(e, frond, x87_quiet(first_radius))
            );
        } else {
            let offset = e.mem.u16(base.wrapping_add(STARTING_OFFSET));
            e.mem.set_u16(geometry_base.wrapping_add(0x22), offset);
            let ring_length = e.mem.u16(base.wrapping_add(SEGMENTS));
            typed_call!(
                FAMILY,
                0x00b1_4ed0,
                emit_normals(e, this, geometry, ring_length)
            );
        }
        // `FLD frequency; FDIV size; FMUL length`, then `_ftol2`.
        let children = ftol(
            e,
            x87_mul(
                x87_div(ld(e, info.wrapping_add(0x10)), size_operand),
                wide(length),
            ),
        );
        level = level.wrapping_add(1);
        let is_last = level >= (vector_len(e, BRANCH_INFO_LIST, 4) as i32).wrapping_sub(1);
        if !is_last || e.mem.u8(EXPAND_LAST_FLAG) != 0 {
            let mut child = 0i32;
            while child < children {
                e.mem.set_u32(child_entry, 0);
                e.mem.set_u32(child_entry + 4, 0);
                e.mem.set_u32(child_entry + 8, 0);
                if !is_last {
                    seed = seed.wrapping_add(3);
                    typed_call!(
                        FAMILY,
                        0x00b3_f160,
                        idv_random::cidv_random_reseed(e, RANDOM_GENERATOR, seed)
                    );
                }
                let along_branch = child_place(e, info, is_last, child);
                let distance = narrow(x87_mul(wide(along_branch), wide(length)));
                typed_call!(
                    FAMILY,
                    0x00b1_4be0,
                    fill_branch(e, this, Ptr::new(child_entry), x87_quiet(distance))
                );
                let child_weight = child_wind_weight(e, base, child_entry, level, wind_weight);
                if !is_last {
                    typed_call!(
                        FAMILY,
                        0x00b3_f160,
                        idv_random::cidv_random_reseed(e, RANDOM_GENERATOR, seed)
                    );
                    let high = f32::from_bits(x87_quiet_bits(e.mem.u32(RESEED_RANGE)));
                    uniform(e, 0.0, high);
                }
                let (near, far) = segment_vertices(e, base, child_entry);
                let fraction = e.mem.f32(child_entry + 4);
                typed_call!(
                    FAMILY,
                    0x00b1_3000,
                    interpolate(
                        e,
                        Ptr::new(interpolated),
                        Ptr::new(near + POSITION),
                        Ptr::new(far + POSITION),
                        x87_quiet(fraction)
                    )
                );
                let mut lerp = 1.0f32;
                let (from, to) = (info.wrapping_add(8), info.wrapping_add(0x0c));
                if wide(e.mem.f32(to)) != wide(e.mem.f32(from)) {
                    lerp = narrow(x87_div(
                        x87_sub(wide(along_branch), m32(e, from)),
                        x87_sub(ld(e, to), m32(e, from)),
                    ));
                }
                if is_last {
                    typed_call!(
                        FAMILY,
                        0x00b1_3100,
                        compute_bud(
                            e,
                            this,
                            this,
                            x87_quiet(size),
                            level as u32,
                            Ptr::new(interpolated),
                            x87_quiet(lerp),
                            Ptr::new(near + TRANSFORM),
                            Ptr::new(near),
                            leaves,
                            x87_quiet(child_weight),
                            wind_group
                        )
                    );
                } else {
                    compute_child(
                        e,
                        this,
                        child_entry,
                        interpolated,
                        (seed, size, level, lerp, parent_percent),
                        (geometry, leaves, child_weight, wind_group),
                    );
                }
                child += 1;
            }
        }
        if is_last {
            typed_call!(FAMILY, 0x00b3_2350, clear_ints(e, Ptr::new(LOCAL_LEAVES)));
        }
        typed_call!(FAMILY, 0x00b1_4b40, compute_volume(e, this));
    });
}

/// The ring strips of a branch (when not a frond guide): `(vertexCount - 1) * (2 * segments + 4)`
/// 16-bit indices (the count kept as a word), two per point of each ring and the ring's first
/// point twice to close it, registered as a strip of detail level 0 (`00b2fdc0`), and the strip
/// counter (`+0x26`) incremented.
fn add_ring_strips(e: &mut Engine, base: u32, info: u32, geometry: Ptr) {
    let geometry_base = geometry.addr();
    let ring_segments = e.mem.i32(info);
    let rows = e.mem.i32(base.wrapping_add(VERTEX_COUNT));
    let count16 = low16(
        rows.wrapping_sub(1)
            .wrapping_mul(ring_segments.wrapping_mul(2).wrapping_add(4)) as u32,
    );
    let index_bytes = u32::from(count16) * 2;
    let buffer = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, index_bytes)
    )
    .addr();
    let start = i32::from(e.mem.u16(geometry_base.wrapping_add(0x22)));
    let mut written = 0u32;
    let mut put = |e: &mut Engine, value: i32| {
        e.mem
            .set_u16(buffer.wrapping_add(written * 2), low16(unsigned(value)));
        written += 1;
    };
    let mut vertex_offset = 0i32;
    let mut row = 0i32;
    while row < e.mem.i32(base.wrapping_add(VERTEX_COUNT)).wrapping_sub(1) {
        let row_start = vertex_offset;
        let mut column = 0i32;
        while column < e.mem.i32(info).wrapping_add(1) {
            let word = e
                .mem
                .i32(info)
                .wrapping_add(start)
                .wrapping_add(vertex_offset)
                .wrapping_add(1);
            put(e, word);
            put(e, start.wrapping_add(vertex_offset));
            vertex_offset = vertex_offset.wrapping_add(1);
            column += 1;
        }
        let closing = e
            .mem
            .i32(info)
            .wrapping_add(start)
            .wrapping_add(row_start)
            .wrapping_add(1);
        put(e, closing);
        put(e, closing);
        row += 1;
    }
    typed_call!(
        FAMILY,
        0x00b2_fdc0,
        super::indexedgeometry::add_strip(e, geometry, 0, buffer, count16)
    );
    let strips = geometry_base.wrapping_add(0x26);
    let counter = e.mem.u16(strips);
    e.mem.set_u16(strips, counter.wrapping_add(1));
}

/// Where along the branch a child grows: for the first child below the last level a uniform
/// number between the two spread points of `[info+8, info+0xc]` (`01019de0`, `0101ffc0`), else
/// between the two ends.
fn child_place(e: &mut Engine, info: u32, is_last: bool, child: i32) -> f32 {
    if !is_last && child == 0 {
        // `FLD high; FSUB low; FMUL dword k; FADD low`.
        let spread = |e: &Engine, constant: u32| {
            let lower = wide(f32::from_bits(x87_quiet_bits(
                e.mem.u32(info.wrapping_add(8)),
            )));
            narrow(x87_add(
                x87_mul(
                    x87_sub(ld(e, info.wrapping_add(0x0c)), lower),
                    m32(e, constant),
                ),
                lower,
            ))
        };
        let upper_a = spread(e, FIRST_CHILD_HIGH);
        let upper_b = spread(e, FIRST_CHILD_LOW);
        uniform(e, x87_quiet(upper_b), x87_quiet(upper_a))
    } else {
        let upper = f32::from_bits(x87_quiet_bits(e.mem.u32(info.wrapping_add(0x0c))));
        let lower = f32::from_bits(x87_quiet_bits(e.mem.u32(info.wrapping_add(8))));
        uniform(e, lower, upper)
    }
}

/// The two vertices around a child's place (the entry's index and the next).
fn segment_vertices(e: &Engine, base: u32, child_entry: u32) -> (u32, u32) {
    let found = e.mem.u32(child_entry);
    let vertices = e.mem.u32(base.wrapping_add(VERTICES));
    let near = found.wrapping_mul(VERTEX_SIZE).wrapping_add(vertices);
    let far = found
        .wrapping_add(1)
        .wrapping_mul(VERTEX_SIZE)
        .wrapping_add(vertices);
    (near, far)
}

/// A child's wind weight: at the level after the marker or with the blend flag set, the wind
/// weights of the two vertices around it blended by its fraction; otherwise `wind_weight`.
fn child_wind_weight(
    e: &mut Engine,
    base: u32,
    child_entry: u32,
    level: i32,
    wind_weight: f32,
) -> f32 {
    if level.wrapping_sub(1) != e.mem.i32(LEVEL_MARKER) && e.mem.u8(WIND_BLEND_FLAG) == 0 {
        return x87_quiet(wind_weight);
    }
    let (near, far) = segment_vertices(e, base, child_entry);
    let fraction = e.mem.f32(child_entry + 4);
    let lower = f32::from_bits(x87_quiet_bits(e.mem.u32(near + WIND_WEIGHT)));
    // `FLD fraction; FLD lower; FSUBR upper; FMULP; FADD lower`.
    narrow(x87_add(
        x87_mul(
            wide(fraction),
            x87_sub(m32(e, far + WIND_WEIGHT), wide(lower)),
        ),
        wide(lower),
    ))
}

/// A child branch below the last level: its radius between the two vertices' by its fraction, a
/// new 0x50-byte branch (`00b10dc0`, null when the allocation failed) whose percent is the
/// parent's blended with `lerp` (squared at levels 0 and 1), computed in turn; then kept in the
/// children vector (`00b1e4c0`), or destroyed and freed when the frond engine takes this level.
fn compute_child(
    e: &mut Engine,
    this: Ptr,
    child_entry: u32,
    interpolated: u32,
    (seed, size, level, lerp, parent_percent): (i32, f32, i32, f32, f32),
    (geometry, leaves, child_weight, wind_group): (Ptr, Ptr, f32, i32),
) {
    let base = this.addr();
    let (near, far) = segment_vertices(e, base, child_entry);
    let near_radius = f32::from_bits(x87_quiet_bits(e.mem.u32(near + RADIUS)));
    let fraction = e.mem.f32(child_entry + 4);
    // `FLD fraction; FLD near; FSUBR far; FMULP; FADD near`.
    let child_radius = narrow(x87_add(
        x87_mul(
            wide(fraction),
            x87_sub(m32(e, far + RADIUS), wide(near_radius)),
        ),
        wide(near_radius),
    ));
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x50u32)
    )
    .addr();
    let child_branch = if memory == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x00b1_0dc0, construct(e, Ptr::new(memory), this)).addr()
    };
    e.mem.set_u32(child_entry + 8, child_branch);
    // `FLD p; FLD1; FSUBRP; FMUL lerp; FADD p`.
    let p = parent_percent.to_bits();
    let mut child_percent = narrow(x87_add(
        x87_mul(x87_sub(1.0, x87_load32(p)), wide(lerp)),
        x87_m32(p),
    ));
    if level <= 1 {
        child_percent = narrow(x87_mul(wide(child_percent), wide(child_percent)));
    }
    let (near, _) = segment_vertices(e, base, child_entry);
    typed_call!(
        FAMILY,
        0x00b1_1050,
        compute(
            e,
            Ptr::new(child_branch),
            seed,
            x87_quiet(size),
            level,
            Ptr::new(interpolated),
            x87_quiet(lerp),
            x87_quiet(child_percent),
            Ptr::new(near + TRANSFORM),
            Ptr::new(near),
            geometry,
            leaves,
            x87_quiet(child_weight),
            wind_group,
            x87_quiet(child_radius)
        )
    );
    if frond_guide_at(e, level) {
        let doomed = e.mem.u32(child_entry + 8);
        if doomed != 0 {
            typed_call!(FAMILY, 0x00b1_0e90, destruct(e, Ptr::new(doomed)));
            e.call(OPERATOR_DELETE, &args![doomed]);
        }
        e.mem.set_u32(child_entry + 8, 0);
    } else {
        typed_call!(
            FAMILY,
            0x00b1_e4c0,
            super::vector_storage::push_triple(
                e,
                Ptr::new(base.wrapping_add(CHILDREN)),
                Ptr::new(child_entry)
            )
        );
    }
}
