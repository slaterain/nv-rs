use engine_core::prelude::*;
const CHECK_OFFSET: u32 = 0x010c_e490;
const CHECK_SCALE: u32 = 0x0102_90b0;
fn lane_square_sum(e: &Engine, address: u32) -> f32 {
    let squares = [0u32, 1, 2].map(|lane| {
        let value = e.mem.f32(address + lane * 4);
        value * value
    });
    squares[2] + (squares[1] + squares[0])
}
// Typed from 00d28560
pub fn is_true_for_an_empty_array_and_quiet_motions(
    e: &mut Engine,
    _unused_0: u32,
    entities: Ptr,
    count: i32,
    offset: u32,
) -> bool {
    let scale: f64 = e.global(CHECK_SCALE);
    let reduction: f64 = e.global(CHECK_OFFSET);
    let mut remaining = count.wrapping_sub(1);
    let mut cursor = entities.addr();
    while remaining >= 0 {
        let motion = e.mem.u32(cursor).wrapping_add(offset);
        // `FLD` / `FSTP` / `FLD` of the float at +0xb0, then the comparison with 1.0.
        let stored = store_float(x87_load32(e.mem.u32(motion + 0xb0)));
        let loaded = x87_load32(stored);
        let limited = if loaded > 1.0 {
            1.0f32.to_bits()
        } else {
            stored
        };
        let sum_second = lane_square_sum(e, motion + 0xe0);
        let sum_first = lane_square_sum(e, motion + 0xd0);
        let square = rounded(x87_load32(limited) * x87_load32(limited));
        let product = rounded(square * x87_m32(sum_second.to_bits()));
        let total = rounded(product + x87_m32(sum_first.to_bits()));
        let energy = x87_load32(store_float(total));
        let reduced = rounded(rounded(energy * scale) - reduction);
        let level = x87_load32(store_float(reduced));
        let first_flags = e.mem.u8(motion + 0xa) & 0x7f;
        let second_flags = e.mem.u8(motion + 0xc) & 0x7f;
        let threshold_at = if first_flags <= second_flags {
            motion + 0x10c
        } else {
            motion + 0xfc
        };
        let threshold = x87_load32(e.mem.u32(threshold_at));
        // `FCOMPP` then `TEST AH,5` / `JNP`: only an ordered "threshold below level" leaves.
        if threshold < level {
            return false;
        }
        cursor = cursor.wrapping_add(4);
        remaining = remaining.wrapping_sub(1);
    }
    true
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
