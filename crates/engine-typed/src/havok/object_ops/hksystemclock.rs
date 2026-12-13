use engine_core::prelude::*;
const BUSY_LOOP_ITERATIONS: u32 = 5000;
const CACHED_TICKS_PER_SECOND: u32 = 0x0126_9cc8;
const FLOAT_TO_INT64: u32 = 0x00ec_62f6;
const INITIAL_RATIO: u32 = 0x0106_b798;
const MEASUREMENTS: u32 = 10;
const QUERY_PERFORMANCE_COUNTER: u32 = 0x00fd_f0a0;
const QUERY_PERFORMANCE_FREQUENCY: u32 = 0x00fd_f0a4;
fn unsigned_as_double(value: u64) -> f64 {
    let low = (value & 0x7fff_ffff_ffff_ffff) as i64 as f64;
    let top = (value & 0x8000_0000_0000_0000) as i64 as f64;
    rounded(low + -top)
}
// Typed from 00dd8e20
pub fn hk_windows_system_clock_get_ticks_per_second(e: &mut Engine, this: Ptr) -> u64 {
    let low = e.mem.u32(CACHED_TICKS_PER_SECOND);
    let high = e.mem.u32(CACHED_TICKS_PER_SECOND + 4);
    if low | high != 0 {
        return u64::from(high) << 32 | u64::from(low);
    }
    let mut smallest = e.mem.f64(INITIAL_RATIO);
    // The exe's frame (`AND ESP,0xfffffff8`, `SUB ESP,0x48`, four pushes): 0x58 bytes from an
    // 8-byte boundary; the busy loop's word at +0x10 (00dd8e74), the end counter at +0x28
    // (00dd8ea2) and the start counter at +0x30 (00dd8e63).
    e.with_stack(0x58 + 8, |e, raw| {
        let frame = (raw.addr() + 7) & !7;
        let (spin_at, end_at, start_at) = (frame + 0x10, frame + 0x28, frame + 0x30);
        for _ in 0..MEASUREMENTS {
            let first = e.vcall(this.addr(), 0xc, &args![]).u64();
            e.call(QUERY_PERFORMANCE_COUNTER, &args![start_at]);
            let start = e.mem.u64(start_at);
            let mut spin: u32 = 1;
            for _ in 0..BUSY_LOOP_ITERATIONS {
                spin = spin.wrapping_mul(spin).wrapping_add(spin);
            }
            e.mem.set_u32(spin_at, spin);
            let second = e.vcall(this.addr(), 0xc, &args![]).u64();
            e.call(QUERY_PERFORMANCE_COUNTER, &args![end_at]);
            let end = e.mem.u64(end_at);
            e.call(QUERY_PERFORMANCE_FREQUENCY, &args![CACHED_TICKS_PER_SECOND]);
            let ticks = unsigned_as_double(second.wrapping_sub(first));
            let performance = unsigned_as_double(end.wrapping_sub(start));
            let ratio = rounded(ticks / performance);
            if smallest > ratio {
                smallest = ratio;
            }
        }
    });
    let frequency = u64::from(e.mem.u32(CACHED_TICKS_PER_SECOND + 4)) << 32
        | u64::from(e.mem.u32(CACHED_TICKS_PER_SECOND));
    let product = rounded(smallest * unsigned_as_double(frequency));
    let rate = e.call(FLOAT_TO_INT64, &args![product]);
    e.mem.set_u32(CACHED_TICKS_PER_SECOND, rate.eax);
    e.mem.set_u32(CACHED_TICKS_PER_SECOND + 4, rate.edx);
    u64::from(rate.edx) << 32 | u64::from(rate.eax)
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
