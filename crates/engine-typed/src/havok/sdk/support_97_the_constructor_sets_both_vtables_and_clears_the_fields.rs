use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE_FIRST: u32 = 0x010d_4094;
const VTABLE_FIRST_BASE: u32 = 0x010c_cfac;
const VTABLE_SECOND: u32 = 0x010d_4088;
const DESTROYED_VTABLE: u32 = 0x010c_cfa0;
// Typed from 00d9a040
pub fn the_constructor_sets_both_vtables_and_clears_the_fields(e: &mut Engine, this: Ptr) -> Ptr {
    let this = this.addr();
    e.mem.set_u32(this + 4, VTABLE_FIRST_BASE);
    e.mem.set_f32(this + 0x1c, 1.0);
    e.mem.set_u32(this, VTABLE_FIRST);
    e.mem.set_u32(this + 4, VTABLE_SECOND);
    for offset in [8u32, 0xc, 0x10, 0x14, 0x18] {
        e.mem.set_u32(this + offset, 0);
    }
    Ptr::new(this)
}

// Typed from 00d9a260
pub fn the_deleting_destructor_thunk_works_on_this_minus_4(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    let base = this.addr().wrapping_sub(4);
    e.mem.set_u32(base + 4, VTABLE_FIRST_BASE);
    e.mem.set_u32(base, DESTROYED_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![base, 0x20u32]);
    }
    base
}
