use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CLEANUP_ENTRIES: u32 = 0x00da_42b0;
const INVALIDATE_ENTRIES: u32 = 0x00da_3510;
const WARP_ENTRIES: u32 = 0x00da_35f0;
const BASE_VTABLE: u32 = 0x0102_e388;
// Typed from 00d36820
pub fn hkp_list_agent_cleanup(e: &mut Engine, this: Ptr, owner: u32) {
    let second = e.mem.u32(this.addr() + 8);
    let first = e.mem.u32(this.addr() + 0xc);
    e.call(
        CLEANUP_ENTRIES,
        &args![this.addr() + 0x10, first, second, owner],
    );
    e.vcall(this.addr(), 0, &args![1u32]);
}

// Typed from 00d36850
pub fn hkp_list_agent_invalidate_tim(e: &mut Engine, this: Ptr, word: u32) {
    e.call(INVALIDATE_ENTRIES, &args![this.addr() + 0x10, word]);
}

// Typed from 00d36870
pub fn hkp_list_agent_warp_time(e: &mut Engine, this: Ptr, from: f32, to: f32, word: u32) {
    e.call(
        WARP_ENTRIES,
        &args![this.addr() + 0x10, x87_quiet(from), x87_quiet(to), word],
    );
}

// Typed from 00d36f50
pub fn hkp_list_agent_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let me = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x18);
    e.mem.set_u32(me + 0x14, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0x10);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 2]);
    }
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me + 0x18, 0x8000_0000);
    e.mem.set_u32(me, BASE_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(me + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
