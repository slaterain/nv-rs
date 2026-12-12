use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d56e00
pub fn destroys_the_elements_and_frees_the_three_arrays(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, 0x010d_0ecc);
    e.mem.set_u32(me + 0x10, 0x010d_0ea8);
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(me + 0xd4);
    e.mem.set_u32(me + 0xd0, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0xcc);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(2);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(me + 0xcc, 0);
    e.mem.set_u32(me + 0xd4, 0x8000_0000);
    let allocator = heap_allocator(e);
    let count = e.mem.i32(me + 0xc4);
    let mut element = e.mem.u32(me + 0xc0);
    if count > 0 {
        for _ in 0..count {
            typed_call!(FAMILY,0x00d5_6800, crate::havok::sdk::hkpextendedmeshshape::releases_the_shapes_and_frees_an_owned_list(e, Ptr::new(element)));
            element = element.wrapping_add(0x40);
        }
    }
    let capacity = e.mem.u32(me + 0xc8);
    e.mem.set_u32(me + 0xc4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0xc0);
        let bytes = (capacity & 0x3fff_ffff) << 6;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(me + 0xc0, 0);
    e.mem.set_u32(me + 0xc8, 0x8000_0000);
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(me + 0xbc);
    e.mem.set_u32(me + 0xb8, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0xb4);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(3) << 5;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(me + 0xbc, 0x8000_0000);
    e.mem.set_u32(me + 0xb4, 0);
    e.mem.set_u32(me + 0x10, 0x010c_6fb0);
    e.mem.set_u32(me, 0x0102_e388);
}

// Typed from 00d56f10
pub fn without_build_only_writes_the_vtables(e: &mut Engine, this: Ptr, build: u32) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, 0x0103_05a8);
    if build != 0 {
        e.mem.set_u32(me + 0xc, 0);
    }
    e.mem.set_u32(me + 0x10, 0x010c_6fb0);
    e.mem.set_u32(me, 0x010c_c364);
    e.mem.set_u32(me + 0x10, 0x010c_c344);
    if build != 0 {
        e.mem.set_u32(me + 0xc, 7);
        e.mem.set_u8(me + 0x15, 3);
    }
    e.mem.set_u32(me, 0x010d_0ecc);
    e.mem.set_u32(me + 0x10, 0x010d_0ea8);
    if build == 0 {
        e.mem.set_u32(me + 0xc, 0xe);
        return this;
    }
    e.mem.set_u8(me + 0x15, 1);
    if e.mem.i32(me + 0xb8) > 0 {
        let mut offset = 0u32;
        let mut index = 0i32;
        loop {
            let data = e.mem.u32(me + 0xb4);
            let flag_at = offset.wrapping_add(data).wrapping_add(1);
            if e.mem.u8(flag_at) == 0 {
                e.mem.set_u8(flag_at, 1);
            }
            index += 1;
            offset = offset.wrapping_add(0x60);
            if index >= e.mem.i32(me + 0xb8) {
                break;
            }
        }
    }
    if e.mem.i32(me + 0xc4) > 0 {
        let mut offset = 0u32;
        let mut index = 0i32;
        loop {
            let data = e.mem.u32(me + 0xc0);
            let flag_at = offset.wrapping_add(data).wrapping_add(1);
            if e.mem.u8(flag_at) == 0 {
                e.mem.set_u8(flag_at, 1);
            }
            index += 1;
            offset = offset.wrapping_add(0x40);
            if index >= e.mem.i32(me + 0xc4) {
                break;
            }
        }
    }
    if e.mem.u32(me + 0xb8) == 1 {
        let element = e.mem.u32(me + 0xb4);
        let inline_storage = me + 0x20;
        for word in 0..0x18u32 {
            let value = e.mem.u32(element.wrapping_add(word * 4));
            e.mem.set_u32(inline_storage + word * 4, value);
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(me + 0xbc);
        e.mem.set_u32(me + 0xb8, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(me + 0xb4);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(3) << 5;
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(me + 0xbc, 0x8000_0000);
        e.mem.set_u32(me + 0xb4, inline_storage);
        e.mem.set_u32(me + 0xb8, 1);
        e.mem.set_u32(me + 0xbc, 0x8000_0001);
    }
    let marker = e.mem.u32(me + 0xe0);
    e.mem.set_u32(me + 0xc, 0xe);
    if marker == 0xffff_ffff {
        e.mem.set_u32(me + 0xe0, 0x8000_0000);
    }
    this
}
