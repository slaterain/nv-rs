use super::{load_vec, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const APPEND_POINT: u32 = 0x00df_9c40;
const BEST_OF_TWO: u32 = 0x00df_9ef0;
const ONES: u32 = 0x010e_c7f0;
const ORIGIN_POINT: u32 = 0x0126_7e30;
const TINY: u32 = 0x010c_9300;
const TRIANGLE_WEIGHTS: u32 = 0x00cd_7530;
type Vec4 = [f32; 4];
const ZERO_VECTOR: u32 = 0x0126_8380;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn cross(first: Vec4, second: Vec4) -> Vec4 {
    let plus = [
        first[1] * second[2],
        first[2] * second[0],
        first[0] * second[1],
        first[3] * second[3],
    ];
    let minus = [
        first[2] * second[1],
        first[0] * second[2],
        first[1] * second[0],
        first[3] * second[3],
    ];
    zip_with(plus, minus, |a, b| a - b)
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

fn negated(e: &Engine, vector: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        let mask = e
            .mem
            .u32(SIGN_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"));
        f32::from_bits(vector[lane].to_bits() ^ mask)
    })
}
fn perpendicular_axes(edge: Vec4) -> (usize, usize) {
    let mut first = 1usize;
    let mut other = 0usize;
    let mut smallest = edge[0].abs();
    if smallest > edge[1].abs() {
        smallest = edge[1].abs();
        first = 0;
        other = 1;
    }
    let mut second = 2usize;
    if smallest > edge[2].abs() {
        second = other;
    }
    (first, second)
}

fn x87_negated(value: f32) -> f32 {
    f32::from_bits(x87_quiet_bits(value.to_bits()) ^ 0x8000_0000)
}

const HALF: u32 = 0x0101_6248;
const SIGN_MASK: u32 = 0x010c_44d0;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
// Typed from 00df9fe0
pub fn more_than_four_points_end_the_round_with_status_three(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    status: Ptr,
) -> bool {
    let t = this.addr();
    let count = e.mem.u32(t + 0x6c);
    let mut step = match count {
        0 => Step::Origin,
        1 => Step::Point,
        2 => Step::Segment,
        3 => Step::Triangle,
        4 => Step::Tetrahedron,
        _ => {
            e.mem.set_u32(status.addr(), 3);
            return true;
        }
    };
    e.with_stack(0x140, |e, frame| {
        let base = frame.addr();
        let mut stage = -1i32;
        let epsilon = e.mem.f32(t + 0x50);
        loop {
            let points = e.mem.u32(t + 0x68);
            match step {
                Step::Tetrahedron => {
                    let v0 = load_vec(e, points);
                    let v1 = load_vec(e, points + 0x10);
                    let v2 = load_vec(e, points + 0x20);
                    let v3 = load_vec(e, points + 0x30);
                    let normal = cross(
                        zip_with(v0, v1, |x, y| x - y),
                        zip_with(v1, v2, |x, y| x - y),
                    );
                    store_vec(e, base + 0x70, normal);
                    let norm_squared = sum3(zip_with(normal, normal, |x, y| x * y));
                    let side = sum3(zip_with(zip_with(v3, v0, |x, y| x - y), normal, |x, y| {
                        x * y
                    }));
                    let bound = crate::native::to_float(epsilon as f64 * norm_squared as f64);
                    let accepted = bound as f64 >= side as f64 * side as f64;
                    if !accepted {
                        e.mem.set_u32(status.addr(), 0);
                        return false;
                    }
                    if stage >= 3 {
                        e.mem.set_u32(status.addr(), 3);
                        return true;
                    }
                    e.mem.set_u32(t + 0x6c, 3);
                    step = Step::Triangle;
                }
                Step::Triangle => {
                    let v0 = load_vec(e, points);
                    let v1 = load_vec(e, points + 0x10);
                    let v2 = load_vec(e, points + 0x20);
                    let normal = cross(
                        zip_with(v0, v1, |x, y| x - y),
                        zip_with(v1, v2, |x, y| x - y),
                    );
                    let norm_squared = sum3(zip_with(normal, normal, |x, y| x * y));
                    if norm_squared == 0.0 {
                        if stage >= 2 {
                            step = Step::TriangleDegenerate;
                        } else {
                            e.mem.set_u32(t + 0x6c, 2);
                            step = Step::Segment;
                        }
                    } else {
                        step = Step::TriangleSolid;
                    }
                }
                Step::TriangleSolid => {
                    let v0 = load_vec(e, points);
                    let v1 = load_vec(e, points + 0x10);
                    let v2 = load_vec(e, points + 0x20);
                    let normal = cross(
                        zip_with(v0, v1, |x, y| x - y),
                        zip_with(v1, v2, |x, y| x - y),
                    );
                    let norm_squared = sum3(zip_with(normal, normal, |x, y| x * y));
                    let scale = inverse_length(e, norm_squared);
                    let direction: Vec4 = normal.map(|lane| scale * lane);
                    store_vec(e, base + 0x70, direction);
                    stage = 3;
                    e.call(
                        BEST_OF_TWO,
                        &args![this, base + 0x70, points, base + 0x90, base + 0xc],
                    );
                    let best = e.mem.f32(base + 0xc);
                    let tolerance = e.mem.f32(t + 0x40);
                    if tolerance > best {
                        step = Step::TriangleFinal;
                    } else {
                        e.call(APPEND_POINT, &args![this, base + 0x90]);
                        step = Step::Tetrahedron;
                    }
                }
                Step::TriangleFinal => {
                    e.mem.set_f32(out.addr() + 0x20, 0.0);
                    copy_vec(e, base + 0x70, out.addr());
                    let w = e.mem.u32(t + 0x68);
                    e.call(
                        TRIANGLE_WEIGHTS,
                        &args![ORIGIN_POINT, w, w + 0x10, w + 0x20, base + 0x30],
                    );
                    let w0 = e.mem.f32(base + 0x30);
                    let w1 = x87_quiet(e.mem.f32(base + 0x34));
                    let w2 = x87_quiet(e.mem.f32(base + 0x38));
                    let first_points = e.mem.u32(t + 0x60);
                    let a0 = load_vec(e, first_points);
                    let a1 = load_vec(e, first_points + 0x10);
                    let a2 = load_vec(e, first_points + 0x20);
                    let closest: Vec4 =
                        std::array::from_fn(|lane| (w1 * a1[lane] + w0 * a0[lane]) + w2 * a2[lane]);
                    store_vec(e, out.addr() + 0x10, closest);
                    e.mem.set_u32(status.addr(), 0);
                    return true;
                }
                Step::TriangleDegenerate => {
                    e.mem.set_f32(out.addr() + 0x20, 0.0);
                    let v0 = load_vec(e, points);
                    let v1 = load_vec(e, points + 0x10);
                    let edge = zip_with(v0, v1, |x, y| x - y);
                    let (first, second) = perpendicular_axes(edge);
                    let mut perpendicular = [0.0f32; 4];
                    perpendicular[first] = x87_quiet(edge[second]);
                    perpendicular[second] = x87_negated(edge[first]);
                    let sum = sum3(zip_with(perpendicular, perpendicular, |x, y| x * y));
                    let scale = inverse_length(e, sum);
                    let unit: Vec4 = perpendicular.map(|lane| scale * lane);
                    store_vec(e, out.addr(), unit);
                    let norm1 = v0[2].abs() + (v0[1].abs() + v0[0].abs());
                    let tiny: f64 = e.global(TINY);
                    let t_value = crate::native::to_float(norm1 as f64 / (norm1 as f64 + norm1 as f64 + tiny));
                    let ones = load_vec(e, ONES);
                    let first_points = e.mem.u32(t + 0x60);
                    let a0 = load_vec(e, first_points);
                    let a1 = load_vec(e, first_points + 0x10);
                    let closest: Vec4 = std::array::from_fn(|lane| {
                        (ones[lane] - t_value) * a0[lane] + a1[lane] * t_value
                    });
                    store_vec(e, out.addr() + 0x10, closest);
                    e.mem.set_u32(status.addr(), 0);
                    return true;
                }
                Step::Segment => {
                    let v0 = load_vec(e, points);
                    let v1 = load_vec(e, points + 0x10);
                    let edge = zip_with(v0, v1, |x, y| x - y);
                    let length_squared = sum3(zip_with(edge, edge, |x, y| x * y));
                    if epsilon >= length_squared {
                        if stage >= 1 {
                            e.mem.set_u32(status.addr(), 3);
                            return true;
                        }
                        e.mem.set_u32(t + 0x6c, 1);
                        step = Step::Point;
                    } else {
                        step = Step::SegmentLong;
                    }
                }
                Step::SegmentLong => {
                    let v0 = load_vec(e, points);
                    let v1 = load_vec(e, points + 0x10);
                    let edge = zip_with(v0, v1, |x, y| x - y);
                    stage = 2;
                    let (first, second) = perpendicular_axes(edge);
                    let mut perpendicular = [0.0f32; 4];
                    perpendicular[first] = x87_quiet(edge[second]);
                    perpendicular[second] = x87_negated(edge[first]);
                    let crossed = cross(edge, perpendicular);
                    let perpendicular_sum =
                        sum3(zip_with(perpendicular, perpendicular, |x, y| x * y));
                    let perpendicular_scale = inverse_length(e, perpendicular_sum);
                    let unit_perpendicular: Vec4 =
                        perpendicular.map(|lane| perpendicular_scale * lane);
                    store_vec(e, base + 0x20, unit_perpendicular);
                    let crossed_sum = sum3(zip_with(crossed, crossed, |x, y| x * y));
                    let crossed_scale = inverse_length(e, crossed_sum);
                    let unit_crossed: Vec4 = crossed.map(|lane| crossed_scale * lane);
                    store_vec(e, base + 0xf0, unit_crossed);
                    e.call(
                        BEST_OF_TWO,
                        &args![this, base + 0x20, points, base + 0x90, base + 0x60],
                    );
                    let points_again = e.mem.u32(t + 0x68);
                    e.call(
                        BEST_OF_TWO,
                        &args![this, base + 0xf0, points_again, base + 0x100, base + 0x14],
                    );
                    let second_best = e.mem.f32(base + 0x14);
                    let first_best = e.mem.f32(base + 0x60);
                    if second_best < first_best {
                        e.call(APPEND_POINT, &args![this, base + 0x90]);
                    } else {
                        e.call(APPEND_POINT, &args![this, base + 0x100]);
                    }
                    step = Step::Triangle;
                }
                Step::Point => {
                    let v0 = load_vec(e, points);
                    let length_squared = sum3(zip_with(v0, v0, |x, y| x * y));
                    if epsilon >= length_squared {
                        if stage >= 0 {
                            e.mem.set_u32(status.addr(), 3);
                            return true;
                        }
                        e.mem.set_u32(t + 0x6c, 0);
                        step = Step::Origin;
                    } else {
                        step = Step::PointPick;
                    }
                }
                Step::PointPick => {
                    stage = 1;
                    typed_call!(FAMILY,0x00df_9b50, crate::havok::vector_ops::support_102_the_support_point_of_the_difference_uses_both_shapes::the_support_point_of_the_difference_uses_both_shapes(e, this, Ptr::new(points), Ptr::new(base + 0x100)));
                    let v0 = load_vec(e, e.mem.u32(t + 0x68));
                    let first_w = load_vec(e, base + 0x100);
                    let first_difference = zip_with(first_w, v0, |x, y| x - y);
                    let first_distance =
                        sum3(zip_with(first_difference, first_difference, |x, y| x * y));
                    let backwards = negated(e, load_vec(e, e.mem.u32(t + 0x68)));
                    store_vec(e, base + 0xe0, backwards);
                    typed_call!(FAMILY,0x00df_9b50, crate::havok::vector_ops::support_102_the_support_point_of_the_difference_uses_both_shapes::the_support_point_of_the_difference_uses_both_shapes(e, this, Ptr::new(base + 0xe0), Ptr::new(base + 0x90)));
                    let v0_again = load_vec(e, e.mem.u32(t + 0x68));
                    let second_w = load_vec(e, base + 0x90);
                    let second_difference = zip_with(second_w, v0_again, |x, y| x - y);
                    let second_distance =
                        sum3(zip_with(second_difference, second_difference, |x, y| x * y));
                    if second_distance <= first_distance {
                        e.call(APPEND_POINT, &args![this, base + 0x100]);
                    } else {
                        e.call(APPEND_POINT, &args![this, base + 0x90]);
                    }
                    step = Step::Segment;
                }
                Step::Origin => {
                    let direction = load_vec(e, t + 0x30);
                    let length_squared = sum3(zip_with(direction, direction, |x, y| x * y));
                    let backwards = negated(e, direction);
                    store_vec(e, base + 0x80, backwards);
                    if epsilon >= length_squared {
                        copy_vec(e, ZERO_VECTOR, base + 0x80);
                    }
                    typed_call!(FAMILY,0x00df_9b50, crate::havok::vector_ops::support_102_the_support_point_of_the_difference_uses_both_shapes::the_support_point_of_the_difference_uses_both_shapes(e, this, Ptr::new(base + 0x80), Ptr::new(base + 0x90)));
                    e.call(APPEND_POINT, &args![this, base + 0x90]);
                    let v0 = load_vec(e, e.mem.u32(t + 0x68));
                    let origin_distance = sum3(zip_with(v0, v0, |x, y| x * y));
                    if epsilon >= origin_distance {
                        // dfa660: `SQRTSS` in the function itself, then `FLD`/`FSTP`.
                        let root = origin_distance.sqrt();
                        e.mem.set_f32(out.addr() + 0x20, x87_quiet(root));
                        copy_vec(e, base + 0x80, out.addr());
                        copy_vec(e, base + 0xa0, out.addr() + 0x10);
                        e.mem.set_u32(status.addr(), 0);
                        return true;
                    }
                    stage = 0;
                    step = Step::Point;
                }
            }
        }
    })
}

#[derive(Clone, Copy)]
enum Step {
    /// No points.
    Origin,
    /// One point.
    Point,
    /// One point, long enough to search around.
    PointPick,
    /// Two points.
    Segment,
    /// Two points, long enough to search around.
    SegmentLong,
    /// Three points.
    Triangle,
    /// Three points with a normal.
    TriangleSolid,
    /// Three points, the closest point found.
    TriangleFinal,
    /// Three collinear points.
    TriangleDegenerate,
    /// Four points.
    Tetrahedron,
}
