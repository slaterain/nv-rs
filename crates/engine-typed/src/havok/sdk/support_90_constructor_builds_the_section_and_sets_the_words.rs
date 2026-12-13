use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CRITICAL_SECTION_CONSTRUCT: u32 = 0x00cf_6da0;
const OBJECT_VTABLE: u32 = 0x010c_6334;
const SUB_OBJECT_INIT: u32 = 0x00cf_6d30;
const BASE_VTABLE: u32 = 0x0102_e388;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
// Typed from 00c90830
pub fn constructor_builds_the_section_and_sets_the_words(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base, OBJECT_VTABLE);
    e.mem.set_u16(base + 0x14, 0x8000);
    e.mem.set_u32(base + 0x10, 0xffff_fff1);
    e.call(CRITICAL_SECTION_CONSTRUCT, &args![base + 0x18, 4000u32]);
    e.mem.set_u32(base + 8, 1);
    e.call(SUB_OBJECT_INIT, &args![base + 0x10]);
    e.mem.set_u32(base + 0xc, 0);
    this
}

// Typed from 00c90880
pub fn destructor_deletes_the_section_and_frees_with_bit_zero(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let base = this.addr();
    e.call(DELETE_CRITICAL_SECTION, &args![base + 0x18]);
    e.mem.set_u32(base, BASE_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(base + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
