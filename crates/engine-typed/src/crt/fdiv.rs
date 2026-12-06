//! The C runtime's Pentium `FDIV`/`FPREM` workaround (MSVC 2008 LIBCMT): the division routine
//! (`00ed62f0`), the register-form dispatcher (`00ed6407`) with the 48 fragments of its table
//! (`011c259e`) that divide, the register entries (`00ed68a6`, `00ed68b9`, `00ed6acc`,
//! `00ed6ae1`), the memory-operand entries (`00ed68cc` to `00ed6a98`) and the partial remainder
//! (`00ed6cfc` with its body `00ed6af6`). The exe runs them in place of `FDIV` and `FPREM` only
//! with the Pentium flaw flag (`0126fd94`) at 1.
//!
//! **Registers.** The routines keep their operands on the x87 register stack ([`Registers`], the
//! extended values) and hand them to each other through frame slots (`FSTP tbyte`, `FLD tbyte`,
//! which keep every bit). Here they are handed over as values and no frame is built: the tests the
//! exe makes on a slot's words (a divisor's significand and exponent words) read the value's. A
//! fragment's `FXCH`es, `FLD ST0` and the slot at +0x20 around its `CALL 00ed62f0` leave the stack
//! with one register replaced by the quotient and, for the popping forms, `ST0` gone: that is what
//! the fragments do here.
//!
//! **Forms.** Each is registered in the uniform form of its translation: `EAX`, then the registers
//! `ST0`, `ST1`, ... as doubles (as many as the words give for the dispatcher and the fragments,
//! [`Registers`]; `ST0` and `ST1` for the register entries and the partial remainder, `ST0` for a
//! memory entry, [`Stack`], whose Rust callers hand it a stack of any depth), then a memory entry's
//! operand words; words past those are not read. The routine and the partial remainder's body take
//! their frames' words, three to an extended value ([`Extended`]). The answer is a register rounded to a double (`ST0`, for a
//! fragment the register it writes, [`Written`]; nothing once a pop empties the stack), with the
//! condition codes in `EAX` for the partial remainder ([`Remainder`]).
//!
//! **Floats.** Both kinds of thread run these ([`super::CRT`]'s `Threads::Both`): every operation
//! goes through [`engine_core::x87`]'s exact helpers on the extended values, under the thread's
//! control word as the exe's `FNSTCW`/`FLDCW` leave it.
//!
//! **Callers.** `exp`'s and `fmod`'s math handlers (the translation's `units/crt/math.rs`) call
//! `00ed6ae1` and `00ed6cfc` with their extended register stack, which no uniform form carries (a
//! double would round it, and only `ST0` comes back): they reach these through
//! `engine_core::units::crt::fdiv::call_divide_st0_by_st1_kept` and `call_fprem_adjusted`, which run
//! [`NATIVE`] while the family goes direct, as Rust calls on the whole stack.
//!
//! Not modelled, as in the translation: the x87 status word. The stack-top field the memory-operand
//! entries test is the register count's ([`full_stack`]); the condition codes the partial remainder
//! answers are its `FPREM`'s.

use super::{low_half, low_word, signed, words};
use engine_core::abi::{Arg, Ret, RetVal};
use engine_core::units::crt::fdiv::Native;
use engine_core::units::crt::{set_x87_control_word, x87_control_word};
use engine_core::x87::{x87_fdiv, x87_fmul, x87_fprem, X87Ext};
use engine_core::Engine;

/// The divisor test table (`011c2540`, 16 bytes, by bits 59 to 62 of the divisor's significand: a
/// byte not 0 marks a divisor the routine scales first), the two scales (`011c2550`, `011c2554`,
/// floats: the second when the dividend's exponent is 1) and the scale of a denormal divisor
/// (`011c2558`, a float).
const FDIV_TABLE: u32 = 0x011c_2540;
const FDIV_SCALE: u32 = 0x011c_2550;
const FDIV_SCALE_EXPONENT_ONE: u32 = 0x011c_2554;
const FDIV_DENORMAL_SCALE: u32 = 0x011c_2558;
/// The register-form dispatcher's jump table (`011c259e`, 64 fragment addresses).
const FDIV_R_TABLE: u32 = 0x011c_259e;
/// The partial remainder's scale of a denormal divisor (`011c2574`) and its scale back
/// (`011c257c`), doubles.
const FPREM_DENORMAL_SCALE: u32 = 0x011c_2574;
const FPREM_UNSCALE: u32 = 0x011c_257c;
/// The condition codes C0, C1, C2 and C3: the part of the status word the model answers.
const CONDITION_CODES: u16 = 0x4700;
/// The exponent field of a sign-and-exponent word.
const EXPONENT: u16 = 0x7fff;

/// The x87 register stack of a routine, `ST0` last. As a uniform form's input: the words left, two
/// to a register (a double), `ST0` first; as its answer, `ST0` rounded to a double, nothing when the
/// stack is empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registers(pub Vec<X87Ext>);

impl Registers {
    /// `FLD`.
    fn push(&mut self, value: X87Ext) {
        self.0.push(value);
    }

    /// `FSTP`: the value popped.
    fn pop(&mut self) -> X87Ext {
        self.0.pop().expect("x87 stack underflow")
    }

    /// `ST(i)`.
    fn st(&self, i: usize) -> X87Ext {
        self.0[self.0.len() - 1 - i]
    }

    /// `ST(i)` replaced.
    fn set(&mut self, i: usize, value: X87Ext) {
        let at = self.0.len() - 1 - i;
        self.0[at] = value;
    }

    /// `FXCH ST(i)`.
    fn fxch(&mut self, i: usize) {
        let top = self.0.len() - 1;
        self.0.swap(top, top - i);
    }
}

impl Arg for Registers {
    /// As many as the words give.
    const WORDS: usize = 0;
    fn take(words: &[u32], i: &mut usize) -> Self {
        let mut st = Vec::new();
        while *i < words.len() {
            st.push(X87Ext::load64(f64::take(words, i)));
        }
        st.reverse();
        Registers(st)
    }
    fn put(self, out: &mut Vec<u32>) {
        for value in self.0.into_iter().rev() {
            value.store64().put(out);
        }
    }
}

/// A register stack whose uniform form gives its top `N` registers, `ST0` first, as doubles, and
/// no more (the words after them are not its); a Rust caller hands it a stack of any depth.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stack<const N: usize>(pub Registers);

