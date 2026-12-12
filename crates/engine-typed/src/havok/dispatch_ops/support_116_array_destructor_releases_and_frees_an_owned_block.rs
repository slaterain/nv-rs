use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn store_array_vtables(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010e_90e8);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_90dc);
    e.mem.set_u32(this.wrapping_add(0xc), 0x010e_90c8);
    e.mem.set_u32(this.wrapping_add(0x10), 0x010e_90bc);
    e.mem.set_u32(this.wrapping_add(0x14), 0x010e_90b0);
}
// Typed from 00e49f40
pub fn array_destructor_releases_and_frees_an_owned_block(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    store_array_vtables(e, this);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this.wrapping_add(0x34)) {
        let objects = e.mem.u32(this.wrapping_add(0x30));
        let object = e.mem.u32(objects.wrapping_add(4 * index));
        e.call(REMOVE_REFERENCE, &args![object]);
        index += 1;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let flags = e.mem.u32(this.wrapping_add(0x38));
    e.mem.set_u32(this.wrapping_add(0x34), 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(this.wrapping_add(0x30));
        e.vcall(
            allocator,
            0x10,
            &args![data, (flags & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(this.wrapping_add(0x30), 0);
    e.mem.set_u32(this.wrapping_add(0x38), 0x8000_0000);
    e.mem.set_u32(this.wrapping_add(0x14), 0x010c_3b8c);
    e.mem.set_u32(this.wrapping_add(0x10), 0x010c_3bac);
    e.mem.set_u32(this.wrapping_add(0xc), 0x010c_3b98);
    e.mem.set_u32(this.wrapping_add(8), 0x010c_3b80);
    e.mem.set_u32(this, 0x0102_e388);
}
