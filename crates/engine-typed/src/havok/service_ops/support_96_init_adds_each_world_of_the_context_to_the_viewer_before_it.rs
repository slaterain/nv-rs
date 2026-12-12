use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const FIND_WORLD: u32 = 0x00d6_8a70;
// Typed from 00d68fc0
pub fn init_adds_each_world_of_the_context_to_the_viewer_before_it(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let context = e.mem.u32(this.wrapping_add(0x1c));
    if context == 0 || e.mem.i32(context + 0x70) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let context = e.mem.u32(this.wrapping_add(0x1c));
        let data = e.mem.u32(context + 0x6c);
        let world = e.mem.u32(data + index * 4);
        typed_call!(FAMILY,0x00d6_8e60, crate::havok::dispatch_ops::support_96_add_world_registers_listeners_keeps_a_record_and_announces_every_entity::add_world_registers_listeners_keeps_a_record_and_announces_every_entity(e, Ptr::<()>::new(this.wrapping_sub(8)), world));
        let context = e.mem.u32(this.wrapping_add(0x1c));
        index = index.wrapping_add(1);
        if (index as i32) >= e.mem.i32(context + 0x70) {
            break;
        }
    }
}

// Typed from 00d690d0
pub fn destructor_removes_the_records_last_first_and_hands_over_to_the_base(
    e: &mut Engine,
    this: Ptr,
) {
    let this = this.addr();
    let mut index = e.mem.u32(this + 0x34).wrapping_sub(1) as i32;
    e.mem.set_u32(this, 0x010d_20f8);
    e.mem.set_u32(this + 8, 0x010d_20d8);
    e.mem.set_u32(this + 0x20, 0x010d_20c8);
    e.mem.set_u32(this + 0x28, 0x010d_20ac);
    e.mem.set_u32(this + 0x2c, 0x010d_209c);
    while index >= 0 {
        typed_call!(FAMILY,0x00d6_9010, crate::havok::dispatch_ops::support_96_add_world_registers_listeners_keeps_a_record_and_announces_every_entity::remove_world_frees_an_owned_array_and_moves_the_last_record_in(e, Ptr::new(this), index as u32));
        index = index.wrapping_sub(1);
    }
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(this + 0x38);
    e.mem.set_u32(this + 0x34, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(this + 0x30);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(this + 0x30, 0);
    e.mem.set_u32(this + 0x38, 0x8000_0000);
    e.mem.set_u32(this + 0x2c, 0x010c_cf7c);
    e.mem.set_u32(this + 0x28, 0x0102_f13c);
    typed_call!(
        FAMILY,
        0x00dd_cc60,
        crate::havok::dispatch_ops::hkpworldviewerbase::destructor_detaches_from_the_context(
            e,
            Ptr::new(this)
        )
    );
}

// Typed from 00d69160
pub fn world_removed_thunk_removes_the_record_found_for_the_world(
    e: &mut Engine,
    this: Ptr,
    world: u32,
) {
    let viewer = this.addr().wrapping_sub(0x20);
    let index = e.call(FIND_WORLD, &args![viewer, world]).i32();
    if index >= 0 {
        typed_call!(FAMILY,0x00d6_9010, crate::havok::dispatch_ops::support_96_add_world_registers_listeners_keeps_a_record_and_announces_every_entity::remove_world_frees_an_owned_array_and_moves_the_last_record_in(e, Ptr::new(viewer), index as u32));
    }
}
