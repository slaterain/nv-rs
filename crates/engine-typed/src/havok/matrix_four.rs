//! Four-by-four matrices, plane intersections and constraint type callbacks.
//! Preserve the SSE lane order and round scalar operations at thread precision.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
/// `hkMatrix3::invert` (`00cd4f10`, `this` = the matrix of three rows, one float word:
/// the tolerance; answers 0 on success).
const MATRIX3_INVERT: u32 = 0x00cd_4f10;
/// The float `1.19e-7` (`0104da4c`) the inverting functions pass as their tolerance, the zero
/// (`01011d78`) and the zero vector (`010c7160`) of the plane helpers.
const TOLERANCE: u32 = 0x0104_da4c;
const ZERO: u32 = 0x0101_1d78;
const CONSTANT_VECTOR: u32 = 0x010c_7160;

type Lanes = [f32; 4];

/// A `MOVAPS` load of four lanes.
fn load(e: &Engine, at: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("fixed matrix index")))
    })
}

/// A `MOVAPS` store of four lanes.
fn store(e: &mut Engine, at: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            at.wrapping_add(4 * u32::try_from(lane).expect("fixed matrix index")),
            *value,
        );
    }
}

fn mul(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] * b[lane])
}

fn add(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] + b[lane])
}

fn sub(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] - b[lane])
}

/// `SHUFPS v, v, 0`: lane 0 in all four.
fn broadcast(value: f32) -> Lanes {
    [value; 4]
}

/// `FLD dword` then `FSTP dword` from `from` to `to`: the float's bits, a signalling NaN made
/// quiet.
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

/// The sum of the three lowest lanes as two `ADDSS` over shuffled copies form it: `v2 + (v1 +
/// v0)`.
fn lane_sum(v: Lanes) -> f32 {
    v[2] + (v[1] + v[0])
}

// Typed from 00de87c0
/// Transposes the 4x4 matrix at `this` in place (the engine map has no name), thiscall: swaps
/// the elements `(0, 1)` with `(1, 0)`, `(0, 2)` with `(2, 0)`, `(0, 3)` with `(3, 0)`, `(1, 2)`
/// with `(2, 1)`, `(1, 3)` with `(3, 1)` and `(2, 3)` with `(3, 2)`, each through the x87
/// stack (so both come out quiet) and a stack word.
pub fn transpose_four(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    for (low, high) in [
        (0x04, 0x10),
        (0x08, 0x20),
        (0x0c, 0x30),
        (0x18, 0x24),
        (0x1c, 0x34),
        (0x2c, 0x38),
    ] {
        // the exe swaps `[me + high]` with `[me + low]` through a stack word:
        // `tmp = high; high = low; low = tmp`
        let temporary = x87_quiet_bits(e.mem.u32(me.wrapping_add(high)));
        copy_float(e, me.wrapping_add(low), me.wrapping_add(high));
        e.mem
            .set_u32(me.wrapping_add(low), x87_quiet_bits(temporary));
    }
}

// Typed from 00de88a0
/// Scales a matrix by a scalar (the engine map has no name), thiscall with two words
/// `(scalar, matrix)`: row by row, the first lane of the vector at `scalar` (re-read for every
/// row, so a `scalar` inside `this` changes under it) broadcast and multiplied by the row of
/// `matrix`, the result stored in the row of `this`.
pub fn scale_into(e: &mut Engine, this: Ptr, scalar: Ptr, matrix: Ptr) {
    for row in 0..4u32 {
        let factor = load(e, scalar.addr())[0];
        let values = load(e, matrix.addr().wrapping_add(0x10 * row));
        store(
            e,
            this.addr().wrapping_add(0x10 * row),
            engine_core::sse::mulps(broadcast(factor), values),
        );
    }
}

