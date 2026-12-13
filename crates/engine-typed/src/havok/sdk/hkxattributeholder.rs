use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const GROUP_ASSIGN: u32 = 0x00e5_cce0;
const GROUP_DESTRUCT: u32 = 0x00df_d840;
const HOLDER_VTABLE: u32 = 0x010e_310c;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
fn holder_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e3e950
pub fn hkx_attribute_holder_hkx_attribute_holder(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base, HOLDER_VTABLE);
    let array = base + 8;
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let allocator = holder_allocator(e);
    let own_size = e.mem.i32(array + 4);
    let count = e.mem.i32(other.addr() + 0xc);
    let common = if count > own_size { own_size } else { count };
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                0x10u32 as i32
            )
        );
    }
    let mut extra = e
        .mem
        .u32(array)
        .wrapping_add((count as u32).wrapping_shl(4));
    let mut surplus = own_size.wrapping_sub(count);
    while surplus > 0 {
        e.call(GROUP_DESTRUCT, &args![extra]);
        extra = extra.wrapping_add(0x10);
        surplus -= 1;
    }
    let other_data = e.mem.u32(other.addr() + 8);
    let own_data = e.mem.u32(array);
    let mut at = own_data;
    let mut left = common;
    while left > 0 {
        let source = at.wrapping_add(other_data.wrapping_sub(own_data));
        e.call(GROUP_ASSIGN, &args![at, source]);
        at = at.wrapping_add(0x10);
        left -= 1;
    }
    let offset = (common as u32).wrapping_shl(4);
    let source_base = e.mem.u32(other.addr() + 8).wrapping_add(offset);
    let mut at = e.mem.u32(array).wrapping_add(offset);
    let mut left = count.wrapping_sub(common);
    let delta = source_base.wrapping_sub(at);
    while left > 0 {
        if at != 0 {
            e.call(STRING_PTR_CONSTRUCT, &args![at]);
            e.mem.set_u32(at + 4, 0);
            e.mem.set_u32(at + 8, 0);
            e.mem.set_u32(at + 0xc, 0x8000_0000);
            e.call(GROUP_ASSIGN, &args![at, at.wrapping_add(delta)]);
        }
        at = at.wrapping_add(0x10);
        left -= 1;
    }
    e.mem.set_u32(array + 4, count as u32);
    this
}
