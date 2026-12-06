//! The C runtime's x87 descriptor dispatch and `pow`'s x87 helpers (batch core-005, its third
//! part): `__cintrindisp1`, `__ctrandisp1` and `__ctrandisp2` with the dispatchers' loader and
//! their common tail, the handlers of `exp`'s and `atan2`'s descriptors that are this part's, and
//! `pow`'s special-value helper, `__d_inttype` and the integer test its handlers call.
//!
//! A dispatcher sets up a frame (the saved control word, the descriptor, the error kind, the flags,
//! the operands' signs, the status byte a handler keeps, the register stack and the `_exception`
//! block, [`Dispatch`]), `__trandisp1`/`__trandisp2` classify the operands with `FXAM` and run the
//! handler the descriptor's table names, and the tail reports an error through `__87except`. The
//! handlers run in the dispatcher's frame and hand registers to each other, so here they are Rust
//! calls on [`Dispatch`], every handler of the three descriptors that reach the dispatchers (`exp`,
//! `atan2`, `fmod`) included. Each handler of this part also has a registered form, which the
//! translation registers too: `ECX` (`CL`, `CH`) and the registers in, the error kind and `ST0`
//! out ([`EaxSt0`]).
//!
//! **Floats.** Every thread runs these ([`super::CRT`]'s `Threads::Both`): the registers are
//! extended values, and every operation goes through [`engine_core::x87`]'s exact helpers under
//! the control word the dispatch loads, as the exe's do.

