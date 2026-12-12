use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COPY_VERTEX: u32 = 0x0045_8620;
const CREATE_NORMALS: u32 = 0x00a6_69f0;
const EMPTY_STRING: u32 = 0x0109_b220;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERN_STRING: u32 = 0x00a5_b690;
const MATERIAL_MASK: u32 = 0x1f;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const SET_INTERNED_NAME: u32 = 0x00a5_b950;
const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4410;
fn allocation_size(count: u32, unit: u32) -> u32 {
    count.saturating_mul(unit)
}
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}
fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00c84fa0
pub fn bhk_shape_build_display_from_hk_geometry(
    e: &mut Engine,
    this: Ptr,
    first_argument: u32,
    geometry: Ptr,
    third_argument: u32,
    name: u32,
) {
    let scope = enter_scope(e);
    let geometry = geometry.addr();
    if geometry != 0 {
        let vertex_count = e.mem.u32(geometry + 4);
        let triangle_count = e.mem.u32(geometry + 0x10);
        if vertex_count != 0 && triangle_count != 0 {
            let vertices = e
                .call(
                    MEMORY_ALLOCATE,
                    &args![MEMORY_MANAGER, allocation_size(vertex_count, 12)],
                )
                .u32();
            let index_count = triangle_count.wrapping_mul(3);
            let triangles = e
                .call(
                    MEMORY_ALLOCATE,
                    &args![MEMORY_MANAGER, allocation_size(index_count, 2)],
                )
                .u32();
            for index in 0..vertex_count {
                let source = e.mem.u32(geometry).wrapping_add(index.wrapping_mul(16));
                let destination = vertices.wrapping_add(index.wrapping_mul(12));
                e.call(COPY_VERTEX, &args![destination, source]);
            }
            for index in 0..triangle_count {
                let record = e
                    .mem
                    .u32(geometry + 0xc)
                    .wrapping_add(index.wrapping_mul(16));
                let target = triangles.wrapping_add(index.wrapping_mul(6));
                for corner in 0..3 {
                    let value = e.mem.u32(record + 4 * corner);
                    e.mem.set_u16(
                        target + 2 * corner,
                        u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]),
                    );
                }
            }
            let block = e.call(HEAP_ALLOCATE, &args![0xc4u32]).u32();
            let shape = e
                .call(
                    TRI_SHAPE_CONSTRUCT,
                    &args![
                        block,
                        vertex_count,
                        vertices,
                        0u32,
                        0u32,
                        0u32,
                        0u32,
                        0u32,
                        triangle_count,
                        triangles
                    ],
                )
                .u32();
            if name != 0 {
                let interned = e.call(INTERN_STRING, &args![name]).u32();
                let handle = e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), interned);
                    e.call(SET_INTERNED_NAME, &args![shape, slot]);
                    e.mem.u32(slot.addr())
                });
                if handle != e.mem.u32(EMPTY_STRING) {
                    e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
                }
            }
            let geometry_data = e.mem.u32(shape + 0xb8);
            e.call(CREATE_NORMALS, &args![geometry_data, 1u32]);
            let material = e.mem.u32(this.addr() + 0x10) & MATERIAL_MASK;
            typed_call!(
                FAMILY,
                0x00c8_11f0,
                crate::havok::sdk::bhkutilfunctions::bhk_util_functions_prepare_debug_geom(
                    e,
                    shape,
                    first_argument,
                    material,
                    Ptr::new(third_argument)
                )
            );
        }
    }
    leave_scope(e, scope);
}
