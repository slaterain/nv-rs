//! The C runtime's x87 maths with their entries: `acos`, `asin`, `atan`, `log`, `log10` and `pow`
//! (each a stack entry, most a register entry `_CI...`, and the x87 body they share), `exp`'s two
//! entries, `_CIatan2`, `__fpclass`, `pow`'s integer test and `fmod`'s handler for two normal
//! operands.
//!
//! **Entries.** Each tests `__use_sse2_mathfcns`, `MXCSR` and the x87 control word as the exe does
//! and hands the argument to the SSE2 body (the family's natives, `pow`'s by address); otherwise a
//! stack entry loads its double with `__fload_withFB` and a register entry stores `ST0` and takes its
//! exponent (`00ed2808`), and both call the x87 body at its address. `exp`, `_CIexp` and `_CIatan2`
//! load their descriptor and go to the x87 dispatchers, which are translations, by address.
//!
//! **Bodies.** The argument is the register the entry leaves: an extended value that is exactly a
//! double, a signalling NaN kept ([`register`]). The body saves the control word, loads its own
//! (`00ed2795`'s, or the one at `010f2a98`), computes on the extended values with the exact x87
//! helpers, and leaves through the fast exit (the math-error switch set) or `__math_exit`, an error
//! through `__startOneArgErrorHandling` (`pow`: its range exit and `00ed2720`). The result leaves as
//! the caller's `FSTP` stores it, under the word the exit leaves. `pow`'s `2^x` (`00ed2780`), its
//! range exit (`00ed2869`) and the fast exit (`00ed281e`) take the register as the FPU holds it, which
//! no uniform form carries, so they are written out where `pow` reaches them; `00ed2720` takes the
//! result rounded to a double and is called by address.
//!
//! **Floats.** Every thread runs these ([`super::CRT`]'s `Threads::Both`): every operation goes
//! through [`engine_core::x87`]'s exact helpers on the extended values, under the control word the
//! exe's `FLDCW`s leave. The x87 status word is not kept: `pow`'s range exit takes its precision
//! flag as set, as `__math_exit` does.

