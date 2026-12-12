use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const WORLD: u32 = 0x08;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const ENTITY_A: u32 = 0x18;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const ENTITY_B: u32 = 0x1c;
fn array_push(e: &mut Engine, array: u32, word: u32) {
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
    e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), word);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
// Typed from 00cf4cc0
pub fn hkp_binary_action_entity_removed_callback(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let action = this.addr();
    let world = e.mem.u32(action + WORLD);
    if world != 0 {
        typed_call!(
            FAMILY,
            0x00c9_7510,
            crate::havok::hkpworld_i::remove_action_immediately(e, Ptr::new(world), action)
        );
    }
}

// Typed from 00cf4ce0
pub fn hkp_binary_action_set_entity_a(e: &mut Engine, this: Ptr, entity: u32) {
    let action = this.addr();
    e.call(ADD_REFERENCE, &args![entity]);
    let old = e.mem.u32(action + ENTITY_A);
    if old != 0 {
        let world = e.mem.u32(action + WORLD);
        if world != 0 {
            // 00cf4cff: `00c976a0` is stdcall (RET 8) and does not read ECX.
            typed_call!(
                FAMILY,
                0x00c9_76a0,
                crate::havok::hkpworld_f::move_action_to_island(e, action, old)
            );
        }
        let old = e.mem.u32(action + ENTITY_A);
        e.call(REMOVE_REFERENCE, &args![old]);
        e.mem.set_u32(action + ENTITY_A, 0);
    }
    let world = e.mem.u32(action + WORLD);
    e.mem.set_u32(action + ENTITY_A, entity);
    if world != 0 {
        typed_call!(
            FAMILY,
            0x00c9_2bd0,
            crate::havok::hkpworld_e::add_entity_action(e, Ptr::new(world), action, entity)
        );
    }
}

// Typed from 00cf4d30
pub fn hkp_binary_action_set_entity_b(e: &mut Engine, this: Ptr, entity: u32) {
    let action = this.addr();
    e.call(ADD_REFERENCE, &args![entity]);
    let old = e.mem.u32(action + ENTITY_B);
    if old != 0 {
        let world = e.mem.u32(action + WORLD);
        if world != 0 {
            // 00cf4d4f: `00c976a0` is stdcall (RET 8) and does not read ECX.
            typed_call!(
                FAMILY,
                0x00c9_76a0,
                crate::havok::hkpworld_f::move_action_to_island(e, action, old)
            );
        }
        let old = e.mem.u32(action + ENTITY_B);
        e.call(REMOVE_REFERENCE, &args![old]);
        e.mem.set_u32(action + ENTITY_B, 0);
    }
    let world = e.mem.u32(action + WORLD);
    e.mem.set_u32(action + ENTITY_B, entity);
    if world != 0 {
        typed_call!(
            FAMILY,
            0x00c9_2bd0,
            crate::havok::hkpworld_e::add_entity_action(e, Ptr::new(world), action, entity)
        );
    }
}

// Typed from 00cf4e30
pub fn hkp_binary_action_get_entities(e: &mut Engine, this: Ptr, entities: Ptr) {
    let action = this.addr();
    let entity_a = e.mem.u32(action + ENTITY_A);
    array_push(e, entities.addr(), entity_a);
    let entity_b = e.mem.u32(action + ENTITY_B);
    array_push(e, entities.addr(), entity_b);
}
