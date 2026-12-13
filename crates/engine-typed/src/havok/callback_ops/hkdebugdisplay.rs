use super::layouts::HkDebugDisplay;
use super::{load_bits, load_vec, shufps, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const ARROW_HEAD_START: u32 = 0x0101_9de0;
const ARROW_HEAD_WIDTH: u32 = 0x010c_69c4;
const ARROW_HEAD_WIDTH_NEGATED: u32 = 0x010c_69c0;
const ARROW_MINIMUM_LENGTH_SQUARED: u32 = 0x0104_da4c;
const DISPLAY_LINE: u32 = 0x00c9_86c0;
const ONES_VECTOR: u32 = 0x010e_c7f0;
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

type Vec4 = [f32; 4];

const ABS_MASK: u32 = 0x0101_7d10;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn cross_rows(first: Vec4, second: Vec4) -> Vec4 {
    sub_lanes(
        mul_lanes(shufps(first, first, 0xd2), shufps(second, second, 0xc9)),
        mul_lanes(shufps(first, first, 0xc9), shufps(second, second, 0xd2)),
    )
}
fn mul_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn sub_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

const AMBIENT_BLUE: u32 = 0x010c_6850;
const AMBIENT_GREEN: u32 = 0x0101_81bc;
const BYTE_TO_UNIT: u32 = 0x0102_31e8;
const DEBUG_DISPLAY_SINGLETON: u32 = 0x0126_81e0;
const DISPLAY_TRIANGLE: u32 = 0x00c9_8720;
const KEY_SCALE: u32 = 0x0101_6264;
const LIGHT_ONE: [u32; 3] = [0x0101_6248, 0x0101_62c0, 0x0101_2068];
const LIGHT_STRENGTH: u32 = 0x0101_77e8;
const LIGHT_TWO: [u32; 3] = [0x0104_fe20, 0x0104_a494, 0x0101_2054];
const ONE_F32: u32 = 0x0101_2068;
const ZERO_VECTOR: u32 = 0x0126_7e30;
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}
const TRANSFORM_POINT: u32 = 0x00c7_f7a0;
fn rotate_vector(e: &Engine, q: Vec4, vector: Vec4) -> Vec4 {
    let bias = load_vec(e, ROTATION_BIAS);
    let dot = sum3(mul_lanes(q, vector));
    let w = [q[3]; 4];
    let turned = mul_lanes(cross_rows(vector, q), w);
    let scaled = mul_lanes(add_lanes(mul_lanes(w, w), bias), vector);
    let along = mul_lanes([dot; 4], q);
    let sum = add_lanes(turned, add_lanes(scaled, along));
    add_lanes(sum, sum)
}
const ROTATION_BIAS: u32 = 0x010c_71e0;
const AXIS_COLOURS: [u32; 3] = [0xffff_0000, 0xff00_8000, 0xff00_00ff];
const BONE_AXIS_COLOURS: [u32; 3] = [0x7fff_0000, 0x7f00_ff00, 0x7f00_00ff];
const BONE_LENGTH_BELOW_FLOOR: u32 = 0x0101_e2bc;
const BONE_LENGTH_FLOOR: u32 = 0x0101_ffa0;
const BONE_LENGTH_LIMIT: u32 = 0x0101_7b78;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const IDENTITY_TRANSFORM: u32 = 0x0126_8700;
const BASE_VTABLE: u32 = 0x0102_e388;
const DEBUG_DISPLAY_VTABLE: u32 = 0x010c_69cc;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
// Typed from 00c98880
pub fn arrow(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    start: u32,
    direction: u32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    let d = load_vec(e, direction);
    let squared = zip_with(d, d, |a, b| a * b);
    let length_squared = sum3(squared);
    let threshold: f32 = e.global(ARROW_MINIMUM_LENGTH_SQUARED);
    if threshold > length_squared {
        return;
    }
    let lane_abs = |e: &Engine, lane: u32| x87_quiet(e.mem.f32(direction + 4 * lane)).abs();
    let (abs_x, abs_y, abs_z) = (lane_abs(e, 0), lane_abs(e, 1), lane_abs(e, 2));
    // The exe keeps three indices in EBX, ESI and EDI: the smaller of the x and y axes, the
    // other one of the two, and the z axis; the z axis replaces the smaller one's index when
    // it is smaller still.
    let (mut smaller_xy, mut other_xy, mut third) = (0usize, 1usize, 2usize);
    let mut smallest = abs_x;
    if abs_x > abs_y {
        smallest = abs_y;
        other_xy = 0;
        smaller_xy = third - 1;
    }
    if smallest > abs_z {
        third = smaller_xy;
    }
    let mut perpendicular = [0.0f32; 4];
    perpendicular[other_xy] = x87_quiet(
        e.mem
            .f32(direction + 4 * u32::try_from(third).expect("index fits in a game word")),
    );
    perpendicular[third] = -x87_quiet(
        e.mem
            .f32(direction + 4 * u32::try_from(other_xy).expect("index fits in a game word")),
    );
    let inverse = inverse_length(
        e,
        sum3(zip_with(perpendicular, perpendicular, |a, b| a * b)),
    );
    let unit = perpendicular.map(|v| v * inverse);
    let a = load_vec(e, start);
    let end = zip_with(a, d, |x, y| x + y);
    let cross = zip_with(
        zip_with(shufps(d, d, 0xc9), shufps(unit, unit, 0xd2), |x, y| x * y),
        zip_with(shufps(d, d, 0xd2), shufps(unit, unit, 0xc9), |x, y| x * y),
        |x, y| x - y,
    );
    let length = sum3(squared).sqrt();
    let along = unit.map(|v| length * v);
    let head_start: f32 = e.global(ARROW_HEAD_START);
    let width: f32 = e.global(ARROW_HEAD_WIDTH);
    let width_negated: f32 = e.global(ARROW_HEAD_WIDTH_NEGATED);
    let ones = load_vec(e, ONES_VECTOR);
    let base_point = zip_with(
        zip_with(ones.map(|v| v - head_start), a, |x, y| x * y),
        end.map(|v| head_start * v),
        |x, y| x + y,
    );
    let corner =
        |side: f32, offset: Vec4| zip_with(offset.map(|v| side * v), base_point, |x, y| x + y);
    let corners = [
        corner(width, along),
        corner(width_negated, along),
        corner(width, cross),
        corner(width_negated, cross),
    ];
    e.with_stack(0x80, |e, block| {
        let frame = (block.addr() + 0xf) & !0xf;
        store_vec(e, frame + 0x20, end);
        for (index, point) in corners.into_iter().enumerate() {
            store_vec(
                e,
                frame + 0x30 + 0x10 * u32::try_from(index).expect("index fits in a game word"),
                point,
            );
        }
        e.call(
            DISPLAY_LINE,
            &args![this, start, frame + 0x20, colour, id_a, id_b],
        );
        for index in 0..4u32 {
            let head = frame + 0x30 + 0x10 * index;
            e.call(
                DISPLAY_LINE,
                &args![this, frame + 0x20, head, colour, id_a, id_b],
            );
        }
    });
}

