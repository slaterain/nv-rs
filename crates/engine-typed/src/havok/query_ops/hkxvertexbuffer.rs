use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn data_array_offset(kind: u16) -> Option<u32> {
    match kind {
        1 => Some(0x38),
        2 => Some(0x2c),
        3 => Some(0x20),
        4 | 5 => Some(0x14),
        6 | 7 => Some(0x8),
        _ => None,
    }
}
// Typed from 00e3dfb0
pub fn hkx_vertex_buffer_get_vertex_data_ptr(e: &mut Engine, this: Ptr, element: Ptr) -> u32 {
    match data_array_offset(e.mem.u16(element.addr() + 4)) {
        Some(array) => {
            let data = e.mem.u32(this.addr() + array);
            e.mem.u32(element.addr()).wrapping_add(data)
        }
        None => 0,
    }
}

// Typed from 00e3e020
pub fn get_vertex_data_ptr_selects_the_array_by_type(
    e: &mut Engine,
    this: Ptr,
    element: Ptr,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00e3_dfb0,
        crate::havok::query_ops::hkxvertexbuffer::hkx_vertex_buffer_get_vertex_data_ptr(
            e, this, element
        )
    )
}
