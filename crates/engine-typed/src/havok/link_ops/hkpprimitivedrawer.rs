use super::{load_vec, shufps, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
const SEMI_CURRENT: u32 = esp(0x10);
const SEMI_NEXT: u32 = esp(0x20);
const SEMI_ROTATION: u32 = esp(0x30);
fn draw_line(e: &mut Engine, drawer: u32, from: u32, to: u32, words: [u32; 3]) {
    let handler = e.mem.u32(drawer);
    e.vcall(
        handler,
        LINE_SLOT,
        &args![from, to, words[0], words[1], words[2]],
    );
}
const fn esp(offset: u32) -> u32 {
    offset - 0xc
}

fn normalised(e: &Engine, v: Vec4) -> Vec4 {
    let factor = inverse_length(e, sum3(zip_with(v, v, |a, b| a * b)));
    v.map(|lane| factor * lane)
}
const LINE_SLOT: u32 = 0x24;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;

fn copy_quiet(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}
const ARROW_HEAD_SCALE: u32 = 0x010c_4ab0;
const EIGHTH_TURN: u32 = 0x0106_4f60;
const NEGATIVE_QUARTER_TURN: u32 = 0x0101_6b78;
fn angle_constant(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.global::<f32>(address))
}
fn rotate_by_quaternion(e: &Engine, q: Vec4, v: Vec4) -> Vec4 {
    let bias = load_vec(e, ROTATION_BIAS);
    let dot = sum3(zip_with(q, v, |a, b| a * b));
    let forward = zip_with(shufps(q, q, 0xc9), shufps(v, v, 0xd2), |a, b| a * b);
    let backward = zip_with(shufps(q, q, 0xd2), shufps(v, v, 0xc9), |a, b| a * b);
    let w = q[3];
    let cross = zip_with(forward, backward, |a, b| a - b).map(|lane| lane * w);
    let ww = w * w;
    let rest: Vec4 = std::array::from_fn(|lane| (ww + bias[lane]) * v[lane] + dot * q[lane]);
    let sum = zip_with(cross, rest, |a, b| a + b);
    sum.map(|lane| lane + lane)
}
const ROTATION_BIAS: u32 = 0x010c_71e0;

