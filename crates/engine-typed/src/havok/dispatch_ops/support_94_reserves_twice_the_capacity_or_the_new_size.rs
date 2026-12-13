use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d62080
pub fn reserves_twice_the_capacity_or_the_new_size(
    e: &mut Engine,
    this: u32,
    text: u32,
    length: i32,
) {
    let mut length = length;
    if length < 0 {
        length = typed_call!(
            FAMILY,
            0x00cb_10d0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(text))
        );
    }
    let kept = e.mem.i32(this + 4).wrapping_sub(1);
    let last = kept.wrapping_add(length);
    let new_size = last.wrapping_add(1);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    let capacity = (e.mem.u32(this + 8) & 0x3fff_ffff) as i32;
    if capacity < new_size {
        let mut wanted = capacity.wrapping_add(capacity);
        if new_size >= wanted {
            wanted = new_size;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(this),
                wanted,
                1u32 as i32
            )
        );
    }
    let data = e.mem.u32(this);
    e.mem.set_u32(this + 4, new_size as u32);
    e.mem.set_u8(data.wrapping_add(last as u32), 0);
    let data = e.mem.u32(this);
    typed_call!(
        FAMILY,
        0x00d2_caa0,
        crate::havok::dispatch_ops::hkmemutil::hk_mem_util_mem_cpy(
            e,
            Ptr::new(data.wrapping_add(kept as u32)),
            Ptr::new(text),
            length as u32
        )
    );
}
