use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AGENT_VTABLE: u32 = 0x010c_edd4;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d376b0
pub fn the_constructor_makes_an_id_per_ray_and_grows_the_array_when_needed(
    e: &mut Engine,
    this: Ptr,
    body: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    owner: u32,
) -> Ptr {
    let t = this.addr();
    let array = t + 0xc;
    e.mem.set_u32(t + 8, owner);
    e.mem.set_u32(t, AGENT_VTABLE);
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u32(array, array + 0xc);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0004);
    let shape = e.mem.u32(body.addr());
    let count = e.mem.u32(shape + 0x14) as i32;
    let heap = allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_mul(2);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(heap), Ptr::new(array), wanted, 2u32 as i32)
        );
    }
    e.mem.set_u32(array + 4, count as u32);
    for i in 0..count.max(0) as u32 {
        let data = e.mem.u32(array);
        e.mem.set_u16(data + 2 * i, 0xffff);
    }
    this
}
