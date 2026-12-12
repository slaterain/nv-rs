use super::layouts::{HkpVehicleDefaultAnalogDriverInput, HkpVehicleDriverInputAnalogStatus};
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|i| a[i] + b[i])
}
fn inverse_length(x: f32) -> f32 {
    let r = rsqrt_estimate(x);
    let refined = (0.5 * r) * (3.0 - (x * r) * r);
    if x == 0.0 {
        0.0
    } else {
        refined
    }
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|i| a[i] * b[i])
}
fn read_vec4(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|i| {
        f32::from_bits(
            e.mem
                .u32(address + 4 * u32::try_from(i).expect("index fits in a game word")),
        )
    })
}
fn sum_xyz(a: Vec4) -> f32 {
    a[2] + (a[1] + a[0])
}
type Vec4 = [f32; 4];
// Typed from 00e43780
pub fn calc_trying_to_reverse(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultAnalogDriverInput>,
    result: Ptr,
    _unused_2: u32,
    instance: Ptr,
    status: Ptr<HkpVehicleDriverInputAnalogStatus>,
    _unused_5: u32,
) -> Ptr {
    let out = result.addr();
    if e.get(this, HkpVehicleDefaultAnalogDriverInput::m_auto_reverse) == 0 {
        let pressed = e.get(
            status,
            HkpVehicleDriverInputAnalogStatus::m_reverse_button_pressed,
        );
        e.mem.set_u8(out, pressed);
        return result;
    }
    let body = e.mem.u32(instance.addr() + 0x18);
    let velocity = read_vec4(e, body + 0x1b0);
    let reversing = e.mem.u8(instance.addr() + 0xcc) != 0;
    let squared = sum_xyz(mul(velocity, velocity));
    let speed = squared.sqrt();
    let threshold = f32::from_bits(0x3fb1_c71d);
    let slow = speed < threshold;
    let position_y = f64::from(x87_quiet(
        e.get(status, HkpVehicleDriverInputAnalogStatus::m_position_y),
    ));
    let ahead = position_y > f64::from(0.1f32);
    let epsilon = f32::from_bits(0x3400_0000);
    if ahead && epsilon < speed {
        let data = e.mem.u32(instance.addr() + 0x1c);
        let u = read_vec4(e, data + 0x40);
        let r0 = read_vec4(e, body + 0xf0);
        let r1 = read_vec4(e, body + 0x100);
        let r2 = read_vec4(e, body + 0x110);
        let forward = add_lanes(
            add_lanes(mul([u[1]; 4], r1), mul([u[0]; 4], r0)),
            mul([u[2]; 4], r2),
        );
        let inverse_speed = inverse_length(squared);
        let inverse_forward = inverse_length(sum_xyz(mul(forward, forward)));
        let product = mul(
            mul([inverse_speed; 4], velocity),
            mul([inverse_forward; 4], forward),
        );
        if epsilon > sum_xyz(product) {
            e.mem.set_u8(out, 1);
            return result;
        }
    }
    let value = if reversing {
        if slow {
            u8::from(ahead)
        } else {
            1
        }
    } else {
        u8::from(slow && ahead)
    };
    e.mem.set_u8(out, value);
    result
}
