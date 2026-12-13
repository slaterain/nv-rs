use super::{add_lanes, load_bits, load_vec, mul, store_bits, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const ALIGNMENTS: u32 = 0x010e_b3b8;
const DECODERS: u32 = 0x011b_e4b8;
const ELEMENT_SIZES: u32 = 0x010e_b3d0;
fn table_word(e: &Engine, table: u32, index: u32) -> u32 {
    e.mem.u32(table.wrapping_add(index.wrapping_mul(4)))
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
const DEGREE_FUNCTIONS: u32 = 0x011b_e4d0;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    let bits = load_bits(e, from);
    store_bits(e, to, bits);
}
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;

const BYTES_PER_COMPONENT: u32 = 0x010e_b4d4;
const COMPONENT_COUNTS: u32 = 0x010e_b73c;
fn align_four(cursor: u32) -> u32 {
    cursor.wrapping_add(3) & 0xffff_fffc
}
const IDENTITY_TRANSFORM: u32 = 0x0126_8700;
#[allow(clippy::too_many_arguments)] // Matches the layout of the solver or track inputs.
fn read_vector_track(
    e: &mut Engine,
    this: u32,
    time: f32,
    key: u32,
    mask: u32,
    kind: u32,
    cursor: u32,
    out: u32,
    defaults_at: u32,
) {
    if mask.to_le_bytes()[0] == 0 {
        copy_vector(e, defaults_at, out);
    } else {
        let scale = x87_quiet(e.mem.f32(this + 0x40));
        e.with_stack(0x10, |e, copy| {
            let copy = copy.addr();
            copy_vector(e, defaults_at, copy);
            typed_call!(FAMILY,0x00e3_3a30, crate::havok::vector_ops::hkasplinecompressedanimation::fills_static_lanes_without_animated_bits(e, cursor, key, scale, x87_quiet(time), mask, kind, copy, out));
        });
    }
    let at = e.mem.u32(cursor);
    e.mem.set_u32(cursor, align_four(at));
}
const IDENTITY_SCALE: u32 = 0x0126_8720;
fn header_bytes(e: &Engine, at: u32) -> [u8; 4] {
    [
        e.mem.u8(at),
        e.mem.u8(at.wrapping_add(1)),
        e.mem.u8(at.wrapping_add(2)),
        e.mem.u8(at.wrapping_add(3)),
    ]
}
fn sample_float_track(
    e: &mut Engine,
    this: u32,
    fraction: f32,
    key: u32,
    byte: u8,
    cursor_at: u32,
    out: u32,
) {
    typed_call!(
        FAMILY,
        0x00e3_3f10,
        crate::havok::vector_ops::hkasplinecompressedanimation::stores_the_first_lane_or_zero(
            e,
            Ptr::new(this),
            fraction,
            key,
            u32::from(byte & 0xf9),
            u32::from((byte >> 1) & 3),
            cursor_at,
            out
        )
    );
}
fn sample_transform_track(
    e: &mut Engine,
    this: u32,
    fraction: f32,
    key: u32,
    header: [u8; 4],
    cursor_at: u32,
    out: u32,
) {
    let [kinds, translation_mask, rotation_mask, scale_mask] = header;
    typed_call!(FAMILY,0x00e3_3e10, crate::havok::vector_ops::hkasplinecompressedanimation::reads_the_translation_with_the_identity_translation_as_default(e, Ptr::new(this), fraction, key, u32::from(translation_mask), u32::from(kinds & 3), cursor_at, out));
    typed_call!(FAMILY,0x00e3_3dc0, crate::havok::vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_read_nurbs_quaternion(e, Ptr::new(this), fraction, key, u32::from(rotation_mask), u32::from((kinds >> 2) & 0xf), cursor_at, out + 0x10));
    typed_call!(FAMILY,0x00e3_3e90, crate::havok::vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_sample_scale(e, Ptr::new(this), fraction, key, u32::from(scale_mask), u32::from(kinds >> 6), cursor_at, out + 0x20));
}
const GET_FRAME_AND_DELTA: u32 = 0x00e2_f7c0;
const PACKED_OFFSETS: u32 = 0x00e5_2fa0;
const PROFILE_LABEL: u32 = 0x010e_b75c;
const PROFILE_END: u32 = 0x010c_41f8;

fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
fn locate_block(e: &mut Engine, this: u32, time: f32, slots: u32) {
    let (block_at, fraction_at, key_at, delta_at) = (slots, slots + 4, slots + 8, slots + 12);
    e.call(
        GET_FRAME_AND_DELTA,
        &args![this, x87_quiet(time), block_at, delta_at],
    );
    let frame = e.mem.u32(block_at);
    let delta = x87_quiet(e.mem.f32(delta_at));
    typed_call!(FAMILY,0x00e3_4720, crate::havok::vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_get_block_and_time(e, Ptr::new(this), frame, delta, block_at, fraction_at, key_at));
}
fn truncate(value: f64) -> i32 {
    engine_core::x87::fistp_chop(value)
}
// Typed from 00e32d90
pub fn bisects_the_knot_bytes(
    e: &mut Engine,
    last_index: u32,
    first_index: u32,
    key: u32,
    knots: u32,
) -> u32 {
    let key = key.to_le_bytes()[0];
    let knot = |e: &Engine, index: u32| e.mem.u8(knots.wrapping_add(index));
    if key >= knot(e, last_index.wrapping_add(1)) {
        return last_index;
    }
    if key <= knot(e, 0) {
        return first_index;
    }
    let mut low = first_index;
    let mut high = last_index.wrapping_add(1);
    loop {
        let sum = high.wrapping_add(low) as i32;
        let middle = (sum.wrapping_sub(sum >> 31) >> 1) as u32;
        if key < knot(e, middle) {
            high = middle;
        } else if key < knot(e, middle.wrapping_add(1)) {
            return middle;
        } else {
            low = middle;
        }
    }
}

// Typed from 00e32ee0
pub fn hka_spline_compressed_animation_sample_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    transforms: u32,
    floats: u32,
    extra: u32,
) {
    let this = this.addr();
    let transform_count = e.mem.u32(this + 0x10);
    let float_count = e.mem.u32(this + 0x14);
    e.vcall(
        this,
        0x10,
        &args![
            x87_quiet(time),
            transform_count,
            transforms,
            float_count,
            floats,
            extra
        ],
    );
}

