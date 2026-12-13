use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const STR_NCPY: u32 = 0x00cb_10b0;
// Typed from 00cb0a70
pub fn returns_this_and_changes_nothing(_e: &mut Engine, this: Ptr, _unused_0: u32) -> Ptr {
    this
}

// Typed from 00cb0aa0
pub fn str_dup(e: &mut Engine, edi: Ptr) -> Ptr {
    let length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, edi)
    );
    let allocator = allocator(e);
    let block = Ptr::new(typed_call!(
        FAMILY,
        0x00c8_5690,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(
            e,
            allocator,
            length.wrapping_add(1) as u32
        )
    ));
    typed_call!(
        FAMILY,
        0x00cb_1090,
        crate::havok::dispatch_ops::hkstring::hk_string_str_cpy(e, block, edi)
    );
    block
}

// Typed from 00cb0ad0
pub fn str_ndup(e: &mut Engine, eax: i32, ebx: Ptr) -> Ptr {
    let mut length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, ebx)
    );
    if length > eax {
        length = eax;
    }
    let allocator = allocator(e);
    let block = Ptr::new(typed_call!(
        FAMILY,
        0x00c8_5690,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(
            e,
            allocator,
            length.wrapping_add(1) as u32
        )
    ));
    e.call(STR_NCPY, &args![block, ebx, length]);
    e.mem.set_u8(block.addr().wrapping_add(length as u32), 0);
    block
}
