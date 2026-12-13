use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BIG: u32 = 0x0104_da48;
const SMALL: u32 = 0x0104_e148;
const ZERO: u32 = 0x0101_1d78;
fn lane_max(dst: u32, src: u32) -> u32 {
    if f32::from_bits(dst) > f32::from_bits(src) {
        dst
    } else {
        src
    }
}
fn lane_min(dst: u32, src: u32) -> u32 {
    if f32::from_bits(dst) < f32::from_bits(src) {
        dst
    } else {
        src
    }
}
fn lane_add(first: u32, second: u32) -> u32 {
    sse_nan(first, second)
        .unwrap_or_else(|| (f32::from_bits(first) + f32::from_bits(second)).to_bits())
}
fn sse_nan(first: u32, second: u32) -> Option<u32> {
    if is_nan_bits(first) {
        Some(x87_quiet_bits(first))
    } else if is_nan_bits(second) {
        Some(x87_quiet_bits(second))
    } else {
        None
    }
}
fn is_nan_bits(bits: u32) -> bool {
    bits & 0x7f80_0000 == 0x7f80_0000 && bits & 0x007f_ffff != 0
}
fn lane_sub(first: u32, second: u32) -> u32 {
    sse_nan(first, second)
        .unwrap_or_else(|| (f32::from_bits(first) - f32::from_bits(second)).to_bits())
}
// Typed from 00e3c270
pub fn builds_the_grown_bounds(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    margin: f32,
    bounds: Ptr,
) {
    let (base, bounds) = (this.addr(), bounds.addr());
    let big: u32 = e.global(BIG);
    let zero: u32 = e.global(ZERO);
    let small: u32 = e.global(SMALL);
    for (offset, lane) in [big, big, big, zero].into_iter().enumerate() {
        e.mem.set_u32(
            bounds + 4 * u32::try_from(offset).expect("index fits in a game word"),
            lane,
        );
    }
    for (offset, lane) in [small, small, small, zero].into_iter().enumerate() {
        e.mem.set_u32(
            bounds + 0x10 + 4 * u32::try_from(offset).expect("index fits in a game word"),
            lane,
        );
    }
    if (e.mem.u32(base + 0x1c) as i32) > 0 {
        let mut index: i32 = 0;
        let mut offset: u32 = 0;
        e.with_stack(0x10, |e, result| loop {
            let point = e.mem.u32(base + 0x18).wrapping_add(offset);
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(e, result, transform, Ptr::new(point))
            );
            for lane in 0..4u32 {
                let value = e.mem.u32(result.addr() + 4 * lane);
                let minimum = e.mem.u32(bounds + 4 * lane);
                e.mem.set_u32(bounds + 4 * lane, lane_min(minimum, value));
            }
            for lane in 0..4u32 {
                let value = e.mem.u32(result.addr() + 4 * lane);
                let maximum = e.mem.u32(bounds + 0x10 + 4 * lane);
                e.mem
                    .set_u32(bounds + 0x10 + 4 * lane, lane_max(maximum, value));
            }
            offset = offset.wrapping_add(0x10);
            index = index.wrapping_add(1);
            if index >= e.mem.u32(base + 0x1c) as i32 {
                break;
            }
        });
    }
    let radius = x87_load32(e.mem.u32(base + 0x3c));
    let grow = store_float(rounded(radius + x87_m32(margin.to_bits())));
    for lane in 0..4u32 {
        let minimum = e.mem.u32(bounds + 4 * lane);
        e.mem.set_u32(bounds + 4 * lane, lane_sub(minimum, grow));
    }
    for lane in 0..4u32 {
        let maximum = e.mem.u32(bounds + 0x10 + 4 * lane);
        e.mem
            .set_u32(bounds + 0x10 + 4 * lane, lane_add(maximum, grow));
    }
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
