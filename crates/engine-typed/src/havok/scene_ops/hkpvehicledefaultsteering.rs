use super::layouts::HkpVehicleDefaultSteering;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e43f70
pub fn calc_main_steering_angle(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultSteering>,
    _unused_1: u32,
    instance: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let body = e.mem.u32(instance.addr() + 0x18);
    let data = e.mem.u32(instance.addr() + 0x1c);
    let steer = f64::from(x87_quiet(e.mem.f32(input.addr() + 8)));
    let max_angle = f64::from(e.get(this, HkpVehicleDefaultSteering::m_max_steering_angle));
    e.mem
        .set_f32(output.addr(), crate::native::to_float(steer * max_angle));
    let direction: [f32; 4] = e.with_stack(0x10, |e, frame| {
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                frame,
                Ptr::new(body + 0xf0),
                Ptr::new(data + 0x40)
            )
        );
        std::array::from_fn(|i| {
            e.mem
                .f32(frame.addr() + 4 * u32::try_from(i).expect("index fits in a game word"))
        })
    });
    let body = e.mem.u32(instance.addr() + 0x18);
    let product: [f32; 4] = std::array::from_fn(|i| {
        e.mem
            .f32(body + 0x1b0 + 4 * u32::try_from(i).expect("index fits in a game word"))
            * direction[i]
    });
    let speed = (product[1] + product[0]) + product[2];
    let max_speed = e.get(
        this,
        HkpVehicleDefaultSteering::m_max_speed_full_steering_angle,
    );
    if max_speed < speed {
        let scale =
            crate::native::to_float(f64::from(x87_quiet(max_speed)) / f64::from(x87_quiet(speed)));
        let angle = f64::from(x87_quiet(e.mem.f32(output.addr())));
        let scaled = crate::native::to_float((angle * f64::from(scale)) * f64::from(scale));
        e.mem.set_f32(output.addr(), scaled);
    }
}

// Typed from 00e44010
pub fn calc_steering(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultSteering>,
    delta_time: f32,
    instance: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let bits = x87_quiet_bits(delta_time.to_bits());
    e.vcall(this.addr(), 0x10, &args![bits, instance, input, output]);
    let mut wheel = 0u32;
    if e.get(this, HkpVehicleDefaultSteering::m_does_wheel_steer_size) > 0 {
        loop {
            let flags = e
                .get(this, HkpVehicleDefaultSteering::m_does_wheel_steer)
                .addr();
            let angles = e.mem.u32(output.addr() + 4);
            if e.mem.u8(flags.wrapping_add(wheel)) != 0 {
                let angle = x87_quiet_bits(e.mem.u32(output.addr()));
                e.mem.set_u32(angles.wrapping_add(wheel * 4), angle);
            } else {
                e.mem.set_u32(angles.wrapping_add(wheel * 4), 0);
            }
            wheel += 1;
            if wheel as i32 >= e.get(this, HkpVehicleDefaultSteering::m_does_wheel_steer_size) {
                break;
            }
        }
    }
}
