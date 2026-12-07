//! The C runtime's sine, cosine and tangent (batch core-013): the register-argument entries
//! `_CIcos`, `_CIsin` and `_CItan`, the stack-argument entries `cos`, `sin` and `tan`, their x87
//! bodies with the stack loaders the stack entries fall into, their SSE2 bodies (for `ST0` and for
//! the stack) and the SSE2 cores those reach.
//!
//! **Dispatch.** Each entry tests `__use_sse2_mathfcns`, `MXCSR` and the x87 control word
//! ([`super::math::sse2_math_available`]) and jumps to its SSE2 body, or runs its x87 path. Every
//! `CALL` of the exe is a `typed_call!`, and so is every jump between these functions (an entry
//! into its SSE2 body or its stack loader, an SSE2 core into the stack loader: [`loader`]), as the
//! translation calls them by address; a jump reuses the jumper's return, so the callee's `ST0` is
//! the jumper's. The fall-throughs (a stack SSE2 body into its core, a loader into its x87 body)
//! are Rust calls of a helper here, as the translation makes them plain calls.
//!
//! **x87.** `FSIN`, `FCOS`, `FPTAN` and `FPREM1` run through [`engine_core::x87`]'s exact helpers;
//! the result is `ST0` as `FSTP qword` would round it under the control word of that moment, read
//! without the store's precision flag ([`X87Ext::unstored64`]): the exe hands `ST0` to
//! `__math_exit` unstored, and that exit tests the flag. The instructions' C2 (operand out of
//! range, `|x| >= 2^63`) is decided from the operand ([`out_of_range`]). The exits are the
//! family's `__math_exit` and `__startOneArgErrorHandling`.
//!
//! **SSE2.** The double-precision instructions are written out with their rules ([`sd_op`]): a NaN
//! in the destination wins, quieted, else one in the source, quieted; an invalid operation on
//! numbers gives the default NaN; numbers round to nearest with denormals kept (the game's `MXCSR`,
//! 0x1f80), which is `f64` arithmetic on every thread. A register lane no later instruction reads
//! into the result is left out. The constants and tables are read from the exe's `.rdata` in guest
//! memory.
//!
//! **Floats.** Every thread runs these ([`super::CRT`]'s `Threads::Both`): the x87 helpers round as
//! the running control word says, and the SSE2 lanes are plain doubles whatever it says.

use super::math::{self, EaxSt0};
use super::{low_half, low_word, unsigned, words, FAMILY};
use engine_core::typed::leaf;
use engine_core::units::crt::{set_x87_control_word, x87_control_word};
use engine_core::x87::{
    fistp, x87_fcos, x87_fprem1, x87_fptan, x87_fsin, x87_load64, X87Ext, X87_STATUS_C2,
};
use engine_core::{entry, typed_call, AbiFn, Engine};

/// The control word the x87 bodies load when the caller's is not `0x027f` (`010f2a98`) and the
/// extended modulus `FPREM1` reduces an out-of-range argument by (`010f2a9a`).
const BODY_CONTROL_WORD: u32 = 0x010f_2a98;
const REDUCTION_MODULUS: u32 = 0x010f_2a9a;
/// The extended indefinite NaN an infinite argument gives (`011c1d00`).
const INDEFINITE_NAN: u32 = 0x011c_1d00;
/// The names the bodies report (`"cos"`, `"sin"`, `"tan"`).
const COS_NAME: u32 = 0x011c_1950;
const SIN_NAME: u32 = 0x011c_1960;
const TAN_NAME: u32 = 0x011c_1980;
/// The math-error switch (`0126fd90`): nonzero returns results without the exits.
const MATH_ERROR_SWITCH: u32 = 0x0126_fd90;
/// The control word every x87 path compares with (`CMP word ptr [ESP], 0x27f`).
const PLAIN_CONTROL_WORD: u16 = 0x027f;
/// The quiet bit of a double NaN and the default NaN of an invalid SSE2 operation.
const QUIET: u64 = 1 << 51;
const DEFAULT_NAN: u64 = 0xfff8_0000_0000_0000;
/// The sign bit of a double.
const SIGN: u64 = 1 << 63;

/// Which instruction an x87 body runs, with the operation code and name its exits report.
#[derive(Clone, Copy)]
enum Trig {
    Cos,
    Sin,
    Tan,
}

impl Trig {
    /// `MOV EDX, ..`: the operation code of the exits.
    fn operation(self) -> u32 {
        match self {
            Trig::Cos => 0x12,
            Trig::Sin => 0x1e,
            Trig::Tan => 0x20,
        }
    }

    /// `LEA ECX, [..]`: the name.
    fn name(self) -> u32 {
        match self {
            Trig::Cos => COS_NAME,
            Trig::Sin => SIN_NAME,
            Trig::Tan => TAN_NAME,
        }
    }

    /// `FCOS`, `FSIN`, or `FPTAN` then `FSTP ST0` (the pushed 1.0 popped, the tangent left).
    fn run(self, x: X87Ext) -> X87Ext {
        match self {
            Trig::Cos => x87_fcos(x),
            Trig::Sin => x87_fsin(x),
            Trig::Tan => x87_fptan(x),
        }
    }
}

