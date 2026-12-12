use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_RAY_HIT_HOOK: u32 = 0x0126_ec04;
// Typed from 00df8960
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), 0x0101_e594);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![this, 0x1cu32]);
    }
    this
}

// Typed from 00df8990
pub fn hkp_fixed_buffer_ray_hit_collector_add_ray_hit(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
) -> u32 {
    let target: u32 = e.global(ADD_RAY_HIT_HOOK);
    e.call(target, &args![first, second, this]).u32()
}
