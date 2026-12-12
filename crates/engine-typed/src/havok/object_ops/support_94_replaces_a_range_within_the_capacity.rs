use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const MEM_MOVE: u32 = 0x00d2_cc70;
// Typed from 00d625a0
pub fn replaces_a_range_within_the_capacity(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    start: i32,
    removed: i32,
    inserted: u32,
    inserted_count: i32,
) {
    let at = this.addr();
    let size = e.mem.i32(at.wrapping_add(4));
    let tail = size.wrapping_sub(start).wrapping_sub(removed);
    let new_size = size.wrapping_sub(removed).wrapping_add(inserted_count);
    let capacity = (e.mem.u32(at.wrapping_add(8)) & CAPACITY_MASK) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = doubled.max(new_size);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), this, wanted, 1u32 as i32)
        );
    }
    let data = e.mem.u32(at).wrapping_add(start as u32);
    e.call(
        MEM_MOVE,
        &args![
            data.wrapping_add(inserted_count as u32),
            data.wrapping_add(removed as u32),
            tail
        ],
    );
    let target = e.mem.u32(at).wrapping_add(start as u32);
    if inserted_count > 0 {
        for index in 0..inserted_count as u32 {
            let byte = e.mem.u8(inserted.wrapping_add(index));
            e.mem.set_u8(target.wrapping_add(index), byte);
        }
    }
    e.mem.set_u32(at.wrapping_add(4), new_size as u32);
}
