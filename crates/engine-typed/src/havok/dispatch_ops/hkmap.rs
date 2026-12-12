use super::layouts::HkMapBase;
use engine_core::prelude::*;
fn hash(key_low: u32) -> u32 {
    (key_low >> 4).wrapping_mul(HASH_MULTIPLIER)
}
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
const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
const SLOT_SIZE: u32 = 0x10;
const NOT_OWNED: u32 = 0x8000_0000;
// Typed from 00cb1d20
pub fn remove_moves_displaced_elements_back(e: &mut Engine, this: Ptr<HkMapBase>, index: u32) {
    let count_word = e.get(this, HkMapBase::m_numElems);
    e.set(this, HkMapBase::m_numElems, count_word.wrapping_sub(1));
    let address = slot_address(e, this, index);
    make_empty(e, address);
    let mask = e.get(this, HkMapBase::m_hashMod) as u32;

    // The nearest empty slot before the hole, going backwards.
    let mut probe = mask.wrapping_add(index) & mask;
    loop {
        let address = slot_address(e, this, probe);
        if is_empty(e.mem.u32(address), e.mem.u32(address + 4)) {
            break;
        }
        probe = probe.wrapping_add(mask) & mask;
    }
    let first_after = probe.wrapping_add(1) & mask;

    let mut hole = index;
    let mut slot = index;
    loop {
        let mask = e.get(this, HkMapBase::m_hashMod) as u32;
        slot = slot.wrapping_add(1) & mask;
        let address = slot_address(e, this, slot);
        let (low, high) = (e.mem.u32(address), e.mem.u32(address + 4));
        if is_empty(low, high) {
            break;
        }
        let home = hash(low) & mask;
        // The three unsigned range tests of the exe, each of which keeps
        // the element where it is.
        let stays = (slot >= first_after && home > hole)
            || (slot < hole && (home > hole || home <= slot))
            || (home > hole && home < first_after);
        if !stays {
            let target = slot_address(e, this, hole);
            e.mem.set_u32(target, low);
            e.mem.set_u32(target + 4, high);
            let value_low = e.mem.u32(address + 8);
            let value_high = e.mem.u32(address + 0xc);
            e.mem.set_u32(target + 8, value_low);
            e.mem.set_u32(target + 0xc, value_high);
            make_empty(e, address);
            hole = slot;
        }
    }
}

// Typed from 00cb1e00
pub fn clear_keeps_only_the_not_owned_flag(e: &mut Engine, this: Ptr<HkMapBase>) {
    let slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    for slot in 0..slots.max(0) as u32 {
        let address = slot_address(e, this, slot);
        make_empty(e, address);
    }
    let count_word = e.get(this, HkMapBase::m_numElems);
    e.set(this, HkMapBase::m_numElems, count_word & NOT_OWNED);
}
