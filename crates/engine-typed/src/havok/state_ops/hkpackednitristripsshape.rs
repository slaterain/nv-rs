use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const DATA_BASE_CONSTRUCT: u32 = 0x00a5_d3a0;
const DATA_VTABLE: u32 = 0x010c_740c;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const AABB_TRANSFORM: u32 = 0x20;
const SCALE: u32 = 0x90;
const WORLD_AABB: u32 = 0x60;
fn reset_world_box(e: &mut Engine, shape: u32) {
    let min_fill = e.mem.f32(EMPTY_MIN_FILL);
    let max_fill = e.mem.f32(EMPTY_MAX_FILL);
    let w_fill = e.mem.f32(EMPTY_W_FILL);
    store_vec(
        e,
        shape + WORLD_AABB,
        [min_fill, min_fill, min_fill, w_fill],
    );
    store_vec(
        e,
        shape + WORLD_AABB + 0x10,
        [max_fill, max_fill, max_fill, w_fill],
    );
}
const EMPTY_MAX_FILL: u32 = 0x0104_e148;
const EMPTY_MIN_FILL: u32 = 0x0104_da48;
const EMPTY_W_FILL: u32 = 0x0101_1d78;

fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

const CONTAINER_VTABLE: u32 = 0x010c_753c;
const SHAPE_COLLECTION_CONSTRUCT: u32 = 0x00d2_1410;
const SHAPE_VTABLE: u32 = 0x010c_755c;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const WRITER_FUNCTION: u32 = 0xc;
const WRITER_OBJECT: u32 = 0x250;
const WRITE_TRIANGLE_FORMAT: u32 = 0x011b_1734;
const WRITE_VERTEX_FORMAT: u32 = 0x011b_1730;
fn transfer_with_format(
    e: &mut Engine,
    object: u32,
    function_offset: u32,
    buffer: u32,
    size: u32,
    format: u32,
    flag: u32,
) {
    let function = e.mem.u32(object + function_offset);
    let moved = e
        .call(function, &args![object, buffer, size, format, flag])
        .u32();
    let position = e.mem.u32(object + 4);
    e.mem.set_u32(object + 4, position.wrapping_add(moved));
}
fn stream_transfer(
    e: &mut Engine,
    object: u32,
    function_offset: u32,
    buffer: u32,
    size: u32,
    length: Option<u32>,
    flag: u32,
) {
    let function = e.mem.u32(object + function_offset);
    let moved = match length {
        Some(initial) => e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), initial);
            e.call(function, &args![object, buffer, size, cell, flag])
                .u32()
        }),
        None => e
            .call(function, &args![object, buffer, size, 0u32, flag])
            .u32(),
    };
    let position = e.mem.u32(object + 4);
    e.mem.set_u32(object + 4, position.wrapping_add(moved));
}
const READER_FUNCTION: u32 = 8;
const READER_OBJECT: u32 = 0x24c;
const READ_TRIANGLE_FORMAT: u32 = 0x011b_1754;
const READ_VERTEX_FORMAT: u32 = 0x011b_1750;
fn product_or_max(a: u32, b: u32) -> u32 {
    let wide = u64::from(a) * u64::from(b);
    if wide >> 32 != 0 {
        u32::MAX
    } else {
        u32::from_le_bytes(wide.to_le_bytes()[..4].try_into().unwrap())
    }
}
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
// Typed from 00ca34c0
pub fn the_factory_builds_a_cleared_data_object(e: &mut Engine) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![0x30u32]).u32();
    if block == 0 {
        return 0;
    }
    e.call(DATA_BASE_CONSTRUCT, &args![block]);
    e.mem.set_u16(block + 0x10, 0);
    e.mem.set_u32(block, DATA_VTABLE);
    for offset in [0x8, 0xc, 0x14, 0x18, 0x20, 0x24] {
        e.mem.set_u32(block + offset, 0);
    }
    block
}

