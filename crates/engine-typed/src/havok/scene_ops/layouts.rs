//! Havok record layouts shared by the operations and their differential fixtures.
use engine_core::prelude::*;

crate::image! {
    pub struct HkStreamStatisticsCollector / HkStreamStatisticsCollectorImage: 0x2c {
        0x0 reserved_0: [u8; 20],
        0x14 m_data: Ptr = u32,
        0x18 m_size: i32,
        0x1C m_capacityAndFlags: u32,
        0x20 m_mapElem: u32,
        0x24 m_mapNumElems: u32,
        0x28 m_mapHashMod: i32,
    }
}

crate::image! {
    pub struct HkpEntityCallbacks / HkpEntityCallbacksImage: 0x220 {
        0x0 reserved_0: [u8; 172],
        0x0ac m_constraintsMaster: Ptr = u32,
        0x0b0 m_constraintsMasterSize: u16,
        0xb2 reserved_b2: [u8; 2],
        0x0b4 m_constraintsSlave: Ptr = u32,
        0x0b8 m_constraintsSlaveSize: i32,
        0xbc reserved_bc: [u8; 332],
        0x208 m_actions: Ptr = u32,
        0x20c m_actionsSize: u16,
        0x20e reserved_20e: [u8; 6],
        0x214 m_extendedListeners: Ptr = u32,
        0x218 reserved_218: [u8; 8],
    }
}

crate::image! {
    pub struct HkpTriSampledHeightFieldBvTreeShape / HkpTriSampledHeightFieldBvTreeShapeImage: 0x30 {
        0x0 reserved_0: [u8; 24],
        0x18 m_child_shape: Ptr = u32,
        0x1c m_child_size: u32,
        0x20 m_want_aabb_rejection_test: u8,
        0x21 reserved_21: [u8; 15],
    }
}

crate::image! {
    pub struct HkpTriSampledHeightFieldCollection / HkpTriSampledHeightFieldCollectionImage: 0x40 {
        0x0 reserved_0: [u8; 24],
        0x18 m_heightfield: Ptr = u32,
        0x1c reserved_1c: [u8; 4],
        0x20 m_radius: f32,
        0x24 m_welding_data: Ptr = u32,
        0x28 m_welding_size: u32,
        0x2c reserved_2c: [u8; 4],
        0x30 m_triangle_extrusion: [f32; 4],
    }
}

crate::image! {
    pub struct HkpTyremarksInfo / HkpTyremarksInfoImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 m_min_tyremark_energy: f32,
        0x0c m_max_tyremark_energy: f32,
        0x10 m_tyremarks_wheel: Ptr = u32,
        0x14 m_tyremarks_wheel_size: i32,
    }
}

crate::image! {
    pub struct HkpTyremarksWheel / HkpTyremarksWheelImage: 0x1c {
        0x0 reserved_0: [u8; 8],
        0x08 m_current_position: i32,
        0x0c m_num_points: i32,
        0x10 m_tyremark_points: Ptr = u32,
        0x14 m_tyremark_points_size: u32,
        0x18 m_tyremark_points_capacity: u32,
    }
}

crate::image! {
    pub struct HkpUnaryAction / HkpUnaryActionImage: 0x1c {
        0x0 reserved_0: [u8; 8],
        0x08 m_world: Ptr = u32,
        0xc reserved_c: [u8; 4],
        0x10 m_user_data: u32,
        0x14 reserved_14: [u8; 4],
        0x18 m_entity: Ptr = u32,
    }
}

crate::image! {
    pub struct HkpVehicleCastBatchingManager / HkpVehicleCastBatchingManagerImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 m_registered_vehicles: Ptr = u32,
        0x0c m_registered_vehicles_size: i32,
        0x10 reserved_10: [u8; 4],
        0x14 m_total_num_wheels: u16,
        0x16 reserved_16: [u8; 2],
    }
}

crate::image! {
    pub struct HkpVehicleDefaultAerodynamics / HkpVehicleDefaultAerodynamicsImage: 0x30 {
        0x0 reserved_0: [u8; 8],
        0x08 m_air_density: f32,
        0x0c m_frontal_area: f32,
        0x10 m_drag_coefficient: f32,
        0x14 m_lift_coefficient: f32,
        0x18 reserved_18: [u8; 24],
    }
}

