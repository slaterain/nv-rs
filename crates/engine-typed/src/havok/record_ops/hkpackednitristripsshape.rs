use super::layouts::{HkPackedNiTriStripsData, HkPackedNiTriStripsShape};
use engine_core::prelude::*;
const CONTAINER_OFFSET: u32 = 0x10;
// Typed from 00ca3670
pub fn hk_packed_ni_tri_strips_shape_get_collision_filter_info(
    e: &mut Engine,
    this: Ptr,
    key: u32,
) -> u32 {
    let shape = Ptr::<HkPackedNiTriStripsShape>::new(this.addr().wrapping_sub(CONTAINER_OFFSET));
    let data = e.get(shape, HkPackedNiTriStripsShape::spTriStripsData);
    let part = key >> 24;
    if part >= u32::from(e.get(data, HkPackedNiTriStripsData::usPartCount)) {
        return 0;
    }
    let sub_parts = e.get(data, HkPackedNiTriStripsData::paSubPartData);
    e.mem.u32(sub_parts + part * 12)
}
