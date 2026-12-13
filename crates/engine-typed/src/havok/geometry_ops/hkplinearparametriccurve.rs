use super::layouts::HkpLinearParametricCurve;
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
const HALF_DOUBLE: u32 = 0x0101_1588;
fn blend_tangent(e: &mut Engine, result: Ptr, d: Lanes, weight: f32) {
    let inverse = inverse_length(e, sum_xyz(mul(d, d)));
    let ones = load(e, ONES);
    let unit = mul(splat(inverse), d);
    let current = load(e, result.addr());
    let blended = add_lanes(
        mul(unit, splat(weight)),
        mul(sub(ones, splat(weight)), current),
    );
    let inverse = inverse_length(e, sum_xyz(mul(blended, blended)));
    store(e, result.addr(), mul(splat(inverse), blended));
}
fn count(e: &Engine, this: Ptr<HkpLinearParametricCurve>) -> i32 {
    e.mem.i32(this.addr() + 0x24)
}
fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    e.call(FLOAT_TO_INT, &args![x87_quiet(value)]).i32()
}
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO);
    let three: f32 = e.global(THREE);
    let half: f32 = e.global(HALF);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn point(e: &Engine, this: Ptr<HkpLinearParametricCurve>, index: i32) -> Lanes {
    load(e, point_address(e, this, index))
}
fn splat(value: f32) -> Lanes {
    [value; 4]
}
fn store(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_xyz(v: Lanes) -> f32 {
    v[2] + (v[1] + v[0])
}
const FLOAT_TO_INT: u32 = 0x00cb_fef0;
const HALF: u32 = 0x0101_6248;
type Lanes = [f32; 4];
const ONES: u32 = 0x010e_c7f0;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn load(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn point_address(e: &Engine, this: Ptr<HkpLinearParametricCurve>, index: i32) -> u32 {
    e.mem
        .u32(this.addr() + 0x20)
        .wrapping_add((index as u32).wrapping_shl(4))
}
// Typed from 00e478d0
pub fn hkp_linear_parametric_curve_get_tangent(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
    parameter: f32,
    result: Ptr,
) {
    let width = x87_quiet(e.get(this, HkpLinearParametricCurve::m_smoothingFactor));
    let inverse_width = crate::native::to_float(1.0f64 / width as f64);
    let mut i = float_to_int(e, parameter);
    let total = count(e, this);
    let mut j = i.wrapping_add(1);
    if j < total {
        if i < 0 {
            i = 0;
            j = 1;
        }
    } else {
        j = total.wrapping_sub(1);
        i = j.wrapping_sub(1);
    }
    let fraction = crate::native::to_float((parameter as f64) - (i as f64));
    let d = sub(point(e, this, j), point(e, this, i));
    let inverse = inverse_length(e, sum_xyz(mul(d, d)));
    store(e, result.addr(), mul(splat(inverse), d));
    let half: f64 = e.global(HALF_DOUBLE);
    if width > fraction && i > 0 {
        let distance = (width as f64) - (fraction as f64);
        let weight = crate::native::to_float((distance * half) * inverse_width as f64);
        j = j.wrapping_sub(1);
        i = i.wrapping_sub(1);
        let d = sub(point(e, this, j), point(e, this, i));
        blend_tangent(e, result, d, weight);
    }
    let behind = crate::native::to_float((j as f64) - (parameter as f64));
    if behind < width && !(j >= count(e, this).wrapping_sub(1)) {
        let distance = (width as f64) - (behind as f64);
        let weight = crate::native::to_float((distance * half) * inverse_width as f64);
        let d = sub(
            point(e, this, j.wrapping_add(1)),
            point(e, this, i.wrapping_add(1)),
        );
        blend_tangent(e, result, d, weight);
    }
}