// Typed from 00de8910
/// Inverts the 4x4 matrix at `this` in place (the engine map has no name; the shape of
/// `hkMatrix4::invert`), thiscall with the tolerance as one float word. The twelve 2x2
/// minors of the matrix are formed in the x87 (each `float` stored), the determinant `det` as
/// their sum of products. When `|det| <= tolerance` (a NaN determinant or tolerance goes the
/// other way) the matrix is left alone and 1 returned. Otherwise the sixteen cofactors are
/// formed in the x87 (each stored as a float) and the result is `float(1 / det)` times the
/// cofactor matrix, stored through `00de88a0`; the answer is 0.
pub fn invert_four(e: &mut Engine, this: Ptr, tolerance: f32) -> u32 {
    let base = this.addr();
    let m = |e: &Engine, index: u32| e.mem.u32(base.wrapping_add(4 * index));
    // the 2x2 minors, as stored floats
    let minor = |e: &Engine, a: u32, b: u32, c: u32, d: u32| -> u32 {
        store_float(rounded(
            rounded(x87_load32(m(e, a)) * x87_m32(m(e, b)))
                - rounded(x87_load32(m(e, c)) * x87_m32(m(e, d))),
        ))
    };
    let t20 = minor(e, 0, 5, 1, 4);
    let t28 = minor(e, 9, 0, 1, 8);
    let t18 = minor(e, 0, 13, 1, 12);
    let t14 = minor(e, 9, 4, 8, 5);
    let t10 = minor(e, 13, 4, 12, 5);
    let t0c = minor(e, 8, 13, 12, 9);
    let t08 = minor(e, 7, 2, 6, 3);
    let t00 = minor(e, 11, 2, 3, 10);
    let t04 = minor(e, 15, 2, 14, 3);
    let t2c = minor(e, 11, 6, 7, 10);
    let t24 = minor(e, 15, 6, 14, 7);
    let t1c = minor(e, 15, 10, 14, 11);
    // the names of the x87 stack values and stored temporaries the exe uses
    let (a, b, c, d, ee) = (t1c, t20, t24, t28, t2c);
    let (f, g, h, i, j, k, l) = (t18, t04, t14, t00, t10, t08, t0c);
    let fl = x87_load32;
    let qm = x87_m32;
    // the determinant
    let ab = rounded(fl(a) * fl(b));
    let cd = rounded(fl(c) * fl(d));
    let x1 = rounded(ab - cd);
    let x2 = rounded(x1 + rounded(fl(ee) * qm(f)));
    let x3 = rounded(x2 + rounded(fl(g) * qm(h)));
    let x4 = rounded(x3 - rounded(fl(i) * qm(j)));
    let x5 = rounded(x4 + rounded(fl(k) * qm(l)));
    let det_bits = store_float(x5);
    let det = fl(det_bits);
    let reciprocal_bits = store_float(rounded(1.0 / det));
    let magnitude = fl(store_float(det.abs()));
    let epsilon = fl(tolerance.to_bits());
    if epsilon >= magnitude {
        return 1;
    }
    let n = |index: u32| m(e, index);
    let out: [u32; 16] = [
        store_float(rounded(
            rounded(rounded(fl(a) * qm(n(5))) - rounded(fl(n(9)) * fl(c)))
                + rounded(fl(ee) * qm(n(13))),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(9)) * qm(g)) - rounded(fl(n(1)) * fl(a)))
                - rounded(fl(i) * qm(n(13))),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(1)) * fl(c)) - rounded(fl(g) * qm(n(5))))
                + rounded(fl(k) * qm(n(13))),
        )),
        store_float(rounded(
            rounded(rounded(fl(i) * qm(n(5))) - rounded(fl(n(1)) * fl(ee)))
                - rounded(fl(n(9)) * qm(k)),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(8)) * fl(c)) - rounded(fl(a) * qm(n(4))))
                - rounded(fl(n(12)) * fl(ee)),
        )),
        store_float(rounded(
            rounded(rounded(fl(a) * fl(n(0))) - rounded(fl(n(8)) * fl(g)))
                + rounded(fl(n(12)) * qm(i)),
        )),
        store_float(rounded(
            rounded(rounded(fl(g) * fl(n(4))) - rounded(fl(c) * fl(n(0))))
                - rounded(fl(n(12)) * fl(k)),
        )),
        store_float(rounded(
            rounded(rounded(fl(ee) * fl(n(0))) - rounded(fl(i) * qm(n(4))))
                + rounded(fl(k) * qm(n(8))),
        )),
        store_float(rounded(
            rounded(fl(n(15)) * fl(h))
                + rounded(rounded(fl(n(7)) * fl(l)) - rounded(fl(n(11)) * fl(j))),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(11)) * fl(f)) - rounded(fl(l) * fl(n(3))))
                - rounded(fl(n(15)) * fl(d)),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(3)) * fl(j)) - rounded(fl(n(7)) * fl(f)))
                + rounded(fl(n(15)) * fl(b)),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(7)) * fl(d)) - rounded(fl(n(3)) * fl(h)))
                - rounded(fl(n(11)) * fl(b)),
        )),
        store_float(rounded(
            rounded(rounded(fl(j) * qm(n(10))) - rounded(fl(n(6)) * qm(l)))
                - rounded(fl(n(14)) * fl(h)),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(2)) * qm(l)) - rounded(fl(f) * qm(n(10))))
                + rounded(fl(n(14)) * fl(d)),
        )),
        store_float(rounded(
            rounded(rounded(fl(f) * fl(n(6))) - rounded(fl(j) * fl(n(2))))
                - rounded(fl(n(14)) * fl(b)),
        )),
        store_float(rounded(
            rounded(fl(b) * fl(n(10)))
                + rounded(rounded(fl(h) * qm(n(2))) - rounded(fl(d) * fl(n(6)))),
        )),
    ];
    // the cofactors and the reciprocal go to stack memory, then `00de88a0` scales them into
    // the matrix
    e.with_stack(0x80, |e, frame| {
        let scalar = frame.addr() + 0x30;
        let cofactors = frame.addr() + 0x40;
        store(e, scalar, [f32::from_bits(reciprocal_bits), 0.0, 0.0, 0.0]);
        for (index, bits) in out.iter().enumerate() {
            e.mem.set_u32(
                cofactors + 4 * u32::try_from(index).expect("fixed matrix index"),
                *bits,
            );
        }
        typed_call!(
            FAMILY,
            0x00de_88a0,
            scale_into(e, this, Ptr::new(scalar), Ptr::new(cofactors))
        );
    });
    0
}