const FULL_TURN: u32 = 0x0101_ff48;
const PLANE_SCALE: u32 = 0x010e_acc0;
const QUARTER_TURN: u32 = 0x0101_ff38;
// Typed from 00e10a20
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_primitive_drawer_draw_semi_circle(
    e: &mut Engine,
    this: Ptr,
    center: Ptr,
    axis: Ptr,
    start: Ptr,
    start_angle: f32,
    end_angle: f32,
    radius: f32,
    segments: i32,
    line_word_0: u32,
    line_word_1: u32,
    line_word_2: u32,
) {
    let words = [line_word_0, line_word_1, line_word_2];
    e.with_stack(0x54, |e, frame| {
        let f = frame.addr();
        let start_angle = x87_quiet(start_angle);
        let direction = load_vec(e, start.addr());
        store_vec(e, start.addr(), normalised(e, direction));
        let axis_vector = load_vec(e, axis.addr());
        store_vec(e, axis.addr(), normalised(e, axis_vector));
        typed_call!(
            FAMILY,
            0x00cb_2e30,
            crate::havok::object_ops::hkrotation::hk_rotation_set_axis_angle(
                e,
                Ptr::new(f + SEMI_ROTATION),
                axis.addr(),
                start_angle
            )
        );
        let direction = load_vec(e, start.addr());
        store_vec(e, f + SEMI_CURRENT, direction.map(|lane| radius * lane));
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + SEMI_CURRENT),
                Ptr::new(f + SEMI_ROTATION),
                Ptr::new(f + SEMI_CURRENT)
            )
        );
        let span = f64::from(x87_quiet(end_angle)) - f64::from(start_angle);
        let step = crate::native::to_float(span / f64::from(segments));
        let rotated = load_vec(e, f + SEMI_CURRENT);
        let center_vector = load_vec(e, center.addr());
        store_vec(
            e,
            f + SEMI_CURRENT,
            zip_with(center_vector, rotated, |a, b| a + b),
        );
        // The step is also stored in a scratch slot of the frame before it is passed.
        e.mem.set_f32(f + esp(0xc), step);
        typed_call!(
            FAMILY,
            0x00cb_2e30,
            crate::havok::object_ops::hkrotation::hk_rotation_set_axis_angle(
                e,
                Ptr::new(f + SEMI_ROTATION),
                axis.addr(),
                x87_quiet(step)
            )
        );
        for _ in 0..segments {
            let current = load_vec(e, f + SEMI_CURRENT);
            let center_vector = load_vec(e, center.addr());
            store_vec(
                e,
                f + SEMI_NEXT,
                zip_with(current, center_vector, |a, b| a - b),
            );
            typed_call!(
                FAMILY,
                0x00c7_f700,
                crate::havok::maths::set_rotated_dir(
                    e,
                    Ptr::new(f + SEMI_NEXT),
                    Ptr::new(f + SEMI_ROTATION),
                    Ptr::new(f + SEMI_NEXT)
                )
            );
            let rotated = load_vec(e, f + SEMI_NEXT);
            let center_vector = load_vec(e, center.addr());
            store_vec(
                e,
                f + SEMI_NEXT,
                zip_with(center_vector, rotated, |a, b| a + b),
            );
            draw_line(e, this.addr(), f + SEMI_CURRENT, f + SEMI_NEXT, words);
            copy_vec(e, f + SEMI_NEXT, f + SEMI_CURRENT);
        }
    });
}

// Typed from 00e10bf0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn crosshair_draws_a_line_along_each_row(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    rotation: Ptr,
    scale: f32,
    line_word_0: u32,
    line_word_1: u32,
    line_word_2: u32,
) {
    let words = [line_word_0, line_word_1, line_word_2];
    const FROM: u32 = esp(0x30);
    const TO: u32 = esp(0x20);
    const NEGATED: u32 = esp(0x18);
    const NEGATED_COPY: u32 = esp(0x1c);
    const ROW_1: u32 = esp(0x40);
    const ROW_2: u32 = esp(0x50);
    e.with_stack(0x54, |e, frame| {
        let f = frame.addr();
        let negated = -x87_quiet(scale);
        e.mem.set_f32(f + NEGATED, negated);
        copy_quiet(e, f + NEGATED, f + NEGATED_COPY);
        let first_row = load_vec(e, rotation.addr());
        let second_row = load_vec(e, rotation.addr() + 0x10);
        store_vec(e, f + ROW_1, second_row);
        let third_row = load_vec(e, rotation.addr() + 0x20);
        store_vec(e, f + ROW_2, third_row);
        for index in 0..3 {
            let row = match index {
                0 => first_row,
                1 => load_vec(e, f + ROW_1),
                _ => load_vec(e, f + ROW_2),
            };
            if index > 0 {
                copy_quiet(e, f + NEGATED, f + NEGATED_COPY);
            }
            let origin = load_vec(e, position.addr());
            store_vec(e, f + FROM, zip_with(origin, row, |a, b| a - scale * b));
            let negated_copy = e.mem.f32(f + NEGATED_COPY);
            store_vec(
                e,
                f + TO,
                zip_with(origin, row, |a, b| a - negated_copy * b),
            );
            draw_line(e, this.addr(), f + FROM, f + TO, words);
        }
    });
}

