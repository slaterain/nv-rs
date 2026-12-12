use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn grow_if_full(e: &mut Engine, array: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff;
    if e.mem.u32(array.wrapping_add(4)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(0x10));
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
const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;
fn fill_table_with_ones(e: &mut Engine, this: u32) {
    for word in 0..32u32 {
        e.mem.set_u32(this.wrapping_add(0x34 + 4 * word), u32::MAX);
    }
}
// Typed from 00e484a0
pub fn bytes_move_into_the_low_byte_of_each_word(e: &mut Engine, this: Ptr, other: u32) {
    let this = this.addr();
    let mut index = 0i32;
    if e.mem.i32(this.wrapping_add(0x10)) <= 0 {
        return;
    }
    loop {
        let words = e.mem.u32(this.wrapping_add(0xc));
        let slot = words.wrapping_add((index as u32).wrapping_mul(4));
        let word = e.mem.u32(slot);
        let byte_address = (word >> 8).wrapping_add(e.mem.u32(other.wrapping_add(0x20)));
        index += 1;
        let byte = e.mem.u8(byte_address);
        e.mem.set_u8(slot, 0);
        let merged = e.mem.u32(slot) | u32::from(byte);
        e.mem.set_u32(slot, merged);
        e.mem.set_u8(byte_address, 0);
        if index >= e.mem.i32(this.wrapping_add(0x10)) {
            break;
        }
    }
}

// Typed from 00e48510
pub fn membership_and_bit_tests_write_bytes(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    item: u32,
    _unused_3: u32,
) -> u32 {
    let array = e.mem.u32(this.addr().wrapping_add(0x10));
    let size = e.mem.i32(array.wrapping_add(4));
    let mut found = false;
    if size > 0 {
        let data = e.mem.u32(array);
        for index in 0..size as u32 {
            if e.mem.u32(data.wrapping_add(index.wrapping_mul(4))) == item {
                found = true;
                break;
            }
        }
    }
    e.mem.set_u8(out, u8::from(found));
    out
}

// Typed from 00e48580
pub fn appending_shifts_the_value_and_grows_a_full_array(e: &mut Engine, this: Ptr, value: u32) {
    let array = this.addr().wrapping_add(4);
    grow_if_full(e, array, 4);
    let size = e.mem.u32(array.wrapping_add(4));
    let data = e.mem.u32(array);
    let slot = data.wrapping_add(size.wrapping_mul(4));
    e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
    e.mem.set_u8(slot, 0);
    let low = u32::from(e.mem.u8(slot));
    e.mem.set_u32(slot, low | (value << 8));
}

// Typed from 00e489b0
pub fn constructors_store_their_tables(e: &mut Engine, this: Ptr) -> u32 {
    let this = this.addr();
    e.call(BASE_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this, 0x010e_8a6c);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_8a60);
    e.mem.set_u32(this.wrapping_add(0xc), 0x010e_8a4c);
    e.mem.set_u32(this.wrapping_add(0x10), 0x010e_8a40);
    e.mem.set_u32(this.wrapping_add(0x14), 0x010e_8a34);
    e.mem.set_u32(this.wrapping_add(0x20), 2);
    fill_table_with_ones(e, this);
    e.mem.set_u32(this.wrapping_add(0x30), 0);
    this
}