// Typed from 00e32f10
pub fn reads_the_knots_and_scales_the_ones_around_the_span(
    e: &mut Engine,
    cursor: u32,
    count_out: u32,
    degree_out: u32,
    key: u32,
    scale: f32,
    floats_out: u32,
) -> u32 {
    let at = e.mem.u32(cursor);
    let count = u32::from(e.mem.u16(at));
    let degree_at = at.wrapping_add(2);
    let degree = u32::from(e.mem.u8(degree_at));
    let knots = degree_at.wrapping_add(1);
    e.mem.set_u32(cursor, knots);
    let span = typed_call!(
        FAMILY,
        0x00e3_2d90,
        crate::havok::vector_ops::hkasplinecompressedanimation::bisects_the_knot_bytes(
            e, count, degree, key, knots
        )
    );
    let scale = f64::from(x87_quiet(scale));
    for k in 0..degree.wrapping_mul(2) {
        let index = knots
            .wrapping_sub(degree)
            .wrapping_add(k)
            .wrapping_add(span)
            .wrapping_add(1);
        let knot = f64::from(e.mem.u8(index));
        e.mem.set_f32(
            floats_out.wrapping_add(k.wrapping_mul(4)),
            crate::native::to_float(knot * scale),
        );
    }
    let end = degree
        .wrapping_add(count)
        .wrapping_add(1)
        .wrapping_add(knots)
        .wrapping_add(1);
    e.mem.set_u32(cursor, end);
    e.mem.set_u32(count_out, count);
    e.mem.set_u32(degree_out, degree);
    span
}

// Typed from 00e33030
pub fn decodes_the_control_points_around_the_span(
    e: &mut Engine,
    cursor: u32,
    kind: u32,
    count: u32,
    degree: i32,
    span: u32,
    out: u32,
) {
    let alignment = table_word(e, ALIGNMENTS, kind);
    let at = e.mem.u32(cursor);
    e.mem.set_u32(
        cursor,
        at.wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1),
    );
    let size = table_word(e, ELEMENT_SIZES, kind);
    if degree >= 0 {
        let mut offset = span.wrapping_sub(degree as u32).wrapping_mul(size);
        let mut target = out;
        for _ in 0..=degree {
            let source = e.mem.u32(cursor).wrapping_add(offset);
            let decoder = table_word(e, DECODERS, kind);
            e.call(decoder, &args![source, target]);
            offset = offset.wrapping_add(size);
            target = target.wrapping_add(16);
        }
    }
    let advance = count.wrapping_add(1).wrapping_mul(size);
    let at = e.mem.u32(cursor);
    e.mem.set_u32(cursor, at.wrapping_add(advance));
}

