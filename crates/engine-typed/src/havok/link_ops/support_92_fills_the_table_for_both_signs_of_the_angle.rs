use engine_core::prelude::*;
const ANGLE_STEP: u32 = 0x010c_d5a8;
const CRT_FIRST_TRIG: u32 = 0x00ec_9f70;
const CRT_SECOND_TRIG: u32 = 0x00ec_a0a0;
const MINUS_ONE: u32 = 0x0101_2054;
const PI_DOUBLE: u32 = 0x0101_ff40;
const PI_FLOAT: u32 = 0x0102_b3c8;
const ANGLE_TABLE: u32 = 0x0126_9210;
fn crt_float_bits(e: &mut Engine, helper: u32, value: f64) -> u32 {
    float_bits_through_stack(e.call(helper, &args![value]).f64())
}
fn float_bits_through_stack(value: f64) -> u32 {
    store_float(x87_load32(store_float(value)))
}
// Typed from 00d10890
pub fn fills_the_table_for_both_signs_of_the_angle(e: &mut Engine, low: f32, high: f32) {
    let low_bits = low.to_bits();
    let high = x87_load32(high.to_bits());
    let pi = e.global::<f64>(PI_DOUBLE);
    let step = e.global::<f64>(ANGLE_STEP);
    for index in 0..31u32 {
        let entry = ANGLE_TABLE + index * 0x18;
        let angle = x87_load32(store_float(rounded(rounded(f64::from(index) * step) - pi)));
        if angle < 0.0 {
            let magnitude = x87_load32(store_float(angle.abs()));
            let reflected_bits = store_float(rounded(pi - magnitude));
            let reflected = x87_load32(reflected_bits);
            let remaining = x87_load32(store_float(rounded(reflected - x87_m32(low_bits))));
            e.mem.set_u32(entry, 1.0f32.to_bits());
            e.mem.set_u32(entry + 4, 0);
            let first_argument = if remaining > high {
                high
            } else if remaining > 0.0 {
                remaining
            } else {
                0.0
            };
            let bits = crt_float_bits(e, CRT_FIRST_TRIG, first_argument);
            e.mem.set_u32(entry + 8, bits);
            let clamped = if remaining > 0.0 { remaining } else { 0.0 };
            let bits = crt_float_bits(e, CRT_FIRST_TRIG, clamped);
            e.mem.set_u32(entry + 0xc, bits);
            let bits = crt_float_bits(e, CRT_FIRST_TRIG, reflected);
            e.mem.set_u32(entry + 0x10, bits);
            let bits = crt_float_bits(e, CRT_SECOND_TRIG, reflected);
            e.mem.set_u32(entry + 0x14, bits);
        } else {
            let bits = crt_float_bits(e, CRT_FIRST_TRIG, angle);
            e.mem.set_u32(entry, bits);
            let bits = crt_float_bits(e, CRT_SECOND_TRIG, angle);
            e.mem.set_u32(entry + 4, bits);
            let sum = rounded(angle + x87_m32(low_bits));
            let sum_bits = store_float(sum);
            let shifted = x87_load32(sum_bits);
            let pi_float = x87_load32(e.mem.u32(PI_FLOAT));
            let limited = if shifted < pi { shifted } else { pi_float };
            let bits = crt_float_bits(e, CRT_FIRST_TRIG, x87_load32(store_float(limited)));
            e.mem.set_u32(entry + 8, bits);
            let other = x87_load32(store_float(rounded(pi - high)));
            let second_argument = if other > shifted {
                other
            } else if shifted < pi {
                shifted
            } else {
                pi_float
            };
            let bits = crt_float_bits(e, CRT_FIRST_TRIG, second_argument);
            e.mem.set_u32(entry + 0xc, bits);
            let minus_one = store_float(x87_load32(e.mem.u32(MINUS_ONE)));
            e.mem.set_u32(entry + 0x10, minus_one);
            e.mem.set_u32(entry + 0x14, 0);
        }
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
