use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00da6eb0
pub fn lists_the_indices_whose_bits_are_set(
    e: &mut Engine,
    input: Ptr,
    _unused_1: u32,
    data: u32,
    _unused_3: u32,
    state: u32,
) -> u32 {
    crate::havok::hkpworld_k::profile_record(e, 0x010d_50b8);
    let holder = e.mem.u32(input.addr().wrapping_add(4));
    let object = e.mem.u32(holder);
    let count = e.mem.i32(object.wrapping_add(0x1c));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let list = e.mem.u32(router);
    let reserved = ((count as u32).wrapping_mul(4).wrapping_add(0x83)) & 0xffff_ff80;
    e.mem.set_u32(router, reserved.wrapping_add(list));
    let mut found = 0u32;
    let mut mask = 1u32;
    let mut index = 0i32;
    while index < count {
        let wanted = if index as u32 >= 0x100 {
            true
        } else {
            let word = e.mem.u32(
                object
                    .wrapping_add((index as u32 >> 5) * 4)
                    .wrapping_add(0x50),
            );
            word & mask != 0
        };
        if wanted {
            e.mem.set_u32(list.wrapping_add(found * 4), index as u32);
            found += 1;
        }
        index += 1;
        mask = mask.rotate_left(1);
    }
    e.mem.set_u32(list.wrapping_add(found * 4), 0xffff_ffff);
    e.call(
        0x00da_4aa0,
        &args![data, input, object.wrapping_add(0x10), list, state],
    );
    crate::havok::hkpworld_k::profile_record(e, 0x010c_41f8);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, list);
    data.wrapping_add(0x10)
}
