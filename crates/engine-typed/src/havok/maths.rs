//! Havok's matrix, transform and quaternion maths the step and the agents run for every body and
//! pair: `hkMatrix3::setTranspose`, `hkTransform::setInverse`, `setMul` and `setMulInverseMul`,
//! `hkQuaternion::setMul` and the rotation matrix of a quaternion. A matrix is three 16-byte columns
//! (the fourth lane padding); a transform adds the translation as a fourth column. SSE maths, `f32`
//! lane by lane in the exe's order; the loads and stores keep the exe's order, so a result that
//! overlaps an operand comes out as the exe's.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The sign masks the exe flips lanes with (`XORPS`): every lane (`010c44d0`), lanes 1 to 3
/// (`010c8780`) and lanes 0, 2 and 3 (`010c8770`); and `(1, 0, 0, 0)` (`010c7180`).
const SIGN_ALL: u32 = 0x010c_44d0;
const SIGN_LANES_1_TO_3: u32 = 0x010c_8780;
const SIGN_LANES_0_2_3: u32 = 0x010c_8770;
const UNIT_FIRST_LANE: u32 = 0x010c_7180;

pub(super) type Vec4 = [f32; 4];

pub(super) fn load(e: &Engine, at: u32) -> Vec4 {
    [0u32, 4, 8, 12].map(|lane| e.mem.f32(at.wrapping_add(lane)))
}

pub(super) fn store(e: &mut Engine, at: u32, v: Vec4) {
    for (lane, value) in (0u32..).zip(v) {
        e.mem.set_f32(at.wrapping_add(4 * lane), value);
    }
}

/// `XORPS` with the four words at `mask`.
fn flip(e: &Engine, v: Vec4, mask: u32) -> Vec4 {
    let bits = [0u32, 4, 8, 12].map(|lane| e.mem.u32(mask.wrapping_add(lane)));
    core::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ bits[lane]))
}

fn zip(a: Vec4, b: Vec4, op: fn(f32, f32) -> f32) -> Vec4 {
    core::array::from_fn(|lane| op(a[lane], b[lane]))
}

// Typed from 00cd4ba0
/// `hkMatrix3::setTranspose` (Xbox PDB; `thiscall(this, &source)`): the diagonal copied, the padding
/// lanes zeroed and the off-diagonal pairs swapped, element by element in the exe's order (so a
/// matrix transposed onto itself comes out as the exe's), each copy through the x87.
pub fn set_transpose(e: &mut Engine, this: Ptr, source: Ptr) {
    let (to, from) = (this.addr(), source.addr());
    let copy = |e: &mut Engine, destination: u32, origin: u32| {
        let word = x87_quiet_bits(e.mem.u32(from.wrapping_add(origin)));
        e.mem.set_u32(to.wrapping_add(destination), word);
    };
    for offset in [0, 0x14, 0x28] {
        copy(e, offset, offset);
    }
    for offset in [0xc, 0x1c, 0x2c] {
        e.mem.set_u32(to.wrapping_add(offset), 0);
    }
    for (destination, origin) in [
        (0x4, 0x10),
        (0x10, 0x4),
        (0x8, 0x20),
        (0x20, 0x8),
        (0x18, 0x24),
        (0x24, 0x18),
    ] {
        copy(e, destination, origin);
    }
}

/// `(y * c1 + x * c0) + z * c2`, lane by lane.
pub(super) fn rotate(v: Vec4, columns: &[Vec4; 3]) -> Vec4 {
    core::array::from_fn(|lane| {
        (v[1] * columns[1][lane] + v[0] * columns[0][lane]) + v[2] * columns[2][lane]
    })
}

/// The three columns at `at`.
pub(super) fn columns(e: &Engine, at: u32) -> [Vec4; 3] {
    [0u32, 0x10, 0x20].map(|offset| load(e, at.wrapping_add(offset)))
}

