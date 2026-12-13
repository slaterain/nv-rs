use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e3e760
pub fn destructor_frees_the_description_when_owned(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(base + 0x64);
    e.mem.set_u32(base + 0x60, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(base + 0x5c);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(12);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(base + 0x5c, 0);
    e.mem.set_u32(base + 0x64, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00df_d680,
        crate::havok::type_info_105::release_5_arrays(e, Ptr::new(base + 8))
    );
    e.mem.set_u32(base, BASE_VTABLE);
}