// Typed from 00e10d50
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_primitive_drawer_display_arrow(
    e: &mut Engine,
    this: Ptr,
    from: Ptr,
    direction: Ptr,
    axis: Ptr,
    line_word_0: u32,
    length: f32,
    line_word_1: u32,
    line_word_2: u32,
) {
    const END: u32 = esp(0x20);
    const BARB: u32 = esp(0x30);
    const QUATERNION_1: u32 = esp(0x40);
    const QUATERNION_2: u32 = esp(0x50);
    const ROTATED: u32 = esp(0x60);
    const SCALE: u32 = esp(0x18);
    const SCALE_COPY: u32 = esp(0x1c);
    let words = [line_word_0, line_word_1, line_word_2];
    e.with_stack(0x64, |e, frame| {
        let f = frame.addr();
        let direction_vector = load_vec(e, direction.addr());
        let start = load_vec(e, from.addr());
        let end: Vec4 = std::array::from_fn(|lane| length * direction_vector[lane] + start[lane]);
        store_vec(e, f + END, end);
        draw_line(e, this.addr(), from.addr(), f + END, words);
        let angle = angle_constant(e, EIGHTH_TURN);
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(e, Ptr::new(f + QUATERNION_1), axis, angle)
        );
        let angle = angle_constant(e, NEGATIVE_QUARTER_TURN);
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(e, Ptr::new(f + QUATERNION_2), axis, angle)
        );
        let negated_length = -f64::from(x87_quiet(length));
        let quaternion = load_vec(e, f + QUATERNION_1);
        let direction_vector = load_vec(e, direction.addr());
        let rotated = rotate_by_quaternion(e, quaternion, direction_vector);
        store_vec(e, f + ROTATED, rotated);
        let head_scale: f64 = e.global(ARROW_HEAD_SCALE);
        e.mem.set_f32(
            f + SCALE,
            crate::native::to_float(negated_length * head_scale),
        );
        copy_quiet(e, f + SCALE, f + SCALE_COPY);
        let scale = e.mem.f32(f + SCALE_COPY);
        let end = load_vec(e, f + END);
        let barb: Vec4 = std::array::from_fn(|lane| scale * rotated[lane] + end[lane]);
        store_vec(e, f + BARB, barb);
        draw_line(e, this.addr(), f + END, f + BARB, words);
        copy_quiet(e, f + SCALE, f + SCALE_COPY);
        let quaternion = load_vec(e, f + QUATERNION_2);
        let rotated = load_vec(e, f + ROTATED);
        let rotated = rotate_by_quaternion(e, quaternion, rotated);
        let scale = e.mem.f32(f + SCALE_COPY);
        let end = load_vec(e, f + END);
        let barb: Vec4 = std::array::from_fn(|lane| scale * rotated[lane] + end[lane]);
        store_vec(e, f + BARB, barb);
        draw_line(e, this.addr(), f + END, f + BARB, words);
    });
}

// Typed from 00e10f60
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_primitive_drawer_display_cone(
    e: &mut Engine,
    this: Ptr,
    angle: f32,
    apex: Ptr,
    cone_axis: Ptr,
    tilt_axis: Ptr,
    segments: i32,
    line_word_0: u32,
    length: f32,
    line_word_1: u32,
    line_word_2: u32,
) {
    const TILT: u32 = esp(0x20);
    const STEP: u32 = esp(0x30);
    let words = [line_word_0, line_word_1, line_word_2];
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = typed_call!(
        FAMILY,
        0x00c8_5690,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(
            e,
            allocator,
            (segments as u32) << 4
        )
    );
    e.with_stack(0x34, |e, frame| {
        let f = frame.addr();
        let angle = x87_quiet(angle);
        let ratio = crate::native::to_float(f64::from(x87_quiet(length)) / f64::from(angle));
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(e, Ptr::new(f + TILT), tilt_axis, angle)
        );
        let full_turn: f64 = e.global(FULL_TURN);
        let step = crate::native::to_float(full_turn / f64::from(segments));
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(e, Ptr::new(f + STEP), cone_axis, x87_quiet(step))
        );
        let tilt = load_vec(e, f + TILT);
        let axis_vector = load_vec(e, cone_axis.addr());
        let mut turned = rotate_by_quaternion(e, tilt, axis_vector);
        let mut slot = block;
        for _ in 0..segments {
            let origin = load_vec(e, apex.addr());
            store_vec(e, slot, origin);
            let scaled: Vec4 = turned.map(|lane| ratio * lane);
            let stored = load_vec(e, slot);
            store_vec(e, slot, zip_with(scaled, stored, |a, b| a + b));
            let step_rotation = load_vec(e, f + STEP);
            turned = rotate_by_quaternion(e, step_rotation, turned);
            slot += 0x10;
        }
        for index in 0..segments {
            let point = block + ((index as u32) << 4);
            draw_line(e, this.addr(), apex.addr(), point, words);
            let next = block + (((index + 1) % segments) as u32) * 0x10;
            draw_line(e, this.addr(), point, next, words);
        }
    });
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    typed_call!(
        FAMILY,
        0x00c8_56c0,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(e, allocator, block)
    );
}

