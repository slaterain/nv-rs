use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const HOLDER_VTABLE: u32 = 0x010e_310c;
fn holder_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e3eaa0
pub fn hkx_attribute_holder_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, HOLDER_VTABLE);
    let allocator = holder_allocator(e);
    let count = e.mem.i32(base + 0xc);
    let mut group = e.mem.u32(base + 8);
    let mut left = count;
    while left > 0 {
        typed_call!(
            FAMILY,
            0x00df_d840,
            crate::havok::dispatch_ops::hkxnodeclass::hkx_attribute_group_destructor(
                e,
                Ptr::new(group)
            )
        );
        group = group.wrapping_add(0x10);
        left -= 1;
    }
    let capacity = e.mem.u32(base + 0x10);
    e.mem.set_u32(base + 0xc, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(base + 8);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_shl(4)],
        );
    }
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0x10, 0x8000_0000);
    e.mem.set_u32(base, BASE_VTABLE);
}

// Typed from 00e5c490
pub fn the_name_search_ignores_case_and_the_flag_bit(e: &mut Engine, this: Ptr, name: u32) -> i32 {
    let base = this.addr();
    let mut index = 0i32;
    while index < e.mem.i32(base + 8) {
        let data = e.mem.u32(base + 4);
        let entry_name = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(8))) & 0xffff_fffe;
        if typed_call!(
            FAMILY,
            0x00cb_0fe0,
            crate::havok::sdk::hkstring::hk_string_str_casecmp(e, entry_name, name)
        ) as u32
            == 0
        {
            return index;
        }
        index += 1;
    }
    -1
}
