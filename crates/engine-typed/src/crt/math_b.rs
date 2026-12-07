//! The C runtime's x87 maths machinery that `math.rs` and the other maths routines reach by
//! address: the SSE2 switches' start-up (`00ed1989`, `00ed454f`, `__get_sse2_info` and its
//! operating-system probe), `floor`'s x87 body with the error reports it and `fabs` end in
//! (`__sptype`, `__handle_qnan1`, `__except1`, `__umatherr`), `___libm_error_support`, `atan`'s
//! SSE2 core, the x87 bodies' `2^x` and exits (`00ed2780`, `00ed281e`, `00ed2869`, `00ed2720`),
//! and the two-operand half of the descriptor dispatch: `__cintrindisp2` (`00ed6070`, which
//! `_CIfmod` and `_CIatan2` jump to), `__trandisp2` (`00ed25b7`) and the NaN and indefinite
//! handlers (`00ed2662` .. `00ed2709`).
//!
//! **Floats.** Every thread runs these ([`super::CRT`]'s `Threads::Both`): the x87 code keeps the
//! register stack at full width ([`Fpu`]) and rounds through [`engine_core::x87`]'s exact helpers,
//! under the running control word; `atan`'s SSE2 core computes IEEE double lanes, as `MXCSR`
//! `0x1f80` rounds them. Of the x87 status word the helpers keep the precision flag, which the exits
//! read, as in the translation.
//!
//! **The dispatch.** `__cintrindisp2` and `__trandisp2` run on the dispatcher's frame
//! ([`Dispatch`]), with the classification, the handlers and the tail of [`super::math_c`]. This
//! part's handlers run there too ([`nan_plus_one_in`] and the others); they have no uniform form in
//! the exe, so each is also registered with a frame of its own (the error kind in `EAX`), as the
//! translation registers them.
//!
//! Every call the exe makes is still made, by `typed_call!` where the callee is the family's.

