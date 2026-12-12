use engine_core::prelude::*;
const ZERO_VECTOR: u32 = 0x010c_7160;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
type Vec4 = [f32; 4];
// Typed from 00de94b0
pub fn hk_geometry_processing_squared_distance_from_point_to_line(
    e: &mut Engine,
    point: u32,
    start: u32,
    end: u32,
    fraction: u32,
) -> f32 {
    let a = load_vec4(e, point);
    let b = load_vec4(e, start);
    let c = load_vec4(e, end);
    let w = sub4(b, a);
    let d = sub4(c, b);
    let numerator = e.mem.f32(ZERO_VECTOR) - sum3(mul4(d, w));
    let t = x87_quiet(numerator / sum3(mul4(d, d)));
    e.mem.set_f32(fraction, t);
    if 0.0 > t {
        e.mem.set_f32(fraction, 0.0);
    } else if 1.0 < t {
        e.mem.set_f32(fraction, 1.0);
    }
    let t = e.mem.f32(fraction);
    let moved = add4(mul4([t; 4], d), w);
    x87_quiet(sum3(mul4(moved, moved)))
}
