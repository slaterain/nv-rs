use engine_core::prelude::*;
const EDGE_SUM_THRESHOLD: u32 = 0x0104_da4c;
const THREE_DOUBLE: u32 = 0x0102_1928;
const X87_SQRT: u32 = 0x00ec_6040;
fn compare_flags(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0
    } else if a < b {
        0x01
    } else {
        0x40
    }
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
fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() & 1 == 0
}
fn triangle_normal(ab: Vec4, ac: Vec4) -> Vec4 {
    sub4(
        mul4(rotate_d2(ac), rotate_c9(ab)),
        mul4(rotate_c9(ac), rotate_d2(ab)),
    )
}
fn x87_to_float(value: f64) -> f32 {
    if value.is_nan() {
        let bits = value.to_bits();
        let sign = u32::from(bits >> 63 != 0) << 31;
        f32::from_bits(
            sign | 0x7f80_0000
                | 0x0040_0000
                | (u32::from_le_bytes((bits >> 29).to_le_bytes()[..4].try_into().unwrap())
                    & 0x007f_ffff),
        )
    } else {
        crate::native::to_float(value)
    }
}
type Vec4 = [f32; 4];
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
fn axis_from_edges(p: Vec4, q: Vec4) -> Vec4 {
    sub4(
        mul4(rotate_d2(p), rotate_c9(q)),
        mul4(rotate_c9(p), rotate_d2(q)),
    )
}
fn projection_range(vertices: &[Vec4; 3], axis: Vec4) -> (f32, f32) {
    let project = |v: Vec4| sum3(mul4(v, axis));
    let first = project(vertices[0]);
    let (mut minimum, mut maximum) = (first, first);
    for vertex in &vertices[1..] {
        let projection = project(*vertex);
        if compare_flags(float_to_x87(minimum), float_to_x87(projection)) & 0x41 == 0 {
            minimum = projection;
        } else if !test_parity_even(
            compare_flags(float_to_x87(maximum), float_to_x87(projection)),
            5,
        ) {
            maximum = projection;
        }
    }
    (minimum, maximum)
}
// Typed from 00dea980
pub fn triangle_quality(e: &mut Engine, a: u32, b: u32, c: u32) -> f32 {
    let three = e.mem.f64(THREE_DOUBLE);
    let va = load_vec4(e, a);
    let vb = load_vec4(e, b);
    let vc = load_vec4(e, c);
    let edge_ab = sub4(vb, va);
    let edge_ac = sub4(vc, va);
    let normal = triangle_normal(edge_ab, edge_ac);
    let length = sum3(mul4(normal, normal)).sqrt();
    let root = x87_to_float(e.call(X87_SQRT, &args![three]).f64());
    let length = float_to_x87(length);
    let numerator = x87_to_float(float_to_x87(root) * (length + length));
    let ca_squared = x87_quiet(sum3(mul4(edge_ac, edge_ac)));
    let to_c = sub4(vb, vc);
    let bc_squared = x87_quiet(sum3(mul4(to_c, to_c)));
    let to_b = sub4(va, vb);
    let ab_squared = sum3(mul4(to_b, to_b));
    let total = sum3([ab_squared, bc_squared, ca_squared, 0.0]);
    let threshold = float_to_x87(e.mem.f32(EDGE_SUM_THRESHOLD));
    if !test_parity_even(compare_flags(threshold, float_to_x87(total)), 5) {
        x87_quiet(numerator / total)
    } else {
        0.0
    }
}

// Typed from 00deab10
pub fn hk_geometry_processing_check_triangles_intersection(e: &mut Engine, a: u32, b: u32) -> bool {
    let va = [0, 1, 2].map(|i| load_vec4(e, a + 0x10 * i));
    let vb = [0, 1, 2].map(|i| load_vec4(e, b + 0x10 * i));
    let edge_a = |from: usize, to: usize| sub4(va[to], va[from]);
    let edge_b = |from: usize, to: usize| sub4(vb[to], vb[from]);
    let mut axes = Vec::with_capacity(20);
    axes.push(axis_from_edges(edge_a(0, 2), edge_a(0, 1)));
    axes.push(axis_from_edges(edge_b(0, 2), edge_b(0, 1)));
    axes.push(axis_from_edges(edge_b(0, 1), edge_a(0, 1)));
    axes.push(axis_from_edges(edge_b(1, 2), edge_a(0, 1)));
    axes.push(axis_from_edges(edge_a(0, 1), edge_b(0, 2)));
    axes.push(axis_from_edges(edge_a(1, 2), edge_b(1, 0)));
    axes.push(axis_from_edges(edge_a(1, 2), edge_b(2, 1)));
    axes.push(axis_from_edges(edge_a(1, 2), edge_b(0, 2)));
    axes.push(axis_from_edges(edge_a(0, 2), edge_b(0, 1)));
    axes.push(axis_from_edges(edge_a(0, 2), edge_b(1, 2)));
    axes.push(axis_from_edges(edge_a(0, 2), edge_b(2, 0)));
    for first in va {
        for second in vb {
            axes.push(sub4(first, second));
        }
    }
    for axis in axes {
        let (minimum_a, maximum_a) = projection_range(&va, axis);
        let (minimum_b, maximum_b) = projection_range(&vb, axis);
        if !test_parity_even(
            compare_flags(float_to_x87(maximum_b), float_to_x87(minimum_a)),
            5,
        ) {
            return false;
        }
        if compare_flags(float_to_x87(minimum_b), float_to_x87(maximum_a)) & 0x41 == 0 {
            return false;
        }
    }
    true
}