// Typed from 00cb21e0
/// `hkTransform::setInverse` (Xbox PDB; `thiscall(this, &other)`): the rotation the transpose of
/// `other`'s ([`set_transpose`]), the translation the transposed rotation times `-other`'s
/// translation (the sign flip an `XORPS` with `010c44d0`).
pub fn set_inverse(e: &mut Engine, this: Ptr, other: Ptr) {
    typed_call!(FAMILY, 0x00cd_4ba0, set_transpose(e, this, other));
    let negated = flip(e, load(e, other.addr().wrapping_add(0x30)), SIGN_ALL);
    let rotation = columns(e, this.addr());
    store(
        e,
        this.addr().wrapping_add(0x30),
        rotate(negated, &rotation),
    );
}

// Typed from 00cb2240
/// `hkTransform::setMul` (Xbox PDB; `thiscall(this, &a, &b)`): `this = a * b`. `a`'s rotation is
/// loaded first; `b`'s four columns, last to first, each become `(x * a0 + y * a1) + z * a2`; then
/// `a`'s translation (read after, so `this == a` adds the product to itself) is added to the
/// translation.
pub fn set_mul(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) {
    let rotation = columns(e, a.addr());
    for column in (0..4u32).rev() {
        let v = load(e, b.addr().wrapping_add(0x10 * column));
        let product: Vec4 = core::array::from_fn(|lane| {
            (v[0] * rotation[0][lane] + v[1] * rotation[1][lane]) + v[2] * rotation[2][lane]
        });
        store(e, this.addr().wrapping_add(0x10 * column), product);
    }
    let translation = load(e, a.addr().wrapping_add(0x30));
    let product = load(e, this.addr().wrapping_add(0x30));
    store(
        e,
        this.addr().wrapping_add(0x30),
        zip(translation, product, |x, y| x + y),
    );
}

/// The rows the compiler's transpose of the columns at `at` leaves in its registers (their fourth
/// lanes as the shuffles leave them).
pub(super) fn rows(e: &Engine, at: u32) -> [Vec4; 3] {
    let [c0, c1, c2] = columns(e, at);
    [
        [c0[0], c1[0], c2[0], c2[1]],
        [c0[1], c1[1], c2[1], c2[3]],
        [c0[2], c1[2], c2[2], c2[3]],
    ]
}

// Typed from 00cb22f0
/// `hkTransform::setMulInverseMul` (Xbox PDB; `thiscall(this, &a, &b)`): `this = inverse(a) * b`.
/// `b`'s rotation columns times `a`'s transposed rotation (`(y * row1 + x * row0) + z * row2`), then
/// the same product of `b`'s translation minus `a`'s, with `a`'s rows read again after the columns
/// were written.
pub fn set_mul_inverse_mul(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) {
    let transposed = rows(e, a.addr());
    for column in 0..3u32 {
        let v = load(e, b.addr().wrapping_add(0x10 * column));
        store(
            e,
            this.addr().wrapping_add(0x10 * column),
            rotate(v, &transposed),
        );
    }
    let b_translation = load(e, b.addr().wrapping_add(0x30));
    let a_translation = load(e, a.addr().wrapping_add(0x30));
    let difference = zip(b_translation, a_translation, |x, y| x - y);
    let transposed = rows(e, a.addr());
    store(
        e,
        this.addr().wrapping_add(0x30),
        rotate(difference, &transposed),
    );
}

// Typed from 00c66320
/// `hkQuaternion::setMul` (Xbox PDB; `thiscall(this, &left, &right)`): `this = left * right`, each
/// lane summed in the exe's order: the cross term and `lw * r` first, then `rw * l`; for w, `y + x`,
/// then `z + (y + x)`.
pub fn quaternion_set_mul(e: &mut Engine, this: Ptr, left: Ptr, right: Ptr) {
    let [lx, ly, lz, lw] = load(e, left.addr());
    let [rx, ry, rz, rw] = load(e, right.addr());
    let product = [
        rw * lx + (lw * rx + (rz * ly - ry * lz)),
        rw * ly + (lw * ry + (rx * lz - rz * lx)),
        rw * lz + (lw * rz + (ry * lx - rx * ly)),
        rw * lw - (rz * lz + (ry * ly + rx * lx)),
    ];
    store(e, this.addr(), product);
}

