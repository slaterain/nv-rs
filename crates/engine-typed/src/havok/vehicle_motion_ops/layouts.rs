//! Havok record layouts shared by the operations and their differential fixtures.
use engine_core::prelude::*;

crate::image! {
    pub struct HkpVehicleDefaultBrake / HkpVehicleDefaultBrakeImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 m_wheel_braking_properties: Ptr = u32,
        0xc reserved_c: [u8; 8],
        0x14 m_wheels_min_time_to_block: f32,
    }
}

crate::image! {
    pub struct HkpVelocityConstraintMotor / HkpVelocityConstraintMotorImage: 0x20 {
        0x0 reserved_0: [u8; 4],
        0x04 m_memory_size: u16,
        0x06 m_reference_count: u16,
        0x08 m_type: u8,
        0x9 reserved_9: [u8; 3],
        0x0c m_min_force: f32,
        0x10 m_max_force: f32,
        0x14 m_tau: f32,
        0x18 m_velocity_target: f32,
        0x1c m_use_velocity_target_from_constraint_targets: u8,
        0x1d reserved_1d: [u8; 3],
    }
}

pub use crate::havok::scene_ops::layouts::HkpTriSampledHeightFieldBvTreeShape;
