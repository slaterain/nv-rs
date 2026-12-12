use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BUILDER_DISPLAY_CONVEX: u32 = 0x0c;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
fn allocate(e: &mut Engine, size: u32) -> u32 {
    let allocator = memory_allocator(e);
    e.vcall(allocator, 4, &args![size]).u32()
}
fn push_back_pointer(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data + size * 4, value);
    e.mem.set_u32(array + 4, size + 1);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00de3090
pub fn forgetting_the_display_convex(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + BUILDER_DISPLAY_CONVEX, 0);
}

// Typed from 00de4340
pub fn display_convex_is_made_once(e: &mut Engine, this: Ptr, list: Ptr) -> u32 {
    let this = this.addr();
    if e.mem.u32(this + BUILDER_DISPLAY_CONVEX) == 0 {
        let geometry = allocate(e, 0x18);
        if geometry != 0 {
            for (offset, value) in [
                (0, 0),
                (4, 0),
                (8, EMPTY_CAPACITY),
                (0xc, 0),
                (0x10, 0),
                (0x14, EMPTY_CAPACITY),
            ] {
                e.mem.set_u32(geometry + offset, value);
            }
        }
        let block = allocate(e, 0x60);
        e.mem.set_u16(block + 4, 0x60);
        let display = typed_call!(
            FAMILY,
            0x00de_1d20,
            crate::havok::group_ops::hkdisplayconvex::hk_display_convex_constructor(
                e,
                Ptr::new(block),
                Ptr::new(geometry)
            )
        )
        .addr();
        e.mem.set_u32(this + BUILDER_DISPLAY_CONVEX, display);
        push_back_pointer(e, list.addr(), display);
    }
    e.mem.u32(this + BUILDER_DISPLAY_CONVEX)
}
