use super::{
    add_lanes, load_bits, load_vec_wrapping as load_vec, mul, splat,
    store_vec_wrapping as store_vec, sum3, zip_with,
};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];

fn apply_chain_component(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    rows: [Vec4; 3],
    value: f32,
    angular_a_first: bool,
) {
    let moment_a = mul(load_vec(e, body_a + 0x30), splat(value));
    let moment_b = mul(load_vec(e, body_b + 0x30), splat(value));
    let linear_a = add_lanes(mul(splat(moment_a[3]), rows[0]), load_vec(e, body_a + 0x10));
    store_vec(e, body_a + 0x10, linear_a);
    let linear_b = sub(load_vec(e, body_b + 0x10), mul(splat(moment_b[3]), rows[0]));
    store_vec(e, body_b + 0x10, linear_b);
    let angular_a = add_lanes(mul(rows[1], moment_a), load_vec(e, body_a + 0x20));
    let angular_b = add_lanes(mul(rows[2], moment_b), load_vec(e, body_b + 0x20));
    if angular_a_first {
        store_vec(e, body_a + 0x20, angular_a);
        store_vec(e, body_b + 0x20, angular_b);
    } else {
        store_vec(e, body_b + 0x20, angular_b);
        store_vec(e, body_a + 0x20, angular_a);
    }
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

const CONSTANT_ACCELERATION: u32 = 0x0126_7e30;
fn integrate_element(
    e: &mut Engine,
    params: u32,
    element: u32,
    acceleration: Vec4,
    last: bool,
    damping: f32,
) {
    let step = splat(e.mem.f32(element + 8));
    let scaled_acceleration = mul(step, acceleration);
    let a = sub(load_vec(e, element + 0x10), load_vec(e, element + 0x40));
    let b = sub(load_vec(e, element + 0x20), load_vec(e, element + 0x50));
    let factor = splat(e.mem.f32(params + 0x30));
    let position = add_lanes(mul(factor, a), load_vec(e, element + 0x40));
    store_vec(e, element + 0x40, position);
    let factor = splat(e.mem.f32(params + 0x30));
    let rotation = add_lanes(mul(factor, b), load_vec(e, element + 0x50));
    store_vec(e, element + 0x50, rotation);
    let (linear, angular) = if last {
        let damp = splat(damping);
        let position = mul(damp, load_vec(e, element + 0x40));
        store_vec(e, element + 0x40, position);
        let rotation = mul(damp, load_vec(e, element + 0x50));
        store_vec(e, element + 0x50, rotation);
        (a, b)
    } else {
        let angular = add_lanes(b, load_vec(e, element + 0x50));
        let linear = add_lanes(
            add_lanes(a, load_vec(e, element + 0x40)),
            scaled_acceleration,
        );
        (linear, angular)
    };
    store_vec(e, element + 0x10, linear);
    store_vec(e, element + 0x20, angular);
}
fn limit_velocities(e: &mut Engine, params: u32, element: u32) {
    let record = params
        .wrapping_add(0x64)
        .wrapping_add(e.mem.u32(element + 4).wrapping_mul(28));
    let linear = load_vec(e, element + 0x10);
    let angular = load_vec(e, element + 0x20);
    let mask = load_bits(e, ABS_MASK);
    let absolute = |vector: Vec4| -> Vec4 {
        std::array::from_fn(|lane| f32::from_bits(vector[lane].to_bits() & mask[lane]))
    };
    let (abs_linear, abs_angular) = (absolute(linear), absolute(angular));
    let first = e.mem.f32(record);
    let second = e.mem.f32(record + 4);
    let large = load_vec(e, LARGE_VELOCITY);
    let sum = add_lanes(
        mul(splat(second), abs_angular),
        mul(splat(first), abs_linear),
    );
    let sane = (0..3).all(|lane| {
        !angular[lane].is_nan()
            && abs_angular[lane] < large[lane]
            && !linear[lane].is_nan()
            && abs_linear[lane] < large[lane]
    });
    if !sane {
        copy_vec(e, ZERO_VECTOR, element + 0x10);
        copy_vec(e, ZERO_VECTOR, element + 0x20);
    }
    let low_limit = e.mem.f32(params);
    if !(0..3).all(|lane| sum[lane] <= low_limit) {
        return;
    }
    let stop_threshold = e.mem.f32(record + 0xc);
    if (0..3).all(|lane| sum[lane] <= stop_threshold) {
        store_vec(e, element + 0x20, [0.0; 4]);
        store_vec(e, element + 0x10, [0.0; 4]);
    } else {
        let factor = splat(e.mem.f32(record + 8));
        let angular = mul(factor, load_vec(e, element + 0x20));
        store_vec(e, element + 0x20, angular);
        let factor = splat(e.mem.f32(record + 8));
        let linear = mul(factor, load_vec(e, element + 0x10));
        store_vec(e, element + 0x10, linear);
    }
}
const ABS_MASK: u32 = 0x0101_7d10;
const LARGE_VELOCITY: u32 = 0x010d_3da0;
const ZERO_VECTOR: u32 = 0x0126_8370;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

const PREPARE_ROWS: u32 = 0x00df_0d30;
const UPDATE_ROW_PAIR: u32 = 0x00df_1060;
const UPDATE_VECTORS: u32 = 0x00df_11a0;
const FIND_SECOND_PAIR: u32 = 0x00df_1260;
const FIND_FIRST_PAIR: u32 = 0x00df_1430;
const UPDATE_FLAG_MATRICES: u32 = 0x00df_2040;
// Typed from 00d89690
pub fn hk_solver_solve_ball_and_socket_chain(
    e: &mut Engine,
    solver_info: u32,
    _unused_1: u32,
    bodies: u32,
    chain: u32,
    results: u32,
) {
    let count = u32::from(e.mem.u16(chain + 2));
    let links = chain + 0x10;
    let factors = chain + 0x10 + 0x90 * count;
    let rights = chain + 0x10 + 0x120 * count;
    let pairs = chain + 0x20 + 0x130 * count;
    store_vec(e, rights, [0.0; 4]);
    for index in 0..count {
        let body_a = e.mem.u32(pairs + 4 * index).wrapping_add(bodies);
        let body_b = e.mem.u32(pairs + 4 * index + 4).wrapping_add(bodies);
        let link = links + 0x90 * index;
        let factor = factors + 0x90 * index;
        // `F = solver_info[+0x40] * c8` through the x87 stack; `c8` is loaded again for every
        // residual.
        let step = x87_quiet(e.mem.f32(chain + 8));
        let scale = crate::native::to_float(
            f64::from(x87_quiet(e.mem.f32(solver_info + 0x40))) * f64::from(step),
        );
        let bias = e.mem.f32(chain + 0xc);
        let v: [Vec4; 9] = std::array::from_fn(|k| {
            load_vec(
                e,
                link + 0x10 * u32::try_from(k).expect("index fits in a game word"),
            )
        });
        let w: [Vec4; 6] = std::array::from_fn(|k| {
            load_vec(
                e,
                factor + 0x10 * u32::try_from(k).expect("index fits in a game word"),
            )
        });
        let [linear_a, angular_a, position_a, rotation_a] =
            [0x10, 0x20, 0x40, 0x50].map(|offset| load_vec(e, body_a + offset));
        let [linear_b, angular_b, position_b, rotation_b] =
            [0x10, 0x20, 0x40, 0x50].map(|offset| load_vec(e, body_b + offset));
        let angular_delta_a = sub(angular_a, rotation_a);
        let angular_delta_b = sub(angular_b, rotation_b);
        let relative = sub(sub(linear_a, position_a), sub(linear_b, position_b));
        let offset = sub(position_a, position_b);
        let residual = |p: Vec4, q: Vec4, coefficient: f32| -> f32 {
            let sum = sum3(add_lanes(mul(p, splat(scale)), mul(q, splat(bias))));
            let product = f64::from(step) * f64::from(x87_quiet(coefficient));
            crate::native::to_float(product - f64::from(sum))
        };
        let first = residual(
            add_lanes(
                add_lanes(mul(v[1], rotation_a), mul(v[2], rotation_b)),
                mul(offset, v[0]),
            ),
            add_lanes(
                add_lanes(mul(v[1], angular_delta_a), mul(v[2], angular_delta_b)),
                mul(v[0], relative),
            ),
            v[0][3],
        );
        let second = residual(
            add_lanes(
                add_lanes(mul(v[5], rotation_b), mul(v[4], rotation_a)),
                mul(offset, v[3]),
            ),
            add_lanes(
                add_lanes(mul(angular_delta_a, v[4]), mul(v[5], angular_delta_b)),
                mul(v[3], relative),
            ),
            v[3][3],
        );
        let third = residual(
            add_lanes(
                add_lanes(mul(v[7], rotation_a), mul(v[8], rotation_b)),
                mul(offset, v[6]),
            ),
            add_lanes(
                add_lanes(mul(v[7], angular_delta_a), mul(v[8], angular_delta_b)),
                mul(v[6], relative),
            ),
            v[6][3],
        );
        let previous = load_vec(e, rights + 0x10 * index);
        let carried = add_lanes(
            add_lanes(mul(splat(previous[1]), w[1]), mul(splat(previous[0]), w[0])),
            mul(splat(previous[2]), w[2]),
        );
        let rest = sub([first, second, third, 0.0], carried);
        let next = add_lanes(
            add_lanes(mul(splat(rest[1]), w[4]), mul(splat(rest[0]), w[3])),
            mul(splat(rest[2]), w[5]),
        );
        store_vec(e, rights + 0x10 * (index + 1), next);
    }
    let mut previous = [0.0f32; 4];
    for index in (0..count).rev() {
        let body_a = e.mem.u32(pairs + 4 * index).wrapping_add(bodies);
        let body_b = e.mem.u32(pairs + 4 * index + 4).wrapping_add(bodies);
        let link = links + 0x90 * index;
        let factor = factors + 0x90 * index;
        let correction = add_lanes(
            add_lanes(
                mul(load_vec(e, factor + 0x60), splat(previous[0])),
                mul(load_vec(e, factor + 0x70), splat(previous[1])),
            ),
            mul(load_vec(e, factor + 0x80), splat(previous[2])),
        );
        let solution = sub(load_vec(e, rights + 0x10 * (index + 1)), correction);
        for component in 0..3u32 {
            let rows: [Vec4; 3] = std::array::from_fn(|k| {
                load_vec(
                    e,
                    link + 0x10
                        * (3 * component + u32::try_from(k).expect("index fits in a game word")),
                )
            });
            // The second component stores the first body's `+0x20` vector before the second
            // body's, the other two in the opposite order.
            apply_chain_component(
                e,
                body_a,
                body_b,
                rows,
                solution[component as usize],
                component == 1,
            );
            let slot = results + 12 * index + 4 * component;
            let total = e.mem.f32(slot) + solution[component as usize];
            e.mem.set_f32(slot, total);
        }
        previous = solution;
    }
}

// Typed from 00d89f80
pub fn solver_integration_limits_and_advances_each_element_type(
    e: &mut Engine,
    params: u32,
    index: i32,
    begin: u32,
    end: u32,
    reached_last: u32,
) -> u32 {
    let own_acceleration = load_vec(e, params + 0x10);
    let damping = crate::native::to_float(
        f64::from(x87_quiet(e.mem.f32(params + 0x120)))
            * f64::from(x87_quiet(e.mem.f32(params + 0x40))),
    );
    e.mem.set_u8(reached_last, 0);
    let last = index >= e.mem.i32(params + 0x114).wrapping_sub(1);
    if last {
        e.mem.set_u8(reached_last, 1);
    }
    let limit = if end == 0 { u32::MAX } else { end };
    let mut element = begin;
    while element < limit {
        match e.mem.u8(element) {
            0 => loop {
                limit_velocities(e, params, element);
                integrate_element(e, params, element, own_acceleration, last, damping);
                element = element.wrapping_add(0x80);
                if e.mem.u8(element) != 0 {
                    break;
                }
                if element >= limit {
                    return 1;
                }
            },
            1 => {
                let acceleration = load_vec(e, CONSTANT_ACCELERATION);
                integrate_element(e, params, element, acceleration, last, damping);
                element = element.wrapping_add(0x80);
            }
            2 => {
                limit_velocities(e, params, element);
                let acceleration = load_vec(e, CONSTANT_ACCELERATION);
                integrate_element(e, params, element, acceleration, last, damping);
                element = element.wrapping_add(0x80);
            }
            3 => return 1,
            other => panic!("00d8a008: solver element type {other}: the exe loops here for ever"),
        }
    }
    1
}

// Typed from 00d8a3a0
pub fn hk_solver_solve_powered_chain(
    e: &mut Engine,
    solver_info: u32,
    step: u32,
    bodies: u32,
    chain: u32,
    results: u32,
) {
    let count = u32::from(e.mem.u16(chain + 4));
    let links = chain + 0x20;
    let seconds = chain + 0x20 + 0x90 * count;
    let pairs = chain + 0x40 + 0x4f0 * count;
    let matrices = chain + 0x20 + 0xf0 * count;
    let flags = chain + 0x44 + 0x4f4 * count;
    let vectors = chain + 0x20 + 0x4b0 * count;
    let rows = chain + 0x40 + 0x4d0 * count;
    e.with_stack(0x80, |e, frame| {
        // The stack frame: the three search outputs at `+0`, `+4` and `+0x20`, and the
        // context block at `+0x44`.
        let base = frame.addr();
        let found = base;
        let second = base + 4;
        let mode_flag = base + 0x20;
        let context = base + 0x44;
        e.mem.set_u32(context, solver_info);
        e.mem.set_u32(context + 4, count);
        let first_float = x87_quiet_bits(e.mem.u32(chain + 0x18));
        e.mem.set_u32(context + 8, first_float);
        let second_float = x87_quiet_bits(e.mem.u32(chain + 0x1c));
        e.mem.set_u32(context + 0xc, second_float);
        e.mem.set_u32(context + 0x10, links);
        e.mem.set_u32(context + 0x14, seconds);
        e.mem.set_u32(context + 0x18, pairs);
        e.mem.set_u32(context + 0x1c, bodies);
        e.mem.set_u32(context + 0x20, matrices);
        e.mem.set_u32(context + 0x24, flags);
        e.mem.set_u32(context + 0x28, vectors);
        e.mem.set_u32(context + 0x2c, rows);
        for index in 0..count {
            for (source, target) in [(0xc, 0x1c), (0x20, 0x3c), (0x34, 0x5c)] {
                let value = x87_quiet(e.mem.f32(flags + 0x40 * index + source));
                let factor = x87_quiet(e.mem.f32(step + 4));
                let slot = seconds + 0x60 * index + target;
                let sum =
                    f64::from(value) * f64::from(factor) + f64::from(x87_quiet(e.mem.f32(slot)));
                e.mem.set_f32(slot, crate::native::to_float(sum));
            }
        }
        e.call(PREPARE_ROWS, &args![context, rows]);
        for index in 0..count {
            for component in 0..3u32 {
                let mode = (e.mem.u8(flags + 0x40 * index) >> (component * 2)) & 3;
                if mode == 2 {
                    e.mem
                        .set_f32(rows + 0x10 + 4 * (component + 8 * index), 0.0);
                } else if mode != 0 {
                    typed_call!(FAMILY,0x00df_0810, crate::havok::sdk::support_101_the_first_block_marks_each_axis_with_a_unit_entry::the_flag_entry_copy_picks_its_float_by_the_mode(e, index, component, Ptr::new(flags), Ptr::new(rows)));
                }
            }
        }
        // Each search starts from a refreshed pair list with all outputs reset.
        let search = |e: &mut Engine, routine: u32| -> i32 {
            e.call(UPDATE_VECTORS, &args![context, vectors]);
            e.mem.set_u32(mode_flag, 0);
            e.mem.set_u32(found, u32::MAX);
            e.mem.set_u32(second, u32::MAX);
            e.call(routine, &args![context, found, second, mode_flag, flags]);
            e.mem.i32(found)
        };
        let mut index = search(e, FIND_FIRST_PAIR);
        while index >= 0 {
            e.call(UPDATE_FLAG_MATRICES, &args![index, count, flags, matrices]);
            let other = e.mem.u32(second);
            e.call(UPDATE_ROW_PAIR, &args![index, other, context, rows]);
            index = search(e, FIND_FIRST_PAIR);
        }
        let mut index = search(e, FIND_SECOND_PAIR);
        while index >= 0 {
            e.call(UPDATE_FLAG_MATRICES, &args![index, count, flags, matrices]);
            let other = e.mem.u32(second);
            typed_call!(FAMILY,0x00df_0810, crate::havok::sdk::support_101_the_first_block_marks_each_axis_with_a_unit_entry::the_flag_entry_copy_picks_its_float_by_the_mode(e, index as u32, other, Ptr::new(flags), Ptr::new(rows)));
            index = search(e, FIND_SECOND_PAIR);
        }
    });
    let mut previous = [[0.0f32; 4]; 2];
    for index in (0..count).rev() {
        let body_a = e.mem.u32(pairs + 4 * index).wrapping_add(bodies);
        let body_b = e.mem.u32(pairs + 4 * index + 4).wrapping_add(bodies);
        let matrix: [Vec4; 12] = std::array::from_fn(|k| {
            load_vec(
                e,
                matrices
                    + 0x3c0 * index
                    + 0x180
                    + 0x10 * u32::try_from(k).expect("index fits in a game word"),
            )
        });
        let [p, q] = previous;
        let from_p = add_lanes(
            add_lanes(mul(matrix[1], splat(p[1])), mul(splat(p[0]), matrix[0])),
            mul(matrix[2], splat(p[2])),
        );
        let from_q = add_lanes(
            add_lanes(mul(matrix[4], splat(q[1])), mul(matrix[3], splat(q[0]))),
            mul(matrix[5], splat(q[2])),
        );
        let third = add_lanes(
            add_lanes(mul(matrix[7], splat(p[1])), mul(splat(p[0]), matrix[6])),
            mul(matrix[8], splat(p[2])),
        );
        let fourth = add_lanes(
            add_lanes(
                add_lanes(mul(matrix[10], splat(q[1])), mul(matrix[9], splat(q[0]))),
                mul(matrix[11], splat(q[2])),
            ),
            third,
        );
        let pair = vectors + 0x20 + 0x20 * index;
        let first = sub(load_vec(e, pair), add_lanes(from_q, from_p));
        let last = sub(load_vec(e, pair + 0x10), fourth);
        for component in 0..3u32 {
            let link_rows: [Vec4; 3] = std::array::from_fn(|k| {
                load_vec(
                    e,
                    links
                        + 0x90 * index
                        + 0x10
                            * (3 * component
                                + u32::try_from(k).expect("index fits in a game word")),
                )
            });
            apply_chain_component(
                e,
                body_a,
                body_b,
                link_rows,
                first[component as usize],
                true,
            );
            let slot = results + 24 * index + 4 * component;
            let total = e.mem.f32(slot) + first[component as usize];
            e.mem.set_f32(slot, total);
        }
        for component in 0..3u32 {
            let value = splat(last[component as usize]);
            let rows_a = load_vec(e, seconds + 0x60 * index + 0x20 * component);
            let moment_a = mul(value, load_vec(e, body_a + 0x30));
            let angular_a = add_lanes(mul(moment_a, rows_a), load_vec(e, body_a + 0x20));
            store_vec(e, body_a + 0x20, angular_a);
            let rows_b = load_vec(e, seconds + 0x60 * index + 0x20 * component + 0x10);
            let moment_b = mul(value, load_vec(e, body_b + 0x30));
            let angular_b = add_lanes(mul(moment_b, rows_b), load_vec(e, body_b + 0x20));
            store_vec(e, body_b + 0x20, angular_b);
            let slot = results + 24 * index + 12 + 4 * component;
            let total = e.mem.f32(slot) + last[component as usize];
            e.mem.set_f32(slot, total);
        }
        previous = [first, last];
    }
}
