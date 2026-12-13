use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00db7a80
pub fn hk_version_util_recompute_class_member_offsets(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x14) == 0 {
        let classes = e.mem.u32(base + 0xc);
        let second = e.mem.u32(base + 0x10);
        e.call(0x00dc_1230, &args![classes, second]);
        e.mem.set_u32(base + 0x14, 1);
    }
}

// Typed from 00dc15a0
pub fn hk_version_util_copy_objects(e: &mut Engine, records: Ptr, offsets: Ptr, sink: Ptr) -> u32 {
    let count = e.mem.i32(records.addr() + 4);
    e.with_stack(0xc, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0xc);
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if count < doubled { doubled } else { count };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    wanted,
                    4u32 as i32
                )
            );
        }
        e.mem.set_u32(array + 4, count as u32);
        let mut index = 0i32;
        while index < e.mem.i32(records.addr() + 4) {
            let data = e.mem.u32(array);
            e.mem.set_u32(
                data.wrapping_add((index as u32).wrapping_mul(4)),
                index as u32,
            );
            index += 1;
        }
        let answer = typed_call!(
            FAMILY,
            0x00dc_12c0,
            crate::havok::service_ops::hkversionutil::copy_some_objects(
                e,
                Ptr::new(array),
                records,
                offsets,
                sink
            )
        );
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0xc);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
            );
        }
        answer
    })
}
