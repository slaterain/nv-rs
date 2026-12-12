//! `BSCore/bsprecisiontimer` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

/// `QueryPerformanceCounter` import slot (`stdcall`, one word: the address of the 64-bit
/// counter).
const QUERY_PERFORMANCE_COUNTER: u32 = 0x00fd_f0a0;

// Typed from 00aa4d80
/// `BSPrecisionTimer::GetTimer` (Xbox PDB): no arguments; reads the 64-bit performance counter
/// into a zero-initialised local and answers it in `EDX:EAX`.
pub fn bs_precision_timer_get_timer(e: &mut Engine) -> u64 {
    e.with_stack(8, |e, counter| {
        e.mem.set_u64(counter.addr(), 0);
        e.call(QUERY_PERFORMANCE_COUNTER, &args![counter]);
        e.mem.u64(counter.addr())
    })
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00aa_4d80, bs_precision_timer_get_timer()-> u64)]
}