impl<const N: usize> Arg for Stack<N> {
    const WORDS: usize = 2 * N;
    fn take(words: &[u32], i: &mut usize) -> Self {
        let mut st: Vec<X87Ext> = (0..N)
            .map(|_| X87Ext::load64(f64::take(words, i)))
            .collect();
        st.reverse();
        Stack(Registers(st))
    }
    fn put(self, out: &mut Vec<u32>) {
        for value in self.0 .0.into_iter().rev().take(N) {
            value.store64().put(out);
        }
    }
}

/// `ST(at)` rounded to a double as a uniform form's answer; nothing when the stack is empty.
fn register_answer(regs: &Registers, at: usize) -> Ret {
    if regs.0.is_empty() {
        return Ret::default();
    }
    Ret {
        st0: regs.st(at).store64(),
        ..Ret::default()
    }
}

impl RetVal for Registers {
    fn into_ret(self) -> Ret {
        register_answer(&self, 0)
    }
    fn from_ret(r: Ret) -> Self {
        Registers(vec![X87Ext::load64(r.st0)])
    }
}

/// An extended value as three words: the significand's low and high words, then the sign and
/// exponent in the low half of the third (as `FSTP tbyte` leaves it in a slot of three words).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extended(pub X87Ext);

impl Arg for Extended {
    const WORDS: usize = 3;
    fn take(words: &[u32], i: &mut usize) -> Self {
        let significand = u64::take(words, i);
        let sign_exponent = low_half(u32::take(words, i));
        Extended(X87Ext::from_parts(sign_exponent, significand))
    }
    fn put(self, out: &mut Vec<u32>) {
        self.0.significand().put(out);
        out.push(u32::from(self.0.sign_exponent()));
    }
}

/// A fragment's registers afterwards; as its answer, `ST(AT)`, the register it writes, rounded to a
/// double (nothing when its pop emptied the stack).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written<const AT: usize>(pub Registers);

impl<const AT: usize> RetVal for Written<AT> {
    fn into_ret(self) -> Ret {
        register_answer(&self.0, AT)
    }
    fn from_ret(r: Ret) -> Self {
        Written(Registers(vec![X87Ext::load64(r.st0); AT + 1]))
    }
}

/// What a partial remainder leaves: the registers (the remainder in `ST0`, the divisor in `ST1`) and
/// the condition codes of its status word. As an answer: `ST0` rounded to a double, the condition
/// codes in `EAX`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remainder {
    pub regs: Registers,
    pub status: u16,
}

impl RetVal for Remainder {
    fn into_ret(self) -> Ret {
        Ret {
            eax: u32::from(self.status),
            st0: self.regs.st(0).store64(),
            ..Ret::default()
        }
    }
    fn from_ret(r: Ret) -> Self {
        Remainder {
            regs: Registers(vec![X87Ext::load64(r.st0)]),
            status: low_half(r.eax),
        }
    }
}

/// A float memory operand of an arithmetic instruction (`FDIV dword ptr [..]`, `FMUL dword ptr
/// [..]`), widened exactly: a signalling NaN still signalling.
fn float_operand(bits: u32) -> X87Ext {
    if bits & 0x7f80_0000 != 0x7f80_0000 {
        return X87Ext::load32(bits);
    }
    let sign_exponent = (low_half(bits >> 16) & 0x8000) | EXPONENT;
    X87Ext::from_parts(
        sign_exponent,
        (1 << 63) | (u64::from(bits & 0x7f_ffff) << 40),
    )
}

/// A double memory operand of an arithmetic instruction (`FDIV qword ptr [..]`, `FMUL qword ptr
/// [..]`), widened exactly: an exponent of all ones keeps its fraction bits as they are, shifted
/// up by 11 under the integer bit.
fn double_operand(bits: u64) -> X87Ext {
    if bits & 0x7ff0_0000_0000_0000 != 0x7ff0_0000_0000_0000 {
        return X87Ext::load64(f64::from_bits(bits));
    }
    let (low, high) = words(bits);
    let sign_exponent = low_half((high | 0x7fff_0000) >> 16);
    let top = (high << 11) | (low >> 21);
    X87Ext::from_parts(sign_exponent, (u64::from(top) << 32) | u64::from(low << 11))
}

/// The exponent of an extended value.
fn exponent(value: X87Ext) -> u16 {
    value.sign_exponent() & EXPONENT
}

/// Its integer bit (significand bit 63).
fn integer_bit(value: X87Ext) -> bool {
    value.significand() >> 63 != 0
}

/// `FNSTCW` of the caller's word, then the word with every exception masked, 64-bit precision and
/// rounding to nearest loaded (`OR 0x33f`, `AND 0xf3ff`, `FLDCW`); the caller's word, for the `FLDCW`
/// that brings it back.
fn guard(e: &mut Engine) -> u16 {
    let caller = x87_control_word(e);
    set_x87_control_word(e, (caller | 0x33f) & 0xf3ff);
    caller
}

// ---- The division routine ----------------------------------------------------------------------

