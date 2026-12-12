use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
fn vertex_vertex(e: &mut Engine, simplex: u32, base: u32, out: u32) -> u32 {
    let a = vertex(e, simplex, base, 0);
    let b = vertex(e, simplex, base, 1);
    let delta = sub(a, b);
    let distance2 = sum3(mul(delta, delta));
    let tolerance = e.mem.f32(base + TOLERANCE_OFFSET);
    if f64::from(tolerance) < f64::from(distance2) {
        return 1;
    }
    store_vec(e, out + 0x10, delta);
    let direction = direction(e, base);
    store_vec(e, out + 0x20, direction);
    store_vec(e, out, a);
    0
}
const TOLERANCE_OFFSET: u32 = 0x11c;
fn direction(e: &Engine, base: u32) -> Vec4 {
    load_vec(e, base + DIRECTION_OFFSET)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn sum3(lanes: Vec4) -> f32 {
    lanes[2] + (lanes[1] + lanes[0])
}
fn vertex(e: &Engine, simplex: u32, base: u32, index: u32) -> Vec4 {
    load_vec(e, base + u32::from(e.mem.u8(simplex + 4 + index)))
}
const DIRECTION_OFFSET: u32 = 0x100;
type Vec4 = [f32; 4];
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn vertex_edge(e: &mut Engine, simplex: u32, base: u32, out: u32) -> u32 {
    let a = vertex(e, simplex, base, 0);
    let b = vertex(e, simplex, base, 1);
    let c = vertex(e, simplex, base, 2);
    store_vec(e, out, a);
    let direction = direction(e, base);
    store_vec(e, out + 0x20, direction);
    let Some(t) = segment_parameter(e, base, sub(c, b), sub(c, a), sub(a, b)) else {
        return 1;
    };
    let point = blend(e, t, b, c);
    store_vec(e, out + 0x10, sub(a, point));
    0
}
fn blend(e: &Engine, t: f32, p: Vec4, q: Vec4) -> Vec4 {
    let ones = load_vec(e, ONES);
    add_lanes(mul(sub(ones, [t; 4]), p), mul([t; 4], q))
}
fn segment_parameter(e: &Engine, base: u32, u: Vec4, v: Vec4, w: Vec4) -> Option<f32> {
    let n = cross(u, v);
    let squares = mul(n, n);
    let first = sum3(mul(v, u));
    let second = sum3(mul(w, u));
    let fourth = squares[3] + (squares[3] + squares[1]);
    let tolerance = e.mem.f32(base + TOLERANCE_OFFSET);
    let length2 = sum3(mul(u, u));
    if f64::from(tolerance) * f64::from(length2) < f64::from(fourth) {
        return None;
    }
    if first < 0.0 || second < 0.0 {
        return None;
    }
    Some(first / (first + second))
}
const ONES: u32 = 0x010e_c7f0;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn cross(x: Vec4, y: Vec4) -> Vec4 {
    let (x_c9, x_d2) = (shufps(x, x, 0xc9), shufps(x, x, 0xd2));
    let (y_c9, y_d2) = (shufps(y, y, 0xc9), shufps(y, y, 0xd2));
    sub(mul(x_c9, y_d2), mul(x_d2, y_c9))
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let imm = usize::from(imm);
    [
        dst[imm & 3],
        dst[(imm >> 2) & 3],
        src[(imm >> 4) & 3],
        src[(imm >> 6) & 3],
    ]
}
fn edge_vertex(e: &mut Engine, simplex: u32, base: u32, out: u32) -> u32 {
    let direction = direction(e, base);
    store_vec(e, out + 0x20, direction);
    let a = vertex(e, simplex, base, 0);
    let b = vertex(e, simplex, base, 1);
    let c = vertex(e, simplex, base, 2);
    let Some(t) = segment_parameter(e, base, sub(b, a), sub(b, c), sub(c, a)) else {
        return 1;
    };
    let point = blend(e, t, b, a);
    store_vec(e, out, point);
    store_vec(e, out + 0x10, sub(point, c));
    0
}
fn edge_edge(e: &mut Engine, simplex: u32, base: u32, out: u32) -> u32 {
    let a = vertex(e, simplex, base, 0);
    let b = vertex(e, simplex, base, 1);
    let c = vertex(e, simplex, base, 2);
    let d = vertex(e, simplex, base, 3);
    let first = sub(b, a);
    let second = sub(d, c);
    let normal = cross(first, second);
    let u2 = cross(second, normal);
    let u3 = cross(first, normal);
    let (b_to_d, a_to_c) = (sub(b, d), sub(a, c));
    let lane_p = mul(u2, b_to_d);
    let lane_q = mul(u2, a_to_c);
    let lane_r = mul(u3, a_to_c);
    let lane_s = mul(u3, b_to_d);
    let sums = dot_lanes([lane_q, lane_r, lane_p, lane_s]);
    let direction = direction(e, base);
    store_vec(e, out + 0x20, direction);
    let mask = negative_mask(sums);
    if mask != 3 && mask != 0xc {
        return 1;
    }
    let t1 = sums[0] / (sums[0] - sums[2]);
    let on_first = blend(e, t1, a, b);
    store_vec(e, out, on_first);
    let t2 = sums[1] / (sums[1] - sums[3]);
    let on_second = blend(e, t2, c, d);
    store_vec(e, out + 0x10, sub(on_first, on_second));
    0
}
fn triangle_vertex(e: &mut Engine, simplex: u32, base: u32, out: u32) -> u32 {
    let a = vertex(e, simplex, base, 0);
    let b = vertex(e, simplex, base, 1);
    let c = vertex(e, simplex, base, 2);
    let d = vertex(e, simplex, base, 3);
    let to_a = sub(a, d);
    store_vec(e, out + 0x10, to_a);
    let normal = unit_normal(e, cross(sub(c, b), sub(a, c)));
    let lane_a = mul(cross(sub(d, b), sub(c, b)), normal);
    let lane_b = mul(cross(sub(d, c), sub(a, c)), normal);
    let lane_c = mul(cross(sub(d, a), sub(b, a)), normal);
    let lane_d = mul(direction(e, base), normal);
    let height = sum3(mul(normal, to_a));
    store_vec(e, out, add_lanes(mul([height; 4], normal), d));
    let sums = dot_lanes([lane_a, lane_b, lane_c, lane_d]);
    finish_normal(e, out, normal, negative_mask(sums))
}
fn vertex_triangle(e: &mut Engine, simplex: u32, base: u32, out: u32) -> u32 {
    let a = vertex(e, simplex, base, 0);
    let b = vertex(e, simplex, base, 1);
    let c = vertex(e, simplex, base, 2);
    let d = vertex(e, simplex, base, 3);
    store_vec(e, out, a);
    store_vec(e, out + 0x10, sub(a, b));
    let (z, w, m) = (sub(d, c), sub(b, d), sub(c, b));
    let normal = unit_normal(e, cross(z, w));
    let (r, s, q) = (sub(a, c), sub(a, d), sub(a, b));
    let lane_a = mul(cross(r, z), normal);
    let lane_b = mul(cross(q, m), normal);
    let lane_c = mul(cross(s, w), normal);
    let lane_d = mul(direction(e, base), normal);
    let sums = dot_lanes([lane_a, lane_c, lane_b, lane_d]);
    finish_normal(e, out, normal, negative_mask(sums))
}
fn dot_lanes(vectors: [Vec4; 4]) -> Vec4 {
    vectors.map(sum3)
}
fn finish_normal(e: &mut Engine, out: u32, normal: Vec4, mask: u32) -> u32 {
    store_vec(e, out + 0x20, normal);
    if mask & 8 != 0 {
        let flipped = std::array::from_fn(|lane| {
            f32::from_bits(
                normal[lane].to_bits()
                    ^ e.mem.u32(
                        SIGN_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"),
                    ),
            )
        });
        store_vec(e, out + 0x20, flipped);
    }
    !mask & 7
}
fn negative_mask(lanes: Vec4) -> u32 {
    lanes.iter().enumerate().fold(0, |mask, (lane, value)| {
        mask | (u32::from(*value < 0.0) << lane)
    })
}
fn unit_normal(e: &Engine, n: Vec4) -> Vec4 {
    let inverse = inverse_length(e, sum3(mul(n, n)));
    mul([inverse; 4], n)
}
const SIGN_MASK: u32 = 0x010c_44d0;
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO);
    let three: f32 = e.global(THREE);
    let half: f32 = e.global(HALF);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const HALF: u32 = 0x0101_6248;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