use super::math::EaxSt0;
use super::{low_byte, low_half, FAMILY};
use engine_core::units::crt::fdiv::{call_divide_st0_by_st1_kept, call_fprem_adjusted};
use engine_core::units::crt::{set_x87_control_word, x87_control_word};
use engine_core::x87::{
    x87_f2xm1, x87_fabs, x87_fadd, x87_fchs, x87_fcom, x87_fdiv, x87_fld_constant, x87_fmul,
    x87_fpatan, x87_fprem, x87_frndint, x87_fscale, x87_fsub, x87_fxam, x87_load64, X87Constant,
    X87Ext, X87_STATUS_C2,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// The math-error switch (`0126fd90`): nonzero returns the tail's result without a report.
const ERROR_SWITCH: u32 = 0x0126_fd90;
/// The global `__87except` tests before `_matherr` (`011c2b60`): `__cintrindisp1` stores its
/// argument into the `_exception` only while it is 0.
const MATHERR_SKIP: u32 = 0x011c_2b60;
/// `FXAM`'s classes as `__trandisp`'s `XLAT` table maps them to handler table offsets.
const FXAM_CLASSES: u32 = 0x011c_1d1c;
/// The double `00ed2662` adds to a signalling NaN.
const DISPATCH_NAN_ADDEND: u32 = 0x011c_1d14;
/// `exp`'s range bound (extended).
const EXP_BOUND: u32 = 0x011c_274e;
/// The tail's scaling of an underflowed result (scale, bound, factor) and of an overflowed one.
const TAIL_UNDERFLOW_SCALE: u32 = 0x010f_33f8;
const TAIL_UNDERFLOW_BOUND: u32 = 0x010f_33e8;
const TAIL_UNDERFLOW_FACTOR: u32 = 0x010f_3408;
const TAIL_OVERFLOW_SCALE: u32 = 0x010f_33f0;
const TAIL_OVERFLOW_BOUND: u32 = 0x010f_33e0;
const TAIL_OVERFLOW_FACTOR: u32 = 0x010f_3400;
/// The Pentium `FDIV` test's answer: at 1 `exp`'s handler divides through `00ed6ae1` and `fmod`'s
/// takes the remainder through `00ed6cfc`.
const FDIV_FLAWED: u32 = 0x0126_fd94;
/// The extended indefinite NaN, the extended +infinity and the extended half pi the handlers load.
const INDEFINITE: u32 = 0x011c_1d00;
const POSITIVE_INFINITY: u32 = 0x011c_2730;
const HALF_PI_EXTENDED: u32 = 0x011c_1d0a;
/// The double `00ed9491` halves its argument with.
const INTEGER_HALF: u32 = 0x011c_2762;
/// `00ed955d`'s results: +infinity, the result of 1 to -infinity, and -0 (doubles).
const POW_SPECIAL_INFINITY: u32 = 0x011c_24f8;
const POW_SPECIAL_ONE_TO_MINUS_INFINITY: u32 = 0x011c_2500;
const POW_SPECIAL_MINUS_ZERO: u32 = 0x011c_2518;
/// The 0.5 `__d_inttype` multiplies by.
const INTTYPE_HALF: u32 = 0x0101_1588;
/// `__fpclass` (`00ec75e5`).
const FPCLASS: u32 = 0x00ec_75e5;

/// The x87 register stack of one routine, `ST0` last.
#[derive(Default)]
struct Fpu {
    st: Vec<X87Ext>,
}

impl Fpu {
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

/// `FCOM`'s condition codes as `AH` holds them after `FNSTSW AX` (`C0` 0x01, `C2` 0x04, `C3`
/// 0x40), for `ST0` = `a` and the operand `b`.
fn fcom_ah(a: X87Ext, b: X87Ext) -> u8 {
    low_byte(u32::from(x87_fcom(a, b) >> 8)) & 0x45
}

/// `FTST`'s condition codes as `AH` holds them (`ST0` against +0).
fn ftst_ah(x: X87Ext) -> u8 {
    fcom_ah(x, X87Ext::load64(0.0))
}

/// `TEST AH, mask` followed by `JP`: taken when the masked bits hold an even number of ones.
fn jp_taken(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() & 1 == 0
}

/// The extended value of a double's bit pattern, exact, a signalling NaN still signalling.
fn ext_of_double(bits: u64) -> X87Ext {
    if bits & 0x7ff0_0000_0000_0000 != 0x7ff0_0000_0000_0000 {
        return X87Ext::load64(f64::from_bits(bits));
    }
    let (low, high) = super::words(bits);
    let sign_exponent = low_half((high | 0x7fff_0000) >> 16);
    let top = (high << 11) | (low >> 21);
    X87Ext::from_parts(sign_exponent, (u64::from(top) << 32) | u64::from(low << 11))
}

/// `FLD tbyte` of the extended constant at `at`.
fn load_extended(e: &Engine, at: u32) -> X87Ext {
    let mut bytes = [0u8; 10];
    bytes.copy_from_slice(&e.mem.bytes(at, 10));
    X87Ext(bytes)
}

/// `FLD qword` of the double at `at`.
fn load_double(e: &Engine, at: u32) -> X87Ext {
    X87Ext::load64(f64::from_bits(e.mem.u64(at)))
}

/// A double memory operand of an arithmetic instruction, widened exactly.
fn double_operand(e: &Engine, at: u32) -> X87Ext {
    ext_of_double(e.mem.u64(at))
}

/// A byte's bits as a signed byte, sign-extended to a word (`MOVSX`).
fn sign_extended(byte: u8) -> u32 {
    super::unsigned(i32::from(i8::from_ne_bytes([byte])))
}

// ---- The dispatch ------------------------------------------------------------------------------

/// The dispatch frame (`EBP` of the dispatcher): the saved control word (`EBP-0xa4`), the
/// descriptor (`EBP-0x94`), the error kind (`EBP-0x90`: 0 none, 0xfe check the result's range,
/// 0xff check for an overflow, any other the error type), the flags (`EBP-0x2c8`: bit 0 the
/// arguments are already in the `_exception`, bit 1 two arguments), `CL`/`CH` (the operands' signs)
/// and `DL`, the status byte a handler keeps (`EBP-0x9f`), the register stack, and the
/// `_exception` block (type, name, argument 1, argument 2, result) with the saved word's slot after
/// it, in memory for `__87except`.
struct Dispatch {
    saved: u16,
    descriptor: u32,
    kind: u8,
    flags: u8,
    cl: u8,
    ch: u8,
    dl: u8,
    status_ah: u8,
    fpu: Fpu,
    exception: u32,
}

impl Dispatch {
    /// The frame for a dispatcher, the `_exception` block at `block`; `FSTCW` into the saved word.
    fn new(e: &mut Engine, descriptor: u32, block: u32) -> Self {
        Dispatch {
            saved: x87_control_word(e),
            descriptor,
            kind: 0,
            flags: 0,
            cl: 0,
            ch: 0,
            dl: 0,
            status_ah: 0,
            fpu: Fpu::default(),
            exception: block,
        }
    }
}

/// A dispatcher's frame: the `_exception` block (0x20 bytes) and the saved word's slot.
fn with_dispatch<R>(
    e: &mut Engine,
    descriptor: u32,
    f: impl FnOnce(&mut Engine, &mut Dispatch) -> R,
) -> R {
    e.with_stack(0x24, |e, block| {
        let mut d = Dispatch::new(e, descriptor, block.addr());
        f(e, &mut d)
    })
}

/// The register `00ed62b4` loads for a double: `FLD qword`, or for an exponent of all ones the
/// extended value built by hand (the top word ORed with 0x7fff, the high dword `SHLD high, low,
/// 11`, the low dword as it is), so a signalling NaN stays signalling.
fn dispatch_load(bits: u64) -> X87Ext {
    let (low, high) = super::words(bits);
    let top = low_half(high >> 16);
    if top & 0x7ff0 != 0x7ff0 {
        return X87Ext::load64(f64::from_bits(bits));
    }
    let upper = (high << 11) | (low >> 21);
    X87Ext::from_parts(top | 0x7fff, (u64::from(upper) << 32) | u64::from(low))
}

// Typed from 00ed62b4
/// The dispatchers' loader (no label), cdecl, the double: `FLD qword`, or for an exponent of all
/// ones the extended value built by hand ([`dispatch_load`]). Registered with the loaded register
/// rounded to a double.
pub fn fn_00ed62b4(_e: &mut Engine, x: f64) -> f64 {
    dispatch_load(x.to_bits()).store64()
}

// Typed from 00ed6281
/// `__ctrandisp1`, reached by a jump with `EDX` = the descriptor and the argument on the stack
/// above the caller's return address: the argument loaded (`00ed62b4`), the control word saved,
/// flag bit 1 cleared, `__trandisp1` and the tail (`00ed6133`).
pub fn ctrandisp1(e: &mut Engine, descriptor: u32, _return_address: u32, x: f64) -> f64 {
    with_dispatch(e, descriptor, |e, d| {
        d.fpu.push(dispatch_load(x.to_bits()));
        d.flags &= !2;
        trandisp(e, d, false);
        dispatch_tail_from_ctrandisp_in(e, d, &[x, 0.0]).store64()
    })
}

// Typed from 00ed60ae
/// `__cintrindisp1`, `EDX` = the descriptor, the argument in `ST0`: the control word saved; unless
/// the global at `011c2b60` is set the argument is stored into the `_exception` first (`FST`);
/// `__trandisp1`; flag bit 0 set and bit 1 cleared; the tail (`00ed613a`).
pub fn cintrindisp1(e: &mut Engine, descriptor: u32, st0: f64) -> f64 {
    with_dispatch(e, descriptor, |e, d| {
        let x = X87Ext::load64(st0);
        if e.mem.u32(MATHERR_SKIP) == 0 {
            e.mem.set_u64(d.exception + 8, x.store64().to_bits());
        }
        d.fpu.push(x);
        trandisp(e, d, false);
        d.flags = (d.flags | 1) & !2;
        dispatch_tail_in(e, d, &[st0, 0.0]).store64()
    })
}

// Typed from 00ed60eb
/// `__ctrandisp2`, `EDX` = the descriptor, the two arguments on the stack above the caller's
/// return address: both loaded (`00ed62b4`, the first ending in `ST1`), the control word saved,
/// flag bit 1 set, the byte at `EBP-0x8f` set to 1 (nothing of the handlers' paths reads it),
/// `__trandisp2` and the tail (`00ed6133`).
pub fn ctrandisp2(e: &mut Engine, descriptor: u32, _return_address: u32, y: f64, x: f64) -> f64 {
    with_dispatch(e, descriptor, |e, d| {
        d.fpu.push(dispatch_load(y.to_bits()));
        d.fpu.push(dispatch_load(x.to_bits()));
        d.flags |= 2;
        trandisp(e, d, true);
        dispatch_tail_from_ctrandisp_in(e, d, &[y, x]).store64()
    })
}

/// `FXAM` of a register through `__trandisp`'s bit shuffle (`SHL; SAR; ROL` of `AH`, `AND AL,
/// 0xf`, `XLAT` on `011c1d1c`): the class byte, and `AH` after the shuffle (bit 2 is the sign).
fn dispatch_class(e: &Engine, x: X87Ext) -> (u8, u8) {
    let ah = low_byte(u32::from(x87_fxam(x) >> 8));
    let shifted = i8::from_ne_bytes([ah.wrapping_shl(1)]) >> 1;
    let shuffled = u8::from_ne_bytes(shifted.to_ne_bytes()).rotate_left(1);
    let class = e.mem.u8(FXAM_CLASSES + u32::from(shuffled & 0xf));
    (class, shuffled)
}

/// `__trandisp1` (`00ed2550`) and `__trandisp2` (`00ed25b7`): the dispatch control word (for the
/// operation 5, the saved word with 53-bit precision and every exception masked; otherwise
/// `0x133f`), the error kind cleared, the operands' classes and signs, and the handler the
/// descriptor's table holds at `0x10 + offset`, which runs. With one operand `CH` keeps the caller's
/// `ECX` bit 10, which no handler of these descriptors reads (`exp`'s finite handler clears it).
fn trandisp(e: &mut Engine, d: &mut Dispatch, two: bool) {
    let operation = e.mem.u8(d.descriptor.wrapping_add(0xe));
    let word = if operation == 5 {
        let high = u16::from((low_byte(u32::from(d.saved >> 8)) | 2) & 0xfe);
        (high << 8) | 0x3f
    } else {
        0x133f
    };
    set_x87_control_word(e, word);
    d.kind = 0;
    let (class_cl, cl) = dispatch_class(e, d.fpu.st(0));
    let offset = if two {
        let (class_ch, ch) = dispatch_class(e, d.fpu.st(1));
        d.ch = ch & 0x04;
        sign_extended(class_cl | class_ch.wrapping_shl(2))
    } else {
        d.ch = 0;
        sign_extended(class_cl)
    };
    d.cl = cl & 0x04;
    let target = e
        .mem
        .u32(d.descriptor.wrapping_add(offset).wrapping_add(0x10));
    run_handler(e, d, target);
}

/// The handlers `exp`'s, `atan2`'s and `fmod`'s descriptors point at, by their addresses.
fn run_handler(e: &mut Engine, d: &mut Dispatch, target: u32) {
    match target {
        // exp
        0x00ed_9301 => exp_finite_in(e, d),
        0x00ed_2656 => pop_load_zero(&mut d.fpu),
        0x00ed_265d => pop_load_one(&mut d.fpu),
        0x00ed_2662 => nan_plus_one(e, d),
        0x00ed_9441 => exp_infinite_in(e, d),
        // atan2
        0x00ed_7cbc => atan2_finite_in(d),
        0x00ed_7d38 => atan2_half_pi_in(e, d),
        0x00ed_7d15 => atan2_zero_y_in(d),
        0x00ed_268d => nan_sum_swapped(d),
        0x00ed_268f => nan_sum(d),
        0x00ed_26b7 => nan_sum_both(d),
        0x00ed_26f6 => pop_two_indefinite(e, d),
        // fmod
        0x00ec_9144 => fmod_finite(e, d),
        0x00ed_2654 => {
            d.fpu.pop();
            pop_load_zero(&mut d.fpu);
        }
        _ => panic!("{target:08x}: a dispatch handler not translated"),
    }
}

/// `00ed2648`: `FXCH; FSTP ST0`, `ST1` dropped.
fn drop_st1(fpu: &mut Fpu) {
    fpu.fxch(1);
    fpu.pop();
}

/// `00ed2656`: `FSTP ST0; FLDZ`.
fn pop_load_zero(fpu: &mut Fpu) {
    fpu.pop();
    fpu.push(X87Ext::load64(0.0));
}

/// `00ed265d`: `FSTP ST0; FLD1`.
fn pop_load_one(fpu: &mut Fpu) {
    fpu.pop();
    fpu.push(X87Ext::load64(1.0));
}

/// Whether a NaN register is quiet (significand bit 62).
fn quiet(x: X87Ext) -> bool {
    x.significand() & (1 << 62) != 0
}

/// `00ed2662`, `exp`'s handler for a NaN: a quiet NaN sets the error kind 7 and is left; a
/// signalling one sets it to 1 and gets the double at `011c1d14` added.
fn nan_plus_one(e: &Engine, d: &mut Dispatch) {
    if quiet(d.fpu.st(0)) {
        d.kind = 7;
    } else {
        d.kind = 1;
        let sum = x87_fadd(d.fpu.st(0), double_operand(e, DISPATCH_NAN_ADDEND));
        d.fpu.set(0, sum);
    }
}

/// `00ed268d`: `FXCH`, then `00ed268f`.
fn nan_sum_swapped(d: &mut Dispatch) {
    d.fpu.fxch(1);
    nan_sum(d);
}

/// `00ed268f`: the error kind 7 for a quiet `ST0`, 1 for a signalling one, then `FADDP`.
fn nan_sum(d: &mut Dispatch) {
    d.kind = if quiet(d.fpu.st(0)) { 7 } else { 1 };
    let top = d.fpu.pop();
    let sum = x87_fadd(d.fpu.st(0), top);
    d.fpu.set(0, sum);
}

/// `00ed26b7`: a quiet `ST0` has `FXCH` and the other tested too, the error kind 7 only when both
/// are quiet, else 1; then `FADDP`.
fn nan_sum_both(d: &mut Dispatch) {
    d.kind = 1;
    if quiet(d.fpu.st(0)) {
        d.fpu.fxch(1);
        if quiet(d.fpu.st(0)) {
            d.kind = 7;
        }
    }
    let top = d.fpu.pop();
    let sum = x87_fadd(d.fpu.st(0), top);
    d.fpu.set(0, sum);
}

/// `00ed26f6`: `FSTP ST0`, then `00ed26f8`: `FSTP ST0; FLD tbyte [011c1d00]`, the error kind
/// 1 unless it is above 0 (signed).
fn pop_two_indefinite(e: &Engine, d: &mut Dispatch) {
    d.fpu.pop();
    d.fpu.pop();
    d.fpu.push(load_extended(e, INDEFINITE));
    if i8::from_ne_bytes([d.kind]) <= 0 {
        d.kind = 1;
    }
}

/// `00ed2713`: `FCHS` unless `sign` is 0.
fn negate_unless_zero(sign: u8, fpu: &mut Fpu) {
    if sign != 0 {
        let negated = x87_fchs(fpu.st(0));
        fpu.set(0, negated);
    }
}

/// `00ec9144`, `fmod`'s handler for two normal operands: `FXCH`, `FPREM` (or, with the Pentium
/// flaw flag at 1, `00ed6cfc`) until C2 is clear, `FSTP ST1`.
fn fmod_finite(e: &mut Engine, d: &mut Dispatch) {
    d.fpu.fxch(1);
    loop {
        let status = if e.mem.u32(FDIV_FLAWED) == 1 {
            call_fprem_adjusted(e, &mut d.fpu.st)
        } else {
            let (r, status) = x87_fprem(d.fpu.st(0), d.fpu.st(1));
            d.fpu.set(0, r);
            status
        };
        if status & X87_STATUS_C2 == 0 {
            break;
        }
    }
    let r = d.fpu.pop();
    d.fpu.set(0, r);
}

// ---- This part's handlers ----------------------------------------------------------------------

/// A handler's frame for its registered form: `CL` and `CH` from `ECX`'s two low bytes (as the
/// handlers test them, whole), the error kind 0, the stack `st` (`ST0` last, each taken exactly).
fn handler_frame(e: &mut Engine, ecx: u32, st: &[f64]) -> Dispatch {
    let mut d = Dispatch::new(e, 0, 0);
    d.cl = low_byte(ecx);
    d.ch = low_byte(ecx >> 8);
    for value in st {
        d.fpu.push(ext_of_double(value.to_bits()));
    }
    d
}

/// The error kind and `ST0` a handler left.
fn handler_answer(d: &Dispatch) -> EaxSt0 {
    EaxSt0 {
        eax: u32::from(d.kind),
        st0: d.fpu.st(0).store64(),
    }
}

/// `atan2`'s handler for two normal operands (`ST1` = `y`, `ST0` = `x`): the error kind 0xfe;
/// `FPATAN` of the magnitudes; `pi - it` for a negative `x` (`CL`), `FCHS` for a negative `y` (`CH`).
fn atan2_finite_in(d: &mut Dispatch) {
    d.kind = 0xfe;
    let x = d.fpu.pop();
    let y = x87_fabs(d.fpu.st(0));
    let mut r = x87_fpatan(y, x87_fabs(x));
    if d.cl != 0 {
        r = x87_fsub(x87_fld_constant(X87Constant::Pi), r);
    }
    d.fpu.set(0, r);
    negate_unless_zero(d.ch, &mut d.fpu);
}

// Typed from 00ed7cbc
/// `atan2`'s handler for two normal operands (no label), registered with `ECX` (`CL`, `CH`), `ST0`
/// (`x`) and `ST1` (`y`): the error kind 0xfe; `FABS` both, `FPATAN`; `pi - it` for a negative `x`
/// (`CL`: `FLDPI; FSUBRP`), `FCHS` for a negative `y` (`CH`).
pub fn atan2_finite(e: &mut Engine, ecx: u32, st0: f64, st1: f64) -> EaxSt0 {
    let mut d = handler_frame(e, ecx, &[st1, st0]);
    atan2_finite_in(&mut d);
    handler_answer(&d)
}

/// `atan2`'s handler for a zero `y`: both popped, pi for a negative `x` (`CL`) else +0, `FCHS` for
/// a negative `y` (`CH`).
fn atan2_zero_y_in(d: &mut Dispatch) {
    d.fpu.pop();
    d.fpu.pop();
    if d.cl != 0 {
        d.fpu.push(x87_fld_constant(X87Constant::Pi));
    } else {
        d.fpu.push(X87Ext::load64(0.0));
    }
    negate_unless_zero(d.ch, &mut d.fpu);
}

// Typed from 00ed7d15
/// `atan2`'s handler for a zero `y` with `x` not a NaN (no label), registered as
/// [`atan2_finite`]: `FSTP ST0`, then `FSTP ST0; FLDPI` for a negative `x` (`CL`), else `FSTP ST0;
/// FLDZ`; `FCHS` for a negative `y` (`CH`).
pub fn atan2_zero_y(e: &mut Engine, ecx: u32, st0: f64, st1: f64) -> EaxSt0 {
    let mut d = handler_frame(e, ecx, &[st1, st0]);
    atan2_zero_y_in(&mut d);
    handler_answer(&d)
}

/// `atan2`'s handler for a zero or infinite `x`: `x` popped, `CL` = `CH`, the extended half pi in
/// place of `y` (`00ed7d0c`), negated for a negative `y` (`00ed2713`).
fn atan2_half_pi_in(e: &Engine, d: &mut Dispatch) {
    d.fpu.pop();
    d.cl = d.ch;
    d.fpu.pop();
    d.fpu.push(load_extended(e, HALF_PI_EXTENDED));
    negate_unless_zero(d.cl, &mut d.fpu);
}

// Typed from 00ed7d38
/// `atan2`'s handler for a zero or infinite `x` with a normal `y` (no label), registered as
/// [`atan2_finite`]: `FSTP ST0`, `MOV CL, CH`, `00ed7d0c` (half pi) and `00ed2713` (`FCHS` for a
/// negative `y`).
pub fn atan2_half_pi(e: &mut Engine, ecx: u32, st0: f64, st1: f64) -> EaxSt0 {
    let mut d = handler_frame(e, ecx, &[st1, st0]);
    atan2_half_pi_in(e, &mut d);
    handler_answer(&d)
}

/// `exp`'s handler for a finite nonzero argument: the error kind 0xfe, `CH` cleared, `t = x *
/// log2(e)` split ([`exp_split_in`]) unless out of range; `2^|f|` inverted for a negative fraction
/// (`FDIVRP`, or `00ed6ae1` with the Pentium flaw flag at 1), scaled by `n` unless `n` is zero,
/// `n` dropped.
fn exp_finite_in(e: &mut Engine, d: &mut Dispatch) {
    d.kind = 0xfe;
    d.ch = 0;
    let product = x87_fmul(d.fpu.pop(), x87_fld_constant(X87Constant::Log2E));
    d.fpu.push(product);
    if !exp_split_in(e, d) {
        return;
    }
    let sum = x87_fadd(d.fpu.st(0), X87Ext::load64(1.0));
    d.fpu.set(0, sum);
    if d.status_ah & 0x01 != 0 {
        d.fpu.push(X87Ext::load64(1.0));
        if e.mem.u32(FDIV_FLAWED) == 1 {
            call_divide_st0_by_st1_kept(e, &mut d.fpu.st);
        } else {
            let one = d.fpu.pop();
            let quotient = x87_fdiv(one, d.fpu.st(0));
            d.fpu.set(0, quotient);
        }
    }
    if d.dl & 0x40 == 0 {
        let scaled = x87_fscale(d.fpu.st(0), d.fpu.st(1));
        d.fpu.set(0, scaled);
    }
    negate_unless_zero(d.ch, &mut d.fpu);
    drop_st1(&mut d.fpu);
}

// Typed from 00ed9301
/// `exp`'s handler for a finite nonzero argument (no label), registered with `ECX` (`CL`, `CH`) and
/// `ST0`: the error kind 0xfe, `CH` cleared, `x * log2(e)` (`FLDL2E; FMULP`), split by `00ed944e`
/// into `n` and `2^|f| - 1` (unless it left through `00ed9400`); plus 1; for a negative fraction
/// (C0 of the fraction's `FTST`) inverted (`FLD1`, then `FDIVRP` or, with the Pentium flaw flag at
/// 1, `00ed6ae1`); scaled by `n` unless it is zero (C3 of `n`'s `FTST` in `DL`: `FSCALE`); `FCHS`
/// with `CH`; `n` dropped (`JMP 00ed2648`).
pub fn exp_finite(e: &mut Engine, ecx: u32, st0: f64) -> EaxSt0 {
    let mut d = handler_frame(e, ecx, &[st0]);
    exp_finite_in(e, &mut d);
    handler_answer(&d)
}

/// `exp`'s split of `t` in `ST0`: out of range (`|t|` at or beyond the bound, or unordered),
/// [`exp_out_of_range_in`] and `false`; otherwise `n = FRNDINT(t)` pushed (its `FTST` in `DL`),
/// `f = t - n` (its `FTST` kept) and `2^|f| - 1` on top of `n`, and `true`.
fn exp_split_in(e: &Engine, d: &mut Dispatch) -> bool {
    let t = d.fpu.st(0);
    d.status_ah = fcom_ah(load_extended(e, EXP_BOUND), x87_fabs(t));
    if d.status_ah & 0x41 != 0 {
        exp_out_of_range_in(e, d);
        return false;
    }
    let n = x87_frndint(t);
    d.fpu.push(n);
    d.status_ah = ftst_ah(n);
    d.dl = d.status_ah;
    d.fpu.fxch(1);
    let fraction = x87_fsub(d.fpu.st(0), d.fpu.st(1));
    d.status_ah = ftst_ah(fraction);
    d.fpu.set(0, x87_f2xm1(x87_fabs(fraction)));
    true
}

// Typed from 00ed944e
/// `exp`'s split (no label; `ST0` = `x * log2(e)`), registered with `ECX` (`CL`, `CH`) and `ST0`:
/// `|t|` against the extended bound at `011c274e` (`FCOMPP`, the status kept); at or beyond it (or
/// unordered: C3 or C0) `00ed9400` ends the handler. Otherwise `n = FRNDINT(t)` pushed, its `FTST`
/// kept in `DL`, `f = t - n`, its `FTST` kept, and `2^|f| - 1` (`FABS; F2XM1`) on top of `n`. In
/// `EAX` whether it went on (bit 0), the error kind (bits 8 to 15), the status byte kept (bits 16 to
/// 23) and `DL` (bits 24 to 31).
pub fn exp_split(e: &mut Engine, ecx: u32, st0: f64) -> EaxSt0 {
    let mut d = handler_frame(e, ecx, &[st0]);
    let answered = exp_split_in(e, &mut d);
    EaxSt0 {
        eax: u32::from(answered)
            | u32::from(d.kind) << 8
            | u32::from(d.status_ah) << 16
            | u32::from(d.dl) << 24,
        st0: d.fpu.st(0).store64(),
    }
}

/// The end of `exp`'s handler for an argument out of range: below zero (C0 of `FTST`, so a NaN
/// too) the error kind 4 and +0; otherwise the extended +infinity, `FCHS` with `CH`.
fn exp_out_of_range_in(e: &Engine, d: &mut Dispatch) {
    d.status_ah = ftst_ah(d.fpu.st(0));
    if d.status_ah & 0x01 != 0 {
        d.kind = 4;
        pop_load_zero(&mut d.fpu);
        return;
    }
    d.fpu.pop();
    d.fpu.push(load_extended(e, POSITIVE_INFINITY));
    negate_unless_zero(d.ch, &mut d.fpu);
}

// Typed from 00ed9400
/// The end of `exp`'s handler for an argument out of range (inside `00ed9301`'s body; `POP EAX`
/// first), registered with `ECX` (`CL`, `CH`) and `ST0`: `FTST`; below zero, the error kind 4
/// (underflow) and +0 (`00ed2656`); otherwise `FSTP ST0; FLD tbyte [011c2730]` (+infinity),
/// `FCHS` with `CH`.
pub fn exp_out_of_range(e: &mut Engine, ecx: u32, st0: f64) -> EaxSt0 {
    let mut d = handler_frame(e, ecx, &[st0]);
    exp_out_of_range_in(e, &mut d);
    handler_answer(&d)
}

/// `exp`'s handler for an infinite argument: +0 for a negative one (`CL`), else the extended
/// +infinity.
fn exp_infinite_in(e: &Engine, d: &mut Dispatch) {
    if d.cl != 0 {
        pop_load_zero(&mut d.fpu);
        return;
    }
    d.fpu.pop();
    d.fpu.push(load_extended(e, POSITIVE_INFINITY));
}

// Typed from 00ed9441
/// `exp`'s handler for an infinite argument (no label), registered with `ECX` (`CL`, `CH`) and
/// `ST0`: negative (`CL`), +0 (`00ed2656`); positive, `FSTP ST0; FLD tbyte [011c2730]`.
pub fn exp_infinite(e: &mut Engine, ecx: u32, st0: f64) -> EaxSt0 {
    let mut d = handler_frame(e, ecx, &[st0]);
    exp_infinite_in(e, &mut d);
    handler_answer(&d)
}

// ---- The tail ----------------------------------------------------------------------------------

/// `00ed6133`: flag bit 0 cleared (the arguments are on the stack), then the tail.
fn dispatch_tail_from_ctrandisp_in(e: &mut Engine, d: &mut Dispatch, arguments: &[f64]) -> X87Ext {
    d.flags &= !1;
    dispatch_tail_in(e, d, arguments)
}

/// The dispatch tail (`00ed613a`): with the math-error switch set, the saved word back and `ST0`
/// as it is. Otherwise the result is stored as a double (`FST`) and the error kind decides: 0 checks
/// the precision flag (the exception unmasked in the saved word and the flag set, which the engine
/// takes as set: type 8); 0xfe checks the stored double's exponent for an underflow (zero: type 4)
/// or an overflow (all ones: type 3), each scaled ([`tail_scale`]), else as 0; 0xff checks for an
/// overflow only; any other value is the error type. A report fills the `_exception` (the
/// descriptor's name at +1, the arguments unless flag bit 0 says they are there, the second only for
/// a descriptor with more than one argument, the result) and calls `__87except`. The saved word is
/// loaded at the end.
fn dispatch_tail_in(e: &mut Engine, d: &mut Dispatch, arguments: &[f64]) -> X87Ext {
    if e.mem.u32(ERROR_SWITCH) != 0 {
        set_x87_control_word(e, d.saved);
        return d.fpu.pop();
    }
    let stored = d.fpu.st(0).store64().to_bits();
    let exponent = low_half(super::words(stored).1 >> 16) & 0x7ff0;
    let precision = d.saved & 0x20 == 0;
    let kind: u32 = match d.kind {
        0xfe if exponent == 0 => tail_scale(e, d, true),
        0xfe | 0xff if exponent == 0x7ff0 => tail_scale(e, d, false),
        0 | 0xfe | 0xff => {
            if !precision {
                set_x87_control_word(e, d.saved);
                return d.fpu.pop();
            }
            8
        }
        other => sign_extended(other),
    };
    let at = d.exception;
    e.mem.set_u32(at, kind);
    let name = d.descriptor.wrapping_add(1);
    e.mem.set_u32(at + 4, name);
    if d.flags & 1 == 0 {
        e.mem.set_u64(at + 8, arguments[0].to_bits());
        if e.mem.u8(name.wrapping_add(0xc)) != 1 {
            e.mem.set_u64(at + 0x10, arguments[1].to_bits());
        }
    }
    let result = d.fpu.pop().store64();
    e.mem.set_u64(at + 0x18, result.to_bits());
    let slot = at + 0x20;
    e.mem.set_u16(slot, d.saved);
    let operation = sign_extended(e.mem.u8(d.descriptor.wrapping_add(0xe)));
    typed_call!(
        FAMILY,
        0x00ee_1b04,
        super::math::except_87(e, operation, Ptr::new(at), Ptr::new(slot))
    );
    let back = load_double(e, at + 0x18);
    set_x87_control_word(e, d.saved);
    back
}

/// The tail's scaling of an underflowed (`underflow`) or overflowed result, returning the error
/// type (4 or 3): `FSCALE` by the scale, and the factor applied while the magnitude is below
/// (underflow: `JNC` skips) or above (overflow: `JBE` skips) the bound.
fn tail_scale(e: &Engine, d: &mut Dispatch, underflow: bool) -> u32 {
    let (scale, bound, factor, kind) = if underflow {
        (
            TAIL_UNDERFLOW_SCALE,
            TAIL_UNDERFLOW_BOUND,
            TAIL_UNDERFLOW_FACTOR,
            4,
        )
    } else {
        (
            TAIL_OVERFLOW_SCALE,
            TAIL_OVERFLOW_BOUND,
            TAIL_OVERFLOW_FACTOR,
            3,
        )
    };
    let scaled = x87_fscale(d.fpu.st(0), load_double(e, scale));
    d.fpu.set(0, scaled);
    let ah = fcom_ah(x87_fabs(scaled), double_operand(e, bound));
    let multiply = if underflow {
        ah & 0x01 != 0
    } else {
        ah & 0x41 == 0
    };
    if multiply {
        let product = x87_fmul(scaled, double_operand(e, factor));
        d.fpu.set(0, product);
    }
    kind
}

/// The frame of the tail's registered forms: from `state` the error kind (bits 0 to 7), the flags
/// (bits 8 to 15) and the saved control word (bits 16 to 31); `ST0` taken exactly.
fn tail_frame(d: &mut Dispatch, state: u32, st0: f64) {
    d.kind = low_byte(state);
    d.flags = low_byte(state >> 8);
    d.saved = low_half(state >> 16);
    d.fpu.push(ext_of_double(st0.to_bits()));
}

// Typed from 00ed6133
/// The `__ctrandisp` entry of the dispatch tail (no label): flag bit 0 cleared (`AND byte
/// [EBP-0x2c8], 0xfe`: the arguments are on the stack), then the tail (`00ed613a`). Registered
/// with the descriptor, the frame's state ([`tail_frame`]), `ST0` and the two arguments above the
/// dispatcher's return address; `ST0` afterwards.
pub fn dispatch_tail_from_ctrandisp(
    e: &mut Engine,
    descriptor: u32,
    state: u32,
    st0: f64,
    y: f64,
    x: f64,
) -> f64 {
    with_dispatch(e, descriptor, |e, d| {
        tail_frame(d, state, st0);
        dispatch_tail_from_ctrandisp_in(e, d, &[y, x]).store64()
    })
}

// Typed from 00ed613a
/// The dispatch tail (no label; [`dispatch_tail_in`]), registered as
/// [`dispatch_tail_from_ctrandisp`].
pub fn dispatch_tail(e: &mut Engine, descriptor: u32, state: u32, st0: f64, y: f64, x: f64) -> f64 {
    with_dispatch(e, descriptor, |e, d| {
        tail_frame(d, state, st0);
        dispatch_tail_in(e, d, &[y, x]).store64()
    })
}

// ---- pow's helpers ------------------------------------------------------------------------------

// Typed from 00ed9491
/// Which integer `ST0` is (no label; `pow`'s handlers call it; the stack is left as it was):
/// `FRNDINT` of a copy compared with it; not equal answers 0; otherwise the value times the double
/// at `011c2762`, `FRNDINT` of a copy compared with that: equal answers 2 (even), else 1 (odd). An
/// unordered compare sets C3 and counts as equal.
pub fn integer_parity(e: &mut Engine, st0: f64) -> u32 {
    let x = ext_of_double(st0.to_bits());
    if fcom_ah(x87_frndint(x), x) & 0x40 == 0 {
        return 0;
    }
    let half = x87_fmul(x, double_operand(e, INTEGER_HALF));
    if fcom_ah(x87_frndint(half), half) & 0x40 != 0 {
        2
    } else {
        1
    }
}

// Typed from 00ed94f7
/// `__d_inttype`, cdecl, the double: 0 for a denormal (`__fpclass` & 0x90) or a value `__frnd`
/// changes (or unordered), else 2 when half of it (`FMUL` by `01011588`, stored as a double) is
/// unchanged by `__frnd`, otherwise 1.
pub fn d_inttype(e: &mut Engine, x: f64) -> u32 {
    let copy = x87_load64(x.to_bits());
    let class = e.call(FPCLASS, &args![copy]).u32();
    if class & 0x90 != 0 {
        return 0;
    }
    let rounded: f64 = typed_call!(FAMILY, 0x00ee_23bc, super::crt_c::frnd(e, copy));
    let ah = fcom_ah(X87Ext::load64(rounded), ext_of_double(x.to_bits()));
    if jp_taken(ah, 0x44) {
        return 0;
    }
    let half = x87_fmul(ext_of_double(x.to_bits()), double_operand(e, INTTYPE_HALF)).store64();
    let rounded: f64 = typed_call!(FAMILY, 0x00ee_23bc, super::crt_c::frnd(e, half));
    let ah = fcom_ah(X87Ext::load64(rounded), X87Ext::load64(half));
    if jp_taken(ah, 0x44) {
        1
    } else {
        2
    }
}

/// `FSTP qword [result]` of a register.
fn store(e: &mut Engine, result: u32, value: X87Ext) {
    e.mem.set_u64(result, value.store64().to_bits());
}

// Typed from 00ed955d
/// `pow`'s special-value helper (no label), cdecl: (base, exponent, pointer to the result),
/// answering 0 or 1 (a domain error). The comparisons run on the x87 on `|x|` (`FCHS` unless `0`
/// compares below or equal to `x`, or unordered). An exponent of +infinity stores +infinity
/// (`011c24f8`) for `|x| > 1`, 0 below 1 and 1 at 1 (or unordered); -infinity stores 0 above 1,
/// the infinity below 1, and at 1 (or unordered) the double `011c2500` with the answer 1. Otherwise
/// a base of +infinity (its low word zero) stores the infinity for a positive exponent, 0 for a
/// negative one and 1 for a zero (or unordered) one; -infinity stores for a positive exponent the
/// infinity (negated for an odd integer, `__d_inttype`), for a zero (or unordered) one 1, for a
/// negative one -0 (`011c2518`) for an odd integer and +0 otherwise. Any other pair stores nothing.
pub fn fn_00ed955d(e: &mut Engine, x: f64, y: f64, result: Ptr) -> u32 {
    let out = result.addr();
    let (x_low, x_high) = super::words(x.to_bits());
    let (y_low, y_high) = super::words(y.to_bits());
    let y_operand = ext_of_double(y.to_bits());
    let zero = X87Ext::load64(0.0);
    let one = X87Ext::load64(1.0);
    let mut base = X87Ext::load64(x);
    if fcom_ah(zero, ext_of_double(x.to_bits())) & 0x41 == 0 {
        base = x87_fchs(base);
    }
    if y_low == 0 && (y_high == 0x7ff0_0000 || y_high == 0xfff0_0000) {
        let ah = fcom_ah(one, base);
        let positive = y_high == 0x7ff0_0000;
        if !jp_taken(ah, 5) {
            // 1 below |x|.
            let value = if positive {
                load_double(e, POW_SPECIAL_INFINITY)
            } else {
                zero
            };
            store(e, out, value);
            return 0;
        }
        if positive {
            let value = if ah & 0x41 == 0 { zero } else { one };
            store(e, out, value);
            return 0;
        }
        // FCOMPP: |x| against 1.
        if !jp_taken(fcom_ah(base, one), 5) {
            store(e, out, load_double(e, POW_SPECIAL_INFINITY));
            return 0;
        }
        store(e, out, load_double(e, POW_SPECIAL_ONE_TO_MINUS_INFINITY));
        return 1;
    }
    if x_high == 0x7ff0_0000 {
        if x_low != 0 {
            return 0;
        }
        let ah = fcom_ah(zero, y_operand);
        let value = if !jp_taken(ah, 5) {
            load_double(e, POW_SPECIAL_INFINITY)
        } else if ah & 0x41 == 0 {
            zero
        } else {
            one
        };
        store(e, out, value);
        return 0;
    }
    if x_high != 0xfff0_0000 || x_low != 0 {
        return 0;
    }
    let kind: u32 = typed_call!(FAMILY, 0x00ed_94f7, d_inttype(e, x87_load64(y.to_bits())));
    let ah = fcom_ah(zero, y_operand);
    let value = if !jp_taken(ah, 5) {
        let infinity = load_double(e, POW_SPECIAL_INFINITY);
        if kind == 1 {
            x87_fchs(infinity)
        } else {
            infinity
        }
    } else if ah & 0x41 != 0 {
        one
    } else if kind == 1 {
        load_double(e, POW_SPECIAL_MINUS_ZERO)
    } else {
        zero
    };
    store(e, out, value);
    0
}

/// This file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_60ae, cintrindisp1(u32, f64) -> f64),
        entry!(0x00ed_60eb, ctrandisp2(u32, u32, f64, f64) -> f64),
        entry!(
            0x00ed_6133,
            dispatch_tail_from_ctrandisp(u32, u32, f64, f64, f64) -> f64
        ),
        entry!(
            0x00ed_613a,
            dispatch_tail(u32, u32, f64, f64, f64) -> f64
        ),
        entry!(0x00ed_6281, ctrandisp1(u32, u32, f64) -> f64),
        entry!(0x00ed_62b4, fn_00ed62b4(f64) -> f64),
        entry!(0x00ed_7cbc, atan2_finite(u32, f64, f64) -> EaxSt0),
        entry!(0x00ed_7d15, atan2_zero_y(u32, f64, f64) -> EaxSt0),
        entry!(0x00ed_7d38, atan2_half_pi(u32, f64, f64) -> EaxSt0),
        entry!(0x00ed_9301, exp_finite(u32, f64) -> EaxSt0),
        entry!(0x00ed_9400, exp_out_of_range(u32, f64) -> EaxSt0),
        entry!(0x00ed_9441, exp_infinite(u32, f64) -> EaxSt0),
        entry!(0x00ed_944e, exp_split(u32, f64) -> EaxSt0),
        entry!(0x00ed_9491, integer_parity(f64) -> u32),
        entry!(0x00ed_94f7, d_inttype(f64) -> u32),
        entry!(0x00ed_955d, fn_00ed955d(f64, f64, Ptr) -> u32),
    ]
}
