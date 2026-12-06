//! The dispatch handlers' tails, `__frnd`, `_dosmaperr`, `__initp_misc_winsig` and `log10`'s SSE2
//! body: the C runtime routines the x87 dispatcher and the CRT's start-up and error paths call.
//! Every thread runs them, so the family's row is [`Threads::Both`](engine_core::typed::Threads)
//! and the family's float rule applies: the x87 values are kept exact and each arithmetic result
//! is rounded by the running control word's precision and rounding mode through
//! [`engine_core::x87`], never by a Rust cast.

// The SSE2 helpers split words into lanes, as the translation's do: no game code, and the
// type-aware ban on truncating casts in `typed` is for what is.

use super::FAMILY;
use engine_core::x87::{x87_fchs, x87_frndint, x87_load64, X87Ext};
use engine_core::{args, typed_call, Engine};

/// The extended half pi (`011c1d0a`) `atan2`'s handler loads.
const HALF_PI_EXTENDED: u32 = 0x011c_1d0a;

/// The x87 register stack of one routine, `ST0` last.
#[derive(Default)]
struct Fpu {
    st: Vec<X87Ext>,
}

impl Fpu {
    /// The stack with `ST0` = `value`.
    fn with(value: X87Ext) -> Self {
        Fpu { st: vec![value] }
    }

    /// `FLD`.
    fn push(&mut self, value: X87Ext) {
        self.st.push(value);
    }

    /// `FSTP ST0`: the value popped.
    fn pop(&mut self) -> X87Ext {
        self.st.pop().expect("x87 stack underflow")
    }

    /// `ST(i)`.
    fn st(&self, i: usize) -> X87Ext {
        self.st[self.st.len() - 1 - i]
    }

    /// `ST(i)` replaced.
    fn set(&mut self, i: usize, value: X87Ext) {
        let at = self.st.len() - 1 - i;
        self.st[at] = value;
    }

    /// `FXCH ST(i)`.
    fn fxch(&mut self, i: usize) {
        let top = self.st.len() - 1;
        self.st.swap(top, top - i);
    }
}

/// The extended value of a double's bit pattern, exact, a signalling NaN still signalling: what
/// `__fload_withFB` builds by hand for an exponent of all ones and what `FLD qword` loads for
/// every other value.
#[allow(clippy::cast_possible_truncation)]
fn ext_of_double(bits: u64) -> X87Ext {
    if bits & 0x7ff0_0000_0000_0000 != 0x7ff0_0000_0000_0000 {
        return X87Ext::load64(f64::from_bits(bits));
    }
    let (high, low) = ((bits >> 32) as u32, bits as u32);
    let sign_exponent = ((high | 0x7fff_0000) >> 16) as u16;
    let top = (high << 11) | (low >> 21);
    X87Ext::from_parts(sign_exponent, (u64::from(top) << 32) | u64::from(low << 11))
}

/// `FLD tbyte` of the extended constant at `at`.
fn load_extended(e: &Engine, at: u32) -> X87Ext {
    let mut bytes = [0u8; 10];
    bytes.copy_from_slice(&e.mem.bytes(at, 10));
    X87Ext(bytes)
}

/// The stack of a registered form, `ST0` = `st0` on `ST1` = `st1`, each taken exactly.
fn two_registers(st0: f64, st1: f64) -> Fpu {
    let mut fpu = Fpu::with(ext_of_double(st1.to_bits()));
    fpu.push(ext_of_double(st0.to_bits()));
    fpu
}

// Typed from 00ed2648
/// A handlers' tail (no Ghidra name; `exp`'s handler jumps to it): `FXCH; FSTP ST0`, `ST1`
/// dropped.
pub fn drop_st1(_e: &mut Engine, st0: f64, st1: f64) -> f64 {
    let mut fpu = two_registers(st0, st1);
    fpu.fxch(1);
    fpu.pop();
    fpu.st(0).store64()
}