// Typed from 00de8c50
/// Copies a 4x4 matrix and inverts the copy (the engine map has no name; the shape of
/// `hkMatrix4::setInverse`), thiscall with two words `(source, tolerance)`: the four rows of
/// `source` go to `this`, then `00de8910` runs on `this` with the tolerance (a float through
/// the x87 stack). Answers its result.
pub fn invert_source(e: &mut Engine, this: Ptr, source: Ptr, tolerance: f32) -> u32 {
    for row in 0..4u32 {
        let values = load(e, source.addr().wrapping_add(0x10 * row));
        store(e, this.addr().wrapping_add(0x10 * row), values);
    }
    typed_call!(
        FAMILY,
        0x00de_8910,
        invert_four(e, this, x87_quiet(tolerance))
    )
}

// Typed from 00de8c90
/// Adds a matrix (the engine map has no name), thiscall with one word `other`: every row of
/// `this` becomes the row of `other` plus the row of `this` (lane by lane `SSE` addition, the
/// operand of `other` first).
pub fn add_four(e: &mut Engine, this: Ptr, other: Ptr) {
    for row in 0..4u32 {
        let mine = load(e, this.addr().wrapping_add(0x10 * row));
        let theirs = load(e, other.addr().wrapping_add(0x10 * row));
        store(e, this.addr().wrapping_add(0x10 * row), add(theirs, mine));
    }
}

// Typed from 00de8ce0
/// Subtracts a matrix (the engine map has no name), thiscall with one word `other`: every row
/// of `this` becomes its row minus the row of `other`.
pub fn subtract_four(e: &mut Engine, this: Ptr, other: Ptr) {
    for row in 0..4u32 {
        let theirs = load(e, other.addr().wrapping_add(0x10 * row));
        let mine = load(e, this.addr().wrapping_add(0x10 * row));
        store(e, this.addr().wrapping_add(0x10 * row), sub(mine, theirs));
    }
}

// Typed from 00de8d30
/// Scales the matrix in place by a scalar (the engine map has no name), thiscall with one word
/// `scalar`: every row of `this` becomes the first lane of the vector at `scalar` (re-read
/// for every row) times the row.
pub fn scale_rows(e: &mut Engine, this: Ptr, scalar: Ptr) {
    for row in 0..4u32 {
        let factor = load(e, scalar.addr())[0];
        let values = load(e, this.addr().wrapping_add(0x10 * row));
        store(
            e,
            this.addr().wrapping_add(0x10 * row),
            engine_core::sse::mulps(broadcast(factor), values),
        );
    }
}

