use super::layouts::HkpCollisionDispatcher;
use engine_core::prelude::*;
const CONTACT_MGR_FACTORY_COUNT: u32 = 64;
const CONTACT_MGR_FACTORY_NAME: u32 = 0x010c_c790;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const SHAPE_INHERITANCE_NAME: u32 = 0x010c_c7a4;
fn dispatcher_address(this: Ptr<HkpCollisionDispatcher>, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}
// Typed from 00cfbed0
pub fn hkp_collision_dispatcher_calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    collector: u32,
    _unused_1: u32,
) {
    let capacity_and_flags = e.get(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
    );
    if (capacity_and_flags as i32) >= 0 || e.mem.u8(collector + 0x10) != 0 {
        let data = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceData);
        let size = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize);
        let capacity_bytes = (capacity_and_flags & 0x3fff_ffff).wrapping_mul(8);
        let allocated = e
            .call(GET_ALLOCATED_SIZE, &args![data, capacity_bytes])
            .u32();
        e.vcall(
            collector,
            0x14,
            &args![
                3u32,
                SHAPE_INHERITANCE_NAME,
                data,
                (size as u32).wrapping_mul(8),
                allocated
            ],
        );
    }
    for index in 0..CONTACT_MGR_FACTORY_COUNT {
        let factory = e.mem.u32(dispatcher_address(this, 0xc + 4 * index));
        e.vcall(
            collector,
            0xc,
            &args![CONTACT_MGR_FACTORY_NAME, factory, 0u32],
        );
    }
}
