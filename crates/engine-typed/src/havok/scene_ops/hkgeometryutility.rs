use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ONE_FLOAT_UTILITY: u32 = 0x0101_2068;
const SIGN_MASK: u32 = 0x010c_44d0;
const ZERO_FLOAT: u32 = 0x0101_1d78;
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
fn float_to_x87(value: f32) -> f64 {
    let bits = x87_quiet_bits(value.to_bits());
    if f32::from_bits(bits).is_nan() {
        let sign = u64::from(bits >> 31) << 63;
        f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (u64::from(bits & 0x007f_ffff) << 29))
    } else {
        f64::from(value)
    }
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
type Vec4 = [f32; 4];
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn rotate_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
fn rotate_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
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
const FIRST_STEP: u32 = 0x0101_7d00;
const GRADIENT_EPSILON: u32 = 0x0101_41cc;
const STOP_STEP: u32 = 0x010d_1018;
fn copy_vec4(e: &mut Engine, from: u32, to: u32) {
    let v = load_vec4(e, from);
    store_vec4(e, to, v);
}
fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() % 2 == 0
}
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
fn x87_to_float(value: f64) -> f32 {
    if value.is_nan() {
        let bits = value.to_bits();
        let sign = u32::from(value.is_sign_negative()) << 31;
        f32::from_bits(
            sign | 0x7f80_0000
                | 0x0040_0000
                | (u32::from_le_bytes((bits >> 29).to_le_bytes()[..4].try_into().unwrap())
                    & 0x007f_ffff),
        )
    } else {
        crate::native::to_float(value)
    }
}
// Typed from 00d5ac50
pub fn the_axes_are_the_solved_rows_made_right_handed(
    e: &mut Engine,
    result: u32,
    matrix: u32,
    out_x: u32,
    out_y: u32,
    out_z: u32,
) -> u32 {
    e.call(0x00d5_a6e0, &args![result, matrix, 0x1e]).u32();
    if e.mem.u8(result) == 0 {
        let zero = e.mem.f32(ZERO_FLOAT);
        let one = e.mem.f32(ONE_FLOAT_UTILITY);
        store_vec4(e, out_x, [one, zero, zero, zero]);
        store_vec4(e, out_y, [zero, one, zero, zero]);
        store_vec4(e, out_z, [zero, zero, one, zero]);
        return result;
    }
    for (offset, target) in [(0u32, out_x), (0x10, out_y), (0x20, out_z)] {
        for lane in 0..4 {
            let word = e.mem.u32(matrix + offset + 4 * lane);
            e.mem.set_u32(target + 4 * lane, word);
        }
    }
    let row_x = load_vec4(e, out_x);
    let row_y = load_vec4(e, out_y);
    let row_z = load_vec4(e, out_z);
    let cross = sub4(
        mul4(rotate_c9(row_x), rotate_d2(row_y)),
        mul4(rotate_d2(row_x), rotate_c9(row_y)),
    );
    let triple = sum3(mul4(cross, row_z));
    let flags = compare_flags(0.0, float_to_x87(triple));
    if flags & 0x41 == 0 {
        for lane in 0..4 {
            let mask = e.mem.u32(SIGN_MASK + 4 * lane);
            let word = e.mem.u32(out_z + 4 * lane) ^ mask;
            e.mem.set_u32(out_z + 4 * lane, word);
        }
    }
    result
}

// Typed from 00d5b990
pub fn the_optimiser_turns_the_rows_to_the_points(
    e: &mut Engine,
    work: u32,
    stride: u32,
    vertices: u32,
    count: u32,
    source: u32,
    iterations: i32,
) -> f32 {
    let mut step = x87_quiet(e.mem.f32(FIRST_STEP));
    let mut best = x87_quiet(
        e.call(0x00d5_b0c0, &args![source, stride, vertices, count])
            .f32(),
    );
    for row in 0..3u32 {
        copy_vec4(e, source + 0x10 * row, work + 0x10 * row);
    }
    if iterations <= 0 {
        return best;
    }
    e.with_stack(0x50, |e, frame| {
        let gradient = frame.addr();
        let saved = gradient + 0x20;
        let mut round = 0i32;
        loop {
            let epsilon = x87_quiet(e.mem.f32(GRADIENT_EPSILON));
            for row in 0..3u32 {
                copy_vec4(e, work + 0x10 * row, saved + 0x10 * row);
            }
            e.call(0x00d5_b2a0, &args![work, vertices, count, stride, epsilon, gradient]);
            let answer = x87_quiet(e.call(0x00d5_b640, &args![work, stride, vertices, count, step, gradient, iterations,]).f32());
            step = answer;
            if !test_parity_even(compare_flags(float_to_x87(answer), 0.0), 5) {
                return best;
            }
            typed_call!(FAMILY,0x00d5_b440, crate::havok::dispatch_ops::hkgeometryutility::the_moved_rows_are_made_orthonormal_again(e, work, work, gradient, answer));
            let old = best;
            best = x87_quiet(e.call(0x00d5_b0c0, &args![work, stride, vertices, count]).f32());
            if compare_flags(float_to_x87(best), float_to_x87(old)) & 0x41 == 0 {
                for row in 0..3u32 {
                    copy_vec4(e, saved + 0x10 * row, work + 0x10 * row);
                }
                return old;
            }
            let stop = x87_quiet(e.mem.f32(STOP_STEP));
            if compare_flags(float_to_x87(stop), float_to_x87(step)) & 0x41 == 0 {
                return best;
            }
            round += 1;
            if round >= iterations {
                return best;
            }
        }
    })
}