// Typed from 00ed2654
/// A handler (no Ghidra name; `fmod`'s for a zero `y` with a normal `x`): `FSTP ST0`, then
/// `00ed2656` (`FSTP ST0; FLDZ`), +0 in place of `ST0`.
pub fn pop_two_load_zero(_e: &mut Engine, st0: f64, st1: f64) -> f64 {
    let mut fpu = two_registers(st0, st1);
    fpu.pop();
    fpu.pop();
    fpu.push(X87Ext::load64(0.0));
    fpu.st(0).store64()
}

// Typed from 00ed265d
/// A handler (no Ghidra name; `exp`'s for a zero argument): `FSTP ST0; FLD1`, 1 in place of
/// `ST0`.
pub fn pop_load_one(_e: &mut Engine, st0: f64) -> f64 {
    let mut fpu = Fpu::with(ext_of_double(st0.to_bits()));
    fpu.pop();
    fpu.push(X87Ext::load64(1.0));
    fpu.st(0).store64()
}

// Typed from 00ed2713
/// A handlers' tail (no Ghidra name; `CL` the sign, 0 for positive): `FCHS` unless `CL` is 0.
#[allow(clippy::cast_possible_truncation)]
pub fn negate_unless_zero(_e: &mut Engine, ecx: u32, st0: f64) -> f64 {
    let mut fpu = Fpu::with(ext_of_double(st0.to_bits()));
    if ecx as u8 != 0 {
        let negated = x87_fchs(fpu.st(0));
        fpu.set(0, negated);
    }
    fpu.st(0).store64()
}

// Typed from 00ed7d0c
/// A handlers' helper (no Ghidra name): `FSTP ST0; FLD tbyte [011c1d0a]`, the extended half pi
/// in place of `ST0`.
pub fn pop_half_pi(e: &Engine, st0: f64) -> f64 {
    let mut fpu = Fpu::with(ext_of_double(st0.to_bits()));
    fpu.pop();
    fpu.push(load_extended(e, HALF_PI_EXTENDED));
    fpu.st(0).store64()
}

// Typed from 00ee23bc
/// `__frnd` (LIBCMT, Ghidra function ID), cdecl, the double on the stack, the result in `ST0`:
/// `FLD`, `FRNDINT` (the running control word's rounding mode), `FSTP double`, `FLD`.
pub fn frnd(_e: &mut Engine, x: f64) -> f64 {
    let stored = x87_frndint(X87Ext::load64(x)).store64();
    x87_load64(stored.to_bits())
}

// Typed from 00ec8609
/// `_dosmaperr` (LIBCMT/dosmap.c, engine map), cdecl: stores the Windows error in `_doserrno`
/// and its `errno` (`_get_errno_from_oserr`) in `errno`.
pub fn dosmaperr(e: &mut Engine, code: u32) {
    let doserrno_slot: engine_core::Ptr<()> =
        typed_call!(FAMILY, 0x00ec_85f6, super::runtime::doserrno(e));
    e.mem.set_u32(doserrno_slot.addr(), code);
    let mapped: u32 = typed_call!(
        FAMILY,
        0x00ec_85a1,
        super::runtime::get_errno_from_oserr(e, code)
    );
    let errno_slot: engine_core::Ptr<()> = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
    e.mem.set_u32(errno_slot.addr(), mapped);
}

// Typed from 00eddf6c
/// `__initp_misc_winsig` (engine map): stores its argument in the four signal-handler words
/// `01270710`..`0127071c`.
pub fn initp_misc_winsig(e: &mut Engine, value: u32) {
    for slot in [0x0127_0710, 0x0127_0714, 0x0127_0718, 0x0127_071c] {
        e.mem.set_u32(slot, value);
    }
}

// ---- `log10`'s SSE2 body (`00edd178`) ----------------------------------------------------------
//
// The body is the translation's own algorithm over the exe's `log10` tables: the helpers below
// are the SSE2 instructions it is made of, each with the instruction's NaN choice, so a lane
// gives what the processor gives. The tables stay in the exe's memory (`010fd380` .. `010fd890`).