// Typed from 00de8da0
/// Matrix product (the engine map has no name; the shape of `hkMatrix4::setMul`), thiscall
/// with two words `(first, second)`: copies `first` to a stack matrix and transposes it
/// (`00de87c0`); element `(r, c)` of `this` is then the dot product of row `r` of `second` and
/// row `c` of the transposed copy, so row `r` of `this` is the sum over `k` of
/// `second[r][k]` times row `k` of `first`. A dot product is `(p1 + p3) + (p0 + p2)` of the
/// four lane products `p`; the sum goes through the x87 stack (a signalling NaN comes out
/// quiet) into `this`. The row of `second` is read again for every element, so an output
/// that is also `second` changes under the loop.
pub fn product_four(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    e.with_stack(0x40, |e, frame| {
        let transposed = frame.addr();
        for row in 0..4u32 {
            let values = load(e, first.addr().wrapping_add(0x10 * row));
            store(e, transposed + 0x10 * row, values);
        }
        typed_call!(FAMILY, 0x00de_87c0, transpose_four(e, Ptr::new(transposed)));
        for row in 0..4u32 {
            let row_address = second.addr().wrapping_add(0x10 * row);
            for column in 0..4u32 {
                let theirs = load(e, row_address);
                let mine = load(e, transposed + 0x10 * column);
                let products = mul(theirs, mine);
                let swapped = [products[2], products[3], products[0], products[1]];
                let pairs = add(swapped, products);
                let crossed = [pairs[1], pairs[0], pairs[3], pairs[2]];
                let sum = add(crossed, pairs)[0];
                e.mem.set_u32(
                    this.addr().wrapping_add(0x10 * row + 4 * column),
                    x87_quiet_bits(sum.to_bits()),
                );
            }
        }
    });
}

// Typed from 00de8e50
/// Multiplies in place (the engine map has no name), thiscall with one word `other`:
/// `00de8da0` into a stack matrix with `(this, other)` as its two words, then the four rows
/// of that matrix are copied into `this`.
pub fn postmultiply_four(e: &mut Engine, this: Ptr, other: Ptr) {
    e.with_stack(0x40, |e, frame| {
        let temporary = frame.addr();
        typed_call!(
            FAMILY,
            0x00de_8da0,
            product_four(e, Ptr::new(temporary), this, other)
        );
        for row in 0..4u32 {
            let values = load(e, temporary + 0x10 * row);
            store(e, this.addr().wrapping_add(0x10 * row), values);
        }
    });
}

// Typed from 00de8f10
/// Sets the last lane of each row of the matrix (the engine map has no name), thiscall:
/// `0.0` at `+0x2c`, `+0x1c` and `+0xc`, `1.0` at `+0x3c`.
pub fn set_homogeneous_column(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_f32(me.wrapping_add(0x2c), 0.0);
    e.mem.set_f32(me.wrapping_add(0x1c), 0.0);
    e.mem.set_f32(me.wrapping_add(0xc), 0.0);
    e.mem.set_f32(me.wrapping_add(0x3c), 1.0);
}

// Typed from 00de9080
/// Copies a 4x4 matrix element by element (the engine map has no name), thiscall with one word
/// `source`: sixteen `FLD`/`FSTP` pairs, so a signalling NaN is stored quiet.
pub fn copy_quiet(e: &mut Engine, this: Ptr, source: Ptr) {
    for element in 0..16u32 {
        copy_float(
            e,
            source.addr().wrapping_add(4 * element),
            this.addr().wrapping_add(4 * element),
        );
    }
}

// Typed from 00de90f0
/// Copies a matrix and makes it affine (the engine map has no name), thiscall with one word
/// `source`: the four rows are copied with `MOVAPS`, then `0.0` is stored at `+0xc`, `+0x1c`
/// and `+0x2c` and `1.0` at `+0x3c`.
pub fn copy_affine(e: &mut Engine, this: Ptr, source: Ptr) {
    for row in 0..4u32 {
        let values = load(e, source.addr().wrapping_add(0x10 * row));
        store(e, this.addr().wrapping_add(0x10 * row), values);
    }
    let me = this.addr();
    e.mem.set_f32(me.wrapping_add(0xc), 0.0);
    e.mem.set_f32(me.wrapping_add(0x1c), 0.0);
    e.mem.set_f32(me.wrapping_add(0x2c), 0.0);
    e.mem.set_f32(me.wrapping_add(0x3c), 1.0);
}

