use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn visit_islands(e: &mut Engine, listener: u32, world: u32, slot: u32) {
    for (list, count) in [(0x28u32, 0x2cu32), (0x34, 0x38)] {
        let mut index = 0u32;
        if e.mem.i32(world.wrapping_add(count)) > 0 {
            loop {
                let islands = e.mem.u32(world.wrapping_add(list));
                let island = e.mem.u32(islands.wrapping_add(index.wrapping_mul(4)));
                replay_entities(e, listener, island, slot);
                index = index.wrapping_add(1);
                if (index as i32) >= e.mem.i32(world.wrapping_add(count)) {
                    break;
                }
            }
        }
    }
    let island = e.mem.u32(world.wrapping_add(0x20));
    if island != 0 {
        replay_entities(e, listener, island, slot);
    }
}
fn replay_entities(e: &mut Engine, listener: u32, island: u32, slot: u32) {
    let array = island.wrapping_add(0x48);
    if e.mem.i32(array.wrapping_add(4)) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let data = e.mem.u32(array);
        let entity = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
        e.vcall(listener, slot, &args![entity]);
        index = index.wrapping_add(1);
        if (index as i32) >= e.mem.i32(array.wrapping_add(4)) {
            break;
        }
    }
}
// Typed from 00d66f30
pub fn removes_the_listeners_and_notifies_slot_8_for_every_entity(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
) {
    let at = this.addr();
    let world = world.addr();
    let first = if at != 0 { at.wrapping_add(0x28) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_17a0,
        crate::havok::hkpworld_a::null_entity_listener(e, Ptr::new(world), first)
    );
    let second = if at != 0 { at.wrapping_add(0x2c) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(e, Ptr::new(world), second)
    );
    visit_islands(e, at.wrapping_add(0x28), world, 8);
}

// Typed from 00d67020
pub fn adds_the_listeners_and_notifies_slot_4_and_skips_a_null_island(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
) {
    let at = this.addr();
    let world = world.addr();
    let first = if at != 0 { at.wrapping_add(0x28) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_3820,
        crate::havok::hkpworld_b::push_entity_listener(e, Ptr::new(world), first)
    );
    let second = if at != 0 { at.wrapping_add(0x2c) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(e, Ptr::new(world), second)
    );
    visit_islands(e, at.wrapping_add(0x28), world, 4);
}
