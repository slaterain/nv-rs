use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocate(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 4, &args![size]).u32()
}
fn deallocate(e: &mut Engine, block: u32, size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 8, &args![block, size]);
}
// Typed from 00e45460
pub fn hk_queue_hkp_rigid_body_p_set_capacity(e: &mut Engine, this: Ptr, capacity: i32) {
    let queue = this.addr();
    let current = e.mem.i32(queue + 4);
    if current >= capacity {
        return;
    }
    let doubled = current.wrapping_add(current);
    let capacity = if doubled < capacity {
        capacity
    } else {
        doubled
    };
    let block = allocate(e, (capacity as u32).wrapping_mul(4));
    let old = e.mem.u32(queue);
    if old != 0 {
        let count = e.mem.u32(queue + 0x10);
        if count != 0 {
            let tail = e.mem.i32(queue + 0xc);
            let head = e.mem.i32(queue + 8);
            let from = old.wrapping_add((head as u32).wrapping_mul(4));
            if tail > head {
                typed_call!(
                    FAMILY,
                    0x00cb_1260,
                    crate::havok::callback_ops::hkstring::hk_string_mem_cpy(
                        e,
                        Ptr::new(block),
                        Ptr::new(from),
                        count.wrapping_mul(4)
                    )
                );
            } else {
                let first = (e.mem.i32(queue + 4).wrapping_sub(head) as u32).wrapping_mul(4);
                typed_call!(
                    FAMILY,
                    0x00cb_1260,
                    crate::havok::callback_ops::hkstring::hk_string_mem_cpy(
                        e,
                        Ptr::new(block),
                        Ptr::new(from),
                        first
                    )
                );
                let start = e.mem.u32(queue);
                let second = (tail as u32).wrapping_mul(4);
                typed_call!(
                    FAMILY,
                    0x00cb_1260,
                    crate::havok::callback_ops::hkstring::hk_string_mem_cpy(
                        e,
                        Ptr::new(first.wrapping_add(block)),
                        Ptr::new(start),
                        second
                    )
                );
            }
        }
        e.mem.set_u32(queue + 8, 0);
        let count = e.mem.u32(queue + 0x10);
        e.mem.set_u32(queue + 0xc, count);
    }
    let old_capacity = e.mem.u32(queue + 4);
    if old_capacity != 0 {
        let data = e.mem.u32(queue);
        deallocate(e, data, old_capacity.wrapping_mul(4));
    }
    e.mem.set_u32(queue, block);
    e.mem.set_u32(queue + 4, capacity as u32);
}
