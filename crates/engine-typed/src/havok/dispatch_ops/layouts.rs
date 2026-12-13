//! Havok record layouts shared by the operations and their differential fixtures.
use engine_core::prelude::*;

crate::image! {
    pub struct BhkForceController / BhkForceControllerImage: 0x70 {
        0x0 reserved_0: [u8; 8],
        0x08 flags: u16,
        0xa reserved_a: [u8; 14],
        0x18 limit: f32,
        0x1c reserved_1c: [u8; 4],
        0x20 delay: f32,
        0x24 reserved_24: [u8; 8],
        0x2c target: Ptr = u32,
        0x30 reserved_30: [u8; 16],
        0x40 force: [f32; 4],
        0x50 time_left: f32,
        0x54 reserved_54: [u8; 28],
    }
}

crate::image! {
    pub struct BhkRigidBodyCinfo / BhkRigidBodyCinfoImage: 0xe0 {
        0x00 m_collisionFilterInfo: u32,
        0x04 m_shape: Ptr = u32,
        0x8 reserved_8: [u8; 152],
        0xa0 m_centerOfMass: [f32; 4],
        0xb0 m_mass: f32,
        0xb4 reserved_b4: [u8; 16],
        0xc4 m_restitution: f32,
        0xc8 m_maxLinearVelocity: f32,
        0xcc m_maxAngularVelocity: f32,
        0xd0 m_allowedPenetrationDepth: f32,
        0xd4 reserved_d4: [u8; 3],
        0xd7 m_qualityType: i8,
        0xd8 reserved_d8: [u8; 8],
    }
}

crate::image! {
    pub struct ForwardingPackfileListerer / ForwardingPackfileListererImage: 0x10 {
        0x0 reserved_0: [u8; 8],
        0x08 forwarded_listener: Ptr = u32,
        0x0c world: Ptr = u32,
    }
}

crate::image! {
    pub struct HkDisplaySemiCircle / HkDisplaySemiCircleImage: 0xa0 {
        0x0 reserved_0: [u8; 8],
        0x08 geometry: Ptr = u32,
        0xc reserved_c: [u8; 100],
        0x70 startDirection: Inline<Vector> = [u8; 16],
        0x80 center: Inline<Vector> = [u8; 16],
        0x90 startAngle: f32,
        0x94 endAngle: f32,
        0x98 radius: f32,
        0x9c segments: i32,
    }
}

crate::image! {
    pub struct PenetrationState / PenetrationStateImage: 0x70 {
        0x0 reserved_0: [u8; 48],
        0x30 m_perturbed: Inline<[f32; 4]> = [u8; 16],
        0x40 m_radius: Inline<[f32; 4]> = [u8; 16],
        0x50 m_radiusSquared: f32,
        0x54 m_field54: u32,
        0x58 m_field58: u32,
        0x5c m_attempts: i32,
        0x60 m_field60: u32,
        0x64 m_field64: u32,
        0x68 m_field68: u32,
        0x6c m_firstAttempt: u32,
    }
}

pub use crate::havok::record_ops::layouts::{
    BhkNiCollisionObject, BhkNiTriStripsShape, BhkOrientHingedBodyAction,
    BhkPackedNiTriStripsShape, BhkPrismaticConstraint, BhkRigidBody, BhkWorld, ClassMap,
    HkArrayBase, HkCachedHashMap, HkDataClassDict, HkDataWorldDict, HkDataWorldNative,
    HkDebugDisplay, HkMapBase, HkStdioStreamWriter, HkStringBuf, HkStructureLayout, HkgpConvexHull,
    HkgpConvexHullImpl, HkpBoxShape, HkpCollisionDispatcher, HkpContinuousSimulation,
    HkpExtendedMeshShape, HkpLinearParametricCurve, HkpLinkedCollidable, HkpSimulationIsland,
    HkpTransformShape, ObjectTracker,
};

pub use crate::havok::object_ops::layouts::{
    BhkMultithreadedSystem, BhkSerializable, HkOstream, Vector,
};

pub use crate::havok::state_ops::layouts::HkDataClassNative;
