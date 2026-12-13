use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
// Typed from 00dd31b0
pub fn a_lane_is_all_ones_only_when_the_product_is_negative(
    e: &mut Engine,
    a: u32,
    out: u32,
    b: u32,
) {
    let vb = load_vec4(e, b);
    let va = load_vec4(e, a);
    let product = mul4(va, vb);
    for (i, lane) in product.into_iter().enumerate() {
        let mask: u32 = if lane < 0.0 { 0xffff_ffff } else { 0 };
        e.mem.set_u32(
            out + 4 * u32::try_from(i).expect("index fits in a game word"),
            mask,
        );
    }
}