// Typed from 00c98e60
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn plane(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    plane: u32,
    point: u32,
    size: f32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    let normal = load_vec(e, plane);
    let negated_offset = -x87_quiet(e.mem.f32(plane + 0xc));
    let centre = add_lanes(normal.map(|v| negated_offset * v), load_vec(e, point));
    let mask = load_bits(e, ABS_MASK);
    let lane_abs = |lane: usize| f32::from_bits(normal[lane].to_bits() & mask[lane]);
    let (abs_x, abs_y, abs_z) = (lane_abs(0), lane_abs(1), lane_abs(2));
    let largest = if abs_y > abs_x {
        if abs_z > abs_y {
            2
        } else {
            1
        }
    } else if abs_z > abs_x {
        2
    } else {
        0
    };
    let mut helper = [0.0f32; 4];
    helper[(largest + 1) % 3] = 1.0;
    let first_row = cross_rows(helper, normal);
    let first_estimate = rsqrt_estimate(sum3(mul_lanes(first_row, first_row)));
    let first_edge = first_row.map(|v| (first_estimate * v) * size);
    let second_row = cross_rows(normal, first_edge);
    let second_estimate = rsqrt_estimate(sum3(mul_lanes(second_row, second_row)));
    let second_edge = second_row.map(|v| (second_estimate * v) * size);
    let scaled_normal = normal.map(|v| size * v);
    e.with_stack(0x80, |e, block| {
        let frame = (block.addr() + 0xf) & !0xf;
        let (first_at, second_at, centre_at, normal_at) =
            (frame + 0x40, frame + 0x30, frame + 0x50, frame + 0x60);
        store_vec(e, centre_at, centre);
        for step in 1..=4i32 {
            let mut first = if (step - 1) & 2 != 0 {
                sub_lanes(centre, second_edge)
            } else {
                add_lanes(second_edge, centre)
            };
            let first_sign = (step & 3) >> 1;
            first = if first_sign == 0 {
                add_lanes(first, first_edge)
            } else {
                sub_lanes(first, first_edge)
            };
            store_vec(e, first_at, first);
            let mut second = if first_sign != 0 {
                sub_lanes(centre, second_edge)
            } else {
                add_lanes(second_edge, centre)
            };
            second = if ((step + 1) & 3) >> 1 == 0 {
                add_lanes(second, first_edge)
            } else {
                sub_lanes(second, first_edge)
            };
            store_vec(e, second_at, second);
            e.call(
                DISPLAY_LINE,
                &args![this, first_at, second_at, colour, id_a, id_b],
            );
        }
        store_vec(e, normal_at, scaled_normal);
        typed_call!(
            FAMILY,
            0x00c9_8880,
            crate::havok::callback_ops::hkdebugdisplay::arrow(
                e,
                this.cast(),
                centre_at,
                normal_at,
                colour,
                id_a,
                id_b
            )
        );
    });
}