/// An XMM register: two 64-bit lanes, low first.
type Xmm = [u64; 2];

/// A double's quiet bit.
const QUIET_BIT: u64 = 1 << 51;
/// The SSE default NaN ("QNaN floating-point indefinite").
const SSE_DEFAULT_NAN: u64 = 0xfff8_0000_0000_0000;
/// `___libm_error_support` (`00ed429f`), the exit an error takes.
const LIBM_ERROR_SUPPORT: u32 = 0x00ed_429f;

fn nan_bits(bits: u64) -> bool {
    bits & 0x7ff0_0000_0000_0000 == 0x7ff0_0000_0000_0000 && bits & 0x000f_ffff_ffff_ffff != 0
}

/// One lane of an SSE2 double operation `dest op src`, with the instruction's NaN choice.
fn sse_lane(dest: u64, src: u64, op: fn(f64, f64) -> f64) -> u64 {
    if nan_bits(dest) {
        return dest | QUIET_BIT;
    }
    if nan_bits(src) {
        return src | QUIET_BIT;
    }
    let r = op(f64::from_bits(dest), f64::from_bits(src));
    if r.is_nan() {
        SSE_DEFAULT_NAN
    } else {
        r.to_bits()
    }
}

fn op_add(a: f64, b: f64) -> f64 {
    a + b
}

fn op_sub(a: f64, b: f64) -> f64 {
    a - b
}

fn op_mul(a: f64, b: f64) -> f64 {
    a * b
}

fn op_div(a: f64, b: f64) -> f64 {
    a / b
}

/// `ADDSD dest, src`: the low lane.
fn addsd(dest: Xmm, src: u64) -> Xmm {
    [sse_lane(dest[0], src, op_add), dest[1]]
}

/// `MULSD dest, src`.
fn mulsd(dest: Xmm, src: u64) -> Xmm {
    [sse_lane(dest[0], src, op_mul), dest[1]]
}

/// `DIVSD dest, src`.
fn divsd(dest: Xmm, src: u64) -> Xmm {
    [sse_lane(dest[0], src, op_div), dest[1]]
}

/// `ADDPD dest, src`: both lanes.
fn addpd(dest: Xmm, src: Xmm) -> Xmm {
    [
        sse_lane(dest[0], src[0], op_add),
        sse_lane(dest[1], src[1], op_add),
    ]
}

/// `SUBPD dest, src`.
fn subpd(dest: Xmm, src: Xmm) -> Xmm {
    [
        sse_lane(dest[0], src[0], op_sub),
        sse_lane(dest[1], src[1], op_sub),
    ]
}

/// `MULPD dest, src`.
fn mulpd(dest: Xmm, src: Xmm) -> Xmm {
    [
        sse_lane(dest[0], src[0], op_mul),
        sse_lane(dest[1], src[1], op_mul),
    ]
}

/// `ANDPD`/`PAND`.
fn andpd(a: Xmm, b: Xmm) -> Xmm {
    [a[0] & b[0], a[1] & b[1]]
}

/// `ORPD`/`POR`.
fn orpd(a: Xmm, b: Xmm) -> Xmm {
    [a[0] | b[0], a[1] | b[1]]
}

/// `XORPD`/`PXOR`.
fn xorpd(a: Xmm, b: Xmm) -> Xmm {
    [a[0] ^ b[0], a[1] ^ b[1]]
}

/// `PSRLQ` by `count` (an immediate, or the source register's low lane): above 63 gives zero.
fn psrlq(a: Xmm, count: u64) -> Xmm {
    if count > 63 {
        [0, 0]
    } else {
        [a[0] >> count, a[1] >> count]
    }
}

