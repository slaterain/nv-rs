use engine_core::prelude::*;
const FRAME_SIZE: u32 = 0xd0;
fn touch(
    e: &mut Engine,
    frame: u32,
    bodies: (u32, u32),
    input: u32,
    cache: u32,
    feature: u32,
) -> Option<Touch> {
    let (body_a, body_b) = bodies;
    store_world_vertices(e, frame + VERTICES, body_b);
    let centre_at = e.mem.u32(body_a + 8) + 0x30;
    let answer = e
        .call(
            CLOSEST_POINT_TRIANGLE,
            &args![centre_at, frame + VERTICES, cache, frame + RESULT, feature],
        )
        .u32();
    let sum = radius_sum(e, body_a, body_b);
    let distance = x87_quiet(e.mem.f32(frame + RESULT + 0x10));
    let tolerance = x87_quiet(e.mem.f32(input + 8));
    let reach = crate::native::to_float(f64::from(tolerance) + f64::from(sum));
    if reach > distance {
        let inside = crate::native::to_float(f64::from(radius(e, body_b)) - f64::from(distance));
        let mut normal = load_vec(e, frame + RESULT);
        let position = add_lanes(mul([inside; 4], normal), load_vec(e, centre_at));
        normal[3] = crate::native::to_float(f64::from(distance) - f64::from(sum));
        Some(Touch {
            position,
            normal,
            answer,
        })
    } else {
        None
    }
}
const CLOSEST_POINT_TRIANGLE: u32 = 0x00cd_7850;
const RESULT: u32 = 0x10;
struct Touch {
    position: Vec4,
    normal: Vec4,
    answer: u32,
}
const VERTICES: u32 = 0x50;
fn radius(e: &Engine, body: u32) -> f32 {
    x87_quiet(e.mem.f32(e.mem.u32(body) + 0x10))
}
fn radius_sum(e: &Engine, body_a: u32, body_b: u32) -> f32 {
    crate::native::to_float(f64::from(radius(e, body_a)) + f64::from(radius(e, body_b)))
}
fn store_world_vertices(e: &mut Engine, at: u32, body_b: u32) {
    let shape = e.mem.u32(body_b);
    let rows = load_matrix(e, e.mem.u32(body_b + 8));
    for n in 0..3 {
        let vertex = transform_point(&rows, load_vec(e, shape + 0x20 + 0x10 * n));
        store_vec(e, at + 0x10 * n, vertex);
    }
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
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
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
// Typed from 00d3d520
pub fn find_triangle_contact(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cache: Ptr,
    out: Ptr,
) -> u32 {
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let bodies = (body_a.addr(), body_b.addr());
        match touch(e, frame, bodies, input.addr(), cache.addr(), 0) {
            Some(found) => {
                store_vec(e, out.addr() + 0x10, found.normal);
                store_vec(e, out.addr(), found.position);
                1 + u32::from(found.answer != 0)
            }
            None => 0,
        }
    })
}
