use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn deleting_with_free(e: &mut Engine, this: Ptr, flags: u8, vtable: u32) -> Ptr {
    e.mem.set_u32(this.addr(), vtable);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}
const FREE: u32 = 0x0040_1030;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d08330
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    deleting_with_free(e, this, flags, 0x010c_cf7c)
}

// Typed from 00d08350
pub fn deleting_destructor_ov2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    deleting_with_free(e, this, flags, 0x010c_cf8c)
}

// Typed from 00d0a130
pub fn deleting_destructor_ov3(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    deleting_with_free(e, this, flags, 0x010c_cfa0)
}

// Typed from 00d0a150
pub fn deleting_destructor_ov4(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    deleting_with_free(e, this, flags, 0x010c_cfac)
}

// Typed from 00d0a170
pub fn deleting_destructor_ov5(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), 0x010c_cf8c);
    if flags & 1 != 0 {
        let allocator = router_allocator(e);
        e.vcall(allocator, 8, &args![this, 0x18u32]);
    }
    this
}
