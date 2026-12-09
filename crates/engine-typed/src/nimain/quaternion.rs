//! `NiQuaternion`'s maths the rotation keys don't reach: the logarithm, the squad intermediate
//! point, `ToAngleAxis`, the tiny-component snap, the viewer string, the three-angle set-up and
//! the binary save.

use super::layout::NiQuaternion;
use crate::native::{float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// CRT `sqrt` helper taking and returning ST0 (`00ec6040`).
const CRT_SQRT: u32 = 0x00ec_6040;
/// CRT `sin` and `cos` helpers taking and returning ST0 (`00eca0a0`, `00ec9f70`).
const CRT_SIN: u32 = 0x00ec_a0a0;
const CRT_COS: u32 = 0x00ec_9f70;
/// CRT `acos` taking and returning ST0 (`00eca1d0`).
const CRT_ACOS: u32 = 0x00ec_a1d0;
/// The exe's double constants this unit reads: 0.5, -1.0 and -0.25.
const HALF_DOUBLE: u32 = 0x0101_1588;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_QUARTER_DOUBLE: u32 = 0x0109_c9e0;
/// `float` pi and 0.001.
const PI_FLOAT: u32 = 0x0109_c9c4;
const SINE_EPSILON: u32 = 0x0109_c9c0;
/// `float` 1e-8: components at most this small snap to zero.
const SNAP_EPSILON: u32 = 0x0109_afc4;
/// `00aa1070` (unnamed, `cdecl`, one word): allocates the text of a viewer string.
const ALLOCATE_TEXT: u32 = 0x00aa_1070;
/// `NiSprintf` (`00a305b0`, `cdecl`: buffer, size, format, then the format's arguments).
const NI_SPRINTF: u32 = 0x00a3_05b0;
/// `"%s: (w=%g,x=%g,y=%g,z=%g)"`.
const FORMAT_QUATERNION: u32 = 0x0109_c9e8;
/// `NiQuaternion::operator*` (`00a2bcf0`, the rotation keys' unit; `thiscall` (result,
/// other), answers `result`).
const QUATERNION_PRODUCT: u32 = 0x00a2_bcf0;
/// `00a88970` (unnamed, `cdecl` (result, quaternion)): the quaternion exponential.
const QUATERNION_EXP: u32 = 0x00a8_8970;

/// `FLD dword [a]`, in precision `R`.
fn ld<R: Real>(e: &Engine, a: u32) -> R {
    R::load(e.mem.u32(a))
}

/// `FSTP dword [a]`, in precision `R`.
fn fst<R: Real>(e: &mut Engine, a: u32, v: R) {
    let bits = v.store();
    e.mem.set_u32(a, bits);
}

/// `FSTP dword tmp; FLD dword tmp`: the value rounded to a float and loaded back.
fn spill<R: Real>(v: R) -> R {
    R::load(v.store())
}

/// `FABS` then `FSTP dword`: the magnitude, a NaN's sign cleared too.
fn magnitude<R: Real>(v: R) -> R {
    R::load(v.store() & 0x7fff_ffff)
}

/// A `double` constant of the exe's data as a memory operand in precision `R` (the exact
/// value: the constants here are all floats).
fn dbl<R: Real>(e: &Engine, a: u32) -> R {
    R::narrow(e.mem.f64(a))
}

/// The quaternion logarithm in precision `R`: the angle is pi for `W <= -1` (or NaN), 0 for
/// `W >= 1`, `acos(W)` otherwise; the vector part is scaled by `angle / sin(angle)` (1 when
/// `|sin| < 0.001`) and `W` becomes 0.
// The exe's tests are x87 flag tests: unordered takes the same branch as below, which
// `!(a > b)` says exactly.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn log_in<R: Real>(e: &mut Engine, result: u32, q: u32) {
    let w = spill(ld::<R>(e, q));
    let angle = if !(w > dbl::<R>(e, MINUS_ONE_DOUBLE)) {
        ld::<R>(e, PI_FLOAT)
    } else if !(R::ONE > w) {
        R::ZERO
    } else {
        spill(R::narrow(e.call(CRT_ACOS, &args![w.wide()]).f64()))
    };
    let angle_bits = angle.store();
    let a = R::load(angle_bits);
    let sine = spill(spill(R::narrow(e.call(CRT_SIN, &args![a.wide()]).f64())));
    let magnitude = spill(magnitude(sine));
    let epsilon = ld::<R>(e, SINE_EPSILON);
    let scale = if magnitude < epsilon {
        R::ONE
    } else {
        R::load(angle_bits) / sine
    };
    let k = spill(scale);
    fst::<R>(e, result, R::ZERO);
    let x = ld::<R>(e, q + 4);
    fst::<R>(e, result + 4, x * k);
    let y = ld::<R>(e, q + 8);
    fst::<R>(e, result + 8, y * k);
    let z = R::load(e.mem.u32(q + 0xc));
    fst::<R>(e, result + 0xc, k * z);
}

