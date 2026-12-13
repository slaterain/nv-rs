use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use std::cmp::Ordering;
const FLOAT_TO_INT: u32 = 0x00ec_62c0;
const ONES_INTERPOLATION: u32 = 0x010e_c7f0;
fn ordered(first: f64, second: f64, wanted: Ordering) -> bool {
    first.partial_cmp(&second) == Some(wanted)
}
fn store_lanes(e: &mut Engine, at: u32, lanes: Vec4) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            value.to_bits(),
        );
    }
}
fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
type Vec4 = [f32; 4];
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
const FLOAT_ONE: u32 = 0x0101_2068;
const ANGLE_LOWER_LIMIT: u32 = 0x0101_ff58;
const ANGLE_PERIOD: u32 = 0x0101_ff48;
const ANGLE_UPPER_LIMIT: u32 = 0x0101_ff40;
fn cross_forward(v: Vec4, q: Vec4) -> Vec4 {
    sub_ps(
        mul_ps(swizzle(v, ORDER_D2), swizzle(q, ORDER_C9)),
        mul_ps(swizzle(v, ORDER_C9), swizzle(q, ORDER_D2)),
    )
}
fn dot_sum(products: Vec4) -> f32 {
    products[2] + (products[1] + products[0])
}
const ORDER_C9: [usize; 4] = [1, 2, 0, 3];
const ORDER_D2: [usize; 4] = [2, 0, 1, 3];
fn swizzle(v: Vec4, order: [usize; 4]) -> Vec4 {
    order.map(|lane| v[lane])
}
const CONJUGATE_MASK: u32 = 0x010c_4c00;
const REFERENCE_FRAME_SLOT: u32 = 0xc;
const SIGN_MASK: u32 = 0x010c_44d0;
fn copy_16_bytes(e: &mut Engine, from: u32, to: u32) {
    for word in 0..4 {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}
fn cross_inverse(v: Vec4, q: Vec4) -> Vec4 {
    sub_ps(
        mul_ps(swizzle(v, ORDER_C9), swizzle(q, ORDER_D2)),
        mul_ps(swizzle(v, ORDER_D2), swizzle(q, ORDER_C9)),
    )
}
fn inverse_scale(e: &Engine, scale: Vec4) -> Vec4 {
    let ones = load_vec(e, ONES_VECTOR);
    let s = [scale[0], scale[1], scale[2], ones[3]];
    let r = s.map(rcp_estimate);
    let refined = sub_ps(add_ps(r, r), mul_ps(mul_ps(r, s), r));
    and_bits(refined, load_mask(e, THREE_LANE_MASK))
}
fn load_mask(e: &Engine, at: u32) -> [u32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.u32(at + offset))
}
fn rotation_half(e: &Engine, v: Vec4, q: Vec4, w: Vec4, cross: Vec4) -> Vec4 {
    let half = load_vec(e, NEGATIVE_HALF_VECTOR);
    let dot = dot_sum(mul_ps(v, q));
    let scaled = mul_ps(add_ps(mul_ps(w, w), half), v);
    let along = mul_ps([dot; 4], q);
    add_ps(mul_ps(cross, w), add_ps(scaled, along))
}
fn splat_lane(v: Vec4, lane: usize) -> Vec4 {
    [v[lane]; 4]
}
fn xor_bits(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ mask[lane]))
}
const NEGATIVE_HALF_VECTOR: u32 = 0x010c_71e0;
const THREE_LANE_MASK: u32 = 0x010c_4c10;
fn and_bits(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() & mask[lane]))
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
const ONES_VECTOR: u32 = 0x010c_7170;
const MISALIGNMENT_LIMIT: u32 = 0x0101_3ea4;
const QUATERNION_PAIR_OP: u32 = 0x00c7_4ac0;
const VTABLE: u32 = 0x010e_57a4;
const ZERO_VECTOR_ARGUMENT: u32 = 0x0126_8700;
fn report_misalignment(e: &mut Engine, f: u32, distance: f32, side: f32) {
    let stream = f + 0x30;
    let buffer = f + 0x100;
    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(stream),
            buffer,
            0x200u32
        )
    );
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(stream),
            Ptr::new(MESSAGE_ALIGNMENT)
        )
    );
    send_message(e, buffer, 0x58);
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(stream)
        )
    );

    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(stream),
            buffer,
            0x200u32
        )
    );
    let next = typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(stream),
            Ptr::new(MESSAGE_PREFIX)
        )
    )
    .addr();
    let next = typed_call!(
        FAMILY,
        0x00cc_0320,
        crate::havok::streaming_ops::hkostream::hk_ostream_shl_ov5(
            e,
            Ptr::new(next),
            distance.to_bits()
        )
    )
    .addr();
    let next = typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(next),
            Ptr::new(MESSAGE_SEPARATOR)
        )
    )
    .addr();
    let next = typed_call!(
        FAMILY,
        0x00cc_0320,
        crate::havok::streaming_ops::hkostream::hk_ostream_shl_ov5(
            e,
            Ptr::new(next),
            side.to_bits()
        )
    )
    .addr();
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(next),
            Ptr::new(MESSAGE_SUFFIX)
        )
    );
    send_message(e, buffer, 0x59);
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(stream)
        )
    );

    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(stream),
            buffer,
            0x200u32
        )
    );
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(stream),
            Ptr::new(MESSAGE_ADVICE)
        )
    );
    send_message(e, buffer, 0x5a);
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(stream)
        )
    );
}
const MESSAGE_ADVICE: u32 = 0x010e_bd70;
const MESSAGE_ALIGNMENT: u32 = 0x010e_be28;
const MESSAGE_PREFIX: u32 = 0x010e_bdcc;
const MESSAGE_SEPARATOR: u32 = 0x0101_2630;
const MESSAGE_SUFFIX: u32 = 0x010e_bde0;
fn send_message(e: &mut Engine, buffer: u32, line: u32) {
    let sink = e.mem.u32(MESSAGE_SINK);
    e.vcall(
        sink,
        0xc,
        &args![1u32, MESSAGE_ID, buffer, SOURCE_FILE, line],
    );
}
const MESSAGE_ID: u32 = 0xabba_9245;
const MESSAGE_SINK: u32 = 0x0126_8360;
const SOURCE_FILE: u32 = 0x010e_bdec;
fn reserve_at_least(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let alloc = allocator(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let new_capacity = capacity.wrapping_mul(2).max(wanted);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(alloc),
                Ptr::new(array),
                new_capacity,
                element_size as i32
            )
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const FIRST_LANE_BASE: u32 = 0x010c_7160;
const TWO_POW_32: u32 = 0x0109_9378;
// Typed from 00e41100
pub fn hka_default_animated_reference_frame_get_reference_frame(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    out: Ptr,
) {
    let me = this.addr();
    let out = out.addr();
    let duration = x87_quiet(e.mem.f32(me + 0x30));
    let count = e.mem.u32(me + 0x38);
    let keys = e.mem.u32(me + 0x34);
    let last = count.wrapping_sub(1);
    // FIDIV by the signed count - 1.
    let step = crate::native::to_float(f64::from(duration) / f64::from(last as i32));
    let time = x87_quiet(time);
    let value = if matches!(
        duration.partial_cmp(&time),
        Some(Ordering::Less | Ordering::Equal)
    ) {
        load_vec(e, keys.wrapping_add(count << 4).wrapping_sub(0x10))
    } else if ordered(0.0, f64::from(time), Ordering::Greater) {
        load_vec(e, keys)
    } else {
        let scaled = f64::from(time) / f64::from(step);
        let mut index = e.call(FLOAT_TO_INT, &args![scaled]).u32();
        if index == last {
            index = index.wrapping_sub(1);
        }
        let fraction =
            crate::native::to_float(scaled - f64::from(i32::from_ne_bytes(index.to_ne_bytes())));
        let base = keys.wrapping_add(index << 4);
        let first = load_vec(e, base);
        let second = load_vec(e, base.wrapping_add(0x10));
        let blend = [fraction; 4];
        let ones = load_vec(e, ONES_INTERPOLATION);
        add_ps(mul_ps(sub_ps(ones, blend), first), mul_ps(second, blend))
    };
    store_lanes(e, out, value);
    let angle = x87_quiet(value[3]);
    typed_call!(
        FAMILY,
        0x00cb_2450,
        crate::havok::world::set_axis_angle(e, Ptr::new(out + 0x10), Ptr::new(me + 0x10), angle)
    );
    let one = e.mem.f32(FLOAT_ONE);
    store_lanes(e, out + 0x20, [one; 4]);
}

// Typed from 00e41220
pub fn hka_default_animated_reference_frame_project(
    e: &mut Engine,
    options: Ptr,
    vector: Ptr,
    previous: Ptr,
    out: Ptr,
) {
    let options = options.addr();
    let vector = vector.addr();
    let previous = previous.addr();
    let out = out.addr();
    let axis = load_vec(e, options + 0x20);
    let other = load_vec(e, options + 0x30);
    let v = load_vec(e, vector);
    let along_axis = mul_ps([dot_sum(mul_ps(v, axis)); 4], axis);
    let third = cross_forward(other, axis);
    let along_third = mul_ps([dot_sum(mul_ps(v, third)); 4], third);
    let along_other = mul_ps([dot_sum(mul_ps(v, other)); 4], other);
    store_lanes(e, out, [0.0; 4]);
    if e.mem.u8(options + 0x11) != 0 {
        store_lanes(e, out, add_ps([0.0; 4], along_other));
    }
    if e.mem.u8(options + 0x10) != 0 {
        let sum = add_ps(load_vec(e, out), along_axis);
        store_lanes(e, out, sum);
    }
    if e.mem.u8(options + 0x12) != 0 {
        let sum = add_ps(load_vec(e, out), along_third);
        store_lanes(e, out, sum);
    }
    if e.mem.u8(options + 0x13) == 0 {
        e.mem.set_f32(out + 0xc, 0.0);
        return;
    }
    // Frame: +0 the angle, +8 the rest vector (the exe's locals at its stack pointer + 8 and
    // + 0x10).
    let angle = e.with_stack(0x20, |e, frame| {
        let frame = frame.addr();
        typed_call!(
            FAMILY,
            0x00cb_2ca0,
            crate::havok::query_ops::hkquaternion::hk_quaternion_decompose_rest_axis(
                e,
                Ptr::new(vector + 0x10),
                Ptr::new(options + 0x20),
                Ptr::new(frame + 8),
                Ptr::new(frame)
            )
        );
        x87_quiet(e.mem.f32(frame))
    });
    let reference = x87_quiet(e.mem.f32(previous + 0xc));
    let upper = e.mem.f64(ANGLE_UPPER_LIMIT);
    let period = e.mem.f64(ANGLE_PERIOD);
    let lower = e.mem.f64(ANGLE_LOWER_LIMIT);
    let distance = |angle: f32| f64::from(angle) - f64::from(reference);
    let mut angle = angle;
    while ordered(distance(angle), upper, Ordering::Greater) {
        angle = crate::native::to_float(f64::from(angle) - period);
    }
    while ordered(distance(angle), lower, Ordering::Less) {
        angle = crate::native::to_float(f64::from(angle) + period);
    }
    e.mem.set_f32(out + 0xc, angle);
}

// Typed from 00e413d0
pub fn hka_default_animated_reference_frame_get_delta_reference_frame(
    e: &mut Engine,
    this: Ptr,
    time_a: f32,
    time_b: f32,
    loops: i32,
    out: Ptr,
) {
    let me = this.addr();
    let out = out.addr();
    let time_a = x87_quiet(time_a);
    let time_b = x87_quiet(time_b);
    e.with_stack(0x130, |e, frame| {
        let f = frame.addr();
        e.vcall(
            me,
            REFERENCE_FRAME_SLOT,
            &args![time_a.to_bits(), f + 0x100],
        );
        e.vcall(me, REFERENCE_FRAME_SLOT, &args![time_b.to_bits(), f + 0x10]);
        if loops != 0 {
            let duration = x87_quiet(e.mem.f32(me + 0x30));
            e.vcall(
                me,
                REFERENCE_FRAME_SLOT,
                &args![duration.to_bits(), f + 0x80],
            );
            let mut remaining = loops.unsigned_abs();
            // The exe's `JBE` to the end when |loops| is 0 never jumps: `loops` is not zero
            // here, and the negation of the lowest value is 0x80000000.
            if remaining != 0 {
                let quaternion = load_vec(e, f + 0x90);
                store_lanes(e, f + 0x70, swizzle(quaternion, ORDER_D2));
                store_lanes(e, f + 0xc0, splat_lane(quaternion, 3));
                store_lanes(e, f + 0xb0, swizzle(quaternion, ORDER_C9));
                loop {
                    let quaternion = load_vec(e, f + 0x90);
                    let w = load_vec(e, f + 0xc0);
                    let position = load_vec(e, f + 0x10);
                    let frame_position = load_vec(e, f + 0x80);
                    if loops < 0 {
                        let spilled_d2 = load_vec(e, f + 0x70);
                        let spilled_c9 = load_vec(e, f + 0xb0);
                        let cross = sub_ps(
                            mul_ps(swizzle(frame_position, ORDER_C9), spilled_d2),
                            mul_ps(swizzle(frame_position, ORDER_D2), spilled_c9),
                        );
                        let rotated = rotation_half(e, frame_position, quaternion, w, cross);
                        let inverse = inverse_scale(e, load_vec(e, f + 0xa0));
                        store_lanes(e, f + 0xf0, inverse);
                        let doubled = add_ps(rotated, rotated);
                        let conjugate = xor_bits(quaternion, load_mask(e, CONJUGATE_MASK));
                        let negated = xor_bits(doubled, load_mask(e, SIGN_MASK));
                        let conjugate_cross = cross_forward(position, conjugate);
                        let conjugate_w = splat_lane(conjugate, 3);
                        let rotated_position =
                            rotation_half(e, position, conjugate, conjugate_w, conjugate_cross);
                        let new_position =
                            add_ps(add_ps(rotated_position, rotated_position), negated);
                        store_lanes(e, f + 0xd0, negated);
                        store_lanes(e, f + 0xe0, conjugate);
                        store_lanes(e, f + 0x40, new_position);
                        typed_call!(
                            FAMILY,
                            0x00c6_6320,
                            crate::havok::maths::quaternion_set_mul(
                                e,
                                Ptr::new(f + 0x50),
                                Ptr::new(f + 0xe0),
                                Ptr::new(f + 0x20)
                            )
                        );
                        let scale = mul_ps(load_vec(e, f + 0x30), load_vec(e, f + 0xf0));
                        store_lanes(e, f + 0x30, scale);
                    } else {
                        let spilled_d2 = load_vec(e, f + 0x70);
                        let spilled_c9 = load_vec(e, f + 0xb0);
                        let cross = sub_ps(
                            mul_ps(swizzle(position, ORDER_D2), spilled_c9),
                            mul_ps(swizzle(position, ORDER_C9), spilled_d2),
                        );
                        let rotated = rotation_half(e, position, quaternion, w, cross);
                        let new_position = add_ps(add_ps(rotated, rotated), frame_position);
                        store_lanes(e, f + 0x40, new_position);
                        typed_call!(
                            FAMILY,
                            0x00c6_6320,
                            crate::havok::maths::quaternion_set_mul(
                                e,
                                Ptr::new(f + 0x50),
                                Ptr::new(f + 0x90),
                                Ptr::new(f + 0x20)
                            )
                        );
                        let scale = mul_ps(load_vec(e, f + 0xa0), load_vec(e, f + 0x30));
                        store_lanes(e, f + 0x30, scale);
                    }
                    copy_16_bytes(e, f + 0x50, f + 0x20);
                    copy_16_bytes(e, f + 0x40, f + 0x10);
                    remaining -= 1;
                    if remaining == 0 {
                        break;
                    }
                }
            }
        }
        let position = load_vec(e, f + 0x10);
        let a_position = load_vec(e, f + 0x100);
        let a_quaternion = load_vec(e, f + 0x110);
        let a_cross = cross_inverse(a_position, a_quaternion);
        let a_rotated = rotation_half(
            e,
            a_position,
            a_quaternion,
            splat_lane(a_quaternion, 3),
            a_cross,
        );
        let negated = xor_bits(add_ps(a_rotated, a_rotated), load_mask(e, SIGN_MASK));
        // Computed and stored by the exe, never read again.
        let unused_inverse = inverse_scale(e, load_vec(e, f + 0x120));
        store_lanes(e, f + 0x60, unused_inverse);
        let conjugate = xor_bits(a_quaternion, load_mask(e, CONJUGATE_MASK));
        let conjugate_cross = cross_forward(position, conjugate);
        let rotated_position = rotation_half(
            e,
            position,
            conjugate,
            splat_lane(conjugate, 3),
            conjugate_cross,
        );
        let result = add_ps(add_ps(rotated_position, rotated_position), negated);
        store_lanes(e, f + 0x40, negated);
        store_lanes(e, f + 0x50, conjugate);
        store_lanes(e, out, result);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(out + 0x10),
                Ptr::new(f + 0x50),
                Ptr::new(f + 0x20)
            )
        );
        let one = e.mem.f32(FLOAT_ONE);
        store_lanes(e, out + 0x20, [one; 4]);
    });
}

