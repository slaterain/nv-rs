//! The floating-point part of the runtime's start-up, from the translation's `units/crt/fpinit.rs`
//! (batch core-009): `_fpmath`, the Pentium `FDIV` test (`_ms_p5_mp_test_fdiv`,
//! `_ms_p5_test_fdiv`), `__setdefaultprecision` and the `_controlfp_s` / `_control87` chain with
//! its control-word mappings (`_hw_cw`, `___hw_cw_sse2`) and `___set_fpsr_sse2` (LIBCMT of MSVC
//! 2008).
//!
//! The x87 control word is the engine's (`x87_control_word` for `FSTCW`, `set_x87_control_word`
//! for `FLDCW`). `MXCSR` is not tracked by the engine: every game thread runs with `0x1f80`
//! (measured), which `STMXCSR` reads here ([`MXCSR`]); a load of any other value stops the run, as
//! in the translation. The `FNCLEX` of `_fpmath` (`00ec5f6c`) clears, of the x87 exception
//! flags, the precision flag, the only one the engine keeps. `___set_fpsr_sse2`'s SEH frame (the
//! retry without the denormals-are-zero bit after a fault) is not modelled, as in the translation.
//!
//! **Floats.** Only the `FDIV` test computes one: `x - (x / y) * y` on the x87 helpers, at the
//! running thread's precision, as the exe does.

use super::{low_half, math, runtime, FAMILY};
use engine_core::units::crt::{set_x87_control_word, x87_control_word};
use engine_core::x87::{x87_div, x87_load64, x87_mul, x87_set_precision_flag, x87_sub};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `__invoke_watson` (`00ec7b08`, five words).
const INVOKE_WATSON: u32 = 0x00ec_7b08;
/// Where `_fpmath` keeps the `FDIV` test's answer (`_adjust_fdiv`, `0126fd94`).
const FDIV_RESULT: u32 = 0x0126_fd94;
/// `GetModuleHandleA` and `GetProcAddress` (import slots), and the strings `"KERNEL32"` and
/// `"IsProcessorFeaturePresent"` `_ms_p5_mp_test_fdiv` passes them.
const IMPORT_GET_MODULE_HANDLE_A: u32 = 0x00fd_f118;
const IMPORT_GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
const KERNEL32_ANSI: u32 = 0x010f_2a7c;
const IS_PROCESSOR_FEATURE_PRESENT_NAME: u32 = 0x010f_2a60;
/// The `FDIV` test's operands (`010f2a50` the dividend, `010f2a58` the divisor).
const FDIV_DIVIDEND: u32 = 0x010f_2a50;
const FDIV_DIVISOR: u32 = 0x010f_2a58;
/// `__sse2_available` (`01270a6c`) and the flag `___set_fpsr_sse2` reads before it keeps the
/// denormals-are-zero bit (`011c2538`).
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;
const DAZ_SUPPORTED: u32 = 0x011c_2538;
/// Every game thread's `MXCSR` (all exceptions masked, round to nearest).
const MXCSR: u32 = 0x1f80;
/// `EINVAL`.
const EINVAL: u32 = 0x16;

// Typed from 00ec5f4d
/// `_fpmath` (cdecl: whether to set the default precision): fills `_cfltcvt_tab`
/// (`__cfltcvt_init`), keeps the `FDIV` test's answer at `0126fd94`, sets the default precision
/// when asked (`__setdefaultprecision`) and clears the x87 exception flags (`FNCLEX` at
/// `00ec5f6c`; of them the engine keeps the precision flag).
pub fn fpmath(e: &mut Engine, init_precision: u32) {
    typed_call!(FAMILY, 0x00ec_5eed, super::scanf::cfltcvt_init(e));
    let fdiv = typed_call!(FAMILY, 0x00ed_2518, ms_p5_mp_test_fdiv(e));
    e.mem.set_u32(FDIV_RESULT, fdiv);
    if init_precision != 0 {
        typed_call!(FAMILY, 0x00ed_24af, setdefaultprecision(e));
    }
    x87_set_precision_flag(false);
}

