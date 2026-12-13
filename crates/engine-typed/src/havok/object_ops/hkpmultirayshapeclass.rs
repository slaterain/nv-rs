use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const DONT_DEALLOCATE_FLAG: u32 = 0x8000_0000;
const RAYS: u32 = 0x10;
// Typed from 00dfd130
pub fn hkp_multi_ray_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let me = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + RAYS + 8);
    e.mem.set_u32(me + RAYS + 4, 0);
    if capacity & DONT_DEALLOCATE_FLAG == 0 {
        let data = e.mem.u32(me + RAYS);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK) << 5],
        );
    }
    e.mem.set_u32(me + RAYS, 0);
    e.mem.set_u32(me + RAYS + 8, DONT_DEALLOCATE_FLAG);
    e.mem.set_u32(me, BASE_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(me + 4));
        e.vcall(allocator, 8, &args![me, size]);
    }
    this
}
