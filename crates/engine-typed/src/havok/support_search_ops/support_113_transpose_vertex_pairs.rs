use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const NEG_TINY: u32 = 0x010e_b190;
const NINE_TENTHS: u32 = 0x0106_b9e8;
const RESET_STATES: u32 = 0x00e6_7fd0;
fn cross(first: Vec4, second: Vec4) -> Vec4 {
    let plus = zip_with(yzx(first), zxy(second), |a, b| a * b);
    let minus = zip_with(zxy(first), yzx(second), |a, b| a * b);
    zip_with(plus, minus, |a, b| a - b)
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
type Vec4 = [f32; 4];
fn yzx(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn zxy(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}
fn negated(e: &Engine, vector: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        let mask = e
            .mem
            .u32(SIGN_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"));
        f32::from_bits(vector[lane].to_bits() ^ mask)
    })
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const SIGN_MASK: u32 = 0x010c_44d0;
const HALF_DOUBLE: u32 = 0x0101_1588;
const MIN_FLOAT: u32 = 0x0104_e148;
const SHRINK: u32 = 0x0106_d508;
const SMALL_STEP: u32 = 0x0101_7d00;
const START_DIRECTIONS: u32 = 0x0126_8370;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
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
fn negate_float(value: f32) -> f32 {
    f32::from_bits(crate::havok::quiet_bits(value.to_bits()) ^ 0x8000_0000)
}
const HALF: u32 = 0x0101_6248;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
// Typed from 00e2baf0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn transpose_vertex_pairs(
    e: &mut Engine,
    out: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    d: Ptr,
    e_vector: Ptr,
    f: Ptr,
    g: Ptr,
    h: Ptr,
    tail: u32,
) {
    let load = |e: &Engine, at: Ptr| -> [u32; 4] {
        std::array::from_fn(|lane| {
            e.mem
                .u32(at.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"))
        })
    };
    let (a, b, c, d) = (load(e, a), load(e, b), load(e, c), load(e, d));
    let (e_lanes, f, g, h) = (load(e, e_vector), load(e, f), load(e, g), load(e, h));
    let rows = [
        [a[0], c[0], e_lanes[0], g[0]],
        [a[1], c[1], e_lanes[1], g[1]],
        [a[2], c[2], e_lanes[2], g[2]],
        [b[0], d[0], f[0], h[0]],
        [b[1], d[1], f[1], h[1]],
        [b[2], d[2], f[2], h[2]],
    ];
    for (row, lanes) in rows.into_iter().enumerate() {
        for (lane, word) in lanes.into_iter().enumerate() {
            e.mem.set_u32(
                out.addr()
                    + 0x10 * u32::try_from(row).expect("index fits in a game word")
                    + 4 * u32::try_from(lane).expect("index fits in a game word"),
                word,
            );
        }
    }
    e.mem.set_u32(out.addr() + 0x60, tail);
}

// Typed from 00e2d550
pub fn walk_support_faces(e: &mut Engine, this: Ptr, face: Ptr) -> Ptr {
    e.call(RESET_STATES, &args![this]);
    let tiny: f64 = e.global(NEG_TINY);
    let nine_tenths: f64 = e.global(NINE_TENTHS);
    let mut current = face.addr();
    let mut excluded = 0u32;
    let mut done = false;
    loop {
        if done {
            return Ptr::new(current);
        }
        e.mem.set_u32(current + 0x44, 3);
        let mut slot_index = 0u32;
        let mut slot = current + 0x10;
        while slot_index < 3 {
            if slot != excluded {
                let p = load_vec(e, e.mem.u32(slot));
                let q_address = e.mem.u32(e.mem.u32(slot + 4));
                let q = load_vec(e, q_address);
                let d = zip_with(q, p, |a, b| a - b);
                let d_squared = sum3(zip_with(d, d, |a, b| a * b));
                let normal = load_vec(e, current);
                let crossed = cross(d, normal);
                let f = sum3(zip_with(crossed, p, |a, b| a * b));
                let bound = f as f64 * f.abs() as f64;
                let threshold = crate::native::to_float(d_squared as f64 * tiny);
                if threshold as f64 > bound {
                    let neighbour = e.mem.u32(e.mem.u32(slot + 8) + 0xc);
                    let own = e.mem.f32(face.addr() + 0x40);
                    let theirs = e.mem.f32(neighbour + 0x40);
                    let positive = 0.0 < own;
                    let nearer = own as f64 * nine_tenths > theirs as f64;
                    if !positive || !nearer {
                        excluded = e.mem.u32(current + 0x18 + 0x10 * slot_index);
                        done = e.mem.u32(neighbour + 0x44) == 3;
                        current = neighbour;
                        break;
                    }
                }
            }
            slot_index += 1;
            slot += 0x10;
        }
        if slot_index == 3 {
            return Ptr::new(current);
        }
    }
}

// Typed from 00e2da40
pub fn update_best_support(
    e: &mut Engine,
    shape_a: Ptr,
    matrix: Ptr,
    direction: Ptr,
    shape_b: Ptr,
    record: Ptr,
) {
    e.with_stack(0x40, |e, frame| {
        let flipped = frame.addr();
        let rotated = frame.addr() + 0x10;
        let vertex_b = frame.addr() + 0x20;
        let vertex_a = frame.addr() + 0x30;
        let direction_now = load_vec(e, direction.addr());
        let backwards = negated(e, direction_now);
        store_vec(e, flipped, backwards);
        e.vcall(shape_a.addr(), 0x38, &args![flipped, vertex_a]);

        let c0 = load_vec(e, matrix.addr());
        let c1 = load_vec(e, matrix.addr() + 0x10);
        let c2 = load_vec(e, matrix.addr() + 0x20);
        let d = load_vec(e, direction.addr());
        // The transposed rows: the x, y, z of each column, with lane 3 taken
        // from c2's y and w.
        let row_x = [c0[0], c1[0], c2[0], c2[1]];
        let row_y = [c0[1], c1[1], c2[1], c2[3]];
        let row_z = [c0[2], c1[2], c2[2], c2[3]];
        let turned: Vec4 = std::array::from_fn(|lane| {
            (d[1] * row_y[lane] + d[0] * row_x[lane]) + d[2] * row_z[lane]
        });
        store_vec(e, rotated, turned);
        e.vcall(shape_b.addr(), 0x38, &args![rotated, vertex_b]);

        let b = load_vec(e, vertex_b);
        let c0 = load_vec(e, matrix.addr());
        let c1 = load_vec(e, matrix.addr() + 0x10);
        let c2 = load_vec(e, matrix.addr() + 0x20);
        let c3 = load_vec(e, matrix.addr() + 0x30);
        let direction_after = load_vec(e, direction.addr());
        let moved: Vec4 = std::array::from_fn(|lane| {
            (b[1] * c1[lane] + b[0] * c0[lane]) + (b[2] * c2[lane] + c3[lane])
        });
        let a = load_vec(e, vertex_a);
        let gap = zip_with(a, moved, |x, y| x - y);
        let score = sum3(zip_with(gap, direction_after, |x, y| x * y));
        // `FCOMP`: updates only when the record's float is below the score.
        if e.mem.f32(record.addr() + 0x2c) < score {
            store_vec(e, record.addr() + 0x20, direction_after);
            store_vec(e, record.addr(), a);
            store_vec(e, record.addr() + 0x10, b);
            e.mem
                .set_f32(record.addr() + 0x2c, crate::havok::quiet(score));
        }
    });
}

// Typed from 00e2db70
pub fn refine_support_direction(
    e: &mut Engine,
    shape_a: Ptr,
    shape_b: Ptr,
    matrix: Ptr,
    out_a: Ptr,
    out_b: Ptr,
    out_c: Ptr,
) {
    e.with_stack(0x100, |e, frame| {
        let base = frame.addr();
        let record = Ptr::<()>::new(base + 0x40);
        let start = crate::havok::quiet(e.global::<f32>(MIN_FLOAT));
        e.mem.set_f32(base + 0x6c, start);
        for k in 0..3u32 {
            copy_vec(e, START_DIRECTIONS + 0x10 * k, base + 0x20);
            typed_call!(FAMILY,0x00e2_da40, crate::havok::support_search_ops::support_113_transpose_vertex_pairs::update_best_support(e, shape_a, matrix, Ptr::new(base + 0x20), shape_b, record));
            let flipped = negated(e, load_vec(e, base + 0x20));
            store_vec(e, base + 0x20, flipped);
            typed_call!(FAMILY,0x00e2_da40, crate::havok::support_search_ops::support_113_transpose_vertex_pairs::update_best_support(e, shape_a, matrix, Ptr::new(base + 0x20), shape_b, record));
        }

        let shrink: f64 = e.global(SHRINK);
        let half: f64 = e.global(HALF_DOUBLE);
        let mut step = 1.0f32;
        loop {
            step = crate::native::to_float(step as f64 * shrink);
            let d = load_vec(e, base + 0x60);
            let abs_x = d[0].abs();
            let abs_y = d[1].abs();
            let abs_z = d[2].abs();
            let mut first = 1usize;
            let mut second = 2usize;
            let mut third = 0usize;
            let mut smallest = abs_x;
            if abs_x > abs_y {
                smallest = abs_y;
                first = 0;
                third = 1;
            }
            if smallest > abs_z {
                second = third;
            }
            let mut u = [0.0f32; 4];
            u[first] = crate::havok::quiet(d[second]);
            u[second] = negate_float(d[first]);
            let u_sum = sum3(zip_with(u, u, |a, b| a * b));
            let u_scale = inverse_length(e, u_sum);
            let unit_u: Vec4 = u.map(|lane| u_scale * lane);
            let scaled_u: Vec4 = unit_u.map(|lane| step * lane);
            let crossed = cross(d, unit_u);
            let scaled_cross: Vec4 = crossed.map(|lane| lane * step);
            let plus = zip_with(d, scaled_u, |a, b| a + b);
            let plus_sum = sum3(zip_with(plus, plus, |a, b| a * b));
            let scale = inverse_length(e, plus_sum);
            let directions: [Vec4; 4] = [
                plus.map(|lane| scale * lane),
                zip_with(d, scaled_u, |a, b| a - b).map(|lane| lane * scale),
                zip_with(scaled_cross, d, |a, b| a + b).map(|lane| lane * scale),
                zip_with(d, scaled_cross, |a, b| a - b).map(|lane| lane * scale),
            ];
            let slots = [0xb0u32, 0x90, 0xa0, 0xc0];
            for (direction, slot) in directions.iter().zip(slots) {
                store_vec(e, base + slot, *direction);
            }
            for slot in slots {
                typed_call!(FAMILY,0x00e2_da40, crate::havok::support_search_ops::support_113_transpose_vertex_pairs::update_best_support(e, shape_a, matrix, Ptr::new(base + slot), shape_b, record));
            }
            step = crate::native::to_float(step as f64 * half);
            // `FCOM`: the loop goes on only while the step is above the limit.
            let limit: f32 = e.global(SMALL_STEP);
            let go_on = step > limit;
            if !go_on {
                break;
            }
        }
        copy_vec(e, base + 0x40, out_a.addr());
        copy_vec(e, base + 0x50, out_b.addr());
        let best = crate::havok::quiet(e.mem.f32(base + 0x6c));
        e.mem.set_f32(out_c.addr() + 0x20, best);
        copy_vec(e, base + 0x60, out_c.addr());
        copy_vec(e, base + 0x40, out_c.addr() + 0x10);
    });
}
