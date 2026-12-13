//! Havok record layouts shared by the operations and their differential fixtures.
use engine_core::prelude::*;

crate::image! {
    pub struct ListenerCache / ListenerCacheImage: 0x1c {
        0x00 listener: Ptr = u32,
        0x04 handles: Inline<HkMapBase> = [u8; 12],
        0x10 objects: Inline<HkArrayBase> = [u8; 12],
    }
}

pub use crate::havok::record_ops::layouts::{
    BhkLiquidAction, BhkNiCollisionObject, BhkNiTriStripsShape, BhkOrientHingedBodyAction,
    BhkPackedNiTriStripsShape, BhkPrismaticConstraint, BhkRigidBody, ClassMap, HkArrayBase,
    HkDataWorldNative, HkMapBase, HkStdioStreamWriter, HkStringBuf, HkStringPtr, HkgpConvexHull,
    HkgpConvexHullImpl, HkpCollisionDispatcher, HkpContinuousSimulation, HkpTransformShape,
};

pub use crate::havok::object_ops::layouts::{BhkMultithreadedSystem, ConstrainedSystem, Vector};

pub use crate::havok::state_ops::layouts::HkDataClassNative;

pub use crate::havok::dispatch_ops::layouts::{
    BhkRigidBodyCinfo, HkDisplaySemiCircle, PenetrationState,
};