/// C2 after `FSIN`/`FCOS`/`FPTAN` on a finite operand: set when it is out of range (`|x| >= 2^63`,
/// a biased exponent of `0x403e` or more), when the instruction leaves `ST0` as it was.
#[inline(always)]
fn out_of_range(x: X87Ext) -> bool {
    x.sign_exponent() & 0x7fff >= 0x403e
}

/// Whether a double's exponent is all ones: the `ZF` that `00ed2808`'s and `__fload_withFB`'s
/// `CMP EAX, 0x7ff00000` leave.
#[inline(always)]
fn exponent_all_ones(high: u32) -> bool {
    high & 0x7ff0_0000 == 0x7ff0_0000
}

// ---- The entries ------------------------------------------------------------------------------

/// The register entries' x87 path (`SUB ESP, 0xc; FST double ptr [ESP]; CALL 00ed2808; CALL
/// <body>`): `ST0` stored as a double (a signalling NaN quiet), its exponent from `00ed2808`, and
/// the body with `ST0` and the stored double.
fn register_x87(e: &mut Engine, trig: Trig, st0: f64) -> f64 {
    let stored = x87_load64(st0.to_bits());
    let (low, high) = words(stored.to_bits());
    let eax = typed_call!(
        leaf::FAMILY,
        0x00ed_2808,
        leaf::double_exponent(e, low, high)
    );
    let zf = exponent_all_ones(high);
    match trig {
        Trig::Cos => typed_call!(FAMILY, 0x00ec_9fc8, cos_x87(e, zf, eax, st0, low, high)),
        Trig::Sin => typed_call!(FAMILY, 0x00ec_a0f8, sin_x87(e, zf, eax, st0, low, high)),
        Trig::Tan => typed_call!(FAMILY, 0x00ec_a628, tan_x87(e, zf, eax, st0, low, high)),
    }
}

/// The register entries' SSE2 bodies (`FSTP double ptr [ESP]; MOVQ XMM0, qword ptr [ESP]; CALL
/// <core>`): `ST0` stored as a double (a signalling NaN quiet), which is both `XMM0` and the
/// double at the core's `[ESP + 4]`; the core's `ST0` comes back.
fn register_sse2(e: &mut Engine, trig: Trig, st0: f64) -> f64 {
    let stored = x87_load64(st0.to_bits());
    match trig {
        Trig::Cos => typed_call!(FAMILY, 0x00ed_979e, cos_sse2_core(e, stored)),
        Trig::Sin => typed_call!(FAMILY, 0x00ed_994e, sin_sse2_core(e, stored)),
        Trig::Tan => typed_call!(FAMILY, 0x00ed_b89e, tan_sse2_core(e, stored)),
    }
}

/// A register entry: a jump into its SSE2 body (`00ed9780`, `00ed9930`, `00edb880`) with `ST0`
/// when [`math::sse2_math_available`], else the x87 path.
fn register_entry(e: &mut Engine, trig: Trig, st0: f64) -> f64 {
    if !math::sse2_math_available(e) {
        return register_x87(e, trig, st0);
    }
    match trig {
        Trig::Cos => typed_call!(FAMILY, 0x00ed_9780, ci_cos_sse2(e, st0)),
        Trig::Sin => typed_call!(FAMILY, 0x00ed_9930, ci_sin_sse2(e, st0)),
        Trig::Tan => typed_call!(FAMILY, 0x00ed_b880, ci_tan_sse2(e, st0)),
    }
}

/// A stack entry: a jump into its stack SSE2 body (`00ed9798`, `00ed9948`, `00edb898`), with the
/// double the entry has at `[ESP + 4]`, when [`math::sse2_math_available`], else into the stack
/// loader.
fn stack_entry(e: &mut Engine, trig: Trig, x: f64) -> f64 {
    if !math::sse2_math_available(e) {
        return loader(e, trig, x);
    }
    match trig {
        Trig::Cos => typed_call!(FAMILY, 0x00ed_9798, cos_sse2(e, x)),
        Trig::Sin => typed_call!(FAMILY, 0x00ed_9948, sin_sse2(e, x)),
        Trig::Tan => typed_call!(FAMILY, 0x00ed_b898, tan_sse2(e, x)),
    }
}

// Typed from 00ec9f70
/// `_CIcos`, `ST0` in and out: the SSE2 body `00ed9780` with the SSE2 routines available, else
/// `ST0` stored, `00ed2808` on it and the x87 body `00ec9fc8`.
pub fn ci_cos(e: &mut Engine, st0: f64) -> f64 {
    register_entry(e, Trig::Cos, st0)
}

// Typed from 00eca0a0
/// `_CIsin`, `ST0` in and out: as [`ci_cos`] with the SSE2 body `00ed9930` and the x87 body
/// `00eca0f8`.
pub fn ci_sin(e: &mut Engine, st0: f64) -> f64 {
    register_entry(e, Trig::Sin, st0)
}

// Typed from 00eca5d0
/// `_CItan`, `ST0` in and out: as [`ci_cos`] with the SSE2 body `00edb880` and the x87 body
/// `00eca628`.
pub fn ci_tan(e: &mut Engine, st0: f64) -> f64 {
    register_entry(e, Trig::Tan, st0)
}

// Typed from 00ec9f30
/// `cos`, cdecl, the double on the stack, `ST0` out: the SSE2 body `00ed9798` with the SSE2
/// routines available, else the stack loader `00ec9fbf`.
pub fn cos(e: &mut Engine, x: f64) -> f64 {
    stack_entry(e, Trig::Cos, x)
}

