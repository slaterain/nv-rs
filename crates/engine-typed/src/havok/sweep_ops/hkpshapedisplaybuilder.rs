use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocate_object(e: &mut Engine, size: u32) -> u32 {
    let allocator = router_allocator(e);
    let object = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        object + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    object
}
fn push_back(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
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
    e.mem.set_u32(data + 4 * size, value);
    e.mem.set_u32(array + 4, size + 1);
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
// Typed from 00ddfbb0
pub fn forgetting_the_raw_geometry_clears_the_word(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + 0x10, 0);
}

// Typed from 00ddfc30
pub fn hkp_shape_display_builder_get_current_raw_geometry(
    e: &mut Engine,
    this: Ptr,
    array: Ptr,
) -> u32 {
    let this = this.addr();
    let array = array.addr();
    if e.mem.u32(this + 0x10) == 0 {
        let allocator = router_allocator(e);
        let allocated = e.vcall(allocator, 4, &args![0x18u32]).u32();
        let mut record = 0;
        if allocated != 0 {
            e.mem.set_u32(allocated, 0);
            e.mem.set_u32(allocated + 4, 0);
            e.mem.set_u32(allocated + 8, 0x8000_0000);
            e.mem.set_u32(allocated + 0xc, 0);
            e.mem.set_u32(allocated + 0x10, 0);
            e.mem.set_u32(allocated + 0x14, 0x8000_0000);
            record = allocated;
        }
        let convex = allocate_object(e, 0x60);
        let made = typed_call!(
            FAMILY,
            0x00de_1d20,
            crate::havok::group_ops::hkdisplayconvex::hk_display_convex_constructor(
                e,
                Ptr::new(convex),
                Ptr::new(record)
            )
        )
        .addr();
        e.mem.set_u32(this + 0x10, made);
        let stored = e.mem.u32(this + 0x10);
        push_back(e, array, stored);
    }
    e.mem.u32(this + 0x10)
}

// Typed from 00de0f90
pub fn hkp_shape_display_builder_build_display_geometries(
    e: &mut Engine,
    this: Ptr,
    shape: Ptr,
    array: Ptr,
) {
    e.with_stack(0x40, |e, matrix| {
        let m = matrix.addr();
        for row in 0..4 {
            store_bits(e, m + 0x10 * row, [0; 4]);
        }
        e.mem.set_u32(m, 1.0f32.to_bits());
        e.mem.set_u32(m + 0x14, 1.0f32.to_bits());
        e.mem.set_u32(m + 0x28, 1.0f32.to_bits());
        typed_call!(FAMILY,0x00dd_fbb0, crate::havok::sweep_ops::hkpshapedisplaybuilder::forgetting_the_raw_geometry_clears_the_word(e, this));
        e.mem.set_u32(array.addr() + 4, 0);
        e.call(0x00dd_fd10, &args![this, shape, matrix, array]);
    });
}
