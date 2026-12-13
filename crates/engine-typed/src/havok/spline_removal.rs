//! Reverse knot insertion from both ends of a support interval.
use crate::havok::{
    self,
    spatial_ops::{knot_search, support_114_vector_copy as vector},
    FAMILY,
};
use engine_core::{
    prelude::*,
    typed_call,
    x87::{x87_div, x87_load32, x87_store32, x87_sub},
};
fn wide(v: f32) -> f64 {
    x87_load32(v.to_bits())
}
fn stored(v: f64) -> f32 {
    f32::from_bits(x87_store32(v))
}
fn at(e: &Engine, array: Ptr, index: i32) -> u32 {
    e.mem
        .u32(array.addr())
        .wrapping_add((index as u32).wrapping_mul(4))
}
fn copy(e: &mut Engine, dst: Ptr, src: Ptr) {
    typed_call!(FAMILY, 0x00e5_3180, vector::vector_copy(e, dst, src));
}
fn scale(e: &mut Engine, out: Ptr, alpha: f32, src: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e5_33a0,
        vector::scalar_times_vector(e, out, alpha, src)
    )
}
fn undo(
    e: &mut Engine,
    [tmp, diff, quotient]: [u32; 3],
    dst: Ptr,
    control: Ptr,
    previous: Ptr,
    weight: f32,
    divisor: f32,
) {
    let term = scale(e, Ptr::new(tmp), weight, previous);
    let difference = typed_call!(
        FAMILY,
        0x00e5_32b0,
        vector::vector_difference_into_a_result(e, control, Ptr::new(diff), term)
    );
    let point = typed_call!(
        FAMILY,
        0x00e5_3350,
        vector::vector_over_scalar_into_a_result(e, difference, Ptr::new(quotient), divisor)
    );
    copy(e, dst, point);
}
struct Removal {
    degree: i32,
    knots: Ptr,
    controls: Ptr,
    u: f32,
    index: i32,
    multiplicity: i32,
}
impl Removal {
    fn ratio(&self, e: &Engine, lo: i32, hi: i32) -> f32 {
        let a = wide(e.mem.f32(at(e, self.knots, lo)));
        let b = wide(e.mem.f32(at(e, self.knots, hi)));
        stored(x87_div(x87_sub(wide(self.u), a), x87_sub(b, a)))
    }
    fn point(&self, e: &Engine, i: i32) -> Ptr {
        Ptr::new(at(e, self.controls, i * 4))
    }
    #[allow(clippy::explicit_counter_loop)]
    fn run(
        &self,
        e: &mut Engine,
        frame: u32,
        last: i32,
        times: i32,
        tolerance: Option<f32>,
    ) -> (i32, f32) {
        let trial = tolerance.is_none();
        let table = frame + if trial { 0x360 } else { 0x500 };
        let temp = |j: i32| Ptr::new(table.wrapping_add((j as u32).wrapping_mul(16)));
        for j in 0..7 {
            let v = temp(j);
            typed_call!(FAMILY,0x00e5_3160,havok::utility_ops::support_114_vector_set_stores_the_four_components_and_quiets_nans::vector_set_stores_the_four_components_and_quiets_nans(e,v,0.0,0.0,0.0,0.0));
        }
        let order = self.degree + 1;
        let mut removed = 0;
        let mut error = 0.0;
        let complement = |v| stored(x87_sub(1.0, wide(v)));
        for round in 0..times {
            let first = self.index - self.degree - round;
            let end = self.index - self.multiplicity + round;
            let origin = first - 1;
            copy(e, temp(0), self.point(e, origin));
            copy(e, temp(end + 1 - origin), self.point(e, end + 1));
            let (mut i, mut j) = (first, end);
            while j - i > round {
                let left = self.ratio(e, i, i + order + round);
                let right = self.ratio(e, j - round, j + order);
                undo(
                    e,
                    [
                        table + if trial { 128 } else { 240 },
                        table + if trial { 144 } else { 112 },
                        table + if trial { 112 } else { 192 },
                    ],
                    temp(i - origin),
                    self.point(e, i),
                    temp(i - origin - 1),
                    complement(left),
                    left,
                );
                undo(
                    e,
                    [
                        if trial { table - 32 } else { table + 224 },
                        if trial { table - 16 } else { table + 128 },
                        if trial { table - 48 } else { table + 160 },
                    ],
                    temp(j - origin),
                    self.point(e, j),
                    temp(j - origin + 1),
                    right,
                    complement(right),
                );
                i += 1;
                j -= 1;
            }
            let (a, b) = if j - i < round {
                (temp(i - origin - 1), temp(j - origin + 1))
            } else {
                let alpha = self.ratio(e, i, i + order + round);
                let lower = scale(
                    e,
                    Ptr::new(if trial { table - 16 } else { table + 144 }),
                    complement(alpha),
                    temp(i - origin - 1),
                );
                let upper = scale(
                    e,
                    Ptr::new(if trial { table - 48 } else { table + 208 }),
                    alpha,
                    temp(i - origin + round + 1),
                );
                let blended = typed_call!(
                    FAMILY,
                    0x00e5_3260,
                    vector::vector_sum_into_a_result(
                        e,
                        upper,
                        Ptr::new(if trial { table - 32 } else { table + 176 }),
                        lower
                    )
                );
                (self.point(e, i), blended)
            };
            error = typed_call!(
                FAMILY,
                0x00e5_4ba0,
                vector::distance_with_the_difference_reversed(e, a, b)
            );
            let Some(limit) = tolerance else {
                break;
            };
            if error > limit || error.is_nan() {
                break;
            }
            let (mut i, mut j) = (first, end);
            while j - i > round {
                copy(e, self.point(e, i), temp(i - origin));
                copy(e, self.point(e, j), temp(j - origin));
                i += 1;
                j -= 1;
            }
            removed += 1;
        }
        if removed > 0 {
            for k in self.index + 1..=last + order {
                let value = havok::quiet_bits(e.mem.u32(at(e, self.knots, k)));
                e.mem.set_u32(at(e, self.knots, k - removed), value);
            }
            let middle = (2 * self.index - self.multiplicity - self.degree) / 2;
            let mut dst = middle - (removed - 1) / 2;
            for src in middle + removed / 2 + 1..=last {
                copy(e, self.point(e, dst), self.point(e, src));
                dst += 1;
            }
            let size = e.mem.i32(self.controls.addr() + 4) - removed;
            havok::spline_arrays::resize(e, self.controls, size, 16);
        }
        (removed, error)
    }
}
// Typed from 00e552f0
#[allow(clippy::too_many_arguments)]
pub fn trial(
    e: &mut Engine,
    last: i32,
    degree: i32,
    knots: Ptr,
    controls: Ptr,
    u: f32,
    index: i32,
    multiplicity: i32,
) -> f32 {
    let step = Removal {
        degree,
        knots,
        controls,
        u,
        index,
        multiplicity,
    };
    e.with_stack(0x500, |e, frame| step.run(e, frame.addr(), last, 1, None).1)
}
// Typed from 00e555f0
#[allow(clippy::too_many_arguments)]
pub fn errors(
    e: &mut Engine,
    last: i32,
    degree: i32,
    knots: Ptr,
    controls: Ptr,
    errors: Ptr,
    first: i32,
    last_index: i32,
) {
    e.with_stack(0x200, |e, frame| {
        for i in first..=last_index {
            e.mem.set_u32(at(e, errors, i), 0x7f7f_ffee);
        }
        let end = last + degree + 1;
        for i in first..=last_index {
            let flag = Ptr::new(frame.addr() + 0x118);
            let result = typed_call!(
                FAMILY,
                0x00e5_48f0,
                knot_search::mark_change(e, flag, i, knots, end)
            );
            if e.mem.u8(result.addr()) == 0 {
                continue;
            }
            let mult = typed_call!(
                FAMILY,
                0x00e5_47d0,
                knot_search::multiplicity(e, i, end, knots)
            );
            let u = e.mem.f32(at(e, knots, i));
            let error = typed_call!(
                FAMILY,
                0x00e5_52f0,
                trial(e, last, degree, knots, controls, u, i, mult)
            );
            e.mem.set_f32(at(e, errors, i), error);
        }
    })
}
// Typed from 00e556f0
#[allow(clippy::too_many_arguments)]
pub fn remove(
    e: &mut Engine,
    last: i32,
    degree: i32,
    knots: Ptr,
    controls: Ptr,
    u: f32,
    index: i32,
    multiplicity: i32,
    times: i32,
    tolerance: f32,
) -> i32 {
    let step = Removal {
        degree,
        knots,
        controls,
        u,
        index,
        multiplicity,
    };
    e.with_stack(0x700, |e, frame| {
        step.run(e, frame.addr(), last, times, Some(tolerance)).0
    })
}
