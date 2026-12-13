use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CACHE: u32 = 0x0c;
const CLOSEST_POINTS_LABEL: u32 = 0x010c_eed4;
const FRAME_SIZE: u32 = 0x1c0;
fn report_closest_points(
    e: &mut Engine,
    frame: u32,
    cache: u32,
    bodies: (u32, u32),
    input: u32,
    collector: u32,
    count: i32,
) {
    let multi = e.mem.u32(bodies.0);
    let triangle = e.mem.u32(bodies.1);

    let record = frame + FRAME_RECORD;
    e.mem.set_u32(record + RECORD_BODY_A, bodies.0);
    e.mem.set_u32(record + RECORD_BODY_B, bodies.1);
    for index in 0..count.max(0) as u32 {
        let sum = x87_sum(
            e.mem.f32(triangle + TRIANGLE_RADIUS),
            e.mem.f32(multi + SPHERE_RADIUS + 16 * index),
        );
        let distance = closest_point(e, frame, index, cache);
        let threshold = x87_sum(e.mem.f32(input + 8), sum);
        if distance < threshold {
            let scale = x87_difference(e.mem.f32(triangle + TRIANGLE_RADIUS), distance);
            write_record(
                e,
                frame,
                index,
                record,
                scale,
                x87_difference(distance, sum),
            );
            e.vcall(collector, COLLECTOR_SLOT, &args![record]);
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
const FRAME_RECORD: u32 = 0x160;
const FRAME_SPHERES: u32 = 0x30;
const FRAME_VERTICES: u32 = 0x00;
const RECORD_BODY_A: u32 = 0x20;
const RECORD_BODY_B: u32 = 0x24;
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
fn write_record(
    e: &mut Engine,
    frame: u32,
    index: u32,
    record: u32,
    scale: f32,
    distance_minus_radii: f32,
) {
    let direction = load_vec(e, frame + FRAME_RESULT);
    let centre = load_vec(e, frame + FRAME_SPHERES + 16 * index);
    store_vec(
        e,
        record,
        std::array::from_fn(|lane| scale * direction[lane] + centre[lane]),
    );
    store_vec(e, record + RECORD_NORMAL, direction);
    e.mem
        .set_f32(record + RECORD_DISTANCE, distance_minus_radii);
}
fn x87_difference(a: f32, b: f32) -> f32 {
    crate::native::to_float(rounded(f64::from(a) - f64::from(b)))
}
fn x87_sum(a: f32, b: f32) -> f32 {
    crate::native::to_float(rounded(f64::from(a) + f64::from(b)))
}
const CLOSEST_POINT_TRIANGLE: u32 = 0x00cd_7850;
const FRAME_RESULT: u32 = 0x130;
type Matrix = [Vec4; 4];
const RECORD_DISTANCE: u32 = 0x1c;
const RECORD_NORMAL: u32 = 0x10;
const RESULT_DISTANCE: u32 = 0x10;
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const PROFILE_END: u32 = 0x010c_41f8;
const FRAME_CACHE: u32 = 0x190;
fn with_flipped_record(
    e: &mut Engine,
    vtable: u32,
    closest: bool,
    collector: u32,
    f: impl FnOnce(&mut Engine, u32),
) {
    e.with_stack(0xc, |e, record| {
        let record = record.addr();
        e.mem.set_u32(record + 8, collector);
        if closest {
            let max = x87_quiet_bits(e.mem.u32(MAX_FLOAT));
            e.mem.set_u32(record + 4, max);
        } else {
            e.mem.set_u8(record + 4, 0);
        }
        e.mem.set_u32(record, vtable);
        f(e, record)
    })
}
const MAX_FLOAT: u32 = 0x0104_da48;
const FLIPPED_PENETRATIONS_VTABLE: u32 = 0x010c_e81c;
const FLIPPED_CLOSEST_VTABLE: u32 = 0x010c_e7fc;
fn flip_contacts(e: &mut Engine, result: u32, first_point: u32, saved: f32) {
    let mut point = first_point;
    while point < e.mem.u32(result) {
        let normal = load_vec(e, point + 0x10);
        let position = load_vec(e, point);
        let scale = normal[3];
        store_vec(
            e,
            point,
            std::array::from_fn(|lane| scale * normal[lane] + position[lane]),
        );
        for lane in 0..4 {
            let bits = e.mem.u32(point + 0x10 + 4 * lane);
            let mask = e.mem.u32(SIGN_MASK + 4 * lane);
            e.mem.set_u32(point + 0x10 + 4 * lane, bits ^ mask);
        }
        point += 0x30;
    }
    if e.mem.f32(result + 0x3030) != saved {
        for lane in 0..4 {
            let bits = e.mem.u32(result + 0x3020 + 4 * lane);
            let mask = e.mem.u32(SIGN_MASK + 4 * lane);
            e.mem.set_u32(result + 0x3020 + 4 * lane, bits ^ mask);
        }
        let third = e.mem.u8(result + 0x304a);
        let rotated = (third >> 4) | ((third & 0xf) << 4);
        let second = e.mem.u8(result + 0x3049);
        e.mem.set_u8(result + 0x304a, rotated);
        let first = e.mem.u8(result + 0x3048);
        e.mem.set_u8(result + 0x3049, first);
        e.mem.set_u8(result + 0x3048, second);
        let head = e.mem.u16(result + 0x3040);
        let other = u32::from(second)
            .wrapping_add(u32::from(first))
            .wrapping_sub(1);
        let other_at = (result + 0x3040).wrapping_add(other.wrapping_mul(2));
        let moved = e.mem.u16(other_at);
        e.mem.set_u16(result + 0x3040, moved);
        e.mem.set_u16(other_at, head);
        if e.mem.u8(result + 0x3048) & e.mem.u8(result + 0x3049) == 2 {
            let low = e.mem.u16(result + 0x3042);
            let high = e.mem.u16(result + 0x3044);
            e.mem.set_u16(result + 0x3042, high);
            e.mem.set_u16(result + 0x3044, low);
        }
    }
}
const SIGN_MASK: u32 = 0x010c_4c00;
// Typed from 00d38390
pub fn hkp_multi_sphere_triangle_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    profile_record(e, CLOSEST_POINTS_LABEL);
    let cache = this.addr() + CACHE;
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let count = transform_into(e, frame, body_a, body_b);
        report_closest_points(e, frame, cache, (body_a, body_b), input, collector, count);
    });
    profile_record(e, PROFILE_END);
}