// Typed from 00cb2d90
/// The rotation of a quaternion (no engine-map name, `hkRotation`'s unit; `thiscall(this,
/// &quaternion)`): three columns at `this` from `(x, y, z, w)`: `(1 - 2zz - 2yy, 2wz + 2yx, 2zx -
/// 2wy, 2zy - 2wx)`, `(2yx - 2wz, 1 - 2zz - 2xx, 2wx + 2zy, 2wy + 2zx)` and `(2wy + 2zx, 2zy - 2wx,
/// 1 - 2xx - 2yy, 0)`, every step as the exe's SSE code takes it (the sign flips `XORPS` with its
/// masks, the single-lane `MULSS`/`ADDSS`/`SUBSS` on the first lane only).
pub fn rotation_from_quaternion(e: &mut Engine, this: Ptr, quaternion: Ptr) {
    let q = load(e, quaternion.addr());
    let one = load(e, UNIT_FIRST_LANE);
    let twice = q.map(|v| v + v);
    let x_twice_x = q[0] * twice[0];
    let products = zip(
        [q[2], q[3], q[3], q[3]],
        [twice[2], twice[2], twice[1], twice[0]],
        |a, b| a * b,
    );
    let mut flipped = flip(e, products, SIGN_LANES_0_2_3);
    let pairs = zip(
        [twice[1], twice[1], twice[2], twice[2]],
        [q[1], q[0], q[0], q[1]],
        |a, b| a * b,
    );
    flipped[0] += one[0];
    let pairs_negated = flip(e, pairs, SIGN_LANES_1_TO_3);
    let column0 = zip(flipped, pairs_negated, |a, b| a - b);
    let unflipped = flip(e, flipped, SIGN_LANES_1_TO_3);
    store(e, this.addr(), column0);
    let mut subtrahend = pairs_negated;
    subtrahend[0] = x_twice_x;
    let difference = zip(unflipped, subtrahend, |a, b| a - b);
    let column1 = [difference[1], difference[0], difference[3], difference[2]];
    store(e, this.addr().wrapping_add(0x10), column1);
    let mut one_minus = one;
    one_minus[0] -= x_twice_x;
    one_minus[0] -= pairs[0];
    let column2 = [column1[3], column0[3], one_minus[0], one_minus[2]];
    store(e, this.addr().wrapping_add(0x20), column2);
}

// Typed from 00c7f700
/// `hkVector4::setRotatedDir` (Xbox PDB; `thiscall(this, &rotation, &vector)`): `this` the vector
/// rotated by the rotation's three columns, `(y * c1 + x * c0) + z * c2`.
pub fn set_rotated_dir(e: &mut Engine, this: Ptr, rotation: Ptr, vector: Ptr) {
    let v = load(e, vector.addr());
    let rotated = rotate(v, &columns(e, rotation.addr()));
    store(e, this.addr(), rotated);
}

// Typed from 00c7f750
/// `hkVector4::setMul3` (Xbox PDB; `thiscall(this, &matrix, &vector)`): the same instructions as
/// [`set_rotated_dir`], the vector times the matrix's three columns.
pub fn set_mul3(e: &mut Engine, this: Ptr, matrix: Ptr, vector: Ptr) {
    let v = load(e, vector.addr());
    let product = rotate(v, &columns(e, matrix.addr()));
    store(e, this.addr(), product);
}

// Typed from 004b4ab0
/// The rows times a vector (no map name; `thiscall(this, &rows, &vector)`, the wrapper of
/// `004b4ad0`, whose body it does in place): see [`rows_times_vector_body`].
pub fn rows_times_vector(e: &mut Engine, this: Ptr, rows: Ptr, vector: Ptr) {
    rows_times(e, this.addr(), rows.addr(), vector.addr());
}

// Typed from 004b4ad0
/// The rows times a vector (no map name; `thiscall(this, &rows, &vector)`): the three 16-byte rows
/// transposed the way [`rows`] leaves them, then the sum in [`rotate`]'s order, `(y * c1 + x * c0) +
/// z * c2` (the exe adds `(x * c0 + y * c1) + z * c2`: equal but for which NaN payload survives);
/// lanes 0 to 2 are the rows' dot products with the vector, lane 3 what the shuffles leave.
pub fn rows_times_vector_body(e: &mut Engine, this: Ptr, rows_at: Ptr, vector: Ptr) {
    rows_times(e, this.addr(), rows_at.addr(), vector.addr());
}

