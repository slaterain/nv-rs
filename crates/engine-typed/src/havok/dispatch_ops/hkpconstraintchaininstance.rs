use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CHAIN_INSTANCE_VTABLE: u32 = 0x010d_79e8;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00dd05c0
pub fn hkp_constraint_chain_instance_destructor(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.mem.set_u32(at, CHAIN_INSTANCE_VTABLE);
    let mut index = 0;
    while index < e.mem.i32(at + 0x3c) {
        let element = e.mem.u32(
            e.mem
                .u32(at + 0x38)
                .wrapping_add((index as u32).wrapping_mul(4)),
        );
        e.call(REMOVE_REFERENCE, &args![element]);
        index += 1;
    }
    let action = e.mem.u32(at + 0x44);
    e.call(REMOVE_REFERENCE, &args![action]);
    let allocator = memory_allocator(e);
    let flags = e.mem.u32(at + 0x40);
    e.mem.set_u32(at + 0x3c, 0);
    if flags as i32 >= 0 {
        let data = e.mem.u32(at + 0x38);
        e.vcall(
            allocator,
            0x10,
            &args![data, (flags & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(at + 0x38, 0);
    e.mem.set_u32(at + 0x40, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00cf_40b0,
        crate::havok::dispatch_ops::hkpconstraintinstance::destruct_instance(e, this)
    );
}
