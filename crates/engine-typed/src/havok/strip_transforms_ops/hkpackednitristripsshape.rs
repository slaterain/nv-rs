use super::layouts::HkPackedNiTriStripsData;
use engine_core::prelude::*;

// Typed from 00ca35f5
pub fn advance_strip_part(
    e: &mut Engine,
    data: Ptr<HkPackedNiTriStripsData>,
    part: u32,
    next: u32,
) -> u32 {
    let mut even_sum = 0u32;
    let mut odd_sum = 0u32;
    let mut pair_end = 0u32;
    if (part.wrapping_add(1) as i32) >= 2 {
        let sub_parts = e.get(data, HkPackedNiTriStripsData::paSubPartData);
        let pairs = part.wrapping_add(1) >> 1;
        pair_end = pairs.wrapping_mul(2);
        let mut cursor = sub_parts.wrapping_add(0x10);
        for _ in 0..pairs {
            even_sum = even_sum.wrapping_add(e.mem.u32(cursor.wrapping_sub(0xc)));
            odd_sum = odd_sum.wrapping_add(e.mem.u32(cursor));
            cursor = cursor.wrapping_add(0x18);
        }
    }
    let last = if (pair_end as i32) <= (part as i32) {
        let sub_parts = e.get(data, HkPackedNiTriStripsData::paSubPartData);
        e.mem.u32(
            sub_parts
                .wrapping_add(pair_end.wrapping_mul(12))
                .wrapping_add(4),
        )
    } else {
        0
    };
    let triangles = e.get(data, HkPackedNiTriStripsData::paTriData);
    let first_vertex = u32::from(e.mem.u16(triangles.wrapping_add(next.wrapping_mul(8))));
    let total = odd_sum.wrapping_add(even_sum).wrapping_add(last);
    let part = if first_vertex >= total {
        part.wrapping_add(1)
    } else {
        part
    };
    (next & 0x00ff_ffff) | (part << 24)
}