/// The stack matrix and the inversion both `00de9140` and `00de9270` start with: the four rows
/// of `source` are copied into the matrix at `temporary`, which `00de8910` then inverts with
/// the tolerance at `0104da4c` (a float through the x87 stack).
fn inverted_copy(e: &mut Engine, temporary: u32, source: u32) {
    for row in 0..4u32 {
        let values = load(e, source.wrapping_add(0x10 * row));
        store(e, temporary + 0x10 * row, values);
    }
    let tolerance = x87_quiet(e.mem.f32(TOLERANCE));
    typed_call!(
        FAMILY,
        0x00de_8910,
        invert_four(e, Ptr::new(temporary), tolerance)
    );
}

// Typed from 00de9140
/// Composes a matrix with the inverse of another (the engine map has no name), thiscall with
/// two words `(transform, other)`: `other` is copied to a stack matrix `T` and inverted
/// (`00de8910` with the tolerance at `0104da4c`, its answer ignored); with `A` the rows of
/// `transform`, row `i` of `this` for `i` in `0..3` is `(T[i].x * A0 + T[i].y * A1) + T[i].z *
/// A2` and row 3 is `((T[3].x * A0 + T[3].y * A1) + T[3].z * A2) + A3`.
pub fn inverse_transform_product(e: &mut Engine, this: Ptr, transform: Ptr, other: Ptr) {
    e.with_stack(0x60, |e, frame| {
        let t = frame.addr();
        inverted_copy(e, t, other.addr());
        let rows: [Lanes; 4] = std::array::from_fn(|row| {
            load(
                e,
                transform
                    .addr()
                    .wrapping_add(0x10 * u32::try_from(row).expect("fixed matrix index")),
            )
        });
        let t_rows: [Lanes; 4] = std::array::from_fn(|row| {
            load(
                e,
                t + 0x10 * u32::try_from(row).expect("fixed matrix index"),
            )
        });
        let xy = |row: usize| {
            add(
                mul(broadcast(t_rows[row][0]), rows[0]),
                mul(broadcast(t_rows[row][1]), rows[1]),
            )
        };
        let z = |row: usize| mul(broadcast(t_rows[row][2]), rows[2]);
        let first = add(xy(0), z(0));
        let second = add(z(1), xy(1));
        let third = add(z(2), xy(2));
        let fourth = add(add(xy(3), z(3)), rows[3]);
        store(e, this.addr(), first);
        store(e, this.addr().wrapping_add(0x10), second);
        store(e, this.addr().wrapping_add(0x20), third);
        store(e, this.addr().wrapping_add(0x30), fourth);
    });
}

// Typed from 00de9270
/// Multiplies a matrix with the inverse of another (the engine map has no name), thiscall with
/// two words `(first, other)`: `other` is copied to a stack matrix and inverted as in
/// `00de9140`, then `00de8da0` runs with `this`, `first` and the inverse.
pub fn product_inverse(e: &mut Engine, this: Ptr, first: Ptr, other: Ptr) {
    e.with_stack(0x60, |e, frame| {
        let t = frame.addr();
        inverted_copy(e, t, other.addr());
        typed_call!(
            FAMILY,
            0x00de_8da0,
            product_four(e, this, first, Ptr::new(t))
        );
    });
}

