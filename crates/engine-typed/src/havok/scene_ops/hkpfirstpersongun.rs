use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DEFAULT_NAME: u32 = 0x0101_1584;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const STRING_FROM_TEXT: u32 = 0x00cb_0b80;
const VTABLE: u32 = 0x010e_c0e4;
const BASE_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00e463c0
pub fn hkp_first_person_gun_quit_gun(e: &mut Engine, this: Ptr, world: u32) -> u32 {
    e.vcall(this.addr(), 0x20, &args![world]).u32()
}

// Typed from 00e46660
pub fn hkp_first_person_gun_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me, VTABLE);
    e.mem.set_u8(me + 8, 0);
    e.call(STRING_FROM_TEXT, &args![me + 0xc, DEFAULT_NAME]);
    e.mem.set_u8(me + 0x10, 0x71);
    e.mem.set_u32(me + 0x14, 0);
    e.mem.set_u32(me + 0x18, 0);
    e.mem.set_u32(me + 0x1c, EMPTY_CAPACITY);
    this
}

// Typed from 00e466a0
pub fn flagged_constructor_clears_the_byte_only_with_a_flag(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE);
    typed_call!(
        FAMILY,
        0x00cb_0a70,
        crate::havok::dispatch_ops::hkstringptr::returns_this_and_changes_nothing(
            e,
            Ptr::new(me + 0xc),
            flag
        )
    );
    e.mem.set_u32(me + 0x14, 0);
    e.mem.set_u32(me + 0x18, 0);
    e.mem.set_u32(me + 0x1c, EMPTY_CAPACITY);
    if flag != 0 {
        e.mem.set_u8(me + 8, 0);
    }
    this
}

// Typed from 00e466e0
pub fn hkp_first_person_gun_destructor(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE);
    let mut index = 0u32;
    if e.mem.i32(me + 0x18) > 0 {
        loop {
            let listener = e.mem.u32(e.mem.u32(me + 0x14) + 4 * index);
            e.call(REMOVE_REFERENCE, &args![listener]);
            index += 1;
            if index as i32 >= e.mem.i32(me + 0x18) {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x1c);
    e.mem.set_u32(me + 0x18, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(me + 0x14);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) * 4]);
    }
    e.mem.set_u32(me + 0x14, 0);
    e.mem.set_u32(me + 0x1c, EMPTY_CAPACITY);
    typed_call!(
        FAMILY,
        0x00cb_0c00,
        crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(me + 0xc))
    );
    e.mem.set_u32(me, BASE_VTABLE);
}