// Typed from 00dad640
pub fn hkgsk_manifold_cleanup(e: &mut Engine, manifold: Ptr, owner: Ptr, flag: u32) {
    let m = manifold.addr();
    let mut index = 0u32;
    if e.mem.u8(m + 2) != 0 {
        loop {
            let id = e.mem.u16(m + 6 + 8 * index);
            if id != 0xffff {
                e.vcall(owner.addr(), 0x14, &args![u32::from(id), flag]);
            }
            index += 1;
            if index >= u32::from(e.mem.u8(m + 2)) {
                break;
            }
        }
    }
    e.mem.set_u8(m + 2, 0);
    e.mem.set_u8(m, 0);
    e.mem.set_u8(m + 1, 0);
}

// Typed from 00dad6a0
pub fn vertex_against_vertex(e: &mut Engine, simplex: Ptr, base: Ptr, out: Ptr) -> u32 {
    vertex_vertex(e, simplex.addr(), base.addr(), out.addr())
}

// Typed from 00dad720
pub fn vertex_against_edge(e: &mut Engine, simplex: Ptr, base: Ptr, out: Ptr) -> u64 {
    let offset_b = u32::from(e.mem.u8(simplex.addr() + 5));
    let result = vertex_edge(e, simplex.addr(), base.addr(), out.addr());
    u64::from(result) | (u64::from(base.addr() + offset_b) << 32)
}

// Typed from 00dad860
pub fn edge_against_vertex(e: &mut Engine, simplex: Ptr, base: Ptr, out: Ptr) -> u64 {
    let offset_a = u32::from(e.mem.u8(simplex.addr() + 4));
    let result = edge_vertex(e, simplex.addr(), base.addr(), out.addr());
    u64::from(result) | (u64::from(base.addr() + offset_a) << 32)
}

// Typed from 00dad990
pub fn dispatch_simplex_by_vertex_counts(e: &mut Engine, base: Ptr, out: Ptr, simplex: Ptr) -> u32 {
    let key = u32::from(e.mem.u8(simplex.addr() + 1)) + u32::from(e.mem.u8(simplex.addr())) * 4;
    let (simplex, base, out) = (simplex.addr(), base.addr(), out.addr());
    match key {
        5 => vertex_vertex(e, simplex, base, out),
        6 => vertex_edge(e, simplex, base, out),
        7 => vertex_triangle(e, simplex, base, out),
        9 => edge_vertex(e, simplex, base, out),
        10 => edge_edge(e, simplex, base, out),
        13 => triangle_vertex(e, simplex, base, out),
        _ => 1,
    }
}
