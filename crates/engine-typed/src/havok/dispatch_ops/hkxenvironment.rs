use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENVIRONMENT_VTABLE: u32 = 0x010e_bab8;
const BASE_VTABLE: u32 = 0x0102_e388;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
// Typed from 00e3f230
pub fn hkx_environment_find_variable_by_name(e: &mut Engine, this: Ptr, name: u32) -> i32 {
    let base = this.addr();
    let mut index = 0i32;
    while index < e.mem.i32(base + 0xc) {
        let data = e.mem.u32(base + 8);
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

// Typed from 00e3f510
pub fn the_second_constructor_stores_its_vtable(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    e.mem.set_u32(this.addr(), ENVIRONMENT_VTABLE);
    this
}

// Typed from 00e3f820
pub fn hkx_environment_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let count = e.mem.i32(base + 0xc);
    let mut variable = e.mem.u32(base + 8);
    let mut left = count;
    while left > 0 {
        e.call(STRING_PTR_DESTRUCT, &args![variable.wrapping_add(4)]);
        e.call(STRING_PTR_DESTRUCT, &args![variable]);
        variable = variable.wrapping_add(8);
        left -= 1;
    }
    let capacity = e.mem.u32(base + 0x10);
    e.mem.set_u32(base + 0xc, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(base + 8);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(8)],
        );
    }
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0x10, 0x8000_0000);
    e.mem.set_u32(base, BASE_VTABLE);
}
