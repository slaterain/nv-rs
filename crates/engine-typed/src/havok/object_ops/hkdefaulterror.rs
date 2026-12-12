use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const MAP_CLEAR: u32 = 0x00cb_1a60;
const MAP_ERASE: u32 = 0x00cb_1fb0;
const MAP_INSERT: u32 = 0x00cb_1870;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
// Typed from 00d2b3b0
pub fn hk_default_error_is_enabled(e: &mut Engine, this: Ptr, out: Ptr, id: u32) -> Ptr {
    let value = e
        .call(MAP_GET_WITH_DEFAULT, &args![this.addr() + 8, id, 0u32])
        .u32();
    e.mem.set_u8(out.addr(), u8::from(value == 0));
    out
}

// Typed from 00d2b3d0
pub fn hk_default_error_enable_all(e: &mut Engine, this: Ptr) {
    e.call(MAP_CLEAR, &args![this.addr() + 8]);
}

// Typed from 00d2b5c0
pub fn hk_default_error_set_enabled(e: &mut Engine, this: Ptr, id: u32, enabled: u8) {
    let map = this.addr() + 8;
    if enabled != 0 {
        e.call(MAP_ERASE, &args![map, id]);
    } else {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.call(MAP_INSERT, &args![map, allocator, id, 1u32]);
    }
}

// Typed from 00d2b600
pub fn hk_default_error_section_begin(e: &mut Engine, this: Ptr, id: u32, _unused_1: u32) {
    let array = this.addr() + 0x14;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), id);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

// Typed from 00d2b640
pub fn construct_sets_up_the_handler(e: &mut Engine, this: Ptr, callback: u32, user: u32) -> Ptr {
    let handler = this.addr();
    e.mem.set_u16(handler + 6, 1);
    e.mem.set_u32(handler, 0x010c_e5d4);
    let map = handler + 8;
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.call(MAP_RESERVE, &args![map, allocator, 0u32]);
    e.mem.set_u32(handler + 0x14, 0);
    e.mem.set_u32(handler + 0x18, 0);
    e.mem.set_u32(handler + 0x1c, 0x8000_0000);
    e.mem.set_u32(handler + 0x24, user);
    e.mem.set_u32(handler + 0x20, callback);
    this
}
