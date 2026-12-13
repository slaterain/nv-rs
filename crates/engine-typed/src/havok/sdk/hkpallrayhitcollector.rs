use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HIT_SIZE: u32 = 0x60;
// Typed from 00c85520
pub fn hkp_all_ray_hit_collector_add_ray_hit(
    e: &mut Engine,
    this: Ptr,
    cd_body: u32,
    hit_info: u32,
) {
    let hits = this.addr() + 0x10;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(hits + 8) & 0x3fff_ffff;
    if e.mem.u32(hits + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(hits),
                HIT_SIZE as i32
            )
        );
    }
    let size = e.mem.u32(hits + 4);
    let element = size.wrapping_mul(HIT_SIZE).wrapping_add(e.mem.u32(hits));
    if element != 0 {
        e.mem.set_u32(element + 0x10, 1.0f32.to_bits());
        e.mem.set_u32(element + 0x14, 0xffff_ffff);
        e.mem.set_u32(element + 0x40, 0);
        e.mem.set_u32(element + 0x20, 0xffff_ffff);
        e.mem.set_u32(element + 0x50, 0);
    }
    let size = e.mem.u32(hits + 4);
    e.mem.set_u32(hits + 4, size.wrapping_add(1));
    let record = size.wrapping_mul(HIT_SIZE).wrapping_add(e.mem.u32(hits));
    for lane in 0..4 {
        let word = e.mem.u32(hit_info + 4 * lane);
        e.mem.set_u32(record + 4 * lane, word);
    }
    let fraction = x87_quiet_bits(e.mem.u32(hit_info + 0x10));
    e.mem.set_u32(record + 0x10, fraction);
    for offset in [0x14, 0x18, 0x1c] {
        let word = e.mem.u32(hit_info + offset);
        e.mem.set_u32(record + offset, word);
    }
    typed_call!(
        FAMILY,
        0x00cf_0860,
        crate::havok::casts::shape_keys(e, Ptr::new(record + 0x20), 8u32 as i32, Ptr::new(cd_body))
    );
    let mut last = cd_body;
    let mut parent = e.mem.u32(cd_body + 0xc);
    while parent != 0 {
        last = parent;
        parent = e.mem.u32(last + 0xc);
    }
    e.mem.set_u32(record + 0x50, last);
}
