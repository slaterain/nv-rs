use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const OPEN_SHAPES_SUBPART: u32 = 0x00d5_6880;
const RECALC_AABB_EXTENTS: u32 = 0x00d5_5950;
const SHAPES_CHILD_COUNT: u32 = 0x00d5_5520;
const SHAPES_STORAGE_VTABLE: u32 = 0x010c_fd10;
fn copy_material_indices(
    e: &mut Engine,
    src: u32,
    dest: u32,
    bytes: u32,
    words: u32,
    count_offset: u32,
) {
    let kind = e.mem.u8(src + 1);
    e.mem.set_u8(dest + 1, kind);
    let material = e.mem.u32(src + 4);
    if material == 0 {
        e.mem.set_u32(dest + 4, 0);
        e.mem.set_u16(dest + 8, 0);
        return;
    }
    let (array, element) = if kind == 1 {
        (bytes, 1u32)
    } else {
        (words, 2u32)
    };
    if e.mem.u16(src + 8) == 0 {
        make_room_for_one(e, array, element);
        let data = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let slot = data.wrapping_add(size.wrapping_mul(element));
        if kind == 1 {
            let value = e.mem.u8(material);
            e.mem.set_u8(slot, value);
        } else {
            let value = e.mem.u16(material);
            e.mem.set_u16(slot, value);
        }
        let size = size.wrapping_add(1);
        e.mem.set_u32(array + 4, size);
        let data = e.mem.u32(array);
        let first = data
            .wrapping_add(size.wrapping_mul(element))
            .wrapping_sub(element);
        e.mem.set_u32(dest + 4, first);
    } else {
        let count = e.mem.u32(src + count_offset);
        let old_size = make_room_for(e, array, count, element);
        let size = e.mem.u32(array + 4);
        e.mem.set_u32(array + 4, size.wrapping_add(count));
        let first = e
            .mem
            .u32(array)
            .wrapping_add(old_size.wrapping_mul(element));
        e.mem.set_u32(dest + 4, first);
        if count as i32 > 0 {
            let mut cursor = e.mem.u32(src + 4);
            for index in 0..count {
                if kind == 1 {
                    let value = e.mem.u8(cursor);
                    e.mem.set_u8(first.wrapping_add(index), value);
                } else {
                    let value = e.mem.u16(cursor);
                    e.mem
                        .set_u16(first.wrapping_add(index.wrapping_mul(2)), value);
                }
                cursor = cursor.wrapping_add(u32::from(e.mem.u16(src + 8)));
            }
        }
    }
    let stride = e.mem.u16(src + 8);
    e.mem.set_u16(dest + 8, stride);
    if stride != 0 {
        match e.mem.u8(dest + 1) as i8 {
            1 => e.mem.set_u16(dest + 8, 1),
            2 => e.mem.set_u16(dest + 8, 2),
            _ => {}
        }
    }
}
fn copy_vertex_data(e: &mut Engine, src: u32, dest: u32, storage: u32) {
    let count = u32::from(e.mem.u16(src + 0xa));
    let old_size = make_room_for(e, storage, count, 0xc);
    let size = e.mem.u32(storage + 4);
    e.mem.set_u32(storage + 4, size.wrapping_add(count));
    let mut out = e.mem.u32(storage).wrapping_add(old_size.wrapping_mul(0xc));
    let mut cursor = e.mem.u32(src + 0xc);
    for _ in 0..count {
        let first = e.mem.u32(cursor);
        e.mem.set_u32(out, first);
        if e.mem.u32(src + 0x10) == FLOAT_VERTEX_FORMAT {
            let second = e.mem.u32(cursor + 4);
            e.mem.set_u32(out + 4, second);
            let third = e.mem.u32(cursor + 8);
            e.mem.set_u32(out + 8, third);
        } else {
            e.mem.set_u16(out + 6, HALF_ONE);
            e.mem.set_u16(out + 4, 0);
        }
        cursor = cursor.wrapping_add(i32::from(e.mem.u16(src + 2) as i16) as u32);
        out = out.wrapping_add(0xc);
    }
    let data = e.mem.u32(storage);
    e.mem.set_u32(dest + 0xc, data);
    if e.mem.u16(src + 2) != 0 {
        e.mem.set_u16(dest + 2, 0xc);
        let vertices = e.mem.u16(src + 0xa);
        e.mem.set_u16(dest + 0xa, vertices);
    } else {
        e.mem.set_u16(dest + 2, 0);
        e.mem.set_u16(dest + 0xa, 1);
    }
}
fn current_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn make_room_for_one(e: &mut Engine, array: u32, element: u32) {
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
                element as i32
            )
        );
    }
}
const FLOAT_VERTEX_FORMAT: u32 = 0x0126_8c8c;
const HALF_ONE: u16 = 0x3f80;
fn make_room_for(e: &mut Engine, array: u32, count: u32, element: u32) -> u32 {
    let allocator = current_allocator(e);
    let size = e.mem.u32(array + 4);
    let wanted = size.wrapping_add(count);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if (capacity as i32) < (wanted as i32) {
        let doubled = capacity.wrapping_add(capacity);
        let target = if (wanted as i32) < (doubled as i32) {
            doubled
        } else {
            wanted
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target as i32,
                element as i32
            )
        );
    }
    size
}
const NAMED_VERTEX_FORMAT: u32 = 0x0126_9bb4;
const OPEN_TRIANGLES_SUBPART: u32 = 0x00d5_62f0;
const TRIANGLES_CHILD_COUNT: u32 = 0x00d5_6160;
fn copy_named_vertices(e: &mut Engine, src: u32, dest: u32, storage: u32) {
    let count = u32::from(e.mem.u16(src + 0xa));
    let array = storage + 0x50;
    let old_size = make_room_for(e, array, count, 8);
    let first_new = e
        .mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(8));
    if count as i32 > 0 {
        let mut entry = first_new;
        for _ in 0..count {
            if entry != 0 {
                e.call(STRING_PTR_CONSTRUCT, &args![entry + 4, DEFAULT_NAME]);
                e.mem.set_u32(entry, 0);
            }
            entry = entry.wrapping_add(8);
        }
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(count));
    let mut entry = e.mem.u32(array).wrapping_add(old_size.wrapping_mul(8));
    let mut cursor = e.mem.u32(src + 0xc);
    if 0 < e.mem.u16(src + 0xa) {
        let mut done = 0u32;
        loop {
            let target = if entry != 0 {
                e.call(STRING_PTR_CONSTRUCT, &args![entry + 4, DEFAULT_NAME]);
                e.mem.set_u32(entry, 0);
                entry
            } else {
                0
            };
            let word = e.mem.u32(cursor);
            e.mem.set_u32(target, word);
            e.call(STRING_PTR_ASSIGN, &args![target + 4, cursor + 4]);
            cursor = cursor.wrapping_add(i32::from(e.mem.u16(src + 2) as i16) as u32);
            done = done.wrapping_add(1);
            entry = entry.wrapping_add(8);
            if done as i32 >= i32::from(e.mem.u16(src + 0xa)) {
                break;
            }
        }
    }
    let data = e.mem.u32(array);
    e.mem.set_u32(dest + 0xc, data);
    if e.mem.u16(src + 2) != 0 {
        e.mem.set_u16(dest + 2, 8);
        let vertices = e.mem.u16(src + 0xa);
        e.mem.set_u16(dest + 0xa, vertices);
    } else {
        e.mem.set_u16(dest + 2, 0);
        e.mem.set_u16(dest + 0xa, 1);
    }
}
fn copy_triangle_indices(e: &mut Engine, src: u32, dest: u32, storage: u32) -> u32 {
    let kind = e.mem.u8(src + 0x48);
    let (shift, array): (u32, u32) = match kind {
        1 => (0, storage + 0x14),
        2 => (1, storage + 0x20),
        _ => (2, storage + 0x2c),
    };
    let element = 1u32 << shift;
    let units = e.mem.u32(src + 0x44) >> shift;
    let clamped = if units as i32 > 2 { 4 } else { units };
    e.mem.set_u32(dest + 0x44, clamped << shift);
    let triangles = e.mem.u32(src + 0x14);
    let slots = typed_call!(
        FAMILY,
        0x00d4_9c20,
        crate::havok::scalar::count_primitive_indices(e, triangles, units)
    );
    let old_size = make_room_for(e, array, slots, element);
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(slots));
    let start = e
        .mem
        .u32(array)
        .wrapping_add(old_size.wrapping_mul(element));
    e.call(MEMORY_SET, &args![start, 0u32, slots.wrapping_mul(element)]);
    let mut from = e.mem.u32(src + 0x40);
    let mut to = start;
    if e.mem.u32(src + 0x14) as i32 > 0 {
        for _ in 0..e.mem.u32(src + 0x14) {
            for lane in 0..3 {
                match element {
                    1 => {
                        let value = e.mem.u8(from + lane);
                        e.mem.set_u8(to + lane, value);
                    }
                    2 => {
                        let value = e.mem.u16(from + 2 * lane);
                        e.mem.set_u16(to + 2 * lane, value);
                    }
                    _ => {
                        let value = e.mem.u32(from + 4 * lane);
                        e.mem.set_u32(to + 4 * lane, value);
                    }
                }
            }
            to = to.wrapping_add(e.mem.u32(dest + 0x44));
            from = from.wrapping_add(e.mem.u32(src + 0x44));
        }
    }
    start
}
const DEFAULT_NAME: u32 = 0x010c_fd04;
const MEMORY_SET: u32 = 0x00cb_1280;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0b80;
const ZERO_F32: u32 = 0x0101_1d78;
const BASE_CONSTRUCT: u32 = 0x00d5_69c0;
const SHAPE_SECONDARY_VTABLE: u32 = 0x010c_fd20;
const SHAPE_VTABLE: u32 = 0x010c_fd44;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00d49dc0
pub fn hkp_storage_extended_mesh_shape_add_shapes_subpart(
    e: &mut Engine,
    this: Ptr,
    subpart: Ptr,
) -> u32 {
    let object = this.addr();
    let src = subpart.addr();
    let dest = e.call(OPEN_SHAPES_SUBPART, &args![this]).u32();
    let allocator = current_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x2cu32]).u32();
    e.mem.set_u32(block, SHAPES_STORAGE_VTABLE);
    e.mem.set_u16(block + 4, 0x2c);
    e.mem.set_u16(block + 6, 1);
    for (data, size, capacity) in [(8, 0xc, 0x10), (0x14, 0x18, 0x1c), (0x20, 0x24, 0x28)] {
        e.mem.set_u32(block + data, 0);
        e.mem.set_u32(block + size, 0);
        e.mem.set_u32(block + capacity, 0x8000_0000);
    }
    let pointers = object + 0xfc;
    make_room_for_one(e, pointers, 4);
    let size = e.mem.u32(pointers + 4);
    let data = e.mem.u32(pointers);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), block);
    e.mem.set_u32(pointers + 4, size.wrapping_add(1));
    let size = e.mem.u32(pointers + 4);
    let data = e.mem.u32(pointers);
    let storage = e
        .mem
        .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
    typed_call!(FAMILY,0x00d4_ad60, crate::havok::object_ops::hkpstorageextendedmeshshape::the_common_part_copy_makes_the_reference_array_equal_to_the_sources(e, Ptr::new(dest), Ptr::new(src)));
    copy_material_indices(e, src, dest, storage + 8, storage + 0x20, 0x18);
    if e.mem.u32(dest + 4) != 0 {
        copy_vertex_data(e, src, dest, storage + 0x14);
    }
    e.call(RECALC_AABB_EXTENTS, &args![this]);
    // 00d4a149: `00d55520` is stdcall (RET 4) and does not read the ECX (this) the caller
    // sets.
    let children = e.call(SHAPES_CHILD_COUNT, &args![dest]).u32();
    let total = e.mem.u32(object + 0xe0).wrapping_add(children);
    e.mem.set_u32(object + 0xe0, total);
    e.mem.u32(object + 0xc4).wrapping_sub(1)
}

