use engine_core::prelude::*;
const THIRD_SCALAR: u32 = 0x0106_c2e0;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn splat_at(e: &Engine, at: u32) -> Vec4 {
    [e.mem.f32(at); 4]
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
type Vec4 = [f32; 4];
const QUARTER_SCALAR: u32 = 0x0101_622c;
// Typed from 00de9b50
pub fn the_blend_and_the_averages_use_their_scalars(
    e: &mut Engine,
    out: u32,
    a: u32,
    b: u32,
    c: u32,
) {
    let sum = add4(add4(load_vec4(e, a), load_vec4(e, b)), load_vec4(e, c));
    let k = splat_at(e, THIRD_SCALAR);
    store_vec4(e, out, mul4(sum, k));
}

// Typed from 00de9b90
pub fn the_blend_and_the_averages_use_their_scalars_ov2(
    e: &mut Engine,
    out: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    let first = add4(load_vec4(e, c), load_vec4(e, d));
    let second = add4(load_vec4(e, a), load_vec4(e, b));
    let k = splat_at(e, QUARTER_SCALAR);
    store_vec4(e, out, mul4(add4(first, second), k));
}
