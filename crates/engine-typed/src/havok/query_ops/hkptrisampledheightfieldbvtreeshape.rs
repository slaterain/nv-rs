use super::layouts::HkpTriSampledHeightFieldBvTreeShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONTAINER_BASE_VTABLE: u32 = 0x010c_6fb0;
const CONTAINER_VTABLE: u32 = 0x010c_6fd0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SHAPE_BASE_VTABLE: u32 = 0x0102_e388;
// Typed from 00d5e070
pub fn hkp_tri_sampled_height_field_bv_tree_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<HkpTriSampledHeightFieldBvTreeShape>,
    flags: u8,
) -> Ptr<HkpTriSampledHeightFieldBvTreeShape> {
    let collection = e.get(this, HkpTriSampledHeightFieldBvTreeShape::m_child_shape);
    e.mem.set_u32(this.addr() + 0x14, CONTAINER_VTABLE);
    if collection.addr() != 0 {
        e.call(REMOVE_REFERENCE, &args![collection]);
    }
    e.mem.set_u32(this.addr() + 0x14, CONTAINER_BASE_VTABLE);
    e.mem.set_u32(this.addr(), SHAPE_BASE_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