/// The eight words of a register, low first.
#[allow(clippy::cast_possible_truncation)]
fn words(a: Xmm) -> [u16; 8] {
    let mut w = [0u16; 8];
    for (i, word) in w.iter_mut().enumerate() {
        *word = (a[i / 4] >> (16 * (i % 4))) as u16;
    }
    w
}

/// `PEXTRW r32, xmm, i`: the word, zero-extended.
fn pextrw(a: Xmm, i: usize) -> u32 {
    u32::from(words(a)[i])
}

/// `UNPCKLPD dest, src`: the two low lanes.
fn unpcklpd(dest: Xmm, src: Xmm) -> Xmm {
    [dest[0], src[0]]
}

/// `MOVLPD xmm, m64` (and `MOVSD xmm, xmm`): the low lane replaced.
fn movlpd(dest: Xmm, value: u64) -> Xmm {
    [value, dest[1]]
}

/// A 16-byte memory operand (`MOVAPD`, a packed instruction's source).
fn m128(e: &Engine, at: u32) -> Xmm {
    [e.mem.u64(at), e.mem.u64(at + 8)]
}

/// A body's `___libm_error_support(&x, &x, &result, code)` with `XMM0`'s low lane in the result
/// slot (`SUB ESP, 0x1c` and the pointers into it: the argument slot `[ESP+4]` twice), then the
/// slot as the result (`MOVLPD` back, `FLD`).
fn sse2_error_one(e: &mut Engine, argument: u32, xmm0: u64, code: u32) -> f64 {
    e.with_stack(8, |e, slot| {
        let result = slot.addr();
        e.mem.set_u64(result, xmm0);
        e.call(LIBM_ERROR_SUPPORT, &args![argument, argument, result, code]);
        x87_load64(e.mem.u64(result))
    })
}

/// `UNPCKHPD dest, src`: the two high lanes.
fn unpckhpd(dest: Xmm, src: Xmm) -> Xmm {
    [dest[1], src[1]]
}

/// `CVTSI2SD dest, r32`: the signed integer, converted exactly, in the low lane.
#[allow(clippy::cast_possible_truncation)]
fn cvtsi2sd(dest: Xmm, value: u32) -> Xmm {
    [f64::from(value as i32).to_bits(), dest[1]]
}

/// `CMPEQSD dest, src`: the low lane all ones when the two are equal (ordered), else zero.
fn cmpeqsd(dest: Xmm, src: u64) -> Xmm {
    let equal = f64::from_bits(dest[0]) == f64::from_bits(src);
    [if equal { u64::MAX } else { 0 }, dest[1]]
}