// Typed from 00e33350
pub fn hka_spline_compressed_animation_get_data_chunks(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    time: f32,
    chunk: u32,
    _unused_3: u32,
) {
    let this = this.addr();
    e.mem.set_u32(chunk, this);
    e.mem.set_u32(chunk + 4, 0x90);
    let block = e.with_stack(0xc, |e, slots| {
        let slots = slots.addr();
        typed_call!(FAMILY,0x00e3_4720, crate::havok::vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_get_block_and_time(e, Ptr::new(this), frame, x87_quiet(time), slots, slots + 4, slots + 8));
        e.mem.u32(slots)
    });
    let offsets = e.mem.u32(this + 0x44);
    let start_at = offsets.wrapping_add(block.wrapping_mul(4));
    let end = if block == e.mem.u32(this + 0x2c).wrapping_sub(1) {
        e.mem.u32(this + 0x78)
    } else {
        e.mem.u32(start_at.wrapping_add(4))
    };
    let start = e.mem.u32(start_at);
    let size = end.wrapping_sub(start).wrapping_add(0xf) & 0xffff_fff0;
    let address = e.mem.u32(this + 0x74).wrapping_add(start);
    let remainder = (address & 0xf) as u8;
    e.mem.set_u32(chunk + 0xc, address & 0xffff_fff0);
    e.mem.set_u8(chunk + 0x14, remainder);
    e.mem.set_u32(
        chunk + 0x10,
        u32::from(remainder).wrapping_add(size).wrapping_add(0xf) & 0xffff_fff0,
    );
    let float_address = e.mem.u32(this + 0x50).wrapping_add(block.wrapping_mul(4));
    let float_remainder = (float_address & 0xf) as u8;
    e.mem.set_u8(chunk + 0x20, float_remainder);
    e.mem.set_u32(chunk + 0x18, float_address & 0xffff_fff0);
    e.mem.set_u32(
        chunk + 0x1c,
        u32::from(float_remainder).wrapping_add(0x13) & 0xffff_fff0,
    );
}

// Typed from 00e33400
pub fn hka_spline_compressed_animation_get_max_size_of_combined_data_chunks(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    let this = this.addr();
    let mut index = (e.mem.u32(this + 0x48) as i32).wrapping_sub(1);
    let mut previous = e.mem.u32(this + 0x78);
    let offsets = e.mem.u32(this + 0x44);
    let mut largest = 0i32;
    while index >= 0 {
        let current = e
            .mem
            .u32(offsets.wrapping_add((index as u32).wrapping_mul(4)));
        let size = previous.wrapping_sub(current) as i32;
        largest = largest.max(size);
        previous = current;
        index -= 1;
    }
    ((largest as u32).wrapping_add(0xf) & 0xffff_fff0).wrapping_add(0xa0)
}

// Typed from 00e33440
pub fn builds_the_basis_functions_and_blends_the_points(
    e: &mut Engine,
    time: f32,
    degree: i32,
    knots: u32,
    points: u32,
    out: u32,
) {
    const SAVED: usize = 6;
    const TEMPORARY: usize = 7;
    const BASIS: usize = 8;
    const RIGHT: usize = 12;
    const LEFT: usize = 16;
    let mut frame = vec![0.0f32; LEFT + degree.max(0) as usize + 2];
    frame[BASIS] = 1.0;
    if degree >= 1 {
        let time = f64::from(x87_quiet(time));
        let knot = |e: &Engine, index: i32| {
            f64::from(
                e.mem
                    .f32(knots.wrapping_add((index as u32).wrapping_mul(4))),
            )
        };
        for j in 1..=degree {
            let step = j as usize;
            frame[LEFT + step] = crate::native::to_float(time - knot(e, degree - j));
            frame[RIGHT + step] = crate::native::to_float(knot(e, degree - 1 + j) - time);
            frame[SAVED] = 0.0;
            for r in 0..step {
                let sum = f64::from(frame[RIGHT + r + 1]) + f64::from(frame[LEFT + step - r]);
                frame[TEMPORARY] = crate::native::to_float(f64::from(frame[BASIS + r]) / sum);
                let temporary = f64::from(frame[TEMPORARY]);
                frame[BASIS + r] = crate::native::to_float(
                    f64::from(frame[RIGHT + r + 1]) * temporary + f64::from(frame[SAVED]),
                );
                frame[SAVED] =
                    crate::native::to_float(temporary * f64::from(frame[LEFT + step - r]));
            }
            frame[BASIS + step] = frame[SAVED];
        }
    }
    let mut sum: Vec4 = [0.0; 4];
    if degree >= 0 {
        for r in 0..=degree as u32 {
            let weight = [frame[BASIS + r as usize]; 4];
            let point = load_vec(e, points.wrapping_add(r.wrapping_mul(16)));
            sum = add_lanes(mul(weight, point), sum);
        }
    }
    store_vec(e, out, sum);
}

// Typed from 00e33610
pub fn blends_two_points_by_the_knot_fraction(
    e: &mut Engine,
    time: f32,
    _unused_1: u32,
    knots: u32,
    points: u32,
    out: u32,
) {
    let time = f64::from(x87_quiet(time));
    let first = f64::from(e.mem.f32(knots));
    let second = f64::from(e.mem.f32(knots + 4));
    let d1 = crate::native::to_float(time - first);
    let d2 = crate::native::to_float(second - time);
    let t = [d1 / (d2 + d1); 4];
    let first_point = load_vec(e, points);
    let second_point = load_vec(e, points + 0x10);
    store_vec(
        e,
        out,
        add_lanes(mul(sub([1.0; 4], t), first_point), mul(second_point, t)),
    );
}