// Typed from 00d386c0
pub fn static_get_closest_points_does_the_same_with_its_own_cache(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    profile_record(e, CLOSEST_POINTS_LABEL);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let count = transform_into(e, frame, body_a, body_b);
        let triangle = e.mem.u32(body_b);
        let cache = frame + FRAME_CACHE;
        typed_call!(FAMILY,0x00cd_7160, crate::havok::contact_ops::support_90_right_angle_triangle_factors::right_angle_triangle_factors(e, Ptr::new(triangle + TRIANGLE_VERTICES), Ptr::new(cache)));
        report_closest_points(e, frame, cache, (body_a, body_b), input, collector, count);
    });
    profile_record(e, PROFILE_END);
}

// Typed from 00d38a80
pub fn hkp_symmetric_agent_linear_cast_multi_sphere_triangle_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    with_flipped_record(
        e,
        FLIPPED_PENETRATIONS_VTABLE,
        false,
        collector,
        |e, record| {
            typed_call!(FAMILY,0x00d3_7ed0, crate::havok::scene_ops::hkpmultispheretriangleagent::hkp_multi_sphere_triangle_agent_get_penetrations(e, this, body_b, body_a, input, record));
        },
    );
}

// Typed from 00d38ac0
pub fn flipped_get_penetrations_swap_the_bodies_and_wrap_the_collector(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    with_flipped_record(
        e,
        FLIPPED_PENETRATIONS_VTABLE,
        false,
        collector,
        |e, record| {
            typed_call!(FAMILY,0x00d3_8130, crate::havok::scene_ops::hkpmultispheretriangleagent::static_get_penetrations_builds_its_own_cache(e, body_b, body_a, input, record));
        },
    );
}

// Typed from 00d38e90
pub fn hkp_symmetric_agent_linear_cast_multi_sphere_triangle_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    with_flipped_record(e, FLIPPED_CLOSEST_VTABLE, true, collector, |e, record| {
        typed_call!(FAMILY,0x00d3_8390, crate::havok::traversal_ops::hkpmultispheretriangleagent::hkp_multi_sphere_triangle_agent_get_closest_points(e, this, body_b, body_a, input, record));
    });
}

// Typed from 00d38ed0
pub fn flipped_get_closest_points_wrap_the_collector_with_the_maximum_float(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    with_flipped_record(e, FLIPPED_CLOSEST_VTABLE, true, collector, |e, record| {
        typed_call!(FAMILY,0x00d3_86c0, crate::havok::traversal_ops::hkpmultispheretriangleagent::static_get_closest_points_does_the_same_with_its_own_cache(e, body_b, body_a, input, record));
    });
}

// Typed from 00d38f10
pub fn hkp_symmetric_agent_linear_cast_multi_sphere_triangle_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    result: u32,
) {
    let saved = e.mem.f32(result + 0x3030);
    let first_point = e.mem.u32(result);
    e.call(0x00d3_8b00, &args![this, body_b, body_a, input, result]);
    flip_contacts(e, result, first_point, saved);
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