// Typed from 00d5beb0
pub fn the_recursive_sphere_holds_every_point(
    e: &mut Engine,
    out: u32,
    points: u32,
    count: u32,
    support: u32,
    margin: f32,
) -> u32 {
    visit_the_recursive_sphere_holds_every_point(e, out, points, count, support, margin)
}

fn visit_the_recursive_sphere_holds_every_point(
    e: &mut Engine,
    out: u32,
    points: u32,
    count: u32,
    support: u32,
    margin: f32,
) -> u32 {
    let margin = x87_quiet(margin);
    e.with_stack(0x10, |e, sphere| {
        let at = sphere.addr();
        let below = |n: u32| points.wrapping_sub(0x10 * n);
        if support > 3 {
            e.call(0x00d5_bce0, &args![at, below(1), below(2), below(3), below(4), margin]);
            copy_vec4(e, at, out);
            return;
        }
        let initial = match support {
            0 => [0.0, 0.0, 0.0, x87_quiet(e.mem.f32(MINUS_ONE_FLOAT))],
            1 => {
                let mut point = load_vec4(e, below(1));
                point[3] = margin;
                point
            }
            2 => {
                typed_call!(FAMILY,0x00d5_bb10, crate::havok::dispatch_ops::hkgeometryutility::the_two_point_sphere_adds_the_margin_to_half_the_distance(e, at, below(1), below(2), margin));
                load_vec4(e, at)
            }
            _ => {
                typed_call!(FAMILY,0x00d5_bb80, crate::havok::dispatch_ops::hkgeometryutility::the_circumscribed_sphere_of_a_right_triangle(e, at, below(1), below(2), below(3), margin));
                load_vec4(e, at)
            }
        };
        store_vec4(e, out, initial);
        let count = count as i32;
        let mut index = 0i32;
        let mut current = points;
        while index < count {
            let centre = load_vec4(e, out);
            let point = load_vec4(e, current);
            let offset = sub4(point, centre);
            let distance = sum3(mul4(offset, offset)).sqrt();
            let radius = e.mem.f32(out + 0xc);
            let flags = compare_flags(float_to_x87(radius), float_to_x87(distance));
            if !test_parity_even(flags, 5) {
                let mut cursor = current;
                for _ in 0..index {
                    let lower = cursor.wrapping_sub(0x10);
                    let moved = load_vec4(e, cursor);
                    copy_vec4(e, lower, cursor);
                    store_vec4(e, lower, moved);
                    cursor = lower;
                }
                visit_the_recursive_sphere_holds_every_point(
                    e,
                    at,
                    points.wrapping_add(0x10),
                    index as u32,
                    support.wrapping_add(1),
                    margin,
                );
                copy_vec4(e, at, out);
            }
            index += 1;
            current = current.wrapping_add(0x10);
        }
    });
    out
}

// Typed from 00d5c060
pub fn hk_geometry_utility_create_min_bounding_sphere(
    e: &mut Engine,
    out: u32,
    vertices: u32,
    epsilon: f32,
) -> u32 {
    let count = e.mem.u32(vertices + 4);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = typed_call!(
        FAMILY,
        0x00c8_5690,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(
            e,
            allocator,
            count.wrapping_shl(4)
        )
    );
    let stride_words = {
        let stride = e.mem.i32(vertices + 8);
        let adjusted = stride.wrapping_add(((stride >> 31) as u32 & 3) as i32);
        (adjusted >> 2) as u32
    };
    let stride = stride_words.wrapping_mul(4);
    let mut index = 0i32;
    if e.mem.i32(vertices + 4) > 0 {
        let mut source = 0u32;
        let mut target = block;
        loop {
            for lane in 0..3 {
                let data = e.mem.u32(vertices);
                let value = x87_to_float(float_to_x87(
                    e.mem.f32(data.wrapping_add(source).wrapping_add(4 * lane)),
                ));
                e.mem.set_f32(target + 4 * lane, value);
            }
            index += 1;
            target = target.wrapping_add(0x10);
            source = source.wrapping_add(stride);
            if index >= e.mem.i32(vertices + 4) {
                break;
            }
        }
    }
    let radius = x87_to_float(float_to_x87(epsilon));
    let count = e.mem.u32(vertices + 4);
    typed_call!(
        FAMILY,
        0x00d5_beb0,
        crate::havok::scene_ops::hkgeometryutility::the_recursive_sphere_holds_every_point(
            e, out, block, count, 0u32, radius
        )
    );
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    typed_call!(
        FAMILY,
        0x00c8_56c0,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(e, allocator, block)
    );
    out
}
