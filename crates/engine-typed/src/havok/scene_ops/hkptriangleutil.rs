use engine_core::prelude::*;
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn cross(v: [f32; 3], u: [f32; 3]) -> [f32; 3] {
    [
        v[2] * u[1] - v[1] * u[2],
        v[0] * u[2] - v[2] * u[0],
        v[1] * u[0] - v[0] * u[1],
    ]
}
fn dot(g: [f32; 3], u: [f32; 3]) -> f32 {
    let p = [g[0] * u[0], g[1] * u[1], g[2] * u[2]];
    p[2] + (p[1] + p[0])
}
fn read_vector(e: &Engine, addr: u32) -> [f32; 3] {
    [0, 4, 8].map(|offset| e.mem.f32(addr + offset))
}
fn squared_length(v: [f32; 3]) -> f32 {
    let s = [v[0] * v[0], v[1] * v[1], v[2] * v[2]];
    s[2] + (s[1] + s[0])
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
// Typed from 00ceb8d0
pub fn hkp_triangle_util_is_degenerate(
    e: &mut Engine,
    result: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    tolerance: f32,
) -> Ptr {
    let a = read_vector(e, a.addr());
    let b = read_vector(e, b.addr());
    let c = read_vector(e, c.addr());
    let tolerance = x87_quiet(tolerance);
    let u = sub(a, b);
    let v = sub(a, c);
    let first = squared_length(cross(v, u));
    // `FCOM` then `TEST AH,0x41`: leave when the tolerance is above the sum.
    let degenerate = if tolerance > first {
        true
    } else {
        let w = sub(b, a);
        let r = sub(b, c);
        let second = squared_length(cross(r, w));
        // `FCOMPP` then `TEST AH,5`: leave when the sum is below the tolerance.
        if second < tolerance {
            true
        } else {
            let length_ab = squared_length(u);
            let g = sub(c, b);
            let length_bc = squared_length(g);
            let dot = dot(g, u);
            let product = crate::native::to_float(length_ab as f64 * length_bc as f64);
            let dot_squared = crate::native::to_float(dot as f64 * dot as f64);
            let difference = crate::native::to_float(product as f64 - dot_squared as f64);
            difference == e.global::<f32>(ZERO_FLOAT)
        }
    };
    e.mem.set_u8(result.addr(), u8::from(degenerate));
    result // 00ceba44 / 00ceba52: MOV EAX,[EBP+8], the byte written through it, then RET
}
