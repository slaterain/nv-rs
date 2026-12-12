use super::layouts::{HkArrayBase, HkMapBase};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SMALL_SLOT_SIZE: u32 = 12;
fn copy_bytes(e: &mut Engine, destination: u32, source: u32, bytes: u32) {
    let data = e.mem.bytes(source, bytes);
    e.mem.write(destination, &data);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn router_allocator(e: &mut Engine, field: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + field)
}
// Typed from 00dc35e0
pub fn the_first_used_slot_is_found_from_the_start(e: &mut Engine, this: Ptr<HkMapBase>) -> i32 {
    let last = e.get(this, HkMapBase::m_hashMod);
    let mut index = 0i32;
    if last >= 0 {
        let table = e.get(this, HkMapBase::m_elem);
        loop {
            let slot = table.wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE));
            if e.mem.u32(slot) != 0xffff_ffff {
                break;
            }
            index += 1;
            if index > last {
                break;
            }
        }
    }
    index
}

// Typed from 00dc3710
pub fn a_matrix_copy_moves_64_bytes(e: &mut Engine, this: Ptr, source: Ptr) {
    copy_bytes(e, this.addr(), source.addr(), 0x40);
}

// Typed from 00dc3ce0
pub fn hk_packfile_data_add_chunk(e: &mut Engine, this: Ptr, pointer: u32, size: u32, kind: u32) {
    let chunks: Ptr<HkArrayBase> = Ptr::new(this.addr().wrapping_add(0x40));
    let allocator = router_allocator(e, 0x10);
    let count = e.get(chunks, HkArrayBase::m_size);
    let capacity = e.get(chunks, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK;
    if count as u32 == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), chunks.cast(), 0xcu32 as i32)
        );
    }
    let count = e.get(chunks, HkArrayBase::m_size);
    let data = e.get(chunks, HkArrayBase::m_data).addr();
    let record = data.wrapping_add((count as u32).wrapping_mul(12));
    if record != 0 {
        e.mem.set_u32(record, pointer);
        e.mem.set_u32(record + 4, size);
        e.mem.set_u32(record + 8, kind);
    }
    e.set(chunks, HkArrayBase::m_size, count.wrapping_add(1));
}
