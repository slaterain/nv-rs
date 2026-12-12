use super::layouts::HkMapBase;
use engine_core::prelude::*;
const NOT_OWNED: u32 = 0x8000_0000;
fn make_empty(e: &mut Engine, address: u32) {
    e.mem.set_u32(address, EMPTY);
    e.mem.set_u32(address + 4, EMPTY);
}
fn slot_address(e: &Engine, this: Ptr<HkMapBase>, slot: u32) -> u32 {
    e.get(this, HkMapBase::m_elem)
        .wrapping_add(slot.wrapping_mul(SLOT_SIZE))
}
const EMPTY: u32 = 0xffff_ffff;
const SLOT_SIZE: u32 = 0x10;
// Typed from 00cb1b80
pub fn buffer_setup_marks_every_slot_empty(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    storage: u32,
    byte_size: u32,
) {
    let slots = byte_size >> 4;
    e.set(this, HkMapBase::m_elem, storage);
    e.set(this, HkMapBase::m_numElems, NOT_OWNED);
    e.set(this, HkMapBase::m_hashMod, slots.wrapping_sub(1) as i32);
    for slot in 0..slots {
        let address = slot_address(e, this, slot);
        make_empty(e, address);
    }
}
