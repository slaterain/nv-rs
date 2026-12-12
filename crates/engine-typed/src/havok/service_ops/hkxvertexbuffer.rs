use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VERTEX_BUFFER_VTABLE: u32 = 0x010e_ba94;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const DATA_ARRAYS: [(u32, u32, u32, u32); 5] = [
    (0x38, 0x58, 0, 1),
    (0x2c, 0x54, 1, 2),
    (0x20, 0x50, 2, 4),
    (0x14, 0x4c, 2, 4),
    (0x08, 0x48, 4, 0x10),
];
const DESCRIPTION_EQUALS: u32 = 0x00e3_dee0;
fn data_stride_step(kind: u16) -> Option<(u32, u32)> {
    match kind {
        1 => Some((0x58, 4)),
        2 => Some((0x54, 4)),
        3 => Some((0x50, 4)),
        4 => Some((0x4c, 4)),
        5 => Some((0x4c, 8)),
        6 | 7 => Some((0x48, 0x10)),
        _ => None,
    }
}
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e3e380
pub fn constructor_writes_the_vtable_word(e: &mut Engine, this: Ptr, argument: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VERTEX_BUFFER_VTABLE);
    typed_call!(
        FAMILY,
        0x00e3_df50,
        crate::havok::dispatch_ops::hkxvertexbuffer::constructor_writes_the_vtable_word(
            e,
            Ptr::<()>::new(this.addr() + 0x5c),
            argument
        )
    )
    .cast::<()>();
    this
}

// Typed from 00e3e3a0
pub fn hkx_vertex_buffer_set_num_vertices(e: &mut Engine, this: Ptr, count: i32, description: Ptr) {
    let base = this.addr();
    let wanted = description.addr();
    if count == e.mem.i32(base + 0x44)
        && e.call(DESCRIPTION_EQUALS, &args![wanted, base + 0x5c])
            .bool()
    {
        return;
    }
    let own = base + 0x5c;
    e.mem.set_u32(own + 4, 0);
    typed_call!(
        FAMILY,
        0x00e3_e220,
        crate::havok::dispatch_ops::hkxvertexbuffer::clear_zeroes_the_sizes_counts_and_strides(
            e,
            Ptr::<()>::new(base + 8)
        )
    );
    if e.mem.i32(wanted + 4) > 0 {
        let mut offset = 0u32;
        let mut index = 0;
        loop {
            let source = e.mem.u32(wanted).wrapping_add(offset);
            let allocator = memory_allocator(e);
            let size = e.mem.u32(own + 4);
            if size == e.mem.u32(own + 8) & CAPACITY_MASK {
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(own),
                        0xcu32 as i32
                    )
                );
            }
            let size = e.mem.u32(own + 4);
            let slot = e.mem.u32(own).wrapping_add(size.wrapping_mul(0xc));
            if slot != 0 {
                e.mem.set_u32(slot, 0);
                e.mem.set_u16(slot + 4, 0);
                e.mem.set_u16(slot + 6, 0);
                e.mem.set_u32(slot + 8, 0);
            }
            let size = e.mem.u32(own + 4);
            let slot = e.mem.u32(own).wrapping_add(size.wrapping_mul(0xc));
            e.mem.set_u32(own + 4, size.wrapping_add(1));
            let kind = e.mem.u16(source + 4);
            e.mem.set_u16(slot + 4, kind);
            let usage = e.mem.u16(source + 6);
            e.mem.set_u16(slot + 6, usage);
            if let Some((array, step)) = data_stride_step(kind) {
                let running = e.mem.u32(base + array);
                e.mem.set_u32(slot, running);
                e.mem.set_u32(base + array, running.wrapping_add(step));
            }
            offset = offset.wrapping_add(0xc);
            index += 1;
            if index >= e.mem.i32(wanted + 4) {
                break;
            }
        }
    }
    if e.mem.i32(base + 0x60) > 0 {
        let mut offset = 0u32;
        let mut index = 0;
        loop {
            let element = e.mem.u32(own).wrapping_add(offset);
            if let Some((array, _)) = data_stride_step(e.mem.u16(element + 4)) {
                let stride = e.mem.u32(base + array);
                e.mem.set_u32(element + 8, stride);
            }
            index += 1;
            offset = offset.wrapping_add(0xc);
            if index >= e.mem.i32(base + 0x60) {
                break;
            }
        }
    }
    e.mem.set_i32(base + 0x44, count);
    for (array, stride, shift, element_size) in DATA_ARRAYS {
        let needed = ((e.mem.u32(base + stride).wrapping_mul(count as u32)) >> shift) as i32;
        let allocator = memory_allocator(e);
        let capacity = (e.mem.u32(base + array + 8) & CAPACITY_MASK) as i32;
        if capacity < needed {
            let mut request = capacity.wrapping_add(capacity);
            if needed >= request {
                request = needed;
            }
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(base + array),
                    request,
                    element_size as i32
                )
            );
        }
        e.mem.set_i32(base + array + 4, needed);
    }
}
