use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FIND_ATTRIBUTE_OBJECT_BY_NAME: u32 = 0x00e5_c540;
const QUATERNION_CLASS: u32 = 0x0126_ea80;
const MATRIX_CLASS: u32 = 0x0126_eac8;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const MEM_MOVE: u32 = 0x00d2_cc70;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const STRING_PTR_COPY_CONSTRUCT: u32 = 0x00cb_0bd0;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
// Typed from 00e5c670
pub fn the_two_finders_pass_their_class_records(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    e.call(
        FIND_ATTRIBUTE_OBJECT_BY_NAME,
        &args![this, name, QUATERNION_CLASS],
    )
    .u32()
}

// Typed from 00e5c690
pub fn the_two_finders_pass_their_class_records_ov2(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    e.call(
        FIND_ATTRIBUTE_OBJECT_BY_NAME,
        &args![this, name, MATRIX_CLASS],
    )
    .u32()
}

// Typed from 00e5cdb0
pub fn hk_array_base_hkx_attribute_splice_into(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    delete_count: i32,
    source: u32,
    insert_count: i32,
) {
    let array = this.addr();
    let size = e.mem.i32(array + 4);
    let tail = size.wrapping_sub(index).wrapping_sub(delete_count);
    let new_size = size.wrapping_sub(delete_count).wrapping_add(insert_count);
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
                8u32 as i32
            )
        );
    }
    let first = e
        .mem
        .u32(array)
        .wrapping_add((index as u32).wrapping_mul(8));
    let mut entry = first.wrapping_add(4);
    let mut left = delete_count;
    while left > 0 {
        let value = e.mem.u32(entry);
        if value != 0 {
            e.call(REMOVE_REFERENCE, &args![value]);
        }
        e.mem.set_u32(entry, 0);
        e.call(STRING_PTR_DESTRUCT, &args![entry.wrapping_sub(4)]);
        entry = entry.wrapping_add(8);
        left -= 1;
    }
    let data = e.mem.u32(array);
    let destination = data.wrapping_add((index.wrapping_add(insert_count) as u32).wrapping_mul(8));
    let from = data.wrapping_add((index.wrapping_add(delete_count) as u32).wrapping_mul(8));
    e.call(
        MEM_MOVE,
        &args![destination, from, (tail as u32).wrapping_mul(8)],
    );
    let mut at = e
        .mem
        .u32(array)
        .wrapping_add((index as u32).wrapping_mul(8));
    let mut from_entry = source;
    let mut left = insert_count;
    while left > 0 {
        if at != 0 {
            e.call(STRING_PTR_COPY_CONSTRUCT, &args![at, from_entry]);
            let value = e.mem.u32(from_entry + 4);
            if value != 0 {
                e.call(ADD_REFERENCE, &args![value]);
            }
            let value = e.mem.u32(from_entry + 4);
            e.mem.set_u32(at + 4, value);
        }
        at = at.wrapping_add(8);
        from_entry = from_entry.wrapping_add(8);
        left -= 1;
    }
    e.mem.set_u32(array + 4, new_size as u32);
}