// Typed from 00ca36a0
pub fn the_transform_setter_copies_the_transform_and_grows_the_box_over_the_vertices(
    e: &mut Engine,
    this: u32,
    transform: u32,
) {
    for block in 0..4 {
        let lanes = load_vec(e, transform + 0x10 * block);
        store_vec(e, this + AABB_TRANSFORM + 0x10 * block, lanes);
    }
    let first_scale = x87_quiet_bits(e.mem.u32(this + SCALE));
    e.mem.set_u32(this + 0x80, first_scale);
    reset_world_box(e, this);
    let data = e.mem.u32(this + 0x84);
    if e.mem.u32(data + 0xc) == 0 {
        return;
    }
    e.with_stack(0x20, |e, scratch| {
        let vertex = scratch.addr();
        let moved = vertex + 0x10;
        let mut offset = 0u32;
        let mut done = 0u32;
        loop {
            let data = e.mem.u32(this + 0x84);
            let source = e.mem.u32(data + 0x18).wrapping_add(offset);
            let scale = load_vec(e, this + SCALE);
            let raw: Vec4 = [
                x87_quiet(e.mem.f32(source)),
                x87_quiet(e.mem.f32(source + 4)),
                x87_quiet(e.mem.f32(source + 8)),
                0.0,
            ];
            store_vec(e, vertex, zip_with(scale, raw, |s, v| s * v));
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(moved),
                    Ptr::new(transform),
                    Ptr::new(vertex)
                )
            );
            let corner = load_vec(e, moved);
            offset = offset.wrapping_add(0xc);
            let low = zip_with(load_vec(e, this + WORLD_AABB), corner, minps);
            store_vec(e, this + WORLD_AABB, low);
            let high = zip_with(load_vec(e, this + WORLD_AABB + 0x10), corner, maxps);
            store_vec(e, this + WORLD_AABB + 0x10, high);
            done += 1;
            let data = e.mem.u32(this + 0x84);
            if done >= e.mem.u32(data + 0xc) {
                break;
            }
        }
    });
}

// Typed from 00ca39f0
pub fn hk_packed_ni_tri_strips_shape_hk_packed_ni_tri_strips_shape(
    e: &mut Engine,
    this: u32,
    info: u32,
) -> u32 {
    e.call(SHAPE_COLLECTION_CONSTRUCT, &args![this, 0x1fu32, 3u32]);
    e.mem.set_u32(this, SHAPE_VTABLE);
    e.mem.set_u32(this + 0x10, CONTAINER_VTABLE);
    e.mem.set_u32(this + 0x84, 0);
    let data = e.mem.u32(info + 4);
    if data != 0 {
        e.mem.set_u32(this + 0x84, data);
        e.call(INTERLOCKED_INCREMENT, &args![data + 4]);
    }
    let radius = x87_quiet_bits(e.mem.u32(info + 8));
    e.mem.set_u32(this + 0xa0, radius);
    let scale = load_vec(e, info + 0x10);
    store_vec(e, this + SCALE, scale);
    reset_world_box(e, this);
    e.mem.set_u8(this + 0x14, 1);
    this
}

// Typed from 00ca3b00
pub fn the_thunk_moves_this_back_to_the_shape(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ca_40f0,
        crate::havok::lifetime::hkpackednitristripsshape_deleting_destructor(
            e,
            Ptr::new(this.wrapping_sub(0x10)),
            flags.to_le_bytes()[0]
        )
    )
    .addr()
}

// Typed from 00ca3b20
pub fn hk_packed_ni_tri_strips_shape_copy_cinfo(e: &mut Engine, this: u32, info: u32) {
    let radius = x87_quiet_bits(e.mem.u32(this + 0xa0));
    e.mem.set_u32(info + 8, radius);
    let scale = load_vec(e, this + SCALE);
    store_vec(e, info + 0x10, scale);
    let old = e.mem.u32(info + 4);
    if old != e.mem.u32(this + 0x84) {
        if old != 0 {
            release_ni_object(e, old);
        }
        let data = e.mem.u32(this + 0x84);
        e.mem.set_u32(info + 4, data);
        if data != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![data + 4]);
        }
    }
}

// Typed from 00ca3dc0
pub fn hk_packed_ni_tri_strips_data_save_binary(e: &mut Engine, this: u32, stream: u32) {
    let writer = e.mem.u32(stream + WRITER_OBJECT);
    stream_transfer(e, writer, WRITER_FUNCTION, this + 8, 4, Some(4), 1);
    let triangle_count = e.mem.u32(this + 8);
    let triangles = e.mem.u32(this + 0x14);
    let writer = e.mem.u32(stream + WRITER_OBJECT);
    transfer_with_format(
        e,
        writer,
        WRITER_FUNCTION,
        triangles,
        triangle_count.wrapping_mul(8),
        WRITE_TRIANGLE_FORMAT,
        4,
    );
    let writer = e.mem.u32(stream + WRITER_OBJECT);
    stream_transfer(e, writer, WRITER_FUNCTION, this + 0xc, 4, Some(4), 1);
    let compressed = e.mem.u32(this + 0x20) != 0;
    let writer = e.mem.u32(stream + WRITER_OBJECT);
    e.with_stack(4, |e, flag| {
        e.mem.set_u8(flag.addr(), u8::from(compressed));
        stream_transfer(e, writer, WRITER_FUNCTION, flag.addr(), 1, Some(1), 1);
    });
    let vertex_count = e.mem.u32(this + 0xc);
    let writer = e.mem.u32(stream + WRITER_OBJECT);
    if compressed {
        let vertices = e.mem.u32(this + 0x20);
        stream_transfer(
            e,
            writer,
            WRITER_FUNCTION,
            vertices,
            vertex_count.wrapping_mul(6),
            Some(2),
            1,
        );
    } else {
        let vertices = e.mem.u32(this + 0x18);
        transfer_with_format(
            e,
            writer,
            WRITER_FUNCTION,
            vertices,
            vertex_count.wrapping_mul(12),
            WRITE_VERTEX_FORMAT,
            1,
        );
    }
    let writer = e.mem.u32(stream + WRITER_OBJECT);
    stream_transfer(e, writer, WRITER_FUNCTION, this + 0x10, 2, Some(2), 1);
    let part_count = u32::from(e.mem.u16(this + 0x10));
    let parts = e.mem.u32(this + 0x24);
    let writer = e.mem.u32(stream + WRITER_OBJECT);
    transfer_with_format(
        e,
        writer,
        WRITER_FUNCTION,
        parts,
        part_count.wrapping_mul(12),
        WRITE_VERTEX_FORMAT,
        1,
    );
}

