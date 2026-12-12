use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn push_triangle(e: &mut Engine, array: u32, triangle: [u32; 4]) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                0x10u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let at = size.wrapping_shl(4).wrapping_add(e.mem.u32(array));
    for (lane, word) in triangle.iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *word,
        );
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn report_unsupported_index_buffer(e: &mut Engine) {
    e.with_stack(0xc + MESSAGE_SIZE, |e, stream| {
        let buffer = stream.addr() + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                stream,
                buffer,
                MESSAGE_SIZE
            )
        );
        typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                stream,
                Ptr::new(TEXT_UNSUPPORTED_INDEX_BUFFER)
            )
        );
        let handler: u32 = e.global(ERROR_HANDLER);
        e.vcall(
            handler,
            0xc,
            &args![
                1u32,
                ERROR_ID_INDEX_BUFFER,
                buffer,
                SOURCE_FILE_MESH_SECTION,
                0x8du32
            ],
        );
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                stream.cast()
            )
        );
    });
}
const ERROR_HANDLER: u32 = 0x0126_8360;
const ERROR_ID_INDEX_BUFFER: u32 = 0xabba_a883;
const MESSAGE_SIZE: u32 = 0x200;
const SOURCE_FILE_MESH_SECTION: u32 = 0x010e_ce84;
const TEXT_UNSUPPORTED_INDEX_BUFFER: u32 = 0x010e_cea0;
// Typed from 00e61480
pub fn hkx_mesh_section_collect_vertex_positions(e: &mut Engine, this: Ptr, out: Ptr) {
    let buffer = e.mem.u32(this.addr() + 8);
    if buffer == 0 {
        return;
    }
    let declaration = typed_call!(
        FAMILY,
        0x00e3_df60,
        crate::havok::dispatch_ops::hkxvertexbuffer::hkx_vertex_description_get_element_decl(
            e,
            Ptr::new(buffer + 0x5c),
            1u16,
            0u32 as i32
        )
    );
    let count = e.mem.i32(buffer + 0x44);
    if declaration == 0 || count <= 0 {
        return;
    }
    let mut vertex = typed_call!(
        FAMILY,
        0x00e3_dfb0,
        crate::havok::query_ops::hkxvertexbuffer::hkx_vertex_buffer_get_vertex_data_ptr(
            e,
            Ptr::new(buffer),
            Ptr::new(declaration)
        )
    );
    let stride = e.mem.u32(declaration + 8);
    let array = out.addr();
    let old_size = e.mem.i32(array + 4);
    let new_size = count.wrapping_add(old_size);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                0x10u32 as i32
            )
        );
    }
    e.mem.set_u32(array + 4, new_size as u32);
    let mut at = (old_size as u32).wrapping_shl(4);
    let mut left = count;
    while left > 0 {
        let data = e.mem.u32(array);
        for lane in 0..4 {
            let word = e.mem.u32(vertex + 4 * lane);
            e.mem
                .set_u32(data.wrapping_add(at).wrapping_add(4 * lane), word);
        }
        vertex = vertex.wrapping_add(stride);
        at = at.wrapping_add(0x10);
        left -= 1;
    }
}

// Typed from 00e61530
pub fn hkx_mesh_section_append_geometry(e: &mut Engine, this: Ptr, geometry: Ptr, extra: u32) {
    typed_call!(
        FAMILY,
        0x00e6_1480,
        crate::havok::agent_ops::hkxmeshsection::hkx_mesh_section_collect_vertex_positions(
            e, this, geometry
        )
    );
    let triangles = geometry.addr() + 0xc;
    let mut buffer_index = 0u32;
    while (buffer_index as i32) < e.mem.i32(this.addr() + 0x10) {
        let buffers = e.mem.u32(this.addr() + 0xc);
        let buffer = e.mem.u32(buffers.wrapping_add(4 * buffer_index));
        let count16 = e.mem.i32(buffer + 0x10);
        let total = e.mem.i32(buffer + 0x1c) | count16;
        let use16 = count16 > 0;
        let index_at = |e: &Engine, position: i32| -> u32 {
            if use16 {
                let data = e.mem.u32(buffer + 0xc);
                u32::from(
                    e.mem
                        .u16(data.wrapping_add((position as u32).wrapping_mul(2))),
                )
            } else {
                let data = e.mem.u32(buffer + 0x18);
                e.mem
                    .u32(data.wrapping_add((position as u32).wrapping_mul(4)))
            }
        };
        let mut position = 0i32;
        while position < total {
            let kind = e.mem.i8(buffer + 8);
            let triangle = match kind {
                1 => {
                    let triangle = [
                        index_at(e, position),
                        index_at(e, position + 1),
                        index_at(e, position + 2),
                    ];
                    position += 3;
                    triangle
                }
                2 => {
                    if position < 2 {
                        position += 1;
                        continue;
                    }
                    if position == 2 {
                        let triangle = [index_at(e, 0), index_at(e, 1), index_at(e, 2)];
                        position = 3;
                        triangle
                    } else {
                        let size = e.mem.u32(triangles + 4);
                        let last = size
                            .wrapping_shl(4)
                            .wrapping_add(e.mem.u32(triangles))
                            .wrapping_sub(0x10);
                        let third = e.mem.u32(last + 8);
                        let second = e.mem.u32(last + 4);
                        let new = index_at(e, position);
                        position += 1;
                        [third, second, new]
                    }
                }
                _ => {
                    report_unsupported_index_buffer(e);
                    break;
                }
            };
            push_triangle(e, triangles, [triangle[0], triangle[1], triangle[2], extra]);
        }
        buffer_index += 1;
    }
}
