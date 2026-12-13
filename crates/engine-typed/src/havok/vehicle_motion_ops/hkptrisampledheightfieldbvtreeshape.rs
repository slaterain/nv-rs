use super::layouts::HkpTriSampledHeightFieldBvTreeShape;
use engine_core::prelude::*;

// Typed from 00d268b0
pub fn calc_size_for_spu(
    e: &mut Engine,
    this: Ptr<HkpTriSampledHeightFieldBvTreeShape>,
    param: u32,
    _unused_1: u32,
) -> i32 {
    let collection = e.get(this, HkpTriSampledHeightFieldBvTreeShape::m_child_shape);
    let size = e
        .vcall(collection.addr(), 0x18, &args![param, 0x100u32])
        .u32();
    if size > 0x100 {
        return -1;
    }
    e.set(
        this,
        HkpTriSampledHeightFieldBvTreeShape::m_child_size,
        size,
    );
    0x30
}
