use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RECORD_SIZE: u32 = 0x10;
fn chain_end(e: &Engine, start: u32) -> u32 {
    let mut link = start;
    loop {
        let next = e.mem.u32(link + 0xc);
        if next == 0 {
            return link;
        }
        link = next;
    }
}
// Typed from 00cb7550
pub fn hkp_all_cd_body_pair_collector_add_cd_body_pair(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
) {
    let array = this + 8;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                RECORD_SIZE as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let record = size
        .wrapping_mul(RECORD_SIZE)
        .wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    let first_root = chain_end(e, first);
    e.mem.set_u32(record, first_root);
    let first_word = e.mem.u32(first + 4);
    e.mem.set_u32(record + 4, first_word);
    let second_root = chain_end(e, second);
    e.mem.set_u32(record + 8, second_root);
    let second_word = e.mem.u32(second + 4);
    e.mem.set_u32(record + 0xc, second_word);
}
