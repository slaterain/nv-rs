use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00d978d0
pub fn hk_kd_tree_reset(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    let at = this.addr();
    let info = cinfo.addr();
    e.mem.set_u32(at + 0xc, 0xffff_ffff);
    for lane in 0..4 {
        let first = e.mem.u32(info + 0x10 + 4 * lane);
        e.mem.set_u32(at + 0x30 + 4 * lane, first);
        let second = e.mem.u32(info + 0x20 + 4 * lane);
        e.mem.set_u32(at + 0x40 + 4 * lane, second);
    }
    let n = e.mem.u32(info);
    let doubled = if e.mem.u8(info + 5) != 0 {
        n.wrapping_add(n).wrapping_add(8)
    } else {
        n.wrapping_add(n)
    };
    e.mem.set_u32(at + 0x14, doubled);
    let divisor = i32::from(e.mem.u8(info + 4));
    let share = if divisor == 0 {
        0
    } else {
        (n as i32).wrapping_div(divisor)
    };
    e.mem.set_u32(at + 0x18, share as u32);
    typed_call!(
        FAMILY,
        0x00d9_7770,
        crate::havok::dispatch_ops::hkkdtree::hk_kd_tree_init_node_array(
            e,
            this,
            doubled.wrapping_add(share as u32) as i32
        )
    );
    let n = e.mem.u32(info);
    e.mem.set_u32(at + 0x10, n);
    let nodes = at + 0x1c;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(nodes + 8) & CAPACITY_MASK) as i32;
    if capacity < n as i32 {
        let mut wanted = capacity.wrapping_add(capacity);
        if (n as i32) >= wanted {
            wanted = n as i32;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(nodes),
                wanted,
                0x10u32 as i32
            )
        );
    }
    e.mem.set_u32(nodes + 4, n);
}
