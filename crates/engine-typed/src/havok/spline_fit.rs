//! Least-squares spline fitting and iterative knot reduction.
use crate::havok::{
    self,
    spatial_ops::{dense_matrix as matrix, knot_search, support_114_vector_copy as vector},
    spline_arrays::{self, allocate, release, resize},
    spline_basis, spline_distance, spline_removal, FAMILY,
};
use engine_core::{
    prelude::*,
    typed_call,
    x87::{x87_add, x87_div, x87_load32, x87_mul, x87_store32, x87_sub},
};
fn at(e: &Engine, array: Ptr, i: i32) -> u32 {
    e.mem
        .u32(array.addr())
        .wrapping_add((i as u32).wrapping_mul(4))
}
fn point(e: &Engine, array: Ptr, i: i32) -> Ptr {
    Ptr::new(at(e, array, 4 * i))
}
fn value(e: &Engine, array: Ptr, i: i32) -> f32 {
    havok::quiet(e.mem.f32(at(e, array, i)))
}
fn set(e: &mut Engine, array: Ptr, i: i32, v: f32) {
    e.mem.set_f32(at(e, array, i), v);
}
fn wide(v: f32) -> f64 {
    x87_load32(v.to_bits())
}
fn stored(v: f64) -> f32 {
    f32::from_bits(x87_store32(v))
}
fn zero(e: &mut Engine, p: Ptr) {
    typed_call!(FAMILY,0x00e5_3160,havok::utility_ops::support_114_vector_set_stores_the_four_components_and_quiets_nans::vector_set_stores_the_four_components_and_quiets_nans(e,p,0.0,0.0,0.0,0.0));
}
fn copy(e: &mut Engine, dst: Ptr, src: Ptr) {
    typed_call!(FAMILY, 0x00e5_3180, vector::vector_copy(e, dst, src));
}
fn scale(e: &mut Engine, out: Ptr, s: f32, src: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e5_33a0,
        vector::scalar_times_vector(e, out, s, src)
    )
}
fn resize_controls(e: &mut Engine, a: Ptr, n: i32) {
    let old = e.mem.i32(a.addr() + 4);
    resize(e, a, n, 16);
    e.mem.set_u32(a.addr() + 4, old as u32);
    for i in old..n {
        zero(e, point(e, a, i));
    }
    e.mem.set_u32(a.addr() + 4, n as u32);
}
fn swap(e: &mut Engine, a: Ptr, b: Ptr) {
    typed_call!(
        FAMILY,
        0x00d9_ec10,
        havok::sdk::support_97_swaps_three_words::swaps_three_words(e, a, b)
    );
}
fn coefficient(e: &mut Engine, degree: i32, end: i32, knots: Ptr, index: i32, u: f32) -> f32 {
    typed_call!(
        FAMILY,
        0x00e5_4110,
        spline_basis::single_basis(e, degree, end, knots, index, u)
    )
}
fn cell(e: &mut Engine, m: Ptr, row: i32, col: i32) -> Ptr {
    typed_call!(FAMILY, 0x00e5_8780, matrix::element_address(e, m, row, col))
}
fn empty_matrix(e: &mut Engine, m: Ptr) {
    typed_call!(
        FAMILY,
        0x00c7_b0f0,
        havok::callback_ops::bhkragdollcontroller::empties_the_array_of_4_byte_elements(e, m)
    );
}
// Typed from 00e57620
#[allow(clippy::too_many_arguments)]
pub fn least_squares(
    e: &mut Engine,
    out: Ptr,
    last: i32,
    degree: i32,
    controls: Ptr,
    knots: Ptr,
    count: i32,
    points: Ptr,
    parameters: Ptr,
    tolerance: f32,
    margin: f32,
) -> Ptr {
    e.with_stack(0x500, |e, frame| {
        let f = frame.addr() + 0x334;
        e.mem.set_u8(out.addr(), 0);
        if last > count {
            return out;
        }
        let system = Ptr::new(f + 0x70);
        let rhs = Ptr::new(f + 0x4c);
        let solution = Ptr::new(f + 0x34);
        let residual = Ptr::new(f + 0x100);
        let candidate = Ptr::new(f + 0x1c);
        let status = Ptr::new(f + 0x13);
        let end = last + degree + 1;
        let rows = count - 1;
        let cols = last - 1;
        typed_call!(
            FAMILY,
            0x00e5_8b50,
            matrix::new_sparse(e, system, rows as u32, cols as u32)
        );
        for i in 1..count {
            let u = value(e, parameters, i);
            for j in 1..last {
                let weight = coefficient(e, degree, end, knots, j, u);
                typed_call!(
                    FAMILY,
                    0x00e5_8c30,
                    matrix::append_sparse(e, system, (i - 1) as u32, (j - 1) as u32, weight)
                );
            }
        }
        typed_call!(FAMILY, 0x00e5_8cf0, matrix::filled(e, rhs, cols, 4, 0));
        allocate(e, residual, count + 1, 16, f + 0x30);
        for i in 0..=count {
            zero(e, point(e, residual, i));
        }
        zero(e, Ptr::new(f + 0x60));
        copy(e, point(e, residual, count), Ptr::new(f + 0x60));
        copy(e, point(e, residual, 0), point(e, residual, count));
        for i in 1..count {
            let u = value(e, parameters, i);
            let b = coefficient(e, degree, end, knots, last, u);
            let right = scale(e, Ptr::new(f + 0x60), b, point(e, points, count));
            let a = coefficient(e, degree, end, knots, 0, u);
            let left = scale(e, Ptr::new(f + 0xbc), a, point(e, points, 0));
            let src = point(e, points, i);
            let first = typed_call!(
                FAMILY,
                0x00e5_32b0,
                vector::vector_difference_into_a_result(e, src, Ptr::new(f + 0x9c), left)
            );
            let diff = typed_call!(
                FAMILY,
                0x00e5_32b0,
                vector::vector_difference_into_a_result(e, first, Ptr::new(f + 0xac), right)
            );
            copy(e, point(e, residual, i), diff);
        }
        for j in 1..last {
            let total = Ptr::new(f + 0x60);
            zero(e, total);
            for i in 1..count {
                let u = value(e, parameters, i);
                let weight = coefficient(e, degree, end, knots, j, u);
                let term = scale(e, Ptr::new(f + 0x9c), weight, point(e, residual, i));
                typed_call!(FAMILY, 0x00e5_31a0, vector::add_components(e, total, term));
            }
            for lane in 0..4 {
                let p = typed_call!(
                    FAMILY,
                    0x00e5_3590,
                    vector::component_address(e, total, lane)
                );
                let dst = cell(e, rhs, j - 1, lane);
                e.mem.set_f32(dst.addr(), havok::quiet(e.mem.f32(p.addr())));
            }
        }
        let checked = typed_call!(
            FAMILY,
            0x00e5_7490,
            spline_arrays::spans_covered(
                e, status, last, degree, knots, count, parameters, tolerance
            )
        );
        if e.mem.u8(checked.addr()) != 0 {
            let width = (typed_call!(FAMILY, 0x00e5_87a0, matrix::columns(e, rhs)) as i32);
            let height = e.call(0x00cc_0760, &args![rhs]).i32();
            typed_call!(
                FAMILY,
                0x00e5_8d90,
                matrix::unfilled(e, solution, height, width)
            );
            let mut i = 0;
            let mut rows = e.call(0x00cc_0760, &args![solution]).i32();
            let mut lanes = if rows > 0 {
                typed_call!(FAMILY, 0x00e5_87a0, matrix::columns(e, solution)) as i32
            } else {
                0
            };
            while i < rows {
                let mut lane = 0;
                while lane < lanes {
                    let src = point(e, points, i + 1);
                    let x = typed_call!(FAMILY, 0x00e5_3580, vector::component_value(e, src, lane));
                    let dst = cell(e, solution, i, lane);
                    e.mem.set_f32(dst.addr(), x);
                    lane += 1;
                    lanes = typed_call!(FAMILY, 0x00e5_87a0, matrix::columns(e, solution)) as i32;
                }
                i += 1;
                rows = e.call(0x00cc_0760, &args![solution]).i32();
            }
            typed_call!(
                FAMILY,
                0x00e5_90f0,
                matrix::solve_columns(e, status, system, solution, rhs, 50, tolerance)
            );
            if e.mem.u8(status.addr()) != 0 {
                e.mem.set_u32(candidate.addr(), 0);
                e.mem.set_u32(candidate.addr() + 4, 0);
                e.mem.set_u32(candidate.addr() + 8, 0x8000_0000);
                resize_controls(e, candidate, last + 1);
                for (dst, src) in [(0, 0), (last, count)] {
                    copy(e, point(e, candidate, dst), point(e, points, src));
                }
                for i in 1..last {
                    let dst = point(e, candidate, i);
                    for lane in 0..4 {
                        let source = cell(e, solution, i - 1, lane);
                        let component = typed_call!(
                            FAMILY,
                            0x00e5_3590,
                            vector::component_address(e, dst, lane)
                        );
                        e.mem
                            .set_f32(component.addr(), havok::quiet(e.mem.f32(source.addr())));
                    }
                }
                let ok = typed_call!(
                    FAMILY,
                    0x00e5_5080,
                    spline_distance::uniform(
                        e, status, last, degree, candidate, knots, count, points, parameters,
                        margin
                    )
                );
                if e.mem.u8(ok.addr()) != 0 {
                    swap(e, controls, candidate);
                    e.mem.set_u8(out.addr(), 1);
                }
                release(e, candidate, 16);
            }
            empty_matrix(e, solution);
        }
        release(e, residual, 16);
        empty_matrix(e, rhs);
        typed_call!(FAMILY, 0x00e5_8b90, matrix::clear_sparse(e, system));
        out
    })
}
// Typed from 00e56a00
#[allow(clippy::too_many_arguments)]
pub fn reduce(
    e: &mut Engine,
    last: Ptr,
    degree: i32,
    knots: Ptr,
    controls: Ptr,
    count: i32,
    parameters: Ptr,
    distances: Ptr,
    tolerance: f32,
    _unused: u32,
) -> i32 {
    e.with_stack(0x500, |e, frame| {
        let f = frame.addr() + 0x370;
        let original = e.mem.i32(last.addr());
        let mut n = original;
        let mut end = n + degree + 1;
        let errors = Ptr::new(f + 0x78);
        let mut work = [
            Ptr::new(f + 0x60),
            Ptr::new(f + 0x50),
            Ptr::new(f + 0x20),
            Ptr::new(f + 0x10),
        ];
        allocate(e, errors, end + 1, 4, f + 0x34);
        for j in 0..=end {
            e.mem.set_u32(at(e, errors, j), 0x7f7f_ffee);
        }
        for (a, offset) in work.iter_mut().zip([0x38, 0x3c, 0x40, 0x44]) {
            allocate(e, *a, count + 1, 4, f + offset);
        }
        let candidate = work[1];
        typed_call!(
            FAMILY,
            0x00e5_55f0,
            spline_removal::errors(e, n, degree, knots, controls, errors, degree + 1, n)
        );
        loop {
            let index = typed_call!(
                FAMILY,
                0x00e5_4930,
                knot_search::minimum_index(e, errors, end + 1)
            );
            let mult = typed_call!(
                FAMILY,
                0x00e5_47d0,
                knot_search::multiplicity(e, index, end, knots)
            );
            let error = value(e, errors, index);
            if wide(error) == e.mem.f64(0x0104_e138)
                || error.to_bits() == 0x7f7f_ffee
                || end <= 2 * degree + 1
            {
                break;
            }
            let parity = degree + mult;
            let mid = index - parity / 2;
            let left = wide(value(e, knots, mid));
            let right = wide(value(e, knots, mid + degree + 1));
            let u = value(e, knots, index);
            let alpha = if parity % 2 == 0 {
                0.0
            } else {
                stored(x87_div(x87_sub(wide(u), left), x87_sub(right, left)))
            };
            let start = typed_call!(
                FAMILY,
                0x00e5_4750,
                knot_search::lower_bound(e, stored(left), parameters, count)
            );
            let stop = typed_call!(
                FAMILY,
                0x00e5_4750,
                knot_search::lower_bound(e, stored(right), parameters, count)
            );
            let mut maximum = 0.0f32;
            for i in start..stop {
                let parameter = value(e, parameters, i);
                let weight = coefficient(e, degree, end, knots, mid, parameter);
                let increment = stored(x87_mul(
                    x87_mul(wide(error), x87_sub(1.0, wide(alpha))),
                    wide(weight),
                ));
                let next = stored(x87_add(wide(increment), wide(value(e, distances, i))));
                set(e, work[0], i, increment);
                set(e, candidate, i, next);
                if next > maximum {
                    maximum = next;
                }
            }
            if maximum > tolerance {
                e.mem.set_u32(at(e, errors, index), 0x7f7f_ffee);
                continue;
            }
            let limit = e.mem.f32(0x010e_c990);
            let removed = typed_call!(
                FAMILY,
                0x00e5_56f0,
                spline_removal::remove(e, n, degree, knots, controls, u, index, mult, 1, limit)
            );
            if removed == 0 {
                e.mem.set_u32(at(e, errors, index), 0x7f7f_ffee);
                continue;
            }
            for i in start..stop {
                set(e, distances, i, value(e, candidate, i));
            }
            typed_call!(
                FAMILY,
                0x00e5_4c10,
                vector::remove_a_word_from_an_array(e, index, errors)
            );
            end -= 1;
            n -= 1;
            e.mem.set_u32(last.addr(), n as u32);
            e.mem.set_u32(knots.addr() + 4, (end + 1) as u32);
            let first = typed_call!(
                FAMILY,
                0x00e5_4bd0,
                vector::next_changed_knot(e, (index - degree).max(degree + 1), knots, end)
            );
            let upper = typed_call!(
                FAMILY,
                0x00e5_4bd0,
                vector::next_changed_knot(e, (index + degree).min(n), knots, end)
            );
            typed_call!(
                FAMILY,
                0x00e5_55f0,
                spline_removal::errors(e, n, degree, knots, controls, errors, first, upper.min(n))
            );
        }
        for a in work.into_iter().rev() {
            release(e, a, 4);
        }
        release(e, errors, 4);
        original - n
    })
}
// Typed from 00e57d60
#[allow(clippy::too_many_arguments)]
pub fn fit(
    e: &mut Engine,
    last: i32,
    points: Ptr,
    parameters: Ptr,
    search: u8,
    max_degree: i32,
    tolerance: f32,
    last_out: Ptr,
    knots_out: Ptr,
    controls_out: Ptr,
) {
    e.with_stack(0x400, |e, frame| {
        let f = frame.addr() + 0x2d4;
        let distances = Ptr::new(f + 0x20);
        let status = Ptr::new(f + 0x48);
        e.mem.set_u32(last_out.addr(), last as u32);
        resize(e, knots_out, last + 3, 4);
        resize_controls(e, controls_out, last + 1);
        set(e, knots_out, 0, value(e, parameters, 0));
        set(e, knots_out, last + 2, value(e, parameters, last));
        for i in 0..=last {
            set(e, knots_out, i + 1, value(e, parameters, i));
            copy(e, point(e, controls_out, i), point(e, points, i));
        }
        allocate(e, distances, last + 1, 4, f + 0x48);
        for i in 0..=last {
            set(e, distances, i, 0.0);
        }
        for degree in 1..=max_degree {
            let removed = typed_call!(
                FAMILY,
                0x00e5_6a00,
                reduce(
                    e,
                    last_out,
                    degree,
                    knots_out,
                    controls_out,
                    last,
                    parameters,
                    distances,
                    tolerance,
                    points.addr()
                )
            );
            let current = e.mem.i32(last_out.addr());
            let next = if degree == max_degree {
                if removed == 0 {
                    break;
                }
                degree
            } else {
                let extra = typed_call!(
                    FAMILY,
                    0x00e5_7210,
                    spline_arrays::repeat_knots(e, knots_out, current + degree + 1)
                );
                let elevated = current + extra + 1;
                e.mem.set_u32(last_out.addr(), elevated as u32);
                resize_controls(e, controls_out, elevated + 1);
                degree + 1
            };
            let n = e.mem.i32(last_out.addr());
            let margin = e.mem.f32(0x0107_18c0);
            typed_call!(
                FAMILY,
                0x00e5_7620,
                least_squares(
                    e,
                    status,
                    n,
                    next,
                    controls_out,
                    knots_out,
                    last,
                    points,
                    parameters,
                    margin,
                    tolerance
                )
            );
            if degree != max_degree && e.mem.u8(status.addr()) == 0 {
                let removed = typed_call!(
                    FAMILY,
                    0x00e5_7370,
                    spline_arrays::compact_knots(e, knots_out, n + next)
                );
                let restored = n - removed - 1;
                e.mem.set_u32(last_out.addr(), restored as u32);
                resize_controls(e, controls_out, restored + 1);
                typed_call!(
                    FAMILY,
                    0x00e5_5cf0,
                    elevate(e, last_out, degree, knots_out, controls_out, 1)
                );
            }
            let eps = e.mem.f32(0x0109_59f4);
            let n = e.mem.i32(last_out.addr());
            typed_call!(
                FAMILY,
                0x00e5_4fa0,
                spline_distance::distances(
                    e,
                    last,
                    points,
                    n,
                    next,
                    knots_out,
                    controls_out,
                    distances,
                    parameters,
                    100,
                    10,
                    eps,
                    eps,
                    search
                )
            );
            if degree == max_degree {
                typed_call!(
                    FAMILY,
                    0x00e5_6a00,
                    reduce(
                        e,
                        last_out,
                        degree,
                        knots_out,
                        controls_out,
                        last,
                        parameters,
                        distances,
                        tolerance,
                        points.addr()
                    )
                );
            }
        }
        release(e, distances, 4);
    })
}
fn binomial(e: &mut Engine, n: i32, k: i32) -> f64 {
    f64::from(typed_call!(
        FAMILY,
        0x00e5_3130,
        havok::sweep_ops::support_114_binomial_coefficient::binomial_coefficient(e, n, k)
    ))
}
fn blend(
    e: &mut Engine,
    [tmp, second, sum_out]: [u32; 3],
    dst: Ptr,
    left: Ptr,
    right: Ptr,
    weight: f32,
) {
    let b = scale(e, Ptr::new(tmp), stored(x87_sub(1.0, wide(weight))), right);
    let a = scale(e, Ptr::new(second), weight, left);
    let sum = typed_call!(
        FAMILY,
        0x00e5_3260,
        vector::vector_sum_into_a_result(e, a, Ptr::new(sum_out), b)
    );
    copy(e, dst, sum);
}
fn ratio(a: f32, b: f32, c: f32) -> f32 {
    stored(x87_div(
        x87_sub(wide(a), wide(b)),
        x87_sub(wide(c), wide(b)),
    ))
}
// Typed from 00e55cf0
#[allow(clippy::explicit_counter_loop)]
pub fn elevate(e: &mut Engine, last: Ptr, degree: i32, knots: Ptr, controls: Ptr, times: i32) {
    if times == 0 {
        return;
    }
    e.with_stack(0xb00, |e, frame| {
        let f = frame.addr() + 0x780;
        let n = e.mem.i32(last.addr());
        let m = n + degree + 1;
        let higher = degree + times;
        let block = |offset: u32, i: i32| Ptr::new(f + offset + (i as u32) * 16);
        let segment = |i| block(0xd0, i);
        let elevated = |i| block(0x1f0, i);
        let pending = |i| block(0x240, i);
        for offset in [0xd0, 0x1f0, 0x240] {
            for j in 0..4 {
                zero(e, block(offset, j));
            }
        }
        let distinct = typed_call!(
            FAMILY,
            0x00e5_4840,
            knot_search::distinct_count(e, knots, m)
        );
        let new_n = n + (distinct - 1) * times;
        let new_knots = Ptr::new(f + 0x74);
        let new_controls = Ptr::new(f + 0x68);
        allocate(e, new_knots, new_n + higher + 2, 4, f + 0x28);
        allocate(e, new_controls, new_n + 1, 16, f + 0x28);
        for i in 0..=new_n {
            zero(e, point(e, new_controls, i));
        }
        let coeff = |i: i32, j: i32| f + 0x90 + ((4 * i + j) as u32) * 4;
        e.mem.set_f32(coeff(0, 0), 1.0);
        e.mem.set_f32(coeff(higher, degree), 1.0);
        for i in 1..=higher / 2 {
            let inv = x87_div(1.0, binomial(e, higher, i));
            for j in (i - times).max(0)..=degree.min(i) {
                let x = binomial(e, degree, j);
                let y = binomial(e, times, i - j);
                e.mem
                    .set_f32(coeff(i, j), stored(x87_mul(x87_mul(inv, x), y)));
            }
        }
        for i in higher / 2 + 1..higher {
            for j in (i - times).max(0)..=degree.min(i) {
                e.mem
                    .set_f32(coeff(i, j), e.mem.f32(coeff(higher - i, degree - j)));
            }
        }
        let mut first = degree;
        let mut next = degree + 1;
        let mut start = value(e, knots, 0);
        let mut output = 1;
        let mut knot_index = higher + 1;
        let mut remaining = -1;
        copy(e, point(e, new_controls, 0), point(e, controls, 0));
        for i in 0..=higher {
            set(e, new_knots, i, start);
        }
        for i in 0..=degree {
            copy(e, segment(i), point(e, controls, i));
        }
        while next < m {
            let begin = next;
            while next < m && value(e, knots, next) == value(e, knots, next + 1) {
                next += 1;
            }
            let multiplicity = next - begin + 1;
            let previous = remaining;
            remaining = degree - multiplicity;
            let end = value(e, knots, next);
            let low = if previous > 0 { (previous + 2) / 2 } else { 1 };
            let high = if remaining > 0 {
                higher - (remaining + 1) / 2
            } else {
                higher
            };
            // Insert the end knot until this span is a Bezier segment.
            for pass in 1..=remaining {
                let save = remaining - pass;
                for k in (multiplicity + pass..=degree).rev() {
                    let alpha = ratio(end, start, value(e, knots, first + k - pass + 1));
                    blend(
                        e,
                        [f + 0x1a0, f + 0x1d0, f + 0x1b0],
                        segment(k),
                        segment(k),
                        segment(k - 1),
                        alpha,
                    );
                }
                copy(e, pending(save), segment(degree));
            }
            for i in low..=higher {
                zero(e, Ptr::new(f + 0x110));
                copy(e, elevated(i), Ptr::new(f + 0x110));
                for j in (i - times).max(0)..=degree.min(i) {
                    let term = scale(e, Ptr::new(f + 0x140), e.mem.f32(coeff(i, j)), segment(j));
                    let sum = typed_call!(
                        FAMILY,
                        0x00e5_3260,
                        vector::vector_sum_into_a_result(e, elevated(i), Ptr::new(f + 0x1e0), term)
                    );
                    copy(e, elevated(i), sum);
                }
            }
            // Reconcile extra insertions across the join with the preceding span.
            if previous > 1 {
                let mut left = knot_index - 2;
                let mut right = knot_index;
                let beta = ratio(value(e, new_knots, knot_index - 1), end, start);
                for pass in 1..previous {
                    let mut i = left;
                    let mut j = right;
                    let mut k = j - knot_index + 1;
                    while j - i > pass {
                        if i < output {
                            let alpha = ratio(end, value(e, new_knots, i), start);
                            let dst = point(e, new_controls, i);
                            blend(
                                e,
                                [f + 0x160, f + 0x180, f + 0x1c0],
                                dst,
                                dst,
                                point(e, new_controls, i - 1),
                                alpha,
                            );
                        }
                        if j >= low {
                            let gamma = if j - pass <= knot_index - higher + previous {
                                ratio(value(e, new_knots, j - pass), end, start)
                            } else {
                                beta
                            };
                            blend(
                                e,
                                [f + 0x150, f + 0x190, f + 0x170],
                                elevated(k),
                                elevated(k),
                                elevated(k + 1),
                                gamma,
                            );
                        }
                        i += 1;
                        j -= 1;
                        k -= 1;
                    }
                    left -= 1;
                    right += 1;
                }
            }
            if first != degree {
                for _ in 0..higher - previous {
                    set(e, new_knots, knot_index, start);
                    knot_index += 1;
                }
            }
            for j in low..=high {
                copy(e, point(e, new_controls, output), elevated(j));
                output += 1;
            }
            if next < m {
                for j in 0..remaining {
                    copy(e, segment(j), pending(j));
                }
                for j in remaining..=degree {
                    copy(e, segment(j), point(e, controls, next - degree + j));
                }
                first = next;
                next += 1;
                start = end;
            } else {
                for i in 0..=higher {
                    set(e, new_knots, knot_index + i, end);
                }
            }
        }
        swap(e, controls, new_controls);
        swap(e, new_knots, knots);
        e.mem.set_u32(last.addr(), new_n as u32);
        release(e, new_controls, 16);
        release(e, new_knots, 4);
    })
}
