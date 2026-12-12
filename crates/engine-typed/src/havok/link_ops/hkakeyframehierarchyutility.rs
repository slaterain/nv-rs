use super::{load_bits, load_vec, shufps, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const BONE_TRANSFORMS: u32 = 0x00d6_b510;
const LIMIT_LENGTH: u32 = 0x00d6_b330;
const LIMIT_RATIO: u32 = 0x00d6_b3c0;
const ROTATION_DIFFERENCE: u32 = 0x00d6_bec0;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn control_float(e: &Engine, control: u32, offset: u32) -> f32 {
    x87_quiet(e.mem.f32(control.wrapping_add(offset)))
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn rotate_and_move(e: &Engine, q: Vec4, v: Vec4, t: Vec4) -> Vec4 {
    let half = rotate_half(e, q, v);
    add4(add4(half, half), t)
}
fn splat(x: f32) -> Vec4 {
    [x; 4]
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn within_tolerance(e: &Engine, target: Vec4, value: Vec4) -> bool {
    let tolerance = e.mem.f32(TOLERANCE);
    let mask = load_bits(e, ABS_MASK);
    sub4(target, value)
        .iter()
        .zip(mask)
        .all(|(lane, mask)| f32::from_bits(lane.to_bits() & mask) <= tolerance)
}
const ABS_MASK: u32 = 0x0101_7d10;
const TOLERANCE: u32 = 0x0101_7d00;
fn rotate_half(e: &Engine, q: Vec4, v: Vec4) -> Vec4 {
    let dot = dot3(q, v);
    let cross = sub4(
        mul4(rotate_lanes_c9(q), rotate_lanes_d2(v)),
        mul4(rotate_lanes_d2(q), rotate_lanes_c9(v)),
    );
    let w = splat(q[3]);
    let scaled = mul4(cross, w);
    let half = mul4(add4(mul4(w, w), load_vec(e, NEG_HALF_LANES)), v);
    let along = mul4(splat(dot), q);
    add4(scaled, add4(half, along))
}
const NEG_HALF_LANES: u32 = 0x010c_71e0;
fn rotate_lanes_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn rotate_lanes_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}

// Typed from 00d6b8e0
pub fn apply_key_frame(
    e: &mut Engine,
    time_step: f32,
    target: Ptr,
    list: Ptr,
    controls: Ptr,
    errors: Ptr,
) {
    let list = list.addr();
    let target = target.addr();
    let count = e.mem.u32(list);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let scratch = e.mem.u32(router);
    let size = count.wrapping_mul(0x60).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, size.wrapping_add(scratch));
    let transforms = e.mem.u32(target + 0x30);
    e.call(
        BONE_TRANSFORMS,
        &args![transforms, list, controls, target, scratch],
    );
    let inverse = crate::native::to_float(1.0 / f64::from(time_step));
    if (e.mem.u32(list) as i32) > 0 {
        // The locals the callees are given: +0x50 the rotation stage's result, +0x60 the position
        // stage's, +0x90 and +0xf0/+0x100 the rotation differences, +0xc0, +0xd0 and +0xe0 the
        // vectors the limiters work on.
        e.with_stack(0x140, |e, frame| {
            let f = frame.addr();
            let inv = splat(inverse);
            let mut state = 0u32;
            let mut element = scratch.wrapping_add(0x40);
            let mut i = 0u32;
            loop {
                'bone: {
                    let indices = e.mem.u32(list + 0xc);
                    let index = if indices == 0 {
                        0
                    } else {
                        let index = e.mem.u32(indices.wrapping_add(i.wrapping_mul(4)));
                        if index == u32::MAX {
                            break 'bone;
                        }
                        index
                    };
                    let bone = e
                        .mem
                        .u32(e.mem.u32(list + 4).wrapping_add(i.wrapping_mul(4)));
                    let control = controls.addr().wrapping_add(index.wrapping_mul(0x30));
                    let mut gain_a = control_float(e, control, 8);
                    let mut gain_b = control_float(e, control, 0xc);
                    let mut gain_c = control_float(e, control, 0x10);
                    let mut gain_d = control_float(e, control, 0x1c);
                    let factors = e.mem.u32(list + 0x10);
                    if factors != 0 {
                        let factor = x87_quiet(e.mem.f32(factors.wrapping_add(i.wrapping_mul(4))));
                        let scale = |gain: f32| {
                            crate::native::to_float(f64::from(factor) * f64::from(gain))
                        };
                        gain_a = scale(gain_a);
                        gain_b = scale(gain_b);
                        gain_c = scale(gain_c);
                        gain_d = scale(gain_d);
                    }
                    let kept =
                        crate::native::to_float(1.0 - f64::from(control_float(e, control, 4)));
                    let slot = e.mem.u32(target + 0x34).wrapping_add(state);
                    let bone_position = load_vec(e, bone + 0x140);
                    let old_position = load_vec(e, slot);
                    let position = load_vec(e, element - 0x40);
                    store_vec(e, slot, position);
                    let speed = mul4(sub4(position, bone_position), inv);
                    let slot_speed = mul4(sub4(position, old_position), inv);
                    let old_slot_speed = load_vec(e, slot + 0x20);
                    store_vec(e, slot + 0x20, slot_speed);
                    let goal = load_vec(e, bone + 0x1b0);
                    let acceleration = sub4(slot_speed, old_slot_speed);
                    let stage_one =
                        add4(mul4(splat(gain_a), acceleration), mul4(goal, splat(kept)));
                    let stage_two =
                        add4(mul4(splat(gain_b), sub4(slot_speed, stage_one)), stage_one);
                    let pull = mul4(splat(gain_c), sub4(speed, stage_two));
                    store_vec(e, f + 0xe0, pull);
                    let limit = control_float(e, control, 0x14);
                    e.call(LIMIT_LENGTH, &args![f + 0xe0, limit]);
                    let mut result = add4(load_vec(e, f + 0xe0), stage_two);
                    store_vec(e, f + 0x60, result);
                    if gain_d != 0.0 {
                        let rotation = load_vec(e, element);
                        let ratio_limit = crate::native::to_float(
                            f64::from(gain_d)
                                * (f64::from(control_float(e, control, 0x28)) * f64::from(inverse)),
                        );
                        let turned = rotate_and_move(
                            e,
                            rotation,
                            load_vec(e, bone + 0x170),
                            load_vec(e, element - 0x10),
                        );
                        let wanted = mul4(sub4(turned, load_vec(e, bone + 0x140)), inv);
                        let push = mul4(sub4(wanted, result), splat(gain_d));
                        store_vec(e, f + 0xc0, push);
                        let inner = control_float(e, control, 0x20);
                        let ratio = e
                            .call(LIMIT_RATIO, &args![f + 0xc0, inner, ratio_limit])
                            .f32();
                        let errors = errors.addr();
                        if errors != 0 {
                            e.mem
                                .set_f32(errors.wrapping_add(i.wrapping_mul(4)), x87_quiet(ratio));
                        }
                        result = add4(load_vec(e, f + 0xc0), load_vec(e, f + 0x60));
                        store_vec(e, f + 0x60, result);
                    }
                    if !within_tolerance(e, load_vec(e, bone + 0x1b0), result) {
                        typed_call!(
                            FAMILY,
                            0x0056_16d0,
                            crate::havok::keyframe::rigid_set_linear_velocity(
                                e,
                                Ptr::new(bone),
                                Ptr::new(f + 0x60)
                            )
                        );
                    }
                    let rotation_slot = element - 0x30;
                    e.call(
                        ROTATION_DIFFERENCE,
                        &args![bone + 0x160, rotation_slot, f + 0xf0],
                    );
                    e.call(
                        ROTATION_DIFFERENCE,
                        &args![slot + 0x10, rotation_slot, f + 0x100],
                    );
                    copy_vec(e, rotation_slot, slot + 0x10);
                    let first_difference = load_vec(e, f + 0xf0);
                    let second_difference = load_vec(e, f + 0x100);
                    let old_rotation_speed = load_vec(e, slot + 0x30);
                    let rotation_speed = mul4(second_difference, inv);
                    store_vec(e, slot + 0x30, rotation_speed);
                    let rotation_goal = load_vec(e, bone + 0x1c0);
                    let rotation_acceleration = sub4(rotation_speed, old_rotation_speed);
                    let stage_one = add4(
                        mul4(splat(gain_a), rotation_acceleration),
                        mul4(rotation_goal, splat(kept)),
                    );
                    let remainder = sub4(rotation_speed, stage_one);
                    let stage_two = add4(mul4(splat(gain_b), remainder), stage_one);
                    store_vec(e, f + 0x100, remainder);
                    store_vec(e, f + 0x50, stage_two);
                    let rotation_pull = sub4(mul4(first_difference, inv), stage_two);
                    store_vec(e, f + 0xf0, rotation_pull);
                    let pull = mul4(splat(gain_c), rotation_pull);
                    store_vec(e, f + 0xd0, pull);
                    let limit = control_float(e, control, 0x18);
                    e.call(LIMIT_LENGTH, &args![f + 0xd0, limit]);
                    let mut rotation_result = add4(load_vec(e, f + 0xd0), load_vec(e, f + 0x50));
                    store_vec(e, f + 0x50, rotation_result);
                    if gain_d != 0.0 {
                        e.call(ROTATION_DIFFERENCE, &args![bone + 0x160, element, f + 0x90]);
                        let ratio_limit = crate::native::to_float(
                            (f64::from(control_float(e, control, 0x2c)) * f64::from(inverse))
                                * f64::from(gain_d),
                        );
                        let wanted = mul4(load_vec(e, f + 0x90), inv);
                        let push = mul4(sub4(wanted, load_vec(e, f + 0x50)), splat(gain_d));
                        store_vec(e, f + 0x90, push);
                        let inner = control_float(e, control, 0x24);
                        let ratio = e
                            .call(LIMIT_RATIO, &args![f + 0x90, inner, ratio_limit])
                            .f32();
                        let errors = errors.addr();
                        if errors != 0 {
                            let at = errors.wrapping_add(i.wrapping_mul(4));
                            let sum = f64::from(x87_quiet(e.mem.f32(at))) + f64::from(ratio);
                            e.mem.set_f32(at, crate::native::to_float(sum));
                        }
                        rotation_result = add4(load_vec(e, f + 0x90), load_vec(e, f + 0x50));
                        store_vec(e, f + 0x50, rotation_result);
                    }
                    if !within_tolerance(e, load_vec(e, bone + 0x1c0), rotation_result) {
                        typed_call!(
                            FAMILY,
                            0x0056_1800,
                            crate::havok::keyframe::rigid_set_angular_velocity(
                                e,
                                Ptr::new(bone),
                                Ptr::new(f + 0x50)
                            )
                        );
                    }
                }
                i += 1;
                element = element.wrapping_add(0x60);
                state = state.wrapping_add(0x40);
                if (i as i32) >= (e.mem.u32(list) as i32) {
                    break;
                }
            }
        });
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, scratch);
}