// Typed from 00eca060
/// `sin`, cdecl, the double on the stack, `ST0` out: as [`cos`] with `00ed9948` and `00eca0ef`.
pub fn sin(e: &mut Engine, x: f64) -> f64 {
    stack_entry(e, Trig::Sin, x)
}

// Typed from 00eca590
/// `tan`, cdecl, the double on the stack, `ST0` out: as [`cos`] with `00edb898` and `00eca61f`.
pub fn tan(e: &mut Engine, x: f64) -> f64 {
    stack_entry(e, Trig::Tan, x)
}

// ---- The x87 paths ----------------------------------------------------------------------------

/// The stack loaders (`LEA EDX, [ESP + 4]; CALL 00ed27c5`, then the body that follows):
/// `__fload_withFB` loads the stack double into `ST0` and answers its exponent bits in `EAX`, and
/// the body runs on it with the stack double as it is.
fn stack_x87(e: &mut Engine, trig: Trig, x: f64) -> f64 {
    let bits = x.to_bits();
    let (low, high) = words(bits);
    let loaded: EaxSt0 = e.with_stack(8, |e, slot| {
        e.mem.set_u64(slot.addr(), bits);
        typed_call!(FAMILY, 0x00ed_27c5, math::fload_with_fb(e, 0u32, slot))
    });
    x87_body(
        e,
        trig,
        exponent_all_ones(high),
        loaded.eax,
        loaded.st0,
        low,
        high,
    )
}

/// A jump into a trig function's stack loader (`00ec9fbf`, `00eca0ef`, `00eca61f`), with the double
/// the jumper has at `[ESP + 4]`, which the loader reads as its own argument; its `ST0` is the
/// jumper's.
fn loader(e: &mut Engine, trig: Trig, x: f64) -> f64 {
    match trig {
        Trig::Cos => typed_call!(FAMILY, 0x00ec_9fbf, cos_x87_stack(e, x)),
        Trig::Sin => typed_call!(FAMILY, 0x00ec_a0ef, sin_x87_stack(e, x)),
        Trig::Tan => typed_call!(FAMILY, 0x00ec_a61f, tan_x87_stack(e, x)),
    }
}

// Typed from 00ec9fbf
/// `cos`'s stack loader (the SSE2 core `00ed979e` jumps here too for an argument it does not
/// take), the double on the stack: `__fload_withFB`, then the x87 body `00ec9fc8` it falls into.
pub fn cos_x87_stack(e: &mut Engine, x: f64) -> f64 {
    stack_x87(e, Trig::Cos, x)
}

// Typed from 00eca0ef
/// `sin`'s stack loader (also reached from the SSE2 core `00ed994e`): as [`cos_x87_stack`] with
/// the body `00eca0f8`.
pub fn sin_x87_stack(e: &mut Engine, x: f64) -> f64 {
    stack_x87(e, Trig::Sin, x)
}

// Typed from 00eca61f
/// `tan`'s stack loader (also reached from the SSE2 core `00edb89e`): as [`cos_x87_stack`] with
/// the body `00eca628`.
pub fn tan_x87_stack(e: &mut Engine, x: f64) -> f64 {
    stack_x87(e, Trig::Tan, x)
}

/// `00ed281e`, the exit with the error switch set: the saved control word loaded back unless it
/// is `0x027f`.
#[inline(always)]
fn restore_control_word(e: &mut Engine, saved: u16) {
    if saved != PLAIN_CONTROL_WORD {
        set_x87_control_word(e, saved);
    }
}

/// The 10 bytes of an extended constant (`FLD tbyte ptr [..]`).
fn read_extended(e: &Engine, address: u32) -> X87Ext {
    let mut bytes = [0u8; 10];
    e.mem.read(address, &mut bytes);
    X87Ext(bytes)
}

/// The x87 bodies (`PUSH EDX; FSTCW word ptr [ESP]; JE ..`), see [`cos_x87`].
fn x87_body(e: &mut Engine, trig: Trig, zf: bool, eax: u32, st0: f64, low: u32, high: u32) -> f64 {
    let saved = x87_control_word(e);
    if !zf {
        if saved != PLAIN_CONTROL_WORD {
            let word = e.mem.u16(BODY_CONTROL_WORD);
            set_x87_control_word(e, word);
        }
        let x = X87Ext::load64(st0);
        // The instruction; FSTSW AX; SAHF; JP: C2. Out of range: FLD tbyte [010f2a9a]; FXCH;
        // FPREM1 until C2 is clear; FSTP ST1; the instruction again, with no C2 test after it.
        let result = if out_of_range(x) {
            let modulus = read_extended(e, REDUCTION_MODULUS);
            let mut partial = x;
            loop {
                let (remainder, status) = x87_fprem1(partial, modulus);
                partial = remainder;
                if status & X87_STATUS_C2 == 0 {
                    break;
                }
            }
            trig.run(partial)
        } else {
            trig.run(x)
        };
        let st0 = result.unstored64();
        if e.global::<u32>(MATH_ERROR_SWITCH) != 0 {
            restore_control_word(e, saved);
            return st0;
        }
        // MOV EDX, op; LEA ECX, [name]; JMP 00ed282b.
        let (operation, name) = (trig.operation(), trig.name());
        return typed_call!(
            FAMILY,
            0x00ed_282b,
            math::math_exit(e, operation, name, st0, u32::from(saved), 0u32, low, high)
        );
    }
    // An infinity or NaN, `EAX` the high word: a fraction in it or a low word is a NaN.
    let (error, st0) = if eax & 0xf_ffff != 0 || low != 0 {
        let nan: EaxSt0 = typed_call!(FAMILY, 0x00ed_27ac, math::nan_error_type(e, eax, st0));
        (nan.eax, nan.st0)
    } else {
        // FSTP ST0; FLD tbyte [011c1d00]; MOV EAX, 1.
        (1, math::extended_special(e, INDEFINITE_NAN))
    };
    if e.global::<u32>(MATH_ERROR_SWITCH) != 0 {
        restore_control_word(e, saved);
        return st0;
    }
    // MOV EDX, op; LEA ECX, [name]; CALL 00ed2737; POP EDX; RET.
    let (operation, name) = (trig.operation(), trig.name());
    typed_call!(
        FAMILY,
        0x00ed_2737,
        math::start_one_arg_error_handling(
            e,
            error,
            name,
            operation,
            st0,
            u32::from(saved),
            0u32,
            low,
            high
        )
    )
}

