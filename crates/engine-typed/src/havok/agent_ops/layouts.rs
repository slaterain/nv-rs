//! Havok record layouts shared by the operations and their differential fixtures.
use engine_core::prelude::*;

crate::image! {
    pub struct Cloner / ClonerImage: 0x14 {
        0x00 destination: Ptr = u32,
        0x04 source: Ptr = u32,
        0x08 objects: Inline<HkMapBase> = [u8; 12],
    }
}

crate::image! {
    pub struct HkClassMember / HkClassMemberImage: 0x18 {
        0x00 m_name: u32,
        0x4 reserved_4: [u8; 4],
        0x08 m_enum: u32,
        0x0c m_type: u8,
        0x0d m_subtype: u8,
        0xe reserved_e: [u8; 2],
        0x10 m_flags: u16,
        0x12 m_offset: u16,
        0x14 reserved_14: [u8; 4],
    }
}

crate::image! {
    pub struct MemberInfo / MemberInfoImage: 0x14 {
        0x00 name: u32,
        0x4 reserved_4: [u8; 4],
        0x08 type_word: u32,
        0x0c class: u32,
        0x10 tuple_size: u32,
    }
}

crate::image! {
    pub struct ObjectRecord / ObjectRecordImage: 0x18 {
        0x00 written: u32,
        0x04 number: i32,
        0x08 flags_offset: u32,
        0x0c references: u32,
        0x10 handle_low: u32,
        0x14 handle_high: u32,
    }
}

pub use crate::havok::record_ops::layouts::{
    BhkRagdollPenetrationUtil, HkArrayBase, HkMapBase, HkgpConvexHull, HkgpConvexHullImpl,
    HkpBoxShape,
};

pub use crate::havok::object_ops::layouts::Vector;

pub use crate::havok::service_ops::layouts::ListenerCache;

pub use crate::havok::link_ops::layouts::{StringMap, TagfileWriter};

pub use crate::havok::callback_ops::layouts::Copier;

pub use crate::havok::scene_ops::layouts::{
    HkpEntityCallbacks, HkpTyremarksInfo, HkpVehicleCastBatchingManager,
    HkpVehicleLinearCastBatchingManager,
};