// Typed from 00e33670
pub fn weights_three_points_with_the_quadratic_basis(
    e: &mut Engine,
    time: f32,
    _unused_1: u32,
    knots: u32,
    points: u32,
    out: u32,
) {
    let time = f64::from(x87_quiet(time));
    let knot = |e: &Engine, index: u32| f64::from(e.mem.f32(knots + 4 * index));
    let l1 = crate::native::to_float(time - knot(e, 1));
    let r2 = crate::native::to_float(knot(e, 2) - time);
    let d = 1.0f32 / (r2 + l1);
    let l0 = crate::native::to_float(time - knot(e, 0));
    let r3 = crate::native::to_float(knot(e, 3) - time);
    let a = (0.0f32 + r2 * d) / (r2 + l0);
    let b0 = 0.0f32 + r2 * a;
    let c = (l1 * d) / (r3 + l1);
    let b2 = l1 * c;
    let b1 = l0 * a + r3 * c;
    let p0 = load_vec(e, points);
    let p1 = load_vec(e, points + 0x10);
    let p2 = load_vec(e, points + 0x20);
    let sum = add_lanes(mul([b1; 4], p1), mul([b0; 4], p0));
    store_vec(e, out, add_lanes(sum, mul([b2; 4], p2)));
}

// Typed from 00e33760
pub fn weights_four_points_with_the_cubic_basis(
    e: &mut Engine,
    time: f32,
    _unused_1: u32,
    knots: u32,
    points: u32,
    out: u32,
) {
    let time = f64::from(x87_quiet(time));
    let knot = |e: &Engine, index: u32| f64::from(e.mem.f32(knots + 4 * index));
    let a0 = crate::native::to_float(time - knot(e, 2));
    let r3 = crate::native::to_float(knot(e, 3) - time);
    let d = 1.0f32 / (r3 + a0);
    let a1 = crate::native::to_float(time - knot(e, 1));
    let r4 = crate::native::to_float(knot(e, 4) - time);
    let f1 = (0.0f32 + r3 * d) / (r3 + a1);
    let a2 = crate::native::to_float(time - knot(e, 0));
    let f2 = (a0 * d) / (r4 + a0);
    let r5 = crate::native::to_float(knot(e, 5) - time);
    let f3 = (0.0f32 + r3 * f1) / (r3 + a2);
    let b0 = 0.0f32 + r3 * f3;
    let f4 = (a1 * f1 + r4 * f2) / (r4 + a1);
    let b1 = a2 * f3 + r4 * f4;
    let f5 = (a0 * f2) / (r5 + a0);
    let b2 = a1 * f4 + r5 * f5;
    let b3 = a0 * f5;
    let p0 = load_vec(e, points);
    let p1 = load_vec(e, points + 0x10);
    let p2 = load_vec(e, points + 0x20);
    let p3 = load_vec(e, points + 0x30);
    let sum = add_lanes(mul([b1; 4], p1), mul([b0; 4], p0));
    let sum = add_lanes(sum, mul([b2; 4], p2));
    store_vec(e, out, add_lanes(sum, mul([b3; 4], p3)));
}

// Typed from 00e33960
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn reads_an_animated_curve_a_static_element_or_the_identity(
    e: &mut Engine,
    cursor: u32,
    key: u32,
    scale: f32,
    time: f32,
    mask: u8,
    kind: u32,
    out: u32,
) {
    if mask & 0xf0 != 0 {
        // Locals: the degree, the count, the knots (24 bytes) and the points (64 bytes).
        e.with_stack(0x60, |e, frame| {
            let frame = frame.addr();
            let (degree_at, count_at, knots_at, points_at) =
                (frame, frame + 4, frame + 8, frame + 0x20);
            let span = typed_call!(FAMILY,0x00e3_2f10, crate::havok::vector_ops::hkasplinecompressedanimation::reads_the_knots_and_scales_the_ones_around_the_span(e, cursor, count_at, degree_at, key, x87_quiet(scale), knots_at));
            let degree = e.mem.u32(degree_at);
            let count = e.mem.u32(count_at);
            typed_call!(FAMILY,0x00e3_3030, crate::havok::vector_ops::hkasplinecompressedanimation::decodes_the_control_points_around_the_span(e, cursor, kind, count, degree as i32, span, points_at));
            let function = table_word(e, DEGREE_FUNCTIONS, degree);
            e.call(
                function,
                &args![x87_quiet(time), degree, knots_at, points_at, out],
            );
        });
    } else if mask & 0xf != 0 {
        let alignment = table_word(e, ALIGNMENTS, kind);
        let at = e.mem.u32(cursor);
        let aligned = at.wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1);
        e.mem.set_u32(cursor, aligned);
        let decoder = table_word(e, DECODERS, kind);
        e.call(decoder, &args![aligned, out]);
        let size = table_word(e, ELEMENT_SIZES, kind);
        let at = e.mem.u32(cursor);
        e.mem.set_u32(cursor, at.wrapping_add(size));
    } else {
        copy_vector(e, IDENTITY_QUATERNION, out);
    }
}

