use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONTACTS: u32 = 0x44;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SYSTEM_BASE_DESTRUCT: u32 = 0x00d0_6640;
const VTABLE: u32 = 0x010d_07f4;
// Typed from 00dcecc0
pub fn hkp_physics_system_with_contacts_destruct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let count = e.mem.i32(me + CONTACTS + 4);
    e.mem.set_u32(me, VTABLE);
    for index in 0..count.max(0) as u32 {
        let object = e.mem.u32(e.mem.u32(me + CONTACTS) + index * 4);
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + CONTACTS + 8);
    e.mem.set_u32(me + CONTACTS + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + CONTACTS);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(me + CONTACTS, 0);
    e.mem.set_u32(me + CONTACTS + 8, 0x8000_0000);
    e.call(SYSTEM_BASE_DESTRUCT, &args![this]);
}