// Typed from 00ed2518
/// `_ms_p5_mp_test_fdiv` (no arguments): `IsProcessorFeaturePresent(0)`
/// (`PF_FLOATING_POINT_PRECISION_ERRATA`) when `KERNEL32` has it (`GetModuleHandleA`,
/// `GetProcAddress`), its answer; otherwise `_ms_p5_test_fdiv` (a jump).
pub fn ms_p5_mp_test_fdiv(e: &mut Engine) -> u32 {
    let module = e
        .call(IMPORT_GET_MODULE_HANDLE_A, &args![KERNEL32_ANSI])
        .u32();
    if module != 0 {
        let present = e
            .call(
                IMPORT_GET_PROC_ADDRESS,
                &args![module, IS_PROCESSOR_FEATURE_PRESENT_NAME],
            )
            .u32();
        if present != 0 {
            return e.call(present, &args![0u32]).u32();
        }
    }
    typed_call!(FAMILY, 0x00ed_24da, ms_p5_test_fdiv(e))
}

// Typed from 00ed24da
/// `_ms_p5_test_fdiv` (no arguments): `x - (x / y) * y` for the operands at `010f2a50` and
/// `010f2a58` on the x87 at the running thread's precision; 1 when the result is above 1.0
/// (`FCOMP` with `C0`/`C2` tested: unordered gives 0), else 0.
pub fn ms_p5_test_fdiv(e: &mut Engine) -> u32 {
    let divisor = x87_load64(e.mem.u64(FDIV_DIVISOR));
    let dividend = x87_load64(e.mem.u64(FDIV_DIVIDEND));
    let quotient = x87_div(dividend, divisor);
    let product = x87_mul(quotient, divisor);
    let rest = x87_sub(dividend, product);
    u32::from(1.0 < rest)
}

// Typed from 00ed24af
/// `__setdefaultprecision` (no arguments): `_controlfp_s(NULL, _PC_53, _MCW_PC)`; a failure calls
/// `__invoke_watson`.
pub fn setdefaultprecision(e: &mut Engine) {
    let failed = typed_call!(
        FAMILY,
        0x00ee_1a98,
        controlfp_s(e, 0u32, 0x1_0000u32, 0x3_0000u32)
    );
    if failed != 0 {
        e.call(INVOKE_WATSON, &args![0u32, 0u32, 0u32, 0u32, 0u32]);
    }
}

// Typed from 00ee1a98
/// `_controlfp_s` (cdecl: current out, new, mask): the mask without `_EM_DENORMAL` (0x80000); new
/// bits under it outside the valid ones (`0xfcf0fce0`) are an invalid parameter (the current state
/// stored when asked, `EINVAL`, the report, 0x16). Otherwise `_control87(new, mask)`, stored at
/// `current` when given, and 0.
pub fn controlfp_s(e: &mut Engine, current: u32, new: u32, mask: u32) -> u32 {
    let mask = mask & 0xfff7_ffff;
    if new & mask & 0xfcf0_fce0 != 0 {
        if current != 0 {
            let state = typed_call!(FAMILY, 0x00ee_5bf0, control87(e, 0u32, 0u32));
            e.mem.set_u32(current, state);
        }
        let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
        e.mem.set_u32(slot.addr(), EINVAL);
        typed_call!(
            FAMILY,
            0x00ec_7c30,
            runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
        );
        return EINVAL;
    }
    let state = typed_call!(FAMILY, 0x00ee_5bf0, control87(e, new, mask));
    if current != 0 {
        e.mem.set_u32(current, state);
    }
    0
}

