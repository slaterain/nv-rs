use super::{load_vec, store_vec};
use engine_core::prelude::*;
const ONES: u32 = 0x010e_c7f0;
const OUT_EXTRA_INFO: u32 = 0x14;
const OUT_HIT_FRACTION: u32 = 0x10;
const OUT_NORMAL: u32 = 0x00;
const OUT_SHAPE_KEYS: u32 = 0x20;
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;
const RAY_FROM: u32 = 0x00;
const RAY_TO: u32 = 0x10;
type Vec4 = [f32; 4];

// Typed from 00d2a610
pub fn best_hit_picks_the_smallest_fraction_below_the_output(
    e: &mut Engine,
    output: Ptr,
    spheres: Ptr,
    fractions: Ptr,
    indices: Ptr,
    count: i32,
    input: Ptr,
) -> i32 {
    let mut best = x87_quiet(e.mem.f32(output.addr() + OUT_HIT_FRACTION));
    let mut found = -1i32;
    for i in 0..count {
        let fraction = e.mem.f32(fractions.addr() + 4 * i as u32);
        // `FCOMPP` of the best against the fraction: taken only when the best
        // is above it (a tie or NaN skips).
        if best > fraction {
            best = x87_quiet(fraction);
            found = i;
        }
    }
    if found == -1 {
        return -1;
    }

    let key_index = e.mem.u32(output.addr() + OUT_SHAPE_KEY_INDEX);
    let sphere_index = e.mem.u32(indices.addr() + 4 * found as u32);
    e.mem.set_u32(
        output
            .addr()
            .wrapping_add(key_index.wrapping_mul(4))
            .wrapping_add(OUT_SHAPE_KEYS),
        0xffff_ffff,
    );
    e.mem.set_f32(output.addr() + OUT_HIT_FRACTION, best);
    let centre = load_vec(e, spheres.addr().wrapping_add(sphere_index << 4));
    let ones = load_vec(e, ONES);
    let from = load_vec(e, input.addr() + RAY_FROM);
    let to = load_vec(e, input.addr() + RAY_TO);
    let point: Vec4 = std::array::from_fn(|lane| {
        (from[lane] - centre[lane]) * (ones[lane] - best) + (to[lane] - centre[lane]) * best
    });
    // `FLD1; FDIVRP`: 1.0 / radius in double, rounded to a float.
    let inverse = crate::native::to_float(1.0f64 / centre[3] as f64);
    e.mem.set_u32(output.addr() + OUT_EXTRA_INFO, sphere_index);
    let normal: Vec4 = point.map(|lane| inverse * lane);
    store_vec(e, output.addr() + OUT_NORMAL, normal);
    found
}
