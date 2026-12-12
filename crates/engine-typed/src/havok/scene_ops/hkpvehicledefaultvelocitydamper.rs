use super::layouts::HkpVehicleDefaultVelocityDamper;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e43ae0
pub fn apply_velocity_damping(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultVelocityDamper>,
    delta_time: f32,
    instance: Ptr,
) {
    let body = e.mem.u32(instance.addr() + 0x18);
    let threshold = x87_quiet(e.get(this, HkpVehicleDefaultVelocityDamper::m_collision_threshold));
    let spin: [f32; 4] = std::array::from_fn(|i| {
        f32::from_bits(
            e.mem
                .u32(body + 0x1c0 + 4 * u32::try_from(i).expect("index fits in a game word")),
        )
    });
    let squares: [f32; 4] = std::array::from_fn(|i| spin[i] * spin[i]);
    let spin_squared = squares[2] + (squares[1] + squares[0]);
    let threshold_squared = crate::native::to_float(f64::from(threshold) * f64::from(threshold));
    let damping = if threshold_squared < spin_squared {
        e.get(
            this,
            HkpVehicleDefaultVelocityDamper::m_collision_spin_damping,
        )
    } else {
        e.get(this, HkpVehicleDefaultVelocityDamper::m_normal_spin_damping)
    };
    let mut factor =
        crate::native::to_float(1.0 - f64::from(x87_quiet(damping)) * f64::from(delta_time));
    if factor < 0.0 {
        factor = 0.0;
    }
    e.with_stack(0x10, |e, vector| {
        for (i, lane) in spin.iter().enumerate() {
            e.mem.set_f32(
                vector.addr() + 4 * u32::try_from(i).expect("index fits in a game word"),
                factor * lane,
            );
        }
        typed_call!(
            FAMILY,
            0x0056_1800,
            crate::havok::keyframe::rigid_set_angular_velocity(e, Ptr::new(body), vector)
        );
    });
}
