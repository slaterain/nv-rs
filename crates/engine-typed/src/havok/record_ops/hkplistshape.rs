use super::layouts::HkpListShape;
use engine_core::prelude::*;
const BASE_ARGUMENT: u32 = 0x0126_9198;
const BASE_CALC_STATISTICS: u32 = 0x00d2_13e0;
const BLOCK_QUERY: u32 = 0x00d0_6f80;
const CHILD_ARRAY_NAME: u32 = 0x010c_c3a4;
const CHILD_NAME: u32 = 0x010c_6fec;
// Typed from 00cf5440
pub fn hkp_list_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpListShape>,
    collector: Ptr,
    _unused_1: u32,
) {
    let capacity = e.get(this, HkpListShape::m_childInfoCapacityAndFlags);
    let reports = (capacity as i32) >= 0 || e.mem.u8(collector.addr() + 0x10) != 0;
    if reports {
        let data = e.get(this, HkpListShape::m_childInfo).addr();
        let word = e
            .call(BLOCK_QUERY, &args![data, (capacity & 0x3fff_ffff) << 4])
            .u32();
        let data = e.get(this, HkpListShape::m_childInfo).addr();
        let used = (e.get(this, HkpListShape::m_childInfoSize) as u32) << 4;
        e.vcall(
            collector.addr(),
            0x14,
            &args![3u32, CHILD_ARRAY_NAME, data, used, word],
        );
    }
    let count = e.get(this, HkpListShape::m_childInfoSize);
    if count > 0 {
        let mut offset = 0u32;
        let mut index = 0;
        loop {
            let data = e.get(this, HkpListShape::m_childInfo).addr();
            let child = e.mem.u32(data.wrapping_add(offset));
            e.vcall(collector.addr(), 0xc, &args![CHILD_NAME, child, 0u32]);
            index += 1;
            offset = offset.wrapping_add(0x10);
            if index >= e.get(this, HkpListShape::m_childInfoSize) {
                break;
            }
        }
    }
    e.call(BASE_CALC_STATISTICS, &args![this, collector, BASE_ARGUMENT]);
}
