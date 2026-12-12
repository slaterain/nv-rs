//! Havok record layouts shared by the operations and their differential fixtures.
use engine_core::prelude::*;

crate::image! {
    pub struct Copier / CopierImage: 0x30 {
        0x00 registry: Ptr = u32,
        0x04 packfile: Ptr = u32,
        0x08 flag: u32,
        0x0c native_references: Inline<HkMapBase> = [u8; 12],
        0x18 objects: Inline<HkMapBase> = [u8; 12],
        0x24 in_progress: Inline<HkArrayBase> = [u8; 12],
    }
}

crate::image! {
    pub struct HkMathUtilDecomposition / HkMathUtilDecompositionImage: 0x100 {
        0x0 reserved_0: [u8; 48],
        0x30 hasScale: bool,
        0x31 hasSkew: bool,
        0x32 flips: bool,
        0x33 reserved_33: [u8; 205],
    }
}

pub use crate::havok::record_ops::layouts::{
    BhkRigidBody, HkArrayBase, HkDebugDisplay, HkMapBase, HkpTransformShape,
};

pub use crate::havok::object_ops::layouts::Vector;

pub use crate::havok::service_ops::layouts::ListenerCache;

pub use crate::havok::link_ops::layouts::{StringMap, TagfileWriter};
