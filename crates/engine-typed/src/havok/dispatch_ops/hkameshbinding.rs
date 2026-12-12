use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const MESH_BINDING_VTABLE: u32 = 0x010e_b770;
const NOT_OWNED: u32 = 0x8000_0000;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SLOT_FREE_ARRAY: u32 = 0x10;
const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e34820
pub fn hka_mesh_binding_destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, MESH_BINDING_VTABLE);
    let allocator = router_allocator(e);
    let flags = e.mem.u32(t + 0x28);
    e.mem.set_u32(t + 0x24, 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(t + 0x20);
        e.vcall(
            allocator,
            SLOT_FREE_ARRAY,
            &args![data, (flags & CAPACITY_MASK) << 6],
        );
    }
    e.mem.set_u32(t + 0x20, 0);
    e.mem.set_u32(t + 0x28, NOT_OWNED);
    let outer_allocator = router_allocator(e);
    let count = e.mem.u32(t + 0x18) as i32;
    let items = e.mem.u32(t + 0x14);
    if count > 0 {
        let mut item = items.wrapping_add(8);
        for _ in 0..count {
            let allocator = router_allocator(e);
            let flags = e.mem.u32(item);
            e.mem.set_u32(item.wrapping_sub(4), 0);
            if (flags as i32) >= 0 {
                let data = e.mem.u32(item.wrapping_sub(8));
                e.vcall(
                    allocator,
                    SLOT_FREE_ARRAY,
                    &args![data, (flags & CAPACITY_MASK).wrapping_mul(2)],
                );
            }
            e.mem.set_u32(item.wrapping_sub(8), 0);
            e.mem.set_u32(item, NOT_OWNED);
            item = item.wrapping_add(12);
        }
    }
    let flags = e.mem.u32(t + 0x1c);
    e.mem.set_u32(t + 0x18, 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(t + 0x14);
        e.vcall(
            outer_allocator,
            SLOT_FREE_ARRAY,
            &args![data, (flags & CAPACITY_MASK).wrapping_mul(12)],
        );
    }
    e.mem.set_u32(t + 0x14, 0);
    e.mem.set_u32(t + 0x1c, NOT_OWNED);
    let object = e.mem.u32(t + 0x10);
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(t + 0x10, 0);
    e.call(STRING_PTR_DESTRUCTOR, &args![t + 0xc]);
    let object = e.mem.u32(t + 8);
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t, BASE_VTABLE);
}
