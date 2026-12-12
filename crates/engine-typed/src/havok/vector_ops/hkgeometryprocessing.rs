use engine_core::prelude::*;
const ABS_MASK: u32 = 0x0101_7d10;
const HALVES: u32 = 0x010c_71d0;
const ZERO_SCALAR: u32 = 0x0101_1d78;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn load_bits(e: &Engine, at: u32) -> [u32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.u32(at + 4 * i))
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
type Vec4 = [f32; 4];
const BLEND_SCALAR: u32 = 0x0101_6248;
const ONES: u32 = 0x010e_c7f0;
fn splat_at(e: &Engine, at: u32) -> Vec4 {
    [e.mem.f32(at); 4]
}
fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
// Typed from 00de9590
pub fn the_box_becomes_a_cube_along_its_longest_axis(e: &mut Engine, bounds: Ptr) {
    let at = bounds.addr();
    let max = load_vec4(e, at + 0x10);
    let min = load_vec4(e, at);
    let halves = load_vec4(e, HALVES);
    let half = mul4(sub4(max, min), halves);
    let sum = add4(min, max);
    let mask = load_bits(e, ABS_MASK);
    let abs = [0, 1, 2, 3].map(|i| f32::from_bits(mask[i] & half[i].to_bits()));
    let centre = mul4(sum, halves);
    let index = if abs[1] > abs[0] {
        if abs[2] > abs[1] {
            2
        } else {
            1
        }
    } else if abs[2] > abs[0] {
        2
    } else {
        0
    };
    let x = x87_quiet(half[index]);
    let offset = [x, x, x, e.mem.f32(ZERO_SCALAR)];
    store_vec4(e, at, sub4(centre, offset));
    store_vec4(e, at + 0x10, add4(centre, offset));
}

// Typed from 00de9b10
pub fn the_blend_and_the_averages_use_their_scalars(e: &mut Engine, out: u32, a: u32, b: u32) {
    let s = splat_at(e, BLEND_SCALAR);
    let ones = load_vec4(e, ONES);
    let va = load_vec4(e, a);
    let vb = load_vec4(e, b);
    let result = add4(mul4(sub4(ones, s), va), mul4(vb, s));
    store_vec4(e, out, result);
}

// Typed from 00dee640
pub fn hk_geometry_processing_internals_nearest_feature_policy_add_leaf(
    e: &mut Engine,
    this: Ptr,
    bounds: u32,
) -> f32 {
    let at = this.addr();
    let min = load_vec4(e, bounds);
    let max = load_vec4(e, bounds + 0x10);
    let halves = load_vec4(e, HALVES);
    let centre = mul4(add4(max, min), halves);
    let delta = sub4(load_vec4(e, at + 0x10), centre);
    let distance = x87_quiet(sum3(mul4(delta, delta)));
    let best = x87_quiet(e.mem.f32(at + 0x20));
    if best > distance {
        e.mem.set_f32(at + 0x20, distance);
        e.mem.set_u32(at + 0x30, bounds);
    }
    1.0
}