// Typed from 00ec9fc8
/// The x87 body of `cos`: `ZF` (the stored double's exponent all ones), `EAX` (its exponent bits,
/// or its high word when they are all ones), `ST0` and the double on the stack in, `ST0` out. The
/// caller's control word is saved. A finite argument: unless the word is `0x027f` the word at
/// `010f2a98` is loaded; `FCOS`, and on an operand out of range `FPREM1` against the modulus at
/// `010f2a9a` until C2 clears and `FCOS` on the remainder. With the error switch set the saved
/// word goes back (unless `0x027f`) and the cosine is returned, otherwise `__math_exit` with
/// operation 0x12 and `"cos"`. An infinity is the indefinite NaN with error type 1, a NaN takes its
/// type and `ST0` from `00ed27ac`; with the switch set the word goes back and that is returned,
/// otherwise `__startOneArgErrorHandling` reports it.
pub fn cos_x87(e: &mut Engine, zf: bool, eax: u32, st0: f64, low: u32, high: u32) -> f64 {
    x87_body(e, Trig::Cos, zf, eax, st0, low, high)
}

// Typed from 00eca0f8
/// The x87 body of `sin`: as [`cos_x87`] with `FSIN`, operation 0x1e and `"sin"`.
pub fn sin_x87(e: &mut Engine, zf: bool, eax: u32, st0: f64, low: u32, high: u32) -> f64 {
    x87_body(e, Trig::Sin, zf, eax, st0, low, high)
}

// Typed from 00eca628
/// The x87 body of `tan`: as [`cos_x87`] with `FPTAN` and `FSTP ST0`, operation 0x20 and `"tan"`.
pub fn tan_x87(e: &mut Engine, zf: bool, eax: u32, st0: f64, low: u32, high: u32) -> f64 {
    x87_body(e, Trig::Tan, zf, eax, st0, low, high)
}

// ---- SSE2 double-precision instructions -------------------------------------------------------

/// An XMM register as two double lanes, low first.
type Pd = [f64; 2];

/// A NaN with its quiet bit set (sign and payload kept).
#[inline(always)]
fn quiet(v: f64) -> f64 {
    f64::from_bits(v.to_bits() | QUIET)
}

/// One lane of an SSE2 double arithmetic instruction (`dest op src`): a NaN in the destination
/// wins, quieted, else a NaN in the source, quieted; two numbers give the IEEE result, and the
/// default NaN for an invalid operation.
#[inline(always)]
fn sd_op(dest: f64, src: f64, op: fn(f64, f64) -> f64) -> f64 {
    if dest.is_nan() {
        return quiet(dest);
    }
    if src.is_nan() {
        return quiet(src);
    }
    let result = op(dest, src);
    if result.is_nan() {
        f64::from_bits(DEFAULT_NAN)
    } else {
        result
    }
}

/// `ADDSD`, `SUBSD`, `MULSD`, `DIVSD` (the low lane).
#[inline(always)]
fn addsd(dest: f64, src: f64) -> f64 {
    sd_op(dest, src, |a, b| a + b)
}
#[inline(always)]
fn subsd(dest: f64, src: f64) -> f64 {
    sd_op(dest, src, |a, b| a - b)
}
#[inline(always)]
fn mulsd(dest: f64, src: f64) -> f64 {
    sd_op(dest, src, |a, b| a * b)
}
#[inline(always)]
fn divsd(dest: f64, src: f64) -> f64 {
    sd_op(dest, src, |a, b| a / b)
}

/// `ADDPD`, `SUBPD`, `MULPD`: both lanes.
#[inline(always)]
fn addpd(dest: Pd, src: Pd) -> Pd {
    [addsd(dest[0], src[0]), addsd(dest[1], src[1])]
}
#[inline(always)]
fn subpd(dest: Pd, src: Pd) -> Pd {
    [subsd(dest[0], src[0]), subsd(dest[1], src[1])]
}
#[inline(always)]
fn mulpd(dest: Pd, src: Pd) -> Pd {
    [mulsd(dest[0], src[0]), mulsd(dest[1], src[1])]
}

