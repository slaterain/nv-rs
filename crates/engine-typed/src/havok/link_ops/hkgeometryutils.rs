use super::{load_bits, load_vec, shufps, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
const AXIS_REFERENCE: u32 = 0x010c_71a0;
const GEOMETRY_SIZE: u32 = 0x18;
const GEOMETRY_TRIANGLES: u32 = 0xc;
const HALF_DOUBLE: u32 = 0x0101_1588;
const MINUS_ONE_F32: u32 = 0x0101_2054;
const NO_STORAGE: u32 = 0x8000_0000;
const ONE_F32: u32 = 0x0101_2068;
const PARALLEL_LIMIT: u32 = 0x010c_bf70;
const PI_DOUBLE: u32 = 0x0101_ff40;
fn allocator_of_router(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn push_element(e: &mut Engine, array: u32, words: [u32; 4]) {
    let allocator = allocator_of_router(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                0x10u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let at = data.wrapping_add(size.wrapping_mul(0x10));
    for (lane, word) in words.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const HALF_F32: u32 = 0x0101_6248;
const ZERO_F32: u32 = 0x0101_1d78;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn cross_rows(first: Vec4, second: Vec4) -> Vec4 {
    sub_lanes(
        mul_lanes(shufps(first, first, 0xd2), shufps(second, second, 0xc9)),
        mul_lanes(shufps(first, first, 0xc9), shufps(second, second, 0xd2)),
    )
}
fn mul_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn sub_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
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
const THREE_F32: u32 = 0x0101_7718;

fn rotate_vector(e: &Engine, q: Vec4, vector: Vec4) -> Vec4 {
    let bias = load_vec(e, ROTATION_BIAS);
    let dot = sum3(mul_lanes(q, vector));
    let w = [q[3]; 4];
    let turned = mul_lanes(cross_rows(vector, q), w);
    let scaled = mul_lanes(add_lanes(mul_lanes(w, w), bias), vector);
    let along = mul_lanes([dot; 4], q);
    let sum = add_lanes(turned, add_lanes(scaled, along));
    add_lanes(sum, sum)
}
const ROTATION_BIAS: u32 = 0x010c_71e0;

// Typed from 00da16d0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_geometry_utils_create_capsule_geometry(
    e: &mut Engine,
    a: u32,
    b: u32,
    radius: f32,
    rings: i32,
    sides: i32,
    transform: u32,
    out: u32,
) {
    e.with_stack(0x1b0, |e, block| {
        let frame = (block.addr() + 0xf) & !0xf;
        let points = frame + 0x1c;
        e.mem.set_u32(points, 0);
        e.mem.set_u32(points + 4, 0);
        e.mem.set_u32(points + 8, NO_STORAGE);
        let zero: f32 = e.global(ZERO_F32);
        let bottom_point = load_vec(e, a);
        let top_point = load_vec(e, b);
        let direction = zip_with(top_point, bottom_point, |x, y| x - y);
        let squared = mul_lanes(direction, direction);
        let length = sum3(squared).sqrt();
        let half_sides = sides >> 1;
        // The frame: the three axes, then the centre.
        let identity: [Vec4; 3] = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ];
        let [mut first, mut second, mut third] = identity;
        if x87_quiet(length) > 0.0 {
            let inverse = inverse_length(e, sum3(squared));
            let unit = direction.map(|v| inverse * v);
            let reference = load_vec(e, AXIS_REFERENCE);
            let cosine = sum3(mul_lanes(reference, unit));
            let limit: f64 = e.global(PARALLEL_LIMIT);
            if f64::from(x87_quiet(cosine).abs()) < limit {
                let across = cross_rows(reference, unit);
                let across_inverse = inverse_length(e, sum3(mul_lanes(across, across)));
                second = across.map(|v| across_inverse * v);
                first = cross_rows(unit, second);
                third = unit;
            }
        }
        let half: f32 = e.global(HALF_F32);
        let centre = mul_lanes([half; 4], add_lanes(top_point, bottom_point));
        for (index, axis) in [first, second, third, centre].into_iter().enumerate() {
            store_vec(
                e,
                frame + 0xb0 + 0x10 * u32::try_from(index).expect("index fits in a game word"),
                axis,
            );
        }
        // The x87 scalars: half the length as a double, and its float roundings.
        let length_double = f64::from(x87_quiet(length));
        let half_double: f64 = e.global(HALF_DOUBLE);
        let negative_half_length = crate::native::to_float((-length_double) * half_double);
        let half_length_double = length_double * half_double;
        let half_length = crate::native::to_float(half_length_double);
        let bottom_centre = [zero, zero, negative_half_length, zero];
        let top_centre = [zero, zero, half_length, zero];
        let axis_length = zip_with(top_centre, bottom_centre, |x, y| x - y);
        let one: f32 = e.global(ONE_F32);
        let x_axis = [one, zero, zero, zero];
        let z_axis_at = frame + 0x80;
        store_vec(e, z_axis_at, [zero, zero, one, zero]);
        let y_axis_at = frame + 0xf0;
        let minus_one: f32 = e.global(MINUS_ONE_F32);
        store_vec(e, y_axis_at, [zero, minus_one, zero, zero]);
        // Room for every point.
        let wanted = rings
            .wrapping_add(half_sides.wrapping_mul(2))
            .wrapping_sub(1)
            .wrapping_mul(sides)
            .wrapping_add(2);
        let allocator = allocator_of_router(e);
        if ((e.mem.u32(points + 8) & 0x3fff_ffff) as i32) < wanted {
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(points),
                    wanted,
                    0x10u32 as i32
                )
            );
        }
        let radius_float = x87_quiet(radius);
        let pi: f64 = e.global(PI_DOUBLE);
        let sides_float = sides as f32;
        let half_float = half_sides as f32;
        let scratch_at = frame + 0x30;
        let transform_at = frame + 0xb0;
        // One point: through the frame in place, then appended.
        let emit = |e: &mut Engine, local: Vec4| {
            store_vec(e, scratch_at, local);
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(scratch_at),
                    Ptr::new(transform_at),
                    Ptr::new(scratch_at)
                )
            );
            let words = load_bits(e, scratch_at);
            push_element(e, points, words);
        };
        // The quaternion about `axis_at` by an angle, rounded to float as the exe passes it.
        let turn = |e: &mut Engine, result_at: u32, axis_at: u32, angle: f64| -> Vec4 {
            typed_call!(
                FAMILY,
                0x00cb_2450,
                crate::havok::world::set_axis_angle(
                    e,
                    Ptr::new(result_at),
                    Ptr::new(axis_at),
                    crate::native::to_float(angle)
                )
            );
            load_vec(e, result_at)
        };
        // The angle of side `j`: `2 pi j / sides`.
        let side_angle = |j: i32| {
            let turn = (f64::from(j) / f64::from(sides_float)) * pi;
            turn + turn
        };
        // The top pole.
        let apex = f64::from(radius_float) + half_length_double;
        emit(e, [zero, zero, crate::native::to_float(apex), zero]);
        // The top hemisphere, from the ring nearest the pole down to the equator.
        let mut ring = half_sides.wrapping_sub(1);
        while ring >= 0 {
            let angle = ((f64::from(ring) / f64::from(half_float)) * pi) * half_double;
            let q = turn(e, frame + 0x150, y_axis_at, angle);
            let ring_vector = rotate_vector(e, q, x_axis);
            if sides > 0 {
                for side in 0..sides {
                    let q = turn(e, frame + 0x140, z_axis_at, side_angle(side));
                    let rotated = rotate_vector(e, q, ring_vector);
                    let local = add_lanes(rotated.map(|v| radius_float * v), top_centre);
                    emit(e, local);
                }
            }
            ring -= 1;
        }
        // The cylinder's inner rings.
        let mut step = rings.wrapping_sub(1);
        while step > 0 {
            if sides > 0 {
                let fraction = crate::native::to_float(f64::from(step) / f64::from(rings));
                for side in 0..sides {
                    let q = turn(e, frame + 0xa0, z_axis_at, side_angle(side));
                    let rotated = rotate_vector(e, q, x_axis);
                    let base = add_lanes(axis_length.map(|v| fraction * v), bottom_centre);
                    let local = add_lanes(base, rotated.map(|v| radius_float * v));
                    emit(e, local);
                }
            }
            step -= 1;
        }
        // The bottom hemisphere, from the equator down.
        let mut ring = 0;
        while ring < half_sides {
            let angle = ((-f64::from(ring) / f64::from(half_float)) * pi) * half_double;
            let q = turn(e, frame + 0x90, y_axis_at, angle);
            let ring_vector = rotate_vector(e, q, x_axis);
            if sides > 0 {
                for side in 0..sides {
                    let q = turn(e, frame + 0xa0, z_axis_at, side_angle(side));
                    let rotated = rotate_vector(e, q, ring_vector);
                    let local = add_lanes(rotated.map(|v| radius_float * v), bottom_centre);
                    emit(e, local);
                }
            }
            ring += 1;
        }
        // The bottom pole.
        emit(e, [zero, zero, crate::native::to_float(-apex), zero]);
        // The geometry.
        let allocator = allocator_of_router(e);
        let geometry = e.vcall(allocator, 4, &args![GEOMETRY_SIZE]).u32();
        if geometry != 0 {
            for (offset, word) in [
                (0u32, 0u32),
                (4, 0),
                (8, NO_STORAGE),
                (0xc, 0),
                (0x10, 0),
                (0x14, NO_STORAGE),
            ] {
                e.mem.set_u32(geometry + offset, word);
            }
        }
        let allocator = allocator_of_router(e);
        let count = e.mem.u32(points + 4) as i32;
        let capacity_word = e.mem.u32(geometry + 8);
        if ((capacity_word & 0x3fff_ffff) as i32) < count {
            if (capacity_word as i32) >= 0 {
                let old = e.mem.u32(geometry);
                e.vcall(
                    allocator,
                    0x10,
                    &args![old, (capacity_word & 0x3fff_ffff) << 4],
                );
            }
            let bytes_at = frame + 0x10;
            e.mem.set_u32(bytes_at, (count as u32) << 4);
            let block = e.vcall(allocator, 0xc, &args![bytes_at]).u32();
            e.mem.set_u32(geometry, block);
            let granted = e.mem.u32(bytes_at) as i32;
            let rounded = granted.wrapping_add((granted >> 31) & 0xf);
            e.mem.set_u32(geometry + 8, (rounded >> 4) as u32);
        }
        let vertices = e.mem.u32(geometry);
        e.mem.set_u32(geometry + 4, count as u32);
        let source = e.mem.u32(points);
        for index in 0..count.max(0) as u32 {
            copy_vec(e, source + 0x10 * index, vertices + 0x10 * index);
        }
        let stored = e.mem.u32(geometry + 4) as i32;
        for index in 0..stored.max(0) as u32 {
            let vertex = e.mem.u32(geometry) + 0x10 * index;
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(vertex),
                    Ptr::new(transform),
                    Ptr::new(vertex)
                )
            );
        }
        // The triangles.
        let triangles = geometry + GEOMETRY_TRIANGLES;
        let triangle = |e: &mut Engine, x: i32, y: i32, z: i32| {
            push_element(e, triangles, [x as u32, y as u32, z as u32, u32::MAX]);
        };
        if sides > 0 {
            for j in 1..=sides {
                triangle(e, 0, j, j % sides + 1);
            }
        }
        let mut base = 1i32;
        let strip_rows = rings
            .wrapping_add(half_sides.wrapping_mul(2))
            .wrapping_sub(2);
        let mut rows_left = strip_rows;
        while rows_left > 0 {
            if sides > 0 {
                for j in 1..=sides {
                    let low = base + j - 1;
                    let next = base + j % sides;
                    let upper_next = next + sides;
                    triangle(e, low, low + sides, upper_next);
                    triangle(e, next, low, upper_next);
                }
            }
            base = base.wrapping_add(sides);
            rows_left -= 1;
        }
        if sides > 0 {
            for j in 1..=sides {
                let low = j + base - 1;
                triangle(e, base + j % sides, low, base + sides);
            }
        }
        e.mem.set_u32(out, geometry);
        // The temporary points go back (their storage is owned unless the flag bit is set).
        let allocator = allocator_of_router(e);
        let capacity_word = e.mem.u32(points + 8);
        e.mem.set_u32(points + 4, 0);
        if (capacity_word as i32) >= 0 {
            let data = e.mem.u32(points);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity_word & 0x3fff_ffff) << 4],
            );
        }
    });
}