use super::crt_c::{
    double_operand, ext_of_double, fcom_ah, load_double, load_extended, m128, op_add, op_div,
    op_mul, op_sub, sse_lane, Fpu, Xmm,
};
use super::math::{restore_control_word, EaxSt0};
use super::math_c::{
    dispatch_tail_in, handler_answer, handler_frame, trandisp, with_dispatch, Dispatch,
};
use super::{low_byte, low_half, low_word, signed, unsigned, words, FAMILY, SSE2_AVAILABLE};
use engine_core::typed::leaf;
use engine_core::units::crt::set_x87_control_word;
use engine_core::x87::{
    x87_add, x87_f2xm1, x87_fabs, x87_fadd, x87_fchs, x87_fmul, x87_frndint, x87_fscale, x87_fsub,
    x87_load64, x87_mul, x87_precision_flag, X87Ext,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// The control word every x87 exit compares with.
const PLAIN_CONTROL_WORD: u16 = 0x027f;
/// The global `__handle_qnan1`, `__except1` and `__cintrindisp2` test (`011c2b60`): nonzero skips
/// `_umatherr` (and the dispatcher's early store of its arguments).
const MATHERR_SKIP: u32 = 0x011c_2b60;
/// `__use_sse2_mathfcns` (`01270a64`).
const USE_SSE2_MATHFCNS: u32 = 0x0127_0a64;
/// `EDOM` and `ERANGE`.
const EDOM: u32 = 0x21;
const ERANGE: u32 = 0x22;

/// The platform's answers `__get_sse2_info` reads (see the translation's `EFLAGS_ID_TEST`): the
/// `ID` flag test (`EAX` the change), and `CPUID` leaves 0 and 1 (cdecl: the leaf and four words
/// `EAX`, `EBX`, `ECX`, `EDX` to write).
const EFLAGS_ID_TEST: u32 = 0x00ed_193c;
const CPUID_LEAF_0: u32 = 0x00ed_1951;
const CPUID_LEAF_1: u32 = 0x00ed_1964;
/// `CPUID` leaf 1, `EDX` bit 26: SSE2.
const CPUID_1_EDX_SSE2: u32 = 0x0400_0000;

/// `floor`'s x87 body: its round-down control word (`011c2408`), the double 1.0 an infinity or
/// NaN gets added for its report (`01012070`) and its function code.
const FLOOR_CONTROL_WORD: u32 = 0x011c_2408;
const ONE_DOUBLE: u32 = 0x0101_2070;
const FLOOR_CODE: u32 = 0xb;
/// `_umatherr`'s 0x1d (function code, name) pairs (`011c2410`).
const MATHERR_NAMES: u32 = 0x011c_2410;
/// The user `_matherr` flag `___libm_error_support` tests (`012704a4`) and the encoded pointer
/// it then decodes (`01270a68`) with `__decode_pointer` (`00ed0f92`); the default `_matherr`.
const USER_MATHERR_SET: u32 = 0x0127_04a4;
const USER_MATHERR: u32 = 0x0127_0a68;
const DECODE_POINTER: u32 = 0x00ed_0f92;
const DEFAULT_MATHERR: u32 = 0x00ee_0a3a;

/// The double `00ed2662` adds to a signalling NaN (`011c1d14`) and the extended indefinite NaN
/// (`011c1d00`).
const DISPATCH_NAN_ADDEND: u32 = 0x011c_1d14;
const INDEFINITE: u32 = 0x011c_1d00;
/// `00ed2869`'s scalings, and the operation its reports take the two-argument form for (`pow`).
const RANGE_UNDERFLOW: Scaling = Scaling {
    scale: 0x010f_2abc,
    bound: 0x010f_2aac,
    factor: 0x010f_2acc,
};
const RANGE_OVERFLOW: Scaling = Scaling {
    scale: 0x010f_2ab4,
    bound: 0x010f_2aa4,
    factor: 0x010f_2ac4,
};
const POW_OPERATION: u32 = 0x1d;

/// A scaling of an underflowed or overflowed result: `FSCALE` by the double at `scale`, then a
/// multiplication by the double at `factor` when the magnitude is beyond the double at `bound`.
pub(super) struct Scaling {
    pub(super) scale: u32,
    pub(super) bound: u32,
    pub(super) factor: u32,
}

/// `ST0` scaled as `scaling` says (`FLD scale; FXCH; FSCALE; FSTP ST1`, then `FLD ST0; FABS;
/// FCOMP bound`): an underflow multiplied when below the bound (`JAE` skips), an overflow when
/// above it and ordered (`JBE` skips).
pub(super) fn scale_result(e: &Engine, fpu: &mut Fpu, scaling: &Scaling, underflow: bool) {
    let scaled = x87_fscale(fpu.st(0), load_double(e, scaling.scale));
    fpu.set(0, scaled);
    let ah = fcom_ah(x87_fabs(scaled), double_operand(e, scaling.bound));
    let multiply = if underflow {
        ah & 0x01 != 0
    } else {
        ah & 0x41 == 0
    };
    if multiply {
        fpu.set(0, x87_fmul(scaled, double_operand(e, scaling.factor)));
    }
}

/// `errno` set through `_errno`.
fn store_errno(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
    e.mem.set_u32(slot.addr(), code);
}

/// `_ctrlfp(word, 0xffff)`: the old word, as `EAX` holds it.
fn ctrlfp(e: &mut Engine, word: u32) -> u32 {
    unsigned(typed_call!(
        leaf::FAMILY,
        0x00ed_5abb,
        leaf::ctrlfp(e, word, 0xffffu32)
    ))
}

// ---- The SSE2 switches ----

// Typed from 00ed18d7
/// The operating-system SSE probe (no Ghidra name): under `__try` it runs `MOVAPD XMM0, XMM1` and
/// answers 1. The engine runs every SSE instruction, so that one raises nothing, and the
/// `__except` filter and handler (an access violation or illegal instruction answering 0) are
/// never reached.
pub fn os_sse_probe(_e: &mut Engine) -> u32 {
    1
}

// Typed from 00ed1927
/// `__get_sse2_info`, cdecl: 1 when the processor has SSE2 (`CPUID` leaf 1, `EDX` bit 26) and the
/// probe `00ed18d7` answers nonzero, else 0. Its frame (`EBP-0x18..EBP-4`, three words cleared
/// first) takes both leaves' registers when the `ID` flag test shows a change; without one neither
/// leaf runs. The platform answers each test at its exe address, given the frame's four words
/// after the frame.
pub fn get_sse2_info(e: &mut Engine) -> u32 {
    e.with_stack(0x28, |e, block| {
        let frame = block.addr();
        let regs = frame + 0x18;
        e.mem.set_u32(frame + 0x14, 0);
        e.mem.set_u32(frame + 0xc, 0);
        e.mem.set_u32(frame + 0x10, 0);
        if e.call(EFLAGS_ID_TEST, &args![]).u32() != 0 {
            e.call(CPUID_LEAF_0, &args![0u32, regs]);
            let (eax, ebx, ecx, edx) = (
                e.mem.u32(regs),
                e.mem.u32(regs + 4),
                e.mem.u32(regs + 8),
                e.mem.u32(regs + 0xc),
            );
            e.mem.set_u32(frame + 0xc, eax);
            e.mem.set_u32(frame, ebx);
            e.mem.set_u32(frame + 4, edx);
            e.mem.set_u32(frame + 8, ecx);
            e.call(CPUID_LEAF_1, &args![1u32, regs]);
            let (eax, edx) = (e.mem.u32(regs), e.mem.u32(regs + 0xc));
            e.mem.set_u32(frame + 0x14, edx);
            e.mem.set_u32(frame + 0x10, eax);
        }
        if e.mem.u32(frame + 0x14) & CPUID_1_EDX_SSE2 == 0 {
            return 0;
        }
        let probe: u32 = typed_call!(FAMILY, 0x00ed_18d7, os_sse_probe(e));
        u32::from(probe != 0)
    })
}

// Typed from 00ed1989
/// The C initializer of `__sse2_available` (`01270a6c`): `__get_sse2_info`'s answer stored there,
/// and 0 answered so `_initterm_e` goes on.
pub fn init_sse2_available(e: &mut Engine) -> u32 {
    let available: u32 = typed_call!(FAMILY, 0x00ed_1927, get_sse2_info(e));
    e.set_global(SSE2_AVAILABLE, available);
    0
}

// Typed from 00ed454f
/// The C initializer of `__use_sse2_mathfcns` (`01270a64`): cleared, then `__get_sse2_info`'s
/// answer stored there; 0 answered.
pub fn init_use_sse2_mathfcns(e: &mut Engine) -> u32 {
    e.set_global(USE_SSE2_MATHFCNS, 0u32);
    let available: u32 = typed_call!(FAMILY, 0x00ed_1927, get_sse2_info(e));
    e.set_global(USE_SSE2_MATHFCNS, available);
    0
}

// ---- The descriptor dispatch, two operands ----

// Typed from 00ed6070
/// `__cintrindisp2`, `EDX` the descriptor, the arguments in `ST1` (the first) and `ST0`: the
/// control word saved; unless the global at `011c2b60` is set both are stored into the
/// `_exception` (`FXCH; FST; FXCH; FST`); `__trandisp2`; flag bits 0 and 1 set; the tail.
pub fn cintrindisp2(e: &mut Engine, descriptor: u32, st1: f64, st0: f64) -> f64 {
    with_dispatch(e, descriptor, |e, d| {
        let (y, x) = (X87Ext::load64(st1), X87Ext::load64(st0));
        if e.global::<u32>(MATHERR_SKIP) == 0 {
            e.mem.set_u64(d.exception + 8, y.store64().to_bits());
            e.mem.set_u64(d.exception + 0x10, x.store64().to_bits());
        }
        d.fpu.push(y);
        d.fpu.push(x);
        trandisp(e, d, true);
        d.flags |= 3;
        dispatch_tail_in(e, d, &[st1, st0]).store64()
    })
}

// Typed from 00ed25b7
/// `__trandisp2`: the dispatch control word, the two operands' classes and the handler of the
/// descriptor's table. The registered form takes the descriptor, `ST1` and `ST0` (as `FLD`
/// leaves them) and answers `ST0`; it has no tail, so the error kind a handler sets is not
/// reported, and the saved word is loaded back as the tail does when nothing is.
pub fn trandisp2(e: &mut Engine, descriptor: u32, st1: f64, st0: f64) -> f64 {
    let mut d = Dispatch::new(e, descriptor, 0);
    d.fpu.push(X87Ext::load64(st1));
    d.fpu.push(X87Ext::load64(st0));
    trandisp(e, &mut d, true);
    set_x87_control_word(e, d.saved);
    d.fpu.pop().store64()
}

/// A handler's registered form: its frame with the error kind `kind` (the low byte) and the stack
/// `st` (`ST0` last, each taken exactly); the error kind in `EAX` and `ST0` afterwards.
fn handler_form(
    e: &mut Engine,
    kind: u32,
    st: &[f64],
    handler: impl FnOnce(&Engine, &mut Dispatch),
) -> EaxSt0 {
    let mut d = handler_frame(e, 0, st);
    d.kind = low_byte(kind);
    handler(e, &mut d);
    handler_answer(&d)
}

/// Whether an extended NaN is quiet (`TEST byte ptr [EBP-0x97], 0x40` after `FSTP tbyte`:
/// significand bit 62).
fn quiet(x: X87Ext) -> bool {
    x.significand() & (1 << 62) != 0
}

/// `FADDP ST1, ST0`: `ST1 + ST0`, popped.
fn add_pop(fpu: &mut Fpu) {
    let top = fpu.pop();
    let sum = x87_fadd(fpu.st(0), top);
    fpu.set(0, sum);
}

/// `00ed2662` on the dispatcher's frame ([`nan_plus_one`]).
pub(super) fn nan_plus_one_in(e: &Engine, d: &mut Dispatch) {
    if quiet(d.fpu.st(0)) {
        d.kind = 7;
    } else {
        d.kind = 1;
        let sum = x87_fadd(d.fpu.st(0), double_operand(e, DISPATCH_NAN_ADDEND));
        d.fpu.set(0, sum);
    }
}

// Typed from 00ed2662
/// A handler (`exp`'s for a NaN): a quiet NaN sets the error kind 7 and is left; a signalling one
/// sets it to 1 and gets the double at `011c1d14` added (`FADD qword`, which quiets it). Registered
/// with `ST0`; the error kind in `EAX`.
pub fn nan_plus_one(e: &mut Engine, st0: f64) -> EaxSt0 {
    handler_form(e, 0, &[st0], nan_plus_one_in)
}

/// `00ed268d` on the dispatcher's frame ([`nan_sum_swapped`]).
pub(super) fn nan_sum_swapped_in(d: &mut Dispatch) {
    d.fpu.fxch(1);
    nan_sum_in(d);
}

// Typed from 00ed268d
/// A handler (`atan2`'s and `fmod`'s for a NaN `y`): `FXCH`, then `00ed268f`. Registered with
/// `ST0` and `ST1`; the error kind in `EAX`.
pub fn nan_sum_swapped(e: &mut Engine, st0: f64, st1: f64) -> EaxSt0 {
    handler_form(e, 0, &[st1, st0], |_, d| nan_sum_swapped_in(d))
}

/// `00ed268f` on the dispatcher's frame ([`nan_sum`]).
pub(super) fn nan_sum_in(d: &mut Dispatch) {
    d.kind = if quiet(d.fpu.st(0)) { 7 } else { 1 };
    add_pop(&mut d.fpu);
}

// Typed from 00ed268f
/// A handler (for a NaN `x`): the error kind 7 for a quiet NaN in `ST0` and 1 for a signalling
/// one, then `FADDP` (the NaN the x87 picks). Registered as [`nan_sum_swapped`].
pub fn nan_sum(e: &mut Engine, st0: f64, st1: f64) -> EaxSt0 {
    handler_form(e, 0, &[st1, st0], |_, d| nan_sum_in(d))
}

/// `00ed26b7` on the dispatcher's frame ([`nan_sum_both`]).
pub(super) fn nan_sum_both_in(d: &mut Dispatch) {
    d.kind = 1;
    if quiet(d.fpu.st(0)) {
        d.fpu.fxch(1);
        if quiet(d.fpu.st(0)) {
            d.kind = 7;
        }
    }
    add_pop(&mut d.fpu);
}

// Typed from 00ed26b7
/// A handler (for two NaNs): a quiet `ST0` has `FXCH` and the other tested too; the error kind 7
/// only when both are quiet, else 1, then `FADDP`. Registered as [`nan_sum_swapped`].
pub fn nan_sum_both(e: &mut Engine, st0: f64, st1: f64) -> EaxSt0 {
    handler_form(e, 0, &[st1, st0], |_, d| nan_sum_both_in(d))
}

/// `00ed26f6` on the dispatcher's frame ([`pop_two_indefinite`]).
pub(super) fn pop_two_indefinite_in(e: &Engine, d: &mut Dispatch) {
    d.fpu.pop();
    pop_indefinite_in(e, d);
}

// Typed from 00ed26f6
/// A handler (for two infinities): `FSTP ST0`, then `00ed26f8`. Registered with the error kind
/// before (its low byte), `ST0` and `ST1`; the error kind in `EAX`.
pub fn pop_two_indefinite(e: &mut Engine, kind: u32, st0: f64, st1: f64) -> EaxSt0 {
    handler_form(e, kind, &[st1, st0], pop_two_indefinite_in)
}

/// `00ed26f8` on the dispatcher's frame ([`pop_indefinite`]).
fn pop_indefinite_in(e: &Engine, d: &mut Dispatch) {
    d.fpu.pop();
    d.fpu.push(load_extended(e, INDEFINITE));
    if i8::from_ne_bytes([d.kind]) <= 0 {
        d.kind = 1;
    }
}

// Typed from 00ed26f8
/// A handlers' tail: the indefinite NaN (`011c1d00`) in place of `ST0`; an error kind above 0
/// (signed) is kept, otherwise `00ed2709` sets it to 1. Registered with the error kind before,
/// `ST0`.
pub fn pop_indefinite(e: &mut Engine, kind: u32, st0: f64) -> EaxSt0 {
    handler_form(e, kind, &[st0], pop_indefinite_in)
}

// Typed from 00ed2709
/// A handlers' tail: the error kind 1 (`OR CL, CL` after it sets flags no caller tests).
/// Registered with the error kind afterwards in `EAX`.
pub fn kind_one(_e: &mut Engine) -> u32 {
    1
}

// ---- The x87 bodies' helpers and exits ----

/// `2^x` as `00ed2780` computes it on the register: `n = FRNDINT(x)` (the control word's
/// rounding), `F2XM1` of `-(n - x)` plus 1, scaled by `n`.
pub(super) fn two_to(x: X87Ext) -> X87Ext {
    let n = x87_frndint(x);
    let fraction = x87_fchs(x87_fsub(n, x));
    let power = x87_fadd(x87_f2xm1(fraction), X87Ext::load64(1.0));
    x87_fscale(power, n)
}

// Typed from 00ed2780
/// `2^ST0`, register in and out ([`two_to`]). Registered with `ST0` taken exactly, `ST0` rounded
/// to a double.
pub fn two_to_st0(_e: &mut Engine, st0: f64) -> f64 {
    two_to(ext_of_double(st0.to_bits())).store64()
}

// Typed from 00ed281e
/// The bodies' fast exit, the saved control word on the stack: loaded back unless it is
/// `0x027f`; `ST0` returned.
pub fn fast_exit(e: &mut Engine, st0: f64, saved: u32) -> f64 {
    restore_control_word(e, low_half(saved));
    st0
}

/// `00ed2869` on the register `result` as the FPU holds it ([`range_exit`]); the register it
/// leaves.
pub(super) fn range_exit_in(
    e: &mut Engine,
    name: u32,
    operation: u32,
    result: X87Ext,
    saved: u16,
    first: f64,
    second: f64,
) -> X87Ext {
    let mut fpu = Fpu::with(result);
    let exponent = low_word(fpu.st(0).store64().to_bits() >> 32) & 0x7ff0_0000;
    let kind = if exponent == 0 {
        scale_result(e, &mut fpu, &RANGE_UNDERFLOW, true);
        4u32
    } else if exponent == 0x7ff0_0000 {
        scale_result(e, &mut fpu, &RANGE_OVERFLOW, false);
        3
    } else {
        if saved == PLAIN_CONTROL_WORD {
            return fpu.pop();
        }
        if saved & 0x20 != 0 || !x87_precision_flag() {
            set_x87_control_word(e, saved);
            return fpu.pop();
        }
        8
    };
    let result = fpu.pop().store64();
    let reported: f64 = if operation == POW_OPERATION {
        typed_call!(
            FAMILY,
            0x00ed_2720,
            start_two_arg_error_handling(
                e,
                kind,
                name,
                operation,
                result,
                u32::from(saved),
                0u32,
                first,
                second
            )
        )
    } else {
        let (low, high) = words(first.to_bits());
        typed_call!(
            FAMILY,
            0x00ed_2737,
            super::math::start_one_arg_error_handling(
                e,
                kind,
                name,
                operation,
                result,
                u32::from(saved),
                0u32,
                low,
                high
            )
        )
    };
    X87Ext::load64(reported)
}

// Typed from 00ed2869
/// The exit that checks the result's range, `ECX` the name, `EDX` the operation, `ST0` the
/// result, then the saved control word, the body caller's return address and the argument
/// doubles. The result stored as a double: an exponent of zero is scaled (`010f2abc`, below
/// `010f2aac` times `010f2acc`) and reported as type 4; all ones scaled (`010f2ab4`, above
/// `010f2aa4` times `010f2ac4`) and reported as type 3. Any other: `0x027f` returns it; the
/// precision exception masked in the saved word, or unmasked with the status word's precision flag
/// clear (`FSTSW AX; AND AX, 0x20` at `00ed2894`), loads the word back and returns it; unmasked and
/// raised, it is reported as type 8. A report goes to `00ed2720` for `pow`'s operation
/// 0x1d, else to `__startOneArgErrorHandling` with the first argument.
#[allow(clippy::too_many_arguments)]
pub fn range_exit(
    e: &mut Engine,
    name: u32,
    operation: u32,
    st0: f64,
    saved: u32,
    _return_address: u32,
    first: f64,
    second: f64,
) -> f64 {
    let result = ext_of_double(st0.to_bits());
    range_exit_in(e, name, operation, result, low_half(saved), first, second).store64()
}

// Typed from 00ed2720
/// The two-argument form of `__startOneArgErrorHandling`: `EAX` the type, `ECX` the name, `EDX`
/// the operation, `ST0` the result, then the saved control word, the return address and the two
/// arguments. The `_exception` (type, name, both arguments, the result stored as a double),
/// `__87except(operation, &exception, &saved)`, its result loaded and the saved word loaded back
/// unless `0x027f`.
#[allow(clippy::too_many_arguments)]
pub fn start_two_arg_error_handling(
    e: &mut Engine,
    kind: u32,
    name: u32,
    operation: u32,
    st0: f64,
    saved: u32,
    _return_address: u32,
    first: f64,
    second: f64,
) -> f64 {
    e.with_stack(0x24, |e, frame| {
        let exception = frame.addr();
        let slot = exception + 0x20;
        e.mem.set_u16(slot, low_half(saved));
        e.mem.set_u32(exception, kind);
        e.mem
            .set_u64(exception + 0x18, x87_load64(st0.to_bits()).to_bits());
        e.mem.set_u32(exception + 4, name);
        e.mem.set_u64(exception + 8, first.to_bits());
        e.mem.set_u64(exception + 0x10, second.to_bits());
        typed_call!(
            FAMILY,
            0x00ee_1b04,
            super::math::except_87(e, operation, Ptr::new(exception), Ptr::new(slot))
        );
        let back = x87_load64(e.mem.u64(exception + 0x18));
        let word = e.mem.u16(slot);
        restore_control_word(e, word);
        back
    })
}

// ---- floor's x87 body and the error reports ----

// Typed from 00ed4563
/// `floor`'s x87 body, cdecl, the double on the stack, `ST0` out: the round-down word (`011c2408`)
/// loaded through `_ctrlfp`, the old one kept. An exponent of all ones goes to `__sptype` with the
/// argument as `FLD`/`FSTP` copy it (a signalling NaN quiet): the infinities put the old word back
/// and return the argument, a quiet NaN is `__handle_qnan1(0xb, x, old)`, any other class
/// `__except1(8, 0xb, x, x + 1.0, old)`. A finite value is rounded by `__frnd`; equal to the
/// argument, or with the precision exception masked in the old word, the old word goes back and
/// the rounded value is returned, otherwise it goes to `__except1(0x10, 0xb, x, rounded, old)`.
pub fn floor_x87(e: &mut Engine, x: f64) -> f64 {
    let round_down = e.mem.u32(FLOOR_CONTROL_WORD);
    let old = ctrlfp(e, round_down);
    let bits = x.to_bits();
    let pushed = x87_load64(bits);
    if low_word(bits >> 48) & 0x7ff0 == 0x7ff0 {
        let (low, high) = words(pushed.to_bits());
        let class: i32 = typed_call!(FAMILY, 0x00ed_5981, sptype(e, low, high));
        if class > 0 && class <= 2 {
            ctrlfp(e, old);
            return x87_load64(bits);
        }
        if class == 3 {
            return typed_call!(
                FAMILY,
                0x00ed_5837,
                handle_qnan1(e, FLOOR_CODE, pushed, old)
            );
        }
        let one = f64::from_bits(e.mem.u64(ONE_DOUBLE));
        let sum = x87_add(x87_load64(bits), one);
        return typed_call!(
            FAMILY,
            0x00ed_588c,
            except1(e, 8u32, FLOOR_CODE, pushed, sum, old)
        );
    }
    let rounded: f64 = typed_call!(FAMILY, 0x00ee_23bc, super::crt_c::frnd(e, pushed));
    if x87_load64(bits) == rounded || old & 0x20 != 0 {
        ctrlfp(e, old);
        return x87_load64(rounded.to_bits());
    }
    typed_call!(
        FAMILY,
        0x00ed_588c,
        except1(e, 0x10u32, FLOOR_CODE, pushed, rounded, old)
    )
}

// Typed from 00ed5981
/// `__sptype`, cdecl, a double as two words: 1 for +infinity, 2 for -infinity, 3 for a quiet NaN
/// (top word `& 0x7ff8 == 0x7ff8`), 4 for a signalling one (`0x7ff0` with fraction bits set),
/// else 0.
pub fn sptype(_e: &mut Engine, low: u32, high: u32) -> i32 {
    if low == 0 && (high == 0x7ff0_0000 || high == 0xfff0_0000) {
        return if high == 0x7ff0_0000 { 1 } else { 2 };
    }
    let top = (high >> 16) & 0x7ff8;
    if top == 0x7ff8 {
        3
    } else if top == 0x7ff0 && (high & 0x7_ffff != 0 || low != 0) {
        4
    } else {
        0
    }
}

// Typed from 00ed5837
/// `__handle_qnan1`, cdecl: (function code, the double, the control word to restore), `ST0` out.
/// With the global at `011c2b60` clear, `_umatherr(1, code, x, 0.0, x, cw)` (`x` as `FLD`/`FSTP`
/// copy it); otherwise `errno` `EDOM`, the word restored and `x` returned.
pub fn handle_qnan1(e: &mut Engine, code: u32, x: f64, control: u32) -> f64 {
    if e.global::<u32>(MATHERR_SKIP) == 0 {
        let copy = x87_load64(x.to_bits());
        return typed_call!(
            FAMILY,
            0x00ed_5797,
            umatherr(e, 1u32, code, copy, 0.0f64, copy, control)
        );
    }
    store_errno(e, EDOM);
    ctrlfp(e, control);
    x87_load64(x.to_bits())
}

// Typed from 00ed588c
/// `__except1`, cdecl: (operation flags, function code, argument, result, control word), `ST0`
/// out. `__handle_exc(flags, &result, cw)`; unhandled, the 0x80-byte local's word at +0x40 loses
/// bit 0 and `__raise_exc(&local, &cw, flags, code, &argument, &result)` runs. Then
/// `__errcode(flags)`: with the global at `011c2b60` clear and a nonzero type the answer is
/// `_umatherr(type, code, argument, 0.0, result, cw)`; otherwise `__set_errno_from_matherr(type)`,
/// the word restored and the result returned. The `/GS` cookie check is left out, as in the
/// translation.
pub fn except1(
    e: &mut Engine,
    flags: u32,
    code: u32,
    argument: f64,
    result: f64,
    control: u32,
) -> f64 {
    e.with_stack(0x98, |e, block| {
        let local = block.addr();
        let argument_at = local + 0x80;
        let result_at = local + 0x88;
        let control_at = local + 0x90;
        e.mem.set_u64(argument_at, argument.to_bits());
        e.mem.set_u64(result_at, result.to_bits());
        e.mem.set_u32(control_at, control);
        let word = e.mem.u32(control_at);
        let handled: i32 = typed_call!(
            FAMILY,
            0x00ed_5554,
            super::math::handle_exc(e, flags, Ptr::new(result_at), word)
        );
        if handled == 0 {
            let field = e.mem.u32(local + 0x40);
            e.mem.set_u32(local + 0x40, field & !1);
            let _: u32 = typed_call!(
                FAMILY,
                0x00ed_5531,
                super::math::raise_exc(e, local, control_at, flags, code, argument_at, result_at)
            );
        }
        let error: i32 = typed_call!(FAMILY, 0x00ed_5763, super::math::errcode(e, flags));
        if e.global::<u32>(MATHERR_SKIP) == 0 && error != 0 {
            let word = e.mem.u32(control_at);
            let result_copy = x87_load64(e.mem.u64(result_at));
            let argument_copy = x87_load64(e.mem.u64(argument_at));
            return typed_call!(
                FAMILY,
                0x00ed_5797,
                umatherr(
                    e,
                    unsigned(error),
                    code,
                    argument_copy,
                    0.0f64,
                    result_copy,
                    word
                )
            );
        }
        typed_call!(
            FAMILY,
            0x00ed_5736,
            super::math::set_errno_from_matherr(e, error)
        );
        let word = e.mem.u32(control_at);
        ctrlfp(e, word);
        x87_load64(e.mem.u64(result_at))
    })
}

// Typed from 00ed5797
/// `__umatherr`, cdecl: (type, function code, argument 1, argument 2, result, control word),
/// `ST0` out. The code's name from the 0x1d pairs at `011c2410`. Without one: the word restored,
/// `__set_errno_from_matherr(type)` and the result. With one: an `_exception` (type, name, the
/// three doubles), the word restored, `_matherr` (`00ee0a3a`), and on its 0
/// `__set_errno_from_matherr(type)`; the `_exception`'s result.
pub fn umatherr(
    e: &mut Engine,
    kind: u32,
    code: u32,
    argument1: f64,
    argument2: f64,
    result: f64,
    control: u32,
) -> f64 {
    let name = (0..0x1d)
        .map(|i| MATHERR_NAMES + 8 * i)
        .find(|&at| e.mem.u32(at) == code)
        .map_or(0, |at| e.mem.u32(at + 4));
    if name == 0 {
        ctrlfp(e, control);
        typed_call!(
            FAMILY,
            0x00ed_5736,
            super::math::set_errno_from_matherr(e, signed(kind))
        );
        return x87_load64(result.to_bits());
    }
    e.with_stack(0x20, |e, exception| {
        let at = exception.addr();
        e.mem.set_u32(at, kind);
        e.mem.set_u32(at + 4, name);
        e.mem.set_u64(at + 8, argument1.to_bits());
        e.mem.set_u64(at + 0x10, argument2.to_bits());
        e.mem.set_u64(at + 0x18, result.to_bits());
        ctrlfp(e, control);
        let answer: u32 = typed_call!(
            FAMILY,
            0x00ee_0a3a,
            super::math::default_matherr(e, exception)
        );
        if answer == 0 {
            typed_call!(
                FAMILY,
                0x00ed_5736,
                super::math::set_errno_from_matherr(e, signed(kind))
            );
        }
        x87_load64(e.mem.u64(at + 0x18))
    })
}

/// How `___libm_error_support` reports an error code: the `_exception`'s type and name, and
/// `errno`'s code when the handler answers 0 (none for an underflow).
#[derive(Clone, Copy)]
enum Report {
    /// The type given; `ERANGE`.
    Range(u32, u32),
    /// Type 4; no `errno`.
    Underflow(u32),
    /// Type 1; `EDOM`.
    Domain(u32),
    /// The result becomes argument 1 first, then as `Domain`.
    CopyDomain(u32),
    /// The result becomes argument 1 times +0 first, then as `Domain`.
    ZeroDomain(u32),
    /// The result becomes 1.0, no report.
    One,
    /// Nothing.
    Nothing,
}

/// `___libm_error_support`'s dispatch on the error code (signed compares and the jump table at
/// `00ed451b` for 1000..1012).
fn libm_report(code: i32) -> Report {
    match code {
        0xa6 => Report::Range(3, 0x010f_3184),
        2 => Report::Range(2, 0x010f_319c),
        3 => Report::Domain(0x010f_319c),
        8 => Report::Range(2, 0x010f_31a0),
        9 => Report::Domain(0x010f_31a0),
        14 => Report::Range(3, 0x010f_31a8),
        15 => Report::Underflow(0x010f_31a8),
        24 => Report::Range(3, 0x010f_31ac),
        0x19 => Report::Underflow(0x010f_31ac),
        0x1a => Report::One,
        0x1b => Report::Range(2, 0x010f_31ac),
        0x1c => Report::Domain(0x010f_31ac),
        0x1d => Report::CopyDomain(0x010f_31ac),
        0x3a => Report::Domain(0x010f_318c),
        0x3d => Report::Domain(0x010f_3194),
        1000 => Report::CopyDomain(0x010f_319c),
        1001 => Report::CopyDomain(0x010f_31a0),
        1002 => Report::CopyDomain(0x010f_31a8),
        1003 => Report::CopyDomain(0x010f_317c),
        1004 => Report::CopyDomain(0x0109_4408),
        1005 => Report::CopyDomain(0x0109_43f0),
        1006 => Report::Domain(0x010f_31ac),
        1007 => Report::CopyDomain(0x010f_3174),
        1008 => Report::Domain(0x010f_318c),
        1009 => Report::Domain(0x010f_3194),
        1010 => Report::ZeroDomain(0x010f_3170),
        1011 => Report::ZeroDomain(0x010f_316c),
        1012 => Report::ZeroDomain(0x010f_3168),
        _ => Report::Nothing,
    }
}

// Typed from 00ed429f
/// `___libm_error_support`, cdecl: (argument 1, argument 2, the result, error code), each double by
/// its address. The handler is the decoded user `_matherr` (`01270a68`) when `012704a4` is set,
/// else `00ee0a3a`. The code picks a report ([`libm_report`]): an `_exception` (type, name, the
/// three doubles as `FLD`/`FSTP` copy them) to the handler, `errno` set on its 0, and its result
/// stored as the result. Unknown codes change nothing; 0x1a stores 1.0.
pub fn libm_error_support(e: &mut Engine, argument1: Ptr, argument2: Ptr, result: Ptr, code: u32) {
    let handler = if e.global::<u32>(USER_MATHERR_SET) != 0 {
        let encoded = e.global::<u32>(USER_MATHERR);
        e.call(DECODE_POINTER, &args![encoded]).u32()
    } else {
        DEFAULT_MATHERR
    };
    let (first, second, out) = (argument1.addr(), argument2.addr(), result.addr());
    let (kind, name, errno_code) = match libm_report(signed(code)) {
        Report::Nothing => return,
        Report::One => {
            e.mem.set_u64(out, 1.0f64.to_bits());
            return;
        }
        Report::Range(kind, name) => (kind, name, Some(ERANGE)),
        Report::Underflow(name) => (4, name, None),
        Report::Domain(name) => (1, name, Some(EDOM)),
        Report::CopyDomain(name) => {
            let copy = x87_load64(e.mem.u64(first));
            e.mem.set_u64(out, copy.to_bits());
            (1, name, Some(EDOM))
        }
        Report::ZeroDomain(name) => {
            let product = x87_mul(x87_load64(e.mem.u64(first)), 0.0);
            e.mem.set_u64(out, product.to_bits());
            (1, name, Some(EDOM))
        }
    };
    e.with_stack(0x28, |e, exception| {
        let at = exception.addr();
        e.mem.set_u32(at, kind);
        e.mem.set_u32(at + 4, name);
        for (offset, from) in [(8, first), (0x10, second), (0x18, out)] {
            let copy = x87_load64(e.mem.u64(from));
            e.mem.set_u64(at + offset, copy.to_bits());
        }
        let answer = e.call(handler, &args![exception]).u32();
        if let (0, Some(code)) = (answer, errno_code) {
            store_errno(e, code);
        }
        let back = x87_load64(e.mem.u64(at + 0x18));
        e.mem.set_u64(out, back.to_bits());
    });
}

// ---- atan's SSE2 core ----

/// `atan`'s constants (see the translation): the magnitude mask, the thresholds, the reduction's
/// constants, zero, the tiny argument's operand, the infinity mask, +-pi/2 by the sign, the table
/// (three doubles a row) and the two polynomials' pairs, the highest first.
const ATAN_MAGNITUDE: u32 = 0x010f_32a0;
const ATAN_HUGE: u32 = 0x010f_33c8;
const ATAN_REDUCE: u32 = 0x010f_33b8;
const ATAN_LONG_BELOW: u32 = 0x010f_33b0;
const ATAN_SMALL: u32 = 0x010f_33c0;
const ATAN_TINY: u32 = 0x010f_33d0;
const ATAN_TABLE_BELOW: u32 = 0x010f_33a8;
const ATAN_INDEX_ADDEND: u32 = 0x010f_33a0;
const ATAN_INDEX_BASE: u32 = 0x010f_3380;
const ATAN_REDUCE_ADDEND: u32 = 0x010f_3398;
const ATAN_REDUCE_NUMERATOR: u32 = 0x010f_3390;
const ATAN_ZERO: u32 = 0x010f_3388;
const ATAN_TINY_OPERAND: u32 = 0x010f_33d8;
const ATAN_INFINITY_MASK: u32 = 0x010f_3290;
const ATAN_HALF_PI: u32 = 0x010f_32b0;
const ATAN_TABLE: u32 = 0x010f_f040;
const ATAN_SHORT: [u32; 4] = [0x010f_3370, 0x010f_3360, 0x010f_3350, 0x010f_3340];
const ATAN_LONG: [u32; 8] = [
    0x010f_3330,
    0x010f_3320,
    0x010f_3310,
    0x010f_3300,
    0x010f_32f0,
    0x010f_32e0,
    0x010f_32d0,
    0x010f_32c0,
];
/// `atan`'s error code for `___libm_error_support`.
const ATAN_ERROR: u32 = 0x3eb;

/// `ADDSD`, `SUBSD`, `MULSD`, `DIVSD`: the low lane.
fn scalar(dest: Xmm, src: u64, op: fn(f64, f64) -> f64) -> Xmm {
    [sse_lane(dest[0], src, op), dest[1]]
}

/// `ADDPD`, `MULPD`: both lanes.
fn packed(dest: Xmm, src: Xmm, op: fn(f64, f64) -> f64) -> Xmm {
    [sse_lane(dest[0], src[0], op), sse_lane(dest[1], src[1], op)]
}

/// `COMISD`'s `ZF`, `PF`, `CF`: all set when unordered.
fn comisd(a: u64, b: u64) -> (bool, bool, bool) {
    let (a, b) = (f64::from_bits(a), f64::from_bits(b));
    if a.is_nan() || b.is_nan() {
        (true, true, true)
    } else {
        (a == b, false, a < b)
    }
}

/// `COMISD`'s `CF` alone: below, or unordered.
fn below(a: u64, b: u64) -> bool {
    comisd(a, b).2
}

/// `PSUBD`: each dword.
fn psubd(a: u64, b: u64) -> u64 {
    let (a_low, a_high) = words(a);
    let (b_low, b_high) = words(b);
    u64::from(a_low.wrapping_sub(b_low)) | (u64::from(a_high.wrapping_sub(b_high)) << 32)
}

/// The polynomial of `atan`'s core on `reduced` (both lanes): `x^2` and `x^4` by `MULPD`, the pairs
/// by Horner, times `x^2`, the lanes added (`SHUFPD`, `ADDSD`): the correction's low lane.
fn atan_polynomial(e: &Engine, reduced: Xmm, pairs: &[u32]) -> u64 {
    let square = packed(reduced, reduced, op_mul);
    let fourth = packed(square, square, op_mul);
    let mut sum = m128(e, pairs[0]);
    for &pair in &pairs[1..] {
        sum = packed(packed(sum, fourth, op_mul), m128(e, pair), op_add);
    }
    sum = scalar(sum, square[0], op_mul);
    scalar(sum, sum[1], op_add)[0]
}

/// `atan`'s NaN exit: `___libm_error_support` with code 0x3eb and the argument's slot for all
/// three pointers, then that slot (`FLD`).
fn atan_nan(e: &mut Engine, argument: u32) -> X87Ext {
    let slot = Ptr::new(argument);
    typed_call!(
        FAMILY,
        0x00ed_429f,
        libm_error_support(e, slot, slot, slot, ATAN_ERROR)
    );
    load_double(e, argument)
}

/// `atan`'s core on `XMM7` = `x` (low lane), its double at `argument`.
fn atan_core(e: &mut Engine, argument: u32, x: u64) -> X87Ext {
    let m = |e: &Engine, at: u32| e.mem.u64(at);
    let both = [x, x];
    let magnitude = [
        both[0] & m(e, ATAN_MAGNITUDE),
        both[1] & m(e, ATAN_MAGNITUDE + 8),
    ];
    let (_, unordered, huge_below) = comisd(magnitude[0], m(e, ATAN_HUGE));
    if unordered {
        return atan_nan(e, argument);
    }
    if !huge_below {
        let masked = magnitude[0] & m(e, ATAN_INFINITY_MASK);
        if comisd(masked, m(e, ATAN_INFINITY_MASK)).1 {
            return atan_nan(e, argument);
        }
        let sign = e.mem.u32(argument + 4) >> 31;
        let base = load_double(e, ATAN_TINY_OPERAND);
        return x87_fadd(base, double_operand(e, ATAN_HALF_PI + sign * 8));
    }
    if !below(magnitude[0], m(e, ATAN_REDUCE)) {
        if below(magnitude[0], m(e, ATAN_LONG_BELOW)) {
            let correction = atan_polynomial(e, magnitude, &ATAN_LONG);
            let correction = sse_lane(correction, x, op_mul);
            return X87Ext::load64(f64::from_bits(sse_lane(x, correction, op_sub)));
        }
        let sign = x ^ magnitude[0];
        let (row, reduced) = if below(magnitude[0], m(e, ATAN_TABLE_BELOW)) {
            let shifted = sse_lane(magnitude[0], m(e, ATAN_INDEX_ADDEND), op_add) >> 0x2c;
            let index = low_word(psubd(shifted, m(e, ATAN_INDEX_BASE))).wrapping_mul(3);
            let point = m(e, ATAN_TABLE.wrapping_add(index.wrapping_mul(8)) + 0x10);
            let numerator = sse_lane(magnitude[0], point, op_sub);
            let denominator = sse_lane(
                sse_lane(magnitude[0], point, op_mul),
                m(e, ATAN_REDUCE_ADDEND),
                op_add,
            );
            (index, sse_lane(numerator, denominator, op_div))
        } else {
            let quotient = sse_lane(m(e, ATAN_REDUCE_NUMERATOR), magnitude[0], op_div);
            (0x300, quotient)
        };
        let at = ATAN_TABLE.wrapping_add(row.wrapping_mul(8));
        let (high_part, low_part) = (m(e, at), m(e, at + 8));
        let correction = atan_polynomial(e, [reduced, reduced], &ATAN_SHORT);
        let correction = sse_lane(correction, reduced, op_mul);
        let correction = sse_lane(correction, low_part, op_sub);
        let correction = sse_lane(correction, reduced, op_sub);
        let angle = sse_lane(high_part, correction, op_sub) | sign;
        return X87Ext::load64(f64::from_bits(angle));
    }
    if !below(magnitude[0], m(e, ATAN_SMALL)) {
        let correction = atan_polynomial(e, magnitude, &ATAN_SHORT);
        let correction = sse_lane(correction, x, op_mul);
        return X87Ext::load64(f64::from_bits(sse_lane(x, correction, op_sub)));
    }
    if comisd(magnitude[0], m(e, ATAN_ZERO)).0 {
        return load_double(e, argument);
    }
    let square = x87_fmul(
        load_double(e, ATAN_TINY_OPERAND),
        double_operand(e, ATAN_TINY_OPERAND),
    );
    let argument_operand = double_operand(e, argument);
    if below(magnitude[0], m(e, ATAN_TINY)) {
        let stored = X87Ext::load64(square.store64());
        return x87_fadd(stored, argument_operand);
    }
    x87_fadd(square, argument_operand)
}

// Typed from 00ed5d9e
/// `atan`'s SSE2 core, `XMM7` the argument, registered with the double above the return address.
/// The magnitude against the thresholds: a NaN goes to `___libm_error_support` (code 0x3eb) and
/// its slot is the result; at or above `010f33c8`, `010f33d8` plus +-pi/2 by the sign on the x87
/// (an infinity masked by `010f3290` compares unordered only for a NaN); from `010f33c0` below
/// `010f33b8` the short polynomial `x - x * p(x^2)`; below `010f33b0` the long one; beyond, a
/// reduction through the table row of the magnitude's top bits (below `010f33a8`) or the last row
/// with `010f3390 / |x|`, the short polynomial on that and the sign put back. Below `010f33c0`:
/// zero as it is, else `010f33d8` squared plus `x` on the x87, the product stored as a double
/// first below `010f33d0`. The answer is `ST0` rounded to a double.
pub fn atan_sse2_core(e: &mut Engine, x: f64) -> f64 {
    e.with_stack(8, |e, slot| {
        e.mem.set_u64(slot.addr(), x.to_bits());
        atan_core(e, slot.addr(), x.to_bits()).store64()
    })
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_18d7, os_sse_probe() -> u32),
        entry!(0x00ed_1927, get_sse2_info() -> u32),
        entry!(0x00ed_1989, init_sse2_available() -> u32),
        entry!(0x00ed_25b7, trandisp2(u32, f64, f64) -> f64),
        entry!(0x00ed_2662, nan_plus_one(f64) -> EaxSt0),
        entry!(0x00ed_268d, nan_sum_swapped(f64, f64) -> EaxSt0),
        entry!(0x00ed_268f, nan_sum(f64, f64) -> EaxSt0),
        entry!(0x00ed_26b7, nan_sum_both(f64, f64) -> EaxSt0),
        entry!(0x00ed_26f6, pop_two_indefinite(u32, f64, f64) -> EaxSt0),
        entry!(0x00ed_26f8, pop_indefinite(u32, f64) -> EaxSt0),
        entry!(0x00ed_2709, kind_one() -> u32),
        entry!(
            0x00ed_2720,
            start_two_arg_error_handling(u32, u32, u32, f64, u32, u32, f64, f64) -> f64
        ),
        entry!(0x00ed_2780, two_to_st0(f64) -> f64),
        entry!(0x00ed_281e, fast_exit(f64, u32) -> f64),
        entry!(
            0x00ed_2869,
            range_exit(u32, u32, f64, u32, u32, f64, f64) -> f64
        ),
        entry!(0x00ed_429f, libm_error_support(Ptr, Ptr, Ptr, u32)),
        entry!(0x00ed_454f, init_use_sse2_mathfcns() -> u32),
        entry!(0x00ed_4563, floor_x87(f64) -> f64),
        entry!(
            0x00ed_5797,
            umatherr(u32, u32, f64, f64, f64, u32) -> f64
        ),
        entry!(0x00ed_5837, handle_qnan1(u32, f64, u32) -> f64),
        entry!(
            0x00ed_588c,
            except1(u32, u32, f64, f64, u32) -> f64
        ),
        entry!(0x00ed_5981, sptype(u32, u32) -> i32),
        entry!(0x00ed_5d9e, atan_sse2_core(f64) -> f64),
        entry!(0x00ed_6070, cintrindisp2(u32, f64, f64) -> f64),
    ]
}
