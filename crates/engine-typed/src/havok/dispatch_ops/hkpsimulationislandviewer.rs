use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VIEWER_VTABLE: u32 = 0x010d_1a28;
const VIEWER_VTABLE_AT_0X20: u32 = 0x010d_19f8;
const VIEWER_VTABLE_AT_0X28: u32 = 0x010d_19e8;
const VIEWER_VTABLE_AT_8: u32 = 0x010d_1a08;
const WORLD_LISTENER_VTABLE: u32 = 0x010c_cf7c;
fn free_display_box_array(e: &mut Engine, array: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let size = e.mem.i32(array + 4);
    let mut element = e.mem.u32(array);
    for _ in 0..size.max(0) {
        e.vcall(element, 0, &args![0u32]);
        element = element.wrapping_add(0x80);
    }
    e.mem.set_u32(array + 4, 0);
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 7]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
// Typed from 00d64ae0
pub fn destructor_detaches_listeners_and_frees_the_box_arrays(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VIEWER_VTABLE);
    e.mem.set_u32(base + 8, VIEWER_VTABLE_AT_8);
    e.mem.set_u32(base + 0x20, VIEWER_VTABLE_AT_0X20);
    e.mem.set_u32(base + 0x28, VIEWER_VTABLE_AT_0X28);
    if e.mem.u32(base + 0x24) != 0 {
        let mut index = 0u32;
        while e.mem.i32(e.mem.u32(base + 0x24) + 0x70) > index as i32 {
            let world = e.mem.u32(base + 0x24);
            let listener = e.mem.u32(e.mem.u32(world + 0x6c) + 4 * index);
            typed_call!(
                FAMILY,
                0x00c9_18e0,
                crate::havok::hkpworld_b::remove_world_post_simulation_listener(
                    e,
                    Ptr::new(listener),
                    base + 0x28
                )
            );
            index += 1;
        }
    }
    free_display_box_array(e, base + 0x3c);
    free_display_box_array(e, base + 0x30);
    e.mem.set_u32(base + 0x28, WORLD_LISTENER_VTABLE);
    typed_call!(
        FAMILY,
        0x00dd_cc60,
        crate::havok::dispatch_ops::hkpworldviewerbase::destructor_detaches_from_the_context(
            e, this
        )
    );
}
