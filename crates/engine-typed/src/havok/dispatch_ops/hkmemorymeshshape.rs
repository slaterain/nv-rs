use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const RELEASE_OBJECT: u32 = 0x00c9_05b0;
const SHAPE_VTABLE: u32 = 0x010e_929c;
const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;
fn free_array(e: &mut Engine, this: Ptr, array: u32, element_shift: u32) {
    let base = this.addr() + array;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 8);
    e.mem.set_u32(base + 4, 0);
    if capacity & DONT_DEALLOCATE == 0 {
        let bytes = (capacity & CAPACITY_MASK) << element_shift;
        let data = e.mem.u32(base);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 8, DONT_DEALLOCATE);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const DONT_DEALLOCATE: u32 = 0x8000_0000;
// Typed from 00e4a460
pub fn hk_memory_mesh_shape_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let count = e.mem.i32(base + 0xc);
    e.mem.set_u32(base, SHAPE_VTABLE);
    if count > 0 {
        let mut offset = 0u32;
        for _ in 0..count {
            let section = e.mem.u32(base + 8).wrapping_add(offset);
            let first = e.mem.u32(section);
            e.call(RELEASE_OBJECT, &args![first]);
            let second = e.mem.u32(section + 4);
            if second != 0 {
                e.call(RELEASE_OBJECT, &args![second]);
            }
            offset = offset.wrapping_add(0x20);
        }
    }
    e.call(STRING_PTR_DESTRUCTOR, &args![base + 0x2c]);
    free_array(e, this, 0x20, 2);
    free_array(e, this, 0x14, 1);
    free_array(e, this, 8, 5);
    e.mem.set_u32(base, BASE_VTABLE);
}
