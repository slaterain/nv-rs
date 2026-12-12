use super::layouts::HkpSimulationIsland;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_ISLAND: u32 = 0xcc;
const ENTITY_STORAGE_INDEX: u32 = 0xa8;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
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
const LOCAL_ARRAY_CONSTRUCT: u32 = 0x00d2_7f70;
// Typed from 00d07180
pub fn merge_constraint_info_takes_the_larger_schema_and_adds_the_rest(
    e: &mut Engine,
    this: Ptr<HkpSimulationIsland>,
    other: Ptr<HkpSimulationIsland>,
) {
    let other_max = e.get(other, HkpSimulationIsland::m_maxSizeOfSchema);
    let own_max = e.get(this, HkpSimulationIsland::m_maxSizeOfSchema);
    e.set(
        this,
        HkpSimulationIsland::m_maxSizeOfSchema,
        if own_max > other_max {
            own_max
        } else {
            other_max
        },
    );
    for field in [
        HkpSimulationIsland::m_sizeOfSchemas,
        HkpSimulationIsland::m_numSolverResults,
        HkpSimulationIsland::m_numSolverElemTemps,
    ] {
        let sum = e.get(this, field).wrapping_add(e.get(other, field));
        e.set(this, field, sum);
    }
}

// Typed from 00d071b0
pub fn remove_entity_moves_the_last_one_into_its_slot(
    e: &mut Engine,
    this: Ptr<HkpSimulationIsland>,
    entity: Ptr,
) {
    let data = e.get(this, HkpSimulationIsland::m_entities).addr();
    let size = e.get(this, HkpSimulationIsland::m_entitiesSize);
    let last = e.mem.u32(
        data.wrapping_add((size as u32).wrapping_mul(4))
            .wrapping_sub(4),
    );
    let index = u32::from(e.mem.u16(entity.addr() + ENTITY_STORAGE_INDEX));
    e.mem.set_u32(data.wrapping_add(index * 4), last);
    let index = e.mem.u16(entity.addr() + ENTITY_STORAGE_INDEX);
    let data = e.get(this, HkpSimulationIsland::m_entities).addr();
    let moved = e.mem.u32(data.wrapping_add(u32::from(index) * 4));
    e.mem.set_u16(moved + ENTITY_STORAGE_INDEX, index);
    e.set(
        this,
        HkpSimulationIsland::m_entitiesSize,
        size.wrapping_sub(1),
    );
    e.mem.set_u32(entity.addr() + ENTITY_ISLAND, 0);
    e.mem.set_u16(entity.addr() + ENTITY_STORAGE_INDEX, 0xffff);
    let flags = e.get(this, HkpSimulationIsland::flags);
    e.set(this, HkpSimulationIsland::flags, (flags & 0xfd) | 0x01);
}

