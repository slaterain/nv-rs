use engine_core::prelude::*;
fn exponent(bits: u32) -> u32 {
    ((bits >> 23) & 0xff).wrapping_sub(0x7f)
}
fn sar(value: u32, count: u32) -> u32 {
    ((value as i32) >> (count & 31)) as u32
}
fn zero_mask(bits: u32) -> u32 {
    sar((bits & 0x7fff_ffff).wrapping_sub(1), 31)
}
// Typed from 00cbfe20
pub fn hk_math_hk_floor_to_int(_e: &mut Engine, value: f32) -> i32 {
    let bits = x87_quiet_bits(value.to_bits());
    let e = exponent(bits);
    let low = e.wrapping_sub(0x17);
    let below_24 = sar(low.wrapping_sub(1), 31);
    let not_below_24 = !below_24;
    let left = low & not_below_24;
    let x = bits & !zero_mask(bits);
    let right = 0x17u32.wrapping_sub(e) & below_24;
    let count = (below_24 & 0x17).wrapping_sub(right);
    let mask = sar(0xff80_0000, count) | not_below_24;
    let sign_of_e = sar(e, 31);
    let sign_of_x = sar(x, 31);
    let not_sign_of_e = !sign_of_e;
    let mut part = !((!mask & x).wrapping_sub(1)) & sar(0x80_0000, e);
    part &= sign_of_x;
    part = part.wrapping_add(not_sign_of_e & x);
    let hidden = ((sign_of_e & sign_of_x) | not_sign_of_e) & 0x80_0000;
    part = ((part & 0x7f_ffff) | hidden) & mask;
    let mut magnitude = part.wrapping_add(part).wrapping_sub(1) | sign_of_x;
    magnitude = magnitude.wrapping_sub(part).wrapping_add(1);
    i32::from_ne_bytes((sar(magnitude, right) << (left & 31)).to_ne_bytes())
}

// Typed from 00cbfef0
pub fn hk_math_hk_float_to_int(_e: &mut Engine, value: f32) -> i32 {
    let bits = x87_quiet_bits(value.to_bits());
    let e = exponent(bits);
    let low = e.wrapping_sub(0x17);
    let x = bits & !zero_mask(bits);
    let below_24 = sar(low.wrapping_sub(1), 31);
    let right = 0x17u32.wrapping_sub(e) & below_24;
    let count = (below_24 & 0x17).wrapping_sub(right);
    let not_below_24 = !below_24;
    let mask = sar(0xff80_0000, count) | not_below_24;
    let mantissa = ((x & 0x7f_ffff) | 0x80_0000) & mask;
    let sign_of_x = sar(x, 31);
    let mut signed = mantissa.wrapping_add(mantissa).wrapping_sub(1) | sign_of_x;
    signed = signed.wrapping_sub(mantissa).wrapping_add(1);
    signed &= !sar(e, 31);
    i32::from_ne_bytes((sar(signed, right) << ((low & not_below_24) & 31)).to_ne_bytes())
}

// Typed from 00cbff80
pub fn hk_math_atan2f_approximation(e: &mut Engine, y: f32, x: f32) -> f32 {
    let c1: f64 = e.global(0x010c_9300);
    let c2: f64 = e.global(0x010c_92f8);
    let c3: f64 = e.global(0x010c_92f0);
    let c4: f64 = e.global(0x0103_0f38);
    let c5: f64 = e.global(0x0101_ff40);
    let x_loaded = x87_load32(x.to_bits());
    let y_loaded = x87_load32(y.to_bits());
    // FABS, store as a float, load again (the first store goes to the argument slot).
    let y_abs = x87_load32(store_float(y_loaded.abs()));
    let x_abs = x87_load32(store_float(x_loaded.abs()));
    // The angle before the sign fixes, as the value on the x87 stack.
    let (quotient_bits, second_case) = if x_abs >= y_abs {
        let sum = store_float(rounded(x_abs + c1));
        (store_float(rounded(y_abs / x87_m32(sum))), false)
    } else {
        let sum = store_float(rounded(y_abs + c1));
        (store_float(rounded(x_abs / x87_m32(sum))), true)
    };
    let q = x87_load32(quotient_bits);
    let product = rounded(rounded(q * c2) * q);
    let t = store_float(rounded(q - product));
    let polynomial = rounded(q * rounded(rounded(q * c3) * q));
    let r = rounded(x87_m32(t) - polynomial);
    let angle = if second_case {
        let r_float = x87_load32(store_float(r));
        rounded(c4 - r_float)
    } else {
        r
    };
    let mut bits = store_float(angle);
    if x_loaded < 0.0 {
        bits = store_float(rounded(c5 - x87_load32(bits)));
    }
    let mut result = x87_load32(bits);
    if y_loaded < 0.0 {
        result = x87_load32(store_float(-result));
    }
    crate::native::to_float(result)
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
