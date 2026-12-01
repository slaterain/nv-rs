//! The matrix and vector maths the scene graph's update and culling call each frame (the exe's
//! global functions' unit): `NiMatrix3::Inverse_ov2` (`004b46a0`, the skinned geometry's bound
//! inverts each bone's rotation through [`super::skin`]) with `NiMatrix3::Inverse` (`004b45b0`) and
//! its zero matrix (`004b4600`), the row vector times a matrix (`004b3ae0`, the billboard's
//! `OnVisible` and the drawn rotation), the linear interpolation (`004b3ab0`), the distance against
//! a radius (`004b5440`, `004b5470`) and a map's first item (`004b9ba0`, the cell's reference
//! walks).
//!
//! A matrix is nine floats by rows; a point three floats.
//!
//! **Floats.** Each is x87 arithmetic between float stores, done through engine-core's x87 steps:
//! each step rounds to the running control word's precision as the exe's instruction does on that
//! thread (24 bits on main, 53 on the others, with the x87's wider exponent and its choice of NaN),
//! a float loaded by `FLD` has a signalling NaN quieted, a memory operand keeps it signalling. The
//! translations do the same steps (they rounded a sum of products once before this family took
//! them).

use super::FAMILY;
use crate::pathing::{self, point};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_dot3_store32, x87_load32, x87_m32, x87_mul, x87_mul_store32,
    x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The determinant at or below which `Inverse_ov2` calls a matrix singular (the double 1e-6 at
/// `01017cf8`).
const SINGULAR_DETERMINANT: u32 = 0x0101_7cf8;
/// A float's absolute value (`00408820`, `cdecl(value)`, `ST0`): through `00408840` to the C runtime's
/// `fabs`.
const FLOAT_ABSOLUTE_VALUE: u32 = 0x0040_8820;

/// `Inverse_ov2`'s adjugate, entry by entry in the exe's order: `out[k] = this[a] this[b] - this[c]
/// this[d]` for `[a, b, c, d]`.
const ADJUGATE: [[u32; 4]; 9] = [
    [4, 8, 5, 7],
    [2, 7, 1, 8],
    [1, 5, 2, 4],
    [5, 6, 3, 8],
    [0, 8, 2, 6],
    [2, 3, 0, 5],
    [3, 7, 4, 6],
    [1, 6, 0, 7],
    [0, 4, 1, 3],
];

/// The word `i` floats past `base`.
fn word(e: &Engine, base: u32, i: u32) -> u32 {
    e.mem.u32(base.wrapping_add(4 * i))
}

// Typed from 004b46a0
/// `NiMatrix3::Inverse_ov2` (Xbox PDB; `thiscall(this, out)`, `RET 4`): the adjugate of `this` into
/// `out` (each entry `FLD`, `FMUL`, `FLD`, `FMUL`, `FSUBP`, `FSTP dword`, reading `this` afresh, so
/// an `out` that is `this` sees the entries already written), the determinant (`this`'s first row
/// times `out`'s first column, stored as a float). When its absolute value (`00408820`, by
/// address: it ends in the C runtime's `fabs`, which saves and restores the control word and sets
/// `errno` for a NaN or an infinity) is at most 1e-6 the answer is false with the adjugate left in `out`; otherwise `out`
/// is scaled by the reciprocal (`FLD1; FDIVRP`, stored as a float), entry by entry, and the answer is
/// true. An unordered determinant scales too (`FCOMP; TEST AH, 0x41; JP`).
pub fn inverse_into(e: &mut Engine, this: Ptr, out: Ptr) -> bool {
    let (m, o) = (this.addr(), out.addr());
    for (k, [a, b, c, d]) in (0u32..).zip(ADJUGATE) {
        let first = x87_mul(x87_load32(word(e, m, a)), x87_m32(word(e, m, b)));
        let second = x87_mul(x87_load32(word(e, m, c)), x87_m32(word(e, m, d)));
        e.mem
            .set_u32(o.wrapping_add(4 * k), x87_store32(x87_sub(first, second)));
    }
    let row = [word(e, m, 0), word(e, m, 1), word(e, m, 2)];
    let column = [word(e, o, 0), word(e, o, 3), word(e, o, 6)];
    let determinant = x87_dot3_store32(row, column);
    let magnitude = e
        .call(FLOAT_ABSOLUTE_VALUE, &args![f32::from_bits(determinant)])
        .f64();
    let limit = f64::from_bits(e.mem.u64(SINGULAR_DETERMINANT));
    if magnitude <= limit {
        return false;
    }
    let reciprocal = x87_store32(x87_div(1.0, x87_load32(determinant)));
    for i in 0..9 {
        let scaled = x87_mul_store32(word(e, o, i), reciprocal);
        e.mem.set_u32(o.wrapping_add(4 * i), scaled);
    }
    true
}

// Typed from 004b45b0
/// `NiMatrix3::Inverse` (Xbox PDB; `thiscall(this, out)`, `RET 4`): [`inverse_into`] a 0x24-byte
/// local (its empty constructor `006815c0` does nothing), zeroed ([`zero`]) when `this` is singular,
/// copied word for word into `out`, which it returns.
pub fn inverse(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    e.with_stack(0x24, |e, local| {
        if !typed_call!(FAMILY, 0x004b_46a0, inverse_into(e, this, local)) {
            typed_call!(FAMILY, 0x004b_4600, zero(e, local));
        }
        for i in 0..9 {
            let w = word(e, local.addr(), i);
            e.mem.set_u32(out.addr().wrapping_add(4 * i), w);
        }
    });
    out
}

// Typed from 004b4600
/// The zero matrix (`thiscall(this)`): each column set to `(0, 0, 0)` by `004b4660` (`FLDZ`, pushed,
/// `FLD; FSTP` into the column: done here), the first column first.
pub fn zero(e: &mut Engine, this: Ptr) {
    for column in 0..3u32 {
        for row in 0..3u32 {
            e.mem
                .set_u32(this.addr().wrapping_add(4 * (3 * row + column)), 0);
        }
    }
}

// Typed from 004b3ae0
/// The row vector times a matrix (`cdecl(out, vector, matrix)`): each component `FLD` the vector's
/// axis, `FMUL` the matrix's entry, three products added in order with `FADDP`, stored as a float,
/// z first, then y, then x; pushed through the x87 stack into the point's constructor (`00416870`).
/// Returns `out`.
pub fn row_times(e: &mut Engine, out: Ptr, vector: Ptr, matrix: Ptr) -> Ptr {
    let v = [0, 1, 2].map(|i| word(e, vector.addr(), i));
    let component = |e: &Engine, c: u32| {
        let m = [0, 1, 2].map(|r| word(e, matrix.addr(), 3 * r + c));
        x87_quiet_bits(x87_dot3_store32(v, m))
    };
    let z = component(e, 2);
    let y = component(e, 1);
    let x = component(e, 0);
    typed_call!(leaf::FAMILY, 0x0041_6870, leaf::point3_new(e, out, x, y, z));
    out
}

// Typed from 004b3ab0
/// The linear interpolation (`cdecl(a, b, t0, t1, t)`, `ST0`): `FLD t; FSUB t0; FLD t1; FSUB t0;
/// FDIVP; FLD b; FSUB a; FMULP; FADD a`, stored as a float and loaded back.
pub fn lerp(_e: &mut Engine, a: f32, b: f32, t0: f32, t1: f32, t: f32) -> f32 {
    let (a, b, t0, t1, t) = (
        a.to_bits(),
        b.to_bits(),
        t0.to_bits(),
        t1.to_bits(),
        t.to_bits(),
    );
    let ratio = x87_div(
        x87_sub(x87_load32(t), x87_m32(t0)),
        x87_sub(x87_load32(t1), x87_m32(t0)),
    );
    let span = x87_sub(x87_load32(b), x87_m32(a));
    f32::from_bits(x87_store32(x87_add(x87_mul(ratio, span), x87_m32(a))))
}

// Typed from 004b5440
/// The distance between two points against a radius (`cdecl(this, other, radius)`): `this - other`
/// into a 12-byte local (`NiPoint3::operator-`, the pathing family's), then [`length_against`] with
/// the radius pushed through the x87 stack.
pub fn distance_against(e: &mut Engine, this: Ptr, other: Ptr, radius: f32) -> i32 {
    let radius = f32::from_bits(x87_quiet_bits(radius.to_bits()));
    e.with_stack(12, |e, local| {
        let difference = typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            point::subtract(e, this.cast(), local.cast(), other.cast())
        );
        typed_call!(
            FAMILY,
            0x004b_5470,
            length_against(e, difference.cast(), radius)
        )
    })
}