/// The division routine's work: `dividend / divisor` (`FLD` of the two slots, `FDIVP`), with the
/// divisors the flaw can hit scaled first. `tested` is the frame's divisor the tests read, the
/// register's at first:
///
/// - integer bit set, significand bits 56 to 58 all set, bits 59 to 62 marking a byte in the table
///   `011c2540`, exponent neither 0 nor 0x7fff: under the guarded word both registers are multiplied
///   by the float at `011c2550` (`011c2554` when the dividend's exponent is 1), the caller's word
///   comes back and they are divided;
/// - integer bit clear, exponent 0 and significand not 0 (a denormal), with a dividend whose integer
///   bit is clear and exponent 0, or whose integer bit is set and exponent is neither 0 nor 0x7fff:
///   under the guarded word the divisor register times the float at `011c2558` becomes the frame's
///   divisor, the caller's word comes back and the tests run again on it (`JMP 00ed62f8`); the
///   registers keep their operands;
/// - every other divisor divides at once (with a denormal one, under the caller's word again).
fn divide(e: &mut Engine, dividend: X87Ext, divisor: X87Ext) -> X87Ext {
    let mut tested = divisor;
    loop {
        // 00ed62f8: MOV EAX, [ESP+8]; ADD EAX, EAX; JNC 00ed638a.
        let high = low_word(tested.significand() >> 32);
        let (doubled, integer) = high.overflowing_add(high);
        if integer {
            let bits = doubled ^ 0x0e00_0000;
            if bits & 0x0e00_0000 != 0 || e.mem.u8(FDIV_TABLE + (bits >> 28)) == 0 {
                return x87_fdiv(dividend, divisor);
            }
            if matches!(exponent(tested), 0 | EXPONENT) {
                return x87_fdiv(dividend, divisor);
            }
            let caller = guard(e);
            let scale = if exponent(dividend) == 1 {
                FDIV_SCALE_EXPONENT_ONE
            } else {
                FDIV_SCALE
            };
            let scale = float_operand(e.mem.u32(scale));
            let divisor = x87_fmul(divisor, scale);
            let dividend = x87_fmul(dividend, scale);
            set_x87_control_word(e, caller);
            return x87_fdiv(dividend, divisor);
        }
        // 00ed638a: a zero significand, or an exponent not 0 (an unnormal), divides at once.
        if tested.significand() == 0 || exponent(tested) != 0 {
            return x87_fdiv(dividend, divisor);
        }
        let caller = guard(e);
        let rescale = match exponent(dividend) {
            0 => !integer_bit(dividend),
            EXPONENT => false,
            _ => integer_bit(dividend),
        };
        if !rescale {
            set_x87_control_word(e, caller);
            return x87_fdiv(dividend, divisor);
        }
        tested = x87_fmul(divisor, float_operand(e.mem.u32(FDIV_DENORMAL_SCALE)));
        set_x87_control_word(e, caller);
    }
}

// Typed from 00ed62f0
/// The division routine (no Ghidra name; `CALL`ed with its operands in the caller's frame: the
/// divisor's extended value at +0, the dividend's at +0xc, the control-word slots at +0x18 and
/// +0x1c): `ST0` = `dividend / divisor` ([`divide`]). The slots' words are scratch the routine
/// writes before it reads them.
pub fn fdiv_routine(
    e: &mut Engine,
    divisor: Extended,
    dividend: Extended,
    _word_slot: u32,
    _guarded_slot: u32,
) -> f64 {
    divide(e, dividend.0, divisor.0).store64()
}

// ---- The register forms ------------------------------------------------------------------------

/// `INT 6` after `ADD ESP, 0x2c`: the invalid-opcode exception, which the engine cannot dispatch,
/// so it stops.
fn invalid_selector(addr: u32) -> ! {
    panic!(
        "{addr:08x}: INT 6 (invalid opcode) in the FDIV workaround's register forms: \
         structured exceptions are not provided"
    );
}

// Typed from 00ed6407
/// The register-form dispatcher (inside `00ed62f0`'s body; no Ghidra name; `EAX` the selector: bits
/// 0 to 2 the form, bits 3 to 5 the register `i`): a jump through the table at `011c259e` by
/// `EAX & 0x3f` to the fragment for it. Forms 0 to 7 of a register: `FDIV ST0, STi`, an invalid
/// opcode, `FDIVR ST0, STi`, an invalid opcode, `FDIV STi, ST0`, `FDIVP STi, ST0`, `FDIVR STi, ST0`
/// and `FDIVRP STi, ST0`; register 0's are plain instructions on `ST0`.
pub fn fdiv_registers(e: &mut Engine, selector: u32, regs: Registers) -> Registers {
    let target = e.mem.u32(FDIV_R_TABLE + (selector & 0x3f) * 4);
    match target {
        0x00ed_6414 => form0_st0(e, regs).0,
        0x00ed_641f => form2_st0(e, regs).0,
        0x00ed_642a => form4_st0(e, regs).0,
        0x00ed_6430 => form5_st0(e, regs).0,
        0x00ed_6436 => form6_st0(e, regs).0,
        0x00ed_643c => form7_st0(e, regs).0,
        0x00ed_6442 => form0_st1(e, regs).0,
        0x00ed_6463 => form2_st1(e, regs).0,
        0x00ed_647e => form4_st1(e, regs).0,
        0x00ed_649a => form5_st1(e, regs).0,
        0x00ed_64aa => form6_st1(e, regs).0,
        0x00ed_64be => form7_st1(e, regs).0,
        0x00ed_64ce => form0_st2(e, regs).0,
        0x00ed_64f3 => form2_st2(e, regs).0,
        0x00ed_6512 => form4_st2(e, regs).0,
        0x00ed_6532 => form5_st2(e, regs).0,
        0x00ed_6546 => form6_st2(e, regs).0,
        0x00ed_655e => form7_st2(e, regs).0,
        0x00ed_6572 => form0_st3(e, regs).0,
        0x00ed_6597 => form2_st3(e, regs).0,
        0x00ed_65b6 => form4_st3(e, regs).0,
        0x00ed_65d6 => form5_st3(e, regs).0,
        0x00ed_65ea => form6_st3(e, regs).0,
        0x00ed_6602 => form7_st3(e, regs).0,
        0x00ed_6616 => form0_st4(e, regs).0,
        0x00ed_663b => form2_st4(e, regs).0,
        0x00ed_665a => form4_st4(e, regs).0,
        0x00ed_667a => form5_st4(e, regs).0,
        0x00ed_668e => form6_st4(e, regs).0,
        0x00ed_66a6 => form7_st4(e, regs).0,
        0x00ed_66ba => form0_st5(e, regs).0,
        0x00ed_66df => form2_st5(e, regs).0,
        0x00ed_66fe => form4_st5(e, regs).0,
        0x00ed_671e => form5_st5(e, regs).0,
        0x00ed_6732 => form6_st5(e, regs).0,
        0x00ed_674a => form7_st5(e, regs).0,
        0x00ed_675e => form0_st6(e, regs).0,
        0x00ed_6783 => form2_st6(e, regs).0,
        0x00ed_67a2 => form4_st6(e, regs).0,
        0x00ed_67c2 => form5_st6(e, regs).0,
        0x00ed_67d6 => form6_st6(e, regs).0,
        0x00ed_67ee => form7_st6(e, regs).0,
        0x00ed_6802 => form0_st7(e, regs).0,
        0x00ed_6827 => form2_st7(e, regs).0,
        0x00ed_6846 => form4_st7(e, regs).0,
        0x00ed_6866 => form5_st7(e, regs).0,
        0x00ed_687a => form6_st7(e, regs).0,
        0x00ed_6892 => form7_st7(e, regs).0,
        0x00ed_641a | 0x00ed_6425 | 0x00ed_645e | 0x00ed_6479 | 0x00ed_64ee | 0x00ed_650d
        | 0x00ed_6592 | 0x00ed_65b1 | 0x00ed_6636 | 0x00ed_6655 | 0x00ed_66da | 0x00ed_66f9
        | 0x00ed_677e | 0x00ed_679d | 0x00ed_6822 | 0x00ed_6841 => invalid_selector(target),
        _ => panic!("{target:08x}: the FDIV dispatcher's table names no fragment there"),
    }
}