/// The rows at `at` transposed as [`rows`] leaves them, times the vector at `vector`, into `out`.
fn rows_times(e: &mut Engine, out: u32, at: u32, vector: u32) {
    let transposed = rows(e, at);
    let v = load(e, vector);
    store(e, out, rotate(v, &transposed));
}

/// The quaternion at `at` normalised in place: the squared length `(p3 + p1) + (p2 + p0)` of the
/// lane products (`00561440`), its reciprocal root estimate (`RSQRTSS`) refined once,
/// `(0.5 r) (3 - (s r) r)` (`005612a0`; `+0` for a zero length, the `CMPEQSS`/`ANDNPS` pair),
/// times each lane (`MULPS` with the factor first).
fn normalize_at(e: &mut Engine, at: u32) {
    let q = load(e, at);
    let p = zip(q, q, |a, b| a * b);
    let s = (p[3] + p[1]) + (p[2] + p[0]);
    let factor = if s == 0.0 {
        0.0
    } else {
        let r = engine_core::x87::rsqrt_estimate(s);
        (0.5 * r) * (3.0 - (s * r) * r)
    };
    store(e, at, q.map(|lane| factor * lane));
}

// Typed from 005611c0
/// The `hkQuaternion` at `this` normalised (no map name; `thiscall`): `005611e0`'s body in place,
/// see [`normalize_body`].
pub fn normalize(e: &mut Engine, this: Ptr) {
    normalize_at(e, this.addr());
}

// Typed from 005611e0
/// The `hkQuaternion` at `this` normalised (no map name; `thiscall`): the factor of `005612a0`
/// (with the dot product `00561440` and the splat `00561240` in place) times each lane.
pub fn normalize_body(e: &mut Engine, this: Ptr) {
    normalize_at(e, this.addr());
}

/// The pack's lane factor and bias (`010d4020`, `010d4010`).
const PACK_FACTOR: u32 = 0x42e8_ba2e;
const PACK_BIAS: u32 = 0x4840_2020;

// Typed from 00d975d0
/// `hkVector4Util::packQuaternionIntoInt32` (Xbox PDB; cdecl `(&quaternion)`): each lane times the
/// factor plus the bias (`MULPS`, `ADDPS`), and bits 6 to 13 of each lane's integer bits packed into
/// one word, `w` highest.
pub fn pack_quaternion(e: &mut Engine, quaternion: Ptr) -> u32 {
    let (factor, bias) = (f32::from_bits(PACK_FACTOR), f32::from_bits(PACK_BIAS));
    let lanes = load(e, quaternion.addr()).map(|q| (q * factor + bias).to_bits());
    let packed = ((lanes[3] & 0xffff_ffc0) << 8) | (lanes[2] & 0x3fc0);
    let packed = (packed << 8) | (lanes[1] & 0x3fc0);
    (packed << 2) | ((lanes[0] >> 6) & 0xff)
}

/// The C runtime's arc cosine (`00eca1d0`, the argument and the answer in `ST0`) and pi as a float
/// (`0102b3c8`).
const ARC_COSINE: u32 = 0x00ec_a1d0;
const PI_FLOAT: u32 = 0x4049_0fdb;

/// `hkMath::acos` of the float `x`: the C runtime's arc cosine below 1 in magnitude (or for a NaN),
/// else exactly 0 for a positive `x` and pi for any other; stored as a float.
fn arc_cosine(e: &mut Engine, x: u32) -> f32 {
    let x = f64::from(f32::from_bits(x87_quiet_bits(x)));
    if matches!(
        x.abs().partial_cmp(&1.0),
        None | Some(core::cmp::Ordering::Less)
    ) {
        crate::native::to_float(e.call(ARC_COSINE, &args![x]).f64())
    } else if 0.0 < x {
        0.0
    } else {
        f32::from_bits(PI_FLOAT)
    }
}

// Typed from 00c74a70
/// `hkMath::acos` (no map name; cdecl with one float, the answer in `ST0`): see [`arc_cosine`].
pub fn acos(e: &mut Engine, x: f32) -> f32 {
    arc_cosine(e, x.to_bits())
}