// Typed from 00ca3f10
pub fn hk_packed_ni_tri_strips_data_load_binary(e: &mut Engine, this: u32, stream: u32) {
    let reader = e.mem.u32(stream + READER_OBJECT);
    stream_transfer(e, reader, READER_FUNCTION, this + 8, 4, Some(4), 1);
    let triangle_count = e.mem.u32(this + 8);
    let triangles = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, product_or_max(triangle_count, 8)],
        )
        .u32();
    e.mem.set_u32(this + 0x14, triangles);
    if e.mem.u32(stream + 4) < 0x21 {
        if e.mem.u32(this + 8) != 0 {
            let mut index = 0u32;
            loop {
                let reader = e.mem.u32(stream + READER_OBJECT);
                let (first, second) = e.with_stack(0x14, |e, record| {
                    transfer_with_format(
                        e,
                        reader,
                        READER_FUNCTION,
                        record.addr(),
                        0x14,
                        READ_TRIANGLE_FORMAT,
                        7,
                    );
                    (e.mem.u32(record.addr()), e.mem.u32(record.addr() + 4))
                });
                let entry = e.mem.u32(this + 0x14).wrapping_add(index.wrapping_mul(8));
                e.mem.set_u32(entry, first);
                index = index.wrapping_add(1);
                e.mem.set_u32(entry + 4, second);
                if index >= e.mem.u32(this + 8) {
                    break;
                }
            }
        }
    } else {
        let triangle_bytes = e.mem.u32(this + 8).wrapping_mul(8);
        let reader = e.mem.u32(stream + READER_OBJECT);
        transfer_with_format(
            e,
            reader,
            READER_FUNCTION,
            triangles,
            triangle_bytes,
            READ_TRIANGLE_FORMAT,
            4,
        );
    }
    let reader = e.mem.u32(stream + READER_OBJECT);
    stream_transfer(e, reader, READER_FUNCTION, this + 0xc, 4, Some(4), 1);
    if e.mem.u32(stream + 4) >= 0x22 {
        let reader = e.mem.u32(stream + READER_OBJECT);
        e.with_stack(4, |e, dropped| {
            stream_transfer(e, reader, READER_FUNCTION, dropped.addr(), 1, Some(1), 1);
        });
    }
    let vertex_count = e.mem.u32(this + 0xc);
    let vertices = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, product_or_max(vertex_count, 12)],
        )
        .u32();
    e.mem.set_u32(this + 0x18, vertices);
    let vertex_bytes = e.mem.u32(this + 0xc).wrapping_mul(12);
    let reader = e.mem.u32(stream + READER_OBJECT);
    transfer_with_format(
        e,
        reader,
        READER_FUNCTION,
        vertices,
        vertex_bytes,
        READ_VERTEX_FORMAT,
        1,
    );
    let reader = e.mem.u32(stream + READER_OBJECT);
    stream_transfer(e, reader, READER_FUNCTION, this + 0x10, 2, Some(2), 1);
    let part_count = u32::from(e.mem.u16(this + 0x10));
    let parts = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, product_or_max(part_count, 12)],
        )
        .u32();
    e.mem.set_u32(this + 0x24, parts);
    let reader = e.mem.u32(stream + READER_OBJECT);
    transfer_with_format(
        e,
        reader,
        READER_FUNCTION,
        parts,
        part_count.wrapping_mul(12),
        READ_VERTEX_FORMAT,
        1,
    );
}
