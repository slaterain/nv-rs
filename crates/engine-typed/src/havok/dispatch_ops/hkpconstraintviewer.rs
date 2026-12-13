use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE_FILTER: u32 = 0x010d_2194;
const VTABLE_LISTENER: u32 = 0x010d_2184;
const VTABLE_LISTENER_BASE: u32 = 0x010c_cf7c;
const VTABLE_PROCESS: u32 = 0x010d_21a4;
const VTABLE_VIEWER: u32 = 0x010d_21c4;
const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
// Typed from 00d698b0
pub fn construct_viewer(e: &mut Engine, this: Ptr, contexts: Ptr) -> Ptr {
    let at = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(e, this, contexts)
    );
    let listener = at + 0x28;
    e.mem.set_u32(at + 0x28, VTABLE_LISTENER_BASE);
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at + 8, VTABLE_PROCESS);
    e.mem.set_u32(at + 0x20, VTABLE_FILTER);
    e.mem.set_u32(listener, VTABLE_LISTENER);
    e.mem.set_u32(at + 0x2c, 0);
    e.mem.set_u32(at + 0x30, 0);
    e.mem.set_u32(at + 0x34, 0x8000_0000);
    let world = e.mem.u32(at + 0x24);
    if world != 0 && (e.mem.u32(world + 0x70) as i32) > 0 {
        let mut index = 0u32;
        loop {
            let world = e.mem.u32(at + 0x24);
            let worlds = e.mem.u32(world + 0x6c);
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
            let world = e.mem.u32(at + 0x24);
            index += 1;
            if (index as i32) >= (e.mem.u32(world + 0x70) as i32) {
                break;
            }
        }
    }
    this
}

// Typed from 00d69920
pub fn destruct_viewer(e: &mut Engine, this: Ptr) -> u32 {
    let at = this.addr();
    let listener = at + 0x28;
    let world = e.mem.u32(at + 0x24);
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at + 8, VTABLE_PROCESS);
    e.mem.set_u32(at + 0x20, VTABLE_FILTER);
    e.mem.set_u32(listener, VTABLE_LISTENER);
    if world != 0 && (e.mem.u32(world + 0x70) as i32) > 0 {
        let mut index = 0u32;
        loop {
            let world = e.mem.u32(at + 0x24);
            let worlds = e.mem.u32(world + 0x6c);
            let target = e.mem.u32(worlds.wrapping_add(index.wrapping_mul(4)));
            typed_call!(
                FAMILY,
                0x00c9_18e0,
                crate::havok::hkpworld_b::remove_world_post_simulation_listener(
                    e,
                    Ptr::new(target),
                    listener
                )
            );
            let world = e.mem.u32(at + 0x24);
            index += 1;
            if (index as i32) >= (e.mem.u32(world + 0x70) as i32) {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(at + 0x34);
    e.mem.set_u32(at + 0x30, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(at + 0x2c);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(at + 0x2c, 0);
    e.mem.set_u32(at + 0x34, 0x8000_0000);
    e.mem.set_u32(listener, VTABLE_LISTENER_BASE);
    e.call(WORLD_VIEWER_DESTRUCT, &args![this]).u32()
}

// Typed from 00d69a20
pub fn construct_one_geometry_drawer(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY,0x00de_4470, crate::havok::sdk::support_101_a_signalling_constant_is_stored_quiet::a_signalling_constant_is_stored_quiet(e, this));
    typed_call!(FAMILY,0x00de_4a80, crate::havok::sdk::support_101_the_default_constructor_zeroes_the_parameters::the_default_constructor_zeroes_the_parameters(e, Ptr::new(this.addr() + 0xd0)));
    this
}

// Typed from 00d69a40
pub fn construct_ragdoll_drawer(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    typed_call!(FAMILY,0x00de_4470, crate::havok::sdk::support_101_a_signalling_constant_is_stored_quiet::a_signalling_constant_is_stored_quiet(e, this));
    for offset in [0xd0, 0x160, 0x1f0] {
        typed_call!(FAMILY,0x00de_5450, crate::havok::sdk::support_101_the_default_constructor_zeroes_the_parameters_group_244::the_default_constructor_zeroes_the_parameters(e, Ptr::new(at + offset)));
    }
    typed_call!(
        FAMILY,
        0x00de_4ff0,
        crate::havok::vector_ops::hkdisplayplane::builds_the_header_and_zeroes_the_vectors(
            e,
            Ptr::new(at + 0x280)
        )
    );
    this
}

// Typed from 00d69a80
pub fn destruct_ragdoll_drawer(e: &mut Engine, this: Ptr) {
    for offset in [0x280, 0x1f0, 0x160, 0xd0] {
        typed_call!(
            FAMILY,
            0x00da_2560,
            crate::havok::dispatch_ops::hkdisplaygeometry::hk_display_geometry_destructor(
                e,
                Ptr::new(this.addr() + offset)
            )
        );
    }
}
