use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn empty_array(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & NOT_OWNED == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d0b0d0
pub fn helper_constructor_and_destructors(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    empty_array(e, base + 0x2c, 12);
    empty_array(e, base + 0x20, 16);
    empty_array(e, base + 0x14, 12);
    e.mem.set_u32(base + 8, 0x010c_cf7c);
    e.mem.set_u32(base, 0x0102_e388);
}

// Typed from 00d0b180
pub fn helper_constructor_and_destructors_ov2(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 8, 0x010c_b1e4);
    e.mem.set_u32(base + 0xc, 0x010c_b1c4);
    e.mem.set_u32(base, 0x010c_d33c);
    e.mem.set_u32(base + 8, 0x010c_d31c);
    e.mem.set_u32(base + 0xc, 0x010c_d30c);
    e.mem.set_u32(base + 0x10, 1);
    typed_call!(FAMILY,0x00d9_e860, crate::havok::sdk::support_97_the_constructor_makes_three_empty_arrays::the_constructor_makes_three_empty_arrays(e, Ptr::new(base + 0x14)));
    this
}
