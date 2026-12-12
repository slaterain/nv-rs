use engine_core::prelude::*;
type Vec4 = [f32; 4];
const SIGN_MASK: u32 = 0x010c_44d0;
fn below_zero_mask(v: Vec4) -> u32 {
    (0..3).fold(0, |mask, i| mask | (u32::from(v[i] < 0.0) << i))
}
fn triangle_numerators(p: Vec4, a: Vec4, b: Vec4, c: Vec4) -> (Vec4, Vec4) {
    let ab = sub4(c, b);
    let ca = sub4(a, c);
    let ba = sub4(b, a);
    let normal = cross(ab, ca);
    let first = mul4(cross(sub4(p, b), ab), normal);
    let second = mul4(cross(sub4(p, c), ca), normal);
    let third = mul4(cross(sub4(p, a), ba), normal);
    (lane_sums(first, second, third), normal)
}
fn cross(a: Vec4, b: Vec4) -> Vec4 {
    sub4(
        mul4(rotate_c9(a), rotate_d2(b)),
        mul4(rotate_d2(a), rotate_c9(b)),
    )
}
fn lane_sums(u: Vec4, v: Vec4, w: Vec4) -> Vec4 {
    let low = unpcklps(u, v);
    let high = unpckhps(u, v);
    let first = movlhps(low, w);
    let second = shufps(movhlps(first, low), w, 0xd4);
    let third = shufps(high, w, 0xe4);
    add4(third, add4(second, first))
}
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn movhlps(dst: Vec4, src: Vec4) -> Vec4 {
    [src[2], src[3], dst[2], dst[3]]
}
fn movlhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], dst[1], src[0], src[1]]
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
fn unpckhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[2], src[2], dst[3], src[3]]
}
fn unpcklps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], src[0], dst[1], src[1]]
}
// Typed from 00e4da90
pub fn hk_gsk_check_triangle_boundaries_1(
    e: &mut Engine,
    this: u32,
    point: u32,
    triangle: u32,
    normal_out: u32,
) -> u32 {
    let a = load_vec4(e, triangle);
    let b = load_vec4(e, triangle + 0x10);
    let c = load_vec4(e, triangle + 0x20);
    let p = load_vec4(e, point);
    let (sums, normal) = triangle_numerators(p, a, b, c);
    store_vec4(e, this, sums);
    let mask = below_zero_mask(sums);
    store_vec4(e, normal_out, normal);
    if mask != 7 {
        return mask;
    }
    let depth = sub4(load_vec4(e, this + 0x20), load_vec4(e, this + 0xa0));
    let dot = sum3(mul4(depth, normal));
    if dot.to_bits() >> 31 == 0 {
        return mask;
    }
    let first = load_vec4(e, triangle);
    let flipped = [0, 1, 2, 3].map(|i| {
        f32::from_bits(
            normal[i].to_bits()
                ^ e.mem
                    .u32(SIGN_MASK + 4 * u32::try_from(i).expect("index fits in a game word")),
        )
    });
    let second = load_vec4(e, triangle + 0x10);
    store_vec4(e, triangle, second);
    store_vec4(e, triangle + 0x10, first);
    store_vec4(e, normal_out, flipped);
    let high = load_vec4(e, triangle + 0x50);
    let low = load_vec4(e, triangle + 0x40);
    store_vec4(e, triangle + 0x40, high);
    store_vec4(e, triangle + 0x50, low);
    let x = x87_quiet(e.mem.f32(this));
    let y = x87_quiet(e.mem.f32(this + 4));
    e.mem.set_f32(this, y);
    e.mem.set_f32(this + 4, x87_quiet(x));
    e.mem.set_u32(this + 0x1c, 1);
    mask
}

// Typed from 00e4dc70
pub fn hk_gsk_check_triangle_boundaries_0(
    e: &mut Engine,
    out: u32,
    point: u32,
    triangle: u32,
    _unused: u32,
) -> u32 {
    let a = load_vec4(e, triangle);
    let b = load_vec4(e, triangle + 0x10);
    let c = load_vec4(e, triangle + 0x20);
    let p = load_vec4(e, point);
    let (sums, _) = triangle_numerators(p, a, b, c);
    store_vec4(e, out, sums);
    below_zero_mask(sums)
}
