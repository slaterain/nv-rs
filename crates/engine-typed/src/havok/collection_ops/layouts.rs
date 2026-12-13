//! Havok record layouts shared by the operations and their differential fixtures.
use engine_core::prelude::*;

crate::image! {
    pub struct HkUnionFind / HkUnionFindImage: 0x8 {
        0x00 m_parents: Ptr = u32,
        0x04 m_numNodes: i32,
    }
}
