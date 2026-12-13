//! `BSCore/run_00aa4d30` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

/// `QueryPerformanceFrequency` import slot (`kernel32`, stdcall: pointer to a 64-bit result).
const QUERY_PERFORMANCE_FREQUENCY: u32 = 0x00fd_f0a4;
/// A `double` divisor (`.rdata`).
const DIVISOR: u32 = 0x0101_7b70;
/// The `float` global that receives the quotient (`.data`).
const RESULT: u32 = 0x011a_c39c;

// Typed from 00aa4d50
/// Unnamed in the engine map: no parameters. Reads the performance-counter frequency into a
/// 64-bit local, converts it as a signed integer to floating point, divides by the `double` at
/// `01017b70` and stores the quotient as a `float` at `011ac39c`. Computed in `f64`, rounded
/// to `f32` at the store.
pub fn fn_00aa4d50(e: &mut Engine) {
    let frequency = e.with_stack(8, |e, local| {
        e.call(QUERY_PERFORMANCE_FREQUENCY, &args![local]);
        e.mem.u64(local.addr()) as i64
    });
    let quotient = frequency as f64 / e.global::<f64>(DIVISOR);
    e.set_global(RESULT, crate::native::to_float(quotient));
}

// Typed from 00aa4d40
/// Returns 0 (thiscall, `RET 0x14`: `this` and five stack words, none of them read).
pub fn fn_00aa4d40(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    0
}

// Typed from 00aa4d30
/// Unnamed in the engine map: slot +0xc of `BSCoreMessage`'s virtual table (`010a2708`;
/// `Assert` in the Xbox PDB's order, not confirmed); no stack words, `this` not read:
/// answers 0.
pub fn fn_00aa4d30(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_4d30, fn_00aa4d30(Ptr)-> u32),
        entry!(0x00aa_4d50, fn_00aa4d50()),
        entry!(0x00aa_4d40, fn_00aa4d40(Ptr, u32, u32, u32, u32, u32)-> u32),
    ]
}