// Typed from 00e33a30
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn fills_static_lanes_without_animated_bits(
    e: &mut Engine,
    cursor: u32,
    key: u32,
    scale: f32,
    time: f32,
    mask: u32,
    kind: u32,
    defaults: u32,
    out: u32,
) {
    let flags = mask.to_le_bytes()[0];
    // Locals: the degree, the count, the static vector, the knots and the points.
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        let (degree_at, count_at, statics_at) = (frame, frame + 4, frame + 0x10);
        let (knots_at, points_at) = (frame + 0x20, frame + 0x40);
        let mut span = 0;
        if flags & 0xf0 != 0 {
            span = typed_call!(FAMILY,0x00e3_2f10, crate::havok::vector_ops::hkasplinecompressedanimation::reads_the_knots_and_scales_the_ones_around_the_span(e, cursor, count_at, degree_at, key, x87_quiet(scale), knots_at));
        }
        let degree = e.mem.i32(degree_at);
        let count = e.mem.u32(count_at);
        let at = e.mem.u32(cursor);
        e.mem.set_u32(cursor, align_four(at));
        let mut bounds = [[0.0f32; 2]; 3];
        for lane in 0..3u32 {
            let at = e.mem.u32(cursor);
            if flags & (1 << lane) != 0 {
                let value = x87_quiet_bits(e.mem.u32(at));
                e.mem.set_u32(statics_at + 4 * lane, value);
                e.mem.set_u32(cursor, at.wrapping_add(4));
            } else if flags & (0x10 << lane) != 0 {
                let minimum = x87_quiet(e.mem.f32(at));
                let maximum = x87_quiet(e.mem.f32(at.wrapping_add(4)));
                bounds[lane as usize] = [minimum, maximum];
                e.mem.set_u32(cursor, at.wrapping_add(8));
            }
        }
        if flags & 0xf0 == 0 {
            typed_call!(FAMILY,0x00e3_46a0, crate::havok::vector_ops::hkasplinecompressedanimation::copies_static_lanes_then_default_lanes(e, mask.to_le_bytes()[0], statics_at, defaults, out));
            return;
        }
        let width = table_word(e, BYTES_PER_COMPONENT, kind);
        let aligned = e.mem.u32(cursor).wrapping_add(1) & 0xffff_fffe;
        e.mem.set_u32(cursor, aligned);
        let components = table_word(e, COMPONENT_COUNTS, u32::from((flags >> 4) & 7));
        let mut data = span
            .wrapping_sub(degree as u32)
            .wrapping_mul(width)
            .wrapping_mul(components)
            .wrapping_add(aligned);
        if degree >= 0 {
            let inverted = !u32::from(flags);
            let default_lanes = ((inverted as i32 >> 4) as u32) & inverted & 0xf;
            let static_lanes = u32::from(flags & 0xf);
            for point in 0..=degree as u32 {
                let target = points_at + 16 * point;
                for lane in 0..3u32 {
                    if flags & (0x10 << lane) == 0 {
                        continue;
                    }
                    let fraction = if kind == 0 {
                        let step = f64::from(e.mem.u8(data));
                        data = data.wrapping_add(1);
                        step / 255.0
                    } else {
                        let step = f64::from(e.mem.u16(data));
                        data = data.wrapping_add(2);
                        step / 65535.0
                    };
                    let [minimum, maximum] = bounds[lane as usize];
                    let value = crate::native::to_float((f64::from(maximum) - f64::from(minimum)) * fraction
                        + f64::from(minimum));
                    e.mem.set_f32(target + 4 * lane, value);
                }
                for lane in 0..4u32 {
                    if static_lanes & (1 << lane) != 0 {
                        let value = x87_quiet_bits(e.mem.u32(statics_at + 4 * lane));
                        e.mem.set_u32(target + 4 * lane, value);
                    } else if default_lanes & (1 << lane) != 0 {
                        let value = x87_quiet_bits(e.mem.u32(defaults.wrapping_add(4 * lane)));
                        e.mem.set_u32(target + 4 * lane, value);
                    }
                }
            }
        }
        let function = table_word(e, DEGREE_FUNCTIONS, degree as u32);
        e.call(
            function,
            &args![x87_quiet(time), degree, knots_at, points_at, out],
        );
        let advance = count
            .wrapping_add(1)
            .wrapping_mul(width)
            .wrapping_mul(components);
        let at = e.mem.u32(cursor);
        e.mem.set_u32(cursor, at.wrapping_add(advance));
    });
}

