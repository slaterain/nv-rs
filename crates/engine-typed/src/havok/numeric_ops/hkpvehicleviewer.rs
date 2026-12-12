use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const STEP_LABEL: u32 = 0x010d_17e4;
fn draw_axles(e: &mut Engine, this: u32, scratch: u32, vehicle: u32, wheels: i32, points: u32) {
    let axles = e.mem.i32(e.mem.u32(vehicle + 0x1c) + 0x9c);
    if axles <= 0 {
        return;
    }
    let mut axle = 0i32;
    loop {
        let expected = i32::from(
            e.mem.i8(e
                .mem
                .u32(e.mem.u32(vehicle + 0x1c) + 0x98)
                .wrapping_add(axle as u32)),
        );
        let mut first = true;
        let mut count = 0i32;
        if wheels > 0 {
            let mut wheel = 0i32;
            let mut info_offset = 0u32;
            let mut parameter_offset = 0u32;
            let mut point = points;
            loop {
                let info = e.mem.u32(vehicle + 0x48).wrapping_add(info_offset);
                let parameters = e
                    .mem
                    .u32(e.mem.u32(vehicle + 0x1c) + 0x8c)
                    .wrapping_add(parameter_offset);
                let ground = e.mem.u32(info + 0x24);
                let tag = if ground != 0 {
                    ground.wrapping_add(0x10)
                } else {
                    0
                };
                if i32::from(e.mem.i8(parameters + 0x24)) == axle {
                    count += 1;
                    copy_vec(e, scratch + CURRENT_POINT, scratch + PREVIOUS_POINT);
                    copy_vec(e, point, scratch + CURRENT_POINT);
                    if first {
                        first = false;
                    } else {
                        draw_line(
                            e,
                            this,
                            scratch + PREVIOUS_POINT,
                            scratch + CURRENT_POINT,
                            0xff9a_cd32,
                            tag,
                        );
                    }
                    if count == expected {
                        break;
                    }
                }
                info_offset = info_offset.wrapping_add(0xe0);
                point = point.wrapping_add(0x10);
                wheel += 1;
                parameter_offset = parameter_offset.wrapping_add(0x28);
                if wheel >= wheels {
                    break;
                }
            }
        }
        axle += 1;
        if axle >= axles {
            break;
        }
    }
}
fn draw_wheel(
    e: &mut Engine,
    this: u32,
    scratch: u32,
    vehicle: u32,
    wheel: u32,
    point: u32,
    constants: [f32; 3],
) {
    let [zero, three, half] = constants;
    let info = e
        .mem
        .u32(vehicle + 0x48)
        .wrapping_add(wheel.wrapping_mul(0xe0));
    let parameters = e
        .mem
        .u32(e.mem.u32(vehicle + 0x1c) + 0x8c)
        .wrapping_add(wheel.wrapping_mul(0x28));
    let ground = e.mem.u32(info + 0x24);
    let tag = if ground != 0 {
        ground.wrapping_add(0x10)
    } else {
        0
    };
    draw_line(
        e,
        this,
        info,
        info + 0x50,
        wheel_color(ground, 0x0042_7071),
        tag,
    );
    let negative_radius = f32::from_bits(x87_quiet_bits(e.mem.u32(parameters)) ^ 0x8000_0000);
    let direction = load_vec(e, info + 0x80);
    let origin = load_vec(e, info);
    store_vec(
        e,
        point,
        addps(mulps(splat(negative_radius), direction), origin),
    );
    let angle = x87_quiet_bits(e.mem.u32(info + 0xc4)) ^ 0x8000_0000;
    typed_call!(
        FAMILY,
        0x00cb_2450,
        crate::havok::world::set_axis_angle(
            e,
            Ptr::new(scratch + WHEEL_QUATERNION),
            Ptr::new(info + 0xa0),
            f32::from_bits(angle)
        )
    );
    let q = load_vec(e, scratch + WHEEL_QUATERNION);
    let rotated = rotate_by_quaternion(e, q, direction);
    let scale = normalising_scale(sum_of_three(mulps(rotated, rotated)), zero, half, three);
    let radius = e.mem.f32(parameters);
    let offset = mulps(mulps(splat(scale), rotated), splat(radius));
    let centre = load_vec(e, point);
    store_vec(e, scratch + LINE_START, addps(centre, offset));
    store_vec(e, scratch + LINE_END, subps(centre, offset));
    let ground = e.mem.u32(info + 0x24);
    draw_line(
        e,
        this,
        scratch + LINE_START,
        scratch + LINE_END,
        wheel_color(ground, 0x0039_6666),
        tag,
    );
    let circle_angle = x87_quiet_bits(e.mem.u32(CIRCLE_ANGLE));
    let direction = load_vec(e, info + 0x80);
    let radius_vector = mulps(splat(e.mem.f32(parameters)), direction);
    store_vec(e, scratch + CIRCLE, radius_vector);
    typed_call!(
        FAMILY,
        0x00cb_2450,
        crate::havok::world::set_axis_angle(
            e,
            Ptr::new(scratch + CIRCLE_QUATERNION),
            Ptr::new(info + 0xa0),
            f32::from_bits(circle_angle)
        )
    );
    let mut q = load_vec(e, scratch + CIRCLE_QUATERNION);
    for step in 1..14u32 {
        let previous = scratch + CIRCLE + 0x10 * (step - 1);
        if step < 12 {
            let turned = rotate_by_quaternion(e, q, load_vec(e, previous));
            store_vec(e, previous + 0x10, turned);
        }
        if step < 13 {
            let moved = addps(load_vec(e, point), load_vec(e, previous));
            store_vec(e, previous, moved);
        }
        if step >= 2 {
            let from = scratch + CIRCLE + 0x10 * ((step - 2) % 12);
            let to = scratch + CIRCLE + 0x10 * ((step - 1) % 12);
            let ground = e.mem.u32(info + 0x24);
            draw_line(e, this, from, to, wheel_color(ground, 0x0039_6666), tag);
            q = load_vec(e, scratch + CIRCLE_QUATERNION);
        }
    }
}
const CIRCLE: u32 = 0;
const CIRCLE_ANGLE: u32 = 0x0107_8a5c;
const CIRCLE_QUATERNION: u32 = 0xd0;
const CURRENT_POINT: u32 = 0x110;
const LINE_END: u32 = 0xf0;
const LINE_START: u32 = 0xe0;
const PREVIOUS_POINT: u32 = 0x100;
const WHEEL_QUATERNION: u32 = 0xc0;
fn draw_line(e: &mut Engine, this: u32, from: u32, to: u32, color: u32, tag: u32) {
    let display = e.mem.u32(this.wrapping_sub(0x14));
    let process: u32 = e.global(PROCESS_ID);
    e.vcall(display, 0x24, &args![from, to, color, tag, process]);
}
fn rotate_by_quaternion(e: &Engine, q: Vec4, vector: Vec4) -> Vec4 {
    let halves = load_vec(e, NEGATIVE_HALVES);
    let dot = sum_of_three(mulps(vector, q));
    let cross = subps(
        mulps(shufps(vector, vector, 0xd2), shufps(q, q, 0xc9)),
        mulps(shufps(vector, vector, 0xc9), shufps(q, q, 0xd2)),
    );
    let w = splat(q[3]);
    let turned = mulps(cross, w);
    let diagonal = mulps(addps(mulps(w, w), halves), vector);
    let rest = addps(diagonal, mulps(splat(dot), q));
    let sum = addps(turned, rest);
    addps(sum, sum)
}
fn wheel_color(ground: u32, bits: u32) -> u32 {
    let mask = if ground != 0 { 0xffff_ffff } else { 0 };
    (mask & bits).wrapping_add(0xffbc_8f8f)
}
const NEGATIVE_HALVES: u32 = 0x010c_71e0;
const PROCESS_ID: u32 = 0x0126_8fcc;
fn addps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn normalising_scale(sum: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let value = (half * estimate) * (three - (sum * estimate) * estimate);
    if sum == zero {
        0.0
    } else {
        value
    }
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn subps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_of_three(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

type Vec4 = [f32; 4];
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
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}

const HALF_F32: u32 = 0x0101_6248;
const PROFILE_END: u32 = 0x010c_41f8;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;
// Typed from 00d63680
pub fn hkp_vehicle_viewer_post_simulation_callback(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let t = this.addr();
    profile_record(e, STEP_LABEL);
    let vehicle_count = e.mem.i32(t + 8);
    if vehicle_count > 0 {
        e.with_stack(0x120, |e, frame| {
            let scratch = frame.addr();
            let mut index = 0i32;
            loop {
                let vehicles = e.mem.u32(t + 4);
                let vehicle = e
                    .mem
                    .u32(vehicles.wrapping_add((index as u32).wrapping_mul(4)));
                let wheels = e.mem.i32(vehicle + 0x4c);
                let router =
                    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let top = e.mem.u32(router);
                let rounded = ((wheels as u32) << 4).wrapping_add(0x7f) & 0xffff_ff80;
                e.mem.set_u32(router, rounded.wrapping_add(top));
                if wheels > 0 {
                    let constants = [
                        e.mem.f32(ZERO_F32),
                        e.mem.f32(THREE_F32),
                        e.mem.f32(HALF_F32),
                    ];
                    for wheel in 0..wheels as u32 {
                        let point = top.wrapping_add(wheel.wrapping_mul(0x10));
                        draw_wheel(e, t, scratch, vehicle, wheel, point, constants);
                    }
                }
                draw_axles(e, t, scratch, vehicle, wheels, top);
                let router =
                    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                e.mem.set_u32(router, top);
                index += 1;
                if index >= vehicle_count {
                    break;
                }
            }
        });
    }
    profile_record(e, PROFILE_END);
}
