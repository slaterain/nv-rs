//! The C runtime's rounding, arcsine and 64-bit division with remainder: `ceil`, `_CIasin` and
//! `__aulldvrm`.
//!
//! `ceil` and `_CIasin` choose between an SSE2 body and an x87 one as the exe does (the
//! `__use_sse2_mathfcns` switch, `MXCSR` and the x87 control word). `ceil`'s SSE2 body is integer
//! shifts on the double's bits and one SSE2 addition (exact: an integer below 2^52 plus 1.0); its x87
//! body loads the round-up control word and goes through the runtime's x87 helpers by address, with
//! the one x87 addition of its error path done by [`x87_add`] under the running control word.
//! `_CIasin` hands both bodies to their own addresses.

use super::{low_word, signed, unsigned, words, FAMILY};
use engine_core::abi::{Ret, RetVal};
use engine_core::typed::leaf;
use engine_core::units::crt::x87_control_word;
use engine_core::x87::{x87_add, x87_load64};
use engine_core::{args, typed_call, AbiFn, Engine};

/// `__use_sse2_mathfcns` (`01270a64`).
const USE_SSE2_MATHFCNS: u32 = 0x0127_0a64;
/// `MXCSR` as the game runs with it: every exception masked.
const MXCSR: u32 = 0x1f80;
/// `ceil`'s SSE2 constants: the shift base (`0x433`), the 1.0 mask, zero, the exponent mask
/// (`0x7ff`) and -0.0.
const CEIL_SHIFT_BASE: u32 = 0x010f_2000;
const CEIL_ONE_MASK: u32 = 0x010f_1ff0;
const CEIL_ZERO: u32 = 0x010f_2010;
const CEIL_EXPONENT_MASK: u32 = 0x010f_2020;
const CEIL_MINUS_ZERO: u32 = 0x010f_2030;
/// The control word `ceil`'s x87 body loads (round up) and the double 1.0 it adds to an infinity
/// or NaN for its error report.
const CEIL_CONTROL_WORD: u32 = 0x011c_278c;
const ONE_DOUBLE: u32 = 0x0101_2070;
/// `ceil`'s function code in its error reports, and its error code for `___libm_error_support`.
const CEIL_CODE: u32 = 0xc;
const CEIL_ERROR: u32 = 0x3ec;
/// `__sptype`, `__handle_qnan1`, `__except1` and `___libm_error_support`.
const SPTYPE: u32 = 0x00ed_5981;
const HANDLE_QNAN1: u32 = 0x00ed_5837;
const EXCEPT1: u32 = 0x00ed_588c;
const LIBM_ERROR_SUPPORT: u32 = 0x00ed_429f;
/// `_CIasin`'s x87 body (`ZF`, `EAX`, `ST0` and the stored double).
const ASIN_X87: u32 = 0x00ec_96a8;

/// Whether the SSE2 math bodies run: `__use_sse2_mathfcns` set, `MXCSR` and the x87 control word
/// with every exception masked (the entries' three tests, in order).
fn sse2_math_available(e: &mut Engine) -> bool {
    e.global::<u32>(USE_SSE2_MATHFCNS) != 0
        && MXCSR & 0x1f80 == 0x1f80
        && x87_control_word(e) & 0x7f == 0x7f
}

// Typed from 00ec9e10
/// `ceil`, cdecl, the double on the stack, `ST0` out: the SSE2 body when [`sse2_math_available`],
/// else the x87 body.
pub fn ceil(e: &mut Engine, x: f64) -> f64 {
    if sse2_math_available(e) {
        ceil_sse2(e, x)
    } else {
        ceil_x87(e, x)
    }
}

/// `ceil`'s SSE2 body (`00ec9e50`): integer shifts on the bits, by `0x433 - exponent` (`PSUBD` on
/// each dword; `PSRLQ` and `PSLLQ` by a count above 63 clear the lane). A positive value below 1
/// gives 1.0 (+0 stays +0); up to the exponent `0x432` the fraction is cleared and 1.0 added when that
/// lowered the value. A negative value above -1 gives -0; up to `0xc32` the fraction is cleared.
/// Beyond, the value as it is, a NaN first reported.
fn ceil_sse2(e: &mut Engine, x: f64) -> f64 {
    let bits = x.to_bits();
    let base = e.mem.u64(CEIL_SHIFT_BASE);
    let shifted = bits >> 52;
    let sign_and_exponent = signed(low_word(shifted));
    let exponent = shifted & e.mem.u64(CEIL_EXPONENT_MASK);
    let (base_low, base_high) = words(base);
    let (exponent_low, exponent_high) = words(exponent);
    let count = u64::from(base_low.wrapping_sub(exponent_low))
        | (u64::from(base_high.wrapping_sub(exponent_high)) << 32);
    let truncated = if count > 63 {
        0
    } else {
        (bits >> count) << count
    };
    let one = e.mem.u64(CEIL_ONE_MASK);
    if sign_and_exponent & 0x800 == 0 {
        if sign_and_exponent < 0x3ff {
            let above_zero = x > f64::from_bits(e.mem.u64(CEIL_ZERO));
            return x87_load64(if above_zero { one } else { 0 });
        }
        if sign_and_exponent > 0x432 {
            return ceil_out_of_range(e, x);
        }
        let addend = if x > f64::from_bits(truncated) {
            one
        } else {
            0
        };
        let sum = f64::from_bits(truncated) + f64::from_bits(addend);
        return x87_load64(sum.to_bits());
    }
    if sign_and_exponent < 0xbff {
        return x87_load64(e.mem.u64(CEIL_MINUS_ZERO));
    }
    if sign_and_exponent > 0xc32 {
        return ceil_out_of_range(e, x);
    }
    x87_load64(truncated)
}