use super::math::{self, EaxSt0};
use super::{crt_c, crt_d, crt_e, low_byte, low_half, words, FAMILY};
use engine_core::typed::leaf;
use engine_core::units::crt::fdiv::call_fprem_adjusted;
use engine_core::units::crt::{set_x87_control_word, x87_control_word};
use engine_core::x87::{
    x87_f2xm1, x87_fabs, x87_fadd, x87_fchs, x87_fcom, x87_fld_constant, x87_fmul, x87_fpatan,
    x87_fprem, x87_frndint, x87_fscale, x87_fsqrt, x87_fsub, x87_fyl2x, x87_load64, X87Constant,
    X87Ext, X87_STATUS_C2,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// The control word the bodies compare with (`CMP word ptr [ESP], 0x27f`): with it they load no word
/// and the exits load none back.
const PLAIN_CONTROL_WORD: u16 = 0x027f;
/// The control word `FNINIT` leaves (`pow`'s `FSAVE` around its special-value helper).
const FNINIT_CONTROL_WORD: u16 = 0x037f;
/// The math-error switch (`0126fd90`): nonzero leaves through the fast exit with no error handling.
const MATH_ERROR_SWITCH: u32 = 0x0126_fd90;
/// `__use_sse2_mathfcns` (`01270a64`).
const USE_SSE2_MATHFCNS: u32 = 0x0127_0a64;
/// `MXCSR` as the game runs with it: every exception masked.
const MXCSR: u32 = 0x1f80;
/// The Pentium flaw flag (`0126fd94`): at 1 `fmod`'s handler takes the remainder through `00ed6cfc`.
const FDIV_FLAWED: u32 = 0x0126_fd94;
/// The extended constants: the indefinite NaN (`011c1d00`), pi/2 (`011c1d0a`), `pow`'s +infinity
/// (`011c2730`) and the logarithms' -infinity (`011c273a`).
const INDEFINITE: u32 = 0x011c_1d00;
const HALF_PI: u32 = 0x011c_1d0a;
const POW_POLE: u32 = 0x011c_2730;
const MINUS_INFINITY: u32 = 0x011c_273a;
/// The control word `atan`'s and the logarithms' bodies load (`010f2a98`).
const BODY_CONTROL_WORD: u32 = 0x010f_2a98;
/// The 0.5 `pow`'s integer test multiplies by (`011c1940`).
const POW_HALF: u32 = 0x011c_1940;
/// `pow`'s range exit: the scale, bound and factor of an underflowed result (`010f2abc`, `010f2aac`,
/// `010f2acc`) and of an overflowed one (`010f2ab4`, `010f2aa4`, `010f2ac4`).
const UNDERFLOW_SCALE: u32 = 0x010f_2abc;
const UNDERFLOW_BOUND: u32 = 0x010f_2aac;
const UNDERFLOW_FACTOR: u32 = 0x010f_2acc;
const OVERFLOW_SCALE: u32 = 0x010f_2ab4;
const OVERFLOW_BOUND: u32 = 0x010f_2aa4;
const OVERFLOW_FACTOR: u32 = 0x010f_2ac4;
/// The descriptors of `exp` (`011c276a`) and `atan2` (`011c26a0`).
const EXP_DESCRIPTOR: u32 = 0x011c_276a;
const ATAN2_DESCRIPTOR: u32 = 0x011c_26a0;
/// Callees outside the family's natives: `__sptype`, `pow`'s SSE2 bodies (stack, registers), its
/// special-value helper and two-argument error handler, and the dispatchers `__ctrandisp1`,
/// `__cintrindisp1` and `__cintrindisp2`.
const SPTYPE: u32 = 0x00ed_5981;
const POW_SSE2: u32 = 0x00ed_87a9;
const POW_SSE2_REGISTERS: u32 = 0x00ed_8790;
const POW_SPECIAL: u32 = 0x00ed_955d;
const START_TWO_ARG_ERROR_HANDLING: u32 = 0x00ed_2720;
const CTRANDISP1: u32 = 0x00ed_6281;
const CINTRINDISP1: u32 = 0x00ed_60ae;
const CINTRINDISP2: u32 = 0x00ed_6070;
/// A double's sign and the quiet bit of its high word.
const SIGN: u32 = 0x8000_0000;
const QUIET: u32 = 0x0008_0000;
/// The exponent bits of a double's high word, and its fraction bits.
const EXPONENT: u32 = 0x7ff0_0000;
const FRACTION: u32 = 0x000f_ffff;
/// `C0` and `C3` of the status word as `AH` holds them.
const C0: u8 = 0x01;
const C3: u8 = 0x40;

/// An error report's operation code and name.
#[derive(Clone, Copy)]
struct Operation {
    code: u32,
    name: u32,
}

const ACOS: Operation = Operation {
    code: 0xd,
    name: 0x011c_1970,
};
const ASIN: Operation = Operation {
    code: 0xe,
    name: 0x011c_1930,
};
const ATAN: Operation = Operation {
    code: 0xf,
    name: 0x011c_18d0,
};
const LOG: Operation = Operation {
    code: 0x1a,
    name: 0x011c_1990,
};
const LOG10: Operation = Operation {
    code: 0x1b,
    name: 0x011c_19a0,
};
const POW: Operation = Operation {
    code: 0x1d,
    name: 0x011c_1948,
};

/// The register a double is in, exact, a signalling NaN still signalling: `FLD qword`, or for an
/// exponent of all ones what `__fload_withFB` builds by hand (the significand shifted up by 11 under
/// the integer bit, which is the lowest exponent bit), as a double memory operand is widened too.
fn register(bits: u64) -> X87Ext {
    let (low, high) = words(bits);
    if high & EXPONENT != EXPONENT {
        return X87Ext::load64(f64::from_bits(bits));
    }
    let sign_exponent = (high | 0x7fff_0000) >> 16;
    let top = (high << 11) | (low >> 21);
    X87Ext::from_parts(
        low_half(sign_exponent),
        (u64::from(top) << 32) | u64::from(low << 11),
    )
}

/// `FLD tbyte` of the extended constant at `at`.
fn extended(e: &Engine, at: u32) -> X87Ext {
    X87Ext::from_parts(e.mem.u16(at + 8), e.mem.u64(at))
}

/// `FCOM`'s condition codes as `AH` holds them (`C0` 0x01, `C2` 0x04, `C3` 0x40).
fn fcom_ah(a: X87Ext, b: X87Ext) -> u8 {
    low_byte(u32::from(x87_fcom(a, b) >> 8)) & 0x45
}

/// Whether an exponent field is all ones (`ZF` after `00ed2808` and `__fload_withFB`).
fn all_ones(high: u32) -> bool {
    high & EXPONENT == EXPONENT
}

/// Whether the SSE2 math bodies run: `__use_sse2_mathfcns` set, `MXCSR` and the x87 control word
/// with every exception masked (the entries' three tests, in order).
fn sse2_math_available(e: &mut Engine) -> bool {
    e.global::<u32>(USE_SSE2_MATHFCNS) != 0
        && MXCSR & 0x1f80 == 0x1f80
        && x87_control_word(e) & 0x7f == 0x7f
}

/// The stack entries' x87 path: `LEA EDX, [ESP+4]; CALL 00ed27c5`, the double's register and `EAX`.
fn load_argument(e: &mut Engine, x: f64) -> EaxSt0 {
    e.with_stack(8, |e, slot| {
        e.mem.set_u64(slot.addr(), x.to_bits());
        typed_call!(FAMILY, 0x00ed_27c5, math::fload_with_fb(e, 0u32, slot))
    })
}

/// The register entries' x87 path: `ST0` stored (`FST`, as `FLD` left the double: a signalling NaN
/// quiet) and its exponent from `00ed2808`; the stored double and `EAX`.
fn store_argument(e: &mut Engine, st0: f64) -> (f64, u32) {
    let stored = x87_load64(st0.to_bits());
    let (low, high) = words(stored.to_bits());
    let eax: u32 = typed_call!(
        leaf::FAMILY,
        0x00ed_2808,
        leaf::double_exponent(e, low, high)
    );
    (stored, eax)
}

/// The fast exit (`00ed281e`): the saved word loaded back unless it is `0x027f`.
fn fast_exit(e: &mut Engine, saved: u16) {
    if saved != PLAIN_CONTROL_WORD {
        set_x87_control_word(e, saved);
    }
}

/// `00ed2795` with the saved word, unless it is `0x027f`: the caller's precision, every exception
/// masked.
fn load_body_control_word(e: &mut Engine, saved: u16) {
    if saved != PLAIN_CONTROL_WORD {
        typed_call!(
            leaf::FAMILY,
            0x00ed_2795,
            leaf::load_math_control_word(e, u32::from(saved))
        );
    }
}

/// `FLDCW` of the word at `010f2a98`, unless the saved one is `0x027f`.
fn load_fixed_control_word(e: &mut Engine, saved: u16) {
    if saved != PLAIN_CONTROL_WORD {
        let word = e.mem.u16(BODY_CONTROL_WORD);
        set_x87_control_word(e, word);
    }
}

/// A body's result: the fast exit with the switch set, else `__math_exit`.
fn body_exit(
    e: &mut Engine,
    result: X87Ext,
    saved: u16,
    operation: Operation,
    low: u32,
    high: u32,
) -> X87Ext {
    if e.global::<u32>(MATH_ERROR_SWITCH) != 0 {
        fast_exit(e, saved);
        return result;
    }
    let st0 = result.store64();
    let back: f64 = typed_call!(
        FAMILY,
        0x00ed_282b,
        math::math_exit(
            e,
            operation.code,
            operation.name,
            st0,
            u32::from(saved),
            0u32,
            low,
            high
        )
    );
    X87Ext::load64(back)
}

/// A body's error of type `kind`: the fast exit with the switch set, else
/// `__startOneArgErrorHandling`.
fn body_error(
    e: &mut Engine,
    kind: u32,
    result: X87Ext,
    saved: u16,
    operation: Operation,
    low: u32,
    high: u32,
) -> X87Ext {
    if e.global::<u32>(MATH_ERROR_SWITCH) != 0 {
        fast_exit(e, saved);
        return result;
    }
    let st0 = result.store64();
    let back: f64 = typed_call!(
        FAMILY,
        0x00ed_2737,
        math::start_one_arg_error_handling(
            e,
            kind,
            operation.name,
            operation.code,
            st0,
            u32::from(saved),
            0u32,
            low,
            high
        )
    );
    X87Ext::load64(back)
}

/// An infinite or NaN argument (`EAX` its high word): a NaN (a fraction bit in `EAX` or the low word)
/// gets its type and register from `00ed27ac`; an infinity `None`.
fn nan_type(e: &mut Engine, eax: u32, x: X87Ext, low: u32) -> Option<(u32, X87Ext)> {
    if eax & FRACTION == 0 && low == 0 {
        return None;
    }
    let st0 = x.store64();
    let nan: EaxSt0 = typed_call!(FAMILY, 0x00ed_27ac, math::nan_error_type(e, eax, st0));
    Some((nan.eax, register(nan.st0.to_bits())))
}

// Typed from 00ec75e5
/// `__fpclass`, cdecl, the double: an exponent of all ones goes by `__sptype` of its copy (`FLD`,
/// `FSTP`): +infinity 0x200, -infinity 4, a quiet NaN 2, else a signalling NaN 1. A zero exponent
/// field is a denormal (0x10 negative, 0x80 positive) with a fraction, else a zero (0x20, 0x40);
/// anything else a normal number (8, 0x100).
pub fn fpclass(e: &mut Engine, x: f64) -> u32 {
    let bits = x.to_bits();
    let (low, high) = words(bits);
    if all_ones(high) {
        let copy = x87_load64(bits);
        return match e.call(SPTYPE, &args![copy]).i32() {
            1 => 0x200,
            2 => 4,
            3 => 2,
            _ => 1,
        };
    }
    let negative = high & SIGN != 0;
    match (high & EXPONENT == 0, high & FRACTION != 0 || low != 0) {
        (true, true) if negative => 0x10,
        (true, true) => 0x80,
        (true, false) if negative => 0x20,
        (true, false) => 0x40,
        (false, _) if negative => 8,
        (false, _) => 0x100,
    }
}

// Typed from 00ec9010
/// `atan`, cdecl, the double on the stack: the SSE2 body (`00ed5d98`) when [`sse2_math_available`],
/// else the double loaded and the x87 body (`00ec90a8`).
pub fn atan(e: &mut Engine, x: f64) -> f64 {
    if sse2_math_available(e) {
        return typed_call!(FAMILY, 0x00ed_5d98, crt_d::atan_sse2_stack(e, x));
    }
    let (low, high) = words(x.to_bits());
    let loaded = load_argument(e, x);
    typed_call!(
        FAMILY,
        0x00ec_90a8,
        atan_body(e, all_ones(high), loaded.eax, loaded.st0, low, high)
    )
}

// Typed from 00ec9050
/// `_CIatan`, `ST0` in and out: the SSE2 body (`00ed5d80`) when [`sse2_math_available`], else `ST0`
/// stored, its exponent, and the x87 body (`00ec90a8`).
pub fn ci_atan(e: &mut Engine, st0: f64) -> f64 {
    if sse2_math_available(e) {
        return typed_call!(FAMILY, 0x00ed_5d80, crt_e::atan_sse2_register(e, st0));
    }
    let (stored, eax) = store_argument(e, st0);
    let (low, high) = words(stored.to_bits());
    typed_call!(
        FAMILY,
        0x00ec_90a8,
        atan_body(e, all_ones(high), eax, stored, low, high)
    )
}

// Typed from 00ec90a8
/// `atan`'s x87 body: `ZF` (the exponent all ones), `EAX` (the exponent bits, or the high word then),
/// `ST0` and the double's words. A finite argument runs under the word at `010f2a98` and is `FPATAN`
/// of it over 1; an infinity gives pi/2 (`011c1d0a`), negated for -infinity, with the word kept; both
/// leave through `__math_exit` (0xf, `"atan"`). A NaN takes its type from `00ed27ac` to
/// `__startOneArgErrorHandling`.
pub fn atan_body(e: &mut Engine, zf: bool, eax: u32, st0: f64, low: u32, high: u32) -> f64 {
    let x = register(st0.to_bits());
    let saved = x87_control_word(e);
    let result = if zf {
        if let Some((kind, nan)) = nan_type(e, eax, x, low) {
            return body_error(e, kind, nan, saved, ATAN, low, high).store64();
        }
        let half_pi = extended(e, HALF_PI);
        if eax & SIGN != 0 {
            x87_fchs(half_pi)
        } else {
            half_pi
        }
    } else {
        load_fixed_control_word(e, saved);
        x87_fpatan(x, X87Ext::load64(1.0))
    };
    body_exit(e, result, saved, ATAN, low, high).store64()
}

// Typed from 00ec9144
/// `fmod`'s handler for two normal operands, `ST0` (`x`) on `ST1` (`y`): `FXCH`, then `FPREM` of `y`
/// by `x` (or, with the Pentium flaw flag at 1, read each round, the partial remainder `00ed6cfc` on
/// the whole register stack, through `call_fprem_adjusted` as the translation reaches it) until `C2`
/// is clear; `FSTP ST1` leaves the remainder.
pub fn fmod_finite(e: &mut Engine, st0: f64, st1: f64) -> f64 {
    let mut stack = vec![register(st0.to_bits()), register(st1.to_bits())];
    loop {
        let status = if e.global::<u32>(FDIV_FLAWED) == 1 {
            call_fprem_adjusted(e, &mut stack)
        } else {
            let (partial, status) = x87_fprem(stack[1], stack[0]);
            stack[1] = partial;
            status
        };
        if status & X87_STATUS_C2 == 0 {
            return stack.last().expect("the remainder in ST0").store64();
        }
    }
}

// Typed from 00ec9610
/// `asin`, cdecl, the double on the stack: the SSE2 body (`00ed7738`) when [`sse2_math_available`],
/// else the double loaded and the x87 body (`00ec96a8`).
pub fn asin(e: &mut Engine, x: f64) -> f64 {
    if sse2_math_available(e) {
        return typed_call!(FAMILY, 0x00ed_7738, crt_d::asin_sse2_stack(e, x));
    }
    let (low, high) = words(x.to_bits());
    let loaded = load_argument(e, x);
    typed_call!(
        FAMILY,
        0x00ec_96a8,
        asin_body(e, all_ones(high), loaded.eax, loaded.st0, low, high)
    )
}

// Typed from 00ec96a8
/// `asin`'s x87 body, with `atan`'s inputs ([`atan_body`]). A finite argument runs under `00ed2795`'s
/// word: `|x| < 1` (`EAX` below `0x3ff00000`) is `FPATAN` of `x` over `sqrt((1 + x)(1 - x))`, `|x| = 1`
/// pi/2 (`011c1d0a`), negated for -1, both through `__math_exit` (0xe, `"asin"`). A larger argument or
/// an infinity is a domain error (the indefinite NaN, type 1), a NaN takes its type from `00ed27ac`,
/// both to `__startOneArgErrorHandling`.
pub fn asin_body(e: &mut Engine, zf: bool, eax: u32, st0: f64, low: u32, high: u32) -> f64 {
    let x = register(st0.to_bits());
    let saved = x87_control_word(e);
    let (kind, result) = if zf {
        match nan_type(e, eax, x, low) {
            Some(nan) => nan,
            None => (1, extended(e, INDEFINITE)),
        }
    } else {
        load_body_control_word(e, saved);
        if eax < 0x3ff0_0000 {
            let result = x87_fpatan(x, root_of_one_minus_square(x));
            return body_exit(e, result, saved, ASIN, low, high).store64();
        }
        if eax == 0x3ff0_0000 && (high & FRACTION) | low == 0 {
            let half_pi = extended(e, HALF_PI);
            let result = if high & SIGN != 0 {
                x87_fchs(half_pi)
            } else {
                half_pi
            };
            return body_exit(e, result, saved, ASIN, low, high).store64();
        }
        (1, extended(e, INDEFINITE))
    };
    body_error(e, kind, result, saved, ASIN, low, high).store64()
}

/// `FLD1; FADD ST0, ST1; FLD1; FSUB ST0, ST2; FMULP; FSQRT`: `sqrt((1 + x)(1 - x))`, each step
/// rounded under the running word.
fn root_of_one_minus_square(x: X87Ext) -> X87Ext {
    let one = X87Ext::load64(1.0);
    x87_fsqrt(x87_fmul(x87_fadd(one, x), x87_fsub(one, x)))
}

// Typed from 00ec976a
/// `_CIatan2`, `y` in `ST1`, `x` in `ST0` (`y` first): `atan2`'s descriptor (`011c26a0`) and
/// `__cintrindisp2`.
pub fn ci_atan2(e: &mut Engine, y: f64, x: f64) -> f64 {
    e.call(CINTRINDISP2, &args![ATAN2_DESCRIPTOR, y, x]).f64()
}

// Typed from 00ec9ac0
/// `pow`, cdecl, the base then the exponent on the stack: the SSE2 body (`00ed87a9`) when
/// [`sse2_math_available`]; else the exponent loaded (`__fload_withFB` on `[ESP+0xc]`) and the x87
/// body (`00ec9b5d`) with its `EAX`.
pub fn pow(e: &mut Engine, x: f64, y: f64) -> f64 {
    if sse2_math_available(e) {
        return e.call(POW_SSE2, &args![x, y]).f64();
    }
    let loaded: EaxSt0 = e.with_stack(0x10, |e, slot| {
        let at = slot.addr();
        e.mem.set_u64(at, x.to_bits());
        e.mem.set_u64(at + 8, y.to_bits());
        typed_call!(
            FAMILY,
            0x00ed_27c5,
            math::fload_with_fb(e, 0u32, Ptr::new(at + 8))
        )
    });
    typed_call!(
        FAMILY,
        0x00ec_9b5d,
        pow_body(e, loaded.eax, loaded.st0, 0u32, x, y)
    )
}

// Typed from 00ec9b00
/// `_CIpow`, the base in `ST1` and the exponent in `ST0` (the base first): the SSE2 body
/// (`00ed8790`) when [`sse2_math_available`]; else both stored (`FSTP`, `FST`: a signalling NaN
/// quiet) and the x87 body (`00ec9b5d`) with the exponent's high word in `EAX`.
pub fn ci_pow(e: &mut Engine, x: f64, y: f64) -> f64 {
    if sse2_math_available(e) {
        return e.call(POW_SSE2_REGISTERS, &args![x, y]).f64();
    }
    let base = x87_load64(x.to_bits());
    let exponent = x87_load64(y.to_bits());
    let (_, eax) = words(exponent.to_bits());
    typed_call!(
        FAMILY,
        0x00ec_9b5d,
        pow_body(e, eax, exponent, 0u32, base, exponent)
    )
}

// Typed from 00ec9b5d
/// `pow`'s x87 body: `EAX` (the exponent's exponent bits, or its high word), `ST0` the exponent, and
/// the base and the exponent on the stack. Under `00ed2795`'s word:
///
/// - a finite exponent and a positive finite base (a denormal included): `FYL2X` and `2^x`, through
///   the range exit; a negative base takes the power of `-x` when the exponent is an integer
///   (`00ec9d22`), negated for an odd one, and is a domain error (the indefinite NaN, type 1) else;
/// - a zero base: a zero exponent gives 1.0; a positive one +0, a negative one +infinity
///   (`011c2730`) with type 2, each negated for -0 to an odd power;
/// - a NaN exponent or base: the sum `FADDP` leaves, type 1 when the NaN met is quiet and 7 when
///   signalling (the exponent's first, then the base's);
/// - an infinite argument: `00ed955d` on the two doubles under `FNINIT`'s word, its result loaded; a
///   nonzero answer is type 1.
///
/// The math-error switch sends every result to the fast exit; errors go to `00ed2720`.
pub fn pow_body(e: &mut Engine, eax: u32, st0: f64, _return_address: u32, x: f64, y: f64) -> f64 {
    e.with_stack(0x10, |e, slot| {
        e.mem.set_u64(slot.addr(), x.to_bits());
        e.mem.set_u64(slot.addr() + 8, y.to_bits());
        let power = Power { slot, x, y, st0 };
        power.run(e, eax).store64()
    })
}

/// `pow`'s body: the stack slot holding the base and the exponent, the two, and `ST0` (the exponent
/// as the register holds it).
struct Power {
    slot: Ptr,
    x: f64,
    y: f64,
    st0: f64,
}

impl Power {
    fn run(&self, e: &mut Engine, eax: u32) -> X87Ext {
        let (y_low, y_high) = words(self.y.to_bits());
        let saved = x87_control_word(e);
        load_body_control_word(e, saved);
        let exponent = register(self.st0.to_bits());
        if all_ones(eax) {
            let base = self.load_base(e).1;
            if (eax & FRACTION) | y_low != 0 {
                if y_high & QUIET != 0 {
                    return self.error(e, saved, 1, x87_fadd(exponent, base));
                }
                return self.special(e, saved, exponent, base, true);
            }
            return self.special(e, saved, exponent, base, false);
        }
        let (loaded, base) = self.load_base(e);
        if all_ones(loaded.eax) {
            return self.special(e, saved, exponent, base, false);
        }
        let (x_low, x_high) = words(self.x.to_bits());
        if loaded.eax & EXPONENT == 0 && (x_high & FRACTION) | x_low == 0 {
            return self.zero_base(e, saved);
        }
        if x_high & SIGN == 0 {
            return self.logarithm(e, saved, exponent, base, false);
        }
        let kind: u32 = typed_call!(FAMILY, 0x00ec_9d22, integer_kind(e, self.st0));
        let magnitude = x87_fchs(base);
        if kind == 0 {
            return self.error(e, saved, 1, extended(e, INDEFINITE));
        }
        self.logarithm(e, saved, exponent, magnitude, kind == 1)
    }

    /// `LEA EDX, [ESP+8]; CALL 00ed27c5`: the base's `EAX` and register.
    fn load_base(&self, e: &mut Engine) -> (EaxSt0, X87Ext) {
        let slot = self.slot;
        let loaded: EaxSt0 = typed_call!(FAMILY, 0x00ed_27c5, math::fload_with_fb(e, 0u32, slot));
        (loaded, register(loaded.st0.to_bits()))
    }

    /// `00ec9baa`: `FYL2X` (the exponent times the base's logarithm), `2^x` (`00ed2780`), negated for
    /// an odd power of a negative base; the fast exit with the switch set, else the range exit.
    fn logarithm(
        &self,
        e: &mut Engine,
        saved: u16,
        exponent: X87Ext,
        base: X87Ext,
        negate: bool,
    ) -> X87Ext {
        let power = two_to(x87_fyl2x(exponent, base));
        let power = if negate { x87_fchs(power) } else { power };
        if e.global::<u32>(MATH_ERROR_SWITCH) != 0 {
            fast_exit(e, saved);
            return power;
        }
        self.range_exit(e, saved, power)
    }

    /// `00ec9c93` for a zero base: 1.0 for a zero exponent; else the exponent's kind (`00ec9d22`) and
    /// +-0 for a positive one (the fast exit), +-infinity with type 2 for a negative one, negative for
    /// -0 to an odd power.
    fn zero_base(&self, e: &mut Engine, saved: u16) -> X87Ext {
        let (y_low, y_high) = words(self.y.to_bits());
        if (y_high & 0x7fff_ffff) | y_low == 0 {
            fast_exit(e, saved);
            return X87Ext::load64(1.0);
        }
        let kind: u32 = typed_call!(FAMILY, 0x00ec_9d22, integer_kind(e, self.st0));
        let odd_power_of_minus_zero = (words(self.x.to_bits()).1 >> 31) & kind != 0;
        if y_high & SIGN != 0 {
            let pole = extended(e, POW_POLE);
            let pole = if odd_power_of_minus_zero {
                x87_fchs(pole)
            } else {
                pole
            };
            return self.error(e, saved, 2, pole);
        }
        let zero = X87Ext::load64(0.0);
        fast_exit(e, saved);
        if odd_power_of_minus_zero {
            x87_fchs(zero)
        } else {
            zero
        }
    }

    /// `00ec9c3a`: a NaN base adds the two (type 1 for a quiet base, 7 for a signalling one); a
    /// signalling NaN exponent (`signalling`) adds them with type 7; otherwise `00ed955d` on the base
    /// and the exponent stored, under `FNINIT`'s word (`FSAVE`, `FRSTOR`), its result loaded: the fast
    /// exit for an answer of 0, else type 1.
    fn special(
        &self,
        e: &mut Engine,
        saved: u16,
        exponent: X87Ext,
        base: X87Ext,
        signalling: bool,
    ) -> X87Ext {
        let (x_low, x_high) = words(self.x.to_bits());
        if all_ones(x_high) && (x_high & FRACTION) | x_low != 0 {
            let kind = if x_high & QUIET != 0 { 1 } else { 7 };
            return self.error(e, saved, kind, x87_fadd(exponent, base));
        }
        if signalling {
            return self.error(e, saved, 7, x87_fadd(exponent, base));
        }
        let (base, exponent) = (base.store64(), exponent.store64());
        let (answer, result) = e.with_stack(8, |e, result| {
            let control = x87_control_word(e);
            set_x87_control_word(e, FNINIT_CONTROL_WORD);
            let answer = e.call(POW_SPECIAL, &args![base, exponent, result]).u32();
            set_x87_control_word(e, control);
            (answer, e.mem.u64(result.addr()))
        });
        let result = X87Ext::load64(f64::from_bits(result));
        if answer == 0 {
            fast_exit(e, saved);
            return result;
        }
        self.error(e, saved, 1, result)
    }

    /// `00ec9bd5`: an error of type `kind`, the fast exit with the switch set, else `00ed2720` with
    /// the result stored, operation 0x1d and `"pow"`.
    fn error(&self, e: &mut Engine, saved: u16, kind: u32, result: X87Ext) -> X87Ext {
        if e.global::<u32>(MATH_ERROR_SWITCH) != 0 {
            fast_exit(e, saved);
            return result;
        }
        self.report(e, saved, kind, result)
    }

    /// `00ed2720` with the result stored as a double, its answer loaded.
    fn report(&self, e: &mut Engine, saved: u16, kind: u32, result: X87Ext) -> X87Ext {
        let st0 = result.store64();
        let back = e
            .call(
                START_TWO_ARG_ERROR_HANDLING,
                &args![
                    kind,
                    POW.name,
                    POW.code,
                    st0,
                    u32::from(saved),
                    0u32,
                    self.x,
                    self.y
                ],
            )
            .f64();
        X87Ext::load64(back)
    }

    /// The range exit (`00ed2869`): the result's exponent as a double (`FST`). Zero (an underflow):
    /// `FSCALE` by `010f2abc` and, below `010f2aac`, multiplied by `010f2acc`, type 4. All ones (an
    /// overflow): `FSCALE` by `010f2ab4` and, above `010f2aa4` (not unordered), multiplied by `010f2ac4`,
    /// type 3. Otherwise the result itself: as it is for `0x027f`, the saved word loaded back when its
    /// precision exception is masked; else (the precision flag taken as set) type 8. Each type goes to
    /// `00ed2720`.
    fn range_exit(&self, e: &mut Engine, saved: u16, power: X87Ext) -> X87Ext {
        let (_, high) = words(power.store64().to_bits());
        let (kind, result) = match high & EXPONENT {
            0 => {
                let scaled = x87_fscale(power, load_double(e, UNDERFLOW_SCALE));
                let below = fcom_ah(x87_fabs(scaled), register(e.mem.u64(UNDERFLOW_BOUND))) & C0;
                let result = if below != 0 {
                    x87_fmul(scaled, register(e.mem.u64(UNDERFLOW_FACTOR)))
                } else {
                    scaled
                };
                (4, result)
            }
            EXPONENT => {
                let scaled = x87_fscale(power, load_double(e, OVERFLOW_SCALE));
                let at_most =
                    fcom_ah(x87_fabs(scaled), register(e.mem.u64(OVERFLOW_BOUND))) & (C0 | C3);
                let result = if at_most == 0 {
                    x87_fmul(scaled, register(e.mem.u64(OVERFLOW_FACTOR)))
                } else {
                    scaled
                };
                (3, result)
            }
            _ => {
                if saved == PLAIN_CONTROL_WORD {
                    return power;
                }
                if saved & 0x20 != 0 {
                    set_x87_control_word(e, saved);
                    return power;
                }
                (8, power)
            }
        };
        self.report(e, saved, kind, result)
    }
}

/// `FLD qword` of a scale (`010f2abc`, `010f2ab4`).
fn load_double(e: &Engine, at: u32) -> X87Ext {
    X87Ext::load64(f64::from_bits(e.mem.u64(at)))
}

/// `2^x` as `00ed2780` computes it: `n` by `FRNDINT` (the word's rounding), `F2XM1` of `-(n - x)`
/// plus 1, scaled by `n`.
fn two_to(x: X87Ext) -> X87Ext {
    let n = x87_frndint(x);
    let fraction = x87_fchs(x87_fsub(n, x));
    let power = x87_fadd(x87_f2xm1(fraction), X87Ext::load64(1.0));
    x87_fscale(power, n)
}

// Typed from 00ec9d22
/// Whether `ST0` is an integer, register in, `CL` out (`ST0` consumed): `FRNDINT` of it against it,
/// 0 unless equal (`ZF`, which an unordered compare sets too); then half of it (`FMUL` by
/// `011c1940`) against its `FRNDINT`: 2 when equal (even), else 1 (odd).
pub fn integer_kind(e: &mut Engine, st0: f64) -> u32 {
    let value = register(st0.to_bits());
    if fcom_ah(x87_frndint(value), value) & C3 == 0 {
        return 0;
    }
    let half = x87_fmul(value, register(e.mem.u64(POW_HALF)));
    if fcom_ah(x87_frndint(half), half) & C3 != 0 {
        2
    } else {
        1
    }
}

// Typed from 00eca190
/// `acos`, cdecl, the double on the stack: the SSE2 body (`00ed9b18`) when [`sse2_math_available`],
/// else the double loaded and the x87 body (`00eca228`).
pub fn acos(e: &mut Engine, x: f64) -> f64 {
    if sse2_math_available(e) {
        return typed_call!(FAMILY, 0x00ed_9b18, crt_d::acos_sse2_stack(e, x));
    }
    let (low, high) = words(x.to_bits());
    let loaded = load_argument(e, x);
    typed_call!(
        FAMILY,
        0x00ec_a228,
        acos_body(e, all_ones(high), loaded.eax, loaded.st0, low, high)
    )
}

// Typed from 00eca1d0
/// `_CIacos`, `ST0` in and out: the SSE2 body (`00ed9b00`) when [`sse2_math_available`], else `ST0`
/// stored, its exponent, and the x87 body (`00eca228`).
pub fn ci_acos(e: &mut Engine, st0: f64) -> f64 {
    if sse2_math_available(e) {
        return typed_call!(FAMILY, 0x00ed_9b00, crt_e::acos_sse2_register(e, st0));
    }
    let (stored, eax) = store_argument(e, st0);
    let (low, high) = words(stored.to_bits());
    typed_call!(
        FAMILY,
        0x00ec_a228,
        acos_body(e, all_ones(high), eax, stored, low, high)
    )
}

// Typed from 00eca228
/// `acos`'s x87 body, as `asin`'s ([`asin_body`]) with `FPATAN` of `sqrt((1 + x)(1 - x))` over `x`,
/// and 0 (`FLDZ`) for 1 and pi (`FLDPI`) for -1, through `__math_exit` (0xd, `"acos"`).
pub fn acos_body(e: &mut Engine, zf: bool, eax: u32, st0: f64, low: u32, high: u32) -> f64 {
    let x = register(st0.to_bits());
    let saved = x87_control_word(e);
    let (kind, result) = if zf {
        match nan_type(e, eax, x, low) {
            Some(nan) => nan,
            None => (1, extended(e, INDEFINITE)),
        }
    } else {
        load_body_control_word(e, saved);
        if eax < 0x3ff0_0000 {
            let result = x87_fpatan(root_of_one_minus_square(x), x);
            return body_exit(e, result, saved, ACOS, low, high).store64();
        }
        if eax == 0x3ff0_0000 && (high & FRACTION) | low == 0 {
            let result = if high & SIGN != 0 {
                x87_fld_constant(X87Constant::Pi)
            } else {
                X87Ext::load64(0.0)
            };
            return body_exit(e, result, saved, ACOS, low, high).store64();
        }
        (1, extended(e, INDEFINITE))
    };
    body_error(e, kind, result, saved, ACOS, low, high).store64()
}

// Typed from 00eca920
/// `log`, cdecl, the double on the stack: the SSE2 body (`00edbaf8`) when [`sse2_math_available`],
/// else the double loaded and the x87 body (`00eca9b8`).
pub fn log(e: &mut Engine, x: f64) -> f64 {
    if sse2_math_available(e) {
        return typed_call!(FAMILY, 0x00ed_baf8, crt_d::log_sse2_stack(e, x));
    }
    let (low, high) = words(x.to_bits());
    let loaded = load_argument(e, x);
    typed_call!(
        FAMILY,
        0x00ec_a9b8,
        log_body(e, all_ones(high), loaded.eax, loaded.st0, low, high)
    )
}

// Typed from 00eca960
/// `_CIlog`, `ST0` in and out: the SSE2 body (`00edbae0`) when [`sse2_math_available`], else `ST0`
/// stored, its exponent, and the x87 body (`00eca9b8`).
pub fn ci_log(e: &mut Engine, st0: f64) -> f64 {
    if sse2_math_available(e) {
        return typed_call!(FAMILY, 0x00ed_bae0, crt_e::log_sse2_register(e, st0));
    }
    let (stored, eax) = store_argument(e, st0);
    let (low, high) = words(stored.to_bits());
    typed_call!(
        FAMILY,
        0x00ec_a9b8,
        log_body(e, all_ones(high), eax, stored, low, high)
    )
}

// Typed from 00eca9b8
/// `log`'s x87 body, with `atan`'s inputs ([`atan_body`]): [`logarithm_body`] with `FLDLN2` (0x1a,
/// `"log"`).
pub fn log_body(e: &mut Engine, zf: bool, eax: u32, st0: f64, low: u32, high: u32) -> f64 {
    logarithm_body(e, zf, eax, st0, low, high, LOG)
}

// Typed from 00ecae30
/// `exp`, cdecl, the double on the stack: the SSE2 body (`00edbd68`) when [`sse2_math_available`],
/// else its descriptor (`011c276a`) and `__ctrandisp1`.
pub fn exp(e: &mut Engine, x: f64) -> f64 {
    if sse2_math_available(e) {
        return typed_call!(FAMILY, 0x00ed_bd68, crt_d::exp_sse2_stack(e, x));
    }
    e.call(CTRANDISP1, &args![EXP_DESCRIPTOR, 0u32, x]).f64()
}

// Typed from 00ecae6c
/// `_CIexp`, `ST0` in and out: the SSE2 body (`00edbd50`) when [`sse2_math_available`], else the
/// descriptor and `__cintrindisp1`.
pub fn ci_exp(e: &mut Engine, st0: f64) -> f64 {
    if sse2_math_available(e) {
        return typed_call!(FAMILY, 0x00ed_bd50, crt_e::exp_sse2_register(e, st0));
    }
    e.call(CINTRINDISP1, &args![EXP_DESCRIPTOR, st0]).f64()
}

// Typed from 00ecbc80
/// `log10`, cdecl, the double on the stack: the SSE2 body (`00edd178`) when
/// [`sse2_math_available`], else the double loaded and the x87 body (`00ecbd18`).
pub fn log10(e: &mut Engine, x: f64) -> f64 {
    if sse2_math_available(e) {
        return typed_call!(FAMILY, 0x00ed_d178, crt_c::fn_00edd178(e, x));
    }
    let (low, high) = words(x.to_bits());
    let loaded = load_argument(e, x);
    typed_call!(
        FAMILY,
        0x00ec_bd18,
        log10_body(e, all_ones(high), loaded.eax, loaded.st0, low, high)
    )
}

// Typed from 00ecbcc0
/// `_CIlog10`, `ST0` in and out: the SSE2 body (`00edd160`) when [`sse2_math_available`], else `ST0`
/// stored, its exponent, and the x87 body (`00ecbd18`).
pub fn ci_log10(e: &mut Engine, st0: f64) -> f64 {
    if sse2_math_available(e) {
        return typed_call!(FAMILY, 0x00ed_d160, crt_e::log10_sse2_register(e, st0));
    }
    let (stored, eax) = store_argument(e, st0);
    let (low, high) = words(stored.to_bits());
    typed_call!(
        FAMILY,
        0x00ec_bd18,
        log10_body(e, all_ones(high), eax, stored, low, high)
    )
}

// Typed from 00ecbd18
/// `log10`'s x87 body: [`logarithm_body`] with `FLDLG2` (0x1b, `"log10"`).
pub fn log10_body(e: &mut Engine, zf: bool, eax: u32, st0: f64, low: u32, high: u32) -> f64 {
    logarithm_body(e, zf, eax, st0, low, high, LOG10)
}

/// The logarithms' x87 body. A finite argument runs under the word at `010f2a98`: a positive one (a
/// denormal included) is `FYL2X` of the constant (`FLDLN2`, `FLDLG2`) and it, through `__math_exit`;
/// a zero gives -infinity (`011c273a`) with type 2; a negative one is a domain error (the indefinite
/// NaN, type 1). +infinity comes back through `__math_exit` with the word kept, -infinity is the
/// domain error, a NaN takes its type from `00ed27ac`; errors go to `__startOneArgErrorHandling`.
fn logarithm_body(
    e: &mut Engine,
    zf: bool,
    eax: u32,
    st0: f64,
    low: u32,
    high: u32,
    operation: Operation,
) -> f64 {
    let x = register(st0.to_bits());
    let saved = x87_control_word(e);
    let (kind, result) = if zf {
        if let Some(nan) = nan_type(e, eax, x, low) {
            nan
        } else if eax & SIGN == 0 {
            return body_exit(e, x, saved, operation, low, high).store64();
        } else {
            (1, extended(e, INDEFINITE))
        }
    } else {
        load_fixed_control_word(e, saved);
        if high & EXPONENT == 0 && (high & FRACTION) | low == 0 {
            (2, extended(e, MINUS_INFINITY))
        } else if high & SIGN != 0 {
            (1, extended(e, INDEFINITE))
        } else {
            let constant = if operation.code == LOG.code {
                X87Constant::LnTwo
            } else {
                X87Constant::Log10Two
            };
            let result = x87_fyl2x(x87_fld_constant(constant), x);
            return body_exit(e, result, saved, operation, low, high).store64();
        }
    };
    body_error(e, kind, result, saved, operation, low, high).store64()
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_75e5, fpclass(f64) -> u32),
        entry!(0x00ec_9010, atan(f64) -> f64),
        entry!(0x00ec_9050, ci_atan(f64) -> f64),
        entry!(0x00ec_90a8, atan_body(bool, u32, f64, u32, u32) -> f64),
        entry!(0x00ec_9144, fmod_finite(f64, f64) -> f64),
        entry!(0x00ec_9610, asin(f64) -> f64),
        entry!(0x00ec_96a8, asin_body(bool, u32, f64, u32, u32) -> f64),
        entry!(0x00ec_976a, ci_atan2(f64, f64) -> f64),
        entry!(0x00ec_9ac0, pow(f64, f64) -> f64),
        entry!(0x00ec_9b00, ci_pow(f64, f64) -> f64),
        entry!(0x00ec_9b5d, pow_body(u32, f64, u32, f64, f64) -> f64),
        entry!(0x00ec_9d22, integer_kind(f64) -> u32),
        entry!(0x00ec_a190, acos(f64) -> f64),
        entry!(0x00ec_a1d0, ci_acos(f64) -> f64),
        entry!(0x00ec_a228, acos_body(bool, u32, f64, u32, u32) -> f64),
        entry!(0x00ec_a920, log(f64) -> f64),
        entry!(0x00ec_a960, ci_log(f64) -> f64),
        entry!(0x00ec_a9b8, log_body(bool, u32, f64, u32, u32) -> f64),
        entry!(0x00ec_ae30, exp(f64) -> f64),
        entry!(0x00ec_ae6c, ci_exp(f64) -> f64),
        entry!(0x00ec_bc80, log10(f64) -> f64),
        entry!(0x00ec_bcc0, ci_log10(f64) -> f64),
        entry!(0x00ec_bd18, log10_body(bool, u32, f64, u32, u32) -> f64),
    ]
}
