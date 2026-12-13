use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE_28: u32 = 0x010c_b1d4;
const BASE_VTABLE_2C: u32 = 0x010c_cf7c;
const VIEWER_VTABLE: u32 = 0x010d_1854;
const VIEWER_VTABLE_20: u32 = 0x010d_1824;
const VIEWER_VTABLE_28: u32 = 0x010d_1814;
const VIEWER_VTABLE_2C: u32 = 0x010d_1804;
const VIEWER_VTABLE_8: u32 = 0x010d_1834;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const PROCESS_ID: u32 = 0x0126_8fcc;
const VEHICLES_NAME: u32 = 0x010d_17c4;
const VIEWER_CREATOR: u32 = 0x00d6_3d60;
// Typed from 00d63480
pub fn passes_the_listener_pointers_for_the_entity(e: &mut Engine, this: Ptr, entity: u32) {
    let t = this.addr();
    let present = t.wrapping_sub(0x20) != 0;
    let first = if present { t.wrapping_add(8) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_1700,
        crate::havok::hkpworld_a::null_action_listener(e, Ptr::new(entity), first)
    );
    let second = if present { t.wrapping_add(0xc) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(
            e,
            Ptr::new(entity),
            second
        )
    );
}

// Typed from 00d63c50
pub fn stores_the_vtables_and_clears_the_array(e: &mut Engine, this: Ptr, world: u32) -> Ptr {
    let t = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(
            e,
            Ptr::new(t),
            Ptr::new(world)
        )
    );
    e.mem.set_u32(t + 0x28, BASE_VTABLE_28);
    e.mem.set_u32(t + 0x2c, BASE_VTABLE_2C);
    e.mem.set_u32(t, VIEWER_VTABLE);
    e.mem.set_u32(t + 8, VIEWER_VTABLE_8);
    e.mem.set_u32(t + 0x20, VIEWER_VTABLE_20);
    e.mem.set_u32(t + 0x28, VIEWER_VTABLE_28);
    e.mem.set_u32(t + 0x2c, VIEWER_VTABLE_2C);
    e.mem.set_u32(t + 0x30, 0);
    e.mem.set_u32(t + 0x34, 0);
    e.mem.set_u32(t + 0x38, 0x8000_0000);
    this
}

// Typed from 00d63cb0
pub fn releases_the_entities_and_the_array(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, VIEWER_VTABLE);
    e.mem.set_u32(t + 8, VIEWER_VTABLE_8);
    e.mem.set_u32(t + 0x20, VIEWER_VTABLE_20);
    e.mem.set_u32(t + 0x28, VIEWER_VTABLE_28);
    e.mem.set_u32(t + 0x2c, VIEWER_VTABLE_2C);
    let world = e.mem.u32(t + 0x24);
    if world != 0 && e.mem.i32(world + 0x70) > 0 {
        let mut index = 0u32;
        loop {
            let world = e.mem.u32(t + 0x24);
            let entities = e.mem.u32(world + 0x6c);
            let entity = e.mem.u32(entities.wrapping_add(index.wrapping_mul(4)));
            typed_call!(FAMILY,0x00d6_3480, crate::havok::group_ops::hkpvehicleviewer::passes_the_listener_pointers_for_the_entity(e, Ptr::<()>::new(t + 0x20), entity));
            let world = e.mem.u32(t + 0x24);
            index += 1;
            if index as i32 >= e.mem.i32(world + 0x70) {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(t + 0x38);
    e.mem.set_u32(t + 0x34, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(t + 0x30);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(t + 0x30, 0);
    e.mem.set_u32(t + 0x38, 0x8000_0000);
    e.mem.set_u32(t + 0x2c, BASE_VTABLE_2C);
    e.mem.set_u32(t + 0x28, BASE_VTABLE_28);
    typed_call!(
        FAMILY,
        0x00dd_cc60,
        crate::havok::dispatch_ops::hkpworldviewerbase::destructor_detaches_from_the_context(
            e,
            Ptr::new(t)
        )
    );
}

// Typed from 00d63da0
pub fn hkp_vehicle_viewer_register_viewer(e: &mut Engine) {
    let factory: u32 = e.global(PROCESS_FACTORY);
    let process = typed_call!(
        FAMILY,
        0x00dd_9380,
        crate::havok::scene_ops::hkprocessfactory::hk_process_factory_register_process(
            e,
            Ptr::new(factory),
            VEHICLES_NAME,
            VIEWER_CREATOR
        )
    );
    e.set_global(PROCESS_ID, process);
}
