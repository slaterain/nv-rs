use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn release_array(e: &mut Engine, array: u32, bytes: impl Fn(u32) -> u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if NOT_OWNED & capacity == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, bytes(capacity & CAPACITY_MASK)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;
// Typed from 00cdb6f0
pub fn release_ragdoll_arrays(e: &mut Engine, this: Ptr) {
    let controller = this.addr();
    let instance = e.mem.u32(controller + 0x38);
    e.call(REMOVE_REFERENCE, &args![instance]);
    release_array(e, controller + 0x3c, |capacity| capacity.wrapping_mul(2));
    release_array(e, controller + 0x2c, |capacity| capacity.wrapping_shl(6));
    release_array(e, controller + 0xc, |capacity| capacity.wrapping_mul(4));
    release_array(e, controller, |capacity| capacity.wrapping_mul(0x30));
}
