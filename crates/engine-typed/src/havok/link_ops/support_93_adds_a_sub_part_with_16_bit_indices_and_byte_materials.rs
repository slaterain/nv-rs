use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn grow_by(e: &mut Engine, array: u32, extra: u32, element_size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    let size = e.mem.u32(array + 4);
    let need = size.wrapping_add(extra) as i32;
    if capacity < need {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if need >= doubled { need } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                element_size as i32
            )
        );
    }
    let data = e.mem.u32(array);
    e.mem.set_u32(array + 4, size.wrapping_add(extra));
    data.wrapping_add(size.wrapping_mul(element_size))
}
fn reserve_one(e: &mut Engine, array: u32, element_size: u32) {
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
                element_size as i32
            )
        );
    }
}
// Typed from 00d4b480
pub fn adds_a_sub_part_with_16_bit_indices_and_byte_materials(
    e: &mut Engine,
    this: Ptr,
    source: u32,
) {
    let me = this.addr();
    // The record: placement of the new element, then the size grows.
    let records = me + 0x34;
    reserve_one(e, records, 0x38);
    let size = e.mem.u32(records + 4);
    let data = e.mem.u32(records);
    let new_record = data.wrapping_add(size.wrapping_mul(0x38));
    if new_record != 0 {
        e.mem.set_u8(new_record + 0x11, 1);
        e.mem.set_u32(new_record + 0x24, 0);
        e.mem.set_u32(new_record + 0x2c, 0);
        e.mem.set_u32(new_record + 0x30, 1);
        e.mem.set_u32(new_record + 0x28, 0);
        e.mem.set_u32(new_record + 0x20, 0);
        e.mem.set_u32(new_record + 0x34, 0xffff_ffff);
        e.mem.set_u32(new_record + 0x18, 0);
    }
    let size = e.mem.u32(records + 4);
    let data = e.mem.u32(records);
    let record = data.wrapping_add(size.wrapping_mul(0x38));
    e.mem.set_u32(records + 4, size.wrapping_add(1));
    // The new 0x50-byte object and its pointer in the array at +0x60.
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x50u32]).u32();
    e.mem.set_u16(block + 4, 0x50);
    let object = typed_call!(
        FAMILY,
        0x00d4_bbb0,
        crate::havok::sdk::support_93_copies_the_object_and_its_records::makes_six_empty_arrays(
            e,
            Ptr::new(block)
        )
    )
    .addr();
    let pointers = me + 0x60;
    reserve_one(e, pointers, 4);
    let size = e.mem.u32(pointers + 4);
    let data = e.mem.u32(pointers);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), object);
    e.mem.set_u32(pointers + 4, size.wrapping_add(1));
    let size = e.mem.u32(pointers + 4);
    let data = e.mem.u32(pointers);
    let object = e
        .mem
        .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
    // The vertices: three floats each, copied through the x87 stack.
    let vertex_count = e.mem.u32(source + 8);
    let floats = object + 8;
    let extra = vertex_count.wrapping_add(vertex_count.wrapping_mul(2));
    let mut destination = grow_by(e, floats, extra, 4);
    let mut from = e.mem.u32(source);
    if e.mem.i32(source + 8) > 0 {
        let mut index = 0i32;
        loop {
            for lane in 0..3 {
                let bits = x87_quiet_bits(e.mem.u32(from + lane * 4));
                e.mem.set_u32(destination + lane * 4, bits);
            }
            destination = destination.wrapping_add(0xc);
            index += 1;
            from = from.wrapping_add(e.mem.u32(source + 4));
            if index >= e.mem.i32(source + 8) {
                break;
            }
        }
    }
    let float_data = e.mem.u32(floats);
    e.mem.set_u32(record, float_data);
    e.mem.set_u32(record + 4, 0xc);
    e.mem.set_u32(record + 8, vertex_count);
    // The triangle indices, 16-bit or 32-bit.
    let wide = e.mem.u8(source + 0x10) != 1;
    let stride = e.mem.u32(source + 0x14);
    let shift = if wide { 2 } else { 1 };
    let kind = stride >> shift;
    let per_row = if (kind as i32) > 2 { 3 } else { kind };
    let element = if wide { 4 } else { 2 };
    e.mem.set_u32(record + 0x14, per_row.wrapping_mul(element));
    let count = e.mem.u32(source + 0x1c);
    let index_count = typed_call!(FAMILY,0x00d4_b390, crate::havok::dispatch_ops::support_93_counts_the_indices_of_the_layouts::counts_the_indices_of_the_layouts(e, kind, count));
    let indices = object + if wide { 0x20 } else { 0x14 };
    let copy_start = grow_by(e, indices, index_count, element);
    let mut destination = copy_start;
    let mut from = e.mem.u32(source + 0xc);
    if e.mem.i32(source + 0x1c) > 0 {
        let mut index = 0i32;
        loop {
            for lane in 0..3 {
                if wide {
                    let value = e.mem.u32(from + lane * 4);
                    e.mem.set_u32(destination + lane * 4, value);
                } else {
                    let value = e.mem.u16(from + lane * 2);
                    e.mem.set_u16(destination + lane * 2, value);
                }
            }
            destination = destination.wrapping_add(e.mem.u32(record + 0x14));
            from = from.wrapping_add(e.mem.u32(source + 0x14));
            index += 1;
            if index >= e.mem.i32(source + 0x1c) {
                break;
            }
        }
    }
    let kind_byte = e.mem.u8(source + 0x10);
    e.mem.set_u8(record + 0x10, kind_byte);
    let triangles = e.mem.u32(source + 0x1c);
    e.mem.set_u32(record + 0x1c, triangles);
    let word = e.mem.u32(source + 0x18);
    e.mem.set_u32(record + 0x18, word);
    e.mem.set_u32(record + 0xc, copy_start);
    let material_kind = e.mem.u8(source + 0x11);
    e.mem.set_u8(record + 0x11, material_kind);
    // The materials: a byte or a 16-bit value per triangle (or one for all).
    let materials = e.mem.u32(source + 0x20);
    if materials == 0 {
        e.mem.set_u32(record + 0x20, 0);
        e.mem.set_u32(record + 0x24, 0);
    } else {
        let byte_sized = e.mem.u8(source + 0x11) == 1;
        let (array, element) = if byte_sized {
            (object + 0x2c, 1u32)
        } else {
            (object + 0x44, 2)
        };
        let single = e.mem.u32(source + 0x24) == 0;
        let first_material = if single {
            reserve_one(e, array, element);
            let size = e.mem.u32(array + 4);
            let data = e.mem.u32(array);
            let at = data.wrapping_add(size.wrapping_mul(element));
            if byte_sized {
                let value = e.mem.u8(materials);
                e.mem.set_u8(at, value);
            } else {
                let value = e.mem.u16(materials);
                e.mem.set_u16(at, value);
            }
            e.mem.set_u32(array + 4, size.wrapping_add(1));
            let size = e.mem.u32(array + 4);
            let data = e.mem.u32(array);
            data.wrapping_add(size.wrapping_mul(element))
                .wrapping_sub(element)
        } else {
            let wanted = e.mem.u32(source + 0x1c);
            let start = grow_by(e, array, wanted, element);
            let mut from = e.mem.u32(source + 0x20);
            if e.mem.i32(source + 0x1c) > 0 {
                let mut index = 0u32;
                loop {
                    if byte_sized {
                        let value = e.mem.u8(from);
                        e.mem.set_u8(start + index, value);
                    } else {
                        let value = e.mem.u16(from);
                        e.mem.set_u16(start + index * 2, value);
                    }
                    from = from.wrapping_add(e.mem.u32(source + 0x24));
                    index += 1;
                    if index as i32 >= e.mem.i32(source + 0x1c) {
                        break;
                    }
                }
            }
            start
        };
        e.mem.set_u32(record + 0x20, first_material);
        let stride = e.mem.u32(source + 0x24);
        e.mem.set_u32(record + 0x24, stride);
        if stride != 0 {
            match e.mem.i8(record + 0x11) {
                1 => e.mem.set_u32(record + 0x24, 1),
                2 => e.mem.set_u32(record + 0x24, 2),
                _ => {}
            }
        }
    }
    // The word array, or the constant vector when there are no materials.
    if e.mem.u32(record + 0x20) == 0 {
        e.mem.set_u32(record + 0x30, 1);
        e.mem.set_u32(record + 0x28, 0x0126_7e30);
        e.mem.set_u32(record + 0x2c, 0);
        e.mem.set_u32(record + 0x20, 0x0126_7e30);
        let last = e.mem.u32(source + 0x34);
        e.mem.set_u32(record + 0x34, last);
        return;
    }
    let words = object + 0x38;
    if e.mem.u32(source + 0x2c) == 0 {
        let word_pointer = e.mem.u32(source + 0x28);
        reserve_one(e, words, 4);
        let size = e.mem.u32(words + 4);
        let data = e.mem.u32(words);
        let value = e.mem.u32(word_pointer);
        e.mem
            .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
        e.mem.set_u32(words + 4, size.wrapping_add(1));
        e.mem.set_u32(record + 0x2c, 0);
        e.mem.set_u32(record + 0x30, 1);
    } else {
        let wanted = e.mem.u32(source + 0x30);
        let start = grow_by(e, words, wanted, 4);
        let mut from = e.mem.u32(source + 0x28);
        if e.mem.i32(source + 0x30) > 0 {
            let mut index = 0u32;
            loop {
                let value = e.mem.u32(from);
                e.mem.set_u32(start + index * 4, value);
                from = from.wrapping_add(e.mem.u32(source + 0x2c));
                index += 1;
                if index as i32 >= e.mem.i32(source + 0x30) {
                    break;
                }
            }
        }
        e.mem.set_u32(record + 0x2c, 4);
        let count = e.mem.u32(source + 0x30);
        e.mem.set_u32(record + 0x30, count);
    }
    let data = e.mem.u32(words);
    e.mem.set_u32(record + 0x28, data);
    let last = e.mem.u32(source + 0x34);
    e.mem.set_u32(record + 0x34, last);
}
