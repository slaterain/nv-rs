//! Havok record layouts shared by the operations and their differential fixtures.
use engine_core::prelude::*;

crate::image! {
    pub struct HkDataClassNative / HkDataClassNativeImage: 0x14 {
        0x0 reserved_0: [u8; 4],
        0x04 memory_size: u16,
        0x06 external_count: u16,
        0x08 reference_count: u32,
        0x0c class: Ptr = u32,
        0x10 world: Ptr<HkDataWorldNative> = u32,
    }
}

pub use crate::havok::record_ops::layouts::{
    BhkLiquidAction, BhkNiCollisionObject, BhkNiTriStripsShape, BhkPackedNiTriStripsShape,
    BhkPickData, BhkWorld, ClassMap, ConvexListShape, HkCachedHashMap, HkDataArrayNative,
    HkDataObjectNative, HkDataWorldNative, HkSystemMemoryBlockServer, HkpCharacterMotion,
};

pub use crate::havok::object_ops::layouts::{
    BhkPositionConstraintMotor, BhkSpringDamperConstraintMotor,
};
