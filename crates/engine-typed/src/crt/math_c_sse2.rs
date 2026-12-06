//! The SSE2 cores of `asin`, `acos`, `exp`, `log`, `log10` and `pow` (batch core-005, its third
//! part), typed natively: `00ed773e`, `00ed9b1e`, `00edbd6e`, `00edbafe`, `00edd17e`, and `pow`'s
//! register form `00ed8790` with its body `00ed87a9`.
//!
//! Each core is the translation's own sequence of the exe's SSE2 instructions over the exe's
//! constants and tables, which stay in the exe's memory: the helpers below are those instructions,
//! each with the instruction's NaN choice, so a lane gives what the processor gives on every host.
//! The arithmetic rounds to nearest without flushing denormals (the game's `MXCSR`, 0x1f80); a NaN
//! operand gives the destination's NaN when it is one, else the source's, quieted; an invalid
//! operation without NaN operands the default NaN. A core's registers start as zero, as the
//! translation's do. `log` and `log10` share the body `log10`'s stack form already runs
//! ([`super::crt_c`]), each on its own constants.
//!
//! **Floats.** Every thread runs these ([`super::CRT`]'s `Threads::Both`). The SSE2 lanes are
//! plain doubles, whatever the x87 control word; the result is loaded onto the x87 (`FLD`) with
//! [`x87_load64`], and `exp`'s far scaling runs on the x87 through [`engine_core::x87`]'s exact
//! helpers at 64-bit precision, as the exe does.
//!
//! Errors go to `___libm_error_support` (`00ed429f`) by address, with stack slots laid out as the
//! translation lays them out.

// The SSE2 helpers and cores split words into lanes, as the translation's do, each with a local
// `allow`: no game value is cut by them.
use super::crt_c::{logarithm_sse2, LogTables, LOG10_TABLES};
use super::FAMILY;
use engine_core::units::crt::{set_x87_control_word, x87_control_word};
use engine_core::x87::{x87_fadd, x87_fmul, x87_load64, X87Ext};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `___libm_error_support` (`00ed429f`), the exit an error takes.
const LIBM_ERROR_SUPPORT: u32 = 0x00ed_429f;

/// An XMM register: two 64-bit lanes, low first.
type Xmm = [u64; 2];

