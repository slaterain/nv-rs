use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TAKE_DOWN_WORLD_RECORD: u32 = 0x00d6_5750;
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
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00d65f70
pub fn runs_for_each_world_on_this_minus_8(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let mut container = e.mem.u32(at.wrapping_add(0x1c));
    if container == 0 || e.mem.i32(container.wrapping_add(0x70)) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let worlds = e.mem.u32(container.wrapping_add(0x6c));
        let world = e.mem.u32(worlds.wrapping_add(index.wrapping_mul(4)));
        typed_call!(FAMILY,0x00d6_5970, crate::havok::utility_ops::hkpshapedisplayviewer::registration_registers_the_listeners_and_announces_the_bodies(e, Ptr::new(at.wrapping_sub(8)), Ptr::new(world)));
        container = e.mem.u32(at.wrapping_add(0x1c));
        index = index.wrapping_add(1);
        if (index as i32) >= e.mem.i32(container.wrapping_add(0x70)) {
            break;
        }
    }
}

// Typed from 00d65fb0
pub fn runs_on_this_minus_0x20(e: &mut Engine, this: Ptr, world: Ptr) {
    typed_call!(FAMILY,0x00d6_5970, crate::havok::utility_ops::hkpshapedisplayviewer::registration_registers_the_listeners_and_announces_the_bodies(e, Ptr::new(this.addr().wrapping_sub(0x20)), world));
}

// Typed from 00d65fc0
pub fn takes_a_record_down_through(e: &mut Engine, this: Ptr, index: i32) {
    remove_record(e, this, index, TAKE_DOWN_WORLD_RECORD);
}
