use super::layouts::HkMapBase;
use engine_core::prelude::*;
const NOT_OWNED: u32 = 0x8000_0000;
const SLOT_SIZE: u32 = 0x10;
fn is_empty(low: u32, high: u32) -> bool {
    low & high == EMPTY
}
fn make_empty(e: &mut Engine, address: u32) {
    e.mem.set_u32(address, EMPTY);
    e.mem.set_u32(address + 4, EMPTY);
}
fn slot_address(e: &Engine, this: Ptr<HkMapBase>, slot: u32) -> u32 {
    e.get(this, HkMapBase::m_elem)
        .wrapping_add(slot.wrapping_mul(SLOT_SIZE))
}
const EMPTY: u32 = 0xffff_ffff;
// Typed from 00cb1e70
pub fn hk_map_base_resize_table(e: &mut Engine, this: Ptr<HkMapBase>, allocator: Ptr, slots: i32) {
    let slots = if slots > 8 { slots } else { 8 };
    let was_not_owned = e.get(this, HkMapBase::m_numElems) & NOT_OWNED;
    let old_storage = e.get(this, HkMapBase::m_elem);
    let old_slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    let storage = e
        .vcall(allocator.addr(), 4, &args![(slots as u32) << 4])
        .u32();
    e.set(this, HkMapBase::m_elem, storage);
    for slot in 0..slots as u32 {
        let address = slot_address(e, this, slot);
        make_empty(e, address);
    }
    e.set(this, HkMapBase::m_numElems, 0);
    e.set(this, HkMapBase::m_hashMod, slots.wrapping_sub(1));
    for old in 0..old_slots.max(0) as u32 {
        let address = old_storage.wrapping_add(old * SLOT_SIZE);
        let (low, high) = (e.mem.u32(address), e.mem.u32(address + 4));
        if !is_empty(low, high) {
            let value_low = e.mem.u32(address + 8);
            let value_high = e.mem.u32(address + 0xc);
            e.call(
                0x00cb_1bc0,
                &args![this, allocator, low, high, value_low, value_high],
            );
        }
    }
    if was_not_owned == 0 {
        let size = (old_slots as u32) << 4;
        e.vcall(allocator.addr(), 8, &args![old_storage, size]);
    }
}