/// `ST(at)` = `ST(dividend) / ST(divisor)` through the routine: the fragment's two `FSTP tbyte`s
/// into the frame's slots, `CALL 00ed62f0`, and the registers put back around the quotient.
fn divide_registers(
    e: &mut Engine,
    regs: &mut Registers,
    at: usize,
    dividend: usize,
    divisor: usize,
) {
    let quotient = divide(e, regs.st(dividend), regs.st(divisor));
    regs.set(at, quotient);
}

// ---- The fragments (the table at 011c259e, in its order) ---------------------------------------

// Typed from 00ed6414
/// Selector 0x00, `FDIV ST0, ST0` (`D8 F0`): `ST0 = ST0 / ST0`, without the routine.
pub fn form0_st0(_e: &mut Engine, mut regs: Registers) -> Written<0> {
    let quotient = x87_fdiv(regs.st(0), regs.st(0));
    regs.set(0, quotient);
    Written(regs)
}

// Typed from 00ed641f
/// Selector 0x02, `FDIVR ST0, ST0` (`D8 F8`): `ST0 = ST0 / ST0`, without the routine.
pub fn form2_st0(_e: &mut Engine, mut regs: Registers) -> Written<0> {
    let quotient = x87_fdiv(regs.st(0), regs.st(0));
    regs.set(0, quotient);
    Written(regs)
}

// Typed from 00ed642a
/// Selector 0x04, `FDIV ST0, ST0` (`D8 F0`): `ST0 = ST0 / ST0`, without the routine.
pub fn form4_st0(_e: &mut Engine, mut regs: Registers) -> Written<0> {
    let quotient = x87_fdiv(regs.st(0), regs.st(0));
    regs.set(0, quotient);
    Written(regs)
}

// Typed from 00ed6430
/// Selector 0x05, `FDIVP ST0, ST0` (`DE F8`): `ST0 = ST0 / ST0`, then popped, without the routine.
pub fn form5_st0(_e: &mut Engine, mut regs: Registers) -> Written<0> {
    let quotient = x87_fdiv(regs.st(0), regs.st(0));
    regs.set(0, quotient);
    regs.pop();
    Written(regs)
}

// Typed from 00ed6436
/// Selector 0x06, `FDIVR ST0, ST0` (`D8 F8`): `ST0 = ST0 / ST0`, without the routine.
pub fn form6_st0(_e: &mut Engine, mut regs: Registers) -> Written<0> {
    let quotient = x87_fdiv(regs.st(0), regs.st(0));
    regs.set(0, quotient);
    Written(regs)
}

// Typed from 00ed643c
/// Selector 0x07, `FDIVRP ST0, ST0` (`DE F0`): `ST0 = ST0 / ST0`, then popped, without the routine.
pub fn form7_st0(_e: &mut Engine, mut regs: Registers) -> Written<0> {
    let quotient = x87_fdiv(regs.st(0), regs.st(0));
    regs.set(0, quotient);
    regs.pop();
    Written(regs)
}

// Typed from 00ed6442
/// Selector 0x08, `FDIV ST0, ST1`: `ST0 = ST0 / ST1` through the routine.
pub fn form0_st1(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 0, 1);
    Written(regs)
}

// Typed from 00ed6463
/// Selector 0x0a, `FDIVR ST0, ST1`: `ST0 = ST1 / ST0` through the routine.
pub fn form2_st1(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 1, 0);
    Written(regs)
}

// Typed from 00ed647e
/// Selector 0x0c, `FDIV ST1, ST0`: `ST1 = ST1 / ST0` through the routine.
pub fn form4_st1(e: &mut Engine, mut regs: Registers) -> Written<1> {
    divide_registers(e, &mut regs, 1, 1, 0);
    Written(regs)
}

// Typed from 00ed649a
/// Selector 0x0d, `FDIVP ST1, ST0`: `ST1 = ST1 / ST0`, then `ST0` popped through the routine.
pub fn form5_st1(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 1, 1, 0);
    regs.pop();
    Written(regs)
}

// Typed from 00ed64aa
/// Selector 0x0e, `FDIVR ST1, ST0`: `ST1 = ST0 / ST1` through the routine.
pub fn form6_st1(e: &mut Engine, mut regs: Registers) -> Written<1> {
    divide_registers(e, &mut regs, 1, 0, 1);
    Written(regs)
}

// Typed from 00ed64be
/// Selector 0x0f, `FDIVRP ST1, ST0`: `ST1 = ST0 / ST1`, then `ST0` popped through the routine.
pub fn form7_st1(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 1, 0, 1);
    regs.pop();
    Written(regs)
}

// Typed from 00ed64ce
/// Selector 0x10, `FDIV ST0, ST2`: `ST0 = ST0 / ST2` through the routine.
pub fn form0_st2(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 0, 2);
    Written(regs)
}

// Typed from 00ed64f3
/// Selector 0x12, `FDIVR ST0, ST2`: `ST0 = ST2 / ST0` through the routine.
pub fn form2_st2(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 2, 0);
    Written(regs)
}

// Typed from 00ed6512
/// Selector 0x14, `FDIV ST2, ST0`: `ST2 = ST2 / ST0` through the routine.
pub fn form4_st2(e: &mut Engine, mut regs: Registers) -> Written<2> {
    divide_registers(e, &mut regs, 2, 2, 0);
    Written(regs)
}

// Typed from 00ed6532
/// Selector 0x15, `FDIVP ST2, ST0`: `ST2 = ST2 / ST0`, then `ST0` popped through the routine.
pub fn form5_st2(e: &mut Engine, mut regs: Registers) -> Written<1> {
    divide_registers(e, &mut regs, 2, 2, 0);
    regs.pop();
    Written(regs)
}

