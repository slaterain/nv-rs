//! Havok record layouts shared by the operations and their differential fixtures.

crate::image! {
    pub struct HkpVehicleDefaultEngine / HkpVehicleDefaultEngineImage: 0x30 {
        0x0 reserved_0: [u8; 8],
        0x08 m_min_rpm: f32,
        0x0c m_opt_rpm: f32,
        0x10 m_max_rpm: f32,
        0x14 m_max_torque: f32,
        0x18 m_torque_factor_at_min_rpm: f32,
        0x1c m_torque_factor_at_max_rpm: f32,
        0x20 m_resistance_factor_at_min_rpm: f32,
        0x24 m_resistance_factor_at_opt_rpm: f32,
        0x28 m_resistance_factor_at_max_rpm: f32,
        0x2c m_clutch_slip_rpm: f32,
    }
}

pub use crate::havok::scene_ops::layouts::HkpTriSampledHeightFieldBvTreeShape;