// Typed from 00e41830
pub fn hka_default_animated_reference_frame_hka_default_animated_reference_frame(
    e: &mut Engine,
    this: Ptr,
    options: Ptr,
) -> Ptr {
    let me = this.addr();
    let options = options.addr();
    e.mem.set_u32(me, VTABLE);
    let array = me + 0x34;
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let mut count = e.mem.i32(options + 0xc);
    if count == -1 {
        count = e.mem.i32(options + 4);
    }
    copy_16_bytes(e, options + 0x20, me + 0x10);
    copy_16_bytes(e, options + 0x30, me + 0x20);
    let duration = x87_quiet(e.mem.f32(options + 8));
    e.mem.set_f32(me + 0x30, duration);
    let this_again = e.with_stack(0x300, |e, frame| {
        let f = frame.addr();
        e.mem.set_u32(f + 0x44, me);
        let transform = e.mem.u32(options);
        let step = crate::native::to_float(f64::from(duration) / f64::from(count.wrapping_sub(1)));
        copy_16_bytes(e, transform, f + 0x70);
        copy_16_bytes(e, transform + 0x10, f + 0x80);
        copy_16_bytes(e, transform + 0x20, f + 0x90);
        store_lanes(e, f + 0x50, [0.0; 4]);
        e.mem.set_f32(f + 0x4c, step);
        typed_call!(FAMILY,0x00e4_1220, crate::havok::reference_frame_ops::hkadefaultanimatedreferenceframe::hka_default_animated_reference_frame_project(e, Ptr::new(options), Ptr::new(ZERO_VECTOR_ARGUMENT), Ptr::new(f + 0x50), Ptr::new(f + 0x30)));
        copy_16_bytes(e, f + 0x30, f + 0x50);
        if e.mem.u8(options + 0x13) != 0 {
            let axis = load_vec(e, options + 0x20);
            let other = load_vec(e, options + 0x30);
            let first = load_vec(e, f + 0x30);
            let distance = x87_quiet(dot_sum(mul_ps(other, first)));
            let distance = distance.abs();
            e.mem.set_f32(f + 0x10, distance);
            let cross = sub_ps(
                mul_ps(swizzle(axis, ORDER_C9), swizzle(other, ORDER_D2)),
                mul_ps(swizzle(axis, ORDER_D2), swizzle(other, ORDER_C9)),
            );
            let side = x87_quiet(dot_sum(mul_ps(cross, first))).abs();
            e.mem.set_f32(f + 0x2c, side);
            let limit = f64::from(e.mem.f32(MISALIGNMENT_LIMIT));
            if ordered(limit, f64::from(distance), Ordering::Less)
                || ordered(limit, f64::from(side), Ordering::Less)
            {
                report_misalignment(e, f, distance, side);
            }
        }
        reserve_at_least(e, array, count, 0x10);
        e.mem.set_u32(array + 4, count as u32);
        e.mem.set_u32(f + 0x2c, 0);
        if count > 0 {
            let one = e.mem.f32(FLOAT_ONE);
            store_lanes(e, f + 0x30, [one; 4]);
            e.mem.set_u32(f + 0x10, 0);
            let mut index = 0i32;
            loop {
                let sample_duration = x87_quiet(e.mem.f32(options + 8));
                let transforms = e.mem.u32(options);
                let track_count = e.mem.u32(options + 4);
                let step = x87_quiet(e.mem.f32(f + 0x4c));
                let sample_time =
                    x87_quiet(crate::native::to_float(f64::from(e.mem.i32(f + 0x2c)) * f64::from(step)));
                e.mem.set_f32(f + 0x48, sample_time);
                let sample_time = x87_quiet(e.mem.f32(f + 0x48));
                typed_call!(FAMILY,0x00e4_1bf0, crate::havok::reference_frame_ops::hkadefaultanimatedreferenceframe::sample_transform_track(e, Ptr::new(f + 0xd0), sample_time, Ptr::new(transforms), track_count, sample_duration));
                e.call(QUATERNION_PAIR_OP, &args![f + 0xb0, f + 0xe0, f + 0x80]);
                let offset = sub_ps(load_vec(e, f + 0xd0), load_vec(e, f + 0x70));
                store_lanes(e, f + 0xa0, offset);
                copy_16_bytes(e, f + 0x30, f + 0xc0);
                typed_call!(FAMILY,0x00e4_1220, crate::havok::reference_frame_ops::hkadefaultanimatedreferenceframe::hka_default_animated_reference_frame_project(e, Ptr::new(options), Ptr::new(f + 0xa0), Ptr::new(f + 0x50), Ptr::new(f + 0x60)));
                let byte_offset = e.mem.u32(f + 0x10);
                let data = e.mem.u32(array);
                copy_16_bytes(e, f + 0x60, data.wrapping_add(byte_offset));
                index += 1;
                copy_16_bytes(e, f + 0x60, f + 0x50);
                e.mem.set_u32(f + 0x2c, index as u32);
                e.mem.set_u32(f + 0x10, byte_offset.wrapping_add(0x10));
                if index >= count {
                    break;
                }
            }
        }
        e.mem.u32(f + 0x44)
    });
    Ptr::new(this_again)
}

