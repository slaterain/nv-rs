use crate::havok::FAMILY;
use engine_core::typed_call;
// Continuous contact search with stored single-precision fractions.
use engine_core::prelude::*;
type Lanes = [u32; 4];
const VECTOR_ONES: u32 = 0x010e_c7f0;
const SIGN_MASK: u32 = 0x010c_44d0;
const VELOCITY_DIVISOR: u32 = 0x0102_90f0;
const HALF: u32 = 0x0101_1588;
const TWO: u32 = 0x0101_1590;
const X87_SQRT: u32 = 0x00ec_6040;
const LOWER_FRACTION: u32 = 0x0101_ffa0;
const UPPER_FRACTION: u32 = 0x0106_b9e8;
const LOWER_FRACTION_FLOAT: u32 = 0x0101_e2bc;
const UPPER_FRACTION_FLOAT: u32 = 0x0101_77e8;
const EPSILON: u32 = 0x010c_9300;
const NEGATE_XYZ: u32 = 0x010c_4c00;
const NEGATIVE_EPSILON: u32 = 0x010c_8440;
const HALF_FLOAT: u32 = 0x0101_6248;
const ZERO: u32 = 0x0101_2060;
const NO_TIME: u32 = 0x0104_e138;
const RECORD_FLOAT: u32 = 0x010d_5384;
const STEP_BOUND: u32 = 0x0101_8a90;
const TIME_END: u32 = 0x0101_2070;
fn sse(dest: u32, source: u32, op: fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}
fn lanes_op(dest: Lanes, source: Lanes, op: fn(f32, f32) -> f32) -> Lanes {
    [0, 1, 2, 3].map(|lane| sse(dest[lane], source[lane], op))
}
fn add(a: f32, b: f32) -> f32 {
    a + b
}
fn sub(a: f32, b: f32) -> f32 {
    a - b
}
fn mul(a: f32, b: f32) -> f32 {
    a * b
}
fn lane_sum(lanes: Lanes) -> u32 {
    let low = sse(lanes[1], lanes[0], add);
    sse(lanes[2], low, add)
}
fn shuffle(lanes: Lanes, order: [usize; 4]) -> Lanes {
    order.map(|lane| lanes[lane])
}
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.u32(addr + 4 * lane))
}
fn store_lanes(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem
            .set_u32(addr + 4 * u32::try_from(lane).expect("lane offset"), value);
    }
}
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    let lanes = load_lanes(e, from);
    store_lanes(e, to, lanes);
}
fn transpose_rows(rows: [Lanes; 3]) -> [Lanes; 3] {
    let [row0, row1, row2] = rows;
    [
        [row0[0], row1[0], row2[0], row2[1]],
        [row0[1], row1[1], row2[1], row2[3]],
        [row0[2], row1[2], row2[2], row2[3]],
    ]
}
fn motion_fraction(e: &Engine, motion: u32, time: f64) -> u32 {
    let start = x87_load32(e.mem.u32(motion + 0x4c));
    let scale = x87_load32(e.mem.u32(motion + 0x5c));
    x87_store32(x87_mul(x87_sub(time, start), scale))
}
fn blended_position(e: &Engine, motion: u32, fraction: u32) -> Lanes {
    let spread = [fraction; 4];
    let ones = load_lanes(e, VECTOR_ONES);
    let from = lanes_op(
        lanes_op(ones, spread, sub),
        load_lanes(e, motion + 0x40),
        mul,
    );
    let to = lanes_op(load_lanes(e, motion + 0x50), spread, mul);
    lanes_op(from, to, add)
}
fn cross(axis: Lanes, offset: Lanes) -> Lanes {
    let forward = lanes_op(
        shuffle(axis, [1, 2, 0, 3]),
        shuffle(offset, [2, 0, 1, 3]),
        mul,
    );
    let backward = lanes_op(
        shuffle(axis, [2, 0, 1, 3]),
        shuffle(offset, [1, 2, 0, 3]),
        mul,
    );
    lanes_op(forward, backward, sub)
}
fn float_at(e: &Engine, addr: u32) -> f64 {
    x87_load32(e.mem.u32(addr))
}
fn quiet_word(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}
fn write_feature_keys(e: &mut Engine, count_at: u32, keys_at: u32, count: u8, keys: u32) {
    e.mem.set_u8(count_at, count);
    let first = e.mem.u16(keys);
    e.mem.set_u16(keys_at, first);
    let second = if count < 2 {
        0xffff
    } else {
        e.mem.u16(keys + 0x10)
    };
    e.mem.set_u16(keys_at + 2, second);
    let third = if count < 3 {
        0xffff
    } else {
        e.mem.u16(keys + 0x20)
    };
    e.mem.set_u16(keys_at + 4, third);
}
fn record_blocks(e: &Engine, this: u32) -> bool {
    let record = e.mem.u32(e.mem.u32(this + 0xc) + 0x60);
    e.mem.u8(record + 0x3e) != 0
}
fn begin_point_state(
    e: &mut Engine,
    state: u32,
    shapes: [u32; 2],
    bodies: [u32; 2],
    time_start: u32,
    own: Lanes,
) {
    e.mem.set_u32(state, bodies[0]);
    e.mem.set_u32(state + 4, bodies[1]);
    e.mem.set_u32(state + 0x40, time_start);
    let radius_sum = x87_store32(x87_add(
        float_at(e, shapes[0] + 0x10),
        float_at(e, shapes[1] + 0x10),
    ));
    e.mem.set_u32(state + 0x14, radius_sum);
    store_lanes(e, state + 0x50, own);
    let count = e.vcall(shapes[0], 0x2c, &args![]).u32();
    e.mem.set_u32(state + 0x10, count);
    e.mem.set_u32(state + 0xc, count);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let cursor = e.mem.u32(router);
    let end = (count.wrapping_mul(16).wrapping_add(0x7f) & 0xffff_ff80).wrapping_add(cursor);
    e.mem.set_u32(router, end);
    e.mem.set_u32(state + 8, cursor);
    e.vcall(shapes[0], 0x30, &args![cursor]);
    let squared_a = x87_store32(x87_mul(
        x87_mul(float_at(e, bodies[0] + 0xa0), float_at(e, state + 0x6c)),
        float_at(e, state + 0x6c),
    ));
    let squared_b = x87_store32(x87_mul(
        x87_mul(float_at(e, bodies[1] + 0xa0), float_at(e, state + 0x7c)),
        float_at(e, state + 0x7c),
    ));
    let total = x87_store32(x87_add(x87_load32(squared_a), x87_load32(squared_b)));
    e.mem.set_u32(state + 0x18, total);
    let divisor = x87_add(float_at(e, state + 0x18), e.mem.f64(EPSILON));
    e.mem
        .set_u32(state + 0x1c, x87_store32(x87_div(1.0, divisor)));
}
// Typed from 00db4e40
pub fn sweep_points(e: &mut Engine, state: Ptr, plane: Ptr, out: Ptr) {
    e.with_stack(0x130, |e, work| {
        let work = work.addr();
        let state_ptr = state;
        let state = state.addr();
        let plane = plane.addr();
        let out = out.addr();
        // The slots of the frame: the best time, the current and the previous fraction, the
        // number of points moved this round.
        let mut best = 1.0f32.to_bits();
        let mut start = x87_quiet_bits(e.mem.u32(state + 0x80));
        let mut previous = start;
        let mut kept = e.mem.u32(state + 0xc);
        if kept == 0 {
            return;
        }
        loop {
            typed_call!(FAMILY,0x00db_4b50, crate::havok::traversal_ops::hkpcontinuousgsk::collide_init_matrices(e, state_ptr, x87_quiet_bits(start), Ptr::new(work)));
            let best_value = x87_load32(best);
            let start_value = x87_load32(start);
            let span = x87_store32(x87_sub(best_value, start_value));
            let span_value = x87_load32(span);
            let mut counter = kept.wrapping_sub(1) as i32;
            kept = 0;
            let points = e.mem.u32(state + 8);
            let mut read = points;
            let mut write = points;
            let margin = x87_store32(x87_mul(x87_load32(e.mem.u32(state + 0x44)), span_value));
            let mut candidate = x87_store32(best_value);
            while counter >= 0 {
                'point: {
                    let point = load_lanes(e, read);
                    let position = load_lanes(e, work + 0xd0);
                    let normal = load_lanes(e, work + 0xc0);
                    let difference = lanes_op(point, position, sub);
                    let product = lanes_op(difference, normal, mul);
                    let high = sse(product[2], normal[3], add);
                    let low = sse(product[1], product[0], add);
                    let distance = sse(high, low, add);
                    let limit = e.mem.u32(plane);
                    let reach = x87_add(x87_load32(limit), x87_load32(margin));
                    let distance_value = x87_load32(distance);
                    if reach < distance_value {
                        break 'point;
                    }
                    let excess = x87_store32(x87_sub(distance_value, x87_load32(limit)));
                    let from_first = lanes_op(point, load_lanes(e, work + 0x110), sub);
                    let from_second = lanes_op(point, load_lanes(e, work + 0x120), sub);
                    let first = lanes_op(
                        cross(load_lanes(e, work + 0xf0), from_first),
                        load_lanes(e, work + 0xe0),
                        sub,
                    );
                    let second = cross(load_lanes(e, work + 0x100), from_second);
                    let turning = lane_sum(lanes_op(lanes_op(first, second, sub), normal, mul));
                    let rate = x87_mul(x87_load32(turning), span_value);
                    let growth = x87_store32(x87_add(x87_load32(excess), rate));
                    let allowed = x87_mul(x87_mul(span_value, e.mem.f64(HALF)), span_value);
                    let allowed =
                        x87_store32(x87_mul(allowed, x87_load32(e.mem.u32(state + 0x18))));
                    if x87_load32(allowed) < x87_load32(growth) {
                        break 'point;
                    }
                    if x87_load32(e.mem.u32(plane)) > distance_value {
                        let lower = x87_load32(start);
                        if x87_load32(e.mem.u32(state + 0x80)) == lower {
                            let first_time = x87_store32(lower);
                            e.mem.set_u32(out, first_time);
                            best = first_time;
                            copy_vector(e, read, out + 0x10);
                        } else {
                            let point_w = x87_quiet_bits(e.mem.u32(read + 0xc));
                            let answer = typed_call!(FAMILY,0x00db_4ca0, crate::havok::link_ops::hkpcontinuousgsk::collide_point_with_plane_final(e, state_ptr, Ptr::new(plane), Ptr::new(read), x87_quiet_bits(previous), x87_store32(lower), point_w, x87_store32(distance_value), x87_quiet_bits(turning), Ptr::new(out)));
                            best = answer.to_bits();
                        }
                        break 'point;
                    }
                    // The point is moved to the front part of the array.
                    let moved = load_lanes(e, read);
                    let front = load_lanes(e, write);
                    store_lanes(e, read, front);
                    store_lanes(e, write, moved);
                    e.mem.set_u32(write + 0xc, x87_store32(distance_value));
                    kept += 1;
                    write += 0x10;
                    let beyond =
                        x87_store32(x87_sub(distance_value, x87_load32(e.mem.u32(plane + 4))));
                    let two = e.mem.f64(TWO);
                    let scaled = x87_store32(x87_mul(
                        x87_mul(x87_load32(beyond), two),
                        x87_load32(e.mem.u32(state + 0x1c)),
                    ));
                    if x87_load32(scaled) > x87_mul(span_value, span_value) {
                        break 'point;
                    }
                    let gap = x87_store32(x87_sub(
                        x87_load32(e.mem.u32(plane)),
                        x87_load32(e.mem.u32(plane + 4)),
                    ));
                    let wide = x87_store32(x87_mul(
                        x87_mul(two, x87_load32(gap)),
                        x87_load32(e.mem.u32(state + 0x1c)),
                    ));
                    let root = e.call(X87_SQRT, &args![x87_load32(scaled)]).f64();
                    let mut reach_time = x87_quiet_bits(x87_store32(root));
                    let turning_value = x87_load32(turning);
                    let rate_factor = x87_load32(e.mem.u32(state + 0x1c));
                    if turning_value < 0.0 || turning_value.is_nan() {
                        let negated = x87_store32(x87_mul(-turning_value, rate_factor));
                        if x87_load32(reach_time) < x87_load32(negated) {
                            reach_time = x87_quiet_bits(negated);
                        }
                    } else {
                        let doubled = x87_mul(turning_value, rate_factor);
                        let doubled = x87_add(doubled, doubled);
                        reach_time = x87_store32(x87_add(doubled, x87_load32(reach_time)));
                    }
                    if span_value < x87_load32(reach_time) {
                        break 'point;
                    }
                    let wide_root = e.call(X87_SQRT, &args![x87_load32(wide)]).f64();
                    let wide_time = x87_store32(wide_root);
                    let total = x87_store32(x87_add(x87_load32(wide_time), x87_load32(reach_time)));
                    let third = x87_quiet_bits(e.mem.u32(plane + 8));
                    reach_time = if x87_load32(third) < x87_load32(total) {
                        total
                    } else {
                        third
                    };
                    let next = x87_store32(x87_add(x87_load32(reach_time), x87_load32(start)));
                    let later = x87_load32(next) > x87_load32(candidate);
                    if !later {
                        candidate = x87_quiet_bits(next);
                    }
                }
                read += 0x10;
                counter = counter.wrapping_sub(1);
            }
            let best_value = x87_load32(best);
            let start_value = x87_load32(start);
            if best_value < start_value {
                return;
            }
            let candidate_value = x87_load32(candidate);
            let continues =
                candidate_value != start_value || best_value > start_value || best_value.is_nan();
            if !continues {
                return;
            }
            previous = x87_store32(start_value);
            start = x87_store32(candidate_value);
            if kept == 0 {
                return;
            }
        }
    });
}
// Typed from 00db54b0
#[allow(clippy::too_many_arguments)]
pub fn refine_impact(
    e: &mut Engine,
    this: Ptr,
    limits: Ptr,
    gsk: Ptr,
    closest_query: u32,
    direction: Ptr,
    rates: Ptr,
    lower_time: u32,
    upper_time: u32,
    lower_distance: u32,
    upper_distance: u32,
    result: Ptr,
) {
    e.with_stack(0x260, |e, frame| {
        let s = frame.addr();
        let this = this.addr();
        let limits = limits.addr();
        let gsk = gsk.addr();
        let direction = direction.addr();
        let rates = rates.addr();
        let result = result.addr();
        let (mut closest_query, mut lower_time, mut upper_time) =
            (closest_query, lower_time, upper_time);
        let (mut lower_distance, mut upper_distance) = (lower_distance, upper_distance);

        let first = e.mem.u32(this);
        let second = e.mem.u32(this + 4);
        let shape_a = e.mem.u32(first);
        let shape_b = e.mem.u32(second);
        let radii = x87_store32(x87_add(
            float_at(e, shape_a + 0x10),
            float_at(e, shape_b + 0x10),
        ));
        let slope = x87_store32(x87_div(
            x87_sub(x87_load32(upper_distance), x87_load32(lower_distance)),
            x87_sub(x87_load32(upper_time), x87_load32(lower_time)),
        ));
        e.mem.set_u32(s + 0x78, slope);

        let mut counter = 0u32;
        let mut fraction;
        let mut distance;
        loop {
            let first = e.mem.u32(this);
            let second = e.mem.u32(this + 4);
            let mut span = x87_store32(x87_sub(
                x87_load32(upper_distance),
                x87_load32(lower_distance),
            ));
            let negated_tolerance = -float_at(e, limits + 0x10);
            let span_value = x87_load32(span);
            let inside = negated_tolerance < span_value;
            if inside {
                upper_time = x87_quiet_bits(lower_time);
                span = x87_quiet_bits(e.mem.u32(HALF_FLOAT));
            }
            let target = float_at(e, limits);
            let gap = x87_store32(x87_sub(x87_load32(upper_distance), target));
            let gap = x87_store32(x87_load32(gap).abs());
            let close = float_at(e, limits + 0x10) > x87_load32(gap);
            if close {
                e.mem.set_u8(s + 0x13, 1);
                closest_query = 0;
                fraction = x87_store32(x87_load32(upper_time));
            } else {
                e.mem.set_u8(s + 0x13, 0);
                let mut weight = x87_store32(x87_div(
                    x87_sub(target, x87_load32(lower_distance)),
                    x87_load32(span),
                ));
                let above_lower = x87_load32(weight) > e.mem.f64(LOWER_FRACTION);
                if !above_lower {
                    weight = x87_quiet_bits(e.mem.u32(LOWER_FRACTION_FLOAT));
                }
                let below_upper = x87_load32(weight) < e.mem.f64(UPPER_FRACTION);
                if !below_upper {
                    weight = x87_quiet_bits(e.mem.u32(UPPER_FRACTION_FLOAT));
                }
                let weight = x87_load32(weight);
                fraction = x87_store32(x87_add(
                    x87_mul(x87_load32(lower_time), x87_sub(1.0, weight)),
                    x87_mul(weight, x87_load32(upper_time)),
                ));
            }
            let time_record = e.mem.u32(this + 0xc);
            let step = x87_store32(x87_mul(
                float_at(e, time_record + 0x58),
                x87_load32(fraction),
            ));
            let start = quiet_word(e, time_record + 0x50);
            let body_a = e.mem.u32(first + 8);
            typed_call!(FAMILY,0x00cf_1710, crate::havok::manifold_ops::hkswepttransformutil::hk_swept_transform_util_lerp2_ha(e, Ptr::new(body_a + 0x40), f32::from_bits(start), f32::from_bits(step), Ptr::new(s + 0xe0)));
            let body_b = e.mem.u32(second + 8);
            typed_call!(FAMILY,0x00cf_1710, crate::havok::manifold_ops::hkswepttransformutil::hk_swept_transform_util_lerp2_ha(e, Ptr::new(body_b + 0x40), f32::from_bits(start), f32::from_bits(step), Ptr::new(s + 0x220)));
            typed_call!(FAMILY,0x00cb_22f0, crate::havok::maths::set_mul_inverse_mul(e, Ptr::new(s + 0x1e0), Ptr::new(s + 0xe0), Ptr::new(s + 0x220)));

            if closest_query != 0 {
                typed_call!(FAMILY,0x00da_ad40, crate::havok::numeric_ops::hkpgsk::hkp_gsk_get_closest_feature(e, Ptr::new(gsk), Ptr::new(shape_a), Ptr::new(shape_b), Ptr::new(s + 0x1e0), Ptr::new(s + 0x80)));
                if e.mem.u32(gsk) == 1 {
                    copy_vector(e, gsk + 0x20, s + 0x90);
                } else if e.mem.u32(gsk + 4) == 1 {
                    let closest = load_lanes(e, s + 0x80);
                    let along = lanes_op([closest[3]; 4], closest, mul);
                    let feature = lanes_op(along, load_lanes(e, gsk + 0xa0), add);
                    store_lanes(e, s + 0x90, feature);
                } else {
                    copy_vector(e, gsk + 0x130, s + 0x90);
                }
            } else {
                let count = e.mem.u32(gsk + 4);
                let columns = [0x1e0, 0x1f0, 0x200, 0x210].map(|at| load_lanes(e, s + at));
                let mut index = count.wrapping_sub(1) as i32;
                loop {
                    let at = (index as u32)
                        .wrapping_add(0xe)
                        .wrapping_shl(4)
                        .wrapping_add(gsk);
                    let point = load_lanes(e, at);
                    let toward_y = lanes_op([point[1]; 4], columns[1], mul);
                    let toward_x = lanes_op([point[0]; 4], columns[0], mul);
                    let partial = lanes_op(toward_y, toward_x, add);
                    let toward_z = lanes_op([point[2]; 4], columns[2], mul);
                    let toward_z = lanes_op(toward_z, columns[3], add);
                    store_lanes(e, at.wrapping_sub(0x40), lanes_op(partial, toward_z, add));
                    index = index.wrapping_sub(1);
                    if index < 0 {
                        break;
                    }
                }
                let rotation = [0xe0, 0xf0, 0x100].map(|at| load_lanes(e, s + at));
                let [row_x, row_y, row_z] = transpose_rows(rotation);
                let vector = load_lanes(e, direction);
                let toward_y = lanes_op(row_y, [vector[1]; 4], mul);
                let toward_x = lanes_op([vector[0]; 4], row_x, mul);
                let partial = lanes_op(toward_y, toward_x, add);
                let toward_z = lanes_op(row_z, [vector[2]; 4], mul);
                store_lanes(e, s + 0x60, lanes_op(partial, toward_z, add));
                let (count_a, count_b) = (e.mem.u32(gsk), e.mem.u32(gsk + 4));
                typed_call!(FAMILY,0x00da_8a00, crate::havok::geometry_ops::hkpgsk::hk_gsk_recalc_contact_internal(e, Ptr::new(gsk + 0x20), Ptr::new(gsk + 0xa0), count_a, count_b, Ptr::new(s + 0x60), Ptr::new(s + 0x90), Ptr::new(s + 0x80)));
            }

            distance = x87_store32(x87_sub(float_at(e, s + 0x8c), x87_load32(radii)));
            let closing = x87_store32(x87_sub(x87_load32(distance), target));
            let closing = x87_store32(x87_load32(closing).abs());
            let within = float_at(e, limits + 0x10) > x87_load32(closing);
            let flat = x87_load32(lower_time) == x87_load32(upper_time);
            if within || e.mem.u8(s + 0x13) != 0 || flat {
                break;
            }
            let beyond = target > x87_load32(distance);
            if beyond {
                upper_time = x87_quiet_bits(fraction);
                upper_distance = x87_store32(x87_load32(distance));
            } else {
                lower_time = x87_quiet_bits(fraction);
                lower_distance = x87_store32(x87_load32(distance));
            }
            counter += 1;
            if counter >= 10 {
                break;
            }
        }

        let time_record = e.mem.u32(this + 0xc) + 0x50;
        let minimal = quiet_word(e, limits + 0xc);
        let stepped = x87_store32(x87_mul(float_at(e, time_record + 8), x87_load32(fraction)));
        let longer = x87_load32(minimal) > x87_load32(stepped)
            || x87_load32(minimal).is_nan()
            || x87_load32(stepped).is_nan();
        let reach = if longer { minimal } else { stepped };
        let time = x87_store32(x87_add(float_at(e, time_record), x87_load32(reach)));
        e.mem.set_u32(s + 0x2c, time);
        let best = float_at(e, result + 0x3030);
        let time_value = x87_load32(time);
        let improves = best > time_value;
        if !improves {
            return;
        }
        let span_end = x87_sub(float_at(e, time_record + 4), float_at(e, limits + 0xc));
        let fits = span_end > time_value;
        if !fits {
            return;
        }

        let first = e.mem.u32(this);
        let shape_a = e.mem.u32(first);
        typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(s + 0x1d0), Ptr::new(s + 0xe0), Ptr::new(s + 0x90)));
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(s + 0x40), Ptr::new(s + 0xe0), Ptr::new(s + 0x80)));
        let offset = x87_store32(x87_sub(-float_at(e, shape_a + 0x10), x87_load32(distance)));
        e.mem.set_u32(s + 0x1c, 2);
        let normal = load_lanes(e, s + 0x40);
        let distance_word = x87_store32(x87_load32(distance));
        e.mem.set_u32(s + 0x4c, distance_word);
        store_lanes(
            e,
            s + 0x50,
            [normal[0], normal[1], normal[2], distance_word],
        );
        let scaled = lanes_op([offset; 4], normal, mul);
        let point = lanes_op(scaled, load_lanes(e, s + 0x1d0), add);
        store_lanes(e, s + 0x30, point);

        let second = e.mem.u32(this + 4);
        let shape_b = e.mem.u32(second);
        let speed_direction;
        if e.mem.u32(shape_b + 0xc) == 3 {
            let count = e.mem.u8(gsk + 4);
            write_feature_keys(e, s + 0x13, s + 0x14, count, gsk + 0xec);
            let code = e
                .vcall(
                    shape_b,
                    0x40,
                    &args![
                        s + 0x14,
                        s + 0x13,
                        s + 0x30,
                        s + 0x220,
                        shape_a,
                        s + 0xe0,
                        s + 0x50
                    ],
                )
                .u32();
            speed_direction = load_lanes(e, s + 0x50);
            store_lanes(e, s + 0x40, speed_direction);
            e.mem.set_u32(s + 0x1c, code);
            if code == 0 && record_blocks(e, this) {
                return;
            }
        } else if e.mem.u32(shape_a + 0xc) == 3 {
            let count = e.mem.u8(gsk);
            write_feature_keys(e, s + 0x13, s + 0x14, count, gsk + 0x2c);
            let mask = load_lanes(e, NEGATE_XYZ);
            let normal = load_lanes(e, s + 0x40);
            let along = lanes_op([normal[3]; 4], normal, mul);
            let around = lanes_op(along, load_lanes(e, s + 0x30), add);
            store_lanes(e, s + 0xd0, around);
            let flipped = [0, 1, 2, 3].map(|lane| normal[lane] ^ mask[lane]);
            store_lanes(e, s + 0x50, flipped);
            let code = e
                .vcall(
                    shape_a,
                    0x40,
                    &args![
                        s + 0x14,
                        s + 0x13,
                        s + 0xd0,
                        s + 0xe0,
                        shape_b,
                        s + 0x220,
                        s + 0x50
                    ],
                )
                .u32();
            let back = load_lanes(e, s + 0x50);
            speed_direction = [0, 1, 2, 3].map(|lane| back[lane] ^ mask[lane]);
            store_lanes(e, s + 0x50, speed_direction);
            store_lanes(e, s + 0x40, speed_direction);
            e.mem.set_u32(s + 0x1c, code);
            if code == 0 && record_blocks(e, this) {
                return;
            }
        } else {
            speed_direction = load_lanes(e, s + 0x40);
        }

        // The closing speed along the direction.
        let code = e.mem.u32(s + 0x1c);
        let time_value = float_at(e, s + 0x2c);
        let first = e.mem.u32(this);
        let second = e.mem.u32(this + 4);
        let body_a = e.mem.u32(first + 8);
        let body_b = e.mem.u32(second + 8);
        let fraction_a = motion_fraction(e, body_a, time_value);
        let position_a = blended_position(e, body_a, fraction_a);
        let fraction_b = motion_fraction(e, body_b, time_value);
        let position_b = blended_position(e, body_b, fraction_b);
        let contact = load_lanes(e, s + 0x30);
        let from_a = lanes_op(contact, position_a, sub);
        let from_b = lanes_op(contact, position_b, sub);
        let rate_a = load_lanes(e, rates);
        let rate_b = load_lanes(e, rates + 0x10);
        let own = load_lanes(e, this + 0x70);
        let sign = load_lanes(e, SIGN_MASK);
        let negated = [0, 1, 2, 3].map(|lane| own[lane] ^ sign[lane]);
        let turning_a = lanes_op(cross(rate_a, from_a), negated, add);
        let relative = lanes_op(turning_a, cross(rate_b, from_b), sub);
        let speed = lane_sum(lanes_op(relative, speed_direction, mul));
        let speed = x87_store32(x87_load32(speed));
        e.mem.set_u32(s + 0x24, speed);

        if code == 1 && x87_load32(speed) > float_at(e, NEGATIVE_EPSILON) {
            // The speed is bounded with the shape's points: the bound, the two inertia
            // vectors and the work state go to the frame at `s + 0x120`.
            e.mem.set_u32(s + 0x1a0, x87_quiet_bits(fraction));
            let time_record = e.mem.u32(this + 0xc);
            let time_scale = quiet_word(e, time_record + 0x58);
            let scale_a = x87_store32(x87_mul(float_at(e, body_a + 0x5c), x87_load32(time_scale)));
            let scale_b = x87_store32(x87_mul(x87_load32(time_scale), float_at(e, body_b + 0x5c)));
            let inertia_a = lanes_op([scale_a; 4], load_lanes(e, body_a + 0x90), mul);
            let inertia_b = lanes_op([scale_b; 4], load_lanes(e, body_b + 0x90), mul);
            store_lanes(e, s + 0x180, inertia_a);
            store_lanes(e, s + 0x190, inertia_b);
            let turn_a = cross(inertia_a, speed_direction);
            let turn_b = cross(inertia_b, speed_direction);
            let length_a = f32::from_bits(lane_sum(lanes_op(turn_a, turn_a, mul)))
                .sqrt()
                .to_bits();
            let length_b = f32::from_bits(lane_sum(lanes_op(turn_b, turn_b, mul)))
                .sqrt()
                .to_bits();
            let weighted_a = x87_store32(x87_mul(float_at(e, body_a + 0xa0), x87_load32(length_a)));
            let weighted_b = x87_store32(x87_mul(float_at(e, body_b + 0xa0), x87_load32(length_b)));
            let along_own = lane_sum(lanes_op(own, speed_direction, mul));
            let weighted = x87_store32(x87_add(x87_load32(weighted_a), x87_load32(weighted_b)));
            let bound = x87_store32(x87_add(x87_load32(weighted), x87_load32(along_own)));
            e.mem.set_u32(s + 0x164, bound);
            e.mem.set_u32(s + 0x120, body_a);
            e.mem.set_u32(s + 0x124, body_b);
            e.mem.set_u32(s + 0x160, time_record + 0x50);
            store_lanes(e, s + 0x170, own);
            let radius_sum = x87_store32(x87_add(
                float_at(e, shape_b + 0x10),
                float_at(e, shape_a + 0x10),
            ));
            e.mem.set_u32(s + 0x134, radius_sum);
            let count = e.vcall(shape_a, 0x2c, &args![]).u32();
            e.mem.set_u32(s + 0x130, count);
            e.mem.set_u32(s + 0x12c, count);
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let cursor = e.mem.u32(router);
            let end =
                (count.wrapping_mul(16).wrapping_add(0x7f) & 0xffff_ff80).wrapping_add(cursor);
            e.mem.set_u32(router, end);
            e.mem.set_u32(s + 0x128, cursor);
            e.vcall(shape_a, 0x30, &args![cursor]);
            let squared_b = x87_store32(x87_mul(
                x87_mul(float_at(e, body_b + 0xa0), float_at(e, s + 0x19c)),
                float_at(e, s + 0x19c),
            ));
            let squared_a = x87_store32(x87_mul(
                x87_mul(float_at(e, body_a + 0xa0), float_at(e, s + 0x18c)),
                float_at(e, s + 0x18c),
            ));
            let total = x87_store32(x87_add(x87_load32(squared_b), x87_load32(squared_a)));
            e.mem.set_u32(s + 0x138, total);
            let divisor = x87_add(float_at(e, s + 0x138), e.mem.f64(EPSILON));
            e.mem.set_u32(s + 0x13c, x87_store32(x87_div(1.0, divisor)));
            typed_call!(FAMILY,0x004b_4ab0, crate::havok::maths::rows_times_vector(e, Ptr::new(s + 0x140), Ptr::new(s + 0x220), Ptr::new(s + 0x40)));
            copy_vector(e, gsk + 0xe0, s + 0x150);
            if e.mem.u32(s + 0x128) != 0 {
                e.mem.set_f32(s + 0x1b0, 1.0);
                typed_call!(FAMILY,0x00db_4e40, crate::havok::continuous_impact::sweep_points(e, Ptr::new(s + 0x120), Ptr::new(limits), Ptr::new(s + 0x1b0)));
                let released = e.mem.u32(s + 0x128);
                let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                e.mem.set_u32(router, released);
                let reached = float_at(e, s + 0x1b0) < 1.0;
                if reached {
                    typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(s + 0xd0), Ptr::new(s + 0xe0), Ptr::new(s + 0x1c0)));
                    copy_vector(e, s + 0xd0, s + 0x30);
                }
            }
        }

        // The speed is limited by the slope of the distances.
        let slope = x87_load32(e.mem.u32(s + 0x78));
        let speed_value = x87_load32(e.mem.u32(s + 0x24));
        if speed_value > slope {
            let scaled = x87_mul(speed_value, e.mem.f64(VELOCITY_DIVISOR));
            let slower = scaled < slope;
            if slower {
                e.mem.set_u32(s + 0x24, x87_store32(slope));
            } else {
                let time_word = quiet_word(e, s + 0x2c);
                let body_a = e.mem.u32(e.mem.u32(this) + 8);
                let body_b = e.mem.u32(e.mem.u32(this + 4) + 8);
                let error = typed_call!(FAMILY,0x00db_49b0, crate::havok::callback_ops::hkpcontinuousgsk::calc_point_velocity_assuming_angular_velocity_error(e, Ptr::new(rates), Ptr::new(body_b), Ptr::new(body_a), Ptr::<()>::new(s + 0x30), Ptr::<()>::new(s + 0x40), Ptr::<()>::new(this + 0x70), time_word));
                e.mem.set_u32(s + 0x24, error.to_bits());
                if f64::from(error) > e.mem.f64(ZERO) {
                    e.mem.set_u32(s + 0x24, 0);
                }
            }
        }

        let time_record = e.mem.u32(this + 0xc) + 0x50;
        let velocity = x87_store32(x87_mul(
            float_at(e, time_record + 0xc),
            float_at(e, s + 0x24),
        ));
        e.mem.set_u32(s + 0x24, velocity);
        for at in [
            0xa0, 0xa4, 0xa8, 0xac, 0xb4, 0xb8, 0xbc, 0xc0, 0xc4, 0xc8, 0xcc,
        ] {
            e.mem.set_u32(s + at, 0);
        }
        let record_float = quiet_word(e, RECORD_FLOAT);
        e.mem.set_u32(s + 0xb0, record_float);
        typed_call!(FAMILY,0x00da_9790, crate::havok::gsk::export_cache(e, Ptr::new(gsk), Ptr::new(s + 0x60)));

        let time_word = quiet_word(e, s + 0x2c);
        let callbacks = e.mem.u32(this + 0x10);
        let time_record_base = e.mem.u32(this + 0xc);
        let first = e.mem.u32(this);
        let second = e.mem.u32(this + 4);
        let accepted = e
            .vcall(
                callbacks,
                0x1c,
                &args![
                    first,
                    second,
                    time_record_base,
                    result,
                    time_word,
                    s + 0x30,
                    s + 0x60,
                    s + 0x24,
                    s + 0xa0
                ],
            )
            .u32();
        if accepted != 0 {
            return;
        }
        let best = float_at(e, result + 0x3030);
        if best != e.mem.f64(NO_TIME) {
            let callbacks = e.mem.u32(this + 0x10);
            let record_key = e.mem.u32(result + 4);
            e.vcall(callbacks, 0x20, &args![record_key, result + 0x3050]);
        }
        let velocity = quiet_word(e, s + 0x24);
        e.mem.set_u32(result + 0x3034, velocity);
        copy_vector(e, s + 0x30, result + 0x3010);
        copy_vector(e, s + 0x40, result + 0x3020);
        let time_word = quiet_word(e, s + 0x2c);
        e.mem.set_u32(result + 0x3030, time_word);
        for word in 0..12 {
            let value = e.mem.u32(s + 0xa0 + 4 * word);
            e.mem.set_u32(result + 0x3050 + 4 * word, value);
        }
        for word in 0..4 {
            let value = e.mem.u32(s + 0x60 + 4 * word);
            e.mem.set_u32(result + 0x3040 + 4 * word, value);
        }
    });
}
// Typed from 00db60c0
#[allow(clippy::too_many_arguments)]
pub fn find_impact(
    e: &mut Engine,
    this: Ptr,
    scale: u32,
    minimum: u32,
    target: u32,
    keys: Ptr,
    closest: Ptr,
    result: Ptr,
) {
    e.with_stack(0x4b0, |e, frame| {
        let s = frame.addr();
        let this = this.addr();
        let keys = keys.addr();
        let closest = closest.addr();
        let result = result.addr();
        let gsk = s + 0x2f0;
        let state = s + 0x180;
        let plane = s + 0x8c;

        let time_record = e.mem.u32(this + 0xc);
        let limits = e.mem.u32(time_record + 0x60);
        // The plane handed to `collide_points_with_plane`: the target, the minimum, the
        // smallest step, the floor of the time and the tolerance.
        e.mem.set_u32(plane, x87_quiet_bits(target));
        e.mem.set_u32(plane + 4, x87_quiet_bits(minimum));
        let tolerance = x87_store32(x87_mul(float_at(e, limits + 0x30), x87_load32(scale)));
        e.mem.set_u32(plane + 0x10, tolerance);
        let reach = x87_load32(x87_store32(x87_mul(
            x87_load32(scale),
            float_at(e, limits + 0x20),
        )));
        let lowest = float_at(e, limits + 0x24);
        let basis = if lowest < reach { reach } else { lowest };
        let basis = x87_store32(basis);
        let minimum_step = x87_store32(x87_mul(float_at(e, time_record + 0x5c), x87_load32(basis)));
        e.mem.set_u32(plane + 8, minimum_step);
        let floor_word = quiet_word(e, limits + 0x38);
        e.mem.set_u32(plane + 0xc, floor_word);

        let first = e.mem.u32(this);
        let second = e.mem.u32(this + 4);
        let shape_a = e.mem.u32(first);
        let body_a = e.mem.u32(first + 8);
        let shape_b = e.mem.u32(second);
        let body_b = e.mem.u32(second + 8);
        let step_scale = quiet_word(e, time_record + 0x58);
        let scale_a = x87_store32(x87_mul(float_at(e, body_a + 0x5c), x87_load32(step_scale)));
        let scale_b = x87_store32(x87_mul(x87_load32(step_scale), float_at(e, body_b + 0x5c)));
        let inertia_a = lanes_op([scale_a; 4], load_lanes(e, body_a + 0x90), mul);
        let inertia_b = lanes_op([scale_b; 4], load_lanes(e, body_b + 0x90), mul);
        store_lanes(e, s + 0x1e0, inertia_a);
        store_lanes(e, s + 0x1f0, inertia_b);

        // The `hkpGsk` on the frame: the point counts and the key counts of the two shapes.
        let counts = u32::from(e.mem.u8(keys + 10));
        e.mem.set_u32(gsk, u32::from(e.mem.u8(keys + 8)));
        e.mem.set_u32(gsk + 4, u32::from(e.mem.u8(keys + 9)));
        e.mem.set_u32(gsk + 8, counts & 0xf);
        e.mem.set_u32(gsk + 0xc, counts >> 4);
        let count_a = e.mem.u32(gsk);
        e.vcall(shape_a, 0x3c, &args![keys, count_a, gsk + 0x20]);
        let count_b = e.mem.u32(gsk + 4);
        let count_a = e.mem.u32(gsk);
        e.vcall(
            shape_b,
            0x3c,
            &args![keys + 2 * count_a, count_b, gsk + 0xe0],
        );

        let tolerance_value = x87_load32(tolerance);
        let target_value = x87_load32(target);
        let own = load_lanes(e, this + 0x70);
        let sign_mask = load_lanes(e, SIGN_MASK);

        let mut lower_distance = quiet_word(e, closest + 0xc);
        let mut distance_word = lower_distance;
        store_lanes(e, s + 0xa0, [0; 4]);
        let mut time_word = 0u32;
        let mut previous_time = 0u32;
        let limit_word = x87_store32(x87_add(tolerance_value, target_value));
        let limit = x87_load32(limit_word);
        let mut query = 1u32;
        let mut touched = false;
        let mut settled = false;

        'done: {
            let skip_first_loop = x87_load32(distance_word) <= limit;
            if !skip_first_loop {
                loop {
                    let remaining = x87_store32(x87_sub(1.0, x87_load32(time_word)));
                    if x87_load32(remaining) <= 0.0 {
                        break 'done;
                    }
                    // The speed the distance can fall at, from the rotation of the bodies.
                    let vector = load_lanes(e, closest);
                    let turn_a = cross(load_lanes(e, s + 0x1e0), vector);
                    let length_a = f32::from_bits(lane_sum(lanes_op(turn_a, turn_a, mul)))
                        .sqrt()
                        .to_bits();
                    let weighted_a =
                        x87_store32(x87_mul(float_at(e, body_a + 0xa0), x87_load32(length_a)));
                    let turn_b = cross(load_lanes(e, s + 0x1f0), vector);
                    let length_b = f32::from_bits(lane_sum(lanes_op(turn_b, turn_b, mul)))
                        .sqrt()
                        .to_bits();
                    let weighted_b =
                        x87_store32(x87_mul(float_at(e, body_b + 0xa0), x87_load32(length_b)));
                    let along_own = lane_sum(lanes_op(own, vector, mul));
                    let weighted =
                        x87_store32(x87_add(x87_load32(weighted_a), x87_load32(weighted_b)));
                    let bound = x87_store32(x87_add(x87_load32(along_own), x87_load32(weighted)));
                    if x87_load32(bound) <= 0.0 {
                        break 'done;
                    }
                    let lead = x87_store32(x87_sub(
                        float_at(e, closest + 0xc),
                        x87_mul(x87_load32(remaining), x87_load32(bound)),
                    ));
                    if x87_load32(minimum) < x87_load32(lead) {
                        break 'done;
                    }
                    let drop =
                        x87_store32(x87_sub(float_at(e, closest + 0xc), x87_load32(minimum)));
                    let mut ratio = x87_store32(x87_div(x87_load32(drop), x87_load32(bound)));

                    let ratio_value = x87_load32(ratio);
                    let small = ratio_value < e.mem.f64(STEP_BOUND);
                    let own_below = x87_load32(along_own) < x87_load32(weighted);
                    if small && !settled && touched && own_below {
                        if e.mem.u32(state + 8) == 0 {
                            begin_point_state(
                                e,
                                state,
                                [shape_a, shape_b],
                                [body_a, body_b],
                                time_record + 0x50,
                                own,
                            );
                            if e.mem.u32(state + 8) == 0 {
                                settled = true;
                            }
                        }
                        if e.mem.u32(state + 8) != 0 {
                            e.mem.set_u32(state + 0x80, x87_quiet_bits(time_word));
                            e.mem.set_u32(state + 0x44, x87_quiet_bits(bound));
                            e.mem.set_f32(s + 0x160, 1.0);
                            typed_call!(FAMILY,0x00db_4e40, crate::havok::continuous_impact::sweep_points(e, Ptr::new(state), Ptr::new(plane), Ptr::new(s + 0x160)));
                            let reached = float_at(e, s + 0x160);
                            let gain = x87_store32(x87_sub(reached, x87_load32(time_word)));
                            let doubled = x87_add(ratio_value, ratio_value);
                            if doubled > x87_load32(gain) {
                                settled = true;
                            }
                            let better = ratio_value > x87_load32(gain);
                            if !better {
                                ratio = gain;
                            }
                        }
                    }

                    let ahead = x87_add(x87_load32(ratio), x87_load32(time_word));
                    let before_end = ahead < e.mem.f64(TIME_END) || ahead.is_nan();
                    if !before_end {
                        break 'done;
                    }
                    previous_time = x87_quiet_bits(time_word);
                    let sum = if x87_load32(minimum_step) > x87_load32(ratio) {
                        x87_add(x87_load32(minimum_step), x87_load32(time_word))
                    } else {
                        x87_add(x87_load32(ratio), x87_load32(time_word))
                    };
                    let sum = x87_store32(sum);
                    time_word = if 1.0 > x87_load32(sum) {
                        sum
                    } else {
                        1.0f32.to_bits()
                    };

                    // Both bodies move to the new time and the closest feature is found there.
                    lower_distance = quiet_word(e, closest + 0xc);
                    let step = x87_store32(x87_mul(
                        float_at(e, time_record + 0x58),
                        x87_load32(time_word),
                    ));
                    copy_vector(e, closest, s + 0xa0);
                    let start = quiet_word(e, time_record + 0x50);
                    typed_call!(FAMILY,0x00cf_1710, crate::havok::manifold_ops::hkswepttransformutil::hk_swept_transform_util_lerp2_ha(e, Ptr::new(body_a + 0x40), f32::from_bits(start), f32::from_bits(step), Ptr::new(s + 0x210)));
                    typed_call!(FAMILY,0x00cf_1710, crate::havok::manifold_ops::hkswepttransformutil::hk_swept_transform_util_lerp2_ha(e, Ptr::new(body_b + 0x40), f32::from_bits(start), f32::from_bits(step), Ptr::new(s + 0xd0)));
                    typed_call!(FAMILY,0x00cb_22f0, crate::havok::maths::set_mul_inverse_mul(e, Ptr::new(s + 0x120), Ptr::new(s + 0x210), Ptr::new(s + 0xd0)));
                    typed_call!(FAMILY,0x00da_ad40, crate::havok::numeric_ops::hkpgsk::hkp_gsk_get_closest_feature(e, Ptr::new(gsk), Ptr::new(shape_a), Ptr::new(shape_b), Ptr::new(s + 0x120), Ptr::new(s + 0xb0)));

                    let feature = load_lanes(e, s + 0xb0);
                    let columns = [0x210, 0x220, 0x230].map(|at| load_lanes(e, s + at));
                    let toward_y = lanes_op([feature[1]; 4], columns[1], mul);
                    let toward_x = lanes_op([feature[0]; 4], columns[0], mul);
                    let partial = lanes_op(toward_y, toward_x, add);
                    let toward_z = lanes_op([feature[2]; 4], columns[2], mul);
                    store_lanes(e, closest, lanes_op(partial, toward_z, add));

                    let along = lanes_op([feature[3]; 4], feature, mul);
                    let point = if e.mem.u32(gsk) == 1 {
                        load_lanes(e, gsk + 0x20)
                    } else if e.mem.u32(gsk + 4) == 1 {
                        lanes_op(along, load_lanes(e, gsk + 0xa0), add)
                    } else {
                        load_lanes(e, gsk + 0x130)
                    };
                    let offset =
                        lanes_op(lanes_op(point, along, sub), load_lanes(e, s + 0x150), sub);
                    let rotation = [0x120, 0x130, 0x140].map(|at| load_lanes(e, s + at));
                    let [row_x, row_y, row_z] = transpose_rows(rotation);
                    let toward_y = lanes_op(row_y, [offset[1]; 4], mul);
                    let toward_x = lanes_op([offset[0]; 4], row_x, mul);
                    let partial = lanes_op(toward_y, toward_x, add);
                    let toward_z = lanes_op(row_z, [offset[2]; 4], mul);
                    store_lanes(e, s + 0x1b0, lanes_op(partial, toward_z, add));
                    query = e.mem.u32(gsk + 0x14);

                    let new_distance = x87_store32(x87_sub(
                        x87_sub(float_at(e, s + 0xbc), float_at(e, shape_a + 0x10)),
                        float_at(e, shape_b + 0x10),
                    ));
                    e.mem.set_u32(closest + 0xc, new_distance);
                    distance_word = quiet_word(e, closest + 0xc);
                    let vector = load_lanes(e, closest);
                    let rotation = [0xd0, 0xe0, 0xf0].map(|at| load_lanes(e, s + at));
                    let [row_x, row_y, row_z] = transpose_rows(rotation);
                    let toward_y = lanes_op(row_y, [vector[1]; 4], mul);
                    let toward_x = lanes_op([vector[0]; 4], row_x, mul);
                    let partial = lanes_op(toward_y, toward_x, add);
                    let toward_z = lanes_op(row_z, [vector[2]; 4], mul);
                    store_lanes(e, s + 0x1a0, lanes_op(partial, toward_z, add));
                    touched = true;

                    let finished = x87_load32(distance_word) <= limit;
                    if finished {
                        break;
                    }
                }
            }

            // The secant rounds between the last two times.
            let mut lower_time = x87_quiet_bits(previous_time);
            let mut upper_time = x87_quiet_bits(time_word);
            let mut lower_value = x87_quiet_bits(lower_distance);
            let mut upper_value = x87_quiet_bits(distance_word);
            let radii = x87_store32(x87_add(
                float_at(e, shape_a + 0x10),
                float_at(e, shape_b + 0x10),
            ));
            let slope = x87_store32(x87_div(
                x87_sub(x87_load32(upper_value), x87_load32(lower_value)),
                x87_sub(x87_load32(upper_time), x87_load32(lower_time)),
            ));
            let negated_tolerance = -tolerance_value;
            let mut counter = 0u32;
            let mut fraction;
            let mut distance;
            loop {
                let mut span =
                    x87_store32(x87_sub(x87_load32(upper_value), x87_load32(lower_value)));
                let inside = negated_tolerance < x87_load32(span);
                if inside {
                    upper_time = x87_quiet_bits(lower_time);
                    span = x87_quiet_bits(e.mem.u32(HALF_FLOAT));
                }
                let gap = x87_store32(x87_sub(x87_load32(upper_value), target_value));
                let gap = x87_store32(x87_load32(gap).abs());
                let close = tolerance_value > x87_load32(gap);
                if close {
                    touched = true;
                    query = 0;
                    fraction = x87_quiet_bits(upper_time);
                } else {
                    touched = false;
                    let mut weight = x87_store32(x87_div(
                        x87_sub(target_value, x87_load32(lower_value)),
                        x87_load32(span),
                    ));
                    let above_lower = x87_load32(weight) > e.mem.f64(LOWER_FRACTION);
                    if !above_lower {
                        weight = x87_quiet_bits(e.mem.u32(LOWER_FRACTION_FLOAT));
                    }
                    let below_upper = x87_load32(weight) < e.mem.f64(UPPER_FRACTION);
                    if !below_upper {
                        weight = x87_quiet_bits(e.mem.u32(UPPER_FRACTION_FLOAT));
                    }
                    let weight = x87_load32(weight);
                    fraction = x87_store32(x87_add(
                        x87_mul(x87_load32(lower_time), x87_sub(1.0, weight)),
                        x87_mul(weight, x87_load32(upper_time)),
                    ));
                }
                let step = x87_store32(x87_mul(
                    float_at(e, time_record + 0x58),
                    x87_load32(fraction),
                ));
                let start = quiet_word(e, time_record + 0x50);
                typed_call!(FAMILY,0x00cf_1710, crate::havok::manifold_ops::hkswepttransformutil::hk_swept_transform_util_lerp2_ha(e, Ptr::new(body_a + 0x40), f32::from_bits(start), f32::from_bits(step), Ptr::new(s + 0x120)));
                typed_call!(FAMILY,0x00cf_1710, crate::havok::manifold_ops::hkswepttransformutil::hk_swept_transform_util_lerp2_ha(e, Ptr::new(body_b + 0x40), f32::from_bits(start), f32::from_bits(step), Ptr::new(s + 0x470)));
                typed_call!(FAMILY,0x00cb_22f0, crate::havok::maths::set_mul_inverse_mul(e, Ptr::new(s + 0x210), Ptr::new(s + 0x120), Ptr::new(s + 0x470)));

                if query != 0 {
                    typed_call!(FAMILY,0x00da_ad40, crate::havok::numeric_ops::hkpgsk::hkp_gsk_get_closest_feature(e, Ptr::new(gsk), Ptr::new(shape_a), Ptr::new(shape_b), Ptr::new(s + 0x210), Ptr::new(s + 0xb0)));
                    if e.mem.u32(gsk) == 1 {
                        copy_vector(e, gsk + 0x20, s + 0xc0);
                    } else if e.mem.u32(gsk + 4) == 1 {
                        let found = load_lanes(e, s + 0xb0);
                        let along = lanes_op([found[3]; 4], found, mul);
                        let feature = lanes_op(along, load_lanes(e, gsk + 0xa0), add);
                        store_lanes(e, s + 0xc0, feature);
                    } else {
                        copy_vector(e, gsk + 0x130, s + 0xc0);
                    }
                } else {
                    let count = e.mem.u32(gsk + 4);
                    let columns = [0x210, 0x220, 0x230, 0x240].map(|at| load_lanes(e, s + at));
                    let mut index = count.wrapping_sub(1) as i32;
                    loop {
                        let at = (index as u32)
                            .wrapping_add(0xe)
                            .wrapping_shl(4)
                            .wrapping_add(gsk);
                        let point = load_lanes(e, at);
                        let toward_y = lanes_op([point[1]; 4], columns[1], mul);
                        let toward_x = lanes_op([point[0]; 4], columns[0], mul);
                        let partial = lanes_op(toward_y, toward_x, add);
                        let toward_z = lanes_op([point[2]; 4], columns[2], mul);
                        let toward_z = lanes_op(toward_z, columns[3], add);
                        store_lanes(e, at.wrapping_sub(0x40), lanes_op(partial, toward_z, add));
                        index = index.wrapping_sub(1);
                        if index < 0 {
                            break;
                        }
                    }
                    let rotation = [0x120, 0x130, 0x140].map(|at| load_lanes(e, s + at));
                    let [row_x, row_y, row_z] = transpose_rows(rotation);
                    let vector = load_lanes(e, s + 0xa0);
                    let toward_y = lanes_op(row_y, [vector[1]; 4], mul);
                    let toward_x = lanes_op([vector[0]; 4], row_x, mul);
                    let partial = lanes_op(toward_y, toward_x, add);
                    let toward_z = lanes_op(row_z, [vector[2]; 4], mul);
                    store_lanes(e, s + 0x50, lanes_op(partial, toward_z, add));
                    let (count_a, count_b) = (e.mem.u32(gsk), e.mem.u32(gsk + 4));
                    typed_call!(FAMILY,0x00da_8a00, crate::havok::geometry_ops::hkpgsk::hk_gsk_recalc_contact_internal(e, Ptr::new(gsk + 0x20), Ptr::new(gsk + 0xa0), count_a, count_b, Ptr::new(s + 0x50), Ptr::new(s + 0xc0), Ptr::new(s + 0xb0)));
                }

                distance = x87_store32(x87_sub(float_at(e, s + 0xbc), x87_load32(radii)));
                let closing = x87_store32(x87_sub(x87_load32(distance), target_value));
                let closing = x87_store32(x87_load32(closing).abs());
                let within = tolerance_value > x87_load32(closing);
                let flat = x87_load32(lower_time) == x87_load32(upper_time);
                if within || touched || flat {
                    break;
                }
                let beyond = target_value > x87_load32(distance);
                if beyond {
                    upper_time = x87_quiet_bits(fraction);
                    upper_value = x87_store32(x87_load32(distance));
                } else {
                    lower_time = x87_quiet_bits(fraction);
                    lower_value = x87_store32(x87_load32(distance));
                }
                counter += 1;
                if counter >= 10 {
                    break;
                }
            }

            // The time found against the best time and the end of the span.
            let start_at = time_record + 0x50;
            let stepped = x87_store32(x87_mul(float_at(e, start_at + 8), x87_load32(fraction)));
            let floor_value = x87_load32(floor_word);
            let take_stepped = floor_value < x87_load32(stepped);
            let reach = if take_stepped { stepped } else { floor_word };
            let time = x87_store32(x87_add(float_at(e, start_at), x87_load32(reach)));
            let best = float_at(e, result + 0x3030);
            let time_value = x87_load32(time);
            let improves = best > time_value;
            if !improves {
                break 'done;
            }
            let span_end = x87_sub(float_at(e, start_at + 4), floor_value);
            let fits = span_end > time_value;
            if !fits {
                break 'done;
            }

            // The contact point and normal at the relative transform of the last round.
            typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(s + 0x2e0), Ptr::new(s + 0x120), Ptr::new(s + 0xc0)));
            typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(s + 0x70), Ptr::new(s + 0x120), Ptr::new(s + 0xb0)));
            let offset = x87_store32(x87_sub(-float_at(e, shape_a + 0x10), x87_load32(distance)));
            let normal = load_lanes(e, s + 0x70);
            let distance_stored = x87_store32(x87_load32(distance));
            store_lanes(
                e,
                s + 0x50,
                [normal[0], normal[1], normal[2], distance_stored],
            );
            e.mem.set_u32(s + 0x7c, distance_stored);
            let scaled = lanes_op([offset; 4], normal, mul);
            let point = lanes_op(scaled, load_lanes(e, s + 0x2e0), add);
            store_lanes(e, s + 0x60, point);

            let mut code = 2u32;
            let speed_direction;
            if e.mem.u32(shape_b + 0xc) == 3 {
                let count = e.mem.u8(gsk + 4);
                write_feature_keys(e, s + 0x17, s + 0x1c, count, gsk + 0xec);
                code = e
                    .vcall(
                        shape_b,
                        0x40,
                        &args![
                            s + 0x1c,
                            s + 0x17,
                            s + 0x60,
                            s + 0x470,
                            shape_a,
                            s + 0x120,
                            s + 0x50
                        ],
                    )
                    .u32();
                speed_direction = load_lanes(e, s + 0x50);
                store_lanes(e, s + 0x70, speed_direction);
                if code == 0 && record_blocks(e, this) {
                    break 'done;
                }
            } else if e.mem.u32(shape_a + 0xc) == 3 {
                let count = e.mem.u8(gsk);
                write_feature_keys(e, s + 0x17, s + 0x1c, count, gsk + 0x2c);
                let mask = load_lanes(e, NEGATE_XYZ);
                let normal = load_lanes(e, s + 0x70);
                let along = lanes_op([normal[3]; 4], normal, mul);
                let around = lanes_op(along, load_lanes(e, s + 0x60), add);
                store_lanes(e, s + 0x110, around);
                let flipped = [0, 1, 2, 3].map(|lane| normal[lane] ^ mask[lane]);
                store_lanes(e, s + 0x50, flipped);
                code = e
                    .vcall(
                        shape_a,
                        0x40,
                        &args![
                            s + 0x1c,
                            s + 0x17,
                            s + 0x110,
                            s + 0x120,
                            shape_b,
                            s + 0x470,
                            s + 0x50
                        ],
                    )
                    .u32();
                let back = load_lanes(e, s + 0x50);
                speed_direction = [0, 1, 2, 3].map(|lane| back[lane] ^ mask[lane]);
                store_lanes(e, s + 0x50, speed_direction);
                store_lanes(e, s + 0x70, speed_direction);
                if code == 0 && record_blocks(e, this) {
                    break 'done;
                }
            } else {
                speed_direction = load_lanes(e, s + 0x70);
            }

            // The closing speed along the normal.
            let time_float = x87_load32(time);
            let fraction_a = motion_fraction(e, body_a, time_float);
            let position_a = blended_position(e, body_a, fraction_a);
            let fraction_b = motion_fraction(e, body_b, time_float);
            let position_b = blended_position(e, body_b, fraction_b);
            let contact = load_lanes(e, s + 0x60);
            let from_a = lanes_op(contact, position_a, sub);
            let from_b = lanes_op(contact, position_b, sub);
            let negated = [0, 1, 2, 3].map(|lane| own[lane] ^ sign_mask[lane]);
            let turning_a = lanes_op(cross(load_lanes(e, s + 0x1e0), from_a), negated, add);
            let relative = lanes_op(turning_a, cross(load_lanes(e, s + 0x1f0), from_b), sub);
            let speed = lane_sum(lanes_op(relative, speed_direction, mul));
            let mut speed_word = x87_store32(x87_load32(speed));

            if code == 1 && x87_load32(speed_word) > float_at(e, NEGATIVE_EPSILON) {
                // The speed is bounded with the points of the first shape: the state at
                // `s + 0x250` is built like the one of the steps.
                let refined = s + 0x250;
                e.mem.set_u32(refined + 0x80, x87_quiet_bits(fraction));
                store_lanes(e, refined + 0x60, inertia_a);
                store_lanes(e, refined + 0x70, inertia_b);
                let turn_a = cross(inertia_a, speed_direction);
                let turn_b = cross(inertia_b, speed_direction);
                let length_a = f32::from_bits(lane_sum(lanes_op(turn_a, turn_a, mul)))
                    .sqrt()
                    .to_bits();
                let length_b = f32::from_bits(lane_sum(lanes_op(turn_b, turn_b, mul)))
                    .sqrt()
                    .to_bits();
                let weighted_a =
                    x87_store32(x87_mul(float_at(e, body_a + 0xa0), x87_load32(length_a)));
                let weighted_b =
                    x87_store32(x87_mul(float_at(e, body_b + 0xa0), x87_load32(length_b)));
                let along_own = lane_sum(lanes_op(own, speed_direction, mul));
                let weighted = x87_store32(x87_add(x87_load32(weighted_a), x87_load32(weighted_b)));
                let bound = x87_store32(x87_add(x87_load32(weighted), x87_load32(along_own)));
                e.mem.set_u32(refined + 0x44, bound);
                begin_point_state(
                    e,
                    refined,
                    [shape_a, shape_b],
                    [body_a, body_b],
                    time_record + 0x50,
                    own,
                );
                typed_call!(FAMILY,0x004b_4ab0, crate::havok::maths::rows_times_vector(e, Ptr::new(refined + 0x20), Ptr::new(s + 0x470), Ptr::new(s + 0x70)));
                copy_vector(e, gsk + 0xe0, refined + 0x30);
                let cursor = e.mem.u32(refined + 8);
                if cursor != 0 {
                    e.mem.set_f32(s + 0x160, 1.0);
                    typed_call!(FAMILY,0x00db_4e40, crate::havok::continuous_impact::sweep_points(e, Ptr::new(refined), Ptr::new(plane), Ptr::new(s + 0x160)));
                    let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                    e.mem.set_u32(router, cursor);
                    let reached = float_at(e, s + 0x160) < 1.0;
                    if reached {
                        typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(s + 0x110), Ptr::new(s + 0x120), Ptr::new(s + 0x170)));
                        copy_vector(e, s + 0x110, s + 0x60);
                    }
                }
            }

            // The speed is limited by the slope of the distances.
            let slope_value = x87_load32(slope);
            let speed_value = x87_load32(speed_word);
            if speed_value > slope_value {
                let scaled = x87_mul(speed_value, e.mem.f64(VELOCITY_DIVISOR));
                let slower = scaled < slope_value;
                if slower {
                    speed_word = x87_store32(slope_value);
                } else {
                    let error = typed_call!(FAMILY,0x00db_49b0, crate::havok::callback_ops::hkpcontinuousgsk::calc_point_velocity_assuming_angular_velocity_error(e, Ptr::<()>::new(s + 0x1e0), Ptr::new(body_b), Ptr::new(body_a), Ptr::<()>::new(s + 0x60), Ptr::<()>::new(s + 0x70), Ptr::<()>::new(this + 0x70), x87_quiet_bits(time)));
                    speed_word = error.to_bits();
                    if f64::from(error) > e.mem.f64(ZERO) {
                        speed_word = 0;
                    }
                }
            }

            let velocity =
                x87_store32(x87_mul(float_at(e, start_at + 0xc), x87_load32(speed_word)));
            for at in [
                0xd0, 0xd4, 0xd8, 0xdc, 0xe4, 0xe8, 0xec, 0xf0, 0xf4, 0xf8, 0xfc,
            ] {
                e.mem.set_u32(s + at, 0);
            }
            let record_float = quiet_word(e, RECORD_FLOAT);
            e.mem.set_u32(s + 0xe0, record_float);
            typed_call!(FAMILY,0x00da_9790, crate::havok::gsk::export_cache(e, Ptr::new(gsk), Ptr::new(s + 0xa0)));

            e.mem.set_u32(s + 0x28, velocity);
            let callbacks = e.mem.u32(this + 0x10);
            let accepted = e
                .vcall(
                    callbacks,
                    0x1c,
                    &args![
                        first,
                        second,
                        time_record,
                        result,
                        x87_quiet_bits(time),
                        s + 0x60,
                        s + 0xa0,
                        s + 0x28,
                        s + 0xd0
                    ],
                )
                .u32();
            if accepted != 0 {
                break 'done;
            }
            let best = float_at(e, result + 0x3030);
            if best != e.mem.f64(NO_TIME) {
                let callbacks = e.mem.u32(this + 0x10);
                let record_key = e.mem.u32(result + 4);
                e.vcall(callbacks, 0x20, &args![record_key, result + 0x3050]);
            }
            let velocity_word = quiet_word(e, s + 0x28);
            e.mem.set_u32(result + 0x3034, velocity_word);
            copy_vector(e, s + 0x60, result + 0x3010);
            copy_vector(e, s + 0x70, result + 0x3020);
            e.mem.set_u32(result + 0x3030, x87_quiet_bits(time));
            for word in 0..12 {
                let value = e.mem.u32(s + 0xd0 + 4 * word);
                e.mem.set_u32(result + 0x3050 + 4 * word, value);
            }
            for word in 0..4 {
                let value = e.mem.u32(s + 0xa0 + 4 * word);
                e.mem.set_u32(result + 0x3040 + 4 * word, value);
            }
        }

        // Whatever the point arrays took from the memory router is given back, and the cache
        // of the `hkpGsk` is exported if the closest feature was asked for.
        let reserved = e.mem.u32(state + 8);
        if reserved != 0 {
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            e.mem.set_u32(router, reserved);
        }
        if e.mem.u32(gsk + 0x14) != 0 {
            typed_call!(FAMILY,0x00da_9790, crate::havok::gsk::export_cache(e, Ptr::new(gsk), Ptr::new(keys)));
        }
    });
}
