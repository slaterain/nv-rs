//! Havok record layouts shared by the operations and their differential fixtures.
use engine_core::prelude::*;

crate::image! {
    pub struct BhkEntity / BhkEntityImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0xc reserved_c: [u8; 8],
    }
}

crate::image! {
    pub struct BhkPlaneShape / BhkPlaneShapeImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0x0c pInfo: Ptr = u32,
        0x10 eMaterial: u32,
    }
}

crate::image! {
    pub struct HkClassEnum / HkClassEnumImage: 0x14 {
        0x00 m_name: Ptr = u32,
        0x04 m_items: Ptr = u32,
        0x08 m_numItems: i32,
        0xc reserved_c: [u8; 8],
    }
}

pub use crate::havok::record_ops::layouts::{
    BhkNiTriStripsShape, BhkOrientHingedBodyAction, HkArrayBase, HkMapBase, HkgpConvexHull,
    HkgpConvexHullImpl, HkpSimulationIsland, PrismaticCinfo,
};

pub use crate::havok::scene_ops::layouts::HkpVehicleLinearCastWheelCollide;
