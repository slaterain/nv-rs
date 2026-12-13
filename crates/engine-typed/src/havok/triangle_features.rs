//! Triangle projections, reciprocal Gram matrices and closest-feature selection.
use crate::havok::{self, FAMILY};
use engine_core::{
    prelude::*,
    typed_call,
    x87::{rsqrt_estimate, x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_store32, x87_sub},
};
type Vec4 = [f32; 4];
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
fn dot(a: Vec4, b: Vec4) -> f32 {
    sum3(mul4(a, b))
}
fn normal(a: Vec4, b: Vec4) -> Vec4 {
    let yzx = |v: Vec4| [v[1], v[2], v[0], v[3]];
    let zxy = |v: Vec4| [v[2], v[0], v[1], v[3]];
    sub4(mul4(zxy(b), yzx(a)), mul4(yzx(b), zxy(a)))
}
fn wide(x: f32) -> f64 {
    x87_load32(x.to_bits())
}
fn narrow(x: f64) -> f32 {
    f32::from_bits(x87_store32(x))
}
fn determinant(b: f32, c: f32, m: f32) -> f32 {
    let product = narrow(x87_mul(wide(b), wide(c)));
    let square = narrow(x87_mul(wide(m), wide(m)));
    narrow(x87_sub(wide(product), wide(square)))
}
fn difference(a: f32, b: f32, c: f32, d: f32) -> f32 {
    narrow(x87_sub(
        x87_mul(wide(a), wide(b)),
        x87_mul(wide(c), wide(d)),
    ))
}
// Typed from 00e61a10
pub fn barycentric(e: &mut Engine, point: Ptr, a: Ptr, base: Ptr, c: Ptr, out: Ptr) {
    let origin = load_vec4(e, base.addr());
    let left = load_vec4(e, a.addr());
    let right = load_vec4(e, c.addr());
    let u = sub4(left, origin);
    let v = sub4(right, origin);
    let b = dot(u, u);
    let cc = dot(v, v);
    let m = dot(v, u);
    let det = determinant(b, cc, m);
    let weights = if det > 0.0 {
        let delta = sub4(origin, load_vec4(e, point.addr()));
        let h = dot(delta, u);
        let k = dot(delta, v);
        let x = difference(k, m, cc, h);
        let y = difference(h, m, b, k);
        let inv = wide(narrow(x87_div(1.0, wide(det))));
        [
            wide(x),
            x87_sub(x87_sub(wide(det), wide(x)), wide(y)),
            wide(y),
        ]
        .map(|w| narrow(x87_mul(w, inv)))
    } else {
        let edge = sub4(left, right);
        let length = dot(edge, edge);
        let project = |from, axis, denominator| {
            let delta = sub4(load_vec4(e, point.addr()), from);
            let t = narrow(x87_div(wide(dot(delta, axis)), wide(denominator)));
            (t, narrow(x87_sub(1.0, wide(t))))
        };
        let use_left = b >= cc;
        if length >= if use_left { b } else { cc } {
            if use_left && length <= 0.0 {
                [0.0; 3]
            } else {
                let (t, r) = project(right, edge, length);
                [t, 0.0, r]
            }
        } else if use_left {
            let (t, r) = project(origin, u, b);
            [t, r, 0.0]
        } else {
            let (t, r) = project(origin, v, cc);
            [0.0, r, t]
        }
    };
    for (offset, w) in [0, 4, 8].into_iter().zip(weights) {
        e.mem.set_f32(out.addr() + offset, w);
    }
}
// Typed from 00e61d30
pub fn reciprocal_gram(e: &mut Engine, triangle: Ptr, out: Ptr) {
    let t = triangle.addr();
    let origin = load_vec4(e, t + 16);
    let left = sub4(load_vec4(e, t), origin);
    let right = sub4(load_vec4(e, t + 32), origin);
    let b = dot(left, left);
    let c = dot(right, right);
    let m = dot(right, left);
    let inverse = wide(narrow(x87_div(1.0, wide(determinant(b, c, m)))));
    let n = normal(left, right);
    let length = engine_core::sse::sqrt(dot(n, n));
    let [xx, yy, xy] = [b, c, m].map(|v| narrow(x87_mul(wide(v), inverse)));
    store_vec4(
        e,
        out.addr(),
        [xx, yy, xy, narrow(x87_div(1.0, wide(length)))],
    );
}
const SIGN_MASK: u32 = 0x010c_44d0;
const X87_SQRT: u32 = 0x00ec_6040;
/// The four thresholds the three barycentric tests compare against (`01267e30`), the doubles
/// `0.001` (`01016978`) and `1.001` (`010cb448`) added to them and the `float` in the fourth
/// lane (`01017d00`).
const THRESHOLDS: u32 = 0x0126_7e30;
const SHIFT_SMALL_DOUBLE: u32 = 0x0101_6978;
const SHIFT_ONE_DOUBLE: u32 = 0x010c_b448;
/// The tables of signed bytes: the feature for each outcome of the three tests (`010ececc`),
/// and the vertex neighbours / edge ends (`010eced4`, `010eced6`, `010ecedc`).
const OUTCOME_TABLE: u32 = 0x010e_cecc;
const NEIGHBOUR_TABLE_NEXT: u32 = 0x010e_ced6;
const NEIGHBOUR_TABLE_PREVIOUS: u32 = 0x010e_ced4;
const EDGE_TABLE_FIRST: u32 = 0x010e_cedc;
/// `float` zero (`01011d78`), 3.0 (`01017718`) and 0.5 (`01016248`) of the refined `RSQRTSS`.
const ZERO_FLOAT: u32 = 0x0101_1d78;
const THREE_FLOAT: u32 = 0x0101_7718;
const HALF_FLOAT: u32 = 0x0101_6248;