#[allow(clippy::cast_possible_truncation)]
pub(super) fn logarithm_sse2(e: &mut Engine, argument: u32, xmm0: Xmm, t: &LogTables) -> f64 {
    let m = |e: &Engine, a: u32| e.mem.u64(a);
    let mut x: [Xmm; 8] = [[0; 2]; 8];
    x[0] = xmm0;
    // MOV EDX, 0.
    let mut edx: u32 = 0;
    loop {
        // 00edbb03
        x[5] = x[0];
        x[0] = unpcklpd(x[0], x[0]);
        x[5] = psrlq(x[5], 0x34);
        let mut ecx = pextrw(x[5], 0);
        x[1] = m128(e, t.fraction_mask);
        if let Some(subtrahend) = t.high_subtrahend {
            x[2] = m128(e, subtrahend);
        }
        x[3] = m128(e, t.exponent_bits);
        x[4] = m128(e, t.index_addend);
        x[6] = m128(e, t.high_mask);
        x[0] = andpd(x[0], x[1]);
        x[0] = orpd(x[0], x[3]);
        x[4] = addpd(x[4], x[0]);
        let mut eax = pextrw(x[4], 0) & 0x7f0;
        x[4] = m128(e, t.reciprocals.wrapping_add(eax));
        x[7] = m128(e, t.logarithms.wrapping_add(eax));
        x[6] = andpd(x[6], x[0]);
        x[0] = subpd(x[0], x[6]);
        x[6] = mulpd(x[6], x[4]);
        // log subtracts the exponent bits, log10 its own pair (XMM2).
        x[6] = subpd(
            x[6],
            if t.high_subtrahend.is_some() {
                x[2]
            } else {
                x[3]
            },
        );
        x[7] = addsd(x[7], x[6][0]);
        x[0] = mulpd(x[0], x[4]);
        x[4] = x[0];
        x[0] = addpd(x[0], x[6]);
        ecx &= 0xfff;
        ecx = ecx.wrapping_sub(1);
        if ecx <= 0x7fd {
            ecx = ecx.wrapping_sub(0x3fe);
            ecx = ecx.wrapping_add(edx);
            x[6] = cvtsi2sd(x[6], ecx);
            x[6] = unpcklpd(x[6], x[6]);
            ecx <<= 0xa;
            eax = eax.wrapping_add(ecx);
            // MOV ECX, 0x10; MOV EDX, 0; CMP EAX, 0; CMOVZ EDX, ECX.
            edx = if eax == 0 { 0x10 } else { 0 };
            x[1] = m128(e, t.polynomial[0]);
            x[3] = x[0];
            x[2] = m128(e, t.polynomial[1]);
            x[1] = mulpd(x[1], x[0]);
            x[3] = mulpd(x[3], x[3]);
            x[1] = addpd(x[1], x[2]);
            x[2] = m128(e, t.polynomial[2]);
            x[3] = mulsd(x[3], x[3][0]);
            x[5] = m128(e, t.exponent_factor);
            x[6] = mulpd(x[6], x[5]);
            x[5] = m128(e, t.exact_masks.wrapping_add(edx));
            x[4] = andpd(x[4], x[5]);
            x[7] = addpd(x[7], x[6]);
            x[7] = addpd(x[7], x[4]);
            x[1] = mulpd(x[1], x[0]);
            x[3] = mulsd(x[3], x[0][0]);
            x[1] = addpd(x[1], x[2]);
            if let Some(last) = t.last_pair {
                x[2] = m128(e, last);
                x[2] = mulpd(x[2], x[0]);
            }
            x[6] = x[7];
            x[6] = unpckhpd(x[6], x[6]);
            x[1] = mulpd(x[1], x[3]);
            x[0] = x[1];
            if t.last_pair.is_some() {
                x[1] = addpd(x[1], x[2]);
            } else {
                x[1] = unpckhpd(x[1], x[1]);
            }
            if t.last_pair.is_some() {
                x[0] = unpckhpd(x[0], x[0]);
            }
            x[0] = addsd(x[0], x[1][0]);
            x[0] = addsd(x[0], x[6][0]);
            x[0] = addsd(x[0], x[7][0]);
            return x87_load64(x[0][0]);
        }
        // 00edbc3e
        x[0] = movlpd(x[0], m(e, argument));
        x[1] = m128(e, t.zero);
        x[1] = cmpeqsd(x[1], x[0][0]);
        if pextrw(x[1], 0) > 0 {
            // A zero: 1 / x (a zero divide), the -infinity, the second code.
            x[2] = movlpd(x[2], m(e, t.exponent_bits));
            x[2] = divsd(x[2], x[0][0]);
            x[1] = movlpd(x[1], m(e, t.minus_infinity));
            return sse2_error_one(e, argument, x[1][0], t.codes[1]);
        }
        if ecx == u32::MAX {
            // A denormal: scaled, and again with the exponent less 52.
            x[1] = movlpd(x[1], m(e, t.denormal_scale));
            x[0] = mulsd(x[0], x[1][0]);
            edx = 0xffff_ffcc;
            continue;
        }
        if ecx <= 0x7fe {
            // 00edbc68: +infinity or a NaN.
            x[0] = movlpd(x[0], m(e, argument));
            x[1] = m128(e, t.fraction_mask);
            x[2] = m128(e, t.exponent_bits);
            x[0] = andpd(x[0], x[1]);
            x[0] = orpd(x[0], x[2]);
            x[2] = cmpeqsd(x[2], x[0][0]);
            if pextrw(x[2], 0) != 0 {
                return x87_load64(m(e, t.infinity));
            }
            return sse2_error_one(e, argument, x[1][0], t.codes[0]);
        }
        // 00edbcd4: a negative number, -infinity or a negative NaN.
        ecx = ecx.wrapping_add(1) & 0x7ff;
        let nan = ecx >= 0x7ff && {
            x[2] = movlpd(x[2], m(e, argument));
            x[0] = movlpd(x[0], m(e, argument));
            let low = x[2][0] as u32;
            x[2] = psrlq(x[2], 0x20);
            let high = x[2][0] as u32 & 0xf_ffff;
            (low | high) != 0
        };
        if nan {
            return sse2_error_one(e, argument, x[1][0], t.codes[0]);
        }
        // 00edbce5: 0 / 0.
        x[1] = xorpd(x[1], x[1]);
        x[1] = divsd(x[1], x[1][0]);
        return sse2_error_one(e, argument, x[1][0], t.codes[2]);
    }
}

