use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LINE_EPSILON: u32 = 0x010c_b420;
type Vec4 = [f32; 4];
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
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
const EPSILON: u32 = 0x0104_da4c;
const ONE: u32 = 0x0101_2070;
const ONE_THOUSANDTH: u32 = 0x0101_6978;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(vmul(a, b))
}
fn reciprocal(value: f32) -> f32 {
    crate::native::to_float(1.0 / f64::from(value))
}
fn scale(s: f32, v: Vec4) -> Vec4 {
    v.map(|x| s * x)
}
fn square_root(e: &mut Engine, value: f32) -> f32 {
    crate::native::to_float(e.call(SQUARE_ROOT, &args![f64::from(value)]).f64())
}
fn vadd(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn vmul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn vsub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn yzx(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn zxy(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}
const SQUARE_ROOT: u32 = 0x00ec_6040;
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn entry_word(e: &Engine, context: u32, entry: u32, word: u32) -> u32 {
    e.mem.u32(context + 12 * entry + 4 * word)
}
fn mark_vertex(e: &mut Engine, context: u32, vertex: u32, value: u32) {
    let input = e.mem.u32(context + 0x38);
    let output = e.mem.u32(context + 0x3c);
    let index = (vertex.wrapping_sub(e.mem.u32(input + 0x48)) as i32) >> 6;
    let slot = (index as u32)
        .wrapping_shl(4)
        .wrapping_add(e.mem.u32(output + 0x24))
        .wrapping_add(0xc);
    e.mem.set_u32(slot, value);
}
fn ptr(addr: u32) -> Ptr {
    Ptr::new(addr)
}
// Typed from 00d231b0
pub fn closest_line_points(
    e: &mut Engine,
    from: Ptr,
    direction: Ptr,
    other_from: Ptr,
    other_direction: Ptr,
    out: Ptr,
) -> bool {
    // The SSE parts with the SSE NaN rules (the destination operand first), the x87 parts
    // with the x87 choice of NaN; `rounded` is a store to a scratch float.
    use engine_core::sse::{add, addps, mulps, subps};
    let dot = |a: Vec4, b: Vec4| {
        let products = mulps(a, b);
        add(products[2], add(products[1], products[0]))
    };
    let fadd = |a: f64, b: f64| rounded(a + b);
    let fsub = |a: f64, b: f64| rounded(a - b);
    let fmul = |a: f64, b: f64| rounded(a * b);
    let fdiv = |a: f64, b: f64| rounded(a / b);
    let stored = |value: f64| f32::from_bits(store_float(value));
    let wide = |value: f32| f64::from(value);
    let p1 = load_vec(e, from.addr());
    let d1 = load_vec(e, direction.addr());
    let p2 = load_vec(e, other_from.addr());
    let d2 = load_vec(e, other_direction.addr());
    let d12 = dot(d2, d1);
    let offset = subps(p2, p1);
    let along_first = dot(d1, offset);
    let along_second = dot(d2, offset);
    let first_squared = dot(d1, d1);
    let second_squared = dot(d2, d2);
    let product = fmul(wide(second_squared), wide(first_squared));
    let d12_squared = fmul(wide(d12), wide(d12));
    let denominator = stored(fsub(product, d12_squared));
    let product_stored = stored(product);
    let sum = fadd(d12_squared, wide(product_stored.abs()));
    let threshold = stored(fmul(sum, e.mem.f64(LINE_EPSILON)));
    let parallel = !(threshold)
        .partial_cmp(&(denominator.abs()))
        .is_some_and(|order| order.is_lt());
    let s = if parallel {
        0.0
    } else {
        let numerator = fsub(
            fmul(wide(second_squared), wide(along_first)),
            fmul(wide(along_second), wide(d12)),
        );
        stored(fdiv(numerator, wide(denominator)))
    };
    let shifted = fsub(fmul(wide(d12), wide(s)), wide(along_second));
    let t = stored(fdiv(shifted, wide(second_squared)));
    let point1 = addps(mulps([s; 4], d1), p1);
    let point2 = addps(mulps([t; 4], d2), p2);
    let distance = dot(subps(point1, point2), subps(point1, point2));
    let out = out.addr();
    e.mem.set_f32(out, x87_quiet(distance));
    store_vec(e, out + 0x10, point1);
    store_vec(e, out + 0x20, point2);
    e.mem.set_f32(out + 4, s);
    e.mem.set_f32(out + 8, t);
    parallel
}

// Typed from 00d234e0
pub fn project_onto_plane(e: &mut Engine, shape: Ptr, point: Ptr, out: Ptr, context: Ptr) {
    let shape = shape.addr();
    let out = out.addr();
    let axis = load_vec(e, shape);
    let origin = load_vec(e, shape + 0x10);
    let radius = x87_quiet(e.mem.f32(shape + 0x20));
    let blend = x87_quiet(e.mem.f32(shape + 0x2c));
    let input = e.mem.u32(context.addr() + 0x38);
    let query = load_vec(e, point.addr());
    let offset = vsub(query, origin);
    let along = dot3(axis, offset);
    let offset_squared = dot3(offset, offset);
    let mut perpendicular = vsub(offset, scale(along, axis));
    let along_squared = along * along;
    let direction = load_vec(e, input + 0x30);
    let side = dot3(direction, perpendicular);
    let margin_slot = if 0.0 < side { 0x24 } else { 0x28 };
    let margin = x87_quiet(e.mem.f32(shape + margin_slot));
    let radius_squared = crate::native::to_float(f64::from(radius) * f64::from(radius));
    if 0.0 < margin {
        let cross = vsub(
            vmul(zxy(axis), yzx(direction)),
            vmul(yzx(axis), zxy(direction)),
        );
        let cross_squared = dot3(cross, cross);
        let mut unit = [0.0; 4];
        let mut hit = 0.0_f32;
        if cross_squared > e.mem.f32(EPSILON) {
            let length = square_root(e, cross_squared);
            unit = scale(reciprocal(length), cross);
            hit = dot3(unit, perpendicular);
            let bound = f64::from(radius_squared) * f64::from(along_squared);
            let hit_squared = crate::native::to_float(f64::from(hit) * f64::from(hit));
            if f64::from(hit_squared) <= bound {
                perpendicular = vsub(perpendicular, scale(hit, unit));
                hit = 0.0;
            }
        }
        let reach = f64::from(margin) + f64::from(radius);
        let reach_squared = crate::native::to_float(reach * reach);
        let limit = f64::from(reach_squared) * f64::from(along_squared);
        let slack = crate::native::to_float(
            (f64::from(offset_squared) - f64::from(hit) * f64::from(hit))
                - f64::from(along_squared),
        );
        if f64::from(slack) <= limit {
            if hit == 0.0 {
                copy_vec(e, shape + 0x10, out);
                return;
            }
            perpendicular = scale(hit, unit);
        }
    } else {
        let bound = (f64::from(radius_squared) + e.mem.f64(ONE)) * f64::from(along_squared);
        if f64::from(offset_squared) <= bound {
            copy_vec(e, shape + 0x10, out);
            return;
        }
    }
    if 1.0 > blend {
        let perpendicular_squared = dot3(perpendicular, perpendicular);
        if perpendicular_squared >= e.mem.f32(EPSILON)
            && e.mem.f64(ONE_THOUSANDTH) * f64::from(offset_squared)
                < f64::from(perpendicular_squared)
        {
            let ratio = crate::native::to_float(
                f64::from(offset_squared) / f64::from(perpendicular_squared),
            );
            let root = square_root(e, ratio);
            let weight = crate::native::to_float(
                f64::from(blend) + (1.0 - f64::from(blend)) * f64::from(root),
            );
            let scaled = scale(weight, perpendicular);
            let along_scaled = dot3(axis, scaled);
            let result = vadd(origin, vsub(scaled, scale(along_scaled, axis)));
            store_vec(e, out, result);
            return;
        }
    }
    store_vec(e, out, vadd(origin, perpendicular));
}

// Typed from 00d23ca0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn intersect_three_planes(
    e: &mut Engine,
    context: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    sort: u32,
    point: Ptr,
    out: Ptr,
) {
    let ctx = context.addr();
    let (mut v1, mut v2, mut v3) = (first.addr(), second.addr(), third.addr());
    let a0 = load_vec(e, v1);
    let b0 = load_vec(e, v2);
    let c0 = load_vec(e, v3);
    let cross23 = vsub(vmul(zxy(c0), yzx(b0)), vmul(yzx(c0), zxy(b0)));
    let cross12 = vsub(vmul(yzx(a0), zxy(b0)), vmul(zxy(a0), yzx(b0)));
    let cross31 = vsub(vmul(zxy(a0), yzx(c0)), vmul(yzx(a0), zxy(c0)));
    let determinant = dot3(a0, cross23);
    if !(determinant.abs())
        .partial_cmp(&(e.mem.f32(EPSILON)))
        .is_some_and(|order| order.is_lt())
    {
        let offset3 = dot3(load_vec(e, v3 + 0x10), c0);
        let offset2 = dot3(load_vec(e, v2 + 0x10), b0);
        let offset1 = dot3(load_vec(e, v1 + 0x10), a0);
        let inverse = reciprocal(determinant);
        let sum = vadd(
            vadd(scale(offset2, cross31), scale(offset1, cross23)),
            scale(offset3, cross12),
        );
        let solution = scale(inverse, sum);
        let input = e.mem.u32(ctx + 0x38);
        let tolerance = load_vec(e, input + 0x20);
        if !(0..3).any(|lane| tolerance[lane] < solution[lane].abs()) {
            store_vec(e, out.addr(), solution);
            return;
        }
    }
    if sort != 0 {
        typed_call!(FAMILY,0x00d2_3380, crate::havok::group_ops::support_92_entries_are_sorted_by_key_then_by_length::entries_are_sorted_by_key_then_by_length(e, context));
        v1 = entry_word(e, ctx, 0, 1);
        v2 = entry_word(e, ctx, 1, 1);
        v3 = entry_word(e, ctx, 2, 1);
    }
    for vertex in [v1, v2, v3] {
        mark_vertex(e, ctx, vertex, 1);
    }
    let count = e.mem.u32(ctx + 0x30);
    typed_call!(FAMILY,0x00d2_3850, crate::havok::group_ops::support_92_entries_are_sorted_by_key_then_by_length::two_planes_meet_in_a_line_and_the_point_is_moved_along_it(e, context, ptr(v1), ptr(v2), point, out));
    if e.mem.u32(ctx + 0x30) == count {
        typed_call!(FAMILY,0x00d2_3850, crate::havok::group_ops::support_92_entries_are_sorted_by_key_then_by_length::two_planes_meet_in_a_line_and_the_point_is_moved_along_it(e, context, ptr(v1), ptr(v3), out, out));
    }
    if e.mem.u32(ctx + 0x30) == count {
        typed_call!(FAMILY,0x00d2_3850, crate::havok::group_ops::support_92_entries_are_sorted_by_key_then_by_length::two_planes_meet_in_a_line_and_the_point_is_moved_along_it(e, context, ptr(v2), ptr(v3), out, out));
    }
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
