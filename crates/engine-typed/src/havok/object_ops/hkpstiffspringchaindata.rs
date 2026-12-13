use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00e3afb0
pub fn adding_a_link_to_a_full_array_grows_it_then_stores_both_pivots_and_the_distance(
    e: &mut Engine,
    this: Ptr,
    pivot_a: Ptr,
    pivot_b: Ptr,
    distance: f32,
) {
    let array = this.addr() + 0x18;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                0x30u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = size.wrapping_mul(0x30).wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    copy_vec(e, pivot_a.addr(), slot);
    copy_vec(e, pivot_b.addr(), slot + 0x10);
    e.mem.set_f32(slot + 0x20, x87_quiet(distance));
}
