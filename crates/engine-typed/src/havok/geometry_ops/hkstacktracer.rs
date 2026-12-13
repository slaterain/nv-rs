use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NODE_SIZE: u32 = 0x10;
fn clear_node(e: &mut Engine, node: u32) {
    if node != 0 {
        e.mem.set_u32(node, 0);
        e.mem.set_u32(node + 4, 0xffff_ffff);
        e.mem.set_u32(node + 8, 0xffff_ffff);
        e.mem.set_u32(node + 0xc, 0xffff_ffff);
    }
}
// Typed from 00da2bd0
pub fn hk_stack_tracer_call_tree_insert_call_stack(
    e: &mut Engine,
    this: Ptr,
    frames: u32,
    depth: i32,
) -> i32 {
    let tree = this.addr();
    if e.mem.u32(tree + 4) == 0 {
        let capacity = (e.mem.u32(tree + 8) & CAPACITY_MASK) as i32;
        let allocator = e.mem.u32(tree + 0xc);
        if capacity < 1 {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if doubled > 1 { doubled } else { 1 };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(tree),
                    wanted,
                    NODE_SIZE as i32
                )
            );
        }
        let size = e.mem.i32(tree + 4);
        let mut missing = 1i32.wrapping_sub(size);
        let data = e.mem.u32(tree);
        let mut at = (size as u32).wrapping_mul(NODE_SIZE).wrapping_add(data);
        while missing > 0 {
            clear_node(e, at);
            at = at.wrapping_add(NODE_SIZE);
            missing -= 1;
        }
        e.mem.set_u32(tree + 4, 1);
    }
    let mut counter = depth.wrapping_sub(1);
    let mut current: i32 = 0;
    if counter < 0 {
        return current;
    }
    loop {
        let frame = e
            .mem
            .u32(frames.wrapping_add((counter as u32).wrapping_mul(4)));
        let data = e.mem.u32(tree);
        let parent_offset = (current as u32).wrapping_shl(4);
        let mut child = e.mem.i32(parent_offset.wrapping_add(data).wrapping_add(8));
        let mut found = None;
        if child > 0 {
            loop {
                let node = (child as u32).wrapping_shl(4).wrapping_add(data);
                if e.mem.u32(node) == frame {
                    found = Some(child);
                    break;
                }
                child = e.mem.i32(node + 0xc);
                if child <= 0 {
                    break;
                }
            }
        }
        // A found child of -1 (not possible: it is above 0) would fall into the insertion.
        let last = if let Some(index) = found.filter(|index| *index != -1) {
            index
        } else {
            let size = e.mem.i32(tree + 4);
            let capacity = (e.mem.u32(tree + 8) & CAPACITY_MASK) as i32;
            if size == capacity {
                let allocator = e.mem.u32(tree + 0xc);
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(tree),
                        NODE_SIZE as i32
                    )
                );
            }
            let data = e.mem.u32(tree);
            let new_node = (e.mem.u32(tree + 4).wrapping_shl(4)).wrapping_add(data);
            clear_node(e, new_node);
            let new_index = e.mem.u32(tree + 4);
            let data = e.mem.u32(tree);
            let new_node = (new_index.wrapping_shl(4)).wrapping_add(data);
            e.mem.set_u32(tree + 4, new_index.wrapping_add(1));
            e.mem.set_u32(new_node, frame);
            e.mem.set_u32(new_node + 4, current as u32);
            let data = e.mem.u32(tree);
            let first_child = e.mem.u32(parent_offset.wrapping_add(data).wrapping_add(8));
            e.mem.set_u32(new_node + 0xc, first_child);
            let data = e.mem.u32(tree);
            e.mem
                .set_u32(parent_offset.wrapping_add(data).wrapping_add(8), new_index);
            new_index as i32
        };
        counter = counter.wrapping_sub(1);
        current = last;
        if counter < 0 {
            break last;
        }
    }
}