// Typed from 00e33dc0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hka_spline_compressed_animation_read_nurbs_quaternion(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    key: u32,
    mask: u32,
    kind: u32,
    cursor: u32,
    out: u32,
) {
    let scale = x87_quiet(e.mem.f32(this.addr() + 0x40));
    typed_call!(FAMILY,0x00e3_3960, crate::havok::vector_ops::hkasplinecompressedanimation::reads_an_animated_curve_a_static_element_or_the_identity(e, cursor, key, scale, x87_quiet(time), mask.to_le_bytes()[0], kind, out));
    let at = e.mem.u32(cursor);
    e.mem.set_u32(cursor, align_four(at));
}

// Typed from 00e33e10
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn reads_the_translation_with_the_identity_translation_as_default(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    key: u32,
    mask: u32,
    kind: u32,
    cursor: u32,
    out: u32,
) {
    read_vector_track(
        e,
        this.addr(),
        time,
        key,
        mask,
        kind,
        cursor,
        out,
        IDENTITY_TRANSFORM,
    );
}

// Typed from 00e33e90
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hka_spline_compressed_animation_sample_scale(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    key: u32,
    mask: u32,
    kind: u32,
    cursor: u32,
    out: u32,
) {
    read_vector_track(
        e,
        this.addr(),
        time,
        key,
        mask,
        kind,
        cursor,
        out,
        IDENTITY_SCALE,
    );
}

// Typed from 00e33f10
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn stores_the_first_lane_or_zero(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    key: u32,
    mask: u32,
    kind: u32,
    cursor: u32,
    out: u32,
) {
    if mask.to_le_bytes()[0] == 0 {
        e.mem.set_f32(out, 0.0);
    } else {
        let scale = x87_quiet(e.mem.f32(this.addr() + 0x40));
        // Locals: the vector of zero defaults and the vector read.
        e.with_stack(0x20, |e, frame| {
            let frame = frame.addr();
            typed_call!(FAMILY,0x00e3_3a30, crate::havok::vector_ops::hkasplinecompressedanimation::fills_static_lanes_without_animated_bits(e, cursor, key, scale, x87_quiet(time), mask, kind, frame, frame + 0x10));
            let value = x87_quiet_bits(e.mem.u32(frame + 0x10));
            e.mem.set_u32(out, value);
        });
    }
    let at = e.mem.u32(cursor);
    e.mem.set_u32(cursor, align_four(at));
}

// Typed from 00e33f90
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn samples_the_transform_and_float_tracks_of_a_chunk(
    e: &mut Engine,
    frame: u32,
    time: f32,
    transform_count: u32,
    transforms: u32,
    float_count: u32,
    floats: u32,
    chunk: u32,
) {
    let this = e.mem.u32(chunk);
    // Locals: the fraction, the key word and the cursor (first the block).
    e.with_stack(0x10, |e, slots| {
        let slots = slots.addr();
        let (fraction_at, key_at, cursor_at) = (slots, slots + 4, slots + 8);
        typed_call!(FAMILY,0x00e3_4720, crate::havok::vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_get_block_and_time(e, Ptr::new(this), frame, x87_quiet(time), cursor_at, fraction_at, key_at));
        let data = e.mem.u32(chunk + 0xc);
        let remainder = u32::from(e.mem.u8(chunk + 0x14));
        let headers = remainder.wrapping_add(data);
        let cursor = e.mem.u32(this + 0x34).wrapping_add(headers);
        e.mem.set_u32(cursor_at, cursor);
        let mut header_at = headers;
        let mut out = transforms;
        for _ in 0..transform_count {
            let header = header_bytes(e, header_at);
            let fraction = x87_quiet(e.mem.f32(fraction_at));
            let key = e.mem.u32(key_at);
            sample_transform_track(e, this, fraction, key, header, cursor_at, out);
            header_at = header_at.wrapping_add(4);
            out = out.wrapping_add(0x30);
        }
        let float_offsets = e
            .mem
            .u32(chunk + 0x18)
            .wrapping_add(u32::from(e.mem.u8(chunk + 0x20)));
        let float_cursor = e
            .mem
            .u32(float_offsets)
            .wrapping_add(data)
            .wrapping_add(remainder);
        e.mem.set_u32(cursor_at, float_cursor);
        let transform_tracks = e.mem.u32(this + 0x10);
        let mut mask_at = data
            .wrapping_add(transform_tracks.wrapping_mul(4))
            .wrapping_add(remainder);
        let mut out = floats;
        for _ in 0..float_count {
            let byte = e.mem.u8(mask_at);
            mask_at = mask_at.wrapping_add(1);
            let fraction = x87_quiet(e.mem.f32(fraction_at));
            let key = e.mem.u32(key_at);
            sample_float_track(e, this, fraction, key, byte, cursor_at, out);
            out = out.wrapping_add(4);
        }
    });
}