// Typed from 00de92d0
/// Intersection point of three planes (the engine map has no name), cdecl with four words
/// `(a, b, c, out)`; each plane is a vector whose `w` lane is the offset. Builds the matrix
/// `M` whose row `i` is `(a[i], b[i], c[i], 0)` (the zero from `01011d78`) and the vector
/// `v = (k - a.w, k - b.w, k - c.w, 0)` with `k` the first lane of the vector at `010c7160`
/// (`k - b.w` and `k - c.w` go through the x87 stack and come out quiet), inverts `M` with
/// `hkMatrix3::invert` (`00cd4f10`, the tolerance at `0104da4c`) and, when that succeeds,
/// stores `(v.x * R0 + v.y * R1) + v.z * R2` (`R` the rows of the inverse) at `out` and
/// answers true; otherwise answers false and writes nothing.
pub fn intersect_planes(e: &mut Engine, a: Ptr, b: Ptr, c: Ptr, out: Ptr) -> bool {
    e.with_stack(0x60, |e, frame| {
        let f = frame.addr();
        let constant = load(e, CONSTANT_VECTOR)[0];
        let zero = e.mem.f32(ZERO);
        let c_w = load(e, c.addr())[3];
        let for_c = f32::from_bits(x87_quiet_bits((constant - c_w).to_bits()));
        let b_w = load(e, b.addr())[3];
        let for_b = f32::from_bits(x87_quiet_bits((constant - b_w).to_bits()));
        let a_w = load(e, a.addr())[3];
        let for_a = constant - a_w;
        let tolerance = x87_quiet_bits(e.mem.u32(TOLERANCE));
        store(e, f + 0x10, [for_a, for_b, for_c, zero]);
        let rows = [
            [
                load(e, a.addr())[0],
                load(e, b.addr())[0],
                load(e, c.addr())[0],
                zero,
            ],
            [
                load(e, a.addr())[1],
                load(e, b.addr())[1],
                load(e, c.addr())[1],
                zero,
            ],
            [
                load(e, a.addr())[2],
                load(e, b.addr())[2],
                load(e, c.addr())[2],
                zero,
            ],
        ];
        for (index, row) in rows.iter().enumerate() {
            store(
                e,
                f + 0x20 + 0x10 * u32::try_from(index).expect("fixed matrix index"),
                *row,
            );
        }
        let status = e.call(MATRIX3_INVERT, &args![f + 0x20, tolerance]).u32();
        if status != 0 {
            return false;
        }
        let v = load(e, f + 0x10);
        let r0 = load(e, f + 0x20);
        let r1 = load(e, f + 0x30);
        let r2 = load(e, f + 0x40);
        let point = add(
            add(mul(broadcast(v[0]), r0), mul(broadcast(v[1]), r1)),
            mul(broadcast(v[2]), r2),
        );
        store(e, out.addr(), point);
        true
    })
}

// Typed from 00de9410
/// Where a segment crosses a plane (the engine map has no name), cdecl with four words `(a,
/// b, c, out)`: the segment runs from the point `a` to the point `b`, `c` is the plane (normal
/// in the first three lanes, offset in `w`). `d = dot3((b - a) * c)` (lane sum `v2 + (v1 + v0)`)
/// must satisfy `tolerance < d * d` (the float at `0104da4c`; the product rounded to a float,
/// compared on the x87 stack; a NaN fails) or the answer is false and nothing is written.
/// Otherwise `(k - (dot3(c * a) + c.w)) / d` (`k` the first lane of the vector at
/// `010c7160`, the dot as above) goes through the x87 stack to `out`, and the answer is
/// true.
pub fn intersect_planes_cross(e: &mut Engine, a: Ptr, b: Ptr, c: Ptr, out: Ptr) -> bool {
    let tolerance = x87_load32(e.mem.u32(TOLERANCE));
    let start = load(e, a.addr());
    let end = load(e, b.addr());
    let plane = load(e, c.addr());
    let along = mul(sub(end, start), plane);
    let d = lane_sum(along);
    let squared = d * d;
    // `FCOMP` then `JP`: false unless the tolerance is below the square (a NaN is not).
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(tolerance < x87_m32(squared.to_bits())) {
        return false;
    }
    let weighted = mul(plane, start);
    let dot = lane_sum(weighted) + plane[3];
    let constant = load(e, CONSTANT_VECTOR)[0];
    let parameter = (constant - dot) / d;
    e.mem
        .set_u32(out.addr(), x87_quiet_bits(parameter.to_bits()));
    true
}

// Typed from 00de8540
pub fn hkp_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8140
pub fn hkp_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8550
pub fn hkp_bridge_constraint_atom_finish(e: &mut Engine, object: Ptr, finishing: u32) {
    if object.addr() != 0 && finishing != 0 {
        let word = e.mem.u32(object.addr() + 8);
        e.call(0x00d2_1ce0, &args![object.addr(), word]);
    }
}

