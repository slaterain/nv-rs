use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn push_byte(e: &mut Engine, array: u32, value: u8) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 1u32 as i32)
        );
    }
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    e.mem.set_u8(data.wrapping_add(size), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;

const MASK_TABLE: u32 = 0x010e_b3e8;
// Typed from 00e31800
pub fn appends_zero_bytes(e: &mut Engine, count: i32, array: Ptr) {
    if count <= 0 {
        return;
    }
    let mut remaining = count;
    loop {
        push_byte(e, array.addr(), 0);
        remaining = remaining.wrapping_sub(1);
        if remaining == 0 {
            break;
        }
    }
}

// Typed from 00e31850
pub fn pads_to_the_alignment(e: &mut Engine, alignment: u32, array: Ptr) {
    let mask = alignment.wrapping_sub(1);
    while e.mem.u32(array.addr() + 4) & mask != 0 {
        push_byte(e, array.addr(), 0);
    }
}

// Typed from 00e318a0
pub fn pads_with_the_table_mask(e: &mut Engine, kind: u32, array: Ptr) {
    let entry = MASK_TABLE.wrapping_add(kind.wrapping_mul(4));
    while e.mem.u32(array.addr() + 4) & e.mem.u32(entry) != 0 {
        push_byte(e, array.addr(), 0);
    }
}