// Typed from 00d07210
pub fn hkp_simulation_island_calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpSimulationIsland>,
    collector: Ptr,
    _unused_2: u32,
) {
    let island = this.addr();
    let target = collector.addr();
    let capacity = e.mem.u32(island + 0x50);
    if (capacity as i32) >= 0 || e.mem.u8(target + 0x10) != 0 {
        let pointers = e.mem.u32(island + 0x48);
        let size = e
            .call(
                GET_ALLOCATED_SIZE,
                &args![pointers, (capacity & 0x3fff_ffff).wrapping_mul(4)],
            )
            .u32();
        let pointers = e.mem.u32(island + 0x48);
        let count = e.mem.u32(island + 0x4c).wrapping_mul(4);
        e.vcall(
            target,
            0x14,
            &args![3u32, 0x010c_cf18u32, pointers, count, size],
        );
    }
    let mut index: i32 = 0;
    if e.mem.i32(island + 0x4c) > 0 {
        loop {
            let entities = e.mem.u32(island + 0x48);
            let entity = e
                .mem
                .u32(entities.wrapping_add((index as u32).wrapping_mul(4)));
            e.vcall(target, 0xc, &args![0x010c_cf10u32, entity, 0u32]);
            e.vcall(target, 0x18, &args![0x010c_b200u32]);
            let flags = u32::from(e.mem.u16(entity + 0xb2));
            if flags & 0x8000 == 0 || e.mem.u8(target + 0x10) != 0 {
                let master_count = u32::from(e.mem.u16(entity + 0xb0)).wrapping_mul(0x30);
                let masters = e.mem.u32(entity + 0xac);
                let master_capacity = (flags & 0x3fff).wrapping_mul(0x30);
                e.vcall(
                    target,
                    0x14,
                    &args![3u32, 0x010c_cf04u32, masters, master_count, master_capacity],
                );
            }
            if e.mem.u16(entity + 0xb0) != 0 {
                let mut constraint_index: i32 = 0;
                let mut offset: u32 = 0;
                loop {
                    let masters = e.mem.u32(entity + 0xac);
                    let instance = e.mem.u32(masters.wrapping_add(offset));
                    if e.mem.u16(instance + 4) & 0x7fff != 0 {
                        e.vcall(target, 0xc, &args![0x010c_cef8u32, instance, 0u32]);
                    }
                    let masters = e.mem.u32(entity + 0xac);
                    let instance = e.mem.u32(masters.wrapping_add(offset));
                    let data = e.mem.u32(instance + 0xc);
                    if e.mem.u16(data + 4) & 0x7fff != 0 {
                        e.vcall(target, 0xc, &args![0x010c_cef0u32, data, 0u32]);
                    }
                    let total = i32::from(e.mem.u16(entity + 0xb0));
                    constraint_index += 1;
                    offset = offset.wrapping_add(0x30);
                    if constraint_index >= total {
                        break;
                    }
                }
            }
            e.vcall(target, 0x1c, &args![]);
            index += 1;
            if index >= e.mem.i32(island + 0x4c) {
                break;
            }
        }
    }
    let capacity = e.mem.u32(island + 0x40);
    if (capacity as i32) >= 0 || e.mem.u8(target + 0x10) != 0 {
        let actions = e.mem.u32(island + 0x38);
        let size = e
            .call(
                GET_ALLOCATED_SIZE,
                &args![actions, (capacity & 0x3fff_ffff).wrapping_mul(4)],
            )
            .u32();
        let actions = e.mem.u32(island + 0x38);
        let count = e.mem.u32(island + 0x3c).wrapping_mul(4);
        e.vcall(
            target,
            0x14,
            &args![3u32, 0x010c_cee4u32, actions, count, size],
        );
    }
    let mut index: i32 = 0;
    if e.mem.i32(island + 0x3c) > 0 {
        loop {
            let actions = e.mem.u32(island + 0x38);
            let action = e
                .mem
                .u32(actions.wrapping_add((index as u32).wrapping_mul(4)));
            e.vcall(target, 0xc, &args![0x010c_41dcu32, action, 0u32]);
            index += 1;
            if index >= e.mem.i32(island + 0x3c) {
                break;
            }
        }
    }
    let track = island + 0x58;
    typed_call!(FAMILY,0x00d9_7360, crate::havok::sdk::hkpagentmachineutil::hkp_agent_machine_util_calc_nn_statistics_contact_mgrs_only(e, track, collector.addr()));
    e.vcall(target, 0x18, &args![0x010c_ced8u32]);
    let world = e.mem.u32(island + 0x18);
    let dispatcher = e.mem.u32(world + 0x78);
    typed_call!(
        FAMILY,
        0x00d9_7130,
        crate::havok::sdk::hkpagentmachineutil::hkp_agent_machine_util_calc_nn_statistics(
            e,
            track,
            dispatcher,
            collector.addr()
        )
    );
    e.vcall(target, 0x1c, &args![]);
}

// Typed from 00d07420
pub fn hkp_simulation_island_internal_add_entity(
    e: &mut Engine,
    this: Ptr<HkpSimulationIsland>,
    entity: Ptr,
) {
    e.mem.set_u32(entity.addr() + ENTITY_ISLAND, this.addr());
    let index = u16::from_le_bytes(
        e.get(this, HkpSimulationIsland::m_entitiesSize)
            .to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    );
    e.mem.set_u16(entity.addr() + ENTITY_STORAGE_INDEX, index);
    array_push(e, this.addr() + 0x48, entity.addr());
}

// Typed from 00d077d0
pub fn a_temporary_entity_array_is_made_on_the_stack_allocator(
    e: &mut Engine,
    this: Ptr<HkpSimulationIsland>,
) -> u8 {
    let island = this.addr();
    let count = e.mem.u32(island + 0x4c);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    let advanced = (count.wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80).wrapping_add(top);
    e.mem.set_u32(router, advanced);
    let count = e.mem.u32(island + 0x4c);
    let answer = e.with_stack(0x10, |e, frame| {
        let state = frame.addr();
        let array = frame.addr() + 8;
        e.mem.set_u32(state, top);
        e.call(LOCAL_ARRAY_CONSTRUCT, &args![array, state, count]);
        typed_call!(
            FAMILY,
            0x00d0_74c0,
            crate::havok::sdk::hkpsimulationisland::pairs_entity_indexes_with_ids_in_the_first_pass(
                e,
                this.addr(),
                array
            )
        )
    });
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, top);
    u8::from(answer)
}