// Typed from 00de8160
pub fn hkp_bridge_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8570
pub fn hkp_bridge_atoms_finish(e: &mut Engine, object: Ptr, finishing: u32) {
    if object.addr() != 0 && finishing != 0 {
        let word = e.mem.u32(object.addr() + 8);
        e.call(0x00d2_1ce0, &args![object.addr(), word]);
    }
}

// Typed from 00de8180
pub fn hkp_bridge_atoms_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de81a0
pub fn hkp_simple_contact_constraint_atom_finish(e: &mut Engine, object: Ptr, finishing: u32) {
    if object.addr() != 0 {
        e.call(0x00d2_1de0, &args![object.addr(), finishing]);
    }
}

// Typed from 00de81c0
pub fn hkp_simple_contact_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8590
pub fn hkp_ball_socket_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de81e0
pub fn hkp_ball_socket_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de85a0
pub fn hkp_stiff_spring_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8200
pub fn hkp_stiff_spring_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8730
pub fn hkp_set_local_transforms_constraint_atom_finish(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00de8220
pub fn hkp_set_local_transforms_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de85b0
pub fn hkp_set_local_translations_constraint_atom_finish(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00de8240
pub fn hkp_set_local_translations_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de85c0
pub fn hkp_set_local_rotations_constraint_atom_finish(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00de8260
pub fn hkp_set_local_rotations_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de85d0
pub fn hkp_overwrite_pivot_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {
}

// Typed from 00de8280
pub fn hkp_overwrite_pivot_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de85e0
pub fn hkp_lin_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de82a0
pub fn hkp_lin_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de85f0
pub fn hkp_lin_soft_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de82c0
pub fn hkp_lin_soft_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8600
pub fn hkp_lin_limit_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de82e0
pub fn hkp_lin_limit_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8610
pub fn hkp2d_ang_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8300
pub fn hkp2d_ang_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8620
pub fn hkp_ang_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8320
pub fn hkp_ang_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8630
pub fn hkp_ang_limit_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8340
pub fn hkp_ang_limit_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8640
pub fn hkp_twist_limit_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8360
pub fn hkp_twist_limit_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8650
pub fn hkp_cone_limit_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8380
pub fn hkp_cone_limit_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8660
pub fn hkp_ang_friction_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de83a0
pub fn hkp_ang_friction_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8670
pub fn hkp_ang_motor_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de83c0
pub fn hkp_ang_motor_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8680
pub fn hkp_ragdoll_motor_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de83e0
pub fn hkp_ragdoll_motor_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8690
pub fn hkp_lin_friction_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8400
pub fn hkp_lin_friction_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de86a0
pub fn hkp_lin_motor_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8420
pub fn hkp_lin_motor_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de86b0
pub fn hkp_pulley_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8440
pub fn hkp_pulley_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de86c0
pub fn hkp_modifier_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8460
pub fn hkp_modifier_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de86d0
pub fn hkp_soft_contact_modifier_constraint_atom_finish(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00de8480
pub fn hkp_soft_contact_modifier_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de86e0
pub fn hkp_mass_changer_modifier_constraint_atom_finish(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00de84a0
pub fn hkp_mass_changer_modifier_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de86f0
pub fn hkp_center_of_mass_changer_modifier_constraint_atom_finish(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00de84c0
pub fn hkp_center_of_mass_changer_modifier_constraint_atom_cleanup(
    _e: &mut Engine,
    _unused_0: Ptr,
) {
}

// Typed from 00de8700
pub fn hkp_viscous_surface_modifier_constraint_atom_finish(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00de84e0
pub fn hkp_viscous_surface_modifier_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8710
pub fn hkp_moving_surface_modifier_constraint_atom_finish(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00de8500
pub fn hkp_moving_surface_modifier_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8720
pub fn hkp_ignore_modifier_constraint_atom_finish(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {
}

// Typed from 00de8520
pub fn hkp_ignore_modifier_constraint_atom_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8740
pub fn hk_aabb_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8760
pub fn hk_aabb_uint32_cleanup(_e: &mut Engine, _unused_0: Ptr) {}
/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