// Typed from 00ed6546
/// Selector 0x16, `FDIVR ST2, ST0`: `ST2 = ST0 / ST2` through the routine.
pub fn form6_st2(e: &mut Engine, mut regs: Registers) -> Written<2> {
    divide_registers(e, &mut regs, 2, 0, 2);
    Written(regs)
}

// Typed from 00ed655e
/// Selector 0x17, `FDIVRP ST2, ST0`: `ST2 = ST0 / ST2`, then `ST0` popped through the routine.
pub fn form7_st2(e: &mut Engine, mut regs: Registers) -> Written<1> {
    divide_registers(e, &mut regs, 2, 0, 2);
    regs.pop();
    Written(regs)
}

// Typed from 00ed6572
/// Selector 0x18, `FDIV ST0, ST3`: `ST0 = ST0 / ST3` through the routine.
pub fn form0_st3(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 0, 3);
    Written(regs)
}

// Typed from 00ed6597
/// Selector 0x1a, `FDIVR ST0, ST3`: `ST0 = ST3 / ST0` through the routine.
pub fn form2_st3(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 3, 0);
    Written(regs)
}

// Typed from 00ed65b6
/// Selector 0x1c, `FDIV ST3, ST0`: `ST3 = ST3 / ST0` through the routine.
pub fn form4_st3(e: &mut Engine, mut regs: Registers) -> Written<3> {
    divide_registers(e, &mut regs, 3, 3, 0);
    Written(regs)
}

// Typed from 00ed65d6
/// Selector 0x1d, `FDIVP ST3, ST0`: `ST3 = ST3 / ST0`, then `ST0` popped through the routine.
pub fn form5_st3(e: &mut Engine, mut regs: Registers) -> Written<2> {
    divide_registers(e, &mut regs, 3, 3, 0);
    regs.pop();
    Written(regs)
}

// Typed from 00ed65ea
/// Selector 0x1e, `FDIVR ST3, ST0`: `ST3 = ST0 / ST3` through the routine.
pub fn form6_st3(e: &mut Engine, mut regs: Registers) -> Written<3> {
    divide_registers(e, &mut regs, 3, 0, 3);
    Written(regs)
}

// Typed from 00ed6602
/// Selector 0x1f, `FDIVRP ST3, ST0`: `ST3 = ST0 / ST3`, then `ST0` popped through the routine.
pub fn form7_st3(e: &mut Engine, mut regs: Registers) -> Written<2> {
    divide_registers(e, &mut regs, 3, 0, 3);
    regs.pop();
    Written(regs)
}

// Typed from 00ed6616
/// Selector 0x20, `FDIV ST0, ST4`: `ST0 = ST0 / ST4` through the routine.
pub fn form0_st4(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 0, 4);
    Written(regs)
}

// Typed from 00ed663b
/// Selector 0x22, `FDIVR ST0, ST4`: `ST0 = ST4 / ST0` through the routine.
pub fn form2_st4(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 4, 0);
    Written(regs)
}

// Typed from 00ed665a
/// Selector 0x24, `FDIV ST4, ST0`: `ST4 = ST4 / ST0` through the routine.
pub fn form4_st4(e: &mut Engine, mut regs: Registers) -> Written<4> {
    divide_registers(e, &mut regs, 4, 4, 0);
    Written(regs)
}

// Typed from 00ed667a
/// Selector 0x25, `FDIVP ST4, ST0`: `ST4 = ST4 / ST0`, then `ST0` popped through the routine.
pub fn form5_st4(e: &mut Engine, mut regs: Registers) -> Written<3> {
    divide_registers(e, &mut regs, 4, 4, 0);
    regs.pop();
    Written(regs)
}

// Typed from 00ed668e
/// Selector 0x26, `FDIVR ST4, ST0`: `ST4 = ST0 / ST4` through the routine.
pub fn form6_st4(e: &mut Engine, mut regs: Registers) -> Written<4> {
    divide_registers(e, &mut regs, 4, 0, 4);
    Written(regs)
}

// Typed from 00ed66a6
/// Selector 0x27, `FDIVRP ST4, ST0`: `ST4 = ST0 / ST4`, then `ST0` popped through the routine.
pub fn form7_st4(e: &mut Engine, mut regs: Registers) -> Written<3> {
    divide_registers(e, &mut regs, 4, 0, 4);
    regs.pop();
    Written(regs)
}

// Typed from 00ed66ba
/// Selector 0x28, `FDIV ST0, ST5`: `ST0 = ST0 / ST5` through the routine.
pub fn form0_st5(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 0, 5);
    Written(regs)
}

// Typed from 00ed66df
/// Selector 0x2a, `FDIVR ST0, ST5`: `ST0 = ST5 / ST0` through the routine.
pub fn form2_st5(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 5, 0);
    Written(regs)
}

// Typed from 00ed66fe
/// Selector 0x2c, `FDIV ST5, ST0`: `ST5 = ST5 / ST0` through the routine.
pub fn form4_st5(e: &mut Engine, mut regs: Registers) -> Written<5> {
    divide_registers(e, &mut regs, 5, 5, 0);
    Written(regs)
}

// Typed from 00ed671e
/// Selector 0x2d, `FDIVP ST5, ST0`: `ST5 = ST5 / ST0`, then `ST0` popped through the routine.
pub fn form5_st5(e: &mut Engine, mut regs: Registers) -> Written<4> {
    divide_registers(e, &mut regs, 5, 5, 0);
    regs.pop();
    Written(regs)
}

// Typed from 00ed6732
/// Selector 0x2e, `FDIVR ST5, ST0`: `ST5 = ST0 / ST5` through the routine.
pub fn form6_st5(e: &mut Engine, mut regs: Registers) -> Written<5> {
    divide_registers(e, &mut regs, 5, 0, 5);
    Written(regs)
}

// Typed from 00ed674a
/// Selector 0x2f, `FDIVRP ST5, ST0`: `ST5 = ST0 / ST5`, then `ST0` popped through the routine.
pub fn form7_st5(e: &mut Engine, mut regs: Registers) -> Written<4> {
    divide_registers(e, &mut regs, 5, 0, 5);
    regs.pop();
    Written(regs)
}

// Typed from 00ed675e
/// Selector 0x30, `FDIV ST0, ST6`: `ST0 = ST0 / ST6` through the routine.
pub fn form0_st6(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 0, 6);
    Written(regs)
}

