use crate::havok::FAMILY;
use engine_core::typed_call;
// Search orientations and recognize box-shaped point clouds.
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
fn float_to_x87(x: f32) -> f64 {
    engine_core::x87::x87_load32(x.to_bits())
}
fn x87_to_float(x: f64) -> f32 {
    f32::from_bits(engine_core::x87::x87_store32(x))
}
fn compare_flags(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0
    } else if a < b {
        0x01
    } else {
        0x40
    }
}
fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() % 2 == 0
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("bounded index"),
            lane.to_bits(),
        );
    }
}
fn load_bits(e: &Engine, at: u32) -> [u32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.u32(at + 4 * i))
}
fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn rotate_c9(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn rotate_d2(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}
fn refined_inverse_length(squared: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(squared);
    let step = three - (squared * estimate) * estimate;
    let value = (half * estimate) * step;
    if squared == zero {
        0.0
    } else {
        value
    }
}
fn release_box_buffers(e: &mut Engine, array: u32, block: u32, block_flags: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let flags = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (flags & 0x3fff_ffff) << 4;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    if (block_flags as i32) >= 0 {
        let bytes = (block_flags & 0x3fff_ffff) << 4;
        e.vcall(allocator, 0x10, &args![block, bytes]);
    }
}
fn release_obb_buffers(e: &mut Engine, s: u32) {
    let array = s + 0xc;
    let geometry = s + 0x24;
    let saved = e.mem.u32(s + 0x18);
    if saved == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, saved);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let flags = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (flags & 0x3fff_ffff) << 4;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array + 8, 0x8000_0000);
    e.mem.set_u32(array, 0);
    e.call(GEOMETRY_DESTRUCTOR, &args![geometry]);
}
fn copy_vec4(e: &mut Engine, from: u32, to: u32) {
    let v = load_vec4(e, from);
    store_vec4(e, to, v);
}
// Typed from 00d5b640
#[allow(clippy::too_many_arguments)]
pub fn search_step(
    e: &mut Engine,
    rows: u32,
    stride: u32,
    vertices: u32,
    count: u32,
    step: f32,
    delta: u32,
    iterations: i32,
) -> f32 {
    e.with_stack(0x30, |e, work| {
        let w = work.addr();
        let move_to = |e: &mut Engine, t: f32| {
            typed_call!(FAMILY,0x00d5_b440, crate::havok::dispatch_ops::hkgeometryutility::the_moved_rows_are_made_orthonormal_again(e, w, rows, delta, t));
        };
        let value_at = |e: &mut Engine| -> f32 {
            x87_quiet(
                typed_call!(FAMILY,0x00d5_b0c0, crate::havok::extent_ops::hkgeometryutility::oriented_half_volume(e, w, stride, vertices, count)),
            )
        };
        let failed = |e: &Engine| x87_quiet(e.mem.f32(MINUS_ONE_FLOAT));
        let load = float_to_x87;
        let step = x87_quiet(step);
        // The locals of the exe's frame: the best value (`+0x14`), the low and high steps
        // (`+0x10`, `+0x18`), the value at the high step (`+0x1c`), the start value (`+0x20`)
        // and the left end of the bracket (`+0x24`).
        let mut best;
        let mut low;
        let mut high;
        let mut high_value;
        let mut left = 0.0f32;
        let start = x87_quiet(
            typed_call!(FAMILY,0x00d5_b0c0, crate::havok::extent_ops::hkgeometryutility::oriented_half_volume(e, rows, stride, vertices, count)),
        );
        move_to(e, step);
        let stepped = value_at(e);
        let start_above = compare_flags(load(start), load(stepped)) & 0x41 == 0;
        if start_above {
            low = step;
            high = step;
            best = stepped;
            high_value = 0.0f32;
            if iterations > 0 {
                let mut counter = 0i32;
                loop {
                    high=x87_to_float(load(high)*e.mem.f64(GROWTH_AS_DOUBLE));
                    move_to(e, high);
                    high_value = value_at(e);
                    if compare_flags(load(high_value), load(best)) & 0x41 == 0 {
                        break;
                    }
                    best = x87_quiet(high_value);
                    low = x87_quiet(high);
                    if counter == iterations.wrapping_sub(1) {
                        return x87_quiet(high);
                    }
                    counter += 1;
                    if counter >= iterations {
                        break;
                    }
                }
            }
        } else {
            high = step;
            low = step;
            high_value = stepped;
            best = 0.0f32;
            if iterations > 0 {
                let mut counter = 0i32;
                loop {
                    low=x87_to_float((load(low)+e.mem.f64(ZERO_AS_DOUBLE))*e.mem.f64(HALF_AS_DOUBLE));
                    move_to(e, low);
                    best = value_at(e);
                    if compare_flags(load(start), load(best)) & 0x41 == 0
                        && compare_flags(load(stepped), load(best)) & 0x41 == 0
                    {
                        break;
                    }
                    if counter == iterations.wrapping_sub(1) {
                        return failed(e);
                    }
                    counter += 1;
                    if counter >= iterations {
                        break;
                    }
                }
            }
        }
        // The common checks (each fails with -1.0 when the first value is below the second).
        let zero = e.mem.f64(ZERO_AS_DOUBLE);
        let ordered = test_parity_even(compare_flags(load(low), zero), 5)
            && test_parity_even(compare_flags(load(high), load(low)), 5)
            && test_parity_even(compare_flags(load(start), load(best)), 5)
            && test_parity_even(compare_flags(load(high_value), load(best)), 5);
        if !ordered {
            return failed(e);
        }
        let root=x87_to_float(e.call(X87_SQRT,&args![e.mem.f64(FIVE_AS_DOUBLE)]).f64());
let ratio=x87_to_float((e.mem.f64(THREE_AS_DOUBLE)-load(root))*e.mem.f64(HALF_AS_DOUBLE));
        if iterations <= 0 {
            return x87_quiet(low);
        }
        let mut remaining = iterations;
        loop {
            let lower_gap=x87_to_float(load(low)-load(left));
let upper_gap=x87_to_float(load(high)-load(low));
if test_parity_even(compare_flags(load(upper_gap),load(lower_gap)),5){
let t=x87_to_float(load(low)+load(ratio)*load(upper_gap));
                move_to(e, t);
                let value = value_at(e);
                if compare_flags(load(best), load(value)) & 0x41 != 0 {
                    high = x87_quiet(t);
                } else {
                    left = x87_quiet(low);
                    low = x87_quiet(t);
                    best = x87_quiet(value);
                }
            } else {
                let t=x87_to_float(load(low)-load(ratio)*load(lower_gap));
                move_to(e, t);
                let value = value_at(e);
                if compare_flags(load(best), load(value)) & 0x41 != 0 {
                    left = x87_quiet(t);
                } else {
                    high = x87_quiet(low);
                    low = x87_quiet(t);
                    best = x87_quiet(value);
                }
            }
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
        x87_quiet(low)
    })
}
// Typed from 00d5c6d0
pub fn is_box(
    e: &mut Engine,
    list: u32,
    half_extents: u32,
    transform: u32,
    tolerance: f32,
) -> bool {
    e.with_stack(0xe0, |e, frame| {
        let base = frame.addr();
        let array = base;
        let size_variable = base + 0x10;
        let strided = base + 0x20;
        let sphere_at = base + 0x30;
        let rows = base + 0x40;
        let output = base + 0x70;
        let local_transform = base + 0x80;
        let bounds_at = base + 0xc0;
        let data = e.mem.u32(list);
        let count = e.mem.i32(list + 4);
        e.mem.set_u32(strided, data);
        e.mem.set_i32(strided + 4, count);
        e.mem.set_u32(strided + 8, 0x10);
        let epsilon = x87_quiet(e.mem.f32(SPHERE_EPSILON));
        typed_call!(FAMILY,0x00d5_c060, crate::havok::scene_ops::hkgeometryutility::hk_geometry_utility_create_min_bounding_sphere(e, sphere_at, strided, epsilon));
        let sphere = load_vec4(e, sphere_at);
        typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.mem.set_u32(size_variable, 0x80);
        let block = e.vcall(allocator, 0xc, &args![size_variable]).u32();
        let granted = e.mem.i32(size_variable);
        let adjusted = granted.wrapping_add(((granted >> 31) as u32 & 0xf) as i32);
        let units = adjusted >> 4;
        let block_flags = if units == 0 {
            0x8000_0000
        } else {
            units as u32
        };
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        if count > 0 {
            let mut offset = 0u32;
            for _ in 0..count {
                let point = e.mem.u32(list).wrapping_add(offset);
                let v = load_vec4(e, point);
                let d = sub4(v, sphere);
                let distance = sum3(mul4(d, d)).sqrt();
                let magnitude=x87_to_float(float_to_x87(distance)-float_to_x87(sphere[3])).abs();
let flags=compare_flags(float_to_x87(tolerance),float_to_x87(magnitude));
                if flags & 0x41 == 0 {
                    let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
                    let mut size = e.mem.u32(array + 4);
                    if size == capacity {
                        let allocator = e.mem.u32(router + 0x10);
                        typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 0x10u32 as i32));
                        size = e.mem.u32(array + 4);
                    }
                    let target = e.mem.u32(array).wrapping_add(size << 4);
                    store_vec4(e, target, v);
                    e.mem.set_u32(array + 4, size.wrapping_add(1));
                }
                offset = offset.wrapping_add(0x10);
            }
        }
        if count <= 0 || e.mem.i32(array + 4) != 8 {
            release_box_buffers(e, array, block, block_flags);
            return false;
        }
        let corners = e.mem.u32(array);
        for k in 0..8u32 {
            copy_vec4(e, corners + 0x10 * k, block + 0x10 * k);
        }
        // The two nearest neighbours of the first corner among the others.
        let corner = |e: &Engine, k: u32| load_vec4(e, block + 0x10 * k);
        let mut e01 = sub4(corner(e, 0), corner(e, 1));
        let mut e02 = sub4(corner(e, 0), corner(e, 2));
        for k in 3..8u32 {
            let delta = sub4(corner(e, 0), corner(e, k));
            let distance = sum3(mul4(delta, delta));
            let s1 = sum3(mul4(e01, e01));
            let s2 = sum3(mul4(e02, e02));
            if compare_flags(float_to_x87(s1), float_to_x87(distance)) & 0x41 == 0 {
                if compare_flags(float_to_x87(s2), float_to_x87(s1)) & 0x41 == 0 {
                    e02 = e01;
                }
                e01 = delta;
            } else if compare_flags(float_to_x87(s2), float_to_x87(distance)) & 0x41 == 0 {
                e02 = delta;
            }
        }
        let dot = sum3(mul4(e02, e01));
        let limit = e.mem.f32(SPHERE_EPSILON);
        if !test_parity_even(compare_flags(float_to_x87(limit), float_to_x87(dot)), 5) {
            release_box_buffers(e, array, block, block_flags);
            return false;
        }
        // The three orthonormal rows.
        let zero = e.mem.f32(ZERO_FLOAT);
        let half = e.mem.f32(HALF_FLOAT);
        let three = e.mem.f32(THREE_FLOAT);
        let normal = sub4(
            mul4(rotate_d2(e02), rotate_c9(e01)),
            mul4(rotate_c9(e02), rotate_d2(e01)),
        );
        let inverse1 = refined_inverse_length(sum3(mul4(e01, e01)), zero, half, three);
        let inverse2 = refined_inverse_length(sum3(mul4(e02, e02)), zero, half, three);
        let inverse3 = refined_inverse_length(sum3(mul4(normal, normal)), zero, half, three);
        store_vec4(e, rows, mul4([inverse1; 4], e01));
        store_vec4(e, rows + 0x10, mul4([inverse2; 4], e02));
        store_vec4(e, rows + 0x20, mul4([inverse3; 4], normal));
        let small = x87_quiet(e.mem.f32(JITTER_SCALE));
        typed_call!(FAMILY,0x00cd_4f10, crate::havok::service_ops::hkmatrix3::hk_matrix3_invert(e, Ptr::new(rows), small));
        for k in 0..8u32 {
            let vertex = block + 0x10 * k;
            typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(vertex), Ptr::new(rows), Ptr::new(vertex)));
        }
        // The bounds of the rotated corners, in the exe's frame slots (the minimum and the
        // maximum of an axis are 4 bytes apart).
        for axis in 0..3u32 {
            let first = x87_quiet(e.mem.f32(block + 4 * axis));
            e.mem.set_f32(bounds_at + 8 * axis, first);
            e.mem.set_f32(bounds_at + 8 * axis + 4, first);
        }
        for k in 1..8u32 {
            for axis in 0..3u32 {
                let value = e.mem.f32(block + 0x10 * k + 4 * axis);
                let minimum = e.mem.f32(bounds_at + 8 * axis);
                let maximum = e.mem.f32(bounds_at + 8 * axis + 4);
                if !test_parity_even(compare_flags(float_to_x87(value), float_to_x87(minimum)), 5) {
                    e.mem.set_f32(bounds_at + 8 * axis, x87_quiet(value));
                } else if compare_flags(float_to_x87(value), float_to_x87(maximum)) & 0x41 == 0 {
                    e.mem.set_f32(bounds_at + 8 * axis + 4, x87_quiet(value));
                }
            }
        }
        let corner_epsilon = x87_quiet(e.mem.f32(CORNER_TOLERANCE));
        for k in 0..8u32 {
            for axis in 0..3u32 {
                let coordinate = block + 0x10 * k + 4 * axis;
                let lower = bounds_at + 8 * axis;
                if !typed_call!(FAMILY,0x00d5_ad60, crate::havok::dispatch_ops::hkgeometryutility::the_float_comparisons_are_strict_and_nan_fails(e, coordinate, lower, corner_epsilon))
                    && !typed_call!(FAMILY,0x00d5_ad60, crate::havok::dispatch_ops::hkgeometryutility::the_float_comparisons_are_strict_and_nan_fails(e, coordinate, lower + 4, corner_epsilon))
                {
                    release_box_buffers(e, array, block, block_flags);
                    return false;
                }
            }
        }
        // The half extents and the centre.
        let bound = |e: &Engine, axis: u32| {
            (
                e.mem.f32(bounds_at + 8 * axis),
                e.mem.f32(bounds_at + 8 * axis + 4),
            )
        };
        let mut extents = load_vec4(e, half_extents);
        let mut centre = [0.0f32, 0.0, 0.0, zero];
        let half_double = e.mem.f64(HALF_AS_DOUBLE);
        for axis in 0..3u32 {
            let (minimum, maximum) = bound(e, axis);
            extents[axis as usize] = x87_to_float(float_to_x87(maximum) - float_to_x87(minimum));
            centre[axis as usize] =
                x87_to_float((float_to_x87(minimum) + float_to_x87(maximum)) * half_double);
        }
        store_vec4(e, half_extents, mul4([half; 4], extents));
        let minus_one = e.mem.f32(MINUS_ONE_FLOAT);
        let negated = mul4(centre, [minus_one; 4]);
        for k in 0..3u32 {
            copy_vec4(e, rows + 0x10 * k, local_transform + 0x10 * k);
        }
        store_vec4(e, local_transform + 0x30, negated);
        typed_call!(FAMILY,0x00cb_21e0, crate::havok::maths::set_inverse(e, Ptr::new(transform), Ptr::new(local_transform)));
        let tolerance_copy = x87_quiet(tolerance);
        let axis_aligned = (0..3u32).all(|k| {
            typed_call!(FAMILY,0x00d5_ad90, crate::havok::extent_ops::hkgeometryutility::near_unit_coordinate(e, rows + 0x10 * k, tolerance_copy))
        });
        if axis_aligned {
            typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(half_extents), Ptr::new(transform), Ptr::new(half_extents)));
            e.mem.set_f32(half_extents + 0xc, 0.0);
            let absolute = load_vec4(e, half_extents);
            let mask = load_bits(e, ABS_MASK_UTILITY);
            let masked = [0, 1, 2, 3].map(|i| f32::from_bits(absolute[i].to_bits() & mask[i]));
            store_vec4(e, half_extents, masked);
            store_vec4(e, transform, [1.0, 0.0, 0.0, 0.0]);
            store_vec4(e, transform + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store_vec4(e, transform + 0x20, [0.0, 0.0, 1.0, 0.0]);
        }
        typed_call!(FAMILY,0x00cb_21e0, crate::havok::maths::set_inverse(e, Ptr::new(local_transform), Ptr::new(transform)));
        // Every input point must be inside.
        if count > 0 {
            let mut offset = 0u32;
            let factor = e.mem.f64(BOX_FACTOR);
            for _ in 0..count {
                let point = e.mem.u32(list).wrapping_add(offset);
                typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(output), Ptr::new(local_transform), Ptr::new(point)));
                for axis in 0..3u32 {
                    let magnitude=float_to_x87(e.mem.f32(output+4*axis)).abs();
let flags=compare_flags(float_to_x87(e.mem.f32(half_extents+4*axis))*factor,magnitude);
                    if !test_parity_even(flags, 5) {
                        release_box_buffers(e, array, block, block_flags);
                        return false;
                    }
                }
                offset = offset.wrapping_add(0x10);
            }
        }
        release_box_buffers(e, array, block, block_flags);
        true
    })
}
// Typed from 00d5d270
pub fn oriented_box(e: &mut Engine, vertices: u32, half_extents: u32, transform: u32, mode: i32) {
    e.with_stack(0x120, |e, frame| {
        let s = frame.addr();
        let array = s + 0xc;
        let geometry = s + 0x24;
        let basis_identity = s + 0x80;
        let basis_principal = s + 0xb0;
        let covariance = s + 0xe0;
        for offset in [0u32, 0xc] {
            e.mem.set_u32(geometry + offset, 0);
            e.mem.set_u32(geometry + offset + 4, 0);
            e.mem.set_u32(geometry + offset + 8, 0x8000_0000);
        }
        typed_call!(FAMILY,0x00d5_a5e0, crate::havok::dispatch_ops::hkgeometryutility::hk_geometry_utility_create_convex_geometry(e, vertices, geometry));
        let triangles = e.mem.i32(geometry + 0x10);
        let total = triangles.wrapping_mul(3);
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let bump = e.mem.u32(router);
        let rounded = (((total as u32) << 4).wrapping_add(0x7f)) & 0xffff_ff80;
        e.mem.set_u32(router, rounded.wrapping_add(bump));
        let count_now = e.mem.i32(geometry + 0x10);
        e.mem.set_u32(array + 8, (total as u32) | 0x8000_0000);
        e.mem.set_u32(array, bump);
        e.mem.set_u32(s + 0x18, bump);
        let total = count_now.wrapping_mul(3);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < total {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if total < doubled { doubled } else { total };
            typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(array), wanted, 0x10u32 as i32));
        }
        e.mem.set_i32(array + 4, total);
        if e.mem.i32(geometry + 0x10) > 0 {
            for t in 0..e.mem.u32(geometry + 0x10) {
                for k in 0..3u32 {
                    let triangle = e.mem.u32(geometry + 0xc).wrapping_add(0x10 * t);
                    let index = e.mem.u32(triangle + 4 * k);
                    let source = e.mem.u32(geometry).wrapping_add(index << 4);
                    let target = e.mem.u32(array).wrapping_add(0x30 * t + 0x10 * k);
                    copy_vec4(e, source, target);
                }
            }
        }
        let tolerance = x87_quiet(e.mem.f32(JITTER_SCALE));
        if typed_call!(FAMILY,0x00d5_c6d0, crate::havok::box_geometry::is_box(e, geometry, half_extents, transform, tolerance)) {
            release_obb_buffers(e, s);
            return;
        }
        let count = e.mem.i32(array + 4);
        let points = e.mem.u32(array);
        let zero = e.mem.f32(ZERO_FLOAT);
        let one = e.mem.f32(ONE_FLOAT_UTILITY);
        store_vec4(e, basis_identity, [one, zero, zero, zero]);
        store_vec4(e, basis_identity + 0x10, [zero, one, zero, zero]);
        store_vec4(e, basis_identity + 0x20, [zero, zero, one, zero]);
        typed_call!(FAMILY,0x00d5_ae60, crate::havok::dispatch_ops::hkgeometryutility::the_box_in_the_basis_takes_three_points_per_run(e, points, basis_identity, count as u32, 0x10, s + 0x50, s + 0x70));
        let volume = |e: &Engine, half: u32| {
            x87_to_float(float_to_x87(e.mem.f32(half+4))*float_to_x87(e.mem.f32(half))*float_to_x87(e.mem.f32(half+8)))
        };
        let first_volume = volume(e, s + 0x50);
        e.mem.set_f32(s + 0x3c, first_volume);
        typed_call!(FAMILY,0x00d5_c1a0, crate::havok::covariance_ops::hkgeometryutility::get_mean_and_covariance(e, points, count, 0x10, covariance, s + 0x60, 0));
        typed_call!(FAMILY,0x00d5_ac50, crate::havok::scene_ops::hkgeometryutility::the_axes_are_the_solved_rows_made_right_handed(e, s + 0x23, covariance, basis_principal, basis_principal + 0x10, basis_principal + 0x20));
        typed_call!(FAMILY,0x00d5_ae60, crate::havok::dispatch_ops::hkgeometryutility::the_box_in_the_basis_takes_three_points_per_run(e, points, basis_principal, count as u32, 0x10, s + 0x40, s + 0x60));
        let second_volume = volume(e, s + 0x40);
        e.mem.set_f32(s + 0x1c, second_volume);
        if mode == 2 {
            let refined = typed_call!(FAMILY,0x00d5_b990, crate::havok::scene_ops::hkgeometryutility::the_optimiser_turns_the_rows_to_the_points(e, basis_identity, 0x10, points, count as u32, basis_identity, 0x14_i32));
            e.mem.set_f32(s + 0x3c, x87_quiet(refined));
            typed_call!(FAMILY,0x00d5_ae60, crate::havok::dispatch_ops::hkgeometryutility::the_box_in_the_basis_takes_three_points_per_run(e, points, basis_identity, count as u32, 0x10, s + 0x50, s + 0x70));
            let refined = typed_call!(FAMILY,0x00d5_b990, crate::havok::scene_ops::hkgeometryutility::the_optimiser_turns_the_rows_to_the_points(e, basis_principal, 0x10, points, count as u32, basis_principal, 0x14_i32));
            e.mem.set_f32(s + 0x1c, x87_quiet(refined));
            typed_call!(FAMILY,0x00d5_ae60, crate::havok::dispatch_ops::hkgeometryutility::the_box_in_the_basis_takes_three_points_per_run(e, points, basis_principal, count as u32, 0x10, s + 0x40, s + 0x60));
        }
        let identity_volume = e.mem.f32(s + 0x3c);
        let principal_volume = e.mem.f32(s + 0x1c);
        let flags = compare_flags(
            float_to_x87(principal_volume),
            float_to_x87(identity_volume),
        );
        let (half, centre, basis) = if flags & 0x41 == 0 {
            (s + 0x50, s + 0x70, basis_identity)
        } else {
            (s + 0x40, s + 0x60, basis_principal)
        };
        copy_vec4(e, half, half_extents);
        for row in 0..3u32 {
            copy_vec4(e, basis + 0x10 * row, transform + 0x10 * row);
        }
        copy_vec4(e, centre, transform + 0x30);
        release_obb_buffers(e, s);
    });
}
const HALF_FLOAT: u32 = 0x0101_6248;
const ONE_FLOAT_UTILITY: u32 = 0x0101_2068;
const ZERO_FLOAT: u32 = 0x0101_1d78;
const HALF_AS_DOUBLE: u32 = 0x0101_1588;
const THREE_FLOAT: u32 = 0x0101_7718;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const ZERO_AS_DOUBLE: u32 = 0x0101_2060;
const THREE_AS_DOUBLE: u32 = 0x0102_1928;
const FIVE_AS_DOUBLE: u32 = 0x0102_0998;
const GROWTH_AS_DOUBLE: u32 = 0x0102_90f0;
const JITTER_SCALE: u32 = 0x0101_3ea4;
const SPHERE_EPSILON: u32 = 0x0107_18c0;
const BOX_FACTOR: u32 = 0x010d_1020;
const CORNER_TOLERANCE: u32 = 0x0101_7d00;
const ABS_MASK_UTILITY: u32 = 0x0101_7d10;
const GEOMETRY_DESTRUCTOR: u32 = 0x00cc_e530;
const X87_SQRT: u32 = 0x00ec_6040;
