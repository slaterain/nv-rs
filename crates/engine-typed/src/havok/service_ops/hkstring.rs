use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00cb1160
pub fn allocates_length_plus_one_and_copies(e: &mut Engine, text: Ptr, allocator: u32) -> Ptr {
    let length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, text)
    );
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
        crate::havok::dispatch_ops::hkstring::hk_string_str_cpy(e, block, text)
    );
    block
}

// Typed from 00cb13c0
pub fn hk_string_str_free(e: &mut Engine, block: Ptr) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    // hkMemoryRouter +0x10: the allocator word.
    let allocator = e.mem.u32(router + 0x10);
    typed_call!(
        FAMILY,
        0x00cb_1190,
        crate::havok::dispatch_ops::hkstring::frees_through_the_router_with_swapped_arguments(
            e, block, allocator
        )
    );
}