// Typed from 00d4a2b0
pub fn hkp_storage_extended_mesh_shape_add_triangles_subpart(
    e: &mut Engine,
    this: Ptr,
    subpart: Ptr,
) {
    let object = this.addr();
    let src = subpart.addr();
    let dest = e.call(OPEN_TRIANGLES_SUBPART, &args![this]).u32();
    typed_call!(FAMILY,0x00d4_abf0, crate::havok::vector_ops::hkpstorageextendedmeshshape::the_subpart_header_copy_skips_the_middle_words(e, Ptr::new(dest), Ptr::new(src)));
    let allocator = current_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x68u32]).u32();
    e.mem.set_u16(block + 4, 0x68);
    let storage = typed_call!(FAMILY,0x00d4_aef0, crate::havok::sdk::hkpstorageextendedmeshshape::the_triangle_storage_constructor_empties_all_eight_arrays(e, Ptr::new(block))).addr();
    let pointers = object + 0xf0;
    make_room_for_one(e, pointers, 4);
    let size = e.mem.u32(pointers + 4);
    let data = e.mem.u32(pointers);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), storage);
    e.mem.set_u32(pointers + 4, size.wrapping_add(1));
    let size = e.mem.u32(pointers + 4);
    let data = e.mem.u32(pointers);
    let storage = e
        .mem
        .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));

    // The vertex positions: three words of the source and the float at `01011d78`.
    let positions = e.mem.u32(src + 0x20);
    let array = storage + 8;
    let old_size = make_room_for(e, array, positions, 0x10);
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(positions));
    let mut cursor = e.mem.u32(src + 0x18);
    let mut out = old_size.wrapping_shl(4).wrapping_add(e.mem.u32(array));
    if positions as i32 > 0 {
        let fourth = e.mem.u32(ZERO_F32);
        for _ in 0..positions {
            for (lane, word) in [
                e.mem.u32(cursor),
                e.mem.u32(cursor + 4),
                e.mem.u32(cursor + 8),
                fourth,
            ]
            .into_iter()
            .enumerate()
            {
                e.mem.set_u32(
                    out + 4 * u32::try_from(lane).expect("index fits in a game word"),
                    word,
                );
            }
            out = out.wrapping_add(0x10);
            cursor = cursor.wrapping_add(e.mem.u32(src + 0x1c));
        }
    }
    let data = e.mem.u32(array);
    e.mem.set_u32(dest + 0x18, data);
    e.mem.set_u32(dest + 0x1c, 0x10);
    let count = e.mem.u32(src + 0x20);
    e.mem.set_u32(dest + 0x20, count);

    let start = copy_triangle_indices(e, src, dest, storage);
    let kind = e.mem.u8(src + 0x48);
    e.mem.set_u8(dest + 0x48, kind);
    let triangles = e.mem.u32(src + 0x14);
    e.mem.set_u32(dest + 0x14, triangles);
    let flag = e.mem.u8(src + 0x49);
    e.mem.set_u8(dest + 0x49, flag);
    e.mem.set_u32(dest + 0x40, start);
    copy_material_indices(e, src, dest, storage + 0x38, storage + 0x5c, 0x14);

    if e.mem.u32(dest + 4) != 0 {
        if e.mem.u32(src + 0x10) == NAMED_VERTEX_FORMAT {
            copy_named_vertices(e, src, dest, storage);
        } else {
            copy_vertex_data(e, src, dest, storage + 0x44);
        }
    }
    e.call(RECALC_AABB_EXTENTS, &args![this]);
    let last = e.mem.u32(object + 0xb8).wrapping_sub(1);
    let children = e
        .call(TRIANGLES_CHILD_COUNT, &args![this, dest, last])
        .u32();
    let total = e.mem.u32(object + 0xe0).wrapping_add(children);
    e.mem.set_u32(object + 0xe0, total);
}

