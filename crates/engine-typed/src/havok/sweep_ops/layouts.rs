//! Havok record layouts shared by the operations and their differential fixtures.
use engine_core::prelude::*;

crate::image! {
    pub struct Hkp3AxisSweep / Hkp3AxisSweepImage: 0xe0 {
        0x0 reserved_0: [u8; 160],
        0xa0 nodes: u32,
        0xa4 node_count: i32,
        0xa8 node_capacity: u32,
        0xac x_endpoints: u32,
        0xb0 x_count: i32,
        0xb4 x_capacity: u32,
        0xb8 y_endpoints: u32,
        0xbc y_count: i32,
        0xc0 y_capacity: u32,
        0xc4 z_endpoints: u32,
        0xc8 z_count: i32,
        0xcc z_capacity: u32,
        0xd0 marker_count: i32,
        0xd4 marker_bits: i32,
        0xd8 markers: u32,
        0xdc exponent_offset: f32,
    }
}

crate::image! {
    pub struct HkpMoppRayBundleVirtualMachine / HkpMoppRayBundleVirtualMachineImage: 0xe0 {
        0x0 reserved_0: [u8; 16],
        0x10 m_info: Ptr = u32,
        0x14 reserved_14: [u8; 28],
        0x30 m_rays: Ptr = u32,
        0x34 reserved_34: [u8; 140],
        0xc0 m_output: Ptr = u32,
        0xc4 reserved_c4: [u8; 8],
        0xcc m_container: Ptr = u32,
        0xd0 m_chunkMask: u32,
        0xd4 reserved_d4: [u8; 12],
    }
}
