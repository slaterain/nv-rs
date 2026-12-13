use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn free_words(e: &mut Engine, base: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 0x2c);
    e.mem.set_u32(base + 0x28, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(base + 0x24);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(2);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(base + 0x24, 0);
    e.mem.set_u32(base + 0x2c, 0x8000_0000);
}
// Typed from 00d267c0
pub fn sizes_the_array_to_the_cell_triangles(e: &mut Engine, this: Ptr, mode: u32) {
    let me = this.addr();
    if mode == 6 {
        free_words(e, me);
        return;
    }
    let shape = typed_call!(
        FAMILY,
        0x00d2_6450,
        crate::havok::height_field::height_field_of(e, this)
    )
    .addr();
    let depth = e.mem.u32(shape + 0x14);
    let width = e.mem.u32(shape + 0x10);
    let count = (depth.wrapping_add(depth).wrapping_sub(2) as i32)
        .wrapping_mul(width.wrapping_sub(1) as i32);
    let array = me + 0x24;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                count,
                2u32 as i32
            )
        );
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                2u32 as i32
            )
        );
    }
    e.mem.set_i32(array + 4, count);
}
