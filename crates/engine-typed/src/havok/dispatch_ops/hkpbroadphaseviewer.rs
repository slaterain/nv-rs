use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DISPLAY_AABB_SIZE: u32 = 0x80;
const VTABLE_CONTEXT_OWNER: u32 = 0x010d_2384;
const VTABLE_LISTENER: u32 = 0x010d_2374;
const VTABLE_LISTENER_DESTROYED: u32 = 0x010c_cf7c;
const VTABLE_PROCESS: u32 = 0x010d_2394;
const VTABLE_VIEWER: u32 = 0x010d_23b4;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d6ac40
pub fn the_destructor_unregisters_destroys_and_frees(e: &mut Engine, this: Ptr) {
    let viewer = this.addr();
    let listener = viewer + 0x28;
    e.mem.set_u32(viewer, VTABLE_VIEWER);
    e.mem.set_u32(viewer + 8, VTABLE_PROCESS);
    e.mem.set_u32(viewer + 0x20, VTABLE_CONTEXT_OWNER);
    e.mem.set_u32(listener, VTABLE_LISTENER);
    let world = e.mem.u32(viewer + 0x24);
    if world != 0 && (e.mem.u32(world + 0x70) as i32) > 0 {
        let mut index = 0u32;
        loop {
            let world = e.mem.u32(viewer + 0x24);
            let list = e.mem.u32(world + 0x6c);
            let entry = e.mem.u32(list.wrapping_add(index.wrapping_mul(4)));
            typed_call!(
                FAMILY,
                0x00c9_18e0,
                crate::havok::hkpworld_b::remove_world_post_simulation_listener(
                    e,
                    Ptr::new(entry),
                    listener
                )
            );
            let world = e.mem.u32(viewer + 0x24);
            index += 1;
            if (index as i32) >= (e.mem.u32(world + 0x70) as i32) {
                break;
            }
        }
    }
    let freeing = allocator(e);
    let size = e.mem.u32(viewer + 0x30) as i32;
    let mut display = e.mem.u32(viewer + 0x2c);
    if size > 0 {
        for _ in 0..size {
            e.vcall(display, 0, &args![0u32]);
            display = display.wrapping_add(DISPLAY_AABB_SIZE);
        }
    }
    let flags = e.mem.u32(viewer + 0x34);
    e.mem.set_u32(viewer + 0x30, 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(viewer + 0x2c);
        e.vcall(freeing, 0x10, &args![data, (flags & 0x3fff_ffff) << 7]);
    }
    e.mem.set_u32(viewer + 0x2c, 0);
    e.mem.set_u32(viewer + 0x34, 0x8000_0000);
    e.mem.set_u32(listener, VTABLE_LISTENER_DESTROYED);
    typed_call!(
        FAMILY,
        0x00dd_cc60,
        crate::havok::dispatch_ops::hkpworldviewerbase::destructor_detaches_from_the_context(
            e, this
        )
    );
}
