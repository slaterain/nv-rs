use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e06490
pub fn hkp_mopp_code_generator_resize(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let doubled = e.mem.u32(me + 8).wrapping_add(e.mem.u32(me + 8));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let fresh = typed_call!(
        FAMILY,
        0x00c8_5690,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(
            e, allocator, doubled
        )
    );
    let size = e.mem.u32(me + 8);
    typed_call!(
        FAMILY,
        0x00cb_1280,
        crate::havok::callback_ops::hkstring::hk_string_mem_set(
            e,
            Ptr::new(fresh),
            0xcdu32 as i32,
            size
        )
    );
    let size = e.mem.u32(me + 8);
    let old = e.mem.u32(me + 0x10);
    typed_call!(
        FAMILY,
        0x00cb_1260,
        crate::havok::callback_ops::hkstring::hk_string_mem_cpy(
            e,
            Ptr::new(size.wrapping_add(fresh)),
            Ptr::new(old),
            size
        )
    );
    let size = e.mem.u32(me + 8);
    let old = e.mem.u32(me + 0x10);
    e.mem.set_u32(me + 8, size.wrapping_add(size));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    typed_call!(
        FAMILY,
        0x00c8_56c0,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(e, allocator, old)
    );
    e.mem.set_u32(me + 0x10, fresh);
}
