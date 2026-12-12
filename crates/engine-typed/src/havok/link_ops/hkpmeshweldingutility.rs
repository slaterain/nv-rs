use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
const VERTEX_TOLERANCE: u32 = 0x0101_7d00;
fn close3(a: Lanes, b: Lanes, tolerance: f32) -> bool {
    (0..3).all(|lane| (a[lane] - b[lane]).abs() <= tolerance)
}
fn load(e: &Engine, at: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
type Lanes = [f32; 4];
const NORMAL_SIGN_MASK: u32 = 0x010c_4c00;
const TRIANGLE_NORMAL: u32 = 0x00dd_d620;
fn cross(a: Lanes, b: Lanes) -> Lanes {
    sub(
        mul(rotate_down(a), rotate_up(b)),
        mul(rotate_up(a), rotate_down(b)),
    )
}
fn dot3(a: Lanes, b: Lanes) -> f32 {
    sum3(mul(a, b))
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::mulps(a, b)
}
fn normalizing_scale(e: &Engine, squared: f32) -> f32 {
    let r = rsqrt_estimate(squared);
    let zero = e.global::<f32>(ZERO);
    let three = e.global::<f32>(THREE);
    let half = e.global::<f32>(HALF);
    let value = (half * r) * (three - (squared * r) * r);
    if squared == zero {
        0.0
    } else {
        value
    }
}
fn splat(value: f32) -> Lanes {
    [value; 4]
}
fn store(e: &mut Engine, at: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::subps(a, b)
}
fn sum3(v: Lanes) -> f32 {
    engine_core::sse::add(v[2], engine_core::sse::add(v[1], v[0]))
}
const HALF: u32 = 0x0101_6248;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;

fn rotate_down(v: Lanes) -> Lanes {
    [v[1], v[2], v[0], v[3]]
}
fn rotate_up(v: Lanes) -> Lanes {
    [v[2], v[0], v[1], v[3]]
}
// Typed from 00ddcf60
pub fn both_points_on_a_vertex_needs_each_to_match_one(
    e: &mut Engine,
    result: Ptr,
    p: Ptr,
    q: Ptr,
    triangle: Ptr,
) -> Ptr {
    let tolerance = e.global::<f32>(VERTEX_TOLERANCE);
    let on_vertex = |e: &Engine, point: Ptr| {
        let point = load(e, point.addr());
        [0x20, 0x30, 0x40]
            .into_iter()
            .any(|offset| close3(load(e, triangle.addr() + offset), point, tolerance))
    };
    let both = on_vertex(e, p) && on_vertex(e, q);
    e.mem.set_u8(result.addr(), u8::from(both));
    result
}

// Typed from 00ddd940
pub fn the_prism_has_the_triangle_planes_and_three_side_planes(
    e: &mut Engine,
    out: Ptr,
    triangle: Ptr,
    margin: f32,
) -> Ptr {
    let t = triangle.addr();
    let (v0_at, v1_at, v2_at) = (t + 0x20, t + 0x30, t + 0x40);
    let o = out.addr();
    e.with_stack(0x10, |e, normal_buffer| {
        e.call(TRIANGLE_NORMAL, &args![v0_at, v1_at, v2_at, normal_buffer]);
        let margin = -x87_quiet(margin);
        let (v0, v1, v2) = (load(e, v0_at), load(e, v1_at), load(e, v2_at));
        let n = load(e, normal_buffer.addr());
        let edge1 = sub(v1, v0);
        let edge0 = sub(v0, v2);
        let edge2 = sub(v2, v1);
        store(e, o, n);
        let distance = dot3(v0, n);
        e.mem.set_f32(
            o + 0xc,
            crate::native::to_float((margin as f64) - (x87_quiet(distance) as f64)),
        );
        let mask = load(e, NORMAL_SIGN_MASK);
        let flipped: Lanes =
            std::array::from_fn(|lane| f32::from_bits(n[lane].to_bits() ^ mask[lane].to_bits()));
        store(e, o + 0x10, flipped);
        let flipped_distance = dot3(flipped, v0);
        e.mem.set_f32(
            o + 0x1c,
            crate::native::to_float((margin as f64) - (x87_quiet(flipped_distance) as f64)),
        );
        let sides = [(edge1, v0, 0x20u32), (edge2, v1, 0x30), (edge0, v2, 0x40)];
        for (edge, vertex, offset) in sides {
            let side = cross(edge, n);
            let scale = normalizing_scale(e, sum3(mul(side, side)));
            let scaled = mul(splat(scale), side);
            store(e, o + offset, scaled);
            let side_distance = dot3(scaled, vertex);
            e.mem.set_f32(
                o + offset + 0xc,
                crate::native::to_float((margin as f64) - (x87_quiet(side_distance) as f64)),
            );
        }
    });
    out
}
