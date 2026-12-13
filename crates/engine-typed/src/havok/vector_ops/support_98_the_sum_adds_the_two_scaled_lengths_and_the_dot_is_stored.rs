use super::splat;
use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn rotate_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
fn rotate_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
const ONES: u32 = 0x010e_c7f0;
const SIGN_MASK: u32 = 0x010c_44d0;

fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
// Typed from 00db47a0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored(
    e: &mut Engine,
    a: u32,
    b: u32,
    first: u32,
    second: u32,
    c: u32,
    out_dot: u32,
    out_sum: u32,
) {
    let va = load_vec4(e, a);
    let vb0 = load_vec4(e, b);
    let rotated_a = (rotate_c9(va), rotate_d2(va));
    let u = sub4(
        mul4(rotate_c9(vb0), rotated_a.1),
        mul4(rotate_d2(vb0), rotated_a.0),
    );
    let vb1 = load_vec4(e, b + 0x10);
    let first_factor = e.mem.u32(first + 0xa0);
    let u_squared = mul4(u, u);
    let v = sub4(
        mul4(rotate_c9(vb1), rotated_a.1),
        mul4(rotate_d2(vb1), rotated_a.0),
    );
    let v_squared = mul4(v, v);
    let sqrt_u = sum3(u_squared).sqrt();
    // FMUL by the stored square root, FSTP: the first product as a `float`.
    let first_product = store_float(rounded(
        x87_load32(first_factor) * x87_m32(sqrt_u.to_bits()),
    ));
    let sqrt_v = sum3(v_squared).sqrt();
    let second_factor = e.mem.u32(second + 0xa0);
    let second_product = store_float(rounded(
        x87_load32(second_factor) * x87_m32(sqrt_v.to_bits()),
    ));
    let sum = store_float(rounded(x87_load32(first_product) + x87_m32(second_product)));
    e.mem.set_u32(out_sum, sum);
    let va = load_vec4(e, a);
    let vc = load_vec4(e, c);
    let dot = sum3(mul4(va, vc));
    e.mem.set_u32(out_dot, x87_quiet(dot).to_bits());
}

// Typed from 00db48a0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_triple_product_of_the_two_offsets_is_weighted_and_summed(
    e: &mut Engine,
    b: u32,
    d: u32,
    p: u32,
    a: u32,
    w: u32,
    n: u32,
    t: f32,
) -> f32 {
    let time = x87_load32(t.to_bits());
    let ones = load_vec4(e, ONES);
    let a_time = e.mem.u32(a + 0x4c);
    let a_low = load_vec4(e, a + 0x40);
    let vp = load_vec4(e, p);
    let a_scale = e.mem.u32(a + 0x5c);
    let s_a = f32::from_bits(store_float(rounded(
        rounded(time - x87_m32(a_time)) * x87_m32(a_scale),
    )));
    let splat_a = splat(s_a);
    let b_time = e.mem.u32(b + 0x4c);
    let one_minus_a = sub4(ones, splat_a);
    let a_scaled_low = mul4(one_minus_a, a_low);
    let a_high = load_vec4(e, a + 0x50);
    let b_scale = e.mem.u32(b + 0x5c);
    let a_scaled_high = mul4(a_high, splat_a);
    let position_a = add4(a_scaled_low, a_scaled_high);
    let b_low = load_vec4(e, b + 0x40);
    let s_b = f32::from_bits(store_float(rounded(
        rounded(time - x87_m32(b_time)) * x87_m32(b_scale),
    )));
    let da = sub4(vp, position_a);
    let splat_b = splat(s_b);
    let b_scaled_low = mul4(sub4(ones, splat_b), b_low);
    let b_high = load_vec4(e, b + 0x50);
    let b_scaled_high = mul4(b_high, splat_b);
    let position_b = add4(b_scaled_low, b_scaled_high);
    let db = sub4(vp, position_b);
    let d0 = load_vec4(e, d);
    let cross_a = sub4(
        mul4(rotate_d2(da), rotate_c9(d0)),
        mul4(rotate_c9(da), rotate_d2(d0)),
    );
    let d1 = load_vec4(e, d + 0x10);
    let vn = load_vec4(e, n);
    let mask = [0, 1, 2, 3].map(|i| e.mem.u32(SIGN_MASK + 4 * i));
    let negated_n: Vec4 = [0, 1, 2, 3].map(|i| f32::from_bits(vn[i].to_bits() ^ mask[i]));
    let first = add4(cross_a, negated_n);
    let cross_b = sub4(
        mul4(rotate_d2(db), rotate_c9(d1)),
        mul4(rotate_c9(db), rotate_d2(d1)),
    );
    let vw = load_vec4(e, w);
    let weighted = mul4(sub4(first, cross_b), vw);
    x87_quiet(sum3(weighted))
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