// Typed from 00e340e0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hka_spline_compressed_animation_sample_partial_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    transform_count: u32,
    transforms: u32,
    float_count: u32,
    floats: u32,
    _unused_5: u32,
) {
    let this = this.addr();
    profile_record(e, PROFILE_LABEL);
    // Locals: the key word (first the time), the cursor, the fraction and the block (first
    // the frame).
    e.with_stack(0x10, |e, slots| {
        let slots = slots.addr();
        let (key_at, cursor_at, fraction_at, block_at) = (slots, slots + 4, slots + 8, slots + 12);
        e.mem.set_u32(key_at, time.to_bits());
        e.call(
            GET_FRAME_AND_DELTA,
            &args![this, x87_quiet(time), block_at, key_at],
        );
        let frame = e.mem.u32(block_at);
        let delta = x87_quiet(e.mem.f32(key_at));
        typed_call!(FAMILY,0x00e3_4720, crate::havok::vector_ops::hkasplinecompressedanimation::hka_spline_compressed_animation_get_block_and_time(e, Ptr::new(this), frame, delta, block_at, fraction_at, key_at));
        let block = e.mem.u32(block_at);
        let data = e.mem.u32(this + 0x74);
        let offsets = e.mem.u32(this + 0x44);
        let transform_offset = e.mem.u32(this + 0x34);
        let cursor = e
            .call(
                PACKED_OFFSETS,
                &args![data, offsets, block, transform_offset],
            )
            .u32();
        e.mem.set_u32(cursor_at, cursor);
        let headers = e
            .call(PACKED_OFFSETS, &args![data, offsets, block, 0x8000_0000u32])
            .u32();
        if cursor == 0 || headers == 0 {
            profile_record(e, PROFILE_END);
            return;
        }
        let mut header_at = headers;
        let mut out = transforms;
        for _ in 0..transform_count {
            let header = header_bytes(e, header_at);
            let fraction = x87_quiet(e.mem.f32(fraction_at));
            let key = e.mem.u32(key_at);
            sample_transform_track(e, this, fraction, key, header, cursor_at, out);
            header_at = header_at.wrapping_add(4);
            out = out.wrapping_add(0x30);
        }
        let block = e.mem.u32(block_at);
        let block_start = e.mem.u32(offsets.wrapping_add(block.wrapping_mul(4)));
        let float_offset = e
            .mem
            .u32(e.mem.u32(this + 0x50).wrapping_add(block.wrapping_mul(4)));
        let float_cursor = float_offset.wrapping_add(data).wrapping_add(block_start);
        e.mem.set_u32(cursor_at, float_cursor);
        let transform_tracks = e.mem.u32(this + 0x10);
        let mut mask_at = data
            .wrapping_add(transform_tracks.wrapping_mul(4))
            .wrapping_add(block_start);
        let mut out = floats;
        for _ in 0..float_count {
            let byte = e.mem.u8(mask_at);
            mask_at = mask_at.wrapping_add(1);
            let fraction = x87_quiet(e.mem.f32(fraction_at));
            let key = e.mem.u32(key_at);
            sample_float_track(e, this, fraction, key, byte, cursor_at, out);
            out = out.wrapping_add(4);
        }
        profile_record(e, PROFILE_END);
    });
}

// Typed from 00e34310
pub fn hka_spline_compressed_animation_sample_individual_transform_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    indices: u32,
    count: u32,
    transforms: u32,
) {
    let this = this.addr();
    // Locals: the block, fraction, key, delta words and the cursor.
    e.with_stack(0x14, |e, slots| {
        let slots = slots.addr();
        let (fraction_at, key_at, cursor_at) = (slots + 4, slots + 8, slots + 0x10);
        locate_block(e, this, time, slots);
        let mut out = transforms;
        for i in 0..count {
            let number = e.mem.u16(indices.wrapping_add(i.wrapping_mul(2))) as i16;
            let tracks = e.mem.i32(this + 0x10);
            if number < 0 || i32::from(number) >= tracks {
                for lane in 0..3 {
                    store_vec(e, out + 16 * lane, [0.0; 4]);
                }
            } else {
                let block = e.mem.u32(slots);
                let data = e.mem.u32(this + 0x74);
                let offsets = e.mem.u32(this + 0x44);
                let entry = (tracks as u32)
                    .wrapping_mul(block)
                    .wrapping_add(i32::from(number) as u32);
                let table = e.mem.u32(this + 0x5c);
                let value = e.mem.u32(table.wrapping_add(entry.wrapping_mul(4)));
                let cursor = e
                    .call(PACKED_OFFSETS, &args![data, offsets, block, value])
                    .u32();
                e.mem.set_u32(cursor_at, cursor);
                let header_value = (i32::from(number) as u32).wrapping_mul(4);
                let header_at = e
                    .call(PACKED_OFFSETS, &args![data, offsets, block, header_value])
                    .u32();
                let header = header_bytes(e, header_at);
                let fraction = x87_quiet(e.mem.f32(fraction_at));
                let key = e.mem.u32(key_at);
                sample_transform_track(e, this, fraction, key, header, cursor_at, out);
            }
            out = out.wrapping_add(0x30);
        }
    });
}

