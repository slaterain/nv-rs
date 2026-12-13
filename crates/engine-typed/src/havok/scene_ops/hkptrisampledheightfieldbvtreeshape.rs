use super::layouts::HkpTriSampledHeightFieldBvTreeShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const CONTAINER_VTABLE: u32 = 0x010c_6fd0;
const SHAPE_VTABLE: u32 = 0x010c_e404;
// Typed from 00d268f0
pub fn query_obb(
    e: &mut Engine,
    this: Ptr<HkpTriSampledHeightFieldBvTreeShape>,
    transform: Ptr,
    extents: Ptr,
    tolerance: f32,
    hits: Ptr,
) {
    e.with_stack(0x20, |e, aabb| {
        typed_call!(FAMILY,0x00c9_e120, crate::havok::sdk::support_90_min_returns_a_only_when_b_is_greater::aabb_of_a_transformed_box_spreads_around_the_translation(e, transform, extents, x87_quiet(tolerance), aabb));
        e.vcall(this.addr(), 0x30, &args![aabb, hits]);
    });
}

// Typed from 00d26ae0
pub fn get_aabb_impl(
    e: &mut Engine,
    this: Ptr<HkpTriSampledHeightFieldBvTreeShape>,
    transform: Ptr,
    tolerance: f32,
    aabb: Ptr,
) {
    let collection = e.get(this, HkpTriSampledHeightFieldBvTreeShape::m_child_shape);
    e.vcall(
        collection.addr(),
        0x1c,
        &args![transform, x87_quiet(tolerance), aabb],
    );
}

// Typed from 00d26b00
pub fn cast_ray_impl(
    e: &mut Engine,
    this: Ptr<HkpTriSampledHeightFieldBvTreeShape>,
    first: u32,
    second: u32,
    third: u32,
) -> u32 {
    let collection = e.get(this, HkpTriSampledHeightFieldBvTreeShape::m_child_shape);
    let height_field = typed_call!(
        FAMILY,
        0x00d2_6450,
        crate::havok::height_field::height_field_of(e, collection)
    )
    .addr();
    e.vcall(height_field, 0x20, &args![first, second, third]);
    first
}

// Typed from 00d26b50
pub fn construction_fills_the_header_and_references_the_collection(
    e: &mut Engine,
    this: Ptr<HkpTriSampledHeightFieldBvTreeShape>,
    collection: Ptr,
    want_rejection_test: u8,
) -> Ptr<HkpTriSampledHeightFieldBvTreeShape> {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr() + 8, 0);
    e.mem.set_u32(this.addr() + 0xc, 8);
    e.mem.set_u8(this.addr() + 0x10, 1);
    e.mem.set_u32(this.addr(), SHAPE_VTABLE);
    e.mem.set_u32(this.addr() + 0x14, CONTAINER_VTABLE);
    e.set(
        this,
        HkpTriSampledHeightFieldBvTreeShape::m_child_shape,
        collection,
    );
    e.call(ADD_REFERENCE, &args![collection]);
    e.set(
        this,
        HkpTriSampledHeightFieldBvTreeShape::m_want_aabb_rejection_test,
        want_rejection_test,
    );
    this
}