// Typed from 00c99210
pub fn lit_triangle(e: &mut Engine, a: u32, b: u32, c: u32, argb: u32) {
    let to_a = |v: Vec4| zip_with(v, load_vec(e, a), |x, y| x - y);
    let first_edge = to_a(load_vec(e, c));
    let second_edge = to_a(load_vec(e, b));
    let product = cross_rows(first_edge, second_edge);
    let normal_scale = inverse_length(e, sum3(mul_lanes(product, product)));
    let normal = product.map(|v| normal_scale * v);
    let zero: f32 = e.global(ZERO_F32);
    let light = |e: &Engine, source: [u32; 3]| -> Vec4 {
        [
            e.global::<f32>(source[0]),
            e.global::<f32>(source[1]),
            e.global::<f32>(source[2]),
            zero,
        ]
    };
    let light_one = light(e, LIGHT_ONE);
    let light_two = light(e, LIGHT_TWO);
    let scale_one = inverse_length(e, sum3(mul_lanes(light_one, light_one)));
    let scale_two = inverse_length(e, sum3(mul_lanes(light_two, light_two)));
    let key: f64 = e.global(BYTE_TO_UNIT);
    let channel = |byte: u32| crate::native::to_float((byte as f64) * key);
    let colour = [
        channel((argb >> 16) & 0xff),
        channel((argb >> 8) & 0xff),
        channel(argb & 0xff),
        zero,
    ];
    let alpha = channel(argb >> 24);
    let strength: f32 = e.global(LIGHT_STRENGTH);
    let half: f32 = e.global(HALF_F32);
    let facing = |scale: f32, direction: Vec4| {
        let lit = mul_lanes(
            mul_lanes(direction.map(|v| scale * v), [strength; 4]),
            normal,
        );
        sum3(lit) * half + half
    };
    let (t_one, t_two) = (facing(scale_one, light_one), facing(scale_two, light_two));
    let ambient = [
        zero,
        e.global::<f32>(AMBIENT_GREEN),
        e.global::<f32>(AMBIENT_BLUE),
        zero,
    ];
    let key_scale: f32 = e.global(KEY_SCALE);
    let key_colour = [key_scale, key_scale, key_scale, zero];
    let fill = [e.global::<f32>(AMBIENT_GREEN); 4];
    let lit = add_lanes(
        add_lanes(
            mul_lanes(mul_lanes(ambient, colour), [t_two; 4]),
            mul_lanes(mul_lanes(key_colour, colour), [t_one; 4]),
        ),
        mul_lanes(fill, colour),
    );
    let floor = load_vec(e, ZERO_VECTOR);
    let ceiling: f32 = e.global(ONE_F32);
    let clamped: Vec4 = std::array::from_fn(|lane| minps(maxps(lit[lane], floor[lane]), ceiling));
    let packed = typed_call!(
        FAMILY,
        0x00ca_bb30,
        crate::havok::service_ops::hkcolor::hk_color_rgb_from_floats(
            e,
            x87_quiet(clamped[0]),
            x87_quiet(clamped[1]),
            x87_quiet(clamped[2]),
            x87_quiet(alpha)
        )
    );
    let display = e.mem.u32(DEBUG_DISPLAY_SINGLETON);
    e.call(
        DISPLAY_TRIANGLE,
        &args![display, a, b, c, packed, 0u32, 0u32],
    );
}