/// `ANDPD` on one lane: the bit patterns ANDed.
#[inline(always)]
fn and_lane(dest: f64, src: f64) -> f64 {
    f64::from_bits(dest.to_bits() & src.to_bits())
}

/// `CVTSD2SI r32, xmm`: the low lane rounded to nearest-even (`MXCSR`'s mode), the integer
/// indefinite `0x80000000` for a NaN or a value out of range.
#[inline(always)]
fn cvtsd2si(v: f64) -> u32 {
    unsigned(fistp(v))
}

/// An `m64` operand: the double at `address`.
#[inline(always)]
fn m64(e: &Engine, address: u32) -> f64 {
    f64::from_bits(e.mem.u64(address))
}

/// An `m128` operand: the two doubles at `address`.
#[inline(always)]
fn m128(e: &Engine, address: u32) -> Pd {
    [m64(e, address), m64(e, address.wrapping_add(8))]
}

/// `MOVLPD qword ptr [ESP + 4], xmm; FLD double ptr [ESP + 4]`: the low lane as `ST0`.
#[inline(always)]
fn fld_result(v: f64) -> f64 {
    x87_load64(v.to_bits())
}

/// `PEXTRW EAX, XMM0, 3; AND AX, 0x7fff; SUB AX, bias`: the 16-bit difference the cores test.
#[inline(always)]
fn top_word_less(x: f64, bias: u16) -> u16 {
    (low_half(low_word(x.to_bits() >> 48)) & 0x7fff).wrapping_sub(bias)
}

/// A 16-bit word as signed (`JG` after a 16-bit `CMP`).
#[inline(always)]
fn signed_half(word: u16) -> i16 {
    i16::from_ne_bytes(word.to_ne_bytes())
}

// ---- The SSE2 bodies and cores -----------------------------------------------------------------

// Typed from 00ed9780
/// The SSE2 body `_CIcos` jumps to, `ST0` in and out: the core `00ed979e` on `ST0` stored as a
/// double.
pub fn ci_cos_sse2(e: &mut Engine, st0: f64) -> f64 {
    register_sse2(e, Trig::Cos, st0)
}

// Typed from 00ed9930
/// The SSE2 body `_CIsin` jumps to: the core `00ed994e`, as [`ci_cos_sse2`].
pub fn ci_sin_sse2(e: &mut Engine, st0: f64) -> f64 {
    register_sse2(e, Trig::Sin, st0)
}

// Typed from 00edb880
/// The SSE2 body `_CItan` jumps to: the core `00edb89e`, as [`ci_cos_sse2`].
pub fn ci_tan_sse2(e: &mut Engine, st0: f64) -> f64 {
    register_sse2(e, Trig::Tan, st0)
}

// Typed from 00ed9798
/// The SSE2 body `cos` jumps to, the double on the stack: `MOVLPD XMM0` of it and the core
/// `00ed979e` it falls into.
pub fn cos_sse2(e: &mut Engine, x: f64) -> f64 {
    cos_core(e, x)
}

// Typed from 00ed9948
/// The SSE2 body `sin` jumps to: `MOVLPD XMM0` of the stack double and the core `00ed994e`.
pub fn sin_sse2(e: &mut Engine, x: f64) -> f64 {
    sin_core(e, x)
}

// Typed from 00edb898
/// The SSE2 body `tan` jumps to: `MOVLPD XMM0` of the stack double and the core `00edb89e`.
pub fn tan_sse2(e: &mut Engine, x: f64) -> f64 {
    tan_core(e, x)
}

/// The constants of the sine and cosine cores' main path, by the instruction that reads them.
struct Kernel {
    /// `MOVLPD XMM1, [..]`, then `MULSD XMM1, XMM0`.
    scale: u32,
    /// `MOVLPD XMM2, [..]`, added and subtracted again.
    shifter: u32,
    /// `MOVLPD XMM3, [..]`, times the rounded multiple.
    step_high: u32,
    /// `MOVAPD XMM2, [..]`, times both lanes of the multiple.
    step_pair: u32,
    /// `MULSD XMM1, [..]`.
    step_low: u32,
    /// `MOVAPD XMM5, [..]` and `ADDPD XMM5, [..]`.
    poly5: u32,
    poly5_add: u32,
    /// `MOVAPD XMM6, [..]` and `ADDPD XMM6, [..]`.
    poly6: u32,
    poly6_add: u32,
    /// `ADD EDX, ..` before `AND EDX, 0x3f`.
    index_bias: u32,
    /// `LEA EAX, [..]`: the table of 64 entries of 0x20 bytes.
    table: u32,
}

const COS_KERNEL: Kernel = Kernel {
    scale: 0x010f_8db0,
    shifter: 0x010f_8db8,
    step_high: 0x010f_8dd0,
    step_pair: 0x010f_8dc0,
    step_low: 0x010f_8dd8,
    poly5: 0x010f_8da0,
    poly5_add: 0x010f_8d90,
    poly6: 0x010f_8d80,
    poly6_add: 0x010f_8d70,
    index_bias: 0x001c_7610,
    table: 0x010f_8570,
};

