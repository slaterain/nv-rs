//! `BSCore/bsperformancetimer` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

// Typed from 0045d260
/// `BSPerformanceTimerManager::Register` (Xbox PDB; `thiscall`, `RET 0x10`:
/// four words it never reads): an empty body in this build that returns
/// `this`.
pub fn bs_performance_timer_manager_register(
    _e: &mut Engine,
    this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> Ptr {
    this
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0045_d260, bs_performance_timer_manager_register(Ptr, u32, u32, u32, u32)-> Ptr)]
}
