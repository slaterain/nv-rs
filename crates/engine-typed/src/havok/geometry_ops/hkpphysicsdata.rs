use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CINFO_VTABLE: u32 = 0x0102_f0ec;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const WORLD_CONSTRUCT: u32 = 0x00c9_5a80;
fn allocate_object(e: &mut Engine, size: u32) -> u32 {
    let allocator = heap_allocator(e);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d4c0c0
pub fn hkp_physics_data_create_world(e: &mut Engine, this: Ptr, register_agents: u8) -> Ptr {
    let me = this.addr();
    let world = e.with_stack(0x110, |e, frame| {
        let frame = frame.addr();
        let default_info = frame + 0x20;
        typed_call!(FAMILY,0x00c9_0b80, crate::havok::sdk::support_90_constructor_writes_every_default_and_nothing_else::constructor_writes_every_default_and_nothing_else(e, Ptr::new(default_info)));
        let has_info = e.mem.u32(me + 8) != 0;
        let block = allocate_object(e, 0x350);
        let info = if has_info {
            e.mem.u32(me + 8)
        } else {
            default_info
        };
        let world = e
            .call(WORLD_CONSTRUCT, &args![block, info, 0x111d4u32])
            .u32();
        if register_agents != 0 {
            let dispatcher = e.mem.u32(world + 0x80);
            typed_call!(FAMILY,0x00cb_fd20, crate::havok::service_ops::hkpagentregisterutil::hkp_agent_register_util_register_all_agents(e, dispatcher));
        }
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(me + 0x10) {
            let system = e.mem.u32(e.mem.u32(me + 0xc) + index * 4);
            typed_call!(FAMILY,0x00c9_7f80, crate::havok::hkpworld_i::add_physics_system(e, Ptr::new(world), system));
            let system = e.mem.u32(e.mem.u32(me + 0xc) + index * 4);
            let saves = e.vcall(system, 0x10, &args![frame + 0x13]).u32();
            if e.mem.u8(saves) != 0 {
                let options = frame + 0x14;
                e.mem.set_u8(options, 0);
                e.mem.set_u8(options + 1, 0);
                e.mem.set_u32(options + 4, 0);
                e.mem.set_u8(options + 8, 1);
                e.mem.set_u8(options + 9, 1);
                e.mem.set_u8(options + 0xa, 0);
                let system = e.mem.u32(e.mem.u32(me + 0xc) + index * 4);
                typed_call!(FAMILY,0x00dc_e7b0, crate::havok::scene_ops::hkpsavecontactpointsutil::hkp_save_contact_points_util_load_contact_points(e, Ptr::new(options), Ptr::new(system), Ptr::new(world)));
            }
            index += 1;
        }
        let stored = e.mem.u32(me + 8);
        if stored != 0 && e.mem.u32(stored + 0x58) != 0 {
            typed_call!(FAMILY,0x00c9_6ff0, crate::havok::hkpworld_k::update_collision_filter_on_world(e, Ptr::new(world), 0u32 as i32, 1u32));
        }
        e.mem.set_u32(default_info, CINFO_VTABLE);
        let held = e.mem.u32(default_info + 0x6c);
        if held != 0 {
            e.call(REMOVE_REFERENCE, &args![held]);
        }
        let held = e.mem.u32(default_info + 0x5c);
        e.mem.set_u32(default_info + 0x6c, 0);
        if held != 0 {
            e.call(REMOVE_REFERENCE, &args![held]);
        }
        let held = e.mem.u32(default_info + 0x58);
        e.mem.set_u32(default_info + 0x5c, 0);
        if held != 0 {
            e.call(REMOVE_REFERENCE, &args![held]);
        }
        world
    });
    Ptr::new(world)
}
