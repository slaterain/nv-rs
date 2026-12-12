use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEM_COPY: u32 = 0x00cb_1260;
const VTABLE_CODE: u32 = 0x0102_e368;
const VTABLE_GENERATOR: u32 = 0x010e_a5b4;
// Typed from 00e064f0
pub fn hkp_mopp_code_generator_compile_code(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    let used = e.mem.u32(me + 0xc);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let object = e.vcall(allocator, 4, &args![0x30u32]).u32();
    e.mem.set_u16(object + 4, 0x30);
    e.mem.set_u16(object + 6, 1);
    e.mem.set_u32(object, VTABLE_CODE);
    let bytes = object + 0x20;
    e.mem.set_u32(bytes, 0);
    e.mem.set_u32(bytes + 4, 0);
    e.mem.set_u32(bytes + 8, 0x8000_0000);
    for word in 0..4 {
        e.mem.set_u32(object + 0x10 + 4 * word, 0);
    }
    e.mem.set_u8(object + 0x2c, 2);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = (e.mem.u32(bytes + 8) & 0x3fff_ffff) as i32;
    if capacity < used as i32 {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(bytes),
                used as i32,
                1u32 as i32
            )
        );
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(bytes + 8) & 0x3fff_ffff) as i32;
    if capacity < used as i32 {
        let doubled = capacity.wrapping_add(capacity);
        let count = if (used as i32) < doubled {
            doubled as u32
        } else {
            used
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(bytes),
                count as i32,
                1u32 as i32
            )
        );
    }
    e.mem.set_u32(bytes + 4, used);
    let source = e
        .mem
        .u32(me + 0x10)
        .wrapping_sub(e.mem.u32(me + 0xc))
        .wrapping_add(e.mem.u32(me + 8));
    let data = e.mem.u32(bytes);
    e.call(MEM_COPY, &args![data, source, used]);
    let buffer = e.mem.u32(me + 0x10);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    typed_call!(
        FAMILY,
        0x00c8_56c0,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(e, allocator, buffer)
    );
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 8, used);
    Ptr::new(object)
}

// Typed from 00e065f0
pub fn hkp_mopp_code_generator_constructor(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me, VTABLE_GENERATOR);
    e.mem.set_u32(me + 0x14, 0);
    e.mem.set_u32(me + 0x18, 0);
    e.mem.set_u32(me + 0x1c, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let buffer = typed_call!(
        FAMILY,
        0x00c8_5690,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(e, allocator, size)
    );
    e.mem.set_u32(me + 8, size);
    e.mem.set_u32(me + 0x10, buffer);
    e.mem.set_u32(me + 0xc, 0);
    this
}
