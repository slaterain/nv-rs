use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e3ec00
pub fn counts_every_node_below(e: &mut Engine, this: Ptr) -> u32 {
    visit_counts_every_node_below(e, this)
}

fn visit_counts_every_node_below(e: &mut Engine, this: Ptr) -> u32 {
    let this = this.addr();
    let mut total = e.mem.i32(this.wrapping_add(0x2c));
    if total <= 0 {
        return total as u32;
    }
    let mut index = 0u32;
    loop {
        let children = e.mem.u32(this.wrapping_add(0x28));
        let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
        let below = visit_counts_every_node_below(e, Ptr::new(child));
        index += 1;
        total = total.wrapping_add(below as i32);
        if (index as i32) >= e.mem.i32(this.wrapping_add(0x2c)) {
            break;
        }
    }
    total as u32
}

// Typed from 00e3ed00
pub fn path_to_a_node_stays_in_the_array(e: &mut Engine, this: Ptr, target: u32, path: u32) -> u32 {
    visit_path_to_a_node_stays_in_the_array(e, this, target, path)
}

fn visit_path_to_a_node_stays_in_the_array(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    path: u32,
) -> u32 {
    let this = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(path.wrapping_add(8)) & 0x3fff_ffff;
    if e.mem.u32(path.wrapping_add(4)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(path), 4u32 as i32)
        );
    }
    let size = e.mem.u32(path.wrapping_add(4));
    let data = e.mem.u32(path);
    e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), this);
    let size = e.mem.u32(path.wrapping_add(4));
    e.mem.set_u32(path.wrapping_add(4), size.wrapping_add(1));
    if this == target {
        return 0;
    }
    let mut result = 1;
    if e.mem.i32(this.wrapping_add(0x2c)) > 0 {
        let mut index = 0u32;
        loop {
            let children = e.mem.u32(this.wrapping_add(0x28));
            let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
            result = visit_path_to_a_node_stays_in_the_array(e, Ptr::new(child), target, path);
            if result == 0 {
                return 0;
            }
            index += 1;
            if (index as i32) >= e.mem.i32(this.wrapping_add(0x2c)) {
                break;
            }
        }
    }
    let size = e.mem.u32(path.wrapping_add(4));
    e.mem.set_u32(path.wrapping_add(4), size.wrapping_sub(1));
    result
}
