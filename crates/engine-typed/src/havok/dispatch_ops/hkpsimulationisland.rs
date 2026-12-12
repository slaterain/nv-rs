use super::layouts::HkpSimulationIsland;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ACTION_ISLAND: u32 = 0x0c;
fn array_push(e: &mut Engine, array: u32, item: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), item);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const ISLAND_VTABLE: u32 = 0x010c_cf28;
const TIME_OF_DEACTIVATION_INITIAL: u32 = 0x0104_eb20;
// Typed from 00d07470
pub fn hkp_simulation_island_add_action(
    e: &mut Engine,
    this: Ptr<HkpSimulationIsland>,
    action: Ptr,
) {
    array_push(e, this.addr() + 0x38, action.addr());
    e.mem.set_u32(action.addr() + ACTION_ISLAND, this.addr());
}

// Typed from 00d07720
pub fn the_island_destructor_frees_its_three_arrays_in_order(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, ISLAND_VTABLE);
    for (data, size, capacity) in [(0x5c, 0x60, 0x64), (0x48, 0x4c, 0x50), (0x38, 0x3c, 0x40)] {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity_word = e.mem.u32(base + capacity);
        e.mem.set_u32(base + size, 0);
        if (capacity_word as i32) >= 0 {
            let block = e.mem.u32(base + data);
            e.vcall(
                allocator,
                0x10,
                &args![block, (capacity_word & 0x3fff_ffff).wrapping_mul(4)],
            );
        }
        e.mem.set_u32(base + data, 0);
        e.mem.set_u32(base + capacity, 0x8000_0000);
    }
    e.mem.set_u32(base, 0x0102_e388);
}

// Typed from 00d07830
pub fn hkp_simulation_island_hkp_simulation_island(
    e: &mut Engine,
    this: Ptr<HkpSimulationIsland>,
    world: Ptr,
) -> Ptr<HkpSimulationIsland> {
    use HkpSimulationIsland as I;
    let flags = e.get(this, I::flags);
    e.set(this, I::flags, flags & 0xcc);
    e.set(this, I::m_world, world);
    e.set(this, I::vtable, ISLAND_VTABLE);
    e.set(this, I::flags2, 5);
    e.set(this, I::m_referenceCount, 1);
    e.set(this, I::m_dirtyListIndex, 0xffff);
    e.set(this, I::m_threadId, 0xffff_fff1);
    e.set(this, I::m_markCount, 0x8000);
    e.set(this, I::m_timeSinceLastHighFrequencyCheck, 0.0);
    e.set(this, I::m_timeSinceLastLowFrequencyCheck, 0.0);
    e.set(this, I::m_actions, Ptr::NULL);
    e.set(this, I::m_actionsSize, 0);
    e.set(this, I::m_actionsCapacity, 0x8000_0000);
    let initial = x87_quiet(e.global::<f32>(TIME_OF_DEACTIVATION_INITIAL));
    e.set(this, I::m_timeOfDeactivation, initial);
    e.set(this, I::m_entitiesSize, 0);
    e.set(this, I::m_entities, Ptr::new(this.addr() + 0x54));
    e.set(this, I::m_entitiesCapacity, 0x8000_0001);
    e.set(this, I::m_sectorsSize, 0);
    e.set(this, I::m_sectorsCapacity, 0x8000_0001);
    e.set(this, I::m_sectors, Ptr::new(this.addr() + 0x68));
    e.set(this, I::m_bytesUsedInLastSector, 0x200);
    let flags = e.get(this, I::flags);
    e.set(this, I::flags, flags & 0x3f);
    e.set(this, I::m_maxSizeOfSchema, 0);
    e.set(this, I::m_sizeOfSchemas, 0);
    e.set(this, I::m_numSolverResults, 0);
    e.set(this, I::m_numSolverElemTemps, 0);
    let flags = e.get(this, I::flags);
    e.set(this, I::flags, flags & 0xf3);
    e.set(this, I::m_numConstraints, 0);
    this
}
