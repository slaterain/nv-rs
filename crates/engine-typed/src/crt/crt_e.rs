//! The C runtime's SSE2 maths entry points (`acos`, `atan`, `exp`, `log`, `log10`), `atan2`, and
//! three start-up and I/O routines. Each SSE2 entry stores `ST0`, moves it into `XMM0` and jumps to
//! the core body that follows; the core bodies are translations, so the native entry does the same
//! store and calls the core at its exe address. `atan2` is `MOV EDX, descriptor; JMP __ctrandisp2`,
//! and the three routines reach `__encode_pointer`, `_errno` and the invalid-parameter report, the
//! family's natives, through `typed_call!`, and `free` by address.
//!
//! **Floats.** Every thread runs these, so the family's row is [`Threads::Both`]: `ST0` is loaded
//! with [`x87_load64`], which rounds as the running thread's control word says.

use super::FAMILY;
use engine_core::x87::x87_load64;
use engine_core::{args, typed_call, Engine, Ptr};

/// The cores of the SSE2 maths entries: `acos`, `atan`, `exp`, `log` and `log10`.
const ACOS_SSE2: u32 = 0x00ed_9b1e;
const ATAN_SSE2: u32 = 0x00ed_5d9e;
const EXP_SSE2: u32 = 0x00ed_bd6e;
const LOG_SSE2: u32 = 0x00ed_bafe;
const LOG10_SSE2: u32 = 0x00ed_d17e;
/// `__ctrandisp2` and the descriptor `atan2` holds (`"atan2"`, `011c26a0`).
const CTRANDISP2: u32 = 0x00ed_60eb;
const ATAN2_DESCRIPTOR: u32 = 0x011c_26a0;
/// The exception-handling hook `__encode_pointer` encodes, and where it is stored (`0126fe10`).
const EH_HOOK: u32 = 0x00ed_14b4;
const EH_HOOK_SLOT: u32 = 0x0126_fe10;
/// `free`.
const FREE: u32 = 0x00ecd291;
/// `EINVAL`.
const EINVAL: u32 = 0x16;

// Typed from 00edbae0
/// The register form of `log`'s SSE2 body, `ST0` in: `ST0` stored as a double (`FSTP`) and the
/// core `00edbafe` given it (`MOVQ XMM0`; the high lane is overwritten by `UNPCKLPD`).
pub fn log_sse2_register(e: &mut Engine, st0: f64) -> f64 {
    let stored = x87_load64(st0.to_bits());
    e.call(LOG_SSE2, &args![stored]).f64()
}

// Typed from 00edd160
/// The register form of `log10`'s SSE2 body, as [`log_sse2_register`] with the core `00edd17e`.
pub fn log10_sse2_register(e: &mut Engine, st0: f64) -> f64 {
    let stored = x87_load64(st0.to_bits());
    e.call(LOG10_SSE2, &args![stored]).f64()
}

// Typed from 00ed5d80
/// The register form of `atan`'s SSE2 body, `ST0` in: `ST0` stored as a double, the core
/// `00ed5d9e` given it (`MOVQ XMM7`), and its result stored back (`FSTP`).
pub fn atan_sse2_register(e: &mut Engine, st0: f64) -> f64 {
    let stored = x87_load64(st0.to_bits());
    e.call(ATAN_SSE2, &args![stored]).f64()
}

// Typed from 00ed9b00
/// The register form of `acos`'s SSE2 body, `ST0` in: `ST0` stored as a double, the core
/// `00ed9b1e` given it (`MOVQ XMM0`).
pub fn acos_sse2_register(e: &mut Engine, st0: f64) -> f64 {
    let stored = x87_load64(st0.to_bits());
    e.call(ACOS_SSE2, &args![stored]).f64()
}

// Typed from 00edbd50
/// The register form of `exp`'s SSE2 body, `ST0` in: `ST0` stored as a double, the core
/// `00edbd6e` given it (`MOVQ XMM0`).
pub fn exp_sse2_register(e: &mut Engine, st0: f64) -> f64 {
    let stored = x87_load64(st0.to_bits());
    e.call(EXP_SSE2, &args![stored]).f64()
}

// Typed from 00ec9760
/// `atan2`, cdecl, `y` then `x` on the stack, the result in `ST0`: `MOV EDX, 011c26a0` and
/// `__ctrandisp2` with the descriptor and both arguments.
pub fn atan2(e: &mut Engine, y: f64, x: f64) -> f64 {
    e.call(CTRANDISP2, &args![ATAN2_DESCRIPTOR, 0u32, y, x])
        .f64()
}

// Typed from 00ed1538
/// `__initp_eh_hooks`: stores the encoded `00ed14b4` in `0126fe10`.
pub fn initp_eh_hooks(e: &mut Engine, _unused: u32) {
    let encoded: u32 = typed_call!(
        FAMILY,
        0x00ed_0f17,
        super::crt_b::encode_pointer(e, EH_HOOK)
    );
    e.mem.set_u32(EH_HOOK_SLOT, encoded);
}

// Typed from 00ed806c
/// `_fileno`, cdecl: the stream's handle (+0x10); a null stream gives `EINVAL` with the
/// invalid-parameter report and -1.
pub fn fileno(e: &mut Engine, stream: Ptr) -> u32 {
    if stream.addr() == 0 {
        let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
        e.mem.set_u32(slot.addr(), EINVAL);
        typed_call!(
            FAMILY,
            0x00ec_7c30,
            super::runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
        );
        return 0xffff_ffff;
    }
    e.mem.u32(stream.addr() + 0x10)
}

// Typed from 00ec8e14
/// `__freea`, cdecl: frees a non-null `_malloca` buffer whose marker (8 bytes before it) is
/// 0xDDDD (a heap block); a stack block (0xCCCC) is left alone.
pub fn freea(e: &mut Engine, buffer: u32) {
    if buffer != 0 {
        let block = buffer.wrapping_sub(8);
        if e.mem.u32(block) == 0xdddd {
            e.call(FREE, &args![Ptr::<()>::new(block)]);
        }
    }
}