// Typed from 00e41bf0
pub fn sample_transform_track(
    e: &mut Engine,
    out: Ptr,
    time: f32,
    transforms: Ptr,
    count: u32,
    duration: f32,
) {
    let out = out.addr();
    let transforms = transforms.addr();
    let ratio = f64::from(x87_quiet(time)) / f64::from(x87_quiet(duration));
    let last = count.wrapping_sub(1);
    let mut span = f64::from(last as i32);
    if (last as i32) < 0 {
        span += f64::from(e.mem.f32(TWO_POW_32));
    }
    let position = x87_quiet(crate::native::to_float(ratio * span));
    // FISTP of a NaN or of a value outside the 64-bit range stores the "integer indefinite"
    // (0x8000000000000000), whose low dword is 0.
    let index = if position.is_nan() || position.abs() >= (1u64 << 63) as f32 {
        0
    } else {
        u32::from_le_bytes(
            engine_core::x87::fistp_chop64(f64::from(position)).to_le_bytes()[..4]
                .try_into()
                .unwrap(),
        )
    };
    if index > count.wrapping_sub(2) {
        let source = last.wrapping_mul(0x30).wrapping_add(transforms);
        for word in 0..12 {
            let value = e.mem.u32(source.wrapping_add(4 * word));
            e.mem.set_u32(out.wrapping_add(4 * word), value);
        }
        return;
    }
    let mut index_value = f64::from(i32::from_ne_bytes(index.to_ne_bytes()));
    if (i32::from_ne_bytes(index.to_ne_bytes())) < 0 {
        index_value += f64::from(e.mem.f32(TWO_POW_32));
    }
    let fraction = crate::native::to_float(f64::from(position) - index_value);
    let base = transforms.wrapping_add(index.wrapping_mul(0x30));
    let ones = load_vec(e, ONES_INTERPOLATION);
    let blend = [fraction; 4];
    let remaining = sub_ps(ones, blend);
    let scale = add_ps(
        mul_ps(remaining, load_vec(e, base + 0x20)),
        mul_ps(load_vec(e, base + 0x50), blend),
    );
    let translation = add_ps(
        mul_ps(remaining, load_vec(e, base)),
        mul_ps(load_vec(e, base + 0x30), blend),
    );
    let first_quaternion = load_vec(e, base + 0x10);
    let second_quaternion = load_vec(e, base + 0x40);
    let remaining_weight = crate::native::to_float(1.0 - f64::from(x87_quiet(fraction)));
    let products = mul_ps(second_quaternion, first_quaternion);
    let pair_sums = add_ps(swizzle(products, [2, 3, 0, 1]), products);
    let dot = add_ps(swizzle(pair_sums, [1, 0, 3, 2]), pair_sums)[0];
    let weight = if ordered(0.0, f64::from(dot), Ordering::Greater) {
        e.mem.f32(FIRST_LANE_BASE) - fraction
    } else {
        fraction
    };
    let weight = x87_quiet(weight);
    let quaternion = add_ps(
        mul_ps([remaining_weight; 4], first_quaternion),
        mul_ps([weight; 4], second_quaternion),
    );
    // The exe's frame: +0x10 the quaternion the thunk works on, +0x30 the translation, +0x50
    // the scale.
    e.with_stack(0x60, |e, frame| {
        let frame = frame.addr();
        store_lanes(e, frame + 0x10, quaternion);
        store_lanes(e, frame + 0x30, translation);
        store_lanes(e, frame + 0x50, scale);
        typed_call!(
            FAMILY,
            0x0056_11c0,
            crate::havok::maths::normalize(e, Ptr::new(frame + 0x10))
        );
        copy_16_bytes(e, frame + 0x30, out);
        copy_16_bytes(e, frame + 0x10, out + 0x10);
        copy_16_bytes(e, frame + 0x50, out + 0x20);
    });
}