// Typed from 00ed6783
/// Selector 0x32, `FDIVR ST0, ST6`: `ST0 = ST6 / ST0` through the routine.
pub fn form2_st6(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 6, 0);
    Written(regs)
}

// Typed from 00ed67a2
/// Selector 0x34, `FDIV ST6, ST0`: `ST6 = ST6 / ST0` through the routine.
pub fn form4_st6(e: &mut Engine, mut regs: Registers) -> Written<6> {
    divide_registers(e, &mut regs, 6, 6, 0);
    Written(regs)
}

// Typed from 00ed67c2
/// Selector 0x35, `FDIVP ST6, ST0`: `ST6 = ST6 / ST0`, then `ST0` popped through the routine.
pub fn form5_st6(e: &mut Engine, mut regs: Registers) -> Written<5> {
    divide_registers(e, &mut regs, 6, 6, 0);
    regs.pop();
    Written(regs)
}

// Typed from 00ed67d6
/// Selector 0x36, `FDIVR ST6, ST0`: `ST6 = ST0 / ST6` through the routine.
pub fn form6_st6(e: &mut Engine, mut regs: Registers) -> Written<6> {
    divide_registers(e, &mut regs, 6, 0, 6);
    Written(regs)
}

// Typed from 00ed67ee
/// Selector 0x37, `FDIVRP ST6, ST0`: `ST6 = ST0 / ST6`, then `ST0` popped through the routine.
pub fn form7_st6(e: &mut Engine, mut regs: Registers) -> Written<5> {
    divide_registers(e, &mut regs, 6, 0, 6);
    regs.pop();
    Written(regs)
}

// Typed from 00ed6802
/// Selector 0x38, `FDIV ST0, ST7`: `ST0 = ST0 / ST7` through the routine.
pub fn form0_st7(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 0, 7);
    Written(regs)
}

// Typed from 00ed6827
/// Selector 0x3a, `FDIVR ST0, ST7`: `ST0 = ST7 / ST0` through the routine.
pub fn form2_st7(e: &mut Engine, mut regs: Registers) -> Written<0> {
    divide_registers(e, &mut regs, 0, 7, 0);
    Written(regs)
}

// Typed from 00ed6846
/// Selector 0x3c, `FDIV ST7, ST0`: `ST7 = ST7 / ST0` through the routine.
pub fn form4_st7(e: &mut Engine, mut regs: Registers) -> Written<7> {
    divide_registers(e, &mut regs, 7, 7, 0);
    Written(regs)
}

// Typed from 00ed6866
/// Selector 0x3d, `FDIVP ST7, ST0`: `ST7 = ST7 / ST0`, then `ST0` popped through the routine.
pub fn form5_st7(e: &mut Engine, mut regs: Registers) -> Written<6> {
    divide_registers(e, &mut regs, 7, 7, 0);
    regs.pop();
    Written(regs)
}

// Typed from 00ed687a
/// Selector 0x3e, `FDIVR ST7, ST0`: `ST7 = ST0 / ST7` through the routine.
pub fn form6_st7(e: &mut Engine, mut regs: Registers) -> Written<7> {
    divide_registers(e, &mut regs, 7, 0, 7);
    Written(regs)
}

// Typed from 00ed6892
/// Selector 0x3f, `FDIVRP ST7, ST0`: `ST7 = ST0 / ST7`, then `ST0` popped through the routine.
pub fn form7_st7(e: &mut Engine, mut regs: Registers) -> Written<6> {
    divide_registers(e, &mut regs, 7, 0, 7);
    regs.pop();
    Written(regs)
}

// ---- The register and memory-operand entries ---------------------------------------------------

/// `SUB ESP, 0x2c`, `ST0` and `ST1` into the frame's slots and `CALL 00ed62f0`: both popped and the
/// quotient pushed, `ST1 / ST0` when `ST0` went to the divisor slot, `ST0 / ST1` otherwise.
fn divide_popped(e: &mut Engine, mut regs: Registers, st0_is_divisor: bool) -> Registers {
    let st0 = regs.pop();
    let st1 = regs.pop();
    let quotient = if st0_is_divisor {
        divide(e, st1, st0)
    } else {
        divide(e, st0, st1)
    };
    regs.push(quotient);
    regs
}

// Typed from 00ed68a6
/// The memory-operand entries' division (no Ghidra name): `ST0` into the divisor slot, `ST1` into the
/// dividend slot (`FSTP tbyte [ESP]; FSTP tbyte [ESP+0xc]`) and the routine: `ST0 = ST1 / ST0` with
/// both popped.
pub fn divide_st1_by_st0(e: &mut Engine, regs: Stack<2>) -> Registers {
    divide_popped(e, regs.0, true)
}

// Typed from 00ed68b9
/// The reversed memory-operand entries' division (no Ghidra name): `ST0` into the dividend slot,
/// `ST1` into the divisor slot and the routine: `ST0 = ST0 / ST1` with both popped.
pub fn divide_st0_by_st1(e: &mut Engine, regs: Stack<2>) -> Registers {
    divide_popped(e, regs.0, false)
}

// Typed from 00ed6acc
/// A register entry (no Ghidra name; `EAX` kept, `PUSH EAX` .. `POP EAX`): as `00ed68a6`, `ST0 = ST1
/// / ST0` with both popped.
pub fn divide_st1_by_st0_kept(e: &mut Engine, regs: Stack<2>) -> Registers {
    divide_popped(e, regs.0, true)
}

// Typed from 00ed6ae1
/// A register entry (no Ghidra name; `EAX` kept; `exp`'s handler `00ed9301` calls it for `1 / x`
/// with the flaw flag set): as `00ed68b9`, `ST0 = ST0 / ST1` with both popped.
pub fn divide_st0_by_st1_kept(e: &mut Engine, regs: Stack<2>) -> Registers {
    divide_popped(e, regs.0, false)
}

/// Whether the stack-top field is 0 (`FNSTSW AX; AND EAX, 0x3800` gives 0): the engine keeps no
/// status word, so the model's field is the register count's, counted down from an empty stack's 0,
/// and it is 0 with eight registers.
fn full_stack(regs: &Registers) -> bool {
    regs.0.len() % 8 == 0
}

