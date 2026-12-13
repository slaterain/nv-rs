use super::sum3;
use engine_core::prelude::*;
const EDGE_TABLE_FIRST: u32 = 0x010c_b440;
const EDGE_TABLE_SECOND: u32 = 0x010c_b442;
const MINUS_ONE: u32 = 0x0101_2054;
fn ld(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn load_float(e: &Engine, at: u32) -> f32 {
    x87_quiet(e.mem.f32(at))
}
fn signed_byte(e: &Engine, at: u32) -> i32 {
    i32::from(e.mem.u8(at) as i8)
}

fn vmul(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn vsub(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
type Vec4 = [f32; 4];
const SIGN_MASK: u32 = 0x010c_44d0;
fn copy16(e: &mut Engine, from: u32, to: u32) {
    for i in 0..4 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}
fn mask_at(e: &Engine, at: u32) -> [u32; 4] {
    [0, 4, 8, 12].map(|o| e.mem.u32(at + o))
}
fn movhlps(dst: Vec4, src: Vec4) -> Vec4 {
    [src[2], src[3], dst[2], dst[3]]
}
fn movlhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], dst[1], src[0], src[1]]
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |v: Vec4, shift: u8| v[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn st(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane,
        );
    }
}
fn unpckhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[2], src[2], dst[3], src[3]]
}
fn unpcklps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], src[0], dst[1], src[1]]
}
fn vadd(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn xorps(v: Vec4, mask: [u32; 4]) -> Vec4 {
    [0, 1, 2, 3].map(|i| f32::from_bits(v[i].to_bits() ^ mask[i]))
}
// Typed from 00da8390
pub fn find_closest_triangle_backup(
    e: &mut Engine,
    vertices: Ptr,
    point: Ptr,
    weights: Ptr,
) -> i32 {
    let v = vertices.addr();
    let w = weights.addr();
    let minus_one = load_float(e, MINUS_ONE);
    for i in 0..3u32 {
        let second = signed_byte(e, EDGE_TABLE_SECOND + i) as u32;
        let first = signed_byte(e, EDGE_TABLE_FIRST + i) as u32;
        let w_second = e.mem.f32(w + 4 * second);
        let w_first = e.mem.f32(w + 4 * first);
        if w_second >= 0.0 && w_first >= 0.0 {
            let base = ld(e, v + 16 * i);
            let apex = ld(e, v + 0x30);
            let edge_second = vsub(ld(e, v + 16 * second), base);
            let edge_first = vsub(ld(e, v + 16 * first), base);
            let to_point = vsub(ld(e, point.addr()), base);
            let to_apex = vsub(apex, base);
            let point_first = vmul(to_point, edge_first);
            let point_second = vmul(to_point, edge_second);
            let apex_second = vmul(to_apex, edge_second);
            let apex_first = vmul(to_apex, edge_first);
            let determinant =
                sum3(point_second) * sum3(apex_first) - sum3(point_first) * sum3(apex_second);
            // The exe tests the sign bit of the scalar result.
            let negative = determinant.to_bits() >> 31 != 0;
            if negative {
                e.mem.set_f32(w + 4 * first, minus_one);
            } else {
                e.mem.set_f32(w + 4 * second, minus_one);
            }
        }
    }
    for i in 0..3u32 {
        if 0.0 < e.mem.f32(w + 4 * i) {
            return i as i32;
        }
    }
    -1
}

// Typed from 00da8500
pub fn hkp_gsk_check_triangle_boundaries(
    e: &mut Engine,
    this: Ptr,
    query: Ptr,
    triangle: Ptr,
    update: i32,
) -> u32 {
    let t = this.addr();
    let tr = triangle.addr();
    let p2 = ld(e, tr + 0x20);
    let p1 = ld(e, tr + 0x10);
    let p0 = ld(e, tr);
    let e12 = vsub(p2, p1);
    let e12_zxy = shufps(e12, e12, 0xd2);
    let e12_yzx = shufps(e12, e12, 0xc9);
    let e20 = vsub(p0, p2);
    let e20_yzx = shufps(e20, e20, 0xc9);
    let e20_zxy = shufps(e20, e20, 0xd2);
    let e01 = vsub(p1, p0);
    let q = ld(e, query.addr());
    let normal = vsub(vmul(e12_yzx, e20_zxy), vmul(e12_zxy, e20_yzx));
    let q_p1 = vsub(q, p1);
    let q_p2 = vsub(q, p2);
    let q_p0 = vsub(q, ld(e, tr));
    let c1 = vsub(
        vmul(shufps(q_p1, q_p1, 0xc9), e12_zxy),
        vmul(shufps(q_p1, q_p1, 0xd2), e12_yzx),
    );
    let c2 = vsub(
        vmul(shufps(q_p2, q_p2, 0xc9), e20_zxy),
        vmul(shufps(q_p2, q_p2, 0xd2), e20_yzx),
    );
    let c0 = vsub(
        vmul(shufps(q_p0, q_p0, 0xc9), shufps(e01, e01, 0xd2)),
        vmul(shufps(q_p0, q_p0, 0xd2), shufps(e01, e01, 0xc9)),
    );
    let n1 = vmul(c1, normal);
    let n2 = vmul(c2, normal);
    let n0 = vmul(c0, normal);
    let low = unpcklps(n1, n2);
    let high = unpckhps(n1, n2);
    let x3 = movlhps(low, n0);
    let x2 = shufps(movhlps(x3, low), n0, 0xd4);
    let x0 = shufps(high, n0, 0xe4);
    let sums = vadd(x0, vadd(x2, x3));
    st(e, t + 0x160, sums);
    let mask = (0..3).fold(0u32, |m, i| if sums[i] < 0.0 { m | (1 << i) } else { m });
    if update != 0 {
        st(e, t + 0x120, normal);
        if mask == 7 {
            let toward = vmul(vsub(ld(e, t + 0x20), ld(e, t + 0xa0)), normal);
            if sum3(toward).to_bits() >> 31 != 0 {
                let flipped = xorps(normal, mask_at(e, SIGN_MASK));
                st(e, t + 0x120, flipped);
                for (a, b) in [(tr, tr + 0x10), (tr + 0x40, tr + 0x50)] {
                    let first = [0, 1, 2, 3].map(|i| e.mem.u32(a + 4 * i));
                    copy16(e, b, a);
                    for (i, word) in first.into_iter().enumerate() {
                        e.mem.set_u32(
                            b + 4 * u32::try_from(i).expect("index fits in a game word"),
                            word,
                        );
                    }
                }
                let kept = load_float(e, t + 0x160);
                let second = load_float(e, t + 0x164);
                e.mem.set_f32(t + 0x160, second);
                e.mem.set_f32(t + 0x164, kept);
                e.mem.set_u32(t + 0x14, 1);
            }
        }
    }
    mask
}