crate::image! {
    pub struct HkpVehicleDefaultAnalogDriverInput / HkpVehicleDefaultAnalogDriverInputImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 m_slope_change_point_x: f32,
        0x0c m_initial_slope: f32,
        0x10 m_dead_zone: f32,
        0x14 m_auto_reverse: u8,
        0x15 reserved_15: [u8; 3],
    }
}

crate::image! {
    pub struct HkpVehicleDefaultSteering / HkpVehicleDefaultSteeringImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 m_max_steering_angle: f32,
        0x0c m_max_speed_full_steering_angle: f32,
        0x10 m_does_wheel_steer: Ptr = u32,
        0x14 m_does_wheel_steer_size: i32,
    }
}

crate::image! {
    pub struct HkpVehicleDefaultSuspension / HkpVehicleDefaultSuspensionImage: 0x20 {
        0x0 reserved_0: [u8; 8],
        0x08 m_wheel_params: Ptr = u32,
        0xc reserved_c: [u8; 8],
        0x14 m_wheel_spring_params: Ptr = u32,
        0x18 reserved_18: [u8; 8],
    }
}

crate::image! {
    pub struct HkpVehicleDefaultTransmission / HkpVehicleDefaultTransmissionImage: 0x34 {
        0x0 reserved_0: [u8; 8],
        0x08 m_downshift_rpm: f32,
        0x0c m_upshift_rpm: f32,
        0x10 m_primary_transmission_ratio: f32,
        0x14 m_clutch_delay_time: f32,
        0x18 m_reverse_gear_ratio: f32,
        0x1c m_gears_ratio: Ptr = u32,
        0x20 m_gears_ratio_size: i32,
        0x24 reserved_24: [u8; 4],
        0x28 m_wheels_torque_ratio: Ptr = u32,
        0x2c m_wheels_torque_ratio_size: i32,
        0x30 reserved_30: [u8; 4],
    }
}

crate::image! {
    pub struct HkpVehicleDefaultVelocityDamper / HkpVehicleDefaultVelocityDamperImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 m_normal_spin_damping: f32,
        0x0c m_collision_spin_damping: f32,
        0x10 m_collision_threshold: f32,
    }
}

crate::image! {
    pub struct HkpVehicleDriverInputAnalogStatus / HkpVehicleDriverInputAnalogStatusImage: 0x14 {
        0x0 reserved_0: [u8; 4],
        0x04 m_mem_size: u16,
        0x06 m_reference_count: u16,
        0x08 m_position_x: f32,
        0x0c m_position_y: f32,
        0x10 m_handbrake_enabled: u8,
        0x11 m_reverse_button_pressed: u8,
        0x12 reserved_12: [u8; 2],
    }
}

crate::image! {
    pub struct HkpVehicleLinearCastBatchingManager / HkpVehicleLinearCastBatchingManagerImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 m_registered_vehicles: Ptr = u32,
        0x0c m_registered_vehicles_size: i32,
        0x10 reserved_10: [u8; 4],
        0x14 m_total_num_wheels: u16,
        0x16 reserved_16: [u8; 2],
    }
}

crate::image! {
    pub struct HkpVehicleLinearCastWheelCollide / HkpVehicleLinearCastWheelCollideImage: 0x34 {
        0x0 reserved_0: [u8; 12],
        0x0c m_collision_filter_info: u32,
        0x10 m_wheel_states: Ptr = u32,
        0x14 m_wheel_states_size: i32,
        0x18 m_wheel_states_capacity_and_flags: u32,
        0x1c reserved_1c: [u8; 12],
        0x28 m_chassis: Ptr = u32,
        0x2c m_max_extra_penetration: f32,
        0x30 m_start_point_tolerance: f32,
    }
}

crate::image! {
    pub struct HkpVehicleManager / HkpVehicleManagerImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 m_registered_vehicles: Ptr = u32,
        0x0c m_registered_vehicles_size: i32,
        0x10 m_registered_vehicles_capacity: u32,
    }
}
