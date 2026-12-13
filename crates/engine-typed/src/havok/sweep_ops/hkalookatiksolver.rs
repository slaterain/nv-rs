use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CRT_FIRST_TRIG: u32 = 0x00ec_9f70;
const CRT_SECOND_TRIG: u32 = 0x00ec_a0a0;
const LAST_LANE: u32 = 0x0101_1d78;
const MINIMUM_LENGTH: u32 = 0x0103_2980;
// Typed from 00ce0110
pub fn spherical_to_cartesian_uses_the_helpers_in_the_exe_order(e: &mut Engine, vector: Ptr) {
    let at = vector.addr();
    let radius = x87_quiet(e.mem.f32(at));
    let azimuth = x87_quiet(e.mem.f32(at + 4));
    let elevation = x87_quiet(e.mem.f32(at + 8));
    // x87 `FMUL` with the x87 NaN choice (#199), rounded to a float at the store.
    let multiply = |first: f32, second: f32| {
        crate::native::to_float(rounded(
            x87_m32(first.to_bits()) * x87_m32(second.to_bits()),
        ))
    };
    let cos_elevation = e.call(CRT_FIRST_TRIG, &args![f64::from(elevation)]).f32();
    let horizontal = multiply(cos_elevation, radius);
    let cos_azimuth = e.call(CRT_FIRST_TRIG, &args![f64::from(azimuth)]).f32();
    let x = multiply(cos_azimuth, horizontal);
    let sin_azimuth = e.call(CRT_SECOND_TRIG, &args![f64::from(azimuth)]).f32();
    let y = multiply(sin_azimuth, horizontal);
    let sin_elevation = e.call(CRT_SECOND_TRIG, &args![f64::from(elevation)]).f32();
    let z = multiply(sin_elevation, radius);
    let last = e.mem.u32(LAST_LANE);
    e.mem.set_f32(at, x);
    e.mem.set_f32(at + 4, y);
    e.mem.set_f32(at + 8, z);
    e.mem.set_u32(at + 12, last);
}

// Typed from 00ce01c0
pub fn cartesian_to_spherical_computes_length_and_angles(e: &mut Engine, vector: Ptr) {
    let at = vector.addr();
    let [x, y, z] = [0, 4, 8].map(|offset| e.mem.f32(at + offset));
    let squared_sum = z * z + (y * y + x * x);
    let length = x87_quiet(squared_sum.sqrt());
    let limit = e.mem.f64(MINIMUM_LENGTH);
    let below_limit = matches!(
        f64::from(length).partial_cmp(&limit),
        Some(std::cmp::Ordering::Less)
    );
    if below_limit {
        for offset in [0, 4, 8, 12] {
            e.mem.set_f32(at + offset, 0.0);
        }
        return;
    }
    let x = x87_quiet(e.mem.f32(at));
    let y = x87_quiet(e.mem.f32(at + 4));
    // `z / length` with the x87 NaN choice (#199), rounded to a float.
    let ratio = crate::native::to_float(rounded(
        x87_m32(e.mem.u32(at + 8)) / x87_m32(length.to_bits()),
    ));
    let phi = typed_call!(FAMILY,0x00ce_0c40, crate::havok::object_ops::support_90_small_magnitudes_call_the_library_and_large_ones_clamp::small_magnitudes_call_the_library_and_large_ones_clamp(e, ratio));
    let theta = typed_call!(FAMILY,0x00ce_00f0, crate::havok::sdk::support_90_passes_both_floats_on_and_returns_the_result::passes_both_floats_on_and_returns_the_result(e, y, x));
    let last = e.mem.u32(LAST_LANE);
    e.mem.set_f32(at, length);
    e.mem.set_f32(at + 4, theta);
    e.mem.set_f32(at + 8, phi);
    e.mem.set_u32(at + 12, last);
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