// Typed from 00d4aa70
pub fn hkp_storage_extended_mesh_shape_construct_copy(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    let object = this.addr();
    let src = source.addr();
    let radius = x87_quiet_bits(e.mem.u32(src + 0xe4));
    let extra = e.mem.u32(src + 0xb0);
    e.call(BASE_CONSTRUCT, &args![this, radius, extra]);
    e.mem.set_u32(object, SHAPE_VTABLE);
    e.mem.set_u32(object + 0x10, SHAPE_SECONDARY_VTABLE);
    for array in [object + 0xf0, object + 0xfc] {
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
    }
    copy_vec(e, src + 0x80, object + 0x80);
    let word = e.mem.u32(src + 8);
    e.mem.set_u32(object + 8, word);
    let byte = e.mem.u8(src + 0x14);
    e.mem.set_u8(object + 0x14, byte);
    if e.mem.u32(src + 0xb8) as i32 > 0 {
        let mut index = 0u32;
        let mut offset = 0u32;
        loop {
            let triangles = e.mem.u32(src + 0xb4).wrapping_add(offset);
            typed_call!(FAMILY,0x00d4_a2b0, crate::havok::object_ops::hkpstorageextendedmeshshape::hkp_storage_extended_mesh_shape_add_triangles_subpart(e, this, Ptr::new(triangles)));
            offset = offset.wrapping_add(0x60);
            index = index.wrapping_add(1);
            if index as i32 >= e.mem.u32(src + 0xb8) as i32 {
                break;
            }
        }
    }
    if e.mem.u32(src + 0xc4) as i32 > 0 {
        let mut index = 0u32;
        let mut offset = 0u32;
        loop {
            let shapes = e.mem.u32(src + 0xc0).wrapping_add(offset);
            typed_call!(FAMILY,0x00d4_9dc0, crate::havok::object_ops::hkpstorageextendedmeshshape::hkp_storage_extended_mesh_shape_add_shapes_subpart(e, this, Ptr::new(shapes)));
            offset = offset.wrapping_add(0x40);
            index = index.wrapping_add(1);
            if index as i32 >= e.mem.u32(src + 0xc4) as i32 {
                break;
            }
        }
    }
    let allocator = current_allocator(e);
    let capacity_word = e.mem.u32(object + 0xd4);
    let capacity = capacity_word & 0x3fff_ffff;
    if (capacity as i32) < e.mem.u32(src + 0xd0) as i32 {
        if capacity_word as i32 >= 0 {
            let data = e.mem.u32(object + 0xcc);
            e.vcall(
                allocator,
                0x10,
                &args![data, capacity.wrapping_add(capacity)],
            );
        }
        let wanted = e.mem.u32(src + 0xd0).wrapping_add(e.mem.u32(src + 0xd0));
        let (block, granted) = e.with_stack(4, |e, request| {
            let request = request.addr();
            e.mem.set_u32(request, wanted);
            let block = e.vcall(allocator, 0xc, &args![request]).u32();
            (block, e.mem.u32(request))
        });
        e.mem.set_u32(object + 0xcc, block);
        e.mem.set_u32(object + 0xd4, ((granted as i32) / 2) as u32);
    }
    let size = e.mem.u32(src + 0xd0);
    let data = e.mem.u32(object + 0xcc);
    e.mem.set_u32(object + 0xd0, size);
    if size as i32 > 0 {
        let from = e.mem.u32(src + 0xcc);
        for index in 0..size {
            let value = e.mem.u16(from.wrapping_add(2 * index));
            e.mem.set_u16(data.wrapping_add(2 * index), value);
        }
    }
    let byte = e.mem.u8(src + 0xd8);
    e.mem.set_u8(object + 0xd8, byte);
    e.call(RECALC_AABB_EXTENTS, &args![this]);
    this
}

