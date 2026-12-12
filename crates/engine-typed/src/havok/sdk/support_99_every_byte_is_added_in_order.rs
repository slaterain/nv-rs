use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_BYTE: u32 = 0x00cb_1fb0;
fn ask_for_bytes(e: &mut Engine, source: u32) -> u32 {
    let block = e.mem.alloc(8);
    e.vcall(source, 8, &args![block + 4, block]);
    block
}
const ADD_BYTE_WITH_ALLOCATOR: u32 = 0x00cb_1870;
// Typed from 00dd95b0
pub fn every_byte_is_added_in_order(e: &mut Engine, this: u32, source: u32) {
    let block = ask_for_bytes(e, source);
    if e.mem.i32(block) > 0 {
        let mut index = 0u32;
        loop {
            let data = e.mem.u32(block + 4);
            let byte = e.mem.u8(data.wrapping_add(index));
            e.call(ADD_BYTE, &args![this + 8, u32::from(byte)]);
            index += 1;
            if index as i32 >= e.mem.i32(block) {
                break;
            }
        }
    }
    e.mem.free(block);
}

// Typed from 00dd9600
pub fn the_allocator_form_passes_the_allocator_and_the_source(
    e: &mut Engine,
    this: u32,
    source: u32,
) {
    let block = ask_for_bytes(e, source);
    if e.mem.i32(block) > 0 {
        let mut index = 0u32;
        loop {
            let data = e.mem.u32(block + 4);
            let byte = e.mem.u8(data.wrapping_add(index));
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            e.call(
                ADD_BYTE_WITH_ALLOCATOR,
                &args![this + 8, allocator, u32::from(byte), source],
            );
            index += 1;
            if index as i32 >= e.mem.i32(block) {
                break;
            }
        }
    }
    e.mem.free(block);
}
