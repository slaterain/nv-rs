use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocate_sized_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block.wrapping_add(4),
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
// Typed from 00db78a0
pub fn every_object_with_a_word_is_told_its_value(
    e: &mut Engine,
    this: u32,
    array: u32,
    values: u32,
) {
    if e.mem.u32(array) == 0 {
        return;
    }
    let mut at = array;
    let offset = values.wrapping_sub(array);
    loop {
        let value = e.mem.u32(at.wrapping_add(offset));
        if value == 0 {
            return;
        }
        let first = e.mem.u32(e.mem.u32(at) + 0xc);
        if first != 0 {
            e.vcall(this, 0xc, &args![first, value]);
        }
        at += 4;
        if e.mem.u32(at) == 0 {
            return;
        }
    }
}

// Typed from 00db7960
pub fn builds_the_object_with_an_empty_array(e: &mut Engine) -> u32 {
    let object = allocate_sized_block(e, 0x14);
    e.mem.set_u16(object.wrapping_add(6), 1);
    e.mem.set_u32(object, 0x010c_f844);
    let array = object.wrapping_add(8);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(4), 0);
    e.mem.set_u32(array.wrapping_add(8), 0xffff_ffff);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    e.call(0x00cb_1fe0, &args![array, allocator, 0u32]);
    object
}

// Typed from 00db7a20
pub fn builds_the_object_and_constructs_its_member(e: &mut Engine) -> u32 {
    let object = allocate_sized_block(e, 0x1c);
    e.mem.set_u16(object.wrapping_add(6), 1);
    e.mem.set_u32(object, 0x010c_f7b0);
    e.call(0x00d8_7790, &args![object.wrapping_add(8), 0u32]);
    e.mem.set_u32(object.wrapping_add(0x18), 1);
    object
}
