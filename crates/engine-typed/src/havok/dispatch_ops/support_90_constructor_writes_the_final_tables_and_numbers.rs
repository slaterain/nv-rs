use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00cf56f0
pub fn constructor_writes_the_final_tables_and_numbers(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0x0103_05a8);
    if flag != 0 {
        e.mem.set_u32(base + 0xc, 0);
    }
    e.mem.set_u32(base + 0x10, 0x010c_6fb0);
    e.mem.set_u32(base, 0x010c_c364);
    e.mem.set_u32(base + 0x10, 0x010c_c344);
    if flag != 0 {
        e.mem.set_u32(base + 0xc, 7);
        e.mem.set_u8(base + 0x15, 3);
    }
    e.mem.set_u32(base, 0x010c_c3d8);
    e.mem.set_u32(base + 0x10, 0x010c_c3b8);
    if flag != 0 {
        e.mem.set_u32(base + 0xc, 9);
        e.mem.set_u8(base + 0x15, 0);
    }
    this
}

// Typed from 00cf5750
pub fn destructor_releases_children_and_frees_the_array(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010c_c3d8);
    e.mem.set_u32(base + 0x10, 0x010c_c3b8);
    let mut index = 0;
    if e.mem.i32(base + 0x1c) > 0 {
        let mut offset = 0u32;
        loop {
            let data = e.mem.u32(base + 0x18);
            let shape = e.mem.u32(data.wrapping_add(offset));
            e.call(RELEASE_REFERENCE, &args![shape]);
            index += 1;
            offset = offset.wrapping_add(0x10);
            if index >= e.mem.i32(base + 0x1c) {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 0x20);
    e.mem.set_u32(base + 0x1c, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(base + 0x18);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 4]);
    }
    e.mem.set_u32(base + 0x18, 0);
    e.mem.set_u32(base + 0x20, 0x8000_0000);
    e.mem.set_u32(base + 0x10, 0x010c_6fb0);
    e.mem.set_u32(base, 0x0102_e388);
}

// Typed from 00cf5840
pub fn next_set_bit_walks_up_to_the_count(e: &mut Engine, this: Ptr, index: i32) -> i32 {
    let count = e.mem.i32(this.addr() + 0xc);
    let mut next = index.wrapping_add(1);
    while next < count {
        if next as u32 >= 0x100 {
            return next;
        }
        let word = e.mem.u32(this.addr() + 0x40 + (next as u32 >> 5) * 4);
        if word & (1u32 << (next & 0x1f)) != 0 {
            return next;
        }
        next += 1;
    }
    -1
}
