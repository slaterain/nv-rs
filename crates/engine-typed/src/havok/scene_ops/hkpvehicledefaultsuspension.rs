use super::layouts::HkpVehicleDefaultSuspension;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e397f0
pub fn calc_suspension(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultSuspension>,
    _unused_1: u32,
    instance: Ptr,
    records: Ptr,
    forces: Ptr,
) {
    let body = e.mem.u32(instance.addr() + 0x18);
    let mass = typed_call!(
        FAMILY,
        0x00c8_6430,
        crate::havok::sdk::hkpmotion::hkp_motion_get_mass(e, Ptr::new(body + 0xe0))
    );
    let data = e.mem.u32(instance.addr() + 0x1c);
    let wheel_count = |e: &Engine| i32::from(e.mem.u8(data + 0x20) as i8);
    if wheel_count(e) <= 0 {
        return;
    }
    let mass = f64::from(x87_quiet(mass));
    let mut wheel = 0i32;
    loop {
        let record = records
            .addr()
            .wrapping_add(0x48)
            .wrapping_add((wheel as u32).wrapping_mul(0x60));
        let force_at = forces.addr().wrapping_add((wheel as u32).wrapping_mul(4));
        if e.mem.u32(record.wrapping_sub(0x24)) == 0 {
            e.mem.set_f32(force_at, 0.0);
        } else {
            let springs = e
                .get(this, HkpVehicleDefaultSuspension::m_wheel_spring_params)
                .addr()
                .wrapping_add((wheel as u32).wrapping_mul(0xc));
            let params = e
                .get(this, HkpVehicleDefaultSuspension::m_wheel_params)
                .addr();
            let length = f64::from(x87_quiet(
                e.mem
                    .f32(params.wrapping_add((wheel as u32).wrapping_mul(0x30)) + 0x20),
            ));
            let compression = f64::from(e.mem.f32(record));
            let stretch = x87_quiet(crate::native::to_float(length - compression));
            let strength = f64::from(e.mem.f32(springs));
            let factor = f64::from(e.mem.f32(record + 8));
            let spring = crate::native::to_float(f64::from(stretch) * strength * factor);
            let speed = x87_quiet(e.mem.f32(record + 4));
            let damping_at = if speed < 0.0 {
                springs + 4
            } else {
                springs + 8
            };
            let damping = x87_quiet(e.mem.f32(damping_at));
            let net =
                crate::native::to_float(f64::from(spring) - f64::from(speed) * f64::from(damping));
            let force = crate::native::to_float(f64::from(x87_quiet(net)) * mass);
            e.mem.set_f32(force_at, force);
        }
        wheel += 1;
        if wheel >= wheel_count(e) {
            break;
        }
    }
}
