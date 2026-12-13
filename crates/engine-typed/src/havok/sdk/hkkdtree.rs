use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LARGEST_FLOAT: u32 = 0x0104_da48;
const LOWEST_FLOAT: u32 = 0x0104_e148;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;
// Typed from 00d976d0
pub fn hk_kd_tree_cinfo_hk_kd_tree_cinfo(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    let largest = e.mem.u32(LARGEST_FLOAT);
    e.mem.set_u32(at, 0xffff_ffff);
    e.mem.set_u8(at + 4, 2);
    e.mem.set_u8(at + 5, 1);
    for lane in 0..4 {
        e.mem.set_u32(at + 0x10 + 4 * lane, largest);
    }
    let lowest = e.mem.u32(LOWEST_FLOAT);
    for lane in 0..4 {
        e.mem.set_u32(at + 0x20 + 4 * lane, lowest);
    }
    this
}

// Typed from 00d97710
pub fn the_node_with_the_key_is_cleared(e: &mut Engine, this: Ptr, key: u32) {
    let count = e.mem.i32(this.addr() + 0x20);
    let mut node = e.mem.u32(this.addr() + 0x1c);
    let mut index = 0i32;
    while index < count {
        let low = u32::from(e.mem.u16(node + 6));
        let high = u32::from(e.mem.u16(node + 0xe));
        if low | high << 16 == key {
            for offset in [0, 2, 4] {
                e.mem.set_u16(node + offset, 0xffff);
            }
            for offset in [0xc, 0xa, 8] {
                e.mem.set_u16(node + offset, 0);
            }
            return;
        }
        index += 1;
        node = node.wrapping_add(0x10);
    }
}

// Typed from 00d97850
pub fn hk_kd_tree_destructor(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(at + 0x24);
    e.mem.set_u32(at + 0x20, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & CAPACITY_MASK) << 4;
        let data = e.mem.u32(at + 0x1c);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(at + 0x1c, 0);
    e.mem.set_u32(at + 0x24, NOT_OWNED);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(at + 8);
    e.mem.set_u32(at + 4, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(8);
        let data = e.mem.u32(at);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(at + 8, NOT_OWNED);
    e.mem.set_u32(at, 0);
}
