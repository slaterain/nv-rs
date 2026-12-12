use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn release_havok_array(e: &mut Engine, array: u32, element: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    free_havok_array(e, allocator, array, element);
}
fn free_havok_array(e: &mut Engine, allocator: u32, array: u32, element: u32) {
    let flags = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if flags & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (flags & 0x3fff_ffff).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn stack_array_destruct(e: &mut Engine, this: u32) {
    let saved = e.mem.u32(this + 0xc);
    if saved == e.mem.u32(this) {
        e.mem.set_u32(this + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, saved);
    release_havok_array(e, this, 4);
}
// Typed from 00c7b0b0
pub fn empties_the_array_of_0xd0_byte_elements(e: &mut Engine, this: Ptr) {
    release_havok_array(e, this.addr(), 0xd0);
}

// Typed from 00c7b0f0
pub fn empties_the_array_of_4_byte_elements(e: &mut Engine, this: Ptr) {
    release_havok_array(e, this.addr(), 4);
}

// Typed from 00c7bf10
pub fn empties_the_array_of_8_byte_elements(e: &mut Engine, this: Ptr) {
    release_havok_array(e, this.addr(), 8);
}

// Typed from 00c7bf50
pub fn empties_the_array_of_2_byte_elements(e: &mut Engine, this: Ptr) {
    release_havok_array(e, this.addr(), 2);
}

// Typed from 00c7bf90
pub fn empties_the_array_of_0x30_byte_elements(e: &mut Engine, this: Ptr) {
    release_havok_array(e, this.addr(), 0x30);
}

// Typed from 00c7d480
pub fn releases_the_stack_array_and_restores_the_allocation_cursor(e: &mut Engine, this: Ptr) {
    stack_array_destruct(e, this.addr());
}

// Typed from 00c7d520
pub fn releases_the_stack_array_and_restores_the_allocation_cursor_ov2(e: &mut Engine, this: Ptr) {
    stack_array_destruct(e, this.addr());
}
