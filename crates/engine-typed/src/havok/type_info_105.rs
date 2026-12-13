//! Havok type information, construction and cleanup. Numbered variants preserve
//! distinct registry entries where the class is unknown.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dfd1a0
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkp_list_shape_child_info_empty_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd1c0
pub fn hkp_list_shape_cleanup(e: &mut Engine, object: Ptr) {
    cleanup_slot(e, object.addr());
}

// Typed from 00dfd1e0
pub fn hkp_list_shape_finish_loaded_object(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00cf_56f0, &args![object.addr(), finishing]);
    }
}

// Typed from 00dfd200
pub fn read_vtable_from_112_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x70, |e, buffer| {
        e.call(0x00cf_56f0, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dfd220
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkp_convex_vertices_shape_four_vectors_empty_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd240
pub fn hkp_convex_vertices_shape_cleanup(e: &mut Engine, object: Ptr) {
    cleanup_slot(e, object.addr());
}

// Typed from 00dfd260
pub fn hkp_convex_vertices_shape_finish_loaded_object(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00d5_9830, &args![object.addr(), finishing]);
    }
}

// Typed from 00dfd280
pub fn read_vtable_from_112_byte_object_ov2(e: &mut Engine) -> u32 {
    e.with_stack(0x70, |e, buffer| {
        e.call(0x00d5_9830, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dfd2b0
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkp_compressed_mesh_shape_big_triangle_empty_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd2e0
pub fn hkp_compressed_mesh_shape_cleanup(e: &mut Engine, object: Ptr) {
    cleanup_slot(e, object.addr());
}

// Typed from 00dfd300
pub fn hkp_compressed_mesh_shape_finish_loaded_object(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00e3_dbd0, &args![object.addr(), finishing]);
    }
}

// Typed from 00dfd320
pub fn read_vtable_from_240_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0xf0, |e, buffer| {
        e.call(0x00e3_dbd0, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dfd340
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkp_compressed_mesh_shape_chunk_empty_cleanup(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00dfd350
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkp_compressed_mesh_shape_convex_piece_empty_cleanup(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00dfd360
pub fn hkp_compressed_mesh_shape_chunk_cleanup(e: &mut Engine, object: Ptr) {
    typed_call!(FAMILY, 0x00df_d380, release_4_arrays(e, object));
}

// Typed from 00dfd370
pub fn hkp_compressed_mesh_shape_convex_piece_cleanup(e: &mut Engine, object: Ptr) {
    typed_call!(FAMILY, 0x00df_d440, release_3_arrays(e, object));
}

// Typed from 00dfd380
/// No name in the engine map: releases four `hkArray`-shaped triples (data, size, capacity and
/// flags) of 2-byte elements, at `+0x34`, `+0x28`, `+0x1c` and `+0x10` of `this` (`ECX`), in that
/// order. Each one: the size is cleared, the data is returned through the allocator's slot
/// `0x10` with `capacity * 2` bytes unless the capacity word is negative, then data is cleared
/// and the capacity word becomes `0x80000000`. The class is unconfirmed.
pub fn release_4_arrays(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    release_array(e, base + 0x34, 2);
    release_array(e, base + 0x28, 2);
    release_array(e, base + 0x1c, 2);
    release_array(e, base + 0x10, 2);
}

// Typed from 00dfd440
/// No name in the engine map: releases three `hkArray`-shaped triples of `this` (`ECX`) the way
/// `00dfd380` does: at `+0x28` (2-byte elements), `+0x1c` (1-byte elements) and `+0x10` (2-byte
/// elements), in that order. The class is unconfirmed.
pub fn release_3_arrays(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    release_array(e, base + 0x28, 2);
    release_array(e, base + 0x1c, 1);
    release_array(e, base + 0x10, 2);
}

// Typed from 00dfd4d0
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkp_cd_body_empty_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd4f0
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkp_broad_phase_handle_empty_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd510
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkp_broad_phase_handle_empty_cleanup_ov2(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfd520
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkp_agent1n_sector_empty_cleanup(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfd530
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkp_agent1n_sector_empty_cleanup_ov2(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd550
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkx_vertex_description_element_decl_empty_cleanup(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd570
pub fn hkx_vertex_description_finish_loaded_object(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00e3_df50, &args![object.addr(), finishing]);
    }
}

// Typed from 00dfd5a0
pub fn hkx_vertex_description_release_arrays(e: &mut Engine, object: Ptr) {
    release_array(e, object.addr(), 12);
}

// Typed from 00dfd600
pub fn hkx_vertex_buffer_finish_loaded_object(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00e3_e380, &args![object.addr(), finishing]);
    }
}

// Typed from 00dfd620
pub fn hkx_vertex_buffer_cleanup(e: &mut Engine, object: Ptr) {
    cleanup_slot(e, object.addr());
}

// Typed from 00dfd630
pub fn read_vtable_from_112_byte_object_ov3(e: &mut Engine) -> u32 {
    e.with_stack(0x70, |e, buffer| {
        e.call(0x00e3_e380, &args![buffer, 0u32]);
        e.mem.u32(buffer.addr())
    })
}

// Typed from 00dfd660
/// Empty callback. Its original calling convention still determines the arguments.
pub fn hkx_vertex_buffer_vertex_data_empty_cleanup(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00dfd670
pub fn hkx_vertex_buffer_vertex_data_cleanup(e: &mut Engine, object: Ptr) {
    typed_call!(FAMILY, 0x00df_d680, release_5_arrays(e, object));
}

// Typed from 00dfd680
/// No name in the engine map: releases five `hkArray`-shaped triples of `this` (`ECX`) the way
/// `00dfd380` does, in this order: `+0x30` (1-byte elements), `+0x24` (2 bytes), `+0x18`
/// (4 bytes), `+0x0c` (4 bytes) and `+0` (16 bytes). The class is unconfirmed.
pub fn release_5_arrays(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    release_array(e, base + 0x30, 1);
    release_array(e, base + 0x24, 2);
    release_array(e, base + 0x18, 4);
    release_array(e, base + 0x0c, 4);
    release_array(e, base, 16);
}

// Typed from 00dfd770
pub fn hkx_node_annotation_data_finish_loaded_object(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00cb_0a70, &args![object.addr() + 4, finishing]);
    }
}

// Typed from 00dfd7a0
pub fn hkx_node_cleanup(e: &mut Engine, object: Ptr) {
    cleanup_slot(e, object.addr());
}

// Typed from 00dfd7c0
pub fn hkx_node_annotation_data_cleanup(e: &mut Engine, object: Ptr) {
    e.call(0x00cb_0c00, &args![object.addr().wrapping_add(4)]);
}

// Typed from 00dfd7d0
/// No name in the engine map: when `object` is not null, writes the vtable word `010e311c` and
/// runs `00cb0a70` (an `hkStringPtr` function, one stack word `extra`) on `object + 0x14` and
/// then on `object + 0x40`. The function takes two stack words and pops none (`RET`), and
/// returns nothing. The class is unconfirmed.
pub fn finish_using_constructor(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), 0x010e_311c);
        e.call(0x00cb_0a70, &args![object.addr() + 0x14, extra]);
        e.call(0x00cb_0a70, &args![object.addr() + 0x40, extra]);
    }
}

// Typed from 00dfd800
/// No name in the engine map (class unconfirmed): in a 0x5c-byte frame stores the vtable word 0x010e_311c at
/// +0xC, runs the constructor at `00cb0a70` (argument 0) on the members at frame+0x20, 0x4c in that
/// order and returns the vtable word. Nothing is destroyed.
pub fn read_vtable_from_92_byte_object(e: &mut Engine) -> u32 {
    e.with_stack(0x5c, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + 0xc, 0x010e_311c);
        e.call(0x00cb_0a70, &args![base + 0x20, 0u32]);
        e.call(0x00cb_0a70, &args![base + 0x4c, 0u32]);
        e.mem.u32(base + 0xc)
    })
}

/// Cleanup through the scalar deleting destructor, retaining the object storage.
pub(super) fn cleanup_slot(e: &mut Engine, object: u32) -> u32 {
    e.vcall(object, 0, &args![0u32]).u32()
}
/// Clear the array header after releasing its owned buffer.
pub(super) fn release_array(e: &mut Engine, array: u32, width: u32) {
    super::world::array_release(e, array, width, 0x10);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
