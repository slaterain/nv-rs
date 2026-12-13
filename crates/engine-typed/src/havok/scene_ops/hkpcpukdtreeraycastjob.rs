use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COLLECTOR_VTABLE: u32 = 0x010e_c614;
const DESTROYED_VTABLE: u32 = 0x010d_4050;
// Typed from 00e4dd90
pub fn hk_kd_tree_cpu_broadphase_bundle_cast_collector_get_hit_fractions(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    if e.mem.u32(this.addr() + 0xc) == 0 {
        return;
    }
    for k in 0..4 {
        let context = e.mem.u32(this.addr() + 0xc);
        let hits = e.mem.u32(context + 0xc4);
        let fraction = x87_quiet_bits(e.mem.u32(hits + 0x60 * k + 0x10));
        e.mem.set_u32(out.addr() + 4 * k, fraction);
    }
}

// Typed from 00e4dde0
pub fn the_constructor_stores_the_vtable_and_zeroes_its_fields(e: &mut Engine, this: Ptr) -> Ptr {
    let this_addr = this.addr();
    e.mem.set_u32(this_addr, COLLECTOR_VTABLE);
    for offset in [0xc, 0x70, 0x74, 0x80, 0x84, 0x88, 0x8c] {
        e.mem.set_u32(this_addr + offset, 0);
    }
    this
}

// Typed from 00e4e3c0
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), DESTROYED_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![this, 0x90u32]);
    }
    this
}