// Typed from 00e34490
pub fn hka_spline_compressed_animation_sample_individual_float_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    indices: u32,
    count: u32,
    floats: u32,
) {
    let this = this.addr();
    // Locals: the block, fraction, key, delta words and the cursor.
    e.with_stack(0x14, |e, slots| {
        let slots = slots.addr();
        let (fraction_at, key_at, cursor_at) = (slots + 4, slots + 8, slots + 0x10);
        locate_block(e, this, time, slots);
        let mut out = floats;
        for i in 0..count {
            let number = e.mem.u16(indices.wrapping_add(i.wrapping_mul(2))) as i16;
            let tracks = e.mem.i32(this + 0x14);
            if number < 0 || i32::from(number) >= tracks {
                e.mem.set_f32(out, 0.0);
            } else {
                let block = e.mem.u32(slots);
                let data = e.mem.u32(this + 0x74);
                let offsets = e.mem.u32(this + 0x44);
                let entry = (tracks as u32)
                    .wrapping_mul(block)
                    .wrapping_add(i32::from(number) as u32);
                let table = e.mem.u32(this + 0x68);
                let value = e.mem.u32(table.wrapping_add(entry.wrapping_mul(4)));
                let cursor = e
                    .call(PACKED_OFFSETS, &args![data, offsets, block, value])
                    .u32();
                e.mem.set_u32(cursor_at, cursor);
                let transform_tracks = e.mem.u32(this + 0x10);
                let flag_value =
                    (i32::from(number) as u32).wrapping_add(transform_tracks.wrapping_mul(4));
                let flag_at = e
                    .call(PACKED_OFFSETS, &args![data, offsets, block, flag_value])
                    .u32();
                let byte = e.mem.u8(flag_at);
                let fraction = x87_quiet(e.mem.f32(fraction_at));
                let key = e.mem.u32(key_at);
                sample_float_track(e, this, fraction, key, byte, cursor_at, out);
            }
            out = out.wrapping_add(4);
        }
    });
}

// Typed from 00e346a0
pub fn copies_static_lanes_then_default_lanes(
    e: &mut Engine,
    mask: u8,
    statics: u32,
    defaults: u32,
    out: u32,
) {
    let inverted = !u32::from(mask);
    let default_lanes = ((inverted as i32 >> 4) as u32) & inverted & 0xf;
    let static_lanes = u32::from(mask & 0xf);
    for lane in 0..4u32 {
        let source = if static_lanes & (1 << lane) != 0 {
            statics
        } else if default_lanes & (1 << lane) != 0 {
            defaults
        } else {
            continue;
        };
        let value = x87_quiet_bits(e.mem.u32(source.wrapping_add(4 * lane)));
        e.mem.set_u32(out.wrapping_add(4 * lane), value);
    }
}

// Typed from 00e34720
pub fn hka_spline_compressed_animation_get_block_and_time(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    time: f32,
    block_out: u32,
    fraction_out: u32,
    byte_out: u32,
) -> u32 {
    let this = this.addr();
    let frames = e.mem.u32(this + 0x30).wrapping_sub(1);
    if frames == 0 {
        panic!("00e34720: division by zero (DIV by the frame count of a block)");
    }
    let quotient = frame / frames;
    let block = if (quotient as i32) <= 0 { 0 } else { quotient };
    e.mem.set_u32(block_out, block);
    let last = e.mem.u32(this + 0x2c).wrapping_sub(1);
    let block = if (block as i32) < (last as i32) {
        block
    } else {
        last
    };
    e.mem.set_u32(block_out, block);
    let frames = e.mem.u32(this + 0x30).wrapping_sub(1);
    let inside = frame.wrapping_sub(frames.wrapping_mul(block)) as i32;
    let mut sum = f64::from(inside);
    if inside < 0 {
        sum += 4_294_967_296.0;
    }
    let sum = crate::native::to_float(sum + f64::from(time));
    let fraction = crate::native::to_float(f64::from(sum) * f64::from(e.mem.f32(this + 0x40)));
    e.mem.set_f32(fraction_out, fraction);
    let frames = e.mem.u32(this + 0x30).wrapping_sub(1);
    let scaled = f64::from(fraction) * f64::from(e.mem.f32(this + 0x3c)) * f64::from(frames as i32);
    e.mem.set_u8(byte_out, truncate(scaled).to_le_bytes()[0]);
    byte_out
}