// Typed from 00c74c20
/// The quaternion's angle (no map name, `hkQuaternion::getAngle`; `thiscall`, the answer in `ST0`):
/// twice the arc cosine of `|w|` (the float at +0xC, its magnitude stored as a float first).
pub fn quaternion_angle(e: &mut Engine, this: Ptr) -> f32 {
    let w = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0xc)));
    let arc = arc_cosine(e, w & 0x7fff_ffff);
    arc + arc
}

// Typed from 00c7f640
/// `hkVector4::setTransformedPos` (Xbox PDB; `thiscall(this, &transform, &vector)`): the transform's
/// rotation columns weighted by the vector's x, y and z plus its translation: `(y * c1 + x * c0) +
/// (z * c2 + t)`, lane by lane.
pub fn set_transformed_pos(e: &mut Engine, this: Ptr, transform: Ptr, vector: Ptr) {
    let v = load(e, vector.addr());
    let moved = transformed_pos(&columns4(e, transform.addr()), v);
    store(e, this.addr(), moved);
}

/// A transform's three rotation columns and its translation (+0x30).
pub(super) fn columns4(e: &Engine, at: u32) -> [Vec4; 4] {
    [0u32, 1, 2, 3].map(|c| load(e, at.wrapping_add(0x10 * c)))
}

/// `setTransformedPos`'s sums: `(y * c1 + x * c0) + (z * c2 + t)` lane by lane.
pub(super) fn transformed_pos(t: &[Vec4; 4], v: Vec4) -> Vec4 {
    std::array::from_fn(|l| (v[1] * t[1][l] + v[0] * t[0][l]) + (v[2] * t[2][l] + t[3][l]))
}

/// The sign-clearing mask (`01017d10`) the approximate comparisons use.
const ABS_MASK: u32 = 0x0101_7d10;

/// Whether lanes 0 to 2 of the vectors at `a` and `b` are within `epsilon` (`SUBPS`, `ANDPS` with
/// the mask, `CMPLEPS`: a NaN is not).
fn lanes_within(e: &Engine, a: u32, b: u32, epsilon: f32) -> bool {
    let (x, y) = (load(e, a), load(e, b));
    (0..3u32).zip(x.iter().zip(y)).all(|(lane, (x, y))| {
        let mask = e.mem.u32(ABS_MASK + 4 * lane);
        f32::from_bits((x - y).to_bits() & mask) <= epsilon
    })
}

/// Whether the three columns of two matrices are within `epsilon`, stopping at the first that is
/// not.
fn columns_within(e: &Engine, a: u32, b: u32, epsilon: f32) -> bool {
    (0..3u32).all(|c| {
        lanes_within(
            e,
            a.wrapping_add(0x10 * c),
            b.wrapping_add(0x10 * c),
            epsilon,
        )
    })
}

// Typed from 00cd4e00
/// `hkMatrix3::isApproximatelyEqual` (Xbox PDB; `thiscall(this, &out, &other, epsilon)`): 1 at the
/// byte `out` when every column is within `epsilon` in lanes 0 to 2, else 0; answers `out`.
pub fn matrix_approximately_equal(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    other: Ptr,
    epsilon: f32,
) -> Ptr {
    let equal = columns_within(e, this.addr(), other.addr(), epsilon);
    e.mem.set_u8(out.addr(), u8::from(equal));
    out
}

// Typed from 00cb2160
/// `hkTransform::isApproximatelyEqual` (Xbox PDB; `thiscall(this, &out, &other, epsilon)`): 1 at
/// the byte `out` when the rotations are (`hkMatrix3::isApproximatelyEqual`, in place) and the
/// translations (+0x30) are within `epsilon` in lanes 0 to 2, else 0; answers `out`.
pub fn transform_approximately_equal(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    other: Ptr,
    epsilon: f32,
) -> Ptr {
    let (a, b) = (this.addr(), other.addr());
    let equal = columns_within(e, a, b, epsilon)
        && lanes_within(e, a.wrapping_add(0x30), b.wrapping_add(0x30), epsilon);
    e.mem.set_u8(out.addr(), u8::from(equal));
    out
}
