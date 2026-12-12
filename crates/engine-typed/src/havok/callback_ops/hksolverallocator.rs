use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00d5ecc0
pub fn allocator(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    remove: i32,
    source: u32,
    insert: i32,
) {
    let array = this.addr();
    let size = e.mem.i32(array + 4);
    let tail = size.wrapping_sub(index).wrapping_sub(remove);
    let new_size = size.wrapping_sub(remove).wrapping_add(insert);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                8u32 as i32
            )
        );
    }
    let data = e.mem.u32(array);
    let bytes = tail.wrapping_mul(8);
    let from = data.wrapping_add((remove.wrapping_add(index) as u32).wrapping_mul(8));
    let to = data.wrapping_add((index.wrapping_add(insert) as u32).wrapping_mul(8));
    typed_call!(
        FAMILY,
        0x00d2_cc70,
        crate::havok::link_ops::hkmemutil::hk_mem_util_mem_move(e, to, from, bytes as u32)
    );
    let data = e.mem.u32(array);
    let mut at = data.wrapping_add((index as u32).wrapping_mul(8));
    if insert > 0 {
        let offset = source.wrapping_sub(at);
        for _ in 0..insert {
            if at != 0 {
                let first = e.mem.u32(at.wrapping_add(offset));
                e.mem.set_u32(at, first);
                let second = e.mem.u32(at.wrapping_add(offset).wrapping_add(4));
                e.mem.set_u32(at + 4, second);
            }
            at = at.wrapping_add(8);
        }
    }
    e.mem.set_i32(array + 4, new_size);
}