/// The two SSE2 logarithms' constants and tables (`log`'s at `010fcXXX`, `log10`'s at
/// `010fdXXX`), by the role the bodies give them: the fraction mask, the exponent bits ORed in
/// (also the numerator of a zero's division and the test of +infinity), the rounding addend of
/// the table index, the high-part mask, (`log10` only) the subtrahend of the high part, the
/// exponent's factor pair, the pair of masks indexed by whether the reduction was exact, the
/// zero the argument is compared with, the denormals' scale, the result of +infinity, the
/// result of a zero, the polynomial pairs (three for `log`, four for `log10`), the two tables
/// (the reciprocals and the logarithms), and the error codes (NaN, zero, negative).
pub(super) struct LogTables {
    pub(super) fraction_mask: u32,
    pub(super) exponent_bits: u32,
    pub(super) index_addend: u32,
    pub(super) high_mask: u32,
    pub(super) high_subtrahend: Option<u32>,
    pub(super) exponent_factor: u32,
    pub(super) exact_masks: u32,
    pub(super) zero: u32,
    pub(super) denormal_scale: u32,
    pub(super) infinity: u32,
    pub(super) minus_infinity: u32,
    pub(super) polynomial: [u32; 3],
    pub(super) last_pair: Option<u32>,
    pub(super) reciprocals: u32,
    pub(super) logarithms: u32,
    pub(super) codes: [u32; 3],
}

pub(super) const LOG10_TABLES: LogTables = LogTables {
    fraction_mask: 0x010f_d380,
    exponent_bits: 0x010f_d3f0,
    index_addend: 0x010f_d3a0,
    high_mask: 0x010f_d3b0,
    high_subtrahend: Some(0x010f_d390),
    exponent_factor: 0x010f_d3c0,
    exact_masks: 0x010f_d3d0,
    zero: 0x010f_d400,
    denormal_scale: 0x010f_d410,
    infinity: 0x010f_d428,
    minus_infinity: 0x010f_d420,
    polynomial: [0x010f_d440, 0x010f_d450, 0x010f_d460],
    last_pair: Some(0x010f_d470),
    reciprocals: 0x010f_d890,
    logarithms: 0x010f_d480,
    codes: [0x3e9, 8, 9],
};

// Typed from 00edd178
/// The stack form of `log10`'s SSE2 body (no label), cdecl, with the core `00edd17e`: the
/// argument stored in an aligned frame and the core run over it.
#[allow(clippy::cast_possible_truncation)]
pub fn fn_00edd178(e: &mut Engine, x: f64) -> f64 {
    e.with_stack(8, |e, slot| {
        e.mem.set_u64(slot.addr(), x.to_bits());
        logarithm_sse2(e, slot.addr(), movlpd([0; 2], x.to_bits()), &LOG10_TABLES)
    })
}
