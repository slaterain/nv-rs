use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;
fn group_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e5cce0
pub fn hkx_attribute_group_assign(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    e.call(STRING_PTR_ASSIGN, &args![this, other]);
    let array = this.addr() + 4;
    let allocator = group_allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < 0 {
        // The masked capacity is never negative: the exe's `JGE` always skips this.
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if doubled <= 0 { 0 } else { doubled };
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
    let size = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    let mut entry = data;
    let mut left = size;
    while left > 0 {
        let value = e.mem.u32(entry + 4);
        if value != 0 {
            e.call(REMOVE_REFERENCE, &args![value]);
        }
        e.mem.set_u32(entry + 4, 0);
        typed_call!(
            FAMILY,
            0x00cb_0c00,
            crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(entry))
        );
        entry = entry.wrapping_add(8);
        left -= 1;
    }
    let size = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    let mut missing = size.wrapping_neg();
    let mut at = data.wrapping_add((size as u32).wrapping_mul(8));
    while missing > 0 {
        if at != 0 {
            typed_call!(
                FAMILY,
                0x00e3_f8e0,
                crate::havok::sdk::hkxattribute::hkx_attribute_hkx_attribute(e, Ptr::new(at))
            );
        }
        at = at.wrapping_add(8);
        missing -= 1;
    }
    e.mem.set_u32(array + 4, 0);
    let other_size = e.mem.u32(other.addr() + 8);
    if other_size != 0 {
        let other_data = e.mem.u32(other.addr() + 4);
        let allocator = group_allocator(e);
        typed_call!(FAMILY,0x00e5_cec0, crate::havok::service_ops::hkxattributegroup::splice_with_room_does_not_reserve_and_the_insert_form_deletes_nothing(e, Ptr::new(array), allocator, 0i32, other_data, other_size as i32));
    }
    this
}
