use super::{load_vec, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn should_swap(e: &Engine, anchor: u32, other: u32) -> bool {
    let first = e.mem.u32(anchor + 4);
    let second = e.mem.u32(other + 4);
    let first_key = e.mem.i32(first + 0x30);
    let second_key = e.mem.i32(second + 0x30);
    if first_key < second_key {
        return false;
    }
    if first_key != second_key {
        return true;
    }
    let first_vec = load_vec(e, first + 0x10);
    let second_vec = load_vec(e, second + 0x10);
    let first_length = dot3(first_vec, first_vec);
    let second_length = dot3(second_vec, second_vec);
    !(second_length)
        .partial_cmp(&(first_length))
        .is_some_and(|order| order.is_gt())
}
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(vmul(a, b))
}

type Vec4 = [f32; 4];

fn vmul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

const PLANE_TOLERANCE: u32 = 0x0104_ffb8;
fn vsub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
const EPSILON: u32 = 0x0104_da4c;
const HALF: u32 = 0x0101_1588;
const ONE_THOUSANDTH: u32 = 0x0101_6978;
const ZERO: u32 = 0x0101_2060;
fn project_onto_both(e: &mut Engine, context: Ptr, first: u32, second: u32, point: Ptr, out: Ptr) {
    mark_vertex(e, context.addr(), first, 2);
    mark_vertex(e, context.addr(), second, 2);
    if e.mem.i32(first + 0x30) <= e.mem.i32(second + 0x30) {
        e.call(0x00d2_34e0, &args![ptr(first), point, out, context]);
        e.call(0x00d2_34e0, &args![ptr(second), out, out, context]);
    } else {
        e.call(0x00d2_34e0, &args![ptr(second), point, out, context]);
        e.call(0x00d2_34e0, &args![ptr(first), out, out, context]);
    }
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
fn yzx(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn zxy(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}
const SQUARE_ROOT: u32 = 0x00ec_6040;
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
fn behind_plane(e: &mut Engine, plane: u32, point: u32) -> bool {
    let result = e.mem.alloc(8);
    typed_call!(FAMILY,0x00d2_3480, crate::havok::group_ops::support_92_entries_are_sorted_by_key_then_by_length::point_behind_a_plane_is_flagged(e, ptr(result), ptr(plane), ptr(point))).cast::<()>();
    let behind = e.mem.u8(result) != 0;
    e.mem.free(result);
    behind
}
fn copy_entry(e: &mut Engine, context: u32, from: u32, to: u32) {
    for word in 0..3 {
        let value = entry_word(e, context, from, word);
        e.mem.set_u32(context + 12 * to + 4 * word, value);
    }
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn entry_word(e: &Engine, context: u32, entry: u32, word: u32) -> u32 {
    e.mem.u32(context + 12 * entry + 4 * word)
}
fn solve_three(e: &mut Engine, context: u32, planes: [u32; 3], point: u32, out: u32) {
    e.call(
        0x00d2_3ca0,
        &args![
            ptr(context),
            ptr(planes[0]),
            ptr(planes[1]),
            ptr(planes[2]),
            0,
            ptr(point),
            ptr(out),
        ],
    );
}
fn search(e: &mut Engine, input: u32, output: u32, solver: u32) {
    let mut total = 0.0_f32;
    let mut remaining = x87_quiet(e.mem.f32(input + 0x40));
    copy_vec(e, input + 0x10, output + 0x10);
    copy_vec(e, input, output);
    e.mem.set_u32(solver + 0x30, 0);
    let mut plane_index = 0;
    while plane_index < e.mem.i32(input + 0x4c) {
        let record = e.mem.u32(output + 0x24) + 16 * plane_index as u32;
        e.mem.set_f32(record + 4, 0.0);
        e.mem.set_f32(record + 8, 0.0);
        e.mem.set_u8(record + 1, 0);
        e.mem.set_u8(record, 0);
        e.mem.set_u32(record + 0xc, 0);
        plane_index += 1;
    }

    if remaining < 0.0 || remaining.is_nan() {
        return;
    }
    loop {
        let count = e.mem.i32(solver + 0x30);
        let mut best_index: i32 = -1;
        let mut best_time = remaining;
        let planes = e.mem.i32(input + 0x4c);
        for index in 0..planes {
            let in_simplex = (count >= 1 && e.mem.i32(solver) == index)
                || (count >= 2 && e.mem.i32(solver + 12) == index)
                || (count >= 3 && e.mem.i32(solver + 24) == index);
            if in_simplex {
                continue;
            }
            let record = e.mem.u32(output + 0x24) + 16 * index as u32;
            if e.mem.u32(record + 0xc) != 0 {
                continue;
            }
            let plane = e.mem.u32(input + 0x48) + 0x40 * index as u32;
            let position = load_vec(e, output + 0x10);
            let on_plane = load_vec(e, plane + 0x10);
            let normal = load_vec(e, plane);
            let approach = -dot3(vsub(position, on_plane), normal);
            if approach <= 0.0 {
                continue;
            }
            let minus_total = -total;
            let moved = vadd(scale(minus_total, on_plane), load_vec(e, output));
            let weighted = vmul(moved, normal);
            let mut distance = (weighted[2] + normal[3]) + (weighted[1] + weighted[0]);
            if distance <= e.mem.f32(EPSILON) {
                distance = 0.0;
            }
            let margin = e.mem.f32(e.mem.u32(output + 0x24) + 16 * index as u32 + 8);
            let allowed = crate::native::to_float(f64::from(margin) + f64::from(distance));
            if f64::from(approach) * f64::from(best_time) > f64::from(allowed) {
                best_index = index;
                best_time = crate::native::to_float(f64::from(allowed) / f64::from(approach));
            }
        }
        if f64::from(best_time) > e.mem.f64(MINIMUM_ADVANCE) {
            total = crate::native::to_float(f64::from(total) + f64::from(best_time));
            let velocity = load_vec(e, output + 0x10);
            let position = load_vec(e, output);
            store_vec(e, output, vadd(scale(best_time, velocity), position));
            remaining = crate::native::to_float(f64::from(remaining) - f64::from(best_time));
            for entry in 0..count {
                let record = entry_word(e, solver, entry as u32, 2);
                let accumulated = f64::from(e.mem.f32(record + 4)) + f64::from(best_time);
                e.mem
                    .set_f32(record + 4, crate::native::to_float(accumulated));
                e.mem.set_u8(record, 1);
            }
            e.mem.set_f32(output + 0x20, total);
            if e.mem.f32(input + 0x44) < total {
                return;
            }
        }
        if best_index < 0 {
            let budget = x87_quiet(e.mem.f32(input + 0x40));
            e.mem.set_f32(output + 0x20, budget);
            return;
        }
        let plane = e.mem.u32(input + 0x48) + 0x40 * best_index as u32;
        let record = e.mem.u32(output + 0x24) + 16 * best_index as u32;
        let slot = solver + 12 * count as u32;
        e.mem.set_u32(solver + 0x30, (count + 1) as u32);
        e.mem.set_u32(slot + 4, plane);
        e.mem.set_u32(slot + 8, record);
        e.mem.set_u32(slot, best_index as u32);
        let margin = f64::from(e.mem.f32(record + 8)) + e.mem.f64(MARGIN_STEP);
        e.mem
            .set_f32(record + 8, crate::native::to_float(margin + margin));
        typed_call!(FAMILY,0x00d2_3f50, crate::havok::group_ops::support_92_entries_are_sorted_by_key_then_by_length::simplex_of_one_projects_onto_its_plane(e, ptr(solver)));
        if remaining < 0.0 || remaining.is_nan() {
            return;
        }
    }
}
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
const MARGIN_STEP: u32 = 0x010c_9300;
const MINIMUM_ADVANCE: u32 = 0x0103_2980;
const HEIGHT_ONE_DOUBLE: u32 = 0x0101_2070;
const HEIGHT_ONE_SINGLE: u32 = 0x0101_2068;
fn height_bits(e: &mut Engine, shape: u32, x: u32, z: u32) -> u32 {
    store_float(e.vcall(shape, 0x34, &args![x, z]).f64())
}
// Typed from 00d23380
pub fn entries_are_sorted_by_key_then_by_length(e: &mut Engine, context: Ptr) {
    let context = context.addr();
    let count = e.mem.i32(context + 0x30);
    if count <= 1 {
        return;
    }
    let mut i = 1;
    loop {
        let anchor = context + 12 * (i - 1) as u32;
        if i < e.mem.i32(context + 0x30) {
            let mut j = i;
            loop {
                let other = context + 12 * j as u32;
                if should_swap(e, anchor, other) {
                    for word in 0..3 {
                        let kept = e.mem.u32(anchor + 4 * word);
                        let moved = e.mem.u32(other + 4 * word);
                        e.mem.set_u32(anchor + 4 * word, moved);
                        e.mem.set_u32(other + 4 * word, kept);
                    }
                }
                j += 1;
                if j >= e.mem.i32(context + 0x30) {
                    break;
                }
            }
        }
        let go_on = i < e.mem.i32(context + 0x30) - 1;
        i += 1;
        if !go_on {
            break;
        }
    }
}

// Typed from 00d23480
pub fn point_behind_a_plane_is_flagged(e: &mut Engine, result: Ptr, plane: Ptr, point: Ptr) -> Ptr {
    let normal = load_vec(e, plane.addr());
    let on_plane = load_vec(e, plane.addr() + 0x10);
    let at = load_vec(e, point.addr());
    let distance = dot3(vsub(at, on_plane), normal);
    let tolerance = e.mem.f32(PLANE_TOLERANCE);
    // FCOMP: not behind when the tolerance is below or equal to the distance.
    let behind = !(tolerance)
        .partial_cmp(&(distance))
        .is_some_and(|order| order.is_le());
    e.mem.set_u8(result.addr(), u8::from(behind));
    result
}

// Typed from 00d23850
pub fn two_planes_meet_in_a_line_and_the_point_is_moved_along_it(
    e: &mut Engine,
    context: Ptr,
    first: Ptr,
    second: Ptr,
    point: Ptr,
    out: Ptr,
) {
    let (a, b) = (first.addr(), second.addr());
    let a0 = load_vec(e, a);
    let b0 = load_vec(e, b);
    let cross = vsub(vmul(zxy(b0), yzx(a0)), vmul(yzx(b0), zxy(a0)));
    let cross_squared = dot3(cross, cross);
    if cross_squared <= e.mem.f32(EPSILON) {
        project_onto_both(e, context, a, b, point, out);
        return;
    }
    let length = square_root(e, cross_squared);
    let line = scale(reciprocal(length), cross);
    let around_first = vsub(vmul(yzx(line), zxy(a0)), vmul(zxy(line), yzx(a0)));
    let around_second = vsub(vmul(zxy(line), yzx(b0)), vmul(yzx(line), zxy(b0)));
    let a1 = load_vec(e, a + 0x10);
    let b1 = load_vec(e, b + 0x10);
    let first_offset = dot3(a1, a0);
    let second_offset = dot3(b1, b0);
    let along = dot3(vadd(a1, b1), line);
    let middle = crate::native::to_float(e.mem.f64(HALF) * f64::from(along));
    let sum = vadd(
        vadd(scale(middle, cross), scale(first_offset, around_second)),
        scale(second_offset, around_first),
    );
    let on_line = scale(reciprocal(length), sum);
    let input = e.mem.u32(context.addr() + 0x38);
    let tolerance = load_vec(e, input + 0x20);
    if (0..3).any(|lane| tolerance[lane] < on_line[lane].abs()) {
        project_onto_both(e, context, a, b, point, out);
        return;
    }
    let target = load_vec(e, point.addr());
    let to_target = vsub(target, on_line);
    let to_target_squared = dot3(to_target, to_target);
    let reference = load_vec(e, input + 0x30);
    let facing = dot3(reference, line);
    let distance = dot3(to_target, line);
    let first_base =
        crate::native::to_float(f64::from(e.mem.f32(a + 0x20)) + f64::from(e.mem.f32(b + 0x20)));
    let distance_squared = f64::from(distance) * f64::from(distance);
    let slot = if f64::from(distance) * f64::from(facing) > e.mem.f64(ZERO) {
        0x24
    } else {
        0x28
    };
    let selected = f64::from(e.mem.f32(a + slot)) + f64::from(e.mem.f32(b + slot));
    let shifted = crate::native::to_float(f64::from(facing) * selected + f64::from(first_base));
    let middle_offset = crate::native::to_float(f64::from(shifted) * e.mem.f64(HALF));
    let weight_sum = f64::from(e.mem.f32(a + 0x2c)) + f64::from(e.mem.f32(b + 0x2c));
    let weight = crate::native::to_float(e.mem.f64(HALF) * weight_sum);
    let distance_squared_stored = crate::native::to_float(distance_squared);
    let remainder = f64::from(to_target_squared) - f64::from(distance_squared_stored);
    let middle_squared =
        crate::native::to_float(f64::from(middle_offset) * f64::from(middle_offset));
    let limit = remainder * f64::from(middle_squared);
    if limit >= f64::from(distance_squared_stored) {
        store_vec(e, out.addr(), on_line);
        return;
    }
    let mut step = distance;
    if 1.0 > weight && e.mem.f64(ONE_THOUSANDTH) * f64::from(to_target_squared) < distance_squared {
        let inverse = reciprocal(distance).abs();
        let root = square_root(e, to_target_squared);
        let ratio = crate::native::to_float(f64::from(root) * f64::from(inverse));
        let blended = crate::native::to_float(
            f64::from(weight) + (1.0 - f64::from(weight)) * f64::from(ratio),
        );
        step = crate::native::to_float(f64::from(blended) * f64::from(distance));
    }
    store_vec(e, out.addr(), vadd(scale(step, line), on_line));
}

// Typed from 00d23f50
pub fn simplex_of_one_projects_onto_its_plane(e: &mut Engine, context: Ptr) {
    let ctx = context.addr();
    loop {
        let index = e.mem.u32(ctx + 0x30).wrapping_sub(1);
        if index > 3 {
            return;
        }
        let input = e.mem.u32(ctx + 0x38);
        let output = e.mem.u32(ctx + 0x3c);
        match index {
            0 => {
                let plane = entry_word(e, ctx, 0, 1);
                e.call(
                    0x00d2_34e0,
                    &args![ptr(plane), ptr(input + 0x10), ptr(output + 0x10), context,],
                );
                return;
            }
            1 => {
                let buffer = e.mem.alloc(0x10);
                let second = entry_word(e, ctx, 1, 1);
                e.call(
                    0x00d2_34e0,
                    &args![ptr(second), ptr(input + 0x10), ptr(buffer), context],
                );
                let first = entry_word(e, ctx, 0, 1);
                if behind_plane(e, first, buffer) {
                    typed_call!(FAMILY,0x00d2_3850, crate::havok::group_ops::support_92_entries_are_sorted_by_key_then_by_length::two_planes_meet_in_a_line_and_the_point_is_moved_along_it(e, context, ptr(first), ptr(second), ptr(input + 0x10), ptr(output + 0x10)));
                } else {
                    copy_vec(e, buffer, output + 0x10);
                    copy_entry(e, ctx, 1, 0);
                    e.mem.set_u32(ctx + 0x30, 1);
                }
                e.mem.free(buffer);
                return;
            }
            2 => {
                let buffer = e.mem.alloc(0x10);
                let third = entry_word(e, ctx, 2, 1);
                e.call(
                    0x00d2_34e0,
                    &args![ptr(third), ptr(input + 0x10), ptr(buffer), context],
                );
                let first = entry_word(e, ctx, 0, 1);
                let second = entry_word(e, ctx, 1, 1);
                if !behind_plane(e, first, buffer) && !behind_plane(e, second, buffer) {
                    copy_vec(e, buffer, output + 0x10);
                    copy_entry(e, ctx, 2, 0);
                    e.mem.set_u32(ctx + 0x30, 1);
                    e.mem.free(buffer);
                    continue;
                }
                let scratch = e.mem.alloc(0x10);
                let mut kept = None;
                for candidate in 0..2 {
                    let input = e.mem.u32(ctx + 0x38);
                    let vertex = entry_word(e, ctx, candidate, 1);
                    let third = entry_word(e, ctx, 2, 1);
                    typed_call!(FAMILY,0x00d2_3850, crate::havok::group_ops::support_92_entries_are_sorted_by_key_then_by_length::two_planes_meet_in_a_line_and_the_point_is_moved_along_it(e, context, ptr(vertex), ptr(third), ptr(input + 0x10), ptr(scratch)));
                    let other = entry_word(e, ctx, 1 - candidate, 1);
                    if !behind_plane(e, other, scratch) {
                        kept = Some(candidate);
                        break;
                    }
                }
                e.mem.free(buffer);
                e.mem.free(scratch);
                let Some(kept) = kept else {
                    let (first, second, third) = (
                        entry_word(e, ctx, 0, 1),
                        entry_word(e, ctx, 1, 1),
                        entry_word(e, ctx, 2, 1),
                    );
                    e.call(
                        0x00d2_3ca0,
                        &args![
                            context,
                            ptr(first),
                            ptr(second),
                            ptr(third),
                            1,
                            ptr(input + 0x10),
                            ptr(output + 0x10),
                        ],
                    );
                    return;
                };
                copy_entry(e, ctx, kept, 0);
                let count = e.mem.u32(ctx + 0x30).wrapping_sub(1);
                e.mem.set_u32(ctx + 0x30, count);
                copy_entry(e, ctx, 2, 1);
            }
            _ => {
                typed_call!(FAMILY,0x00d2_3380, crate::havok::group_ops::support_92_entries_are_sorted_by_key_then_by_length::entries_are_sorted_by_key_then_by_length(e, context));
                let buffer = e.mem.alloc(0x10);
                let mut accepted = None;
                for face in 1..4_u32 {
                    let input = e.mem.u32(ctx + 0x38);
                    let planes = [
                        entry_word(e, ctx, face % 3, 1),
                        entry_word(e, ctx, (face + 1) % 3, 1),
                        entry_word(e, ctx, 3, 1),
                    ];
                    solve_three(e, ctx, planes, input + 0x10, buffer);
                    let opposite = entry_word(e, ctx, face - 1, 1);
                    if !behind_plane(e, opposite, buffer) {
                        accepted = Some(face - 1);
                        break;
                    }
                }
                if let Some(slot) = accepted {
                    copy_entry(e, ctx, 2, slot);
                    copy_entry(e, ctx, 3, 2);
                    e.mem.set_u32(ctx + 0x30, 3);
                    e.mem.free(buffer);
                    continue;
                }
                copy_vec(e, input + 0x10, buffer);
                let planes: Vec<u32> = (0..4).map(|entry| entry_word(e, ctx, entry, 1)).collect();
                let count = e.mem.u32(ctx + 0x30);
                solve_three(e, ctx, [planes[0], planes[1], planes[2]], buffer, buffer);
                if e.mem.u32(ctx + 0x30) == count {
                    solve_three(e, ctx, [planes[0], planes[1], planes[3]], buffer, buffer);
                }
                if e.mem.u32(ctx + 0x30) == count {
                    solve_three(e, ctx, [planes[0], planes[2], planes[3]], buffer, buffer);
                }
                if e.mem.u32(ctx + 0x30) == count {
                    solve_three(e, ctx, [planes[1], planes[2], planes[3]], buffer, buffer);
                }
                copy_vec(e, buffer, output + 0x10);
                e.mem.free(buffer);
                // The largest state word among the four entries' records (at least 0).
                let mut largest = 0;
                for entry in 0..4 {
                    let state = e.mem.i32(entry_word(e, ctx, entry, 2) + 0xc);
                    if state > largest {
                        largest = state;
                    }
                }
                for entry in 0..4 {
                    if e.mem.i32(entry_word(e, ctx, entry, 2) + 0xc) == largest {
                        copy_entry(e, ctx, 3, entry);
                        break;
                    }
                }
                let count = e.mem.u32(ctx + 0x30).wrapping_sub(1);
                e.mem.set_u32(ctx + 0x30, count);
                for entry in 0..3 {
                    let record = entry_word(e, ctx, entry, 2);
                    e.mem.set_u32(record + 0xc, 0);
                }
            }
        }
    }
}

// Typed from 00d24360
pub fn the_search_state_sits_at_0x30_of_the_aligned_frame(e: &mut Engine, input: Ptr, output: Ptr) {
    // The exe aligns ESP, then `SUB ESP,0x64` and three pushes: a 0x70-byte frame, the solver
    // state at +0x30 (its input and output words at +0x68 and +0x6c, 00d24394..00d2439c).
    with_aligned_frame(e, 0x70, |e, frame| {
        let solver = frame + 0x30;
        e.mem.set_u32(solver + 0x38, input.addr());
        e.mem.set_u32(solver + 0x3c, output.addr());
        search(e, input.addr(), output.addr(), solver);
    });
}

// Typed from 00d24670
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn query(
    e: &mut Engine,
    this: Ptr,
    x: u32,
    z: u32,
    fx: f32,
    fz: f32,
    normal: Ptr,
    height_out: Ptr,
    triangle_out: Ptr,
) {
    let shape = this.addr();
    let one = e.mem.u32(HEIGHT_ONE_SINGLE);
    for lane in 0..4 {
        e.mem.set_u32(normal.addr() + lane * 4, one);
    }
    let flag = e.with_stack(4, |e, byte| {
        e.vcall(shape, 0x38, &args![byte]);
        e.mem.u8(byte.addr())
    });
    let (fx_bits, fz_bits) = (fx.to_bits(), fz.to_bits());
    let fx_loaded = x87_load32(fx_bits);
    let fz_loaded = x87_load32(fz_bits);
    let next_x = x.wrapping_add(1);
    let next_z = z.wrapping_add(1);
    // The deltas (as stored floats), the height and the triangle.
    let (dx_bits, dz_bits, height, triangle);
    if flag != 0 {
        let base = height_bits(e, shape, x, z);
        let far = height_bits(e, shape, next_x, next_z);
        let (dx_value, dz_value, flag_value);
        if fz_loaded < fx_loaded {
            let h10 = height_bits(e, shape, next_x, z);
            dx_value = rounded(x87_load32(h10) - x87_load32(base));
            dz_value = rounded(x87_load32(far) - x87_load32(h10));
            flag_value = 1u32;
        } else {
            let h01 = height_bits(e, shape, x, next_z);
            dx_value = rounded(x87_load32(far) - x87_load32(h01));
            dz_value = rounded(x87_load32(h01) - x87_load32(base));
            flag_value = 0;
        }
        dx_bits = store_float(dx_value);
        dz_bits = store_float(dz_value);
        let dz_loaded = x87_load32(dz_bits);
        let dx_loaded = x87_load32(dx_bits);
        let along_z = rounded(x87_load32(base) + rounded(dz_loaded * x87_m32(fz_bits)));
        height = store_float(rounded(along_z + rounded(dx_loaded * x87_m32(fx_bits))));
        triangle = flag_value;
    } else {
        let h10 = height_bits(e, shape, next_x, z);
        let h01 = height_bits(e, shape, x, next_z);
        let sum = rounded(fx_loaded + x87_m32(fz_bits));
        let one_double = e.mem.f64(HEIGHT_ONE_DOUBLE);
        if sum > one_double {
            let h11 = height_bits(e, shape, next_x, next_z);
            dx_bits = store_float(rounded(x87_load32(h11) - x87_m32(h01)));
            dz_bits = store_float(rounded(x87_load32(h11) - x87_load32(h10)));
            let dz_loaded = x87_load32(dz_bits);
            let dx_loaded = x87_load32(dx_bits);
            let along_z = rounded(x87_load32(h10) + rounded(dz_loaded * x87_m32(fz_bits)));
            let fx_less_one = rounded(fx_loaded - one_double);
            height = store_float(rounded(along_z + rounded(fx_less_one * dx_loaded)));
            triangle = 1;
        } else {
            let h00 = height_bits(e, shape, x, z);
            dx_bits = store_float(rounded(x87_load32(h10) - x87_load32(h00)));
            dz_bits = store_float(rounded(x87_load32(h01) - x87_load32(h00)));
            let dz_loaded = x87_load32(dz_bits);
            let dx_loaded = x87_load32(dx_bits);
            let along_z = rounded(x87_load32(h00) + rounded(dz_loaded * x87_m32(fz_bits)));
            height = store_float(rounded(along_z + rounded(dx_loaded * x87_m32(fx_bits))));
            triangle = 0;
        }
    }
    e.mem.set_u32(height_out.addr(), height);
    e.mem
        .set_u32(normal.addr(), store_float(-x87_load32(dx_bits)));
    e.mem
        .set_u32(normal.addr() + 8, store_float(-x87_load32(dz_bits)));
    e.mem.set_u32(triangle_out.addr(), triangle);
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