// Typed from 00e11180
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_primitive_drawer_display_plane(
    e: &mut Engine,
    this: Ptr,
    origin: Ptr,
    axis: Ptr,
    vector: Ptr,
    line_word_0: u32,
    size: f32,
    line_word_1: u32,
    line_word_2: u32,
) {
    const SCALED: u32 = esp(0x20);
    const CORNERS: u32 = esp(0x30);
    const QUARTER: u32 = esp(0xa0);
    const EIGHTH: u32 = esp(0x70);
    const ORIGIN_COPY: u32 = esp(0x90);
    let words = [line_word_0, line_word_1, line_word_2];
    e.with_stack(0xa4, |e, frame| {
        let f = frame.addr();
        let plane_scale: f64 = e.global(PLANE_SCALE);
        let scale = crate::native::to_float(f64::from(x87_quiet(size)) * plane_scale);
        e.mem.set_f32(f + esp(0x1c), scale);
        let scale = e.mem.f32(f + esp(0x1c));
        let input = load_vec(e, vector.addr());
        let angle = angle_constant(e, QUARTER_TURN);
        e.mem.set_u32(f + esp(0x18), this.addr());
        store_vec(e, f + SCALED, input.map(|lane| scale * lane));
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(e, Ptr::new(f + QUARTER), axis, angle)
        );
        let angle = angle_constant(e, EIGHTH_TURN);
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(e, Ptr::new(f + EIGHTH), axis, angle)
        );
        let eighth = load_vec(e, f + EIGHTH);
        let scaled = load_vec(e, f + SCALED);
        let mut turned = rotate_by_quaternion(e, eighth, scaled);
        let start = load_vec(e, origin.addr());
        store_vec(e, f + ORIGIN_COPY, start);
        let quarter = load_vec(e, f + QUARTER);
        for corner in 0..4 {
            let slot = f + CORNERS + 0x10 * corner;
            copy_vec(e, f + ORIGIN_COPY, slot);
            let stored = load_vec(e, slot);
            store_vec(e, slot, zip_with(stored, turned, |a, b| a + b));
            turned = rotate_by_quaternion(e, quarter, turned);
        }
        store_vec(e, f + SCALED, turned);
        let corner = |index: u32| f + CORNERS + 0x10 * index;
        for (from, to) in [(0, 1), (1, 2), (2, 3), (3, 0), (0, 2), (1, 3)] {
            draw_line(e, this.addr(), corner(from), corner(to), words);
        }
        let last = load_vec(e, f + SCALED);
        let direction = normalised(e, last);
        store_vec(e, f + SCALED, direction);
        typed_call!(
            FAMILY,
            0x00e1_0d50,
            crate::havok::link_ops::hkpprimitivedrawer::hkp_primitive_drawer_display_arrow(
                e,
                this,
                origin,
                axis,
                Ptr::<()>::new(f + SCALED),
                line_word_0,
                x87_quiet(size),
                line_word_1,
                line_word_2
            )
        );
    });
}
