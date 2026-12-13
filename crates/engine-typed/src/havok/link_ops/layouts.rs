//! Havok record layouts shared by the operations and their differential fixtures.
use engine_core::prelude::*;

crate::image! {
    pub struct DetectionInput / DetectionInputImage: 0x38 {
        0x00 skeleton: Ptr = u32,
        0x04 firstData: Ptr = u32,
        0x08 firstSize: i32,
        0x0c firstCapacity: u32,
        0x10 poseData: Ptr = u32,
        0x14 poseSize: i32,
        0x18 poseCapacity: u32,
        0x1c boneFlagsData: Ptr = u32,
        0x20 boneFlagsSize: i32,
        0x24 boneFlagsCapacity: u32,
        0x28 flagA: u8,
        0x29 flagB: u8,
        0x2a reserved_2a: [u8; 2],
        0x2c wordsData: Ptr = u32,
        0x30 wordsSize: i32,
        0x34 wordsCapacity: u32,
    }
}

crate::image! {
    pub struct HkDataObjectDict / HkDataObjectDictImage: 0x1c {
        0x0 reserved_0: [u8; 4],
        0x04 memory_size: u16,
        0x06 external_count: i16,
        0x08 reference_count: i32,
        0x0c class: Ptr<HkDataClassDict> = u32,
        0x10 members: Ptr = u32,
        0x14 member_count: i32,
        0x18 capacity_and_flags: u32,
    }
}

crate::image! {
    pub struct HkpGskCache / HkpGskCacheImage: 0xc {
        0x00 m_vertices_0: u16,
        0x02 m_vertices_1: u16,
        0x04 m_vertices_2: u16,
        0x06 m_vertices_3: u16,
        0x08 m_dimA: u8,
        0x09 m_dimB: u8,
        0x0a m_maxDims: u8,
        0x0b m_gskFlags: u8,
    }
}

crate::image! {
    pub struct StringMap / StringMapImage: 0x10 {
        0x0 reserved_0: [u8; 16],
    }
}

crate::image! {
    pub struct TagfileWriter / TagfileWriterImage: 0x74 {
        0x0 reserved_0: [u8; 16],
        0x10 strings: Inline<StringMap> = [u8; 16],
        0x20 classes: Inline<StringMap> = [u8; 16],
        0x30 next_object_number: u32,
        0x34 object_indices: Inline<HkMapBase> = [u8; 12],
        0x40 flag_bytes: Inline<HkArrayBase> = [u8; 12],
        0x4c records: Inline<HkArrayBase> = [u8; 12],
        0x58 cache: Inline<ListenerCache> = [u8; 28],
    }
}

pub use crate::havok::record_ops::layouts::{
    BhkLiquidAction, BhkNiCollisionObject, BhkRagdollPenetrationUtil, BhkRigidBody, BhkWorld,
    ClassMap, HkArrayBase, HkCachedHashMap, HkDataArrayNative, HkDataClassDict, HkDataObjectNative,
    HkDataWorldDict, HkDataWorldNative, HkDebugDisplay, HkMapBase, HkStringPtr, HkgpConvexHull,
    HkgpConvexHullImpl, HkpCollisionDispatcher, HkpContinuousSimulation, HkpLinearParametricCurve,
    HkpListShape, HkpSphereShape, HkpTriangleShape, ObjectTracker,
};

pub use crate::havok::object_ops::layouts::{BhkMultithreadedSystem, ConstrainedSystem, Vector};

pub use crate::havok::dispatch_ops::layouts::BhkRigidBodyCinfo;

pub use crate::havok::service_ops::layouts::ListenerCache;
