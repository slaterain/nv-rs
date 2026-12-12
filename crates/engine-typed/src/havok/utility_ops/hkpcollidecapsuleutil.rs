use engine_core::prelude::*;
fn cross(a: Vec4, b: Vec4) -> Vec4 {
    sub(mul(zxy(b), yzx(a)), mul(yzx(b), zxy(a)))
}
fn load(e: &Engine, at: u32) -> Vec4 {
    [
        e.mem.f32(at),
        e.mem.f32(at + 4),
        e.mem.f32(at + 8),
        e.mem.f32(at + 12),
    ]
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn store(e: &mut Engine, at: u32, value: Vec4) {
    for (lane, component) in value.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            component,
        );
    }
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
type Vec4 = [f32; 4];
fn yzx(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn zxy(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}
// Typed from 00cd6120
pub fn the_triangle_helper_makes_the_normal_and_the_transposed_matrix(
    e: &mut Engine,
    matrix: Ptr,
    normal: Ptr,
    triangle: Ptr,
    scales: Ptr,
) {
    let (matrix, normal, triangle, scales) =
        (matrix.addr(), normal.addr(), triangle.addr(), scales.addr());
    let first = load(e, triangle);
    let second = load(e, triangle + 0x10);
    let third = load(e, triangle + 0x20);
    let edge_second_third = sub(third, second);
    let edge_first_second = sub(second, first);
    let edge_third_first = sub(first, third);
    let factor = e.mem.f32(scales + 0xc);
    let cross_normal = mul(cross(edge_second_third, edge_third_first), splat(factor));
    store(e, normal, cross_normal);
    let along_first = mul(splat(e.mem.f32(scales)), edge_second_third);
    let along_second = mul(splat(e.mem.f32(scales + 4)), edge_third_first);
    let along_third = mul(splat(e.mem.f32(scales + 8)), edge_first_second);
    store(e, matrix, cross(along_first, cross_normal));
    store(e, matrix + 0x10, cross(along_second, cross_normal));
    store(e, matrix + 0x20, cross(along_third, cross_normal));
    for (high, low) in [(0x10u32, 4u32), (0x20, 8), (0x24, 0x18)] {
        let from_low = x87_quiet_bits(e.mem.u32(matrix + low));
        let from_high = x87_quiet_bits(e.mem.u32(matrix + high));
        e.mem.set_u32(matrix + high, from_low);
        e.mem.set_u32(matrix + low, from_high);
    }
    for (lane, offset) in [0xcu32, 0x1c, 0x2c].into_iter().enumerate() {
        let word = x87_quiet_bits(
            e.mem
                .u32(normal + 4 * u32::try_from(lane).expect("index fits in a game word")),
        );
        e.mem.set_u32(matrix + offset, word);
    }
    store(e, matrix + 0x30, [0.0; 4]);
    let scale = x87_quiet(e.mem.f32(scales + 0x10));
    let reversed = -x87_quiet(e.mem.f32(scales));
    e.mem.set_f32(
        matrix + 0x30,
        crate::native::to_float(f64::from(scale) * f64::from(reversed)),
    );
}
