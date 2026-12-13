use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
const ACOS_LIMIT_FLOAT: u32 = 0x0101_2068;
const ACOS_OF_MINUS_ONE_FLOAT: u32 = 0x0102_b3c8;
const ANGLE_UNIT_DOUBLE: u32 = 0x0101_ff40;
const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
const FTOL: u32 = 0x00ec_62c0;
const HALF_DOUBLE: u32 = 0x0101_1588;
const HALF_FLOAT: u32 = 0x0101_6248;
const POLAR_ANGLE_STEPS_DOUBLE: u32 = 0x010e_c938;
const POLAR_RADIUS_STEPS_DOUBLE: u32 = 0x010e_c940;
const THREE_FLOAT: u32 = 0x0101_7718;
const X87_ACOS: u32 = 0x00ec_a1d0;
const X87_SQRT: u32 = 0x00ec_6040;
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn absolute_values(e: &Engine, bits: [u32; 4]) -> [u32; 4] {
    let mut result = bits;
    for (lane, value) in result.iter_mut().enumerate() {
        *value &= e
            .mem
            .u32(ABS_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"));
    }
    result
}
fn fistp_truncate_low(value: f64) -> u32 {
    if value.is_nan() || value.abs() >= 9_223_372_036_854_775_808.0 {
        0
    } else {
        u32::from_le_bytes(
            engine_core::x87::fistp_chop64(value).to_le_bytes()[..4]
                .try_into()
                .unwrap(),
        )
    }
}
fn float_round_trip(value: f64) -> f64 {
    x87_load32(store_float(value))
}
fn is_negative(bits: u32) -> bool {
    f32::from_bits(bits) < 0.0
}
fn read_quaternion(e: &Engine, quat: Ptr) -> [u32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.u32(quat.addr() + offset))
}
const ABS_MASK: u32 = 0x0101_7d10;
const STATIC_40: (u32, u32) = (0x0126_ef94, 0x0126_ef90);
const STEPS_2047_DOUBLE: u32 = 0x010e_c948;
fn ensure_scale(e: &mut Engine, statics: (u32, u32), step_address: u32, reciprocal: bool) {
    let (guard, scale) = statics;
    if e.mem.u8(guard) & 1 != 0 {
        return;
    }
    let argument = e.mem.f64(SCALE_ROOT_ARGUMENT);
    let word = e.mem.u32(guard);
    e.mem.set_u32(guard, word | 1);
    let root = float_round_trip(e.call(X87_SQRT, &args![argument]).f64());
    let product = rounded(root * e.mem.f64(step_address));
    let value = if reciprocal {
        rounded(1.0 / product)
    } else {
        product
    };
    e.mem.set_u32(scale, store_float(value));
}
fn largest_component(abs: [u32; 4]) -> usize {
    let value = |index: usize| f32::from_bits(abs[index]);
    let mut largest = 0;
    if value(0) < value(1) {
        largest = 1;
    }
    if value(largest) < value(2) {
        largest = 2;
    }
    if value(largest) < value(3) {
        largest = 3;
    }
    largest
}
fn quantize_remaining(e: &mut Engine, bits: [u32; 4], largest: usize, scale: u32) -> [i32; 3] {
    let scale_value = x87_load32(e.mem.u32(scale));
    let mut index = usize::from(largest == 0);
    let first = rounded(x87_load32(bits[index]) * scale_value);
    let first = e.call(FTOL, &args![first]).i32();
    index += 1;
    index += usize::from(index == largest);
    let second = rounded(x87_load32(bits[index]) * scale_value);
    let second = e.call(FTOL, &args![second]).i32();
    index += 1;
    index += usize::from(index == largest);
    let third = rounded(scale_value * x87_m32(bits[index]));
    let third = e.call(FTOL, &args![third]).i32();
    [first, second, third]
}
const SCALE_ROOT_ARGUMENT: u32 = 0x0101_1590;
const STATIC_48: (u32, u32) = (0x0126_ef9c, 0x0126_ef98);
const STEPS_16383_DOUBLE: u32 = 0x010e_c950;
const X87_COS: u32 = 0x00ec_9f70;
const X87_SIN: u32 = 0x00ec_a0a0;
// Typed from 00e52320
pub fn pack_32_writes_the_sign_bits_alone_when_xyz_are_zero(e: &mut Engine, quat: Ptr, out: Ptr) {
    let bits = read_quaternion(e, quat);
    let sign = |lane: usize| u32::from(is_negative(bits[lane]));
    let sign_bits = ((((((sign(3) * 2) | sign(2)) * 2) | sign(1)) * 2) | sign(0)) << 0x1c;
    e.mem.set_u32(out.addr(), 0);
    e.mem.set_u32(out.addr(), sign_bits);
    let abs_bits = absolute_values(e, bits);
    let abs = abs_bits.map(f32::from_bits);
    if abs[0] == 0.0 && abs[1] == 0.0 && abs[2] == 0.0 {
        return;
    }
    let zero = e.mem.f32(ZERO_FLOAT);
    let three = e.mem.f32(THREE_FLOAT);
    let half = e.mem.f32(HALF_FLOAT);
    let squares = abs.map(|value| value * value);
    let sum = squares[2] + (squares[1] + squares[0]);
    let estimate = rsqrt_estimate(sum);
    let refined = (half * estimate) * (three - (sum * estimate) * estimate);
    let inverse = if sum == zero { 0.0 } else { refined };
    let normalized = abs.map(|value| inverse * value);

    // The angle from z: `|z'| < limit` goes through acos, and so does a NaN (e52488..e52493).
    let z = x87_load32(normalized[2].to_bits());
    let abs_z = x87_load32(store_float(z.abs()));
    let limit = f64::from(e.mem.f32(ACOS_LIMIT_FLOAT));
    let angle = if !(abs_z)
        .partial_cmp(&(limit))
        .is_some_and(|order| order.is_ge())
    {
        float_round_trip(e.call(X87_ACOS, &args![z]).f64())
    } else if z > 0.0 {
        0.0
    } else {
        f64::from(e.mem.f32(ACOS_OF_MINUS_ONE_FLOAT))
    };
    let angle_unit = e.mem.f64(ANGLE_UNIT_DOUBLE);
    let half_double = e.mem.f64(HALF_DOUBLE);
    let radius_steps = e.mem.f64(POLAR_RADIUS_STEPS_DOUBLE);
    let doubled = rounded(angle + angle);
    let radius = rounded(rounded(rounded(doubled / angle_unit) * radius_steps) + half_double);
    let first = e.call(FTOL, &args![radius]).i32();
    let y = x87_quiet(normalized[1]);
    let x = x87_quiet(normalized[0]);
    let azimuth = e.call(ATAN2_APPROXIMATION, &args![y, x]).f64();
    let first_twice = first.wrapping_add(first);
    let ratio = rounded(
        rounded(rounded(rounded(azimuth + azimuth) / angle_unit) * f64::from(first_twice))
            + half_double,
    );
    let second = e.call(FTOL, &args![ratio]).i32();
    let w_bits = x87_quiet_bits(abs_bits[3]);
    let one_minus_w = float_round_trip(rounded(1.0 - x87_load32(w_bits)));
    let first_squared = first.wrapping_mul(first);
    let low_bits = u32::from_ne_bytes(second.wrapping_add(first_squared).to_ne_bytes());
    let root = float_round_trip(e.call(X87_SQRT, &args![one_minus_w]).f64());
    let scaled = rounded(rounded(root * e.mem.f64(POLAR_ANGLE_STEPS_DOUBLE)) + half_double);
    let high_bits = fistp_truncate_low(scaled);
    let stored = e.mem.u32(out.addr());
    e.mem
        .set_u32(out.addr(), stored | (high_bits << 0x12 | low_bits));
}