// Typed from 00a6dc90
/// The quaternion logarithm, returned by value (`cdecl`, hidden `result` first; no Xbox PDB
/// name): the angle is pi for `W <= -1` (or NaN), 0 for `W >= 1`, `acos(W)` otherwise; the
/// vector part is scaled by `angle / sin(angle)` (1 when `|sin| < 0.001`) and `W` becomes 0.
/// Returns `result`.
pub fn log(e: &mut Engine, result: Ptr<NiQuaternion>, q: Ptr<NiQuaternion>) -> Ptr<NiQuaternion> {
    if float_precision() {
        log_in::<Main24>(e, result.addr(), q.addr());
    } else {
        log_in::<f64>(e, result.addr(), q.addr());
    }
    result
}

/// The squad intermediate point in precision `R`, with the stack block laid out as the exe's
/// frame: the conjugate, later the sum, at +0, the scaled sum at +0x10, the exponential at
/// +0x20, the two products at +0x30 and +0x50, their logarithms at +0x40 and +0x60.
fn intermediate_in<R: Real>(e: &mut Engine, result: u32, first: u32, middle: u32, last: u32) {
    e.with_stack(0x70, |e, block| {
        let sum = block.addr();
        let scaled = sum + 0x10;
        let exponential = sum + 0x20;
        let w = ld::<R>(e, middle);
        fst::<R>(e, sum, w);
        for i in 1..4 {
            let v = ld::<R>(e, middle + 4 * i);
            fst::<R>(e, sum + 4 * i, -v);
        }
        let product = e
            .call(QUATERNION_PRODUCT, &args![sum, sum + 0x30, last])
            .u32();
        let log_last: Ptr<NiQuaternion> = typed_call!(
            super::FAMILY,
            0x00a6_dc90,
            log(e, Ptr::new(sum + 0x40), Ptr::new(product))
        );
        let log_last = log_last.addr();
        let product = e
            .call(QUATERNION_PRODUCT, &args![sum, sum + 0x50, first])
            .u32();
        let log_first: Ptr<NiQuaternion> = typed_call!(
            super::FAMILY,
            0x00a6_dc90,
            log(e, Ptr::new(sum + 0x60), Ptr::new(product))
        );
        let log_first = log_first.addr();
        for i in 0..4 {
            let v = ld::<R>(e, log_last + 4 * i) + ld::<R>(e, log_first + 4 * i);
            fst::<R>(e, sum + 4 * i, v);
        }
        // FLD qword -0.25 stays in ST0: `FMUL ST(1),ST(0)` for W, `FMUL ST(0),ST(1)` for X
        // and Y, and a float memory operand for Z.
        let quarter = R::narrow(engine_core::x87::x87_load64(
            e.mem.u64(MINUS_QUARTER_DOUBLE),
        ));
        let v = ld::<R>(e, sum) * quarter;
        fst::<R>(e, scaled, v);
        for i in 1..3 {
            let v = ld::<R>(e, sum + 4 * i) * quarter;
            fst::<R>(e, scaled + 4 * i, v);
        }
        let z = R::load(e.mem.u32(sum + 0xc));
        fst::<R>(e, scaled + 0xc, quarter * z);
        e.call(QUATERNION_EXP, &args![exponential, scaled]);
        e.call(QUATERNION_PRODUCT, &args![middle, result, exponential]);
    });
}

