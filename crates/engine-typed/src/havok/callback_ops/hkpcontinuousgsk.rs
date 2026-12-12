use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SIGN_MASK: u32 = 0x010c_44d0;
fn blended_position(e: &Engine, motion: u32, fraction: u32) -> Lanes {
    let spread = [fraction; 4];
    let ones = load_lanes(e, VECTOR_ONES);
    let from = lanes_op(
        lanes_op(ones, spread, sub),
        load_lanes(e, motion + 0x40),
        mul,
    );
    let to = lanes_op(load_lanes(e, motion + 0x50), spread, mul);
    lanes_op(from, to, add_lanes)
}
fn cross_dot(axis: Lanes, offset: Lanes, direction: Lanes) -> u32 {
    lane_sum(lanes_op(cross(axis, offset), direction, mul))
}
fn lane_sum(lanes: Lanes) -> u32 {
    let low = sse(lanes[1], lanes[0], add_lanes);
    sse(lanes[2], low, add_lanes)
}
fn lanes_op(dest: Lanes, source: Lanes, op: fn(f32, f32) -> f32) -> Lanes {
    [0, 1, 2, 3].map(|lane| sse(dest[lane], source[lane], op))
}
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.u32(addr + 4 * lane))
}
fn motion_fraction(e: &Engine, motion: u32, time: f64) -> u32 {
    let start = x87_load32(e.mem.u32(motion + 0x4c));
    let scale = x87_load32(e.mem.u32(motion + 0x5c));
    store_float(rounded(rounded(time - start) * scale))
}
fn mul(a: f32, b: f32) -> f32 {
    a * b
}
fn scaled_by_divisor(e: &Engine, dot: u32, divide: bool) -> f64 {
    let divisor = e.mem.f64(VELOCITY_DIVISOR);
    let value = x87_load32(dot);
    if divide {
        rounded(value / divisor)
    } else {
        rounded(value * divisor)
    }
}
fn sub(a: f32, b: f32) -> f32 {
    a - b
}
type Lanes = [u32; 4];
const VECTOR_ONES: u32 = 0x010e_c7f0;
const VELOCITY_DIVISOR: u32 = 0x0102_90f0;
fn add_lanes(a: f32, b: f32) -> f32 {
    a + b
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
fn shuffle(lanes: Lanes, order: [usize; 4]) -> Lanes {
    order.map(|lane| lanes[lane])
}
const GET_CLOSEST_FEATURE: u32 = 0x00da_ad40;
fn store_lanes(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn transpose_rows(rows: [Lanes; 3]) -> [Lanes; 3] {
    let [row0, row1, row2] = rows;
    [
        [row0[0], row1[0], row2[0], row2[1]],
        [row0[1], row1[1], row2[1], row2[3]],
        [row0[2], row1[2], row2[2], row2[3]],
    ]
}
// Typed from 00db49b0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn calc_point_velocity_assuming_angular_velocity_error(
    e: &mut Engine,
    axes: Ptr,
    second_motion: Ptr,
    first_motion: Ptr,
    point: Ptr,
    direction: Ptr,
    angular_velocity: Ptr,
    time: u32,
) -> f32 {
    let time = x87_load32(time);
    let direction = load_lanes(e, direction.addr());
    let mask = load_lanes(e, SIGN_MASK);
    let angular = load_lanes(e, angular_velocity.addr());
    let negated = [0, 1, 2, 3].map(|lane| angular[lane] ^ mask[lane]);
    let angular_term = lane_sum(lanes_op(negated, direction, mul));
    let point = load_lanes(e, point.addr());
    let axes = axes.addr();

    let fraction = motion_fraction(e, first_motion.addr(), time);
    let position = blended_position(e, first_motion.addr(), fraction);
    let offset = lanes_op(point, position, sub);
    let dot = cross_dot(load_lanes(e, axes), offset, direction);
    let value = x87_load32(dot);
    let divide = value > 0.0 || value.is_nan();
    let scaled = scaled_by_divisor(e, dot, divide);
    let partial = store_float(rounded(scaled + x87_load32(angular_term)));

    let fraction = motion_fraction(e, second_motion.addr(), time);
    let position = blended_position(e, second_motion.addr(), fraction);
    let offset = lanes_op(point, position, sub);
    let dot = cross_dot(load_lanes(e, axes + 0x10), offset, direction);
    let value = x87_load32(dot);
    let divide = value < 0.0 || value.is_nan();
    let scaled = scaled_by_divisor(e, dot, divide);
    f32::from_bits(store_float(rounded(x87_load32(partial) - scaled)))
}

// Typed from 00db52c0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn calc_separating_normal(
    e: &mut Engine,
    gsk: Ptr,
    transform_a: Ptr,
    transform_b: Ptr,
    shape_a: Ptr,
    shape_b: Ptr,
    out_normal: Ptr,
    out_second: Ptr,
) {
    e.with_stack(0x50, |e, frame| {
        let relative = frame.addr();
        let closest = relative + 0x40;
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(relative),
                transform_a,
                transform_b
            )
        );
        e.call(
            GET_CLOSEST_FEATURE,
            &args![gsk, shape_a, shape_b, relative, closest],
        );
        let a = load_lanes(e, closest);
        let spread = |lane: usize| [a[lane]; 4];
        let rows = [0, 0x10, 0x20].map(|row| load_lanes(e, transform_a.addr() + row));
        let toward_y = lanes_op(spread(1), rows[1], mul);
        let toward_x = lanes_op(spread(0), rows[0], mul);
        let partial = lanes_op(toward_y, toward_x, add_lanes);
        let toward_z = lanes_op(spread(2), rows[2], mul);
        store_lanes(e, out_normal.addr(), lanes_op(partial, toward_z, add_lanes));

        let gsk = gsk.addr();
        let along = lanes_op(spread(3), a, mul);
        let feature = if e.mem.u32(gsk) == 1 {
            load_lanes(e, gsk + 0x20)
        } else if e.mem.u32(gsk + 4) == 1 {
            lanes_op(along, load_lanes(e, gsk + 0xa0), add_lanes)
        } else {
            load_lanes(e, gsk + 0x130)
        };
        let distance = x87_load32(a[3]);
        let rotation = [0, 0x10, 0x20].map(|row| load_lanes(e, relative + row));
        let translation = load_lanes(e, relative + 0x30);
        let moved = lanes_op(lanes_op(feature, along, sub), translation, sub);
        let columns = transpose_rows(rotation);
        let spread = |lane: usize| [moved[lane]; 4];
        let toward_y = lanes_op(spread(1), columns[1], mul);
        let toward_x = lanes_op(spread(0), columns[0], mul);
        let toward_z = lanes_op(columns[2], spread(2), mul);
        let partial = lanes_op(toward_y, toward_x, add_lanes);
        store_lanes(e, out_second.addr(), lanes_op(partial, toward_z, add_lanes));
        let gap = rounded(distance - x87_load32(e.mem.u32(shape_a.addr() + 0x10)));
        let gap = rounded(gap - x87_load32(e.mem.u32(shape_b.addr() + 0x10)));
        e.mem.set_u32(out_normal.addr() + 0xc, store_float(gap));
    });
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
