use engine_core::prelude::*;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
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
fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
type Vec4 = [f32; 4];
fn edge_term(x: Vec4, y: Vec4, normal: Vec4) -> f32 {
    sum3(mul4(
        sub4(
            mul4(rotate_d2(x), rotate_c9(y)),
            mul4(rotate_c9(x), rotate_d2(y)),
        ),
        normal,
    ))
}
fn float_to_x87(value: f32) -> f64 {
    let bits = x87_quiet_bits(value.to_bits());
    if f32::from_bits(bits).is_nan() {
        let sign = u64::from(bits >> 31) << 63;
        f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (u64::from(bits & 0x007f_ffff) << 29))
    } else {
        f64::from(value)
    }
}
fn triangle_normal(ab: Vec4, ac: Vec4) -> Vec4 {
    sub4(
        mul4(rotate_d2(ac), rotate_c9(ab)),
        mul4(rotate_c9(ac), rotate_d2(ab)),
    )
}
fn rotate_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn rotate_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}
fn shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
// Typed from 00de9e10
pub fn project_onto_segment(
    e: &mut Engine,
    a: u32,
    b: u32,
    c: u32,
    out: u32,
    fraction: u32,
) -> f32 {
    let va = load_vec4(e, a);
    let vb = load_vec4(e, b);
    let vc = load_vec4(e, c);
    let w = sub4(vb, va);
    let d = sub4(vc, vb);
    let numerator = e.mem.f32(ZERO_VECTOR) - sum3(mul4(d, w));
    let t = numerator / sum3(mul4(d, d));
    let loaded = x87_quiet(t);
    let clamped = loaded.clamp(0.0, 1.0);
    let minus_one = [e.mem.f32(MINUS_ONE_FLOAT); 4];
    let moved = add4(mul4([clamped; 4], d), w);
    store_vec4(e, out, mul4(minus_one, moved));
    if fraction != 0 {
        e.mem.set_f32(fraction, x87_quiet(clamped));
    }
    x87_quiet(sum3(mul4(moved, moved)))
}

// Typed from 00dea6b0
pub fn hk_geometry_processing_check_point_inside_triangle(
    e: &mut Engine,
    point: u32,
    a: u32,
    b: u32,
    c: u32,
    epsilon: f32,
) -> bool {
    let va = load_vec4(e, a);
    let vb = load_vec4(e, b);
    let vc = load_vec4(e, c);
    let normal = triangle_normal(sub4(vb, va), sub4(vc, va));
    let vp = load_vec4(e, point);
    let ap = sub4(va, vp);
    let bp = sub4(vb, vp);
    let cp = sub4(vc, vp);
    let epsilon = float_to_x87(epsilon);
    let first = float_to_x87(edge_term(bp, ap, normal));
    if epsilon > first {
        return false;
    }
    let second = float_to_x87(edge_term(cp, bp, normal));
    if second < epsilon {
        return false;
    }
    let third = float_to_x87(edge_term(ap, cp, normal));
    let below = third < epsilon;
    !below
}