// Typed from 00c99610
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn rotated_line(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    transform: u32,
    point: u32,
    vector: u32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    e.with_stack(0x60, |e, block| {
        let frame = (block.addr() + 0xf) & !0xf;
        let (moved_at, rotated_at) = (frame + 0x20, frame + 0x10);
        e.call(TRANSFORM_POINT, &args![moved_at, transform, point]);
        let q = load_vec(e, transform + 0x10);
        let v = load_vec(e, vector);
        let rotated = rotate_vector(e, q, v);
        store_vec(e, rotated_at, rotated);
        typed_call!(FAMILY,0x00c9_8820, crate::havok::object_ops::hkdebugdisplay::the_offset_line_draws_from_the_start_to_the_sum_without_the_lock(e, this.cast(), moved_at, rotated_at, colour, id_a, id_b));
    });
}

// Typed from 00c99720
pub fn axis_arrows(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    transform: u32,
    size: f32,
    id_a: u32,
    id_b: u32,
) {
    let zero: f32 = e.global(ZERO_F32);
    e.with_stack(0xb0, |e, block| {
        let frame = (block.addr() + 0xf) & !0xf;
        let scratch = frame + 0x10;
        let origin_at = frame + 0x20;
        store_vec(e, scratch, [0.0; 4]);
        e.call(TRANSFORM_POINT, &args![origin_at, transform, scratch]);
        for axis in 0..3usize {
            let mut point = [zero; 4];
            point[axis] = size;
            store_vec(e, scratch, point);
            let result_at =
                origin_at + 0x10 * (u32::try_from(axis).expect("index fits in a game word") + 1);
            e.call(TRANSFORM_POINT, &args![result_at, transform, scratch]);
        }
        let origin = load_vec(e, origin_at);
        for axis in 0..3u32 {
            let point = load_vec(e, origin_at + 0x10 * (axis + 1));
            let offset_at = frame + 0x60 + 0x10 * axis;
            store_vec(e, offset_at, zip_with(point, origin, |a, b| a - b));
        }
        for axis in 0..3u32 {
            let offset_at = frame + 0x60 + 0x10 * axis;
            typed_call!(
                FAMILY,
                0x00c9_8880,
                crate::havok::callback_ops::hkdebugdisplay::arrow(
                    e,
                    this.cast(),
                    origin_at,
                    offset_at,
                    AXIS_COLOURS[axis as usize],
                    id_a,
                    id_b
                )
            );
        }
    });
}

