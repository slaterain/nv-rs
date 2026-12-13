use super::{load_vec, store_vec};
use engine_core::prelude::*;
const IDS: u32 = 0x1c;
const IDS_COUNT: u32 = 8;
const MANAGER: u32 = 0x08;
const MANAGER_REMOVE_POINT: u32 = 0x14;
const NO_ID: u16 = 0xffff;
const CACHE: u32 = 0x0c;
const FRAME_SIZE: u32 = 0x1c0;
fn find_penetration(
    e: &mut Engine,
    frame: u32,
    cache: u32,
    bodies: (u32, u32),
    collector: u32,
    count: i32,
) {
    let multi = e.mem.u32(bodies.0);
    let triangle = e.mem.u32(bodies.1);
    for index in 0..count.max(0) as u32 {
        let sum = x87_sum(
            e.mem.f32(triangle + TRIANGLE_RADIUS),
            e.mem.f32(multi + SPHERE_RADIUS + 16 * index),
        );
        let distance = closest_point(e, frame, index, cache);
        if distance < sum {
            e.vcall(collector, COLLECTOR_SLOT, &args![bodies.0, bodies.1]);
            return;
        }
    }
}
fn transform_into(e: &mut Engine, frame: u32, body_a: u32, body_b: u32) -> i32 {
    let multi = e.mem.u32(body_a);
    let triangle = e.mem.u32(body_b);
    let transform_b = e.mem.u32(body_b + 8);
    let matrix = load_matrix(e, transform_b);
    for vertex in (0..3).rev() {
        let at = triangle + TRIANGLE_VERTICES + 16 * vertex;
        let v = load_vec(e, at);
        store_vec(
            e,
            frame + FRAME_VERTICES + 16 * vertex,
            transform_point(&matrix, v),
        );
    }
    let transform_a = e.mem.u32(body_a + 8);
    let matrix = load_matrix(e, transform_a);
    let count = e.mem.i32(multi + SPHERE_COUNT);
    let mut index = count - 1;
    loop {
        let offset = (index as u32).wrapping_mul(16);
        let v = load_vec(e, (multi + SPHERES).wrapping_add(offset));
        let centre = transform_point(&matrix, v);
        store_vec(e, (frame + FRAME_SPHERES).wrapping_add(offset), centre);
        index -= 1;
        if index < 0 {
            break;
        }
    }
    count
}
const COLLECTOR_SLOT: u32 = 0x04;
const FRAME_SPHERES: u32 = 0x30;
const FRAME_VERTICES: u32 = 0x00;
const SPHERES: u32 = 0x20;
const SPHERE_COUNT: u32 = 0x10;
const SPHERE_RADIUS: u32 = 0x2c;
const TRIANGLE_RADIUS: u32 = 0x10;
const TRIANGLE_VERTICES: u32 = 0x20;
fn closest_point(e: &mut Engine, frame: u32, index: u32, cache: u32) -> f32 {
    let result = frame + FRAME_RESULT;
    e.call(
        CLOSEST_POINT_TRIANGLE,
        &args![
            frame + FRAME_SPHERES + 16 * index,
            frame + FRAME_VERTICES,
            cache,
            result,
            0u32
        ],
    );
    e.mem.f32(result + RESULT_DISTANCE)
}
fn load_matrix(e: &Engine, at: u32) -> Matrix {
    std::array::from_fn(|column| {
        load_vec(
            e,
            at + 16 * u32::try_from(column).expect("index fits in a game word"),
        )
    })
}
fn transform_point(matrix: &Matrix, v: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        (v[0] * matrix[0][lane] + v[1] * matrix[1][lane])
            + (v[2] * matrix[2][lane] + matrix[3][lane])
    })
}
fn x87_sum(a: f32, b: f32) -> f32 {
    crate::native::to_float(rounded(f64::from(a) + f64::from(b)))
}
const CLOSEST_POINT_TRIANGLE: u32 = 0x00cd_7850;
const FRAME_RESULT: u32 = 0x130;
type Matrix = [Vec4; 4];
const RESULT_DISTANCE: u32 = 0x10;

type Vec4 = [f32; 4];

const BUILD_TRIANGLE_CACHE: u32 = 0x00cd_7160;
const FRAME_CACHE: u32 = 0x190;
// Typed from 00d37e10
pub fn hkp_multi_sphere_triangle_agent_cleanup(e: &mut Engine, this: Ptr, owner: u32) {
    let me = this.addr();
    for slot in 0..IDS_COUNT {
        let id = e.mem.u16(me + IDS + 2 * slot);
        if id != NO_ID {
            let manager = e.mem.u32(me + MANAGER);
            e.vcall(manager, MANAGER_REMOVE_POINT, &args![u32::from(id), owner]);
        }
    }
    if me != 0 {
        e.vcall(me, 0, &args![1u32]);
    }
}

// Typed from 00d37ed0
pub fn hkp_multi_sphere_triangle_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    _input: u32,
    collector: u32,
) {
    let cache = this.addr() + CACHE;
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let count = transform_into(e, frame, body_a, body_b);
        find_penetration(e, frame, cache, (body_a, body_b), collector, count);
    });
}

// Typed from 00d38130
pub fn static_get_penetrations_builds_its_own_cache(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    _input: u32,
    collector: u32,
) {
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let count = transform_into(e, frame, body_a, body_b);
        let triangle = e.mem.u32(body_b);
        let cache = frame + FRAME_CACHE;
        e.call(
            BUILD_TRIANGLE_CACHE,
            &args![triangle + TRIANGLE_VERTICES, cache],
        );
        find_penetration(e, frame, cache, (body_a, body_b), collector, count);
    });
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
