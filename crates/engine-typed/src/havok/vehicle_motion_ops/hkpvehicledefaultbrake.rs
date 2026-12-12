use super::layouts::HkpVehicleDefaultBrake;
use engine_core::prelude::*;

// Typed from 00e398c0
pub fn calc_breaking_info(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultBrake>,
    delta_time: f32,
    instance: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let pedal = x87_quiet(e.mem.f32(input.addr() + 4));
    let handbrake_flag = e.mem.u8(input.addr() + 0xc);
    let output = output.addr();
    let mut some_wheel_blocks = false;
    let data = e.mem.u32(instance.addr() + 0x1c);
    let wheel_count =
        |e: &Engine| i32::from(e.mem.u8(e.mem.u32(instance.addr() + 0x1c) + 0x20) as i8);
    let delta = f64::from(x87_quiet(delta_time));
    if i32::from(e.mem.u8(data + 0x20) as i8) > 0 {
        let inverse = 1.0 / delta;
        let mut wheel = 0i32;
        loop {
            let properties = e
                .get(this, HkpVehicleDefaultBrake::m_wheel_braking_properties)
                .addr()
                .wrapping_add((wheel as u32).wrapping_mul(0xc));
            let blocked = e.mem.u8(properties + 8) != 0 && handbrake_flag != 0;
            let blocked_bytes = e.mem.u32(output + 0xc);
            e.mem
                .set_u8(blocked_bytes.wrapping_add(wheel as u32), u8::from(blocked));
            if e.mem.f32(properties + 4) < pedal {
                some_wheel_blocks = true;
            }
            let data = e.mem.u32(instance.addr() + 0x1c);
            let parameters = e
                .mem
                .u32(data + 0x8c)
                .wrapping_add((wheel as u32).wrapping_mul(0x28));
            let infos = e.mem.u32(instance.addr() + 0x48);
            let radius = f64::from(x87_quiet(e.mem.f32(parameters)));
            let info = f64::from(x87_quiet(
                e.mem.f32(
                    infos
                        .wrapping_add((wheel as u32).wrapping_mul(0xe0))
                        .wrapping_add(0xc0),
                ),
            ));
            let weight = f64::from(e.mem.f32(parameters + 4));
            let negated = crate::native::to_float(-((info * radius) * (weight * inverse)));
            let torque = crate::native::to_float(radius * f64::from(x87_quiet(negated)));
            let maximum =
                crate::native::to_float(f64::from(e.mem.f32(properties)) * f64::from(pedal));
            let torque = x87_quiet(torque);
            let torque = if maximum < torque.abs() {
                if torque > 0.0 {
                    maximum
                } else {
                    -maximum
                }
            } else {
                torque
            };
            let torques = e.mem.u32(output);
            e.mem.set_f32(
                torques.wrapping_add((wheel as u32).wrapping_mul(4)),
                x87_quiet(torque),
            );
            wheel += 1;
            if wheel >= wheel_count(e) {
                break;
            }
        }
    }
    if !some_wheel_blocks {
        e.mem.set_f32(output + 0x18, 0.0);
        return;
    }
    let timer = e.mem.f32(output + 0x18);
    if !(e.get(this, HkpVehicleDefaultBrake::m_wheels_min_time_to_block))
        .partial_cmp(&(timer))
        .is_some_and(|order| order.is_le())
    {
        e.mem.set_f32(
            output + 0x18,
            crate::native::to_float(delta + f64::from(timer)),
        );
        return;
    }
    let mut wheel = 0i32;
    if wheel_count(e) > 0 {
        loop {
            let properties = e
                .get(this, HkpVehicleDefaultBrake::m_wheel_braking_properties)
                .addr()
                .wrapping_add((wheel as u32).wrapping_mul(0xc));
            if e.mem.f32(properties + 4) < pedal {
                let blocked_bytes = e.mem.u32(output + 0xc);
                e.mem.set_u8(blocked_bytes.wrapping_add(wheel as u32), 1);
            }
            wheel += 1;
            if wheel >= wheel_count(e) {
                break;
            }
        }
    }
}