// Typed from 00a6dd50
/// Unnamed in the engine map (`cdecl`, hidden `result` first): by its body the squad
/// intermediate point of `middle` between `first` and `last`:
/// `middle * exp(-0.25 * (log(conj(middle) * last) + log(conj(middle) * first)))`, with the
/// products from `00a2bcf0`, the logarithm [`log`] and the exponential `00a88970`. The
/// locals live in one stack block laid out as the exe's frame.
pub fn intermediate(
    e: &mut Engine,
    result: Ptr<NiQuaternion>,
    first: Ptr<NiQuaternion>,
    middle: Ptr<NiQuaternion>,
    last: Ptr<NiQuaternion>,
) -> Ptr<NiQuaternion> {
    if float_precision() {
        intermediate_in::<Main24>(e, result.addr(), first.addr(), middle.addr(), last.addr());
    } else {
        intermediate_in::<f64>(e, result.addr(), first.addr(), middle.addr(), last.addr());
    }
    result
}

/// `ToAngleAxis` in precision `R`.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // The exe's flag tests: unordered goes with below.
fn to_angle_axis_in<R: Real>(e: &mut Engine, q: u32, angle: u32, axis: u32) {
    let y = ld::<R>(e, q + 8);
    let x = ld::<R>(e, q + 4);
    let z = ld::<R>(e, q + 0xc);
    let sum = y * y + x * x;
    let length_squared = spill(sum + z * z);
    let length = (spill(R::narrow(
        e.call(CRT_SQRT, &args![length_squared.wide()]).f64(),
    )))
    .store();
    // FLD 0.001; FCOMP dword length; TEST AH,0x41: below, equal or unordered go on.
    if ld::<R>(e, SINE_EPSILON) > R::load(length) {
        fst::<R>(e, angle, R::ZERO);
        for i in 0..3 {
            fst::<R>(e, axis + 4 * i, R::ZERO);
        }
        return;
    }
    let w = spill(ld::<R>(e, q));
    // FCOM qword -1.0; TEST AH,0x41: below, equal or unordered take pi; then FLD1;
    // FCOMP: 1 below or equal (or unordered) takes 0.
    let half_angle = if !(w > dbl::<R>(e, MINUS_ONE_DOUBLE)) {
        ld::<R>(e, PI_FLOAT)
    } else if !(R::ONE > w) {
        R::ZERO
    } else {
        spill(R::narrow(e.call(CRT_ACOS, &args![w.wide()]).f64()))
    };
    let a = spill(half_angle);
    fst::<R>(e, angle, a + a);
    let inverse = spill(R::ONE / R::load(length));
    let v = ld::<R>(e, q + 4) * inverse;
    fst::<R>(e, axis, v);
    let v = inverse * R::load(e.mem.u32(q + 8));
    fst::<R>(e, axis + 4, v);
    let v = inverse * R::load(e.mem.u32(q + 0xc));
    fst::<R>(e, axis + 8, v);
}

