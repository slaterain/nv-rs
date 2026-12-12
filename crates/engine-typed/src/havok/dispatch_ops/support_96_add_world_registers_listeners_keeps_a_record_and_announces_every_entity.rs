use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn notify_each_entity(e: &mut Engine, listener: u32, entity_array: u32) {
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(entity_array + 4) {
        let data = e.mem.u32(entity_array);
        let entity = e.mem.u32(data + index * 4);
        e.vcall(listener, 4, &args![entity]);
        index = index.wrapping_add(1);
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const REMOVE_WORLD_GEOMETRIES: u32 = 0x00d6_8b20;
// Typed from 00d68e60
pub fn add_world_registers_listeners_keeps_a_record_and_announces_every_entity(
    e: &mut Engine,
    this: Ptr,
    world: u32,
) {
    let this = this.addr();
    let listener_first = if this == 0 {
        0
    } else {
        this.wrapping_add(0x28)
    };
    typed_call!(
        FAMILY,
        0x00c9_3820,
        crate::havok::hkpworld_b::push_entity_listener(e, Ptr::new(world), listener_first)
    );
    let listener_second = if this == 0 {
        0
    } else {
        this.wrapping_add(0x2c)
    };
    typed_call!(
        FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(
            e,
            Ptr::new(world),
            listener_second
        )
    );

    let allocator = router_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x10u32]).u32();
    let mut record = 0;
    if block != 0 {
        e.mem.set_u32(block + 4, 0);
        e.mem.set_u32(block + 8, 0);
        e.mem.set_u32(block + 0xc, 0x8000_0000);
        record = block;
    }
    // A null block faults here in the exe too.
    e.mem.set_u32(record, world);

    let array = this.wrapping_add(0x30);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(this.wrapping_add(0x38)) & 0x3fff_ffff;
    if e.mem.u32(this.wrapping_add(0x34)) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let count = e.mem.u32(this.wrapping_add(0x34));
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(count.wrapping_mul(4)), record);
    e.mem
        .set_u32(this.wrapping_add(0x34), count.wrapping_add(1));

    // The listener the entities are announced to is always `this + 0x28`.
    let listener = this.wrapping_add(0x28);
    for (islands, islands_count) in [(0x28u32, 0x2cu32), (0x34, 0x38)] {
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(world + islands_count) {
            let data = e.mem.u32(world + islands);
            let island = e.mem.u32(data + index * 4);
            notify_each_entity(e, listener, island + 0x48);
            index = index.wrapping_add(1);
        }
    }
    let fixed_island = e.mem.u32(world + 0x20);
    if fixed_island != 0 {
        notify_each_entity(e, listener, fixed_island + 0x48);
    }
}

// Typed from 00d69010
pub fn remove_world_frees_an_owned_array_and_moves_the_last_record_in(
    e: &mut Engine,
    this: Ptr,
    index: u32,
) {
    let this = this.addr();
    let listener_first = if this == 0 {
        0
    } else {
        this.wrapping_add(0x28)
    };
    let slot = index.wrapping_mul(4);
    let record = e.mem.u32(this + 0x30).wrapping_add(slot);
    let world = e.mem.u32(e.mem.u32(record));
    typed_call!(
        FAMILY,
        0x00c9_17a0,
        crate::havok::hkpworld_a::null_entity_listener(e, Ptr::new(world), listener_first)
    );
    let record = e.mem.u32(this + 0x30).wrapping_add(slot);
    let world = e.mem.u32(e.mem.u32(record));
    typed_call!(
        FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(
            e,
            Ptr::new(world),
            this.wrapping_add(0x2c)
        )
    );
    e.call(REMOVE_WORLD_GEOMETRIES, &args![this, index]);

    let record = e.mem.u32(e.mem.u32(this + 0x30).wrapping_add(slot));
    if record != 0 {
        let allocator = router_allocator(e);
        let flags = e.mem.u32(record + 0xc);
        e.mem.set_u32(record + 8, 0);
        if (flags as i32) >= 0 {
            let data = e.mem.u32(record + 4);
            let bytes = (flags & 0x3fff_ffff).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(record + 4, 0);
        e.mem.set_u32(record + 0xc, 0x8000_0000);
        let allocator = router_allocator(e);
        e.vcall(allocator, 8, &args![record, 0x10u32]);
    }
    let count = e.mem.u32(this + 0x34).wrapping_sub(1);
    e.mem.set_u32(this + 0x34, count);
    if count != index {
        let data = e.mem.u32(this + 0x30);
        let last = e.mem.u32(data.wrapping_add(count.wrapping_mul(4)));
        e.mem.set_u32(data.wrapping_add(slot), last);
    }
}