const SIN_KERNEL: Kernel = Kernel {
    scale: 0x010f_9660,
    shifter: 0x010f_9668,
    step_high: 0x010f_9680,
    step_pair: 0x010f_9670,
    step_low: 0x010f_9688,
    poly5: 0x010f_9650,
    poly5_add: 0x010f_9640,
    poly6: 0x010f_9630,
    poly6_add: 0x010f_9620,
    index_bias: 0x001c_7600,
    table: 0x010f_8e20,
};

/// The main path of the sine and cosine cores (`00ed97b5..00ed98f6` and `00ed9965..00ed9aa6`, the
/// same instructions on each core's [`Kernel`]): `XMM0`'s low lane in, the `ST0` it loads out. The
/// high lanes a `MOVLPD`/`MOVSD` keeps from before reach no result and are left out.
fn sincos_kernel(e: &Engine, x: f64, k: &Kernel) -> f64 {
    let mut x0 = x;
    let mut x1 = mulsd(m64(e, k.scale), x0);
    let x2_shifter = m64(e, k.shifter);
    let mut edx = cvtsd2si(x1);
    x1 = addsd(x1, x2_shifter);
    let mut x3 = m64(e, k.step_high);
    x1 = subsd(x1, x2_shifter);
    let mut x2: Pd = m128(e, k.step_pair);
    x3 = mulsd(x3, x1);
    let mut x1p: Pd = [x1, x1];
    edx = edx.wrapping_add(k.index_bias);
    let mut x4 = x0;
    edx &= 0x3f;
    let mut x5: Pd = m128(e, k.poly5);
    let entry = k.table.wrapping_add(edx << 5);
    x2 = mulpd(x2, x1p);
    x0 = subsd(x0, x3);
    x1p[0] = mulsd(x1p[0], m64(e, k.step_low));
    x4 = subsd(x4, x3);
    let mut x7 = m64(e, entry.wrapping_add(8));
    let mut x0p: Pd = [x0, x0];
    x3 = x4;
    x4 = subsd(x4, x2[0]);
    x5 = mulpd(x5, x0p);
    x0p = subpd(x0p, x2);
    let mut x6: Pd = m128(e, k.poly6);
    x7 = mulsd(x7, x4);
    x3 = subsd(x3, x4);
    x5 = mulpd(x5, x0p);
    x0p = mulpd(x0p, x0p);
    x3 = subsd(x3, x2[0]);
    x2 = m128(e, entry);
    x1p[0] = subsd(x1p[0], x3);
    x3 = m64(e, entry.wrapping_add(0x18));
    x2[0] = addsd(x2[0], x3);
    x7 = subsd(x7, x2[0]);
    x2[0] = mulsd(x2[0], x4);
    x6 = mulpd(x6, x0p);
    x3 = mulsd(x3, x4);
    x2 = mulpd(x2, x0p);
    x0p = mulpd(x0p, x0p);
    x5 = addpd(x5, m128(e, k.poly5_add));
    x4 = mulsd(x4, m64(e, entry));
    x6 = addpd(x6, m128(e, k.poly6_add));
    x5 = mulpd(x5, x0p);
    x0p[0] = x3;
    x3 = addsd(x3, m64(e, entry.wrapping_add(8)));
    x1p[0] = mulsd(x1p[0], x7);
    x7 = x4;
    x4 = addsd(x4, x3);
    x6 = addpd(x6, x5);
    let mut x5_low = m64(e, entry.wrapping_add(8));
    x5_low = subsd(x5_low, x3);
    x3 = subsd(x3, x4);
    x1p[0] = addsd(x1p[0], m64(e, entry.wrapping_add(0x10)));
    x6 = mulpd(x6, x2);
    x5_low = addsd(x5_low, x0p[0]);
    x3 = addsd(x3, x7);
    x1p[0] = addsd(x1p[0], x5_low);
    x1p[0] = addsd(x1p[0], x3);
    x1p[0] = addsd(x1p[0], x6[0]);
    x1p[0] = addsd(x1p[0], x6[1]);
    x4 = addsd(x4, x1p[0]);
    fld_result(x4)
}

/// `cos`'s tiny-argument constant (`010f8e00`) and `sin`'s factor for a zero or denormal argument
/// (`010f96a0`).
const COS_TINY: u32 = 0x010f_8e00;
const SIN_DENORMAL_FACTOR: u32 = 0x010f_96a0;

/// `00ed979e`'s body: see [`cos_sse2_core`].
fn cos_core(e: &mut Engine, x: f64) -> f64 {
    let ax = top_word_less(x, 0x3030);
    if ax <= 0x10c5 {
        return sincos_kernel(e, x, &COS_KERNEL);
    }
    if signed_half(ax) > 0x10c5 {
        return loader(e, Trig::Cos, x);
    }
    // PINSRW XMM0, EAX, 3 with the sign cleared; [010f8e00] - |x|.
    let magnitude = f64::from_bits(x.to_bits() & !SIGN);
    fld_result(subsd(m64(e, COS_TINY), magnitude))
}

/// `00ed994e`'s body: see [`sin_sse2_core`].
fn sin_core(e: &mut Engine, x: f64) -> f64 {
    let ax = top_word_less(x, 0x3030);
    if ax <= 0x10c5 {
        return sincos_kernel(e, x, &SIN_KERNEL);
    }
    if signed_half(ax) > 0x10c5 {
        return loader(e, Trig::Sin, x);
    }
    // SHR AX, 4; CMP AX, 0xcfd: an exponent of zero.
    if ax >> 4 == 0xcfd {
        return fld_result(mulsd(x, m64(e, SIN_DENORMAL_FACTOR)));
    }
    // ([010f9690] * x - x) * [010f9698] into XMM3, its flags only: the result is x.
    fld_result(x)
}