// Typed from 00e52590
pub fn pack_40_makes_the_12_bit_fields_by_hand(e: &mut Engine, quat: Ptr, out: Ptr) {
    ensure_scale(e, STATIC_40, STEPS_2047_DOUBLE, false);
    let bits = read_quaternion(e, quat);
    let abs_bits = absolute_values(e, bits);
    let largest = largest_component(abs_bits);
    let quantized = quantize_remaining(e, bits, largest, STATIC_40.1);
    let field = quantized.map(|value| {
        (u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]])).wrapping_add(0x7ff)
    });
    let out = out.addr();
    e.mem.set_u8(out, (field[0]).to_le_bytes()[0]);
    e.mem.set_u8(
        out + 1,
        ((field[0] >> 8) as u8) | ((field[1]).to_le_bytes()[0].wrapping_shl(4)),
    );
    e.mem.set_u8(out + 2, (field[1] >> 4).to_le_bytes()[0]);
    e.mem.set_u8(out + 3, (field[2]).to_le_bytes()[0]);
    let sign = u8::from(is_negative(bits[largest]));
    e.mem.set_u8(
        out + 4,
        ((sign * 4) | largest.to_le_bytes()[0]).wrapping_shl(4) | (field[2] >> 8) as u8,
    );
}

// Typed from 00e526f0
pub fn pack_48_makes_the_15_bit_fields_by_hand(e: &mut Engine, quat: Ptr, out: Ptr) {
    ensure_scale(e, STATIC_48, STEPS_16383_DOUBLE, false);
    let bits = read_quaternion(e, quat);
    let abs_bits = absolute_values(e, bits);
    let largest = largest_component(abs_bits);
    let quantized = quantize_remaining(e, bits, largest, STATIC_48.1);
    let field = quantized.map(|value| {
        (u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]])).wrapping_add(0x3fff)
    });
    let out = out.addr();
    e.mem.set_u16(
        out,
        ((u16::from_le_bytes([largest.to_le_bytes()[0], largest.to_le_bytes()[1]])) << 15)
            | field[0],
    );
    e.mem.set_u16(
        out + 2,
        ((u16::from_le_bytes([largest.to_le_bytes()[0], largest.to_le_bytes()[1]]) & 0xfffe) << 14)
            | field[1],
    );
    let sign = u16::from(is_negative(bits[largest]));
    e.mem.set_u16(out + 4, (sign << 15) | field[2]);
}