/// The memory-operand entries' common part (`00ed68dd` and its like): with the stack top not 0 the
/// operand is pushed and `divide` runs; with it 0 (a full stack) `ST0` and `ST1` change places,
/// `ST0` is kept in a 12-byte frame (`FXCH; SUB ESP, 0xc; FSTP tbyte [ESP]`), the operand is pushed,
/// `divide` runs, the kept register comes back and the two change places again (`FLD tbyte [ESP];
/// FXCH`).
fn memory_form(
    e: &mut Engine,
    mut regs: Registers,
    operand: X87Ext,
    divide: fn(&mut Engine, Stack<2>) -> Registers,
) -> Registers {
    if !full_stack(&regs) {
        regs.push(operand);
        return divide(e, Stack(regs));
    }
    regs.fxch(1);
    let kept = regs.pop();
    regs.push(operand);
    let mut regs = divide(e, Stack(regs));
    regs.push(kept);
    regs.fxch(1);
    regs
}

/// `FILD word`: the operand word's low half as a signed integer.
fn word_integer(operand: u32) -> X87Ext {
    let value = i16::from_ne_bytes(low_half(operand).to_ne_bytes());
    X87Ext::load64(f64::from(value))
}

/// `FILD dword`.
fn dword_integer(operand: u32) -> X87Ext {
    X87Ext::load64(f64::from(signed(operand)))
}

/// Whether a double's exponent is all ones (`AND EAX, 0x7ff00000` on its high word).
fn double_exponent_all_ones(operand: u64) -> bool {
    low_word(operand >> 32) & 0x7ff0_0000 == 0x7ff0_0000
}

// Typed from 00ed68cc
/// The `FDIV dword` entry (no Ghidra name; stdcall, the float on the stack, `RET 4`; `EAX` kept): a
/// float whose exponent is all ones (an infinity or a NaN) divides at once (`FDIV dword ptr
/// [ESP+8]`, `ST0 = ST0 / m`); otherwise `ST0 = ST0 / m` through `00ed68a6` ([`memory_form`], the
/// float loaded with `FLD dword`).
pub fn fdiv_m32(e: &mut Engine, regs: Stack<1>, operand: u32) -> Registers {
    let mut regs = regs.0;
    if operand & 0x7f80_0000 == 0x7f80_0000 {
        let quotient = x87_fdiv(regs.st(0), float_operand(operand));
        regs.set(0, quotient);
        return regs;
    }
    memory_form(e, regs, X87Ext::load32(operand), divide_st1_by_st0)
}

// Typed from 00ed6918
/// The `FDIV qword` entry (no Ghidra name; stdcall, the double on the stack, `RET 8`; `EAX` kept): a
/// double whose exponent is all ones divides at once (`FDIV qword ptr [ESP+8]`); otherwise `ST0 =
/// ST0 / m` through `00ed68a6` (the double loaded with `FLD qword`).
pub fn fdiv_m64(e: &mut Engine, regs: Stack<1>, operand: u64) -> Registers {
    let mut regs = regs.0;
    if double_exponent_all_ones(operand) {
        let quotient = x87_fdiv(regs.st(0), double_operand(operand));
        regs.set(0, quotient);
        return regs;
    }
    memory_form(
        e,
        regs,
        X87Ext::load64(f64::from_bits(operand)),
        divide_st1_by_st0,
    )
}

// Typed from 00ed6964
/// The `FIDIV word` entry (no Ghidra name; stdcall, one word whose low half is the integer, `RET 4`;
/// `EAX` kept): `ST0 = ST0 / m` through `00ed68a6` (`FILD word`).
pub fn fdiv_m16i(e: &mut Engine, regs: Stack<1>, operand: u32) -> Registers {
    memory_form(e, regs.0, word_integer(operand), divide_st1_by_st0)
}

// Typed from 00ed6998
/// The `FIDIV dword` entry (no Ghidra name; stdcall, `RET 4`; `EAX` kept): `ST0 = ST0 / m` through
/// `00ed68a6` (`FILD dword`).
pub fn fdiv_m32i(e: &mut Engine, regs: Stack<1>, operand: u32) -> Registers {
    memory_form(e, regs.0, dword_integer(operand), divide_st1_by_st0)
}

// Typed from 00ed69cc
/// The `FDIVR dword` entry (no Ghidra name; stdcall, `RET 4`; `EAX` kept): a float whose exponent is
/// all ones divides at once (`FDIVR dword ptr [ESP+8]`, `ST0 = m / ST0`); otherwise `ST0 = m / ST0`
/// through `00ed68b9`.
pub fn fdivr_m32(e: &mut Engine, regs: Stack<1>, operand: u32) -> Registers {
    let mut regs = regs.0;
    if operand & 0x7f80_0000 == 0x7f80_0000 {
        let quotient = x87_fdiv(float_operand(operand), regs.st(0));
        regs.set(0, quotient);
        return regs;
    }
    memory_form(e, regs, X87Ext::load32(operand), divide_st0_by_st1)
}

// Typed from 00ed6a18
/// The `FDIVR qword` entry (no Ghidra name; stdcall, `RET 8`; `EAX` kept): a double whose exponent is
/// all ones divides at once (`FDIVR qword ptr [ESP+8]`); otherwise `ST0 = m / ST0` through
/// `00ed68b9`.
pub fn fdivr_m64(e: &mut Engine, regs: Stack<1>, operand: u64) -> Registers {
    let mut regs = regs.0;
    if double_exponent_all_ones(operand) {
        let quotient = x87_fdiv(double_operand(operand), regs.st(0));
        regs.set(0, quotient);
        return regs;
    }
    memory_form(
        e,
        regs,
        X87Ext::load64(f64::from_bits(operand)),
        divide_st0_by_st1,
    )
}

// Typed from 00ed6a64
/// The `FIDIVR word` entry (no Ghidra name; stdcall, `RET 4`; `EAX` kept): `ST0 = m / ST0` through
/// `00ed68b9` (`FILD word`).
pub fn fdivr_m16i(e: &mut Engine, regs: Stack<1>, operand: u32) -> Registers {
    memory_form(e, regs.0, word_integer(operand), divide_st0_by_st1)
}

// Typed from 00ed6a98
/// The `FIDIVR dword` entry (no Ghidra name; stdcall, `RET 4`; `EAX` kept): `ST0 = m / ST0` through
/// `00ed68b9` (`FILD dword`).
pub fn fdivr_m32i(e: &mut Engine, regs: Stack<1>, operand: u32) -> Registers {
    memory_form(e, regs.0, dword_integer(operand), divide_st0_by_st1)
}