// Typed from 00ed979e
/// The SSE2 cosine, `XMM0` (the double the callers also have at `[ESP + 4]`) in, `ST0` out. Its
/// top word without the sign, less `0x3030`: up to `0x10c5` the main path ([`sincos_kernel`] on the
/// cosine constants); above it as a signed number (an exponent above `0x40f`, the infinities and
/// NaNs) a jump to `cos`'s stack loader `00ec9fbf`; below `0x3030` (tiny, denormal or zero)
/// `[010f8e00] - |x|`.
pub fn cos_sse2_core(e: &mut Engine, x: f64) -> f64 {
    cos_core(e, x)
}

// Typed from 00ed994e
/// The SSE2 sine, `XMM0` in, `ST0` out: sorted as [`cos_sse2_core`] (the sine constants; a large
/// exponent, infinity or NaN to `sin`'s stack loader `00eca0ef`). Below `0x3030` an exponent of
/// zero gives `x * [010f96a0]`, any other tiny argument `x` itself (the product the exe computes
/// beside it only sets flags).
pub fn sin_sse2_core(e: &mut Engine, x: f64) -> f64 {
    sin_core(e, x)
}

/// The tangent core's constants (`010fc4e0..010fc568`) and its table (`010faee0`, 32 entries of
/// 0xb0 bytes).
const TAN_SCALE: u32 = 0x010f_c4e0;
const TAN_SHIFTER: u32 = 0x010f_c4f0;
const TAN_STEP3: u32 = 0x010f_c500;
const TAN_STEP4: u32 = 0x010f_c510;
const TAN_STEP1: u32 = 0x010f_c520;
const TAN_STEP5: u32 = 0x010f_c530;
const TAN_NUMERATOR: u32 = 0x010f_c538;
const TAN_MASK: u32 = 0x010f_c540;
const TAN_TINY_FACTOR: u32 = 0x010f_c558;
const TAN_TINY_SCALE: u32 = 0x010f_c560;
const TAN_TABLE: u32 = 0x010f_aee0;

/// The main path of the tangent core (`00edb8b5..00edba8b`): `XMM0`'s low lane in, the `ST0` it
/// loads out. The high lanes `XMM5` and `XMM6` keep from before reach only `ANDPD` results whose
/// high lane is never read, and are left out.
fn tan_kernel(e: &Engine, x: f64) -> f64 {
    let mut x0: Pd = [x, x];
    let mut x1: Pd = mulpd(m128(e, TAN_SCALE), x0);
    let mut edx = cvtsd2si(x1[0]);
    let x2_shifter: Pd = m128(e, TAN_SHIFTER);
    x1 = addpd(x1, x2_shifter);
    let mut x3: Pd = m128(e, TAN_STEP3);
    x1 = subpd(x1, x2_shifter);
    let mut x5 = m64(e, TAN_STEP5);
    edx = edx.wrapping_add(0x72900);
    let mut x4: Pd = m128(e, TAN_STEP4);
    x3 = mulpd(x3, x1);
    edx &= 0x1f;
    x5 = mulsd(x5, x1[0]);
    let mut ecx = edx;
    x4 = mulpd(x4, x1);
    ecx <<= 1;
    x0 = subpd(x0, x3);
    x1 = mulpd(x1, m128(e, TAN_STEP1));
    edx = edx.wrapping_add(ecx);
    ecx <<= 2;
    edx = edx.wrapping_add(ecx);
    x5 = addsd(x5, x0[0]);
    let mut x2: Pd = x0;
    x0 = subpd(x0, x4);
    let mut x6 = m64(e, TAN_NUMERATOR);
    edx <<= 4;
    x5 = and_lane(x5, m64(e, TAN_MASK));
    x3 = x0;
    let entry = TAN_TABLE.wrapping_add(edx);
    x2 = subpd(x2, x0);
    x0 = [x0[1], x0[1]];
    x6 = divsd(x6, x5);
    x2 = subpd(x2, x4);
    let mut x7: Pd = m128(e, entry.wrapping_add(0x10));
    x3[0] = subsd(x3[0], x5);
    x7 = mulpd(x7, x0);
    x2 = subpd(x2, x1);
    x1 = mulpd(m128(e, entry.wrapping_add(0x30)), x0);
    x4 = mulpd(m128(e, entry.wrapping_add(0x60)), x0);
    x2[0] = addsd(x2[0], x3[0]);
    x3 = x0;
    x0 = mulpd(x0, x0);
    x7 = addpd(x7, m128(e, entry));
    x1 = addpd(x1, m128(e, entry.wrapping_add(0x20)));
    x1 = mulpd(x1, x0);
    x4 = addpd(x4, m128(e, entry.wrapping_add(0x50)));
    x7 = addpd(x7, x1);
    x1 = mulpd(m128(e, entry.wrapping_add(0x70)), x0);
    x0 = mulpd(x0, x0);
    x4 = addpd(x4, x1);
    x1 = mulpd(m128(e, entry.wrapping_add(0x40)), x0);
    x7 = addpd(x7, x1);
    x1 = x3;
    x3 = mulpd(x3, x0);
    x0[0] = mulsd(x0[0], x0[0]);
    x1 = mulpd(x1, m128(e, entry.wrapping_add(0x90)));
    x4 = mulpd(x4, x3);
    x3[0] = x1[0];
    x7 = addpd(x7, x4);
    x4[0] = x1[0];
    x0[0] = mulsd(x0[0], x7[0]);
    x7 = [x7[1], x7[1]];
    x0[0] = addsd(x0[0], x7[0]);
    x1 = [x1[1], x1[1]];
    x3[0] = addsd(x3[0], x1[0]);
    x4[0] = subsd(x4[0], x3[0]);
    x1[0] = addsd(x1[0], x4[0]);
    x4[0] = x2[0];
    x7[0] = m64(e, entry.wrapping_add(0x90));
    x2 = [x2[1], x2[1]];
    x7[0] = addsd(x7[0], m64(e, entry.wrapping_add(0x98)));
    x7[0] = mulsd(x7[0], x2[0]);
    x7[0] = addsd(x7[0], m64(e, entry.wrapping_add(0x88)));
    x7[0] = addsd(x7[0], x1[0]);
    x0[0] = addsd(x0[0], x7[0]);
    x7[0] = m64(e, TAN_NUMERATOR);
    x4[0] = mulsd(x4[0], x6);
    x2[0] = m64(e, entry.wrapping_add(0xa8));
    x2[0] = and_lane(x2[0], x6);
    x5 = mulsd(x5, x2[0]);
    x6 = mulsd(x6, m64(e, entry.wrapping_add(0xa0)));
    x7[0] = subsd(x7[0], x5);
    x2[0] = subsd(x2[0], m64(e, entry.wrapping_add(0x80)));
    x7[0] = subsd(x7[0], x4[0]);
    x7[0] = mulsd(x7[0], x6);
    x4[0] = x3[0];
    x3[0] = subsd(x3[0], x2[0]);
    x2[0] = addsd(x2[0], x3[0]);
    x4[0] = subsd(x4[0], x2[0]);
    x0[0] = addsd(x0[0], x4[0]);
    x0[0] = subsd(x0[0], x7[0]);
    x0[0] = addsd(x0[0], x3[0]);
    fld_result(x0[0])
}