fn signed_table_byte(e: &Engine, base: u32, index: i32) -> i32 {
    i32::from(e.mem.i8(base.wrapping_add(index as u32)))
}

/// What `closest_feature` writes into the feature record at `info` (a byte count, then 16-bit
/// vertex indexes at +2, +4 and +6) when it is not null.
fn write_feature(e: &mut Engine, info: u32, count: u8, first: i32, second: i32) {
    if info == 0 {
        return;
    }
    e.mem.set_u16(
        info + 2,
        u16::try_from(first & 0xffff).expect("feature index"),
    );
    if count == 2 {
        e.mem.set_u16(
            info + 4,
            u16::try_from(second & 0xffff).expect("feature index"),
        );
    }
    e.mem.set_u8(info, count);
}

/// Records which end or edge a `closestPointLineSeg` result (4, 8 or other) stands for.
fn record_segment_feature(e: &mut Engine, info: u32, result: u32, first: i32, second: i32) {
    if info == 0 {
        return;
    }
    if result == 4 {
        write_feature(e, info, 1, first, 0);
    } else if result == 8 {
        write_feature(e, info, 1, second, 0);
    } else {
        write_feature(e, info, 2, first, second);
    }
}

/// The normalized `point - closest` and its length, written to `out` (the refined `RSQRTSS`
/// with a zero squared length giving a zero factor), for the edge case.
fn finish_from_difference(e: &mut Engine, point: u32, closest: Vec4, out: u32) {
    let difference = sub4(load_vec4(e, point), closest);
    let squared = mul4(difference, difference);
    let length = sum3(squared);
    let zero = e.mem.f32(ZERO_FLOAT);
    let three = e.mem.f32(THREE_FLOAT);
    let half = e.mem.f32(HALF_FLOAT);
    let estimate = rsqrt_estimate(length);
    let refined = (half * estimate) * (three - (length * estimate) * estimate);
    let factor = if length == zero { 0.0 } else { refined };
    store_vec4(e, out, mul4(difference, [factor; 4]));
    let distance = sum3(squared) * factor;
    e.mem
        .set_u32(out + 0x10, havok::quiet_bits(distance.to_bits()));
}

