use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RECORD_SIZE: u32 = 0x6c;
const VTABLE_BASE: u32 = 0x0102_e388;
const VTABLE_MEDIATOR: u32 = 0x010d_7be4;
// Typed from 00dd5d90
pub fn the_destructor_frees_the_records_unless_they_are_not_owned(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_MEDIATOR);
    e.mem.set_u32(me + 0x14, 0);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x10);
    e.mem.set_u32(me + 0xc, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 8);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(RECORD_SIZE)],
        );
    }
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0x10, 0x8000_0000);
    e.mem.set_u32(me, VTABLE_BASE);
}