// Typed from 00c998b0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn two_bones(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    count: u16,
    parents: u32,
    bones: u32,
    root: u32,
    id_a: u32,
    id_b: u32,
    colour: u32,
    scale: f32,
    draw_root: bool,
) {
    if (count as i16) <= 0 {
        return;
    }
    let zero: f32 = e.global(ZERO_F32);
    e.with_stack(0xe0, |e, block| {
        let frame = (block.addr() + 0xf) & !0xf;
        let (origin_at, copy_at, end_at) = (frame + 0x20, frame + 0x40, frame + 0x50);
        let (root_origin_at, rotation_at, parent_origin_at) =
            (frame + 0x60, frame + 0x70, frame + 0x80);
        let (mut bone, mut parent_at) = (bones, parents);
        for _ in 0..count {
            e.call(TRANSFORM_POINT, &args![origin_at, root, bone]);
            let mut length = 1.0f32;
            let parent = e.mem.u16(parent_at);
            if parent == 0xffff {
                if draw_root {
                    store_vec(e, root_origin_at, [zero; 4]);
                    e.call(
                        TRANSFORM_POINT,
                        &args![root_origin_at, root, root_origin_at],
                    );
                    e.call(
                        DISPLAY_LINE,
                        &args![this, origin_at, root_origin_at, colour, id_a, id_b],
                    );
                }
            } else {
                let offset = (i32::from(parent as i16) * 3) << 4;
                let parent_bone = bones.wrapping_add(offset as u32);
                e.call(TRANSFORM_POINT, &args![parent_origin_at, root, parent_bone]);
                e.call(
                    DISPLAY_LINE,
                    &args![this, origin_at, parent_origin_at, colour, id_a, id_b],
                );
                let delta = zip_with(
                    load_vec(e, origin_at),
                    load_vec(e, parent_origin_at),
                    |a, b| a - b,
                );
                length = x87_quiet(sum3(mul_lanes(delta, delta)).sqrt());
                let limit: f32 = e.global(BONE_LENGTH_LIMIT);
                if limit < length {
                    length = x87_quiet(limit);
                }
                let floor: f64 = e.global(BONE_LENGTH_FLOOR);
                if f64::from(length) < floor {
                    length = x87_quiet(e.global::<f32>(BONE_LENGTH_BELOW_FLOOR));
                }
            }
            copy_vec(e, origin_at, copy_at);
            typed_call!(
                FAMILY,
                0x00c6_6320,
                crate::havok::maths::quaternion_set_mul(
                    e,
                    Ptr::new(rotation_at),
                    Ptr::new(root + 0x10),
                    Ptr::new(bone + 0x10)
                )
            );
            let length = x87_quiet(length * scale);
            let rotation = load_vec(e, rotation_at);
            for (axis, axis_colour) in BONE_AXIS_COLOURS.into_iter().enumerate() {
                let mut direction = [zero; 4];
                direction[axis] = length;
                let rotated = rotate_vector(e, rotation, direction);
                if axis > 0 {
                    copy_vec(e, copy_at, origin_at);
                }
                let added = if axis == 0 {
                    load_vec(e, origin_at)
                } else {
                    load_vec(e, copy_at)
                };
                store_vec(e, end_at, add_lanes(rotated, added));
                e.call(
                    DISPLAY_LINE,
                    &args![this, origin_at, end_at, axis_colour, id_a, id_b],
                );
            }
            parent_at += 2;
            bone += 0x30;
        }
    });
}

// Typed from 00c99d40
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn compose(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    count: i32,
    parents: u32,
    locals: u32,
    root: u32,
    id_a: u32,
    id_b: u32,
    colour: u32,
    scale: f32,
    draw_root: u32,
) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let base = e.mem.u32(router);
    let size = (count.wrapping_mul(0x30) as u32).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, base.wrapping_add(size));
    for index in 0..count.max(0) as u32 {
        let parent = i32::from(e.mem.u16(parents + 2 * index) as i16);
        let parent_at = if parent == -1 {
            IDENTITY_TRANSFORM
        } else {
            base.wrapping_add(((parent * 3) << 4) as u32)
        };
        let local = locals + 0x30 * index;
        let world = base + 0x30 * index;
        let q = load_vec(e, parent_at + 0x10);
        let v = load_vec(e, local);
        let rotated = rotate_vector(e, q, v);
        let moved = add_lanes(rotated, load_vec(e, parent_at));
        store_vec(e, world, moved);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(world + 0x10),
                Ptr::new(parent_at + 0x10),
                Ptr::new(local + 0x10)
            )
        );
        let scale_product = mul_lanes(load_vec(e, local + 0x20), load_vec(e, parent_at + 0x20));
        store_vec(e, world + 0x20, scale_product);
    }
    typed_call!(
        FAMILY,
        0x00c9_98b0,
        crate::havok::callback_ops::hkdebugdisplay::two_bones(
            e,
            this.cast(),
            u16::from_le_bytes(count.to_le_bytes()[..2].try_into().unwrap()),
            parents,
            base,
            root,
            id_a,
            id_b,
            colour,
            x87_quiet(scale),
            draw_root != 0
        )
    );
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, base);
}

// Typed from 00c99f10
pub fn hk_debug_display_destructor(e: &mut Engine, this: Ptr<HkDebugDisplay>) {
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.mem.set_u32(this.addr(), DEBUG_DISPLAY_VTABLE);
    if lock != 0 {
        e.call(DELETE_CRITICAL_SECTION, &args![lock]);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![lock, 0x18u32]);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.get(this, HkDebugDisplay::handlerCapacity);
    e.set(this, HkDebugDisplay::handlerCount, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        let data = e.get(this, HkDebugDisplay::handlers).addr();
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.set(this, HkDebugDisplay::handlers, Ptr::new(0));
    e.set(this, HkDebugDisplay::handlerCapacity, 0x8000_0000);
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}
