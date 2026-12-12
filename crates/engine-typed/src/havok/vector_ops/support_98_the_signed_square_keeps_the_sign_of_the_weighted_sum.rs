use super::{
    load_vec_wrapping as load_vec, mulps, sse_lane, store_vec_wrapping as store_vec, subps,
};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn addss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a + b),
        dest[1],
        dest[2],
        dest[3],
    ]
}

fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}

// Typed from 00da82e0
pub fn the_signed_square_keeps_the_sign_of_the_weighted_sum(
    e: &mut Engine,
    eax: u32,
    ecx: u32,
    weights: u32,
) -> f32 {
    let p = load_vec(e, eax);
    let q = load_vec(e, ecx);
    let w = load_vec(e, weights);
    let weighted = mulps(subps(p, q), w);
    let sum = addss(shufps(weighted, weighted, 0x55), weighted);
    let total = addss(shufps(weighted, weighted, 0xaa), sum);
    let stored = total[0].to_bits();
    let value = x87_load32(stored);
    let magnitude = f64::from_bits(value.to_bits() & 0x7fff_ffff_ffff_ffff);
    let magnitude_bits = store_float(magnitude);
    let product = rounded(value * x87_m32(magnitude_bits));
    f32::from_bits(x87_quiet_bits(store_float(product)))
}

// Typed from 00da8350
pub fn the_plane_function_copies_the_normal_and_sums_the_product(
    e: &mut Engine,
    eax: u32,
    ecx: u32,
    q: u32,
    normal: u32,
    copy: u32,
) {
    let p = load_vec(e, ecx);
    let q = load_vec(e, q);
    let difference = subps(p, q);
    let n = load_vec(e, normal);
    store_vec(e, copy, n);
    let product = mulps(n, difference);
    let sum = addss(shufps(product, product, 0x55), product);
    let total = addss(shufps(product, product, 0xaa), sum);
    store_vec(e, eax, total);
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
