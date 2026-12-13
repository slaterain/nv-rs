use super::layouts::HkpTriSampledHeightFieldCollection;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const COLLECTION_VTABLE: u32 = 0x010c_e390;
const CONTAINER_VTABLE: u32 = 0x010c_e370;
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
type Vec4 = [f32; 4];
// Typed from 00d26700
pub fn hkp_tri_sampled_height_field_collection_hkp_tri_sampled_height_field_collection(
    e: &mut Engine,
    this: Ptr<HkpTriSampledHeightFieldCollection>,
    height_field: Ptr,
    radius: f32,
) -> Ptr<HkpTriSampledHeightFieldCollection> {
    typed_call!(
        FAMILY,
        0x00d2_1410,
        crate::havok::scene_ops::hkpshapecollection::hkp_shape_collection_constructor(
            e,
            this.cast(),
            7u32,
            2u8
        )
    );
    e.mem.set_u32(this.addr(), COLLECTION_VTABLE);
    e.mem.set_u32(this.addr() + 0x10, CONTAINER_VTABLE);
    e.mem.set_u32(this.addr() + 0x24, 0);
    e.mem.set_u32(this.addr() + 0x28, 0);
    e.mem.set_u32(this.addr() + 0x2c, 0x8000_0000);
    e.mem.set_f32(this.addr() + 0x20, x87_quiet(radius));
    e.set(
        this,
        HkpTriSampledHeightFieldCollection::m_heightfield,
        height_field,
    );
    store_vec(e, this.addr() + 0x30, [0.0; 4]);
    e.call(ADD_REFERENCE, &args![height_field]);
    this
}
