use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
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
fn push_word_with(e: &mut Engine, array: u32, value: u32, allocator_slot: u32) {
    make_room_with(e, array, 4, allocator_slot);
    let size = e.mem.u32(array.wrapping_add(4));
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
}
fn make_room_with(e: &mut Engine, array: u32, element_size: u32, allocator_slot: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array.wrapping_add(8)) & CAPACITY_MASK;
    if e.mem.u32(array.wrapping_add(4)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(allocator_slot));
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const TAKE_DOWN_WORLD_RECORD: u32 = 0x00d6_41f0;
fn remove_record(e: &mut Engine, this: Ptr, index: i32, take_down: u32) {
    let at = this.addr();
    let offset = (index as u32).wrapping_mul(4);
    let first = if at != 0 { at.wrapping_add(0x28) } else { 0 };
    let records = e.mem.u32(at.wrapping_add(0x30));
    let node = e.mem.u32(records.wrapping_add(offset));
    let world = e.mem.u32(node);
    typed_call!(
        FAMILY,
        0x00c9_17a0,
        crate::havok::hkpworld_a::null_entity_listener(e, Ptr::new(world), first)
    );
    let records = e.mem.u32(at.wrapping_add(0x30));
    let node = e.mem.u32(records.wrapping_add(offset));
    let world = e.mem.u32(node);
    typed_call!(
        FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(
            e,
            Ptr::new(world),
            at.wrapping_add(0x2c)
        )
    );
    e.call(take_down, &args![this, index]);
    let records = e.mem.u32(at.wrapping_add(0x30));
    let node = e.mem.u32(records.wrapping_add(offset));
    if node != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        let capacity = e.mem.u32(node.wrapping_add(0xc));
        e.mem.set_u32(node.wrapping_add(8), 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(node.wrapping_add(4));
            let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(node.wrapping_add(4), 0);
        e.mem.set_u32(node.wrapping_add(0xc), 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        e.vcall(allocator, 8, &args![node, 0x10u32]);
    }
    let count = e.mem.u32(at.wrapping_add(0x34)).wrapping_sub(1);
    e.mem.set_u32(at.wrapping_add(0x34), count);
    if count as i32 != index {
        let records = e.mem.u32(at.wrapping_add(0x30));
        let last = e.mem.u32(records.wrapping_add(count.wrapping_mul(4)));
        e.mem.set_u32(records.wrapping_add(offset), last);
    }
}
const ENTITY_LISTENER_BASE_VTABLE: u32 = 0x0102_f13c;
const POST_SIMULATION_LISTENER_BASE_VTABLE: u32 = 0x010c_cf7c;
const SWEPT_VTABLE_ENTITY_LISTENER: u32 = 0x010d_18cc;
const SWEPT_VTABLE_FILTER: u32 = 0x010d_18e8;
const SWEPT_VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010d_18bc;
const SWEPT_VTABLE_PROCESS: u32 = 0x010d_18f8;
const SWEPT_VTABLE_VIEWER: u32 = 0x010d_1918;
const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
const SWEPT_VIEWER_PROCESS_ID: u32 = 0x0126_8fd0;
const ISLAND_VTABLE_FILTER: u32 = 0x010d_19f8;
const ISLAND_VTABLE_LISTENER: u32 = 0x010d_19e8;
const ISLAND_VTABLE_PROCESS: u32 = 0x010d_1a08;
const ISLAND_VTABLE_VIEWER: u32 = 0x010d_1a28;
// Typed from 00d64650
pub fn keeps_a_record_and_replays_every_entity(e: &mut Engine, this: Ptr, world: Ptr) {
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
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let node = e.vcall(allocator, 4, &args![0x10u32]).u32();
    let mut record = 0;
    if node != 0 {
        e.mem.set_u32(node.wrapping_add(4), 0);
        e.mem.set_u32(node.wrapping_add(8), 0);
        e.mem.set_u32(node.wrapping_add(0xc), 0x8000_0000);
        record = node;
    }
    e.mem.set_u32(record, world);
    push_word_with(e, at.wrapping_add(0x30), record, 0x10);
    let listener = at.wrapping_add(0x28);
    let mut index = 0u32;
    if e.mem.i32(world.wrapping_add(0x2c)) > 0 {
        loop {
            let islands = e.mem.u32(world.wrapping_add(0x28));
            let island = e.mem.u32(islands.wrapping_add(index.wrapping_mul(4)));
            replay_entities(e, listener, island, 4);
            index = index.wrapping_add(1);
            if (index as i32) >= e.mem.i32(world.wrapping_add(0x2c)) {
                break;
            }
        }
    }
    let mut index = 0u32;
    if e.mem.i32(world.wrapping_add(0x38)) > 0 {
        loop {
            let islands = e.mem.u32(world.wrapping_add(0x34));
            let island = e.mem.u32(islands.wrapping_add(index.wrapping_mul(4)));
            replay_entities(e, listener, island, 4);
            index = index.wrapping_add(1);
            if (index as i32) >= e.mem.i32(world.wrapping_add(0x38)) {
                break;
            }
        }
    }
    let island = e.mem.u32(world.wrapping_add(0x20));
    replay_entities(e, listener, island, 4);
}

// Typed from 00d64800
pub fn takes_a_record_down_and_moves_the_last_into_the_hole(e: &mut Engine, this: Ptr, index: i32) {
    remove_record(e, this, index, TAKE_DOWN_WORLD_RECORD);
}

// Typed from 00d648c0
pub fn takes_every_record_down_from_the_last(e: &mut Engine, this: Ptr) -> u32 {
    let at = this.addr();
    let mut index = e.mem.u32(at.wrapping_add(0x34)).wrapping_sub(1);
    e.mem.set_u32(at, SWEPT_VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), SWEPT_VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(0x20), SWEPT_VTABLE_FILTER);
    e.mem
        .set_u32(at.wrapping_add(0x28), SWEPT_VTABLE_ENTITY_LISTENER);
    e.mem
        .set_u32(at.wrapping_add(0x2c), SWEPT_VTABLE_POST_SIMULATION_LISTENER);
    while (index as i32) >= 0 {
        typed_call!(FAMILY,0x00d6_4800, crate::havok::scene_ops::support_95_keeps_a_record_and_replays_every_entity::takes_a_record_down_and_moves_the_last_into_the_hole(e, this, index as i32));
        index = index.wrapping_sub(1);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let capacity = e.mem.u32(at.wrapping_add(0x38));
    e.mem.set_u32(at.wrapping_add(0x34), 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(at.wrapping_add(0x30));
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(at.wrapping_add(0x30), 0);
    e.mem.set_u32(at.wrapping_add(0x38), 0x8000_0000);
    e.mem
        .set_u32(at.wrapping_add(0x2c), POST_SIMULATION_LISTENER_BASE_VTABLE);
    e.mem
        .set_u32(at.wrapping_add(0x28), ENTITY_LISTENER_BASE_VTABLE);
    e.call(WORLD_VIEWER_DESTRUCT, &args![this]).u32()
}

// Typed from 00d64950
pub fn takes_down_the_record_of_a_known_world(e: &mut Engine, this: Ptr, world: Ptr) {
    let whole = Ptr::new(this.addr().wrapping_sub(0x20));
    let index = typed_call!(FAMILY,0x00d6_3ff0, crate::havok::scene_ops::hkpswepttransformdisplayviewer::find_record_returns_the_index_of_the_first_matching_key_or_minus_one(e, whole, world.addr()));
    if index >= 0 {
        typed_call!(FAMILY,0x00d6_4800, crate::havok::scene_ops::support_95_keeps_a_record_and_replays_every_entity::takes_a_record_down_and_moves_the_last_into_the_hole(e, whole, index));
    }
}

// Typed from 00d64970
pub fn answers_the_registered_process_id(e: &mut Engine) -> u32 {
    e.global(SWEPT_VIEWER_PROCESS_ID)
}

// Typed from 00d64a50
pub fn sets_up_the_island_viewer_and_registers_with_each_world(
    e: &mut Engine,
    this: Ptr,
    contexts: Ptr,
) -> Ptr {
    let at = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(e, this, contexts)
    );
    e.mem
        .set_u32(at.wrapping_add(0x28), POST_SIMULATION_LISTENER_BASE_VTABLE);
    e.mem.set_u32(at, ISLAND_VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), ISLAND_VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(0x20), ISLAND_VTABLE_FILTER);
    e.mem.set_u32(at.wrapping_add(0x28), ISLAND_VTABLE_LISTENER);
    e.mem.set_u8(at.wrapping_add(0x2c), 1);
    e.mem.set_u8(at.wrapping_add(0x2d), 1);
    e.mem.set_u32(at.wrapping_add(0x30), 0);
    e.mem.set_u32(at.wrapping_add(0x34), 0);
    e.mem.set_u32(at.wrapping_add(0x38), 0x8000_0000);
    e.mem.set_u32(at.wrapping_add(0x3c), 0);
    e.mem.set_u32(at.wrapping_add(0x40), 0);
    e.mem.set_u32(at.wrapping_add(0x44), 0x8000_0000);
    let world = e.mem.u32(at.wrapping_add(0x24));
    if world != 0 && e.mem.i32(world.wrapping_add(0x70)) > 0 {
        let listener = at.wrapping_add(0x28);
        let mut index = 0u32;
        loop {
            let world = e.mem.u32(at.wrapping_add(0x24));
            let worlds = e.mem.u32(world.wrapping_add(0x6c));
            let target = e.mem.u32(worlds.wrapping_add(index.wrapping_mul(4)));
            typed_call!(
                FAMILY,
                0x00c9_3920,
                crate::havok::hkpworld_b::add_world_post_simulation_listener(
                    e,
                    Ptr::new(target),
                    listener
                )
            );
            let world = e.mem.u32(at.wrapping_add(0x24));
            index = index.wrapping_add(1);
            if (index as i32) >= e.mem.i32(world.wrapping_add(0x70)) {
                break;
            }
        }
    }
    this
}