// Typed from 00a6de50
/// `NiQuaternion::ToAngleAxis` (Xbox PDB): the vector part's length `sqrt(y*y + x*x + z*z)`
/// (CRT `sqrt`, stored as a float); when 0.001 is above it (ordered) the angle and the axis
/// are zero. Otherwise the angle is twice `acos(W)` (pi for `W <= -1` or NaN, 0 for
/// `W >= 1`, each stored as a float first) and the axis the vector part times
/// `1 / length` (stored as a float).
pub fn to_angle_axis(e: &mut Engine, this: Ptr<NiQuaternion>, angle: Ptr, axis: Ptr) {
    if float_precision() {
        to_angle_axis_in::<Main24>(e, this.addr(), angle.addr(), axis.addr());
    } else {
        to_angle_axis_in::<f64>(e, this.addr(), angle.addr(), axis.addr());
    }
}

/// The tiny-component snap in precision `R`.
fn snap_in<R: Real>(e: &mut Engine, q: u32) {
    let epsilon = ld::<R>(e, SNAP_EPSILON);
    for offset in [4u32, 8, 0xc, 0] {
        let a = q + offset;
        let magnitude = spill(magnitude(ld::<R>(e, a)));
        // FCOM: at most 1e-8 (ordered) goes on; then FCOM 0 against the component: only
        // equal (ordered) leaves it.
        if magnitude <= epsilon && R::ZERO != R::load(e.mem.u32(a)) {
            fst::<R>(e, a, R::ZERO);
        }
    }
}

// Typed from 00a6e0f0
/// Unnamed in the engine map (`thiscall`, no stack word): snaps tiny components to zero.
/// For `X`, `Y`, `Z`, then `W`: when `|c|` (stored as a float) is not above 1e-8
/// (`0109afc4`; NaN is above) and `c` is not equal to 0, `c` becomes +0.0.
pub fn snap(e: &mut Engine, this: Ptr<NiQuaternion>) {
    if float_precision() {
        snap_in::<Main24>(e, this.addr());
    } else {
        snap_in::<f64>(e, this.addr());
    }
}

// Typed from 00a6e190
/// `NiQuaternion::GetViewerString` (Xbox PDB): `"<name>: (w=..,x=..,y=..,z=..)"` (format
/// `0109c9e8`, each `%g`) in a text of `strlen(name) + 0x80` bytes from `00aa1070`, written
/// by `NiSprintf` with each float widened to a `double`. Answers the text.
pub fn get_viewer_string(e: &mut Engine, this: Ptr<NiQuaternion>, name: Ptr) -> Ptr {
    let length = u32::try_from(e.mem.cstr(name.addr()).len()).unwrap_or(u32::MAX);
    let size = length.wrapping_add(0x80);
    let text = e.call(ALLOCATE_TEXT, &args![size]).u32();
    let q = this.addr();
    let widen = |e: &Engine, at: u32| -> f64 {
        f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32(at),
        )))
    };
    let (w, x, y, z) = (
        widen(e, q),
        widen(e, q + 4),
        widen(e, q + 8),
        widen(e, q + 0xc),
    );
    e.call(
        NI_SPRINTF,
        &args![text, size, FORMAT_QUATERNION, name, w, x, y, z],
    );
    Ptr::new(text)
}

/// `FromThreeAngles` in precision `R`.
fn from_angles_in<R: Real>(e: &mut Engine, q: u32, a: u32, b: u32, c: u32) {
    let half = dbl::<R>(e, HALF_DOUBLE);
    let h0 = spill(-R::load(a) * half);
    let c0 = spill(spill(R::narrow(e.call(CRT_COS, &args![h0.wide()]).f64())));
    let h1 = spill(R::load(b) * half);
    let c1 = spill(spill(R::narrow(e.call(CRT_COS, &args![h1.wide()]).f64())));
    let h2 = spill(-R::load(c) * half);
    let c2 = spill(spill(R::narrow(e.call(CRT_COS, &args![h2.wide()]).f64())));
    let s0 = spill(spill(R::narrow(e.call(CRT_SIN, &args![h0.wide()]).f64())));
    let s1 = spill(spill(R::narrow(e.call(CRT_SIN, &args![h1.wide()]).f64())));
    let s2 = spill(spill(R::narrow(e.call(CRT_SIN, &args![h2.wide()]).f64())));
    let p = spill(c2 * c1);
    let qq = spill(s2 * s1);
    let qs0 = qq * s0;
    let pc0 = p * c0;
    fst::<R>(e, q, pc0 + qs0);
    let ps0 = p * s0;
    let qc0 = qq * c0;
    fst::<R>(e, q + 4, ps0 - qc0);
    let x = (s0 * c1) * s2;
    let y = (s1 * c0) * c2;
    fst::<R>(e, q + 8, x + y);
    let c0c1 = c0 * c1;
    let s2c0c1 = s2 * c0c1;
    let s0s1 = s0 * s1;
    let c2s0s1 = c2 * s0s1;
    fst::<R>(e, q + 0xc, s2c0c1 - c2s0s1);
}

