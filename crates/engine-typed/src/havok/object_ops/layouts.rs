//! Havok record layouts shared by the operations and their differential fixtures.
use engine_core::prelude::*;

crate::image! {
    pub struct BhkMultithreadedSystem / BhkMultithreadedSystemImage: 0x1c {
        0x0 reserved_0: [u8; 4],
        0x04 iNumThreadsValue: u32,
        0x8 reserved_8: [u8; 4],
        0x0c uiMTResourceOwner: u32,
        0x10 pCurrentMTWorld: Ptr = u32,
        0x14 pJobQueue: Ptr = u32,
        0x18 pJobThreadPool: Ptr = u32,
    }
}

crate::image! {
    pub struct BhkPhantom / BhkPhantomImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0xc reserved_c: [u8; 12],
    }
}

crate::image! {
    pub struct BhkPositionConstraintMotor / BhkPositionConstraintMotorImage: 0x24 {
        0x0 reserved_0: [u8; 20],
        0x14 firstWord: u32,
        0x18 secondWord: u32,
        0x1c thirdWord: u32,
        0x20 fourthWord: u32,
    }
}

crate::image! {
    pub struct BhkSPCollisionObject / BhkSPCollisionObjectImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 sceneObject: Ptr = u32,
        0xc reserved_c: [u8; 4],
        0x10 worldObject: Ptr = u32,
    }
}

crate::image! {
    pub struct BhkSerializable / BhkSerializableImage: 0x10 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0x0C pInfo: Ptr = u32,
    }
}

crate::image! {
    pub struct BhkSphereShape / BhkSphereShapeImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0x0C pInfo: Ptr = u32,
        0x10 reserved_10: [u8; 4],
    }
}

crate::image! {
    pub struct BhkSpringDamperConstraintMotor / BhkSpringDamperConstraintMotorImage: 0x1c {
        0x0 reserved_0: [u8; 20],
        0x14 firstWord: u32,
        0x18 secondWord: u32,
    }
}

crate::image! {
    pub struct ConstrainedSystem / ConstrainedSystemImage: 0x24 {
        0x00 pRoot3d: Ptr = u32,
        0x04 pRagdollInstance: Ptr = u32,
        0x08 pSkel: Ptr = u32,
        0x0c pBoundingPhantom: Ptr = u32,
        0x10 pDetectionUtil: Ptr = u32,
        0x14 penetratedBones: Ptr = u32,
        0x18 penetratedBonesSize: i32,
        0x1c penetratedBonesCapacity: u32,
        0x20 bPenetrating: bool,
        0x21 reserved_21: [u8; 3],
    }
}

crate::image! {
    pub struct HkOstream / HkOstreamImage: 0xC {
        0x00 vftable: u32,
        0x4 reserved_4: [u8; 2],
        0x06 m_referenceCount: i16,
        0x08 m_writer: Ptr = u32,
    }
}

crate::image! {
    pub struct HkpAllCdPointCollector / HkpAllCdPointCollectorImage: 0x3A0 {
        0x0 reserved_0: [u8; 16],
        0x10 m_hits: Inline<HkArrayBase> = [u8; 12],
        0x1c reserved_1c: [u8; 900],
    }
}

crate::image! {
    pub struct HkpMoppBvTreeShape / HkpMoppBvTreeShapeImage: 0x40 {
        0x0 reserved_0: [u8; 20],
        0x14 m_code: Ptr = u32,
        0x18 m_moppData: u32,
        0x1c m_moppDataSize: u32,
        0x20 reserved_20: [u8; 20],
        0x34 m_childShape: Ptr = u32,
        0x38 reserved_38: [u8; 8],
    }
}

crate::image! {
    pub struct HkxAnimatedMatrix / HkxAnimatedMatrixImage: 0x14 {
        0x0 reserved_0: [u8; 4],
        0x04 m_memSizeAndFlags: u16,
        0x06 m_referenceCount: i16,
        0x08 m_matrices_data: Ptr = u32,
        0x0C m_matrices_size: i32,
        0x10 m_matrices_capacityAndFlags: u32,
    }
}

crate::image! {
    pub struct Vector / VectorImage: 0x10 {
        0x0 reserved_0: [u8; 16],
    }
}

pub use crate::havok::record_ops::layouts::{
    BhkLiquidAction, BhkRagdollPenetrationUtil, BhkRigidBody, HkArrayBase, HkDebugDisplay,
    HkStringBuf, HkStringPtr, HkpBoxShape, HkpConvexTransformShape, HkpMultiSphereShape,
};
pub use engine_core::types::NiTPointerMap;
