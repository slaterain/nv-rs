//! Cox–de Boor evaluation with single precision storage between recurrence steps.
use crate::havok::{self, spatial_ops::support_114_vector_copy as vector, FAMILY};
use engine_core::{
    prelude::*,
    typed_call,
    x87::{x87_add, x87_div, x87_load32, x87_mul, x87_store32, x87_sub},
};
fn wide(v: f32) -> f64 {
    x87_load32(v.to_bits())
}
fn stored(v: f64) -> f32 {
    f32::from_bits(x87_store32(v))
}
fn index(i: i32) -> usize {
    usize::try_from(i).expect("nonnegative spline index")
}
fn at(p: u32, i: i32) -> u32 {
    p.wrapping_add((i as u32).wrapping_mul(4))
}
fn knot(e: &Engine, knots: Ptr, i: i32) -> f64 {
    wide(e.mem.f32(at(e.mem.u32(knots.addr()), i)))
}
fn control(e: &Engine, controls: Ptr, i: i32) -> Ptr {
    Ptr::new(at(e.mem.u32(controls.addr()), i.wrapping_mul(4)))
}
// Typed from 00e538a0
pub fn basis(e: &mut Engine, span: i32, u: f32, degree: i32, knots: Ptr, table: Ptr) {
    let t = table.addr();
    e.mem.set_f32(t, 1.0);
    for j in 1..=degree {
        let mut carry = 0.0;
        for r in 0..j {
            let right = wide(stored(x87_sub(knot(e, knots, span + 1 + r), wide(u))));
            let left = wide(stored(x87_sub(wide(u), knot(e, knots, span + 1 - j + r))));
            let dest = at(t, r);
            let ratio = wide(stored(x87_div(wide(e.mem.f32(dest)), x87_add(right, left))));
            e.mem
                .set_f32(dest, stored(x87_add(carry, x87_mul(right, ratio))));
            carry = wide(stored(x87_mul(left, ratio)));
        }
        e.mem.set_f32(at(t, j), stored(carry));
    }
}
// Typed from 00e53a80
pub fn basis_derivatives(
    e: &mut Engine,
    span: i32,
    u: f32,
    degree: i32,
    derivatives: i32,
    knots: Ptr,
    table: Ptr,
) {
    if degree < 0 {
        return;
    }
    let n = index(degree) + 1;
    // The upper triangle holds basis values. The lower triangle holds knot differences.
    let mut ndu = vec![vec![0.0f32; n]; n];
    ndu[0][0] = 1.0;
    for j in 1..=degree {
        let mut carry = 0.0;
        for r in 0..j {
            let right = wide(stored(x87_sub(knot(e, knots, span + r + 1), wide(u))));
            let left = wide(stored(x87_sub(wide(u), knot(e, knots, span + 1 - j + r))));
            let r = index(r);
            let j = index(j);
            ndu[j][r] = stored(x87_add(right, left));
            let ratio = wide(stored(x87_div(wide(ndu[r][j - 1]), wide(ndu[j][r]))));
            ndu[r][j] = stored(x87_add(carry, x87_mul(right, ratio)));
            carry = wide(stored(x87_mul(left, ratio)));
        }
        ndu[index(j)][index(j)] = stored(carry);
    }
    let order = degree.min(derivatives);
    for r in 0..=degree {
        e.mem
            .set_f32(at(table.addr(), r), ndu[index(r)][index(degree)]);
        let mut previous = vec![0.0f32; n];
        let mut row = vec![0.0f32; n];
        previous[0] = 1.0;
        for k in 1..=order {
            let rk = r - k;
            let pk = degree - k;
            let mut value = 0.0;
            for j in (0.max(-rk))..=k.min(degree - r) {
                let col = index(rk + j);
                let num = if j == 0 {
                    wide(previous[0])
                } else if j == k {
                    -wide(previous[index(j - 1)])
                } else {
                    x87_sub(wide(previous[index(j)]), wide(previous[index(j - 1)]))
                };
                let coefficient = stored(x87_div(num, wide(ndu[index(pk + 1)][col])));
                row[index(j)] = coefficient;
                value = wide(stored(x87_add(
                    value,
                    x87_mul(wide(coefficient), wide(ndu[col][index(pk)])),
                )));
            }
            e.mem.set_f32(at(table.addr(), 4 * k + r), stored(value));
            std::mem::swap(&mut previous, &mut row);
        }
    }
    let mut factor = degree;
    for k in 1..=order {
        for r in 0..=degree {
            let dst = at(table.addr(), 4 * k + r);
            e.mem.set_f32(
                dst,
                stored(x87_mul(wide(e.mem.f32(dst)), f64::from(factor))),
            );
        }
        factor = factor.wrapping_mul(degree - k);
    }
}
// Typed from 00e54110
pub fn single_basis(e: &mut Engine, degree: i32, last: i32, knots: Ptr, index: i32, u: f32) -> f32 {
    let u = wide(u);
    let k = |i| knot(e, knots, i);
    if (index == 0 && u == k(0)) || (index == last - degree - 1 && u == k(last)) {
        return 1.0;
    }
    if degree < 0 || u < k(index) || u >= k(index + degree + 1) {
        return 0.0;
    }
    let mut values: Vec<_> = (0..=degree)
        .map(|i| {
            if u >= k(index + i) && u < k(index + i + 1) {
                1.0f32
            } else {
                0.0
            }
        })
        .collect();
    for order in 1..=degree {
        let mut carry = if values[0] == 0.0 {
            0.0
        } else {
            wide(stored(x87_div(
                x87_mul(x87_sub(u, k(index)), wide(values[0])),
                x87_sub(k(index + order), k(index)),
            )))
        };
        for j in 0..=degree - order {
            let i = (j as u32) as usize;
            if values[i + 1] == 0.0 {
                values[i] = stored(carry);
                carry = 0.0;
            } else {
                let left = k(index + j + 1);
                let right = k(index + j + order + 1);
                let ratio = wide(stored(x87_div(wide(values[i + 1]), x87_sub(right, left))));
                values[i] = stored(x87_add(carry, x87_mul(x87_sub(right, u), ratio)));
                carry = wide(stored(x87_mul(x87_sub(u, left), ratio)));
            }
        }
    }
    values[0]
}
fn find_span(e: &mut Engine, low: i32, degree: i32, u: f32, knots: Ptr) -> i32 {
    typed_call!(
        FAMILY,
        0x00e5_3830,
        havok::agent_ops::support_114_knot_span_search::knot_span_search(e, low, degree, u, knots)
    )
}
fn product(e: &mut Engine, dst: Ptr, weight: f32, point: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e5_33a0,
        vector::scalar_times_vector(e, dst, weight, point)
    )
}
fn zero(e: &mut Engine, tmp: Ptr, dst: Ptr) {
    let src=typed_call!(FAMILY,0x00e5_3160,havok::utility_ops::support_114_vector_set_stores_the_four_components_and_quiets_nans::vector_set_stores_the_four_components_and_quiets_nans(e,tmp,0.0,0.0,0.0,0.0));
    typed_call!(FAMILY, 0x00e5_3180, vector::vector_copy(e, dst, src));
}
// Typed from 00e544c0
#[allow(clippy::too_many_arguments)]
pub fn curve_derivatives(
    e: &mut Engine,
    low: i32,
    degree: i32,
    knots: Ptr,
    controls: Ptr,
    u: f32,
    derivatives: i32,
    result: Ptr,
) {
    e.with_stack(0x500, |e, frame| {
        let work = frame.addr() + 0x388;
        let row = |i| Ptr::new(at(result.addr(), 4 * i));
        let order = degree.min(derivatives);
        for k in order + 1..=derivatives {
            zero(e, Ptr::new(work + 24), row(k));
        }
        let span = find_span(e, low, degree, u, knots);
        let table = Ptr::new(work + 56);
        typed_call!(
            FAMILY,
            0x00e5_3a80,
            basis_derivatives(e, span, u, degree, order, knots, table)
        );
        for k in 0..=order {
            let dst = row(k);
            zero(e, Ptr::new(work + 24), dst);
            for j in 0..=degree {
                let point = control(e, controls, span - degree + j);
                let weight = e.mem.f32(at(table.addr(), 4 * k + j));
                let term = product(e, Ptr::new(work + 40), weight, point);
                typed_call!(FAMILY, 0x00e5_31a0, vector::add_components(e, dst, term));
            }
        }
    })
}
// Typed from 00e54630
pub fn curve_point(
    e: &mut Engine,
    result: Ptr,
    low: i32,
    degree: i32,
    knots: Ptr,
    controls: Ptr,
    u: f32,
) -> Ptr {
    e.with_stack(0x300, |e, frame| {
        let span = find_span(e, low, degree, u, knots);
        let table = Ptr::new(frame.addr() + 0x1e0);
        typed_call!(FAMILY, 0x00e5_38a0, basis(e, span, u, degree, knots, table));
        let start = span - degree;
        let point = control(e, controls, start);
        product(e, result, e.mem.f32(table.addr()), point);
        for j in 1..=degree {
            let point = control(e, controls, start + j);
            let weight = e.mem.f32(at(table.addr(), j));
            let term = product(e, Ptr::new(frame.addr() + 0x1f0), weight, point);
            typed_call!(FAMILY, 0x00e5_31a0, vector::add_components(e, result, term));
        }
        result
    })
}
// Typed from 00e546e0
#[allow(clippy::too_many_arguments)]
pub fn sample_curve(
    e: &mut Engine,
    low: i32,
    degree: i32,
    knots: Ptr,
    controls: Ptr,
    count: i32,
    params: Ptr,
    out: Ptr,
) {
    e.with_stack(0x300, |e, frame| {
        let tmp = Ptr::new(frame.addr() + 0x1f0);
        for i in 0..=count {
            let u = stored(knot(e, params, i));
            let src = typed_call!(
                FAMILY,
                0x00e5_4630,
                curve_point(e, tmp, low, degree, knots, controls, u)
            );
            let dst = control(e, out, i);
            typed_call!(FAMILY, 0x00e5_3180, vector::vector_copy(e, dst, src));
        }
    })
}