/// `1 / float(sqrt(x))` of a `float` through the CRT's square root and the x87 stack, as the
/// two vertex paths of `closest_feature` make it.
fn inverse_root(e: &mut Engine, bits: u32) -> u32 {
    let root = x87_store32(e.call(X87_SQRT, &args![x87_load32(bits)]).f64());
    x87_store32(x87_div(1.0, x87_load32(root)))
}
fn segment(e: &mut Engine, point: Ptr, a: Ptr, b: Ptr, out: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x00d2_30e0,
        havok::contact_ops::hklinesegmentutil::hk_line_segment_closest_point(e, point, a, b, out)
    )
}
// Typed from 00e62100
pub fn closest_feature(
    e: &mut Engine,
    point: Ptr,
    triangle: Ptr,
    plane: Ptr,
    out: Ptr,
    info: Ptr,
) -> u32 {
    let info = info.addr();
    if info != 0 {
        e.mem.set_u8(info, 0);
    }
    let t = triangle.addr();
    let p = plane.addr();
    let o = out.addr();
    let origin = load_vec4(e, t + 16);
    let delta = sub4(origin, load_vec4(e, point.addr()));
    let left = sub4(load_vec4(e, t), origin);
    let right = sub4(load_vec4(e, t + 32), origin);
    let h = dot(left, delta);
    let k = dot(right, delta);
    let m = e.mem.f32(p + 8);
    let x = wide(difference(k, m, e.mem.f32(p + 4), h));
    let y = wide(difference(h, m, e.mem.f32(p), k));
    let shift = e.mem.f64(SHIFT_SMALL_DOUBLE);
    let one = e.mem.f64(SHIFT_ONE_DOUBLE);
    let lanes = [
        x87_add(x, shift),
        x87_sub(x87_sub(one, x), y),
        x87_add(y, shift),
    ]
    .map(narrow);
    let thresholds = load_vec4(e, THRESHOLDS);
    let mask = (0..3).fold(0i32, |bits, i| {
        bits | (i32::from(thresholds[i] < lanes[i]) << i)
    });
    if mask == 7 {
        let n = normal(left, right);
        store_vec4(e, o, n);
        let scaled = mul4([e.mem.f32(p + 12); 4], n);
        let distance = havok::quiet(dot(delta, scaled));
        e.mem.set_f32(o + 16, distance);
        store_vec4(e, o, scaled);
        if distance > 0.0 {
            for j in [0, 4, 8, 12] {
                e.mem
                    .set_u32(o + j, e.mem.u32(o + j) ^ e.mem.u32(SIGN_MASK + j));
            }
        } else {
            e.mem.set_f32(o + 16, -distance);
        }
        if info != 0 {
            e.mem.set_u8(info, 3);
            e.mem.set_u16(info + 2, 0);
            e.mem.set_u16(info + 4, 1);
            e.mem.set_u16(info + 6, 2);
        }
        return 0;
    }
    let feature = signed_table_byte(e, OUTCOME_TABLE, mask);
    let vertex = |i: i32| Ptr::new(t.wrapping_add((i as u32) << 4));
    if feature < 0 {
        let a = signed_table_byte(e, EDGE_TABLE_FIRST, feature);
        let b = signed_table_byte(e, EDGE_TABLE_FIRST + 2, feature);
        let (code, closest) = e.with_stack(16, |e, tmp| {
            let code = segment(e, point, vertex(b), vertex(a), tmp);
            (code, load_vec4(e, tmp.addr()))
        });
        record_segment_feature(e, info, code, a, b);
        finish_from_difference(e, point.addr(), closest, o);
    } else {
        let next = signed_table_byte(e, NEIGHBOUR_TABLE_NEXT, feature);
        let prev = signed_table_byte(e, NEIGHBOUR_TABLE_PREVIOUS, feature);
        let (a, b, first, second) = e.with_stack(32, |e, tmp| {
            let other = Ptr::new(tmp.addr() + 16);
            let a = segment(e, point, vertex(feature), vertex(next), tmp);
            let b = segment(e, point, vertex(prev), vertex(feature), other);
            (a, b, load_vec4(e, tmp.addr()), load_vec4(e, other.addr()))
        });
        let pos = load_vec4(e, point.addr());
        let candidate = |q| {
            let v = sub4(pos, q);
            (v, dot(v, v))
        };
        let (v1, l1) = candidate(first);
        let (v2, l2) = candidate(second);
        let (v, l, code, adjacent) = if l2 > l1 {
            (v1, l1, a, next)
        } else {
            (v2, l2, b, prev)
        };
        let inv = inverse_root(e, l.to_bits());
        record_segment_feature(e, info, code, feature, adjacent);
        e.mem
            .set_u32(o + 16, x87_store32(x87_mul(wide(l), x87_m32(inv))));
        store_vec4(e, o, mul4([f32::from_bits(inv); 4], v));
    }
    1
}
