use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEMORY_ROUTER_SIZE: u32 = 0x24;
// Typed from 00cb11b0
pub fn cuts_the_copy_to_the_limit_and_terminates_it(
    e: &mut Engine,
    text: Ptr,
    limit: i32,
    allocator: u32,
) -> Ptr {
    let mut length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, text)
    );
    if length > limit {
        length = limit;
    }
    let block = Ptr::new(typed_call!(
        FAMILY,
        0x00c8_5690,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(
            e,
            allocator,
            length.wrapping_add(1) as u32
        )
    ));
    e.call(0x00cb_10b0, &args![block, text, length as u32])
        .ptr::<()>();
    e.mem.set_u8(block.addr().wrapping_add(length as u32), 0);
    block
}

// Typed from 00cb13e0
pub fn copies_with_the_thread_routers_allocator(e: &mut Engine, text: Ptr, limit: i32) -> Ptr {
    e.with_stack(MEMORY_ROUTER_SIZE, |e, router| {
        typed_call!(
            FAMILY,
            0x00c8_5770,
            crate::havok::sdk::hkmemoryrouter::hk_memory_router_hk_memory_router(e, router)
        );
        let thread_router =
            typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        // hkMemoryRouter +0x10: the allocator word.
        let allocator = e.mem.u32(thread_router + 0x10);
        typed_call!(
            FAMILY,
            0x00cb_11b0,
            crate::havok::link_ops::hkstring::cuts_the_copy_to_the_limit_and_terminates_it(
                e, text, limit, allocator
            )
        )
        .cast::<()>()
    })
}
