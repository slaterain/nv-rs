//! The C runtime's SSE2 maths entry points and one small routine, typed natively.
//!
//! The SSE2 bodies of `atan`, `asin`, `acos`, `log` and `exp` are split in the exe into a stack
//! form (the double above the return address) and a register form (`ST0` in); each stores its
//! argument and falls into the core that follows. The cores are separate entries, so these typed
//! forms keep the exe's shape: the argument is handed to the core at its address, exactly as the
//! translation calls it, and the core stays the one implementation of the algorithm.
//!
//! `fmod` is the same shape: its entry loads the descriptor and jumps to `__ctrandisp2`.
//!
//! `___removelocaleref` is small enough to be written out: the walk over a locale info's
//! reference counts.

use engine_core::x87::x87_load64;
use engine_core::{args, Engine};

/// The cores the stack and register forms fall into.
const ATAN_SSE2_CORE: u32 = 0x00ed_5d9e;
const ASIN_SSE2_CORE: u32 = 0x00ed_773e;
const ACOS_SSE2_CORE: u32 = 0x00ed_9b1e;
const LOG_SSE2_CORE: u32 = 0x00ed_bafe;
const EXP_SSE2_CORE: u32 = 0x00ed_bd6e;
/// `__ctrandisp2` and `fmod`'s descriptor (`"fmod"`, two arguments, operation 0x16).
const CTRANDISP2: u32 = 0x00ed_60eb;
const FMOD_DESCRIPTOR: u32 = 0x011c_18e0;
/// `InterlockedDecrement`'s import slot.
const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The C locale's category names (`011c2318`).
const C_LOCALE_NAMES: u32 = 0x011c_2318;

// Typed from 00ed5d98
/// The stack form of `atan`'s SSE2 body: the core `00ed5d9e` with the double above the return
/// address.
pub fn atan_sse2_stack(e: &mut Engine, x: f64) -> f64 {
    e.call(ATAN_SSE2_CORE, &args![x]).f64()
}

// Typed from 00ed7738
/// The stack form of `asin`'s SSE2 body: the core `00ed773e` with the double above the return
/// address.
pub fn asin_sse2_stack(e: &mut Engine, x: f64) -> f64 {
    e.call(ASIN_SSE2_CORE, &args![x]).f64()
}

// Typed from 00ed7720
/// The register form of `asin`'s SSE2 body: `ST0` stored as a double (`FSTP`, a signalling NaN
/// quiet) and the core `00ed773e` called with it.
pub fn asin_sse2_register(e: &mut Engine, st0: f64) -> f64 {
    let stored = x87_load64(st0.to_bits());
    e.call(ASIN_SSE2_CORE, &args![stored]).f64()
}

// Typed from 00ed9b18
/// The stack form of `acos`'s SSE2 body: the core `00ed9b1e` with the double above the return
/// address.
pub fn acos_sse2_stack(e: &mut Engine, x: f64) -> f64 {
    e.call(ACOS_SSE2_CORE, &args![x]).f64()
}

// Typed from 00edbaf8
/// The stack form of `log`'s SSE2 body: the core `00edbafe` with the double above the return
/// address.
pub fn log_sse2_stack(e: &mut Engine, x: f64) -> f64 {
    e.call(LOG_SSE2_CORE, &args![x]).f64()
}

// Typed from 00edbd68
/// The stack form of `exp`'s SSE2 body: the core `00edbd6e` with the double above the return
/// address.
pub fn exp_sse2_stack(e: &mut Engine, x: f64) -> f64 {
    e.call(EXP_SSE2_CORE, &args![x]).f64()
}

// Typed from 00ec9130
/// `fmod`, cdecl (`y` then `x`): the descriptor loaded and `__ctrandisp2` jumped to.
pub fn fmod(e: &mut Engine, y: f64, x: f64) -> f64 {
    e.call(CTRANDISP2, &args![FMOD_DESCRIPTOR, 0u32, y, x])
        .f64()
}

// Typed from 00ecf645
/// `___removelocaleref`, cdecl (locale info): every reference count of a non-null info lowered
/// (`InterlockedDecrement`), and the info returned.
pub fn removelocaleref(e: &mut Engine, info: u32) -> u32 {
    if info != 0 {
        locale_counts(e, info, IMPORT_INTERLOCKED_DECREMENT);
    }
    info
}

/// Applies `step` to every count of the locale info `info`, in the order the CRT walks them: the
/// info, its `lconv` counts (+0xB0, +0xB8, +0xB4, +0xC0), the six categories' name and wide-name
/// counts that are not the C locale's, and the `lc_time` count (+0xD4's +0xB4).
fn locale_counts(e: &mut Engine, info: u32, step: u32) {
    e.call(step, &args![info]);
    for offset in [0xb0, 0xb8, 0xb4, 0xc0] {
        let count = e.mem.u32(info + offset);
        if count != 0 {
            e.call(step, &args![count]);
        }
    }
    let mut category = info + 0x50;
    for _ in 0..6 {
        if e.mem.u32(category - 8) != C_LOCALE_NAMES {
            let count = e.mem.u32(category);
            if count != 0 {
                e.call(step, &args![count]);
            }
        }
        if e.mem.u32(category - 4) != 0 {
            let count = e.mem.u32(category + 4);
            if count != 0 {
                e.call(step, &args![count]);
            }
        }
        category += 0x10;
    }
    let time = e.mem.u32(info + 0xd4);
    e.call(step, &args![time.wrapping_add(0xb4)]);
}