// Typed from 00d4ad60
pub fn the_common_part_copy_makes_the_reference_array_equal_to_the_sources(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    let (dest, src) = (this.addr(), source.addr());
    for offset in [0u32, 4, 8, 0xc, 0x10] {
        let word = e.mem.u32(src + offset);
        e.mem.set_u32(dest + offset, word);
    }
    let array = dest + 0x14;
    let allocator = current_allocator(e);
    let dest_size = e.mem.u32(array + 4) as i32;
    let source_count = e.mem.u32(src + 0x18) as i32;
    let common = if source_count > dest_size {
        dest_size
    } else {
        source_count
    };
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < source_count {
        let doubled = capacity.wrapping_add(capacity);
        let target = if source_count < doubled {
            doubled
        } else {
            source_count
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target,
                4u32 as i32
            )
        );
    }
    let tail = e
        .mem
        .u32(array)
        .wrapping_add((source_count as u32).wrapping_mul(4));
    let surplus = dest_size.wrapping_sub(source_count);
    if surplus > 0 {
        for index in 0..surplus as u32 {
            let slot = tail.wrapping_add(index.wrapping_mul(4));
            let element = e.mem.u32(slot);
            if element != 0 {
                e.call(REMOVE_REFERENCE, &args![element]);
            }
            e.mem.set_u32(slot, 0);
        }
    }
    let from = e.mem.u32(src + 0x14);
    let to = e.mem.u32(dest + 0x14);
    if common > 0 {
        for index in 0..common as u32 {
            let source_slot = from.wrapping_add(index.wrapping_mul(4));
            let dest_slot = to.wrapping_add(index.wrapping_mul(4));
            let element = e.mem.u32(source_slot);
            if element != 0 {
                e.call(ADD_REFERENCE, &args![element]);
            }
            let old = e.mem.u32(dest_slot);
            if old != 0 {
                e.call(REMOVE_REFERENCE, &args![old]);
            }
            let element = e.mem.u32(source_slot);
            e.mem.set_u32(dest_slot, element);
        }
    }
    let from = e
        .mem
        .u32(src + 0x14)
        .wrapping_add((common as u32).wrapping_mul(4));
    let to = e
        .mem
        .u32(dest + 0x14)
        .wrapping_add((common as u32).wrapping_mul(4));
    let rest = source_count.wrapping_sub(common);
    if rest > 0 {
        for index in 0..rest as u32 {
            let source_slot = from.wrapping_add(index.wrapping_mul(4));
            let dest_slot = to.wrapping_add(index.wrapping_mul(4));
            if dest_slot != 0 {
                let element = e.mem.u32(source_slot);
                if element != 0 {
                    e.call(ADD_REFERENCE, &args![element]);
                }
                let element = e.mem.u32(source_slot);
                e.mem.set_u32(dest_slot, element);
            }
        }
    }
    e.mem.set_u32(dest + 0x18, source_count as u32);
    copy_vec(e, src + 0x20, dest + 0x20);
    copy_vec(e, src + 0x30, dest + 0x30);
    this
}
