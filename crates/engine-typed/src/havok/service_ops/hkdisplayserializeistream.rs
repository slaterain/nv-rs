use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn append_slot(e: &mut Engine, array: u32) -> u32 {
    let allocator = router_allocator(e);
    let size = e.mem.u32(array + 4);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    let wanted = (size as i32).wrapping_add(1);
    if capacity < wanted {
        let new_capacity = wanted.max(capacity.wrapping_add(capacity));
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity,
                0x10u32 as i32
            )
        );
    }
    let counted = e.mem.u32(array + 4).wrapping_add(1);
    e.mem.set_u32(array + 4, counted);
    size.wrapping_mul(16).wrapping_add(e.mem.u32(array))
}
fn read(e: &mut Engine, this: Ptr, buffer: u32, size: u32, count: u32) {
    typed_call!(
        FAMILY,
        0x00dd_8fe0,
        crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(
            e,
            this.cast(),
            buffer,
            size,
            count as i32
        )
    );
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00ddacd0
pub fn hk_display_serialize_i_stream_read_geometry(e: &mut Engine, this: Ptr, geometry: Ptr) {
    let block = geometry.addr();
    e.with_stack(8, |e, scratch| {
        let vertex_count = scratch.addr();
        let record_count = vertex_count + 4;
        e.mem.set_u32(vertex_count, this.addr());
        e.mem.set_u32(record_count, block);
        read(e, this, vertex_count, 4, 1);
        let vertices = e.mem.i32(vertex_count);
        if vertices > 0 {
            for _ in 0..vertices {
                let slot = append_slot(e, block);
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, this, Ptr::new(slot)));
            }
        }
        read(e, this, record_count, 4, 1);
        let records = e.mem.i32(record_count);
        if records > 0 {
            for _ in 0..records {
                let slot = append_slot(e, block + 0xc);
                typed_call!(FAMILY,0x00dd_ac00, crate::havok::dispatch_ops::hkdisplayserializeistream::the_word_reader_fills_three_words(e, this, Ptr::new(slot)));
            }
        }
    });
}
