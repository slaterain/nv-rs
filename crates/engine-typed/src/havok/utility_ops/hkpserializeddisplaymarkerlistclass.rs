use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const DERIVED_VTABLE: u32 = 0x010e_66fc;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00dff010
pub fn destructor_releases_the_objects_and_frees_an_owned_array(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.mem.set_u32(this, DERIVED_VTABLE);
    if e.mem.i32(this + 0xc) > 0 {
        let mut index: u32 = 0;
        loop {
            let object = e
                .mem
                .u32(e.mem.u32(this + 8).wrapping_add(index.wrapping_mul(4)));
            e.call(REMOVE_REFERENCE, &args![object]);
            index = index.wrapping_add(1);
            if index as i32 >= e.mem.i32(this + 0xc) {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(this + 0x10);
    e.mem.set_u32(this + 0xc, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(this + 8);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this + 0x10, 0x8000_0000);
    e.mem.set_u32(this, BASE_VTABLE);
}
