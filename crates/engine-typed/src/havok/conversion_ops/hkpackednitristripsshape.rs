use super::layouts::{HkPackedNiTriStripsData, HkPackedNiTriStripsShape};
use engine_core::prelude::*;
const CONTAINER_OFFSET: u32 = 0x10;
// Typed from 00ca35d0
pub fn hk_packed_ni_tri_strips_shape_get_next_key(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let shape = Ptr::<HkPackedNiTriStripsShape>::new(this.addr().wrapping_sub(CONTAINER_OFFSET));
    let data = e.get(shape, HkPackedNiTriStripsShape::spTriStripsData);
    let next = (key & 0x00ff_ffff).wrapping_add(1);
    let mut part = key >> 24;
    if next >= e.get(data, HkPackedNiTriStripsData::uiKeyCount) {
        return 0xffff_ffff;
    }
    let sub_parts = e.get(data, HkPackedNiTriStripsData::paSubPartData);
    // Pairs of sub-parts are added two at a time (even and odd running sums), then a last
    // single one when `part` is even.
    let mut even_sum = 0u32;
    let mut odd_sum = 0u32;
    let mut pair_end = 0u32;
    if (part as i32).wrapping_add(1) >= 2 {
        let pairs = part.wrapping_add(1) >> 1;
        for pair in 0..pairs {
            even_sum = even_sum.wrapping_add(e.mem.u32(sub_parts + 0x18 * pair + 4));
            odd_sum = odd_sum.wrapping_add(e.mem.u32(sub_parts + 0x18 * pair + 0x10));
        }
        pair_end = pairs * 2;
    }
    let last = if (pair_end as i32) <= (part as i32) {
        e.mem.u32(sub_parts + pair_end * 12 + 4)
    } else {
        0
    };
    let triangles = e.get(data, HkPackedNiTriStripsData::paTriData);
    let first_vertex = u32::from(e.mem.u16(triangles + next * 8));
    let total = odd_sum.wrapping_add(even_sum).wrapping_add(last);
    if first_vertex >= total {
        part = part.wrapping_add(1);
    }
    (next & 0x00ff_ffff) | (part << 24)
}
