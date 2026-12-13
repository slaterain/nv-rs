use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CRT_VSNPRINTF: u32 = 0x00ec_ddf1;
const COPY_STRING: u32 = 0x00cb_1160;
const MEMORY_ROUTER_SIZE: u32 = 0x24;
// Typed from 00cb0f50
pub fn hk_string_vsnprintf(
    e: &mut Engine,
    destination: Ptr,
    count: u32,
    format: Ptr,
    arguments: u32,
) -> i32 {
    e.call(CRT_VSNPRINTF, &args![destination, count, format, arguments])
        .i32()
}

// Typed from 00cb0fa0
pub fn hk_string_str_cmp(e: &mut Engine, left: Ptr, right: Ptr) -> i32 {
    let mut a = left.addr();
    let mut b = right.addr();
    loop {
        let first = e.mem.u8(a);
        let other = e.mem.u8(b);
        if first != other {
            return if first < other { -1 } else { 1 };
        }
        if first == 0 {
            return 0;
        }
        let first = e.mem.u8(a.wrapping_add(1));
        let other = e.mem.u8(b.wrapping_add(1));
        if first != other {
            return if first < other { -1 } else { 1 };
        }
        a = a.wrapping_add(2);
        b = b.wrapping_add(2);
        if first == 0 {
            return 0;
        }
    }
}

// Typed from 00cb1090
pub fn hk_string_str_cpy(e: &mut Engine, destination: Ptr, source: Ptr) {
    let mut from = source.addr();
    let mut to = destination.addr();
    loop {
        let byte = e.mem.u8(from);
        e.mem.set_u8(to, byte);
        from = from.wrapping_add(1);
        to = to.wrapping_add(1);
        if byte == 0 {
            break;
        }
    }
}

// Typed from 00cb10d0
pub fn hk_string_str_len(e: &mut Engine, string: Ptr) -> i32 {
    let mut length = 0u32;
    while e.mem.u8(string.addr().wrapping_add(length)) != 0 {
        length = length.wrapping_add(1);
    }
    length as i32
}

// Typed from 00cb1190
pub fn frees_through_the_router_with_swapped_arguments(e: &mut Engine, block: Ptr, allocator: u32) {
    typed_call!(
        FAMILY,
        0x00c8_56c0,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(
            e,
            allocator,
            block.addr()
        )
    );
}

// Typed from 00cb1410
pub fn hk_string_str_dup(e: &mut Engine, text: u32) -> u32 {
    e.with_stack(MEMORY_ROUTER_SIZE, |e, router| {
        typed_call!(
            FAMILY,
            0x00c8_5770,
            crate::havok::sdk::hkmemoryrouter::hk_memory_router_hk_memory_router(e, router)
        );
        let thread_router =
            typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        // hkMemoryRouter +0x10: the allocator word `strDup` hands to the copy.
        let allocator = e.mem.u32(thread_router + 0x10);
        e.call(COPY_STRING, &args![text, allocator]).u32()
    })
}
