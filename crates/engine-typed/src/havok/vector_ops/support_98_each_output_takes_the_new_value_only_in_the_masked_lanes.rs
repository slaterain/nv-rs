use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn blend(mask: [u32; 4], value: Vec4, old: [u32; 4]) -> [u32; 4] {
    [0, 1, 2, 3].map(|i| (mask[i] & value[i].to_bits()) | (!mask[i] & old[i]))
}
fn store_bits(e: &mut Engine, at: u32, bits: [u32; 4]) {
    for (i, word) in bits.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            word,
        );
    }
}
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
// Typed from 00dd3020
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn each_output_takes_the_new_value_only_in_the_masked_lanes(
    e: &mut Engine,
    out_b: u32,
    mask_b: u32,
    mask_a: u32,
    p: u32,
    q: u32,
    out_a: u32,
    r: u32,
    s: u32,
) {
    // k = 0
    let old_a = load_bits(e, out_a);
    let x = load_vec4(e, q);
    let y = load_vec4(e, r);
    let z = load_vec4(e, p);
    let first = mul4(x, y);
    let w = load_vec4(e, s);
    let value = add4(first, mul4(w, z));
    let mask = load_bits(e, mask_a);
    store_bits(e, out_a, blend(mask, value, old_a));
    let mask = load_bits(e, mask_b);
    let old_b = load_bits(e, out_b);
    store_bits(e, out_b, blend(mask, value, old_b));
    // k = 1 and 2
    for k in 1..3u32 {
        let at = 0x10 * k;
        let x = load_vec4(e, p + at);
        let y = load_vec4(e, s);
        let old_a = load_bits(e, out_a + at);
        let first = mul4(x, y);
        let z = load_vec4(e, q + at);
        let w = load_vec4(e, r);
        let value = add4(first, mul4(z, w));
        let mask = load_bits(e, mask_a);
        store_bits(e, out_a + at, blend(mask, value, old_a));
        let mask = load_bits(e, mask_b);
        let old_b = load_bits(e, out_b + at);
        store_bits(e, out_b + at, blend(mask, value, old_b));
    }
}
