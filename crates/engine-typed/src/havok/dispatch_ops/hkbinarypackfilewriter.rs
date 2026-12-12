use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const WRITER_VTABLE: u32 = 0x010d_65bc;
const HOST_ENDIAN_FLAG: u32 = 0x011b_7b89;
const NOT_OWNED: u32 = 0x8000_0000;
const PLATFORM_WRITER_CONSTRUCT: u32 = 0x00e0_2bb0;
const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
const PLATFORM_WRITER_DESTRUCT: u32 = 0x00e0_2c70;
const RELOCATION_INFO_DESTRUCT: u32 = 0x00e0_28e0;
fn release_owned(e: &mut Engine, allocator: u32, data: u32, capacity: u32, element: u32) {
    if capacity & NOT_OWNED == 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00dbc6e0
pub fn destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), WRITER_VTABLE);
    typed_call!(
        FAMILY,
        0x00db_df60,
        crate::havok::dispatch_ops::hkpackfilewriter::destruct_tears_down_every_member_in_order(
            e, this
        )
    );
}

// Typed from 00dbd720
pub fn section_array_bytes(e: &mut Engine, array: u32) -> u32 {
    e.mem.u32(array + 4).wrapping_mul(3) << 4
}

// Typed from 00dbd8a0
pub fn save_context_save_context(e: &mut Engine, this: Ptr, options: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, options);
    for array in [4u32, 0x10] {
        e.mem.set_u32(t + array, 0);
        e.mem.set_u32(t + array + 4, 0);
        e.mem.set_u32(t + array + 8, NOT_OWNED);
    }
    e.call(PLATFORM_WRITER_CONSTRUCT, &args![t + 0x20, options + 4]);
    e.call(
        STRING_MAP_CONSTRUCT,
        &args![t + 0x30, options & 0xffff_ff00],
    );
    e.mem.set_u32(t + 0x40, 0);
    e.mem.set_u32(t + 0x44, 0);
    e.mem.set_u32(t + 0x48, NOT_OWNED);
    let host = e.mem.u8(HOST_ENDIAN_FLAG);
    let file = e.mem.u8(options + 5);
    e.mem.set_u8(t + 0x4c, u8::from(host != file));
    this
}

// Typed from 00dbd910
pub fn save_context_destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let allocator = router_allocator(e);
    let count = e.mem.i32(t + 0x44);
    let mut element = e.mem.u32(t + 0x40);
    if count > 0 {
        for _ in 0..count {
            e.call(RELOCATION_INFO_DESTRUCT, &args![element]);
            element = element.wrapping_add(0x34);
        }
    }
    let capacity = e.mem.u32(t + 0x48);
    e.mem.set_u32(t + 0x44, 0);
    let data = e.mem.u32(t + 0x40);
    release_owned(e, allocator, data, capacity, 0x34);
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(t + 0x30))
    );
    e.mem.set_u32(t + 0x40, 0);
    e.mem.set_u32(t + 0x48, NOT_OWNED);
    e.call(PLATFORM_WRITER_DESTRUCT, &args![t + 0x20]);
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(t + 0x18);
    e.mem.set_u32(t + 0x14, 0);
    let data = e.mem.u32(t + 0x10);
    release_owned(e, allocator, data, capacity, 8);
    e.mem.set_u32(t + 0x10, 0);
    e.mem.set_u32(t + 0x18, NOT_OWNED);
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(t + 0xc);
    e.mem.set_u32(t + 8, 0);
    let data = e.mem.u32(t + 4);
    release_owned(e, allocator, data, capacity, 0x30);
    e.mem.set_u32(t + 0xc, NOT_OWNED);
    e.mem.set_u32(t + 4, 0);
}
