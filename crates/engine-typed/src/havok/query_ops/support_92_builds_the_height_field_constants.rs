use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HEIGHT_HALF_DOUBLE: u32 = 0x0101_1588;
const HEIGHT_MINUS_ONE_SINGLE: u32 = 0x0101_2054;
const HEIGHT_ZERO_SINGLE: u32 = 0x0101_1d78;
// Typed from 00d248a0
pub fn builds_the_height_field_constants(e: &mut Engine, this: Ptr, info: Ptr, flag: u8) -> Ptr {
    let me = this.addr();
    let at = info.addr();
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0xc, 0xd);
    e.mem.set_u32(me, 0x010c_e31c);
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u8(me + 0x1d, flag);
    let width = e.mem.u32(at + 0x10);
    e.mem.set_u32(me + 0x10, width);
    let depth = e.mem.u32(at + 0x14);
    e.mem.set_u32(me + 0x14, depth);
    let corner = e.mem.u8(at + 0x20);
    e.mem.set_u8(me + 0x1c, corner);
    let zero_bits = e.mem.u32(HEIGHT_ZERO_SINGLE);
    let width_less_one = store_float(rounded(f64::from(e.mem.i32(at + 0x10)) - 1.0));
    let q_bits = e.mem.u32(at + 0x18);
    let span = store_float(rounded(x87_load32(e.mem.u32(at + 0x1c)) - x87_m32(q_bits)));
    let depth_less_one = store_float(rounded(f64::from(e.mem.i32(at + 0x14)) - 1.0));
    let scale_lanes = [0u32, 1, 2, 3].map(|lane| e.mem.f32(at + lane * 4));
    let extent = [width_less_one, span, depth_less_one, zero_bits].map(f32::from_bits);
    for lane in 0..4 {
        e.mem.set_f32(
            me + 0x50 + lane * 4,
            // `MULPS` with the extent as the destination (the SSE NaN rules).
            engine_core::sse::mul(extent[lane as usize], scale_lanes[lane as usize]),
        );
    }
    let p_loaded = x87_load32(e.mem.u32(at + 0x1c));
    let q_loaded = x87_load32(q_bits);
    if p_loaded < q_loaded {
        let minus_one = store_float(x87_load32(e.mem.u32(HEIGHT_MINUS_ONE_SINGLE)));
        e.mem.set_u32(me + 0x18, minus_one);
        e.mem.set_u32(me + 0x54, minus_one);
    } else {
        let sum = rounded(x87_load32(e.mem.u32(at + 0x1c)) + x87_m32(q_bits));
        let half = e.mem.f64(HEIGHT_HALF_DOUBLE);
        let scaled = rounded(rounded(sum * half) * x87_m32(e.mem.u32(at + 4)));
        e.mem.set_u32(me + 0x18, store_float(scaled));
    }
    for lane in 0..4 {
        let bits = e.mem.u32(at + lane * 4);
        e.mem.set_u32(me + 0x20 + lane * 4, bits);
    }
    let one = 1.0f64;
    let reciprocal_x = store_float(rounded(one / x87_load32(e.mem.u32(at))));
    let reciprocal_y = store_float(rounded(one / x87_load32(e.mem.u32(at + 4))));
    let reciprocal_z = store_float(rounded(one / x87_m32(e.mem.u32(at + 8))));
    for (lane, bits) in [reciprocal_x, reciprocal_y, reciprocal_z, zero_bits]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(
            me + 0x30 + u32::try_from(lane).expect("index fits in a game word") * 4,
            bits,
        );
    }
    let factor = f32::from_bits(store_float(f64::from(typed_call!(FAMILY,0x00d9_7440, crate::havok::object_ops::support_97_the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb::the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb(e)))));
    let kept = [0u32, 1, 2, 3].map(|lane| e.mem.f32(me + 0x20 + lane * 4));
    for lane in 0..4 {
        let value = if lane == 1 {
            0.0
        } else {
            engine_core::sse::mul(factor, kept[lane as usize])
        };
        e.mem.set_f32(me + 0x40 + lane * 4, value);
    }
    this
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
