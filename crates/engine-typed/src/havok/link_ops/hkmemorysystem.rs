use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FORMAT_DEBUG_NOT_USED: u32 = 0x010c_908c;
const FORMAT_NAME: u32 = 0x010c_9078;
const FORMAT_PEAK: u32 = 0x010c_8f3c;
const FORMAT_STACK_MEMORY: u32 = 0x010c_90ec;
const FORMAT_STACK_THREAD: u32 = 0x010c_90ac;
const FORMAT_THREAD_MEMORY: u32 = 0x010c_913c;
const FORMAT_THREAD_SIZE: u32 = 0x010c_9118;
const FORMAT_TOTAL: u32 = 0x010c_90fc;
const FORMAT_TOTAL_SIZE: u32 = 0x010c_9058;
const GET_CACHED_SIZE: u32 = 0x00d2_c350;
const HUNDRED: u32 = 0x0101_7a40;
const NAME_DEBUG: u32 = 0x010c_9080;
const NAME_HEAP: u32 = 0x010c_9160;
const NAME_SOLVER: u32 = 0x010c_90a4;
const PRINTF: u32 = 0x00cc_0410;
fn fild_unsigned(e: &Engine, value: u32) -> f64 {
    let loaded = f64::from(value as i32);
    if (value as i32) < 0 {
        rounded(loaded + x87_m32(e.mem.u32(TWO_POW_32)))
    } else {
        loaded
    }
}
const TWO_POW_32: u32 = 0x0109_9378;
// Typed from 00cbc220
pub fn hk_memory_system_print_statistics(e: &mut Engine, stream: u32, system: Ptr) {
    let system = system.addr();
    let heap = e.mem.u32(system);
    e.with_stack(0x18, |e, statistics| {
        let base = statistics.addr();
        for word in 0..6 {
            e.mem.set_u32(base + 4 * word, 0);
        }
        e.vcall(heap, 0x28, &args![statistics]);
        let heap_in_use = e.mem.u32(base + 4);
        let soft_limit = e.mem.u32(system + 0x20);
        typed_call!(
            FAMILY,
            0x00cb_c000,
            crate::havok::dispatch_ops::hkmemorysystem::print_detailed_statistics(
                e, statistics, soft_limit, stream, NAME_HEAP
            )
        );
        e.call(PRINTF, &args![stream, FORMAT_THREAD_MEMORY]);
        let mut cached_total = 0u32;
        if e.mem.i32(system + 8) > 0 {
            let mut index = 0i32;
            loop {
                let thread_memories = e.mem.u32(system + 4);
                let thread_memory = e.mem.u32(thread_memories.wrapping_add(index as u32 * 4));
                let size = e.call(GET_CACHED_SIZE, &args![thread_memory]).u32();
                if size != 0 {
                    e.call(PRINTF, &args![stream, FORMAT_THREAD_SIZE, index, size]);
                    cached_total = cached_total.wrapping_add(size);
                }
                index += 1;
                if index >= e.mem.i32(system + 8) {
                    break;
                }
            }
        }
        e.call(PRINTF, &args![stream, FORMAT_TOTAL, cached_total]);
        e.call(PRINTF, &args![stream, FORMAT_STACK_MEMORY]);
        let mut stack_total = 0u32;
        if e.mem.i32(system + 0x14) > 0 {
            let hundred = e.mem.f64(HUNDRED);
            let mut index = 0i32;
            loop {
                let stack_memories = e.mem.u32(system + 0x10);
                let stack_memory = e.mem.u32(stack_memories.wrapping_add(index as u32 * 4));
                let end = e.mem.u32(stack_memory + 8);
                let size = end.wrapping_sub(e.mem.u32(stack_memory + 4));
                let used = e.mem.u32(stack_memory).wrapping_sub(end).wrapping_add(size);
                stack_total = stack_total.wrapping_add(size);
                let percent =
                    rounded(rounded(f64::from(used as i32) * hundred) / f64::from(size as i32));
                e.call(
                    PRINTF,
                    &args![stream, FORMAT_STACK_THREAD, index, size, used, percent],
                );
                index += 1;
                if index >= e.mem.i32(system + 0x14) {
                    break;
                }
            }
        }
        if e.mem.i32(system + 0x14) == 0 {
            stack_total = e.mem.u32(system + 0x1c);
        }
        e.call(PRINTF, &args![stream, FORMAT_TOTAL, stack_total]);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let solver = e.mem.u32(router + 0x18);
        e.vcall(solver, 0x28, &args![statistics]);
        e.call(PRINTF, &args![stream, FORMAT_NAME, NAME_SOLVER]);
        let solver_total = e.mem.u32(base);
        e.call(PRINTF, &args![stream, FORMAT_TOTAL_SIZE, solver_total]);
        let solver_peak = e.mem.u32(base + 8);
        let percent = rounded(
            rounded(fild_unsigned(e, solver_peak) * e.mem.f64(HUNDRED))
                / fild_unsigned(e, solver_total),
        );
        e.call(PRINTF, &args![stream, FORMAT_PEAK, solver_peak, percent]);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let debug = e.mem.u32(router + 0x14);
        e.vcall(debug, 0x28, &args![statistics]);
        if heap_in_use == e.mem.u32(base + 4) {
            e.call(PRINTF, &args![stream, FORMAT_DEBUG_NOT_USED]);
            return;
        }
        typed_call!(
            FAMILY,
            0x00cb_c000,
            crate::havok::dispatch_ops::hkmemorysystem::print_detailed_statistics(
                e,
                statistics,
                0x7fff_ffff,
                stream,
                NAME_DEBUG
            )
        );
    });
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