/// `00edb89e`'s body: see [`tan_sse2_core`].
fn tan_core(e: &mut Engine, x: f64) -> f64 {
    let ax = top_word_less(x, 0x3820);
    if ax <= 0x8a8 {
        return tan_kernel(e, x);
    }
    if signed_half(ax) > 0x8a8 {
        return loader(e, Trig::Tan, x);
    }
    // For an exponent of zero the exe first puts x * [010fc560] into XMM3, which the next
    // instruction overwrites.
    let mut x3 = mulsd(m64(e, TAN_TINY_FACTOR), x);
    x3 = addsd(x3, x);
    x3 = mulsd(x3, m64(e, TAN_TINY_SCALE));
    fld_result(x3)
}

// Typed from 00edb89e
/// The SSE2 tangent, `XMM0` in, `ST0` out. Its top word without the sign, less `0x3820`: up to
/// `0x8a8` (an exponent from `0x382` to `0x40c`) the main path ([`tan_kernel`]); above it as a
/// signed number (a larger exponent, the infinities and NaNs) a jump to `tan`'s stack loader
/// `00eca61f`; below `0x3820`, `([010fc558] * x + x) * [010fc560]`.
pub fn tan_sse2_core(e: &mut Engine, x: f64) -> f64 {
    tan_core(e, x)
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_9f70, ci_cos(f64) -> f64),
        entry!(0x00ec_a0a0, ci_sin(f64) -> f64),
        entry!(0x00ec_a5d0, ci_tan(f64) -> f64),
        entry!(0x00ec_9f30, cos(f64) -> f64),
        entry!(0x00ec_a060, sin(f64) -> f64),
        entry!(0x00ec_a590, tan(f64) -> f64),
        entry!(0x00ec_9fbf, cos_x87_stack(f64) -> f64),
        entry!(0x00ec_a0ef, sin_x87_stack(f64) -> f64),
        entry!(0x00ec_a61f, tan_x87_stack(f64) -> f64),
        entry!(0x00ec_9fc8, cos_x87(bool, u32, f64, u32, u32) -> f64),
        entry!(0x00ec_a0f8, sin_x87(bool, u32, f64, u32, u32) -> f64),
        entry!(0x00ec_a628, tan_x87(bool, u32, f64, u32, u32) -> f64),
        entry!(0x00ed_9780, ci_cos_sse2(f64) -> f64),
        entry!(0x00ed_9930, ci_sin_sse2(f64) -> f64),
        entry!(0x00ed_b880, ci_tan_sse2(f64) -> f64),
        entry!(0x00ed_9798, cos_sse2(f64) -> f64),
        entry!(0x00ed_9948, sin_sse2(f64) -> f64),
        entry!(0x00ed_b898, tan_sse2(f64) -> f64),
        entry!(0x00ed_979e, cos_sse2_core(f64) -> f64),
        entry!(0x00ed_994e, sin_sse2_core(f64) -> f64),
        entry!(0x00ed_b89e, tan_sse2_core(f64) -> f64),
    ]
}