// ---- The partial remainder ---------------------------------------------------------------------

// Typed from 00ed6af6
/// The partial remainder's body (no Ghidra name; `EAX`, `EBX`, `ECX` kept; `EDX` the flags of
/// `00ed6cfc`: bit 0 both operands scaled, bit 1 the divisor kept at +0xc; its frame the caller's:
/// the divisor at +0, the kept divisor at +0xc, the dividend at +0x18). `FLD` of the divisor and the
/// dividend and `FPREM` (`00ed6c90`); then, with a flag of `EDX` set, bit 0 scales the remainder back
/// (the double at `011c257c`, under the word with 64-bit precision: `OR 0x300`), the kept divisor
/// replaces `ST1`, and C3, C1 and C0 come back as they were after the `FPREM` (`FNSTENV`, `AND
/// 0xbcff`, `OR`, `FLDENV`), which leaves the condition codes the `FPREM`'s. Leaves `ST0` the
/// remainder and `ST1` the divisor.
///
/// The exe's long way (`00ed6b20` to `00ed6c8e`: the dividend reduced by `FPREM`s with the divisor's
/// exponent brought up, or a shift-and-subtract loop) cannot be reached: its first test asks for the
/// divisor's significand bits 56 to 58 all set (`[ESP+0x16]` with `0x700`) and a later one for the
/// significand's high word doubled to be 0 (`[ESP+0x14]`, which holds those bits 24 to 26), so every
/// divisor jumps to the plain `FPREM`.
pub fn fprem_body(
    e: &mut Engine,
    edx: u32,
    divisor: Extended,
    kept: Extended,
    dividend: Extended,
) -> Remainder {
    let (mut remainder, status) = x87_fprem(dividend.0, divisor.0);
    let status = status & CONDITION_CODES;
    let mut st1 = divisor.0;
    if edx & 3 != 0 {
        if edx & 1 != 0 {
            let word = x87_control_word(e);
            set_x87_control_word(e, word | 0x300);
            let unscale = double_operand(e.mem.u64(FPREM_UNSCALE));
            remainder = x87_fmul(remainder, unscale);
            set_x87_control_word(e, word);
        }
        st1 = kept.0;
    }
    Remainder {
        regs: Registers(vec![st1, remainder]),
        status,
    }
}

// Typed from 00ed6cfc
/// The partial remainder (no Ghidra name; `fmod`'s handler `00ec9144` calls it instead of `FPREM`
/// with the flaw flag set; `ST0` the dividend, `ST1` the divisor; `EDX` kept): both into a 0x30-byte
/// frame (the dividend at +0x18, the divisor at +0). A divisor with an exponent not 0 goes to the
/// body [`fprem_body`] at once (`EDX` 0). Otherwise a zero divisor (significand 0) gets a plain
/// `FPREM`; a denormal one is kept at +0xc (`EDX` bit 1), and under the caller's control word with
/// every exception masked and 64-bit precision (`OR 0x33f`): a dividend exponent up to 0x7fbe sets
/// `EDX` bit 0 and both are multiplied by the double at `011c2574`, the caller's word coming back
/// before the body; a larger one has the changed word stored again with 64-bit precision (`OR
/// 0x300`) loaded, and only the divisor multiplied, so the word the exe loads back before the body
/// is the changed one and stays. Leaves `ST0` the remainder and `ST1` the divisor; answers the
/// condition codes.
pub fn fprem_adjusted(e: &mut Engine, regs: Stack<2>) -> Remainder {
    let mut regs = regs.0;
    let dividend = regs.pop();
    let divisor = regs.pop();
    let left = if exponent(divisor) != 0 {
        fprem_body(
            e,
            0,
            Extended(divisor),
            Extended(divisor),
            Extended(dividend),
        )
    } else if divisor.significand() == 0 {
        // 00ed6da7: FPREM.
        let (remainder, status) = x87_fprem(dividend, divisor);
        Remainder {
            regs: Registers(vec![divisor, remainder]),
            status: status & CONDITION_CODES,
        }
    } else {
        let caller = x87_control_word(e);
        set_x87_control_word(e, caller | 0x33f);
        let scale = double_operand(e.mem.u64(FPREM_DENORMAL_SCALE));
        if exponent(dividend) <= 0x7fbe {
            let scaled_dividend = x87_fmul(dividend, scale);
            let scaled_divisor = x87_fmul(divisor, scale);
            set_x87_control_word(e, caller);
            fprem_body(
                e,
                3,
                Extended(scaled_divisor),
                Extended(divisor),
                Extended(scaled_dividend),
            )
        } else {
            // 00ed6d79: the changed word stored again, loaded with 64-bit precision and loaded back.
            let changed = x87_control_word(e);
            set_x87_control_word(e, changed | 0x300);
            let scaled_divisor = x87_fmul(divisor, scale);
            set_x87_control_word(e, changed);
            fprem_body(
                e,
                2,
                Extended(scaled_divisor),
                Extended(divisor),
                Extended(dividend),
            )
        }
    };
    regs.0.extend(left.regs.0);
    Remainder {
        regs,
        status: left.status,
    }
}

// ---- The translation's callers with a register stack ------------------------------------------

/// `00ed6ae1` and `00ed6cfc` for `exp`'s and `fmod`'s handlers in the translation, on their whole
/// register stack (`engine_core::units::crt::fdiv::install`, from this crate's `units::funcs`).
pub static NATIVE: Native = Native {
    family: super::FAMILY,
    divide_st0_by_st1_kept: divide_st0_by_st1_kept_on,
    fprem_adjusted: fprem_adjusted_on,
};

/// [`divide_st0_by_st1_kept`] on a caller's stack (`ST0` last).
fn divide_st0_by_st1_kept_on(e: &mut Engine, st: &mut Vec<X87Ext>) {
    *st = divide_st0_by_st1_kept(e, Stack(Registers(std::mem::take(st)))).0;
}

/// [`fprem_adjusted`] on a caller's stack (`ST0` last): the condition codes it leaves.
fn fprem_adjusted_on(e: &mut Engine, st: &mut Vec<X87Ext>) -> u16 {
    let left = fprem_adjusted(e, Stack(Registers(std::mem::take(st))));
    *st = left.regs.0;
    left.status
}
