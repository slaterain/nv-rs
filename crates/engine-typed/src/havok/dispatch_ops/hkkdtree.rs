use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00d97770
pub fn hk_kd_tree_init_node_array(e: &mut Engine, this: Ptr, count: i32) {
    let at = this.addr();
    let count = if count <= 2 { 2 } else { count };
    if e.mem.i32(at + 4) < count {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(at + 8) & CAPACITY_MASK) as i32;
        if capacity < count {
            let mut wanted = capacity.wrapping_add(capacity);
            if count >= wanted {
                wanted = count;
            }
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(at),
                    wanted,
                    8u32 as i32
                )
            );
        }
        let size = e.mem.u32(at + 4);
        let data = e.mem.u32(at);
        let mut entry = data.wrapping_add(size.wrapping_mul(8));
        let mut missing = count.wrapping_sub(size as i32);
        if missing > 0 {
            loop {
                if entry != 0 {
                    e.mem.set_u32(entry, 0x7fff_ffff);
                    e.mem.set_u32(entry + 4, 0);
                }
                entry = entry.wrapping_add(8);
                missing = missing.wrapping_sub(1);
                if missing == 0 {
                    break;
                }
            }
        }
        e.mem.set_u32(at + 4, count as u32);
    }
    let first = e.mem.u32(at);
    if first != 0 {
        e.mem.set_u32(first, 0x7fff_ffff);
        e.mem.set_u32(first + 4, 0);
    }
    let first = e.mem.u32(at);
    e.mem.set_u32(first, 0x7fff_ffff);
    let first = e.mem.u32(at);
    e.mem.set_u32(first + 8, 0x7fff_ffff);
}