// Typed from 00a6e1f0
/// Sets this quaternion from three angles (no Xbox PDB name): the half angles `-a/2`, `b/2`,
/// `-c/2` give cosines `c0, c1, c2` and sines `s0, s1, s2`, and with `P = c2 c1`, `Q = s2 s1`
/// (floats): `W = P c0 + Q s0`, `X = P s0 - Q c0`, `Y = s0 c1 s2 + s1 c0 c2`,
/// `Z = s2 (c0 c1) - c2 (s0 s1)`.
pub fn from_angles(e: &mut Engine, this: Ptr<NiQuaternion>, a: f32, b: f32, c: f32) {
    if float_precision() {
        from_angles_in::<Main24>(e, this.addr(), a.to_bits(), b.to_bits(), c.to_bits());
    } else {
        from_angles_in::<f64>(e, this.addr(), a.to_bits(), b.to_bits(), c.to_bits());
    }
}

// Typed from 00a6e4a0
/// `NiQuaternion::SaveBinary` (Xbox PDB): snaps tiny components to zero ([`snap`]), then
/// writes the four 4-byte components `W X Y Z` through the stream output's write function
/// (`m_pkOstr` +0x250, function at +0xc; cdecl: file, source, 4, byte-count word, 1), each
/// adding the answer to the output's position (+4). The stream argument's stack word is the
/// byte-count word.
pub fn save_binary(e: &mut Engine, this: Ptr<NiQuaternion>, stream: Ptr) {
    typed_call!(super::FAMILY, 0x00a6_e0f0, snap(e, this));
    e.with_stack(4, |e, count| {
        for i in 0..4 {
            let output = e.mem.u32(stream.addr().wrapping_add(0x250));
            let write = e.mem.u32(output.wrapping_add(0xc));
            e.mem.set_u32(count.addr(), 4);
            let source = this.addr() + 4 * i;
            let done = e
                .call(write, &args![output, source, 4u32, count, 1u32])
                .u32();
            let position = e.mem.u32(output.wrapping_add(4)).wrapping_add(done);
            e.mem.set_u32(output.wrapping_add(4), position);
        }
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00a6_dc90,
            log(Ptr<NiQuaternion>, Ptr<NiQuaternion>) -> Ptr<NiQuaternion>
        ),
        entry!(
            0x00a6_dd50,
            intermediate(
                Ptr<NiQuaternion>,
                Ptr<NiQuaternion>,
                Ptr<NiQuaternion>,
                Ptr<NiQuaternion>,
            ) -> Ptr<NiQuaternion>
        ),
        entry!(0x00a6_de50, to_angle_axis(Ptr<NiQuaternion>, Ptr, Ptr)),
        entry!(0x00a6_e0f0, snap(Ptr<NiQuaternion>)),
        entry!(
            0x00a6_e190,
            get_viewer_string(Ptr<NiQuaternion>, Ptr) -> Ptr
        ),
        entry!(0x00a6_e1f0, from_angles(Ptr<NiQuaternion>, f32, f32, f32)),
        entry!(0x00a6_e4a0, save_binary(Ptr<NiQuaternion>, Ptr)),
    ]
}