/// A double's quiet bit.
const QUIET_BIT: u64 = 1 << 51;
/// The SSE default NaN ("QNaN floating-point indefinite").
const SSE_DEFAULT_NAN: u64 = 0xfff8_0000_0000_0000;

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
/// `SUBSD dest, src`.
fn subsd(dest: Xmm, src: u64) -> Xmm {
    [sse_lane(dest[0], src, op_sub), dest[1]]
}
/// `MULSD dest, src`.
fn mulsd(dest: Xmm, src: u64) -> Xmm {
    [sse_lane(dest[0], src, op_mul), dest[1]]
}
/// `DIVSD dest, src`.
fn divsd(dest: Xmm, src: u64) -> Xmm {
    [sse_lane(dest[0], src, op_div), dest[1]]
}
/// `SQRTSD dest, src`: the square root of the source's low lane (a NaN quieted, a negative
/// number but -0 the default NaN).
fn sqrtsd(dest: Xmm, src: u64) -> Xmm {
    let r = if nan_bits(src) {
        src | QUIET_BIT
    } else {
        let v = f64::from_bits(src).sqrt();
        if v.is_nan() {
            SSE_DEFAULT_NAN
        } else {
            v.to_bits()
        }
    };
    [r, dest[1]]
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
/// `PSLLQ` by `count`.
fn psllq(a: Xmm, count: u64) -> Xmm {
    if count > 63 {
        [0, 0]
    } else {
        [a[0] << count, a[1] << count]
    }
}
/// `PSUBQ`.
fn psubq(a: Xmm, b: Xmm) -> Xmm {
    [a[0].wrapping_sub(b[0]), a[1].wrapping_sub(b[1])]
}
/// The four dwords of a register, low first.
#[allow(clippy::cast_possible_truncation)]
fn dwords(a: Xmm) -> [u32; 4] {
    [
        a[0] as u32,
        (a[0] >> 32) as u32,
        a[1] as u32,
        (a[1] >> 32) as u32,
    ]
}
fn from_dwords(d: [u32; 4]) -> Xmm {
    [
        u64::from(d[0]) | (u64::from(d[1]) << 32),
        u64::from(d[2]) | (u64::from(d[3]) << 32),
    ]
}
/// `PSUBD`.
fn psubd(a: Xmm, b: Xmm) -> Xmm {
    let (a, b) = (dwords(a), dwords(b));
    from_dwords([
        a[0].wrapping_sub(b[0]),
        a[1].wrapping_sub(b[1]),
        a[2].wrapping_sub(b[2]),
        a[3].wrapping_sub(b[3]),
    ])
}
/// `PCMPEQD`.
fn pcmpeqd(a: Xmm, b: Xmm) -> Xmm {
    let (a, b) = (dwords(a), dwords(b));
    let eq = |i: usize| if a[i] == b[i] { u32::MAX } else { 0 };
    from_dwords([eq(0), eq(1), eq(2), eq(3)])
}
/// `PMOVMSKB`: the top bit of each of the 16 bytes.
fn pmovmskb(a: Xmm) -> u32 {
    let mut mask = 0;
    for byte in 0..16 {
        let lane = a[byte / 8];
        if (lane >> (8 * (byte % 8) + 7)) & 1 != 0 {
            mask |= 1 << byte;
        }
    }
    mask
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
fn from_words(w: [u16; 8]) -> Xmm {
    let mut a = [0u64; 2];
    for (i, word) in w.iter().enumerate() {
        a[i / 4] |= u64::from(*word) << (16 * (i % 4));
    }
    a
}
/// `PMAXSW`: the signed maximum of each word.
fn pmaxsw(a: Xmm, b: Xmm) -> Xmm {
    let (a, b) = (words(a), words(b));
    let mut w = [0u16; 8];
    for i in 0..8 {
        w[i] = (a[i] as i16).max(b[i] as i16) as u16;
    }
    from_words(w)
}
/// `PEXTRW r32, xmm, i`: the word, zero-extended.
fn pextrw(a: Xmm, i: usize) -> u32 {
    u32::from(words(a)[i])
}
/// `PINSRW xmm, r32, i`: the low word of `value` in word `i`.
#[allow(clippy::cast_possible_truncation)]
fn pinsrw(a: Xmm, value: u32, i: usize) -> Xmm {
    let mut w = words(a);
    w[i] = value as u16;
    from_words(w)
}
/// `PSHUFD`: dword `i` of the result is dword `(imm >> 2i) & 3` of the source.
fn pshufd(a: Xmm, imm: u8) -> Xmm {
    let d = dwords(a);
    let pick = |i: u32| d[usize::from((imm >> (2 * i)) & 3)];
    from_dwords([pick(0), pick(1), pick(2), pick(3)])
}
/// `UNPCKLPD dest, src`: the two low lanes.
fn unpcklpd(dest: Xmm, src: Xmm) -> Xmm {
    [dest[0], src[0]]
}
/// `MOVLPD xmm, m64` (and `MOVSD xmm, xmm`): the low lane replaced.
fn movlpd(dest: Xmm, value: u64) -> Xmm {
    [value, dest[1]]
}
/// `MOVQ xmm, m64` / `MOVQ xmm, xmm` / `MOVSD xmm, m64`: the low lane, the high one zero.
fn movq(value: u64) -> Xmm {
    [value, 0]
}
/// `MOVD xmm, r32`.
fn movd(value: u32) -> Xmm {
    [u64::from(value), 0]
}
/// `CVTDQ2PD`: the two low dwords as signed integers, converted exactly.
fn cvtdq2pd(src: Xmm) -> Xmm {
    let d = dwords(src);
    [
        f64::from(d[0] as i32).to_bits(),
        f64::from(d[1] as i32).to_bits(),
    ]
}
/// `CVTSD2SI r32, xmm`: rounded to nearest even (`MXCSR`'s rounding), the integer indefinite
/// 0x80000000 for a NaN or a value out of range: the same conversion as `FISTP` under the
/// default control word (`engine_core::x87::fistp`).
fn cvtsd2si(src: u64) -> u32 {
    engine_core::x87::fistp(f64::from_bits(src)) as u32
}

/// A 16-byte memory operand (`MOVAPD`, a packed instruction's source).
fn m128(e: &Engine, at: u32) -> Xmm {
    [e.mem.u64(at), e.mem.u64(at + 8)]
}

/// `ANDNPD dest, src`: `!dest & src`.
fn andnpd(dest: Xmm, src: Xmm) -> Xmm {
    [!dest[0] & src[0], !dest[1] & src[1]]
}

/// `CMPLTSD dest, src`: the low lane all ones when `dest < src` (ordered), else zero.
fn cmpltsd(dest: Xmm, src: u64) -> Xmm {
    let less = f64::from_bits(dest[0]) < f64::from_bits(src);
    [if less { u64::MAX } else { 0 }, dest[1]]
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

fn paddq(a: Xmm, b: Xmm) -> Xmm {
    [a[0].wrapping_add(b[0]), a[1].wrapping_add(b[1])]
}

/// `UNPCKHPD dest, src`: the two high lanes.
fn unpckhpd(dest: Xmm, src: Xmm) -> Xmm {
    [dest[1], src[1]]
}

/// `pow`'s SSE2 constants (each a double, or the pair at a 16-byte address), named by how the
/// body uses them: the masks the base is split with (`010f84c0`, ANDed with it; `010f84d0`, ORed
/// in after, also the numerator of a zero base's reciprocal and the result of a zero exponent;
/// `010f84e0`, the magnitude mask), the high-part mask of the products (`010f8518`), the addend
/// of the second sum (`010f8520`), the rounding constant added and subtracted (`010f84b0`), the
/// pairs of the final polynomial (`010f84f0`, `010f8500`), its last factor (`010f8510`), the
/// pairs of the logarithm's polynomial (`010f7c90`, `010f7ca0`), the operand squared for an
/// invalid negative base (`010f8528`) and its result (`010f8560`), the results `010f8530`,
/// `010f8538` and `010f8540` (also the odd-exponent test's pattern), the overflow factors
/// (`010f8548`, `010f8550`) and the underflow one (`010f8558`).
const POW_FRACTION_MASK: u32 = 0x010f_84c0;
const POW_EXPONENT_BITS: u32 = 0x010f_84d0;
const POW_MAGNITUDE_MASK: u32 = 0x010f_84e0;
const POW_HIGH_MASK: u32 = 0x010f_8518;
const POW_SECOND_ADDEND: u32 = 0x010f_8520;
const POW_ROUNDER: u32 = 0x010f_84b0;
const POW_FINAL_PAIR_A: u32 = 0x010f_84f0;
const POW_FINAL_PAIR_B: u32 = 0x010f_8500;
const POW_FINAL_FACTOR: u32 = 0x010f_8510;
const POW_LOG_PAIR_A: u32 = 0x010f_7c90;
const POW_LOG_PAIR_B: u32 = 0x010f_7ca0;
const POW_INVALID_OPERAND: u32 = 0x010f_8528;
const POW_INVALID_RESULT: u32 = 0x010f_8560;
const POW_RESULT_8530: u32 = 0x010f_8530;
const POW_RESULT_8538: u32 = 0x010f_8538;
const POW_RESULT_8540: u32 = 0x010f_8540;
const POW_OVERFLOW_A: u32 = 0x010f_8548;
const POW_OVERFLOW_B: u32 = 0x010f_8550;
const POW_UNDERFLOW: u32 = 0x010f_8558;
/// `pow`'s SSE2 tables, indexed as the body indexes them: `010f4c30` (doubles, the first
/// factor; its first entry is also the result of a base of 1 to an infinite power), `010f5040`
/// (pairs), `010f5850` (doubles), `010f5c60` (pairs), `010f6470` (doubles), `010f6c80` (pairs)
/// and `010f7cb0` (pairs of the final scaling).
const POW_TABLE_FIRST: u32 = 0x010f_4c30;
const POW_TABLE_FIRST_PAIRS: u32 = 0x010f_5040;
const POW_TABLE_SECOND: u32 = 0x010f_5850;
const POW_TABLE_SECOND_PAIRS: u32 = 0x010f_5c60;
const POW_TABLE_THIRD: u32 = 0x010f_6470;
const POW_TABLE_THIRD_PAIRS: u32 = 0x010f_6c80;
const POW_TABLE_SCALE: u32 = 0x010f_7cb0;

// Typed from 00ed8790
/// The register form of `pow`'s SSE2 body (no label; Ghidra gives it no name), base in `ST1`,
/// exponent in `ST0` (registered with the base first): a 16-byte aligned frame (`AND ESP,
/// -16`), the base and the exponent stored to it (`FXCH`, `FSTP` twice: a signalling NaN is
/// stored quiet), and the stack body `00ed87a9` called on it.
pub fn fn_00ed8790(e: &mut Engine, x: f64, y: f64) -> f64 {
    let base = x87_load64(x.to_bits());
    let exponent = x87_load64(y.to_bits());
    typed_call!(FAMILY, 0x00ed_87a9, fn_00ed87a9(e, base, exponent))
}

/// Where `pow`'s SSE2 body goes next (its labels).
#[derive(Clone, Copy)]
enum PowSse {
    Main,
    Special,
    InfiniteExponentSpecial,
    ZeroLike,
    Rescaled,
    ZeroHigh,
    ZeroPositiveExponent,
    InfiniteBase,
    NegativeZeroResult,
    PositiveOddResult,
    EvenResult,
    PositiveInfiniteBase,
    NanResult,
    NonInteger,
    InfiniteExponent,
    InfiniteExponentFinite,
    PositiveInfinityResult,
    NanExponent,
    ZeroExponent,
    One,
    Error,
    Wide,
    Underflow,
    Overflow,
    Extreme,
    Product,
}

// Typed from 00ed87a9
/// `pow`'s SSE2 body (no label; Ghidra gives it no name), cdecl, the base then the exponent on
/// the stack, the result in `ST0` (`MOVLPD` to a slot, `FLD`). Table driven: the base's fraction
/// picks entries of `010f4c30`, `010f5040`, `010f5850`, `010f5c60`, `010f6470` and `010f6c80`
/// for its logarithm in two parts, which times the exponent (split by the mask at `010f8518`) is
/// rounded by `CVTSD2SI` into the index of `010f7cb0` and the scale, and the remainder goes
/// through the polynomial at `010f84f0`/`010f8500`/`010f8510`. Every instruction is the exe's,
/// in its order (see the module's SSE2 notes).
///
/// Special cases: a negative, zero, denormal, infinite or NaN base (its top word below 0x10 or
/// above 0x7fef) goes through the exponent's class: a NaN exponent (`ADDSD` of it with itself)
/// or NaN base gives error 0x3ee with the quiet NaN; a zero exponent 1.0 (`010f84d0`), with
/// error 0x1a for a zero base and 0x1d for a NaN one; a zero or denormal base is rescaled by
/// 2^64 and rejoins the main path, a zero one gives +-0 for a positive exponent and +-infinity
/// with error 0x1b for a negative one (sign for an odd integer exponent, tested with
/// `010f8540`); a negative base with a non-integer exponent gives `010f8560` with error 0x1c, an
/// integer one rejoins the main path with the result's sign; an infinite base, or an infinite
/// exponent, gives 0, 1.0, +infinity (`010f8530`), `010f8538` or `010f8540` by the signs and
/// `|x|` against 1, a base of +-1 to an infinite power error 0x1c with `010f4c30`'s entry. A
/// result exponent out of range overflows (error 0x18, `010f8548` times `010f8550`, or the
/// latter squared) or underflows (error 0x19, `010f8558` squared with the sign); the slow path
/// for large scales checks the final exponent for both. Errors go to `___libm_error_support`
/// with the argument slots and a result slot holding the low lane of `XMM0`, whose value is
/// then the result.
pub fn fn_00ed87a9(e: &mut Engine, x: f64, y: f64) -> f64 {
    e.with_stack(0x18, |e, slot| {
        let args_at = slot.addr();
        e.mem.set_u64(args_at, x.to_bits());
        e.mem.set_u64(args_at + 8, y.to_bits());
        pow_sse2(e, args_at)
    })
}

/// The body of [`fn_00ed87a9`] with the base at `at` and the exponent at `at + 8` (the stack's
/// `[ESP+4]` and `[ESP+0xc]`), the result slot at `at + 0x10`.
#[allow(clippy::cast_possible_truncation)]
fn pow_sse2(e: &mut Engine, at: u32) -> f64 {
    let m = |e: &Engine, a: u32| e.mem.u64(a);
    let base = m(e, at);
    let exponent = m(e, at + 8);
    let mut x: [Xmm; 8] = [[0; 2]; 8];
    let (mut eax, mut ecx, mut edx): (u32, u32, u32);
    // 00ed87a9
    x[0] = movlpd(x[0], base);
    x[7] = movlpd(x[7], m(e, POW_FRACTION_MASK));
    x[2] = movlpd(x[2], m(e, POW_EXPONENT_BITS));
    x[7] = andpd(x[7], x[0]);
    x[4] = movlpd(x[4], x[0][0]);
    x[0] = psrlq(x[0], 0x2c);
    eax = pextrw(x[0], 0);
    x[7] = orpd(x[7], x[2]);
    ecx = pextrw(x[4], 3);
    eax &= 0xff;
    eax = eax.wrapping_add(1);
    eax &= 0x1fe;
    x[7] = mulsd(x[7], m(e, POW_TABLE_FIRST + eax * 4));
    x[5] = movlpd(x[5], m(e, POW_TABLE_FIRST + eax * 4));
    eax = eax.wrapping_add(eax);
    x[6] = m128(e, POW_TABLE_FIRST_PAIRS + eax * 4);
    edx = 0x7fef;
    edx = edx.wrapping_sub(ecx);
    ecx = ecx.wrapping_sub(0x10);
    ecx |= edx;
    let mut step = if ecx >= 0x8000_0000 {
        PowSse::Special
    } else {
        ecx = 0;
        edx = 0x3_fe7f;
        PowSse::Main
    };
    loop {
        step = match step {
            PowSse::Main => {
                // 00ed8826
                x[1] = movd(edx);
                x[0] = psubq(x[0], x[1]);
                x[0] = psrlq(x[0], 8);
                x[0] = cvtdq2pd(x[0]);
                x[1] = movlpd(x[1], m(e, POW_HIGH_MASK));
                x[3] = movlpd(x[3], x[7][0]);
                x[7] = psrlq(x[7], 0x26);
                eax = pextrw(x[7], 0);
                x[4] = andpd(x[4], m128(e, POW_FRACTION_MASK));
                eax &= 0xff;
                eax = eax.wrapping_add(1);
                eax &= 0x1fe;
                x[3] = mulsd(x[3], m(e, POW_TABLE_SECOND + eax * 4));
                x[5] = mulsd(x[5], m(e, POW_TABLE_SECOND + eax * 4));
                eax = eax.wrapping_add(eax);
                x[6] = addpd(x[6], m128(e, POW_TABLE_SECOND_PAIRS + eax * 4));
                x[4] = orpd(x[4], m128(e, POW_EXPONENT_BITS));
                x[6] = addsd(x[6], x[0][0]);
                x[1] = andpd(x[1], x[4]);
                x[2] = movlpd(x[2], x[3][0]);
                x[3] = psrlq(x[3], 0x1f);
                eax = pextrw(x[3], 0);
                x[0] = movlpd(x[0], m(e, POW_HIGH_MASK));
                x[4] = subsd(x[4], x[1][0]);
                x[7] = movlpd(x[7], m(e, POW_SECOND_ADDEND));
                eax &= 0x1ff;
                eax = eax.wrapping_add(1);
                eax &= 0x3fe;
                x[5] = mulsd(x[5], m(e, POW_TABLE_THIRD + eax * 4));
                x[2] = mulsd(x[2], m(e, POW_TABLE_THIRD + eax * 4));
                x[6] = addpd(x[6], m128(e, POW_TABLE_THIRD_PAIRS + eax * 8));
                x[0] = andpd(x[0], x[5]);
                x[5] = subsd(x[5], x[0][0]);
                x[7] = addsd(x[7], x[2][0]);
                x[3] = movlpd(x[3], x[0][0]);
                x[0] = mulsd(x[0], x[1][0]);
                x[1] = mulsd(x[1], x[5][0]);
                x[3] = mulsd(x[3], x[4][0]);
                x[2] = subsd(x[2], x[0][0]);
                x[4] = mulsd(x[4], x[5][0]);
                x[0] = movlpd(x[0], x[6][0]);
                x[2] = subsd(x[2], x[1][0]);
                x[6] = addsd(x[6], x[7][0]);
                x[1] = movlpd(x[1], exponent);
                eax = pextrw(x[1], 3);
                x[2] = subsd(x[2], x[3][0]);
                x[0] = subsd(x[0], x[6][0]);
                x[3] = movlpd(x[3], m(e, POW_HIGH_MASK));
                edx = pextrw(x[6], 3);
                x[2] = subsd(x[2], x[4][0]);
                x[4] = movlpd(x[4], x[6][0]);
                x[0] = addsd(x[0], x[7][0]);
                x[7] = subsd(x[7], x[2][0]);
                x[6] = subsd(x[6], x[2][0]);
                x[7] = unpcklpd(x[7], x[7]);
                eax &= 0x7ff0;
                if eax >= 0x7ff0 {
                    PowSse::InfiniteExponent
                } else {
                    edx &= 0x7ff0;
                    eax = eax.wrapping_sub(0x3ff0);
                    eax = eax.wrapping_add(edx);
                    edx = 0x40a0u32.wrapping_sub(eax);
                    eax = eax.wrapping_sub(0x3c70);
                    edx |= eax;
                    if edx >= 0x8000_0000 {
                        PowSse::Extreme
                    } else {
                        PowSse::Product
                    }
                }
            }
            PowSse::Product => {
                // 00ed8978
                x[4] = subsd(x[4], x[6][0]);
                x[2] = subsd(x[2], x[4][0]);
                x[4] = movlpd(x[4], m(e, POW_HIGH_MASK));
                x[3] = andpd(x[3], x[1]);
                x[4] = andpd(x[4], x[6]);
                x[0] = subsd(x[0], x[2][0]);
                x[2] = xorpd(x[2], x[2]);
                edx = 0x4060;
                x[2] = pinsrw(x[2], edx, 3);
                x[5] = movlpd(x[5], x[3][0]);
                x[3] = mulsd(x[3], x[4][0]);
                x[6] = subsd(x[6], x[4][0]);
                x[1] = subsd(x[1], x[5][0]);
                x[3] = mulsd(x[3], x[2][0]);
                x[5] = mulsd(x[5], x[6][0]);
                x[2] = m128(e, POW_LOG_PAIR_A);
                x[4] = mulsd(x[4], x[1][0]);
                eax = cvtsd2si(x[3][0]);
                x[6] = mulsd(x[6], x[1][0]);
                x[1] = m128(e, POW_LOG_PAIR_B);
                x[5] = addsd(x[5], x[4][0]);
                x[4] = pshufd(x[6], 0xee);
                x[5] = addsd(x[5], x[6][0]);
                edx = 0x1_ff7fu32.wrapping_sub(eax);
                eax = eax.wrapping_add(0x1_e1ff);
                edx |= eax;
                eax = eax.wrapping_sub(0x1_e1ff);
                if (edx as i32) <= 0 {
                    PowSse::Wide
                } else {
                    ecx = ecx.wrapping_add(eax);
                    eax &= 0x7f;
                    ecx &= 0xffff_ff80;
                    ecx = ecx.wrapping_add(0x1_ff80);
                    x[4] = addsd(x[4], x[0][0]);
                    x[0] = movlpd(x[0], x[3][0]);
                    x[3] = addsd(x[3], m(e, POW_ROUNDER));
                    x[2] = mulpd(x[2], x[7]);
                    x[3] = subsd(x[3], m(e, POW_ROUNDER));
                    x[7] = mulpd(x[7], x[7]);
                    x[0] = subsd(x[0], x[3][0]);
                    eax = eax.wrapping_mul(16);
                    x[3] = m128(e, POW_TABLE_SCALE.wrapping_add(eax));
                    x[6] = m128(e, POW_FINAL_PAIR_A);
                    x[1] = mulpd(x[1], x[7]);
                    x[2] = addpd(x[2], x[1]);
                    x[1] = pshufd(x[2], 0xee);
                    x[2] = mulsd(x[2], x[7][0]);
                    x[7] = xorpd(x[7], x[7]);
                    edx = 0x3f80;
                    x[2] = addsd(x[2], x[1][0]);
                    x[7] = pinsrw(x[7], edx, 3);
                    x[2] = addsd(x[2], x[4][0]);
                    x[4] = movlpd(x[4], m(e, POW_FINAL_FACTOR));
                    x[1] = movd(ecx);
                    x[2] = mulsd(x[2], exponent);
                    x[0] = mulsd(x[0], x[7][0]);
                    x[1] = psllq(x[1], 0x2d);
                    x[1] = pshufd(x[1], 0x44);
                    x[7] = m128(e, POW_FINAL_PAIR_B);
                    x[5] = addsd(x[5], x[2][0]);
                    x[3] = mulpd(x[3], x[1]);
                    x[0] = addsd(x[0], x[5][0]);
                    x[0] = unpcklpd(x[0], x[0]);
                    x[6] = mulpd(x[6], x[0]);
                    x[4] = mulsd(x[4], x[0][0]);
                    x[0] = mulpd(x[0], x[0]);
                    x[7] = addpd(x[7], x[6]);
                    x[7] = mulpd(x[7], x[0]);
                    x[0] = mulsd(x[0], x[3][0]);
                    x[6] = pshufd(x[7], 0xee);
                    x[0] = mulsd(x[0], x[7][0]);
                    x[5] = pshufd(x[3], 0xee);
                    x[6] = mulsd(x[6], x[3][0]);
                    x[4] = mulsd(x[4], x[3][0]);
                    x[0] = addsd(x[0], x[5][0]);
                    x[0] = addsd(x[0], x[6][0]);
                    x[0] = addsd(x[0], x[4][0]);
                    x[0] = addsd(x[0], x[3][0]);
                    return x87_load64(x[0][0]);
                }
            }
            PowSse::Special => {
                // 00ed8af7
                x[1] = movlpd(x[1], exponent);
                x[3] = movlpd(x[3], m(e, POW_MAGNITUDE_MASK));
                eax = x[1][0] as u32;
                x[2] = movlpd(x[2], x[1][0]);
                x[1] = andpd(x[1], x[3]);
                x[1] = psrlq(x[1], 0x20);
                ecx = x[1][0] as u32;
                if ecx >= 0x7ff0_0000 {
                    PowSse::InfiniteExponentSpecial
                } else {
                    eax |= ecx;
                    if eax == 0 {
                        PowSse::ZeroExponent
                    } else if (edx as i32) >= 0 {
                        // 00ed8c3f
                        ecx = 0;
                        PowSse::ZeroLike
                    } else {
                        edx = edx.wrapping_neg();
                        edx = edx.wrapping_add(0x7fef);
                        x[3] = psllq(x[3], 0x34);
                        x[2] = orpd(x[2], x[3]);
                        ecx = 0x3f3;
                        x[3] = movd(ecx);
                        x[1] = psrlq(x[1], 0x14);
                        x[1] = psubd(x[1], x[3]);
                        x[3] = xorpd(x[3], x[3]);
                        x[1] = pmaxsw(x[1], x[3]);
                        x[2] = psllq(x[2], x[1][0]);
                        x[2] = pcmpeqd(x[2], x[3]);
                        eax = pmovmskb(x[2]);
                        ecx = edx;
                        edx &= 0x7fff;
                        if edx >= 0x7ff0 {
                            PowSse::InfiniteBase
                        } else {
                            eax &= 0xff;
                            if eax != 0xff {
                                PowSse::NonInteger
                            } else {
                                // 00ed8b95: the integer's parity.
                                x[1] = movlpd(x[1], exponent);
                                x[2] = movlpd(x[2], exponent);
                                ecx = 0x3f4;
                                x[3] = movd(ecx);
                                x[1] = andpd(x[1], m128(e, POW_MAGNITUDE_MASK));
                                x[1] = psrlq(x[1], 0x34);
                                x[1] = psubd(x[1], x[3]);
                                x[3] = movlpd(x[3], m(e, POW_RESULT_8540));
                                x[2] = psllq(x[2], x[1][0]);
                                x[2] = pcmpeqd(x[2], x[3]);
                                eax = pmovmskb(x[2]);
                                eax &= 0xff;
                                ecx = 0x3_ff01;
                                ecx = ecx.wrapping_add(eax);
                                ecx &= 0x4_0000;
                                if edx < 0x10 {
                                    PowSse::ZeroLike
                                } else {
                                    edx = 0xb_fe7f;
                                    x[3] = movlpd(x[3], m(e, POW_FRACTION_MASK));
                                    x[2] = movlpd(x[2], m(e, POW_EXPONENT_BITS));
                                    PowSse::Main
                                }
                            }
                        }
                    }
                }
            }
            PowSse::InfiniteExponentSpecial => {
                // 00ed8c00
                x[7] = movlpd(x[7], base);
                x[4] = movlpd(x[4], base);
                edx = x[7][0] as u32;
                x[7] = psrlq(x[7], 0x20);
                eax = x[7][0] as u32;
                ecx = eax;
                eax &= 0x7fff_ffff;
                if eax < 0x7ff0_0000 {
                    PowSse::InfiniteExponentFinite
                } else if eax > 0x7ff0_0000 || edx != 0 {
                    PowSse::NanResult
                } else {
                    PowSse::InfiniteExponentFinite
                }
            }
            PowSse::ZeroLike => {
                // 00ed8c44
                x[0] = xorpd(x[0], x[0]);
                eax = 0x43f0;
                x[0] = pinsrw(x[0], eax, 3);
                x[7] = movlpd(x[7], m(e, POW_FRACTION_MASK));
                x[2] = movlpd(x[2], m(e, POW_EXPONENT_BITS));
                x[0] = mulsd(x[0], x[4][0]);
                edx = x[4][0] as u32;
                x[4] = psrlq(x[4], 0x20);
                eax = x[4][0] as u32;
                if edx == 0 {
                    PowSse::ZeroHigh
                } else {
                    PowSse::Rescaled
                }
            }
            PowSse::Rescaled => {
                // 00ed8c78
                x[7] = andpd(x[7], x[0]);
                x[4] = movlpd(x[4], x[0][0]);
                x[0] = andpd(x[0], m128(e, POW_MAGNITUDE_MASK));
                x[0] = psrlq(x[0], 0x2c);
                eax = pextrw(x[0], 0);
                x[7] = orpd(x[7], x[2]);
                eax &= 0xff;
                eax = eax.wrapping_add(1);
                eax &= 0x1fe;
                x[7] = mulsd(x[7], m(e, POW_TABLE_FIRST + eax * 4));
                x[5] = movlpd(x[5], m(e, POW_TABLE_FIRST + eax * 4));
                eax = eax.wrapping_add(eax);
                x[6] = m128(e, POW_TABLE_FIRST_PAIRS + eax * 4);
                edx = 0x4_3e7f;
                PowSse::Main
            }
            PowSse::ZeroHigh => {
                // 00ed8cca
                edx = eax;
                edx &= 0x7fff_ffff;
                if edx != 0 {
                    PowSse::Rescaled
                } else {
                    edx = (exponent >> 32) as u32;
                    edx &= 0x8000_0000;
                    if edx == 0 {
                        PowSse::ZeroPositiveExponent
                    } else {
                        // A zero base to a negative power: +-infinity, error 0x1b.
                        ecx <<= 0xd;
                        eax &= ecx;
                        edx = 0x7ff0_0000;
                        edx |= eax;
                        x[0] = movd(edx);
                        x[0] = psllq(x[0], 0x20);
                        x[1] = movlpd(x[1], m(e, POW_EXPONENT_BITS));
                        x[2] = movlpd(x[2], base);
                        // DIVSD XMM1, XMM2: a zero divide; the quotient is not used.
                        x[1] = divsd(x[1], x[2][0]);
                        edx = 0x1b;
                        PowSse::Error
                    }
                }
            }
            PowSse::ZeroPositiveExponent => {
                // 00ed8d17
                ecx <<= 0xd;
                eax &= ecx;
                if eax != 0 {
                    return x87_load64(m(e, POW_RESULT_8540));
                }
                return 0.0;
            }
            PowSse::InfiniteBase => {
                // 00ed8d28
                x[3] = movlpd(x[3], m(e, POW_FRACTION_MASK));
                x[1] = xorpd(x[1], x[1]);
                x[3] = andpd(x[3], x[4]);
                x[1] = pcmpeqd(x[1], x[3]);
                ecx = pmovmskb(x[1]);
                ecx &= 0xff;
                if ecx != 0xff {
                    PowSse::NanResult
                } else {
                    ecx = pextrw(x[4], 3);
                    ecx &= 0x8000;
                    if ecx == 0 {
                        PowSse::PositiveInfiniteBase
                    } else {
                        eax &= 0xff;
                        if eax != 0xff {
                            PowSse::EvenResult
                        } else {
                            x[1] = movlpd(x[1], exponent);
                            x[2] = movlpd(x[2], exponent);
                            ecx = 0x3f4;
                            x[3] = movd(ecx);
                            x[1] = andpd(x[1], m128(e, POW_MAGNITUDE_MASK));
                            x[1] = psrlq(x[1], 0x34);
                            x[1] = psubd(x[1], x[3]);
                            x[3] = xorpd(x[3], x[3]);
                            x[2] = psllq(x[2], x[1][0]);
                            x[2] = pcmpeqd(x[2], x[3]);
                            eax = pmovmskb(x[2]);
                            eax &= 0xff;
                            if eax == 0xff {
                                PowSse::EvenResult
                            } else {
                                // 00ed8db4: an odd power.
                                x[1] = movlpd(x[1], exponent);
                                eax = pextrw(x[1], 3);
                                eax &= 0x8000;
                                if eax == 0 {
                                    PowSse::PositiveOddResult
                                } else {
                                    PowSse::NegativeZeroResult
                                }
                            }
                        }
                    }
                }
            }
            PowSse::NegativeZeroResult => {
                // 00ed8dc9
                return x87_load64(m(e, POW_RESULT_8540));
            }
            PowSse::PositiveOddResult => {
                // 00ed8dd0
                return x87_load64(m(e, POW_RESULT_8538));
            }
            PowSse::EvenResult => {
                // 00ed8dd7
                x[1] = movlpd(x[1], exponent);
                eax = pextrw(x[1], 3);
                eax &= 0x8000;
                if eax == 0 {
                    PowSse::PositiveInfinityResult
                } else {
                    return 0.0;
                }
            }
            PowSse::PositiveInfiniteBase => {
                // 00ed8df3
                x[1] = movlpd(x[1], exponent);
                eax = pextrw(x[1], 3);
                eax &= 0x8000;
                if eax == 0 {
                    PowSse::PositiveInfinityResult
                } else {
                    return 0.0;
                }
            }
            PowSse::NanResult => {
                // 00ed8e0f: ADDSD XMM4, XMM4 (the base's NaN, quiet).
                x[4] = addsd(x[4], x[4][0]);
                x[0] = movlpd(x[0], x[4][0]);
                edx = 0x3ee;
                PowSse::Error
            }
            PowSse::NonInteger => {
                // 00ed8e21
                x[2] = movlpd(x[2], base);
                eax = x[2][0] as u32;
                x[2] = psrlq(x[2], 0x20);
                edx = x[2][0] as u32;
                edx &= 0x7fff_ffff;
                eax |= edx;
                ecx = 0;
                if eax == 0 {
                    PowSse::ZeroHigh
                } else {
                    x[1] = movlpd(x[1], m(e, POW_INVALID_OPERAND));
                    x[0] = movlpd(x[0], m(e, POW_INVALID_RESULT));
                    // MULSD XMM1, XMM1: raises the invalid flag; the product is not used.
                    x[1] = mulsd(x[1], x[1][0]);
                    edx = 0x1c;
                    PowSse::Error
                }
            }
            PowSse::InfiniteExponent => {
                // 00ed8e68
                x[4] = movlpd(x[4], base);
                x[2] = movlpd(x[2], exponent);
                x[3] = movlpd(x[3], m(e, POW_FRACTION_MASK));
                x[1] = xorpd(x[1], x[1]);
                x[3] = andpd(x[3], x[2]);
                x[1] = pcmpeqd(x[1], x[3]);
                eax = pmovmskb(x[1]);
                eax &= 0xff;
                if eax != 0xff {
                    PowSse::NanExponent
                } else {
                    eax = x[4][0] as u32;
                    if eax != 0 {
                        PowSse::InfiniteExponentFinite
                    } else {
                        x[4] = psrlq(x[4], 0x20);
                        edx = x[4][0] as u32;
                        if edx == 0x3ff0_0000 {
                            PowSse::One
                        } else if edx != 0xbff0_0000 {
                            PowSse::InfiniteExponentFinite
                        } else {
                            return 1.0;
                        }
                    }
                }
            }
            PowSse::InfiniteExponentFinite => {
                // 00ed8ec5
                x[3] = movlpd(x[3], m(e, POW_FRACTION_MASK));
                x[1] = xorpd(x[1], x[1]);
                x[3] = andpd(x[3], x[2]);
                x[1] = pcmpeqd(x[1], x[3]);
                eax = pmovmskb(x[1]);
                eax &= 0xff;
                if eax != 0xff {
                    PowSse::NanExponent
                } else {
                    eax = pextrw(x[2], 3);
                    x[4] = movlpd(x[4], base);
                    eax &= 0x8000;
                    ecx ^= 0xbff0_0000;
                    edx |= ecx;
                    if edx == 0 {
                        PowSse::One
                    } else {
                        let magnitude = pextrw(x[4], 3) & 0x7ff0;
                        if eax != 0 {
                            // 00ed8f0f: a negative infinite exponent.
                            if magnitude < 0x3ff0 {
                                PowSse::PositiveInfinityResult
                            } else {
                                return 0.0;
                            }
                        } else if magnitude >= 0x3ff0 {
                            PowSse::PositiveInfinityResult
                        } else {
                            return 0.0;
                        }
                    }
                }
            }
            PowSse::PositiveInfinityResult => {
                // 00ed8f37
                return x87_load64(m(e, POW_RESULT_8530));
            }
            PowSse::NanExponent => {
                // 00ed8f3e: ADDSD XMM2, XMM2 (the exponent's NaN, quiet).
                x[2] = addsd(x[2], x[2][0]);
                x[0] = movlpd(x[0], x[2][0]);
                edx = 0x3ee;
                PowSse::Error
            }
            PowSse::ZeroExponent => {
                // 00ed8f4d
                eax = x[4][0] as u32;
                x[4] = psrlq(x[4], 0x20);
                edx = x[4][0] as u32;
                edx &= 0x7fff_ffff;
                ecx = eax;
                eax |= edx;
                x[0] = movlpd(x[0], m(e, POW_EXPONENT_BITS));
                edx = 0x1a;
                if eax == 0 {
                    PowSse::Error
                } else {
                    eax = x[4][0] as u32;
                    edx = 0x1d;
                    eax &= 0x7fff_ffff;
                    if eax > 0x7ff0_0000 || (eax == 0x7ff0_0000 && ecx != 0) {
                        PowSse::Error
                    } else {
                        // 00ed8f92
                        return x87_load64(x[0][0]);
                    }
                }
            }
            PowSse::One => {
                // 00ed8fa3
                x[0] = movlpd(x[0], m(e, POW_TABLE_FIRST));
                edx = 0x1c;
                PowSse::Error
            }
            PowSse::Error => {
                // 00ed8fb0: ___libm_error_support(&x, &y, &result, code) with the result slot
                // holding XMM0's low lane.
                let result = at + 0x10;
                e.mem.set_u64(result, x[0][0]);
                e.call(LIBM_ERROR_SUPPORT, &args![at, at + 8, result, edx]);
                return x87_load64(e.mem.u64(result));
            }
            PowSse::Wide => {
                // 00ed8fe0
                if (eax as i32) > 0 {
                    if eax >= 0x4_0000 {
                        PowSse::Overflow
                    } else {
                        // 00ed8ff0
                        edx = eax;
                        eax &= 0x7f;
                        ecx = ecx.wrapping_add(0x3_ff00);
                        edx = edx.wrapping_sub(0x80);
                        edx &= 0xffff_ff80;
                        return pow_sse2_scaled(e, &mut x, eax, ecx, edx, 0x3ff0, exponent, at);
                    }
                } else if (eax as i32) <= -0x3_fe00 {
                    PowSse::Underflow
                } else {
                    // 00ed9018
                    edx = eax;
                    eax &= 0x7f;
                    ecx = ecx.wrapping_add(0x80);
                    edx &= 0xffff_ff80;
                    edx = edx.wrapping_add(0x3_fe80);
                    return pow_sse2_scaled(e, &mut x, eax, ecx, edx, 0, exponent, at);
                }
            }
            PowSse::Underflow => {
                // 00ed9209
                x[0] = movlpd(x[0], m(e, POW_UNDERFLOW));
                x[1] = movd(ecx);
                x[0] = mulsd(x[0], x[0][0]);
                x[1] = psllq(x[1], 0x2d);
                x[0] = orpd(x[0], x[1]);
                edx = 0x19;
                PowSse::Error
            }
            PowSse::Overflow => {
                // 00ed922c
                edx = 0x18;
                if ecx != 0 {
                    x[0] = movlpd(x[0], m(e, POW_OVERFLOW_A));
                    x[0] = mulsd(x[0], m(e, POW_OVERFLOW_B));
                } else {
                    x[0] = movlpd(x[0], m(e, POW_OVERFLOW_B));
                    x[0] = mulsd(x[0], x[0][0]);
                }
                PowSse::Error
            }
            PowSse::Extreme => {
                // 00ed925c
                x[4] = pshufd(x[1], 0x44);
                x[4] = mulpd(x[4], x[6]);
                eax = pextrw(x[4], 3);
                eax &= 0x7ff0;
                edx = 0x40a0u32.wrapping_sub(eax);
                eax = eax.wrapping_sub(0x3c70);
                edx |= eax;
                if edx < 0x8000_0000 {
                    PowSse::Product
                } else if eax >= 0x8000_0000 {
                    // 00ed9290: a product too small to matter: +-1.
                    ecx |= 0x1_ff80;
                    x[0] = movd(ecx);
                    x[0] = psllq(x[0], 0x2d);
                    return x87_load64(x[0][0]);
                } else {
                    // 00ed92b0
                    x[4] = movlpd(x[4], base);
                    edx = pextrw(x[4], 3);
                    edx &= 0x7ff0;
                    edx = edx.wrapping_sub(0x3ff0);
                    eax = pextrw(x[1], 3);
                    eax ^= edx;
                    eax &= 0x8000;
                    if eax != 0 {
                        PowSse::Underflow
                    } else {
                        PowSse::Overflow
                    }
                }
            }
        };
    }
}

/// `pow`'s SSE2 path for a scale beyond the main path's range (`00ed9033`, after `PUSH ESI;
/// PUSH EDI`): the same final polynomial, the scale split into two factors (`ECX` and `EDX`
/// shifted into exponents, `EDI` the second factor's exponent word), the sum masked by the
/// shift count `EDX` (`PCMPEQD`/`PSLLQ` all-ones masks) so its parts add exactly, and the
/// final exponent checked: all ones is error 0x18 (overflow), zero error 0x19 (underflow).
#[allow(clippy::too_many_arguments)]
fn pow_sse2_scaled(
    e: &mut Engine,
    x: &mut [Xmm; 8],
    eax_in: u32,
    ecx: u32,
    edx_in: u32,
    edi: u32,
    exponent: u64,
    at: u32,
) -> f64 {
    let m = |e: &Engine, a: u32| e.mem.u64(a);
    let mut eax = eax_in;
    let mut edx = edx_in;
    // 00ed9033
    x[4] = addsd(x[4], x[0][0]);
    x[0] = movlpd(x[0], x[3][0]);
    x[3] = addsd(x[3], m(e, POW_ROUNDER));
    // PUSH ESI; PUSH EDI (EDI set by the caller); MOV ESI, EDX; SUB ESI, 0x1ff80.
    let esi = edx.wrapping_sub(0x1_ff80);
    x[2] = mulpd(x[2], x[7]);
    x[3] = subsd(x[3], m(e, POW_ROUNDER));
    x[7] = mulpd(x[7], x[7]);
    x[0] = subsd(x[0], x[3][0]);
    eax = eax.wrapping_mul(16);
    x[3] = m128(e, POW_TABLE_SCALE.wrapping_add(eax));
    x[6] = m128(e, POW_FINAL_PAIR_A);
    x[1] = mulpd(x[1], x[7]);
    x[2] = addpd(x[2], x[1]);
    x[1] = pshufd(x[2], 0xee);
    x[2] = mulsd(x[2], x[7][0]);
    x[2] = addsd(x[2], x[1][0]);
    x[2] = addsd(x[2], x[4][0]);
    x[4] = movlpd(x[4], m(e, POW_FINAL_FACTOR));
    x[1] = movd(edx);
    edx = edx.wrapping_sub(0x1_ff80);
    edx = edx.wrapping_neg();
    edx = ((edx as i32) >> 7) as u32;
    edx = edx.wrapping_add(2);
    eax = edx;
    eax &= 0x20;
    edx = edx.wrapping_add(eax);
    x[7] = xorpd(x[7], x[7]);
    eax = 0x3f80;
    x[7] = pinsrw(x[7], eax, 3);
    // MULSD XMM2, [ESP+0x14]: the exponent (two words pushed above the arguments).
    x[2] = mulsd(x[2], exponent);
    x[0] = mulsd(x[0], x[7][0]);
    x[1] = psllq(x[1], 0x2d);
    x[1] = pshufd(x[1], 0x44);
    x[7] = m128(e, POW_FINAL_PAIR_B);
    x[5] = addsd(x[5], x[2][0]);
    x[3] = mulpd(x[3], x[1]);
    x[0] = addsd(x[0], x[5][0]);
    x[0] = unpcklpd(x[0], x[0]);
    x[6] = mulpd(x[6], x[0]);
    x[4] = mulsd(x[4], x[0][0]);
    x[0] = mulpd(x[0], x[0]);
    x[7] = addpd(x[7], x[6]);
    x[7] = mulpd(x[7], x[0]);
    x[0] = mulsd(x[0], x[3][0]);
    x[6] = pshufd(x[7], 0xee);
    x[0] = mulsd(x[0], x[7][0]);
    x[5] = pshufd(x[3], 0xee);
    x[6] = mulsd(x[6], x[3][0]);
    x[4] = mulsd(x[4], x[3][0]);
    x[7] = movd(ecx);
    x[7] = psllq(x[7], 0x2d);
    x[2] = movd(edx);
    x[1] = pcmpeqd(x[1], x[1]);
    x[1] = psllq(x[1], x[2][0]);
    x[0] = addsd(x[0], x[5][0]);
    x[0] = addsd(x[0], x[6][0]);
    x[1] = andpd(x[1], x[3]);
    x[0] = addsd(x[0], x[4][0]);
    x[6] = xorpd(x[6], x[6]);
    x[4] = pcmpeqd(x[4], x[4]);
    x[4] = psllq(x[4], x[2][0]);
    x[3] = subsd(x[3], x[1][0]);
    x[2] = movlpd(x[2], x[1][0]);
    x[1] = addsd(x[1], x[0][0]);
    x[1] = andpd(x[1], x[4]);
    x[6] = pinsrw(x[6], edi, 3);
    x[2] = subsd(x[2], x[1][0]);
    x[0] = addsd(x[0], x[2][0]);
    x[0] = addsd(x[0], x[3][0]);
    if (esi as i32) > 0 {
        // 00ed91bf
        x[0] = addsd(x[0], x[1][0]);
        x[0] = mulsd(x[0], x[7][0]);
        x[6] = mulsd(x[6], x[0][0]);
        x[0] = addsd(x[0], x[6][0]);
    } else {
        x[0] = mulsd(x[0], x[7][0]);
        x[1] = mulsd(x[1], x[7][0]);
        x[0] = addsd(x[0], x[1][0]);
        x[6] = mulsd(x[6], x[0][0]);
        x[0] = addsd(x[0], x[6][0]);
    }
    let top = pextrw(x[0], 3) & 0x7ff0;
    let code = if top == 0x7ff0 {
        0x18u32
    } else if top == 0 {
        0x19
    } else {
        return x87_load64(x[0][0]);
    };
    let result = at + 0x10;
    e.mem.set_u64(result, x[0][0]);
    e.call(LIBM_ERROR_SUPPORT, &args![at, at + 8, result, code]);
    x87_load64(e.mem.u64(result))
}

/// `acos`'s SSE2 constants and tables, named by their addresses (`010fXXXX`): the masks and
/// constants `010fae90` (also `ANDNPD`'s mask), `010faea0`, `010fae98`, `010faea8`, the
/// polynomial coefficients `010fae38`, `010fae40`, `010fae48`, `010fae10` and the pairs
/// `010fae50`, `010fae60`, `010fae70`, `010fadd0` (also two results, the low and high lanes
/// added for a tiny argument) and `010fade0`, the results `010fadf0`/`010fadf8` of `|x| = 1`,
/// and the tables `010fa5d0` (doubles) and `010f96d0` (pairs).
const ACOS_AE90: u32 = 0x010f_ae90;
const ACOS_AEA0: u32 = 0x010f_aea0;
const ACOS_AE98: u32 = 0x010f_ae98;
const ACOS_AEA8: u32 = 0x010f_aea8;
const ACOS_AE38: u32 = 0x010f_ae38;
const ACOS_AE40: u32 = 0x010f_ae40;
const ACOS_AE48: u32 = 0x010f_ae48;
const ACOS_AE10: u32 = 0x010f_ae10;
const ACOS_AE50: u32 = 0x010f_ae50;
const ACOS_AE60: u32 = 0x010f_ae60;
const ACOS_AE70: u32 = 0x010f_ae70;
const ACOS_ADD0: u32 = 0x010f_add0;
const ACOS_ADE0: u32 = 0x010f_ade0;
const ACOS_ADF0: u32 = 0x010f_adf0;
const ACOS_TABLE_DOUBLES: u32 = 0x010f_a5d0;
const ACOS_TABLE_PAIRS: u32 = 0x010f_96d0;

// Typed from 00ed9b1e
/// `acos`'s SSE2 core (no label; Ghidra gives it no name), `XMM0` the argument (registered with
/// the double above the return address, which is the same value). Every instruction is the
/// exe's, in its order. The argument's top bits (`>> 44`, the sign dropped, less `0x3fb00`)
/// pick the path: up to `0x3bb` past it a table pair (`010f96d0`) and double (`010fa5d0`) with
/// `sqrt(1 - x^2)` (`SQRTSD`) and a short polynomial; the next 0x41 steps a reduction through
/// `sqrt` of the complement and the same tables, the sign applied at the end (`XORPD`); small
/// arguments a polynomial from pi/2 (`010fadd0`); the last four steps below 1 a polynomial in
/// `1 - |x|`. A tiny argument gives the sum of `010fadd0`'s two lanes; `|x| = 1` the sum of
/// `010fadf0` and `010fadf8` masked by the sign (0 for 1). A NaN is quieted (`ADDSD` with 0)
/// and goes to `___libm_error_support` with code 0x3f0; any other argument above 1 gives `0 *
/// infinity` (the default NaN) with code 0x3a. The error support gets the argument's slot
/// twice and a result slot, whose value is the result.
pub fn fn_00ed9b1e(e: &mut Engine, x: f64) -> f64 {
    e.with_stack(8, |e, slot| {
        e.mem.set_u64(slot.addr(), x.to_bits());
        acos_sse2(e, slot.addr(), movq(x.to_bits()))
    })
}

#[allow(unused_assignments, clippy::cast_possible_truncation)] // the exe's register writes, kept where a path overwrites them
fn acos_sse2(e: &mut Engine, argument: u32, xmm0: Xmm) -> f64 {
    let m = |e: &Engine, a: u32| e.mem.u64(a);
    let mut x: [Xmm; 8] = [[0; 2]; 8];
    x[0] = xmm0;
    let (mut eax, mut ecx, mut edx): (u32, u32, u32);
    // 00ed9b1e
    x[4] = movlpd(x[4], m(e, ACOS_AE90));
    x[3] = movlpd(x[3], m(e, ACOS_AEA0));
    x[5] = xorpd(x[5], x[5]);
    x[2] = movlpd(x[2], m(e, ACOS_AE98));
    x[1] = movlpd(x[1], x[0][0]);
    x[0] = psrlq(x[0], 0x2c);
    edx = x[0][0] as u32;
    x[7] = movlpd(x[7], x[1][0]);
    ecx = 0x2000;
    x[5] = pinsrw(x[5], ecx, 2);
    x[0] = movlpd(x[0], x[1][0]);
    eax = 0x7_ffff;
    eax &= edx;
    eax = eax.wrapping_sub(0x3_fb00);
    if eax < 0x3bb {
        x[1] = mulsd(x[1], x[1][0]);
        edx &= 0xffff;
        x[3] = subsd(x[3], x[1][0]);
        x[3] = sqrtsd(x[3], x[3][0]);
        x[2] = andpd(x[2], x[7]);
        edx &= 0xffff_fffc;
        edx = edx.wrapping_sub(0xfb00);
        x[1] = movlpd(
            x[1],
            m(e, ACOS_TABLE_DOUBLES.wrapping_add(edx.wrapping_mul(2))),
        );
        x[2] = orpd(x[2], x[5]);
        x[4] = m128(e, ACOS_TABLE_PAIRS.wrapping_add(edx.wrapping_mul(4)));
        x[6] = movlpd(x[6], x[7][0]);
        x[7] = addsd(x[7], x[2][0]);
        x[0] = subsd(x[0], x[2][0]);
        x[7] = mulsd(x[7], x[0][0]);
        x[6] = mulsd(x[6], x[1][0]);
        x[3] = mulsd(x[3], x[2][0]);
        x[1] = movlpd(x[1], x[6][0]);
        x[6] = addsd(x[6], x[3][0]);
        x[7] = divsd(x[7], x[6][0]);
        x[0] = movlpd(x[0], m(e, ACOS_AE48));
        x[5] = movlpd(x[5], m(e, ACOS_AE38));
        x[1] = subsd(x[1], x[3][0]);
        x[2] = psrlq(x[2], 0x3f);
        x[3] = movlpd(x[3], x[1][0]);
        x[2] = psllq(x[2], 0x3f);
        x[1] = mulsd(x[1], x[1][0]);
        x[2] = pshufd(x[2], 0x44);
        x[6] = movlpd(x[6], m(e, ACOS_AE40));
        x[3] = mulsd(x[3], x[1][0]);
        x[0] = mulsd(x[0], x[1][0]);
        x[4] = xorpd(x[4], x[2]);
        x[5] = mulsd(x[5], x[3][0]);
        x[4] = subpd(x[4], m128(e, ACOS_ADD0));
        x[3] = mulsd(x[3], x[1][0]);
        x[0] = addsd(x[0], x[6][0]);
        x[0] = mulsd(x[0], x[3][0]);
        x[5] = subsd(x[5], x[4][0]);
        x[4] = pshufd(x[4], 0xee);
        x[0] = addsd(x[0], x[5][0]);
        x[0] = subsd(x[0], x[7][0]);
        x[0] = subsd(x[0], x[4][0]);
        return x87_load64(x[0][0]);
    }
    // 00ed9c46
    eax = eax.wrapping_sub(0x3bb);
    if eax < 0x41 {
        x[7] = psrlq(x[7], 0x26);
        x[7] = psllq(x[7], 0x26);
        eax = pmovmskb(x[0]);
        x[4] = andnpd(x[4], x[0]);
        x[1] = subsd(x[1], x[7][0]);
        x[6] = movlpd(x[6], x[7][0]);
        x[7] = mulsd(x[7], x[7][0]);
        x[0] = addsd(x[0], x[6][0]);
        x[5] = orpd(x[5], x[4]);
        x[3] = subsd(x[3], x[7][0]);
        x[0] = mulsd(x[0], x[1][0]);
        x[4] = movlpd(x[4], x[3][0]);
        x[3] = subsd(x[3], x[0][0]);
        x[3] = sqrtsd(x[3], x[3][0]);
        eax &= 0x80;
        eax >>= 7;
        eax = eax.wrapping_neg();
        x[7] = movlpd(x[7], x[3][0]);
        x[2] = andpd(x[2], x[3]);
        x[3] = psllq(x[3], 2);
        edx = pextrw(x[3], 3);
        x[2] = orpd(x[2], x[5]);
        x[3] = movd(eax);
        x[3] = pshufd(x[3], 0);
        edx = edx.wrapping_sub(0xfec0);
        edx = edx.wrapping_add(edx);
        x[7] = mulsd(
            x[7],
            m(e, ACOS_TABLE_DOUBLES.wrapping_add(edx.wrapping_mul(4))),
        );
        x[6] = mulsd(x[6], x[2][0]);
        x[1] = mulsd(x[1], x[2][0]);
        x[2] = mulsd(x[2], x[2][0]);
        x[6] = subsd(x[6], x[7][0]);
        x[3] = andpd(x[3], m128(e, ACOS_ADE0));
        x[6] = addsd(x[6], x[1][0]);
        x[4] = subsd(x[4], x[2][0]);
        x[7] = addsd(x[7], x[7][0]);
        x[5] = movlpd(x[5], m(e, ACOS_AE38));
        x[4] = subsd(x[4], x[0][0]);
        x[7] = addsd(x[7], x[6][0]);
        x[0] = movlpd(x[0], m(e, ACOS_AE48));
        x[4] = divsd(x[4], x[7][0]);
        x[2] = movlpd(x[2], m(e, ACOS_AE40));
        x[3] = addpd(
            x[3],
            m128(e, ACOS_TABLE_PAIRS.wrapping_add(edx.wrapping_mul(8))),
        );
        x[1] = movlpd(x[1], x[6][0]);
        x[6] = mulsd(x[6], x[6][0]);
        x[0] = mulsd(x[0], x[6][0]);
        x[1] = mulsd(x[1], x[6][0]);
        x[5] = mulsd(x[5], x[1][0]);
        x[1] = mulsd(x[1], x[6][0]);
        x[0] = addsd(x[0], x[2][0]);
        x[6] = xorpd(x[6], x[6]);
        x[0] = mulsd(x[0], x[1][0]);
        x[5] = addsd(x[5], x[3][0]);
        x[0] = addsd(x[0], x[5][0]);
        eax &= 0x8000;
        x[6] = pinsrw(x[6], eax, 3);
        x[5] = movlpd(x[5], x[4][0]);
        x[3] = pshufd(x[3], 0xee);
        x[4] = addsd(x[4], x[3][0]);
        x[3] = subsd(x[3], x[4][0]);
        x[5] = addsd(x[5], x[3][0]);
        x[0] = addsd(x[0], x[5][0]);
        x[0] = addsd(x[0], x[4][0]);
        x[0] = xorpd(x[0], x[6]);
        return x87_load64(x[0][0]);
    }
    // 00ed9d81
    eax = eax.wrapping_add(0x3bbb);
    if eax < 0x3800 {
        x[0] = unpcklpd(x[0], x[0]);
        x[6] = m128(e, ACOS_AE50);
        x[1] = unpcklpd(x[1], x[0]);
        x[2] = m128(e, ACOS_AE60);
        x[4] = m128(e, ACOS_AE70);
        x[0] = mulpd(x[0], x[0]);
        x[5] = m128(e, ACOS_ADD0);
        x[1] = mulpd(x[1], x[0]);
        x[6] = mulpd(x[6], x[0]);
        x[0] = mulpd(x[0], x[0]);
        x[3] = movlpd(x[3], x[1][0]);
        x[1] = mulsd(x[1], x[1][0]);
        x[6] = addpd(x[6], x[2]);
        x[4] = mulpd(x[4], x[0]);
        x[1] = mulsd(x[1], x[3][0]);
        x[6] = addpd(x[6], x[4]);
        x[0] = pshufd(x[5], 0xee);
        x[1] = mulpd(x[1], x[6]);
        x[6] = pshufd(x[5], 0xee);
        x[0] = subsd(x[0], x[7][0]);
        x[2] = pshufd(x[1], 0xee);
        x[5] = subsd(x[5], x[1][0]);
        x[6] = subsd(x[6], x[0][0]);
        x[5] = subsd(x[5], x[2][0]);
        x[7] = subsd(x[7], x[6][0]);
        x[5] = subsd(x[5], x[7][0]);
        x[0] = addsd(x[0], x[5][0]);
        return x87_load64(x[0][0]);
    }
    // 00ed9e21
    eax = eax.wrapping_sub(0x3bfc);
    if eax < 4 {
        x[6] = xorpd(x[6], x[6]);
        x[7] = andpd(x[7], m128(e, ACOS_AE90));
        x[4] = movlpd(x[4], m(e, ACOS_AEA8));
        x[1] = m128(e, ACOS_AE50);
        x[7] = mulsd(x[7], x[4][0]);
        x[2] = m128(e, ACOS_AE60);
        x[4] = subsd(x[4], x[7][0]);
        x[3] = m128(e, ACOS_AE70);
        x[7] = pshufd(x[4], 0x44);
        x[4] = sqrtsd(x[4], x[4][0]);
        x[1] = mulpd(x[1], x[7]);
        x[5] = pshufd(x[7], 0x44);
        eax = pextrw(x[0], 3);
        x[7] = mulpd(x[7], x[7]);
        x[2] = addpd(x[2], x[1]);
        x[1] = movlpd(x[1], m(e, ACOS_AE10));
        x[3] = mulpd(x[3], x[7]);
        x[0] = cmpltsd(x[0], x[6][0]);
        x[7] = mulsd(x[7], x[5][0]);
        x[2] = addpd(x[2], x[3]);
        x[0] = pshufd(x[0], 0x44);
        x[2] = mulsd(x[2], x[7][0]);
        x[0] = andpd(x[0], m128(e, ACOS_ADE0));
        x[2] = mulpd(x[2], x[5]);
        x[1] = andpd(x[1], x[4]);
        x[3] = pshufd(x[4], 0x44);
        x[4] = subsd(x[4], x[1][0]);
        x[3] = addsd(x[3], x[3][0]);
        x[1] = mulsd(x[1], x[1][0]);
        x[3] = subsd(x[3], x[4][0]);
        x[5] = subsd(x[5], x[1][0]);
        x[4] = mulsd(x[4], x[3][0]);
        x[3] = pshufd(x[3], 0xee);
        x[5] = subsd(x[5], x[4][0]);
        x[5] = divsd(x[5], x[3][0]);
        x[3] = addpd(x[3], x[3]);
        x[2] = mulpd(x[2], x[3]);
        x[4] = pshufd(x[2], 0xee);
        x[2] = addsd(x[2], x[0][0]);
        eax &= 0x8000;
        x[6] = pinsrw(x[6], eax, 3);
        x[0] = pshufd(x[0], 0xee);
        x[2] = addsd(x[2], x[4][0]);
        x[2] = addsd(x[2], x[5][0]);
        x[2] = addsd(x[2], x[3][0]);
        x[0] = addsd(x[0], x[2][0]);
        x[0] = xorpd(x[0], x[6]);
        return x87_load64(x[0][0]);
    }
    // 00ed9f23
    eax = eax.wrapping_add(0x3_fefc);
    if eax < 0x3_ff00 {
        // 00eda01d: a tiny argument, the two lanes of 010fadd0 added.
        x[2] = movlpd(x[2], m(e, ACOS_ADD0));
        x[0] = movlpd(x[0], m(e, ACOS_ADD0 + 8));
        x[0] = addsd(x[0], x[2][0]);
        return x87_load64(x[0][0]);
    }
    ecx = x[7][0] as u32;
    x[7] = psrlq(x[7], 0x20);
    edx = x[7][0] as u32;
    edx &= 0x7fff_ffff;
    eax = 0x3ff0_0000u32.wrapping_sub(edx);
    eax |= ecx;
    if eax == 0 {
        // 00ed9fdd: |x| = 1.
        edx = pextrw(x[7], 1);
        edx >>= 0xf;
        edx = edx.wrapping_neg();
        x[7] = movd(edx);
        x[7] = pshufd(x[7], 0);
        x[2] = movlpd(x[2], m(e, ACOS_ADF0));
        x[0] = movlpd(x[0], m(e, ACOS_ADF0 + 8));
        x[2] = andpd(x[2], x[7]);
        x[0] = andpd(x[0], x[7]);
        x[0] = addsd(x[0], x[2][0]);
        return x87_load64(x[0][0]);
    }
    let code = sse2_nan_or_domain(e, &mut x, argument, 0x3f0, 0x3a);
    sse2_error_one(e, argument, x[0][0], code)
}

/// The shared tail of `acos`'s and `asin`'s SSE2 bodies for `|x| > 1` (`00ed9f58`,
/// `00ed7b8d`): `SUB EDX, 1; SBB ECX, 0x7ff00000` on the argument's words (its magnitude above
/// infinity: a NaN) picks `nan_code` with `XMM0 + 0` (`ADDSD` with a zeroed `XMM6`: the NaN
/// quiet); otherwise `XMM0` becomes `0 * infinity` (the default NaN) and the code `domain_code`.
#[allow(clippy::cast_possible_truncation)]
fn sse2_nan_or_domain(
    e: &Engine,
    x: &mut [Xmm; 8],
    argument: u32,
    nan_code: u32,
    domain_code: u32,
) -> u32 {
    x[2] = movlpd(x[2], e.mem.u64(argument));
    let edx = x[2][0] as u32;
    x[2] = psrlq(x[2], 0x20);
    let ecx = x[2][0] as u32 & 0x7fff_ffff;
    let borrow = u32::from(edx == 0);
    let ecx = ecx.wrapping_sub(0x7ff0_0000).wrapping_sub(borrow);
    if (ecx as i32) >= 0 {
        x[6] = xorpd(x[6], x[6]);
        x[0] = addsd(x[0], x[6][0]);
        return nan_code;
    }
    x[1] = xorpd(x[1], x[1]);
    x[0] = xorpd(x[0], x[0]);
    x[1] = pinsrw(x[1], 0x7ff0, 3);
    x[0] = mulsd(x[0], x[1][0]);
    domain_code
}

/// `asin`'s SSE2 constants and tables, named by their addresses (`010f4XXX`): `010f4bd0` (the
/// magnitude mask, also `ANDNPD`'s), `010f4be0`, `010f4bd8`, `010f4b70`, `010f4b60` (masks and
/// constants), the coefficients `010f4b78`, `010f4b80`, `010f4b88`, the pairs `010f4b40` (pi/2's
/// parts), `010f4b90`, `010f4ba0`, `010f4bb0`, `010f4bc0`, and the tables `010f4340` (doubles)
/// and `010f3440` (pairs).
const ASIN_4BD0: u32 = 0x010f_4bd0;
const ASIN_4BE0: u32 = 0x010f_4be0;
const ASIN_4BD8: u32 = 0x010f_4bd8;
const ASIN_4B70: u32 = 0x010f_4b70;
const ASIN_4B60: u32 = 0x010f_4b60;
const ASIN_4B78: u32 = 0x010f_4b78;
const ASIN_4B80: u32 = 0x010f_4b80;
const ASIN_4B88: u32 = 0x010f_4b88;
const ASIN_4B40: u32 = 0x010f_4b40;
const ASIN_4B90: u32 = 0x010f_4b90;
const ASIN_4BA0: u32 = 0x010f_4ba0;
const ASIN_4BB0: u32 = 0x010f_4bb0;
const ASIN_4BC0: u32 = 0x010f_4bc0;
const ASIN_TABLE_DOUBLES: u32 = 0x010f_4340;
const ASIN_TABLE_PAIRS: u32 = 0x010f_3440;

// Typed from 00ed773e
/// `asin`'s SSE2 core (no label), `XMM0` the argument (registered with the double above the
/// return address). The same structure as `acos`'s core on its own constants (`010f4b40` ..
/// `010f4be0`) and tables (`010f4340`, `010f3440`): a table path up to `0x3bb` steps past
/// exponent 0x3fb, a reduction through `sqrt(1 - x^2)` for the next 0x43 (the sign put back with
/// `ORPD`), a polynomial for small arguments, one in the complement for the last two steps
/// below 1; a tiny or denormal argument comes back as it is (`ORPD` with `0 + x`, `MULSD` raising
/// underflow); `|x| = 1` gives pi/2 (`010f4b40`'s lanes added) with the argument's sign
/// (`ANDNPD` with `010f4bd0`); a NaN goes to the error support with code 0x3f1, any other
/// argument above 1 with `0 * infinity` and code 0x3d.
pub fn fn_00ed773e(e: &mut Engine, x: f64) -> f64 {
    e.with_stack(8, |e, slot| {
        e.mem.set_u64(slot.addr(), x.to_bits());
        asin_sse2(e, slot.addr(), movq(x.to_bits()))
    })
}

#[allow(unused_assignments, clippy::cast_possible_truncation)] // the exe's register writes, kept where a path overwrites them
fn asin_sse2(e: &mut Engine, argument: u32, xmm0: Xmm) -> f64 {
    let m = |e: &Engine, a: u32| e.mem.u64(a);
    let mut x: [Xmm; 8] = [[0; 2]; 8];
    x[0] = xmm0;
    let (mut eax, mut ecx, mut edx): (u32, u32, u32);
    // 00ed773e
    x[4] = movlpd(x[4], m(e, ASIN_4BD0));
    x[3] = movlpd(x[3], m(e, ASIN_4BE0));
    x[5] = xorpd(x[5], x[5]);
    x[2] = movlpd(x[2], m(e, ASIN_4BD8));
    x[1] = movlpd(x[1], x[0][0]);
    x[0] = psrlq(x[0], 0x2c);
    edx = x[0][0] as u32;
    x[7] = movlpd(x[7], x[1][0]);
    ecx = 0x2000;
    x[5] = pinsrw(x[5], ecx, 2);
    x[0] = movlpd(x[0], x[1][0]);
    eax = 0x7_ffff;
    eax &= edx;
    eax = eax.wrapping_sub(0x3_fb00);
    if eax < 0x3bb {
        x[1] = mulsd(x[1], x[1][0]);
        edx &= 0xffff;
        x[3] = subsd(x[3], x[1][0]);
        x[3] = sqrtsd(x[3], x[3][0]);
        x[2] = andpd(x[2], x[7]);
        edx &= 0xffff_fffc;
        edx = edx.wrapping_sub(0xfb00);
        x[1] = movlpd(
            x[1],
            m(e, ASIN_TABLE_DOUBLES.wrapping_add(edx.wrapping_mul(2))),
        );
        x[2] = orpd(x[2], x[5]);
        x[4] = m128(e, ASIN_TABLE_PAIRS.wrapping_add(edx.wrapping_mul(4)));
        x[6] = movlpd(x[6], x[7][0]);
        x[7] = addsd(x[7], x[2][0]);
        x[0] = subsd(x[0], x[2][0]);
        x[0] = mulsd(x[0], x[7][0]);
        x[6] = mulsd(x[6], x[1][0]);
        x[3] = mulsd(x[3], x[2][0]);
        x[1] = movlpd(x[1], x[6][0]);
        x[6] = addsd(x[6], x[3][0]);
        x[0] = divsd(x[0], x[6][0]);
        x[7] = movlpd(x[7], m(e, ASIN_4B88));
        x[5] = movlpd(x[5], m(e, ASIN_4B78));
        x[1] = subsd(x[1], x[3][0]);
        x[2] = psrlq(x[2], 0x3f);
        x[3] = movlpd(x[3], x[1][0]);
        x[2] = psllq(x[2], 0x3f);
        x[1] = mulsd(x[1], x[1][0]);
        x[2] = pshufd(x[2], 0x44);
        x[6] = movlpd(x[6], m(e, ASIN_4B80));
        x[3] = mulsd(x[3], x[1][0]);
        x[7] = mulsd(x[7], x[1][0]);
        x[4] = xorpd(x[4], x[2]);
        x[5] = mulsd(x[5], x[3][0]);
        x[3] = mulsd(x[3], x[1][0]);
        x[6] = addsd(x[6], x[7][0]);
        x[6] = mulsd(x[6], x[3][0]);
        x[5] = addsd(x[5], x[4][0]);
        x[4] = pshufd(x[4], 0xee);
        x[6] = addsd(x[6], x[5][0]);
        x[0] = addsd(x[0], x[6][0]);
        x[0] = addsd(x[0], x[4][0]);
        return x87_load64(x[0][0]);
    }
    // 00ed785e
    eax = eax.wrapping_sub(0x3bb);
    if eax < 0x43 {
        x[1] = mulsd(x[1], x[1][0]);
        x[3] = subsd(x[3], x[1][0]);
        x[3] = sqrtsd(x[3], x[3][0]);
        eax = pmovmskb(x[7]);
        x[0] = psllq(x[0], 1);
        x[7] = andpd(x[7], m128(e, ASIN_4B70));
        x[0] = psrlq(x[0], 1);
        x[1] = movlpd(x[1], x[0][0]);
        x[4] = movlpd(x[4], m(e, ASIN_4BE0));
        x[6] = movlpd(x[6], x[7][0]);
        x[1] = subsd(x[1], x[7][0]);
        x[7] = mulsd(x[7], x[7][0]);
        x[0] = addsd(x[0], x[6][0]);
        x[4] = subsd(x[4], x[7][0]);
        x[0] = mulsd(x[0], x[1][0]);
        x[7] = movlpd(x[7], x[3][0]);
        x[2] = andpd(x[2], x[3]);
        x[3] = psllq(x[3], 2);
        edx = pextrw(x[3], 3);
        x[2] = orpd(x[2], x[5]);
        edx = edx.wrapping_sub(0xfec0);
        edx = edx.wrapping_add(edx);
        x[7] = mulsd(
            x[7],
            m(e, ASIN_TABLE_DOUBLES.wrapping_add(edx.wrapping_mul(4))),
        );
        x[6] = mulsd(x[6], x[2][0]);
        x[3] = m128(e, ASIN_4B40);
        x[1] = mulsd(x[1], x[2][0]);
        x[2] = mulsd(x[2], x[2][0]);
        x[6] = subsd(x[6], x[7][0]);
        x[6] = addsd(x[6], x[1][0]);
        x[4] = subsd(x[4], x[2][0]);
        x[7] = addsd(x[7], x[7][0]);
        x[5] = movlpd(x[5], m(e, ASIN_4B78));
        x[4] = subsd(x[4], x[0][0]);
        x[7] = addsd(x[7], x[6][0]);
        x[0] = movlpd(x[0], m(e, ASIN_4B88));
        x[4] = divsd(x[4], x[7][0]);
        x[2] = movlpd(x[2], m(e, ASIN_4B80));
        x[3] = subpd(
            x[3],
            m128(e, ASIN_TABLE_PAIRS.wrapping_add(edx.wrapping_mul(8))),
        );
        x[1] = movlpd(x[1], x[6][0]);
        x[6] = mulsd(x[6], x[6][0]);
        eax &= 0x80;
        eax <<= 8;
        x[0] = mulsd(x[0], x[6][0]);
        x[1] = mulsd(x[1], x[6][0]);
        x[5] = mulsd(x[5], x[1][0]);
        x[1] = mulsd(x[1], x[6][0]);
        x[0] = addsd(x[0], x[2][0]);
        x[6] = xorpd(x[6], x[6]);
        x[0] = mulsd(x[0], x[1][0]);
        x[5] = addsd(x[5], x[3][0]);
        x[6] = pinsrw(x[6], eax, 3);
        x[0] = addsd(x[0], x[5][0]);
        x[3] = pshufd(x[3], 0xee);
        x[0] = subsd(x[0], x[4][0]);
        x[0] = addsd(x[0], x[3][0]);
        x[0] = orpd(x[0], x[6]);
        return x87_load64(x[0][0]);
    }
    // 00ed7985
    eax = eax.wrapping_add(0x3bbb);
    if eax < 0x3800 {
        x[7] = unpcklpd(x[7], x[7]);
        x[6] = m128(e, ASIN_4B90);
        x[1] = unpcklpd(x[1], x[7]);
        x[2] = m128(e, ASIN_4BA0);
        x[4] = m128(e, ASIN_4BB0);
        x[7] = mulpd(x[7], x[7]);
        x[1] = mulpd(x[1], x[7]);
        x[6] = mulpd(x[6], x[7]);
        x[7] = mulpd(x[7], x[7]);
        x[3] = movlpd(x[3], x[1][0]);
        x[1] = mulsd(x[1], x[1][0]);
        x[6] = addpd(x[6], x[2]);
        x[4] = mulpd(x[4], x[7]);
        x[1] = mulsd(x[1], x[3][0]);
        x[6] = addpd(x[6], x[4]);
        x[1] = mulpd(x[1], x[6]);
        x[2] = pshufd(x[1], 0xee);
        x[1] = addsd(x[1], x[2][0]);
        x[0] = addsd(x[0], x[1][0]);
        return x87_load64(x[0][0]);
    }
    // 00ed79fb
    eax = eax.wrapping_sub(0x3bfe);
    if eax < 2 {
        x[1] = mulsd(x[1], x[1][0]);
        x[3] = subsd(x[3], x[1][0]);
        x[3] = sqrtsd(x[3], x[3][0]);
        eax = pextrw(x[7], 3);
        x[7] = andpd(x[7], m128(e, ASIN_4B60));
        x[5] = pshufd(x[3], 0x44);
        x[3] = andpd(x[3], m128(e, ASIN_4B60));
        x[1] = movlpd(x[1], x[7][0]);
        x[4] = movlpd(x[4], m(e, ASIN_4BE0));
        x[6] = movlpd(x[6], x[7][0]);
        x[0] = subsd(x[0], x[7][0]);
        x[7] = mulsd(x[7], x[7][0]);
        x[1] = addsd(x[1], x[1][0]);
        x[1] = mulsd(x[1], x[0][0]);
        x[4] = subsd(x[4], x[7][0]);
        x[6] = movlpd(x[6], x[3][0]);
        x[3] = mulsd(x[3], x[3][0]);
        x[0] = mulsd(x[0], x[0][0]);
        x[4] = subsd(x[4], x[1][0]);
        x[6] = subsd(x[6], x[5][0]);
        x[5] = addsd(x[5], x[5][0]);
        x[4] = subsd(x[4], x[3][0]);
        x[2] = m128(e, ASIN_4B90);
        x[3] = pshufd(x[5], 0xee);
        x[4] = subsd(x[4], x[0][0]);
        x[5] = addsd(x[5], x[6][0]);
        x[7] = pshufd(x[3], 0xee);
        x[3] = addsd(x[3], x[3][0]);
        x[5] = mulsd(x[5], x[6][0]);
        x[4] = addsd(x[4], x[5][0]);
        x[6] = pshufd(x[7], 0xee);
        x[4] = divsd(x[4], x[3][0]);
        x[1] = m128(e, ASIN_4BC0);
        x[5] = m128(e, ASIN_4BA0);
        x[0] = m128(e, ASIN_4BB0);
        x[7] = mulpd(x[7], x[7]);
        x[3] = movlpd(x[3], x[6][0]);
        x[2] = mulpd(x[2], x[7]);
        x[6] = mulpd(x[6], x[7]);
        eax &= 0x8000;
        x[1] = mulsd(x[1], x[7][0]);
        x[7] = mulpd(x[7], x[7]);
        x[5] = addpd(x[5], x[2]);
        x[2] = x[6];
        x[6] = mulsd(x[6], x[6][0]);
        x[7] = mulpd(x[7], x[0]);
        x[0] = m128(e, ASIN_4B40);
        x[2] = mulsd(x[2], x[6][0]);
        x[7] = addpd(x[7], x[5]);
        x[5] = pshufd(x[1], 0xee);
        x[6] = mulsd(x[6], x[2][0]);
        x[7] = mulpd(x[7], x[2]);
        x[1] = addsd(x[1], x[5][0]);
        x[5] = xorpd(x[5], x[5]);
        x[2] = pshufd(x[7], 0xee);
        x[1] = mulsd(x[1], x[6][0]);
        x[6] = pshufd(x[0], 0xee);
        x[7] = addsd(x[7], x[2][0]);
        x[2] = movlpd(x[2], x[3][0]);
        x[5] = pinsrw(x[5], eax, 3);
        x[3] = subsd(x[3], x[6][0]);
        x[0] = addsd(x[0], x[1][0]);
        x[6] = addsd(x[6], x[3][0]);
        x[7] = addsd(x[7], x[4][0]);
        x[2] = subsd(x[2], x[6][0]);
        x[0] = subsd(x[0], x[7][0]);
        x[0] = subsd(x[0], x[2][0]);
        x[0] = subsd(x[0], x[3][0]);
        x[0] = orpd(x[0], x[5]);
        return x87_load64(x[0][0]);
    }
    // 00ed7b58
    eax = eax.wrapping_add(0x3_fefe);
    if eax < 0x3_ff00 {
        // 00ed7c5f: a tiny argument.
        x[0] = movlpd(x[0], m(e, argument));
        x[6] = xorpd(x[6], x[6]);
        x[7] = movlpd(x[7], x[0][0]);
        edx = pextrw(x[0], 3);
        edx &= 0x7ff0;
        edx = edx.wrapping_sub(0x10);
        if edx >= 0x7fe0 {
            // A zero or denormal: ORPD with 0 + x; MULSD XMM7, XMM0 raises underflow.
            x[6] = addsd(x[6], x[0][0]);
            x[0] = orpd(x[0], x[6]);
            x[7] = mulsd(x[7], x[0][0]);
        }
        return x87_load64(x[0][0]);
    }
    ecx = x[0][0] as u32;
    x[0] = psrlq(x[0], 0x20);
    edx = x[0][0] as u32;
    edx &= 0x7fff_ffff;
    eax = 0x3ff0_0000u32.wrapping_sub(edx);
    eax |= ecx;
    if eax == 0 {
        // 00ed7c12: |x| = 1: pi/2 with the argument's sign.
        x[1] = movlpd(x[1], m(e, ASIN_4BD0));
        x[2] = movlpd(x[2], m(e, ASIN_4B40));
        x[0] = movlpd(x[0], m(e, ASIN_4B40 + 8));
        x[0] = addsd(x[0], x[2][0]);
        x[1] = andnpd(x[1], x[7]);
        x[0] = orpd(x[0], x[1]);
        return x87_load64(x[0][0]);
    }
    // 00ed7b8d: MOVLPD XMM2, [ESP+4]; SUB EDX, 1; SBB ECX, 0x7ff00000: above infinity is a NaN.
    x[2] = movlpd(x[2], m(e, argument));
    let low = x[2][0] as u32;
    let high = (x[2][0] >> 32) as u32 & 0x7fff_ffff;
    let borrow = u32::from(low == 0);
    let nan = (high.wrapping_sub(0x7ff0_0000).wrapping_sub(borrow) as i32) >= 0;
    let code = if nan {
        // 00ed7c47: MOVLPD XMM0, [ESP+4]; ADDSD with a zeroed XMM6.
        x[0] = movlpd(x[0], m(e, argument));
        x[6] = xorpd(x[6], x[6]);
        x[0] = addsd(x[0], x[6][0]);
        0x3f1
    } else {
        x[1] = xorpd(x[1], x[1]);
        x[0] = xorpd(x[0], x[0]);
        x[1] = pinsrw(x[1], 0x7ff0, 3);
        x[0] = mulsd(x[0], x[1][0]);
        0x3d
    };
    sse2_error_one(e, argument, x[0][0], code)
}

/// `exp`'s SSE2 constants (`010fcXXX`, `010fdXXX`): the pairs `010fcee0` (the scale factor),
/// `010fcec0` (the rounding shifter), `010fcef0` and `010fcf00` (the reduction's two parts),
/// `010fcf10`, `010fcf20` (the polynomial), `010fcea0` (the mask of the exponent part),
/// `010fceb0` (its bias), `010fce90` (the exponent mask `PANDN` clears); the doubles
/// `010fd330` (added to a tiny argument), `010fd350` and `010fd358` (the results of +-infinity),
/// `010fd360` and `010fd368` (squared for an overflow and an underflow); and the table of pairs
/// `010fcf30` (64 rows).
const EXP_CEE0: u32 = 0x010f_cee0;
const EXP_CEC0: u32 = 0x010f_cec0;
const EXP_CEF0: u32 = 0x010f_cef0;
const EXP_CF00: u32 = 0x010f_cf00;
const EXP_CF10: u32 = 0x010f_cf10;
const EXP_CF20: u32 = 0x010f_cf20;
const EXP_CEA0: u32 = 0x010f_cea0;
const EXP_CEB0: u32 = 0x010f_ceb0;
const EXP_CE90: u32 = 0x010f_ce90;
const EXP_D330: u32 = 0x010f_d330;
const EXP_D350: u32 = 0x010f_d350;
const EXP_D358: u32 = 0x010f_d358;
const EXP_D360: u32 = 0x010f_d360;
const EXP_D368: u32 = 0x010f_d368;
const EXP_TABLE: u32 = 0x010f_cf30;

// Typed from 00edbd6e
/// `exp`'s SSE2 core (no label), `XMM0` the argument (registered with the double above the return
/// address). Every instruction is the exe's, in its order. For a magnitude between the top
/// words `0x3c90` and `0x408f`: `x * 010fcee0` rounded by the shifter `010fcec0` gives the
/// integer `k`, the reduced argument is `x - k * 010fcef0 - k * 010fcf00`, its polynomial
/// (`010fcf10`, `010fcf20`) is added to the row `k & 0x3f` of `010fcf30`, and the row's high part
/// with the exponent `k >> 6` (masked by `010fcea0`, biased by `010fceb0`, shifted to the exponent
/// field) scales it. A scale beyond `0x37e` either way runs the last steps on the x87 at 64-bit
/// precision (the caller's rounding: `FSTCW`, `OR 0x300`) with the exponent split in two, the
/// product stored as a double; an infinite or zero result there is error 0xe (overflow) or 0xf
/// (underflow). Below `0x3c90` the result is `1 + x` (`010fd330`); from the top word `0x4090`:
/// overflow (`010fd360` squared, 0xe) for a positive argument, underflow (`010fd368` squared,
/// 0xf) for a negative one, +infinity `010fd350` and 0 `010fd358` for the infinities, and a NaN
/// as it is with 0x3ea. Errors go to `___libm_error_support` with the argument's slot twice and
/// a result slot holding `XMM0`'s low lane, which is then the result. (The bytes at
/// `00edbf08`..`00edbf26`, after an unconditional jump, are never jumped to.)
pub fn fn_00edbd6e(e: &mut Engine, x: f64) -> f64 {
    e.with_stack(8, |e, slot| {
        e.mem.set_u64(slot.addr(), x.to_bits());
        exp_sse2(e, slot.addr(), movq(x.to_bits()))
    })
}

#[allow(clippy::cast_possible_truncation)]
fn exp_sse2(e: &mut Engine, argument: u32, xmm0: Xmm) -> f64 {
    let mut x: [Xmm; 8] = [[0; 2]; 8];
    x[0] = xmm0;
    // 00edbd6e
    x[0] = unpcklpd(x[0], x[0]);
    x[1] = m128(e, EXP_CEE0);
    x[6] = m128(e, EXP_CEC0);
    x[2] = m128(e, EXP_CEF0);
    x[3] = m128(e, EXP_CF00);
    let mut eax = pextrw(x[0], 3) & 0x7fff;
    let mut edx = 0x408fu32.wrapping_sub(eax);
    eax = eax.wrapping_sub(0x3c90);
    edx |= eax;
    if edx >= 0x8000_0000 {
        return exp_sse2_special(e, &mut x, argument);
    }
    x[1] = mulpd(x[1], x[0]);
    x[1] = addpd(x[1], x[6]);
    x[7] = x[1];
    x[1] = subpd(x[1], x[6]);
    x[2] = mulpd(x[2], x[1]);
    x[4] = m128(e, EXP_CF10);
    x[3] = mulpd(x[3], x[1]);
    x[5] = m128(e, EXP_CF20);
    x[0] = subpd(x[0], x[2]);
    eax = x[7][0] as u32;
    let mut ecx = eax & 0x3f;
    ecx <<= 4;
    eax = ((eax as i32) >> 6) as u32;
    edx = eax;
    x[0] = subpd(x[0], x[3]);
    x[2] = m128(e, EXP_TABLE.wrapping_add(ecx));
    x[4] = mulpd(x[4], x[0]);
    x[1] = x[0];
    x[0] = mulpd(x[0], x[0]);
    x[5] = addpd(x[5], x[4]);
    x[0] = mulsd(x[0], x[0][0]);
    x[1] = addsd(x[1], x[2][0]);
    x[2] = unpckhpd(x[2], x[2]);
    x[6] = m128(e, EXP_CEA0);
    x[7] = andpd(x[7], x[6]);
    x[6] = m128(e, EXP_CEB0);
    x[7] = paddq(x[7], x[6]);
    x[7] = psllq(x[7], 0x2e);
    x[0] = mulpd(x[0], x[5]);
    x[1] = addsd(x[1], x[0][0]);
    x[2] = orpd(x[2], x[7]);
    x[0] = unpckhpd(x[0], x[0]);
    x[0] = addsd(x[0], x[1][0]);
    edx = edx.wrapping_add(0x37e);
    if edx <= 0x77c {
        x[0] = mulsd(x[0], x[2][0]);
        x[0] = addsd(x[0], x[2][0]);
        return x87_load64(x[0][0]);
    }
    // 00edbe73: FSTCW; OR DX, 0x300; FLDCW: 64-bit precision, the caller's rounding.
    let saved = x87_control_word(e);
    set_x87_control_word(e, saved | 0x300);
    edx = eax;
    eax = ((eax as i32) >> 1) as u32;
    edx = edx.wrapping_sub(eax);
    x[6] = m128(e, EXP_CE90);
    x[6] = andnpd(x[6], x[2]);
    eax = eax.wrapping_add(0x3ff);
    x[3] = movd(eax);
    x[3] = psllq(x[3], 0x34);
    x[6] = orpd(x[6], x[3]);
    edx = edx.wrapping_add(0x3ff);
    x[4] = movd(edx);
    x[4] = psllq(x[4], 0x34);
    // FLD x0; FLD x6; FMUL ST(1), ST0; FADDP; FLD x4; FMULP; FSTP double.
    let a = X87Ext::load64(f64::from_bits(x[0][0]));
    let b = X87Ext::load64(f64::from_bits(x[6][0]));
    let product = x87_fmul(a, b);
    let sum = x87_fadd(product, b);
    let c = X87Ext::load64(f64::from_bits(x[4][0]));
    let scaled = x87_fmul(sum, c).store64();
    x[0] = movlpd(x[0], scaled.to_bits());
    set_x87_control_word(e, saved);
    let top = pextrw(x[0], 3) & 0x7ff0;
    let code = if top >= 0x7ff0 {
        0xe
    } else if top == 0 {
        0xf
    } else {
        return x87_load64(x[0][0]);
    };
    sse2_error_one(e, argument, x[0][0], code)
}

/// `exp`'s SSE2 core outside the table range (`00edbfde`).
fn exp_sse2_special(e: &mut Engine, x: &mut [Xmm; 8], argument: u32) -> f64 {
    let m = |e: &Engine, a: u32| e.mem.u64(a);
    let high = e.mem.u32(argument + 4);
    let low = e.mem.u32(argument);
    let magnitude = high & 0x7fff_ffff;
    if magnitude < 0x4090_0000 {
        // A tiny argument: 1 + x.
        x[0] = movlpd(x[0], m(e, argument));
        x[0] = addsd(x[0], m(e, EXP_D330));
        return x87_load64(x[0][0]);
    }
    // 00edbf73
    let code = if magnitude < 0x7ff0_0000 {
        if high < 0x8000_0000 {
            x[0] = movlpd(x[0], m(e, EXP_D360));
            x[0] = mulsd(x[0], x[0][0]);
            0xe
        } else {
            x[0] = movlpd(x[0], m(e, EXP_D368));
            x[0] = mulsd(x[0], x[0][0]);
            0xf
        }
    } else if magnitude > 0x7ff0_0000 || low != 0 {
        // 00edbfd4: a NaN, XMM0 as it is.
        0x3ea
    } else if high == 0x7ff0_0000 {
        return x87_load64(m(e, EXP_D350));
    } else {
        return x87_load64(m(e, EXP_D358));
    };
    sse2_error_one(e, argument, x[0][0], code)
}

/// `log`'s constants and tables (`010fc580` .. `010fc650`, `010fc660`, `010fca70`) and its error
/// codes, by the roles [`LogTables`] names.
const LOG_TABLES: LogTables = LogTables {
    fraction_mask: 0x010f_c580,
    exponent_bits: 0x010f_c5e0,
    index_addend: 0x010f_c590,
    high_mask: 0x010f_c5a0,
    high_subtrahend: None,
    exponent_factor: 0x010f_c5b0,
    exact_masks: 0x010f_c5c0,
    zero: 0x010f_c5f0,
    denormal_scale: 0x010f_c600,
    infinity: 0x010f_c618,
    minus_infinity: 0x010f_c610,
    polynomial: [0x010f_c630, 0x010f_c640, 0x010f_c650],
    last_pair: None,
    reciprocals: 0x010f_c660,
    logarithms: 0x010f_ca70,
    codes: [0x3e8, 2, 3],
};

// Typed from 00edbafe
/// `log`'s SSE2 core (no label), `XMM0` the argument (registered with the double above the return
/// address): the fraction with the exponent of 1 (`010fc580`, `010fc5e0`) rounded (`010fc590`) to a
/// table index; the reciprocal (`010fc660`) reduces it, the logarithm (`010fca70`) and the exponent
/// times `010fc5b0` are added, the polynomial (`010fc630`..`010fc650`) on the reduced value. A
/// denormal is scaled by `010fc600` and runs again with the exponent less 52; a zero gives
/// `010fc610` with error 2, +infinity `010fc618`, a NaN error 0x3e8, a negative number or
/// -infinity `0 / 0` with error 3, each error through `___libm_error_support`.
pub fn fn_00edbafe(e: &mut Engine, x: f64) -> f64 {
    e.with_stack(8, |e, slot| {
        e.mem.set_u64(slot.addr(), x.to_bits());
        logarithm_sse2(e, slot.addr(), movq(x.to_bits()), &LOG_TABLES)
    })
}

// Typed from 00edd17e
/// `log10`'s SSE2 core (no label): `log`'s ([`fn_00edbafe`]) on its own constants (`010fd380` ..
/// `010fd470`) and tables (`010fd890`, `010fd480`), the high part less `010fd390` instead of the
/// exponent bits, a fourth polynomial pair (`010fd470`), and the error codes 0x3e9, 8 and 9.
pub fn fn_00edd17e(e: &mut Engine, x: f64) -> f64 {
    e.with_stack(8, |e, slot| {
        e.mem.set_u64(slot.addr(), x.to_bits());
        logarithm_sse2(e, slot.addr(), movq(x.to_bits()), &LOG10_TABLES)
    })
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_773e, fn_00ed773e(f64) -> f64),
        entry!(0x00ed_8790, fn_00ed8790(f64, f64) -> f64),
        entry!(0x00ed_87a9, fn_00ed87a9(f64, f64) -> f64),
        entry!(0x00ed_9b1e, fn_00ed9b1e(f64) -> f64),
        entry!(0x00ed_bafe, fn_00edbafe(f64) -> f64),
        entry!(0x00ed_bd6e, fn_00edbd6e(f64) -> f64),
        entry!(0x00ed_d17e, fn_00edd17e(f64) -> f64),
    ]
}