/// The x87 control word as `_control87`'s abstract bits (inlined twice): the exception masks
/// (invalid 0x10, zero-divide 8, overflow 4, underflow 2, inexact 1, denormal 0x80000), the
/// rounding (0x100 down, 0x200 up, 0x300 chop), the precision (0x20000 for 24 bits, 0x10000 for
/// 53, none for 64 or the reserved value) and infinity control (0x40000).
fn x87_abstract(word: u32) -> u32 {
    let mut a = 0;
    if word & 1 != 0 {
        a = 0x10;
    }
    if word & 4 != 0 {
        a |= 8;
    }
    if word & 8 != 0 {
        a |= 4;
    }
    if word & 0x10 != 0 {
        a |= 2;
    }
    if word & 0x20 != 0 {
        a |= 1;
    }
    if word & 2 != 0 {
        a |= 0x8_0000;
    }
    match word & 0xc00 {
        0x400 => a |= 0x100,
        0x800 => a |= 0x200,
        0xc00 => a |= 0x300,
        _ => {}
    }
    match word & 0x300 {
        0 => a |= 0x2_0000,
        0x200 => a |= 0x1_0000,
        _ => {}
    }
    if word & 0x1000 != 0 {
        a |= 0x4_0000;
    }
    a
}

/// `MXCSR` as `_control87`'s abstract bits (inlined twice): the exception masks (0x80 invalid,
/// 0x200 zero-divide, 0x400 overflow, 0x800 underflow, 0x1000 inexact, 0x100 denormal), the
/// rounding (0x2000, 0x4000, 0x6000) and the denormal control (0x40 DAZ: 0x2000000, 0x8000 FTZ:
/// 0x3000000, both: 0x1000000).
fn sse_abstract(mxcsr: u32) -> u32 {
    let mut a = 0;
    if mxcsr & 0x80 != 0 {
        a = 0x10;
    }
    if mxcsr & 0x200 != 0 {
        a |= 8;
    }
    if mxcsr & 0x400 != 0 {
        a |= 4;
    }
    if mxcsr & 0x800 != 0 {
        a |= 2;
    }
    if mxcsr & 0x1000 != 0 {
        a |= 1;
    }
    if mxcsr & 0x100 != 0 {
        a |= 0x8_0000;
    }
    match mxcsr & 0x6000 {
        0x2000 => a |= 0x100,
        0x4000 => a |= 0x200,
        0x6000 => a |= 0x300,
        _ => {}
    }
    match mxcsr & 0x8040 {
        0x40 => a |= 0x200_0000,
        0x8000 => a |= 0x300_0000,
        0x8040 => a |= 0x100_0000,
        _ => {}
    }
    a
}

// Typed from 00ee5bf0
/// `_control87` (cdecl: new, mask): reads the x87 control word (`FSTCW`) as abstract bits; when
/// `(old & !mask) | (new & mask)` differs, loads it (`_hw_cw`, `FLDCW`) and reads it back. With
/// `__sse2_available` the same for `MXCSR` under the mask's SSE bits (`0x308031f`: `___hw_cw_sse2`,
/// `___set_fpsr_sse2`), and the answer is both states or'd, with `_EM_AMBIGUOUS` (0x80000000) when
/// they differ in the shared bits (`0x8031f`). Without SSE2 the answer is the x87 state.
pub fn control87(e: &mut Engine, new: u32, mask: u32) -> u32 {
    let old = x87_abstract(u32::from(x87_control_word(e)));
    let mut x87 = (!mask & old) | (new & mask);
    if x87 != old {
        let word = typed_call!(FAMILY, 0x00ee_5ac2, hw_cw(e, x87));
        set_x87_control_word(e, low_half(word));
        x87 = x87_abstract(u32::from(x87_control_word(e)));
    }
    if e.mem.u32(SSE2_AVAILABLE) == 0 {
        return x87;
    }
    let sse_mask = mask & 0x308_031f;
    let mut sse = sse_abstract(MXCSR);
    let wanted = (!sse_mask & sse) | (sse_mask & new);
    if wanted != sse {
        let mxcsr = typed_call!(FAMILY, 0x00ee_5b50, hw_cw_sse2(e, wanted));
        typed_call!(FAMILY, 0x00ed_5b3c, set_fpsr_sse2(e, mxcsr));
        sse = sse_abstract(MXCSR);
    }
    let mut result = sse | x87;
    if (sse ^ x87) & 0x8_031f != 0 {
        result |= 0x8000_0000;
    }
    result
}

