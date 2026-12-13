use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DOUBLE_ONE: u32 = 0x0101_2070;
const IS_OK_LENGTH_TOLERANCE: u32 = 0x0101_7d00;
const VECTOR_IS_OK4: u32 = 0x00c7_f500;
fn double_at(e: &Engine, address: u32) -> f64 {
    f64::from_bits(e.mem.u64(address))
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        f32::from_bits(
            e.mem
                .u32(address + 4 * u32::try_from(lane).expect("index fits in a game word")),
        )
    })
}
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn sum_four(x: Vec4) -> f32 {
    (x[3] + x[1]) + (x[2] + x[0])
}
type Vec4 = [f32; 4];
const CI_SIN: u32 = 0x00ec_a0a0;
const CI_SQRT: u32 = 0x00ec_6040;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const SLERP_THRESHOLD: u32 = 0x010c_8758;
fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn normalized(e: &Engine, v: Vec4) -> Vec4 {
    let scale = refined_rsqrt(e, sum_four(mul_ps(v, v)));
    mul_ps([scale; 4], v)
}
fn quiet_float_at(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(address))
}
fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
    for (lane, part) in value.into_iter().enumerate() {
        e.mem.set_u32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            part.to_bits(),
        );
    }
}
fn refined_rsqrt(e: &Engine, x: f32) -> f32 {
    let zero = e.mem.f32(FLOAT_ZERO);
    let three = e.mem.f32(FLOAT_THREE);
    let half = e.mem.f32(FLOAT_HALF);
    let r = rsqrt_estimate(x);
    let value = (half * r) * (three - (x * r) * r);
    if x == zero {
        0.0
    } else {
        value
    }
}
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_THREE: u32 = 0x0101_7718;
const FLOAT_ZERO: u32 = 0x0101_1d78;
fn rsqrt_estimate(x: f32) -> f32 {
    engine_core::estimate::rsqrt(x)
}
// Typed from 00cb24c0
pub fn accepts_unit_quaternions_only(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    e.call(VECTOR_IS_OK4, &args![this, result]);
    let lanes = load_vec(e, this.addr());
    let length_squared = sum_four(mul_ps(lanes, lanes));
    let difference = store_float(rounded(
        x87_load32(length_squared.to_bits()) - double_at(e, DOUBLE_ONE),
    ));
    // `FABS` on the reloaded float, stored back as a float.
    let magnitude = f32::from_bits(x87_quiet_bits(difference) & 0x7fff_ffff);
    let within = magnitude < e.mem.f32(IS_OK_LENGTH_TOLERANCE);
    let ok = e.mem.u8(result.addr()) != 0 && within;
    e.mem.set_u8(result.addr(), u8::from(ok));
    result
}

// Typed from 00cb2850
pub fn hk_quaternion_set_slerp(e: &mut Engine, this: Ptr, from: Ptr, to: Ptr, t: f32) {
    let t_bits = t.to_bits();
    let q1 = load_vec(e, from.addr());
    let q2 = load_vec(e, to.addr());
    let dot = sum_four(mul_ps(q2, q1));
    let mut work = x87_quiet_bits(dot.to_bits());
    let mut sign = 1.0f32.to_bits();
    if dot < 0.0 {
        work = x87_quiet_bits(dot.to_bits()) ^ 0x8000_0000;
        sign = quiet_float_at(e, FLOAT_MINUS_ONE);
    }
    let blended = if f64::from(f32::from_bits(work)) < double_at(e, SLERP_THRESHOLD) {
        let theta = store_float(f64::from(typed_call!(
            FAMILY,
            0x00c7_4a70,
            crate::havok::maths::acos(e, f32::from_bits(x87_quiet_bits(work)))
        )));
        let work_value = x87_load32(work);
        let sin_squared = store_float(rounded(1.0 - rounded(work_value * work_value)));
        let sine = store_float(e.call(CI_SQRT, &args![x87_load32(sin_squared)]).f64());
        let inverse = store_float(rounded(1.0 / x87_load32(sine)));
        let scaled = store_float(rounded(x87_load32(theta) * x87_m32(t_bits)));
        let rest = store_float(rounded(x87_load32(theta) - x87_m32(scaled)));
        let sine_rest = store_float(e.call(CI_SIN, &args![x87_load32(rest)]).f64());
        let first = store_float(rounded(x87_load32(sine_rest) * x87_m32(inverse)));
        let sine_scaled = store_float(e.call(CI_SIN, &args![x87_load32(scaled)]).f64());
        let second_unsigned = store_float(rounded(x87_load32(sine_scaled) * x87_m32(inverse)));
        let second = store_float(rounded(x87_load32(second_unsigned) * x87_m32(sign)));
        add_ps(
            mul_ps([f32::from_bits(second); 4], q2),
            mul_ps([f32::from_bits(first); 4], q1),
        )
    } else {
        let one_minus_t = store_float(rounded(1.0 - x87_load32(t_bits)));
        let signed_t = store_float(rounded(x87_load32(t_bits) * x87_m32(sign)));
        add_ps(
            mul_ps([f32::from_bits(signed_t); 4], q2),
            mul_ps([f32::from_bits(one_minus_t); 4], q1),
        )
    };
    let result = normalized(e, blended);
    store_vec(e, this.addr(), result);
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