// Typed from 004b5470
/// A vector's squared length against a radius's square (`cdecl(vector, radius)`): the length
/// (`004a7290`, the pathing family's) stored as a float, `FLD radius; FMUL radius` stored as a float,
/// compared: -1 when the square of the radius is the larger, 1 when it is the smaller, 0 when they are
/// equal or unordered (`FCOMPP`, `TEST AH, 0x41`, then `TEST AH, 5; JP`).
pub fn length_against(e: &mut Engine, vector: Ptr, radius: f32) -> i32 {
    let length = typed_call!(
        pathing::FAMILY,
        0x004a_7290,
        point::length_squared(e, vector.cast())
    );
    let square = f32::from_bits(x87_mul_store32(radius.to_bits(), radius.to_bits()));
    if square > length {
        -1
    } else if square < length {
        1
    } else {
        0
    }
}

// Typed from 004b9ba0
/// A map's first item (`thiscall(this)`): the first non-empty bucket's head (the bucket count at +4,
/// the buckets at +8), or 0.
pub fn map_first(e: &mut Engine, this: Ptr) -> u32 {
    let t = this.addr();
    let count = e.mem.u32(t.wrapping_add(4));
    let buckets = e.mem.u32(t.wrapping_add(8));
    (0..count)
        .map(|i| e.mem.u32(buckets.wrapping_add(i.wrapping_mul(4))))
        .find(|head| *head != 0)
        .unwrap_or(0)
}