// Typed from 00ee5ac2
/// `_hw_cw` (the abstract bits in `EBX`, passed first): the x87 control word for them, the inverse
/// of the mapping `_control87` reads with.
pub fn hw_cw(_e: &mut Engine, abstract_bits: u32) -> u32 {
    let a = abstract_bits;
    let mut word = 0;
    if a & 0x10 != 0 {
        word = 1;
    }
    if a & 8 != 0 {
        word |= 4;
    }
    if a & 4 != 0 {
        word |= 8;
    }
    if a & 2 != 0 {
        word |= 0x10;
    }
    if a & 1 != 0 {
        word |= 0x20;
    }
    if a & 0x8_0000 != 0 {
        word |= 2;
    }
    match a & 0x300 {
        0x100 => word |= 0x400,
        0x200 => word |= 0x800,
        0x300 => word |= 0xc00,
        _ => {}
    }
    match a & 0x3_0000 {
        0 => word |= 0x300,
        0x1_0000 => word |= 0x200,
        _ => {}
    }
    if a & 0x4_0000 != 0 {
        word |= 0x1000;
    }
    word
}

// Typed from 00ee5b50
/// `___hw_cw_sse2` (the abstract bits in `EDX`, passed first): the `MXCSR` value for them.
pub fn hw_cw_sse2(_e: &mut Engine, abstract_bits: u32) -> u32 {
    let a = abstract_bits;
    let mut mxcsr = 0;
    if a & 0x10 != 0 {
        mxcsr = 0x80;
    }
    if a & 8 != 0 {
        mxcsr |= 0x200;
    }
    if a & 4 != 0 {
        mxcsr |= 0x400;
    }
    if a & 2 != 0 {
        mxcsr |= 0x800;
    }
    if a & 1 != 0 {
        mxcsr |= 0x1000;
    }
    if a & 0x8_0000 != 0 {
        mxcsr |= 0x100;
    }
    match a & 0x300 {
        0x100 => mxcsr |= 0x2000,
        0x200 => mxcsr |= 0x4000,
        0x300 => mxcsr |= 0x6000,
        _ => {}
    }
    match a & 0x300_0000 {
        0x100_0000 => mxcsr |= 0x8040,
        0x200_0000 => mxcsr |= 0x40,
        0x300_0000 => mxcsr |= 0x8000,
        _ => {}
    }
    mxcsr
}

// Typed from 00ed5b3c
/// `___set_fpsr_sse2` (cdecl: the `MXCSR` value): with `__sse2_available`, loads it (`LDMXCSR`),
/// without the denormals-are-zero bit (0x40) unless the processor takes it (`011c2538`). Every
/// thread's `MXCSR` is `0x1f80`; loading that value changes nothing, any other stops the run.
pub fn set_fpsr_sse2(e: &mut Engine, value: u32) {
    if e.mem.u32(SSE2_AVAILABLE) == 0 {
        return;
    }
    let loaded = if value & 0x40 != 0 && e.mem.u32(DAZ_SUPPORTED) != 0 {
        value
    } else {
        value & 0xffff_ffbf
    };
    assert!(
        loaded == MXCSR,
        "LDMXCSR {loaded:#x}: MXCSR values other than {MXCSR:#x} are not modelled"
    );
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_5f4d, fpmath(u32)),
        entry!(0x00ed_2518, ms_p5_mp_test_fdiv() -> u32),
        entry!(0x00ed_24da, ms_p5_test_fdiv() -> u32),
        entry!(0x00ed_24af, setdefaultprecision()),
        entry!(0x00ee_1a98, controlfp_s(u32, u32, u32) -> u32),
        entry!(0x00ee_5bf0, control87(u32, u32) -> u32),
        entry!(0x00ee_5ac2, hw_cw(u32) -> u32),
        entry!(0x00ee_5b50, hw_cw_sse2(u32) -> u32),
        entry!(0x00ed_5b3c, set_fpsr_sse2(u32)),
    ]
}