// Typed from 00e52a70
pub fn unpack_32_builds_the_polar_form_and_applies_the_signs(
    e: &mut Engine,
    packed: Ptr,
    out: Ptr,
) {
    let word = e.mem.u32(packed.addr());
    let hi = (word >> 0x12) & 0x3ff;
    let lo = word & 0x3_ffff;
    let radius = rounded(f64::from(hi as i32) / e.mem.f64(POLAR_ANGLE_STEPS_DOUBLE));
    let w_bits = store_float(rounded(1.0 - rounded(radius * radius)));
    let root = float_round_trip(e.call(X87_SQRT, &args![f64::from(lo as i32)]).f64());
    let k = e.call(FTOL, &args![root]).i32();
    let k_float = f64::from(k as f32);
    let t = rounded(k_float / e.mem.f64(POLAR_RADIUS_STEPS_DOUBLE));
    let half_t = rounded(t * e.mem.f64(HALF_DOUBLE));
    let half_t_pi = rounded(half_t * e.mem.f64(ANGLE_UNIT_DOUBLE));
    let a_bits = store_float(half_t_pi);
    let two_k_bits = store_float(rounded(k_float + k_float));
    let two_k = x87_load32(two_k_bits);
    let b_bits = if two_k == 0.0 {
        0.0f32.to_bits()
    } else {
        let difference = i32::from_ne_bytes(
            lo.wrapping_sub(u32::from_ne_bytes(k.wrapping_mul(k).to_ne_bytes()))
                .to_ne_bytes(),
        );
        let ratio = rounded(f64::from(difference) / two_k);
        let half_ratio = rounded(e.mem.f64(HALF_DOUBLE) * ratio);
        store_float(rounded(e.mem.f64(ANGLE_UNIT_DOUBLE) * half_ratio))
    };
    let w = x87_load32(w_bits);
    let remainder = float_round_trip(rounded(1.0 - rounded(w * w)));
    let s_bits = store_float(e.call(X87_SQRT, &args![remainder]).f64());

    let sin_a = store_float(e.call(X87_SIN, &args![x87_load32(a_bits)]).f64());
    let cos_b = store_float(e.call(X87_COS, &args![x87_load32(b_bits)]).f64());
    let step = store_float(rounded(x87_load32(cos_b) * x87_m32(sin_a)));
    let x_bits = store_float(rounded(x87_load32(step) * x87_m32(s_bits)));
    let sin_b = store_float(e.call(X87_SIN, &args![x87_load32(b_bits)]).f64());
    let step = store_float(rounded(x87_load32(sin_b) * x87_m32(sin_a)));
    let y_bits = store_float(rounded(x87_load32(step) * x87_m32(s_bits)));
    let cos_a = store_float(e.call(X87_COS, &args![x87_load32(a_bits)]).f64());
    let z_bits = store_float(rounded(x87_load32(cos_a) * x87_m32(s_bits)));
    let out = out.addr();
    e.mem.set_u32(out, x_bits);
    e.mem.set_u32(out + 4, y_bits);
    e.mem.set_u32(out + 8, z_bits);
    e.mem.set_u32(out + 12, w_bits);
    let negate = |bits: u32| (-f32::from_bits(bits)).to_bits();
    if e.mem.u32(packed.addr()) & 0x1000_0000 != 0 {
        e.mem.set_u32(out, negate(x_bits));
    }
    if e.mem.u32(packed.addr()) & 0x2000_0000 != 0 {
        e.mem.set_u32(out + 4, negate(y_bits));
    }
    if e.mem.u32(packed.addr()) & 0x4000_0000 != 0 {
        e.mem.set_u32(out + 8, negate(z_bits));
    }
    if e.mem.u32(packed.addr()) & 0x8000_0000 != 0 {
        e.mem.set_u32(out + 12, negate(w_bits));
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
