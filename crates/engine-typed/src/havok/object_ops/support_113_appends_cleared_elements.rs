use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;

// Typed from 00e3a1e0
pub fn appends_cleared_elements(e: &mut Engine, this: Ptr, count: i32) {
    let base = this.addr();
    e.mem.set_u32(base + 0xc, count as u32);
    e.mem.set_u32(base + 8, 0);
    if count <= 0 {
        return;
    }
    let array = base + 0x10;
    let mut index: i32 = 0;
    e.with_stack(0x20, |e, element| loop {
        typed_call!(
            FAMILY,
            0x00e3_9e50,
            crate::havok::sdk::support_113_clears_32_bytes::clears_32_bytes(e, element)
        );
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
        if e.mem.u32(array + 4) == capacity {
            let heap = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    Ptr::new(heap),
                    Ptr::new(array),
                    0x20u32 as i32
                )
            );
        }
        let slot = e
            .mem
            .u32(array + 4)
            .wrapping_shl(5)
            .wrapping_add(e.mem.u32(array));
        if slot != 0 {
            for word in 0..8u32 {
                let value = e.mem.u32(element.addr() + 4 * word);
                e.mem.set_u32(slot + 4 * word, value);
            }
        }
        let size = e.mem.u32(array + 4);
        e.mem.set_u32(array + 4, size.wrapping_add(1));
        index = index.wrapping_add(1);
        if index >= e.mem.u32(base + 0xc) as i32 {
            break;
        }
    });
}