/// `ceil`'s SSE2 exit above the exponent `0x432` (`00ec9ea3`): a number as it is (`FLD` of its
/// slot); a NaN given to `___libm_error_support` with its slot for all three pointers and 0x3ec, then
/// the slot loaded.
fn ceil_out_of_range(e: &mut Engine, x: f64) -> f64 {
    if !x.is_nan() {
        return x87_load64(x.to_bits());
    }
    e.with_stack(8, |e, slot| {
        e.mem.set_u64(slot.addr(), x.to_bits());
        e.call(LIBM_ERROR_SUPPORT, &args![slot, slot, slot, CEIL_ERROR]);
        x87_load64(e.mem.u64(slot.addr()))
    })
}

/// `ceil`'s x87 body (`00ed969d`): `_ctrlfp` loads the round-up word (`011c278c`), keeping the old
/// one. The exponent is the top word's `& 0x7ff0`. A finite value goes to `__frnd` as `FLD`/`FSTP`
/// copy it; the old word is put back and the rounded value answered when it equals the argument or
/// the old word masks the precision exception (bit 5), else the inexact result is reported through
/// `__except1` (operation 0x10). An infinity or NaN goes to `__sptype` as copied (a signalling NaN
/// quiet, so class 3): classes 1 and 2 put the old word back and answer the value (`FLD`), class 3 is
/// `__handle_qnan1`, any other `__except1` operation 8 with the value plus 1.0.
fn ceil_x87(e: &mut Engine, x: f64) -> f64 {
    let round_up = e.mem.u32(CEIL_CONTROL_WORD);
    let old = unsigned(typed_call!(
        leaf::FAMILY,
        0x00ed_5abb,
        leaf::ctrlfp(e, round_up, 0xffffu32)
    ));
    let bits = x.to_bits();
    let (low, high) = words(x87_load64(bits).to_bits());
    if low_word(bits >> 48) & 0x7ff0 == 0x7ff0 {
        let class = signed(e.call(SPTYPE, &args![low, high]).u32());
        if class > 0 && class <= 2 {
            typed_call!(leaf::FAMILY, 0x00ed_5abb, leaf::ctrlfp(e, old, 0xffffu32));
            return x87_load64(bits);
        }
        if class == 3 {
            return e
                .call(HANDLE_QNAN1, &args![CEIL_CODE, low, high, old])
                .f64();
        }
        let one = f64::from_bits(e.mem.u64(ONE_DOUBLE));
        let (sum_low, sum_high) = words(x87_add(x87_load64(bits), one).to_bits());
        return e
            .call(
                EXCEPT1,
                &args![8u32, CEIL_CODE, low, high, sum_low, sum_high, old],
            )
            .f64();
    }
    let rounded: f64 = typed_call!(
        FAMILY,
        0x00ee_23bc,
        super::crt_c::frnd(e, f64::from_bits(u64::from(low) | u64::from(high) << 32))
    );
    if x87_load64(bits) == rounded || old & 0x20 != 0 {
        typed_call!(leaf::FAMILY, 0x00ed_5abb, leaf::ctrlfp(e, old, 0xffffu32));
        return rounded;
    }
    let (rounded_low, rounded_high) = words(rounded.to_bits());
    e.call(
        EXCEPT1,
        &args![
            0x10u32,
            CEIL_CODE,
            low,
            high,
            rounded_low,
            rounded_high,
            old
        ],
    )
    .f64()
}

// Typed from 00ec9650
/// `_CIasin`, `ST0` in and out: the SSE2 body (`00ed7720`) when [`sse2_math_available`]; otherwise
/// the value stored on the stack (`FST`, a signalling NaN quiet, as the register holds it), its
/// exponent test (`00ed2808`, which leaves `ZF` set when the exponent is all ones) and the x87 body
/// (`00ec96a8`).
pub fn ci_asin(e: &mut Engine, st0: f64) -> f64 {
    if sse2_math_available(e) {
        return typed_call!(
            FAMILY,
            0x00ed_7720,
            super::crt_d::asin_sse2_register(e, st0)
        );
    }
    let st0 = x87_load64(st0.to_bits());
    let (low, high) = words(st0.to_bits());
    let eax = typed_call!(
        leaf::FAMILY,
        0x00ed_2808,
        leaf::double_exponent(e, low, high)
    );
    let zf = high & 0x7ff0_0000 == 0x7ff0_0000;
    e.call(ASIN_X87, &args![zf, eax, st0, low, high]).f64()
}

// Typed from 00ecc4f0
/// `__aulldvrm` (`RET 0x10`), two 64-bit stack arguments as four words: the unsigned quotient in
/// `EDX:EAX`. The exe divides in two `DIV`s by a divisor below 2^32, else shifts both until the
/// divisor fits and corrects the estimate down by one: the exact quotient either way. Its remainder
/// in `EBX:ECX` is not carried by the uniform form. A zero divisor faults (`DIV`).
pub fn aulldvrm_entry(_e: &mut Engine, stack: &[u32]) -> Ret {
    let dividend = u64::from(stack[0]) | u64::from(stack[1]) << 32;
    let divisor = u64::from(stack[2]) | u64::from(stack[3]) << 32;
    (dividend / divisor).into_ret()
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        engine_core::entry!(0x00ec_9e10, ceil(f64) -> f64),
        engine_core::entry!(0x00ec_9650, ci_asin(f64) -> f64),
        (0x00ec_c4f0, aulldvrm_entry as AbiFn),
    ]
}
