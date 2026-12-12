use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn contact(e: &mut Engine, body_a: u32, body_b: u32, input: u32) -> Option<Contact> {
    let shape_a = e.mem.u32(body_a);
    let centre_at = e.mem.u32(body_a + 8) + 0x30;
    let shape_b = e.mem.u32(body_b);
    let ends = world_ends(e, body_b);
    let closest = e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        store_ends(e, frame, ends);
        typed_call!(
            FAMILY,
            0x00d2_30e0,
            crate::havok::contact_ops::hklinesegmentutil::hk_line_segment_closest_point(
                e,
                Ptr::new(centre_at),
                Ptr::new(frame),
                Ptr::new(frame + 0x10),
                Ptr::new(frame + 0x20)
            )
        );
        load_vec(e, frame + 0x20)
    });
    let radius_a = f64::from(e.mem.f32(shape_a + 0x10));
    let radius_b = e.mem.f32(shape_b + 0x10);
    let radius_sum = crate::native::to_float(radius_a + f64::from(radius_b));
    let centre = load_vec(e, centre_at);
    let difference = zip_with(centre, closest, |centre, closest| centre - closest);
    let reach = crate::native::to_float(f64::from(e.mem.f32(input + 8)) + f64::from(radius_sum));
    let distance_squared = sum3(mul(difference, difference));
    let reach_squared = crate::native::to_float(f64::from(reach) * f64::from(reach));
    if reach_squared <= distance_squared {
        return None;
    }
    let (normal, distance) = if distance_squared > 0.0 {
        let root =
            crate::native::to_float(e.call(X87_SQRT, &args![f64::from(distance_squared)]).f64());
        (difference, root)
    } else {
        (perpendicular(ends), 0.0)
    };
    let scale = inverse_length(e, sum3(mul(normal, normal)));
    let mut normal = mul([scale; 4], normal);
    let gap = crate::native::to_float(f64::from(radius_b) - f64::from(distance));
    let position = add_lanes(mul([gap; 4], normal), centre);
    normal[3] = crate::native::to_float(f64::from(distance) - f64::from(radius_sum));
    Some(Contact { position, normal })
}
struct Contact {
    position: Vec4,
    normal: Vec4,
}
const X87_SQRT: u32 = 0x00ec_6040;
fn perpendicular(ends: [Vec4; 2]) -> Vec4 {
    let direction = zip_with(ends[1], ends[0], |end, start| end - start);
    let magnitude = |lane: usize| x87_quiet(direction[lane]).abs();
    let (x, y, z) = (magnitude(0), magnitude(1), magnitude(2));
    let (other, kept, least) = if x > y { (0, 1, y) } else { (1, 0, x) };
    let smallest = if least > z { kept } else { 2 };
    let mut normal = [0.0f32; 4];
    normal[other] = x87_quiet(direction[smallest]);
    normal[smallest] = f32::from_bits(x87_quiet_bits(direction[other].to_bits()) ^ 0x8000_0000);
    normal
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn store_ends(e: &mut Engine, at: u32, ends: [Vec4; 2]) {
    store_vec(e, at, ends[0]);
    store_vec(e, at + 0x10, ends[1]);
}
fn world_ends(e: &Engine, body: u32) -> [Vec4; 2] {
    let shape = e.mem.u32(body);
    let motion = e.mem.u32(body + 8);
    let rows = load_matrix(e, motion);
    [0x20, 0x30].map(|offset| transform_point(&rows, load_vec(e, shape + offset)))
}
fn load_matrix(e: &Engine, motion: u32) -> [Vec4; 4] {
    [0, 0x10, 0x20, 0x30].map(|offset| load_vec(e, motion + offset))
}
fn transform_point(rows: &[Vec4; 4], point: Vec4) -> Vec4 {
    let by_y = zip_with([point[1]; 4], rows[1], |a, b| a * b);
    let by_x = zip_with([point[0]; 4], rows[0], |a, b| a * b);
    let by_z = zip_with([point[2]; 4], rows[2], |a, b| a * b);
    let moved = zip_with(by_z, rows[3], |a, b| a + b);
    let first = zip_with(by_y, by_x, |a, b| a + b);
    zip_with(first, moved, |a, b| a + b)
}
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
// Typed from 00d3e530
pub fn sphere_capsule_contact(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) -> u32 {
    match contact(e, body_a.addr(), body_b.addr(), input.addr()) {
        Some(found) => {
            store_vec(e, output.addr(), found.position);
            store_vec(e, output.addr() + 0x10, found.normal);
            1
        }
        None => 0,
    }
}
