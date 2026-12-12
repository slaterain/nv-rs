use super::layouts::HkMapBase;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn hash(key_low: u32) -> u32 {
    (key_low >> 4).wrapping_mul(HASH_MULTIPLIER)
}
fn is_empty(low: u32, high: u32) -> bool {
    low & high == EMPTY
}
fn slot_address(e: &Engine, this: Ptr<HkMapBase>, slot: u32) -> u32 {
    e.get(this, HkMapBase::m_elem)
        .wrapping_add(slot.wrapping_mul(SLOT_SIZE))
}
const EMPTY: u32 = 0xffff_ffff;
const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
const SLOT_SIZE: u32 = 0x10;
// Typed from 00cb1bc0
pub fn hk_map_base_insert(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    key_low: u32,
    key_high: u32,
    value_low: u32,
    value_high: u32,
) {
    let count = (e.get(this, HkMapBase::m_numElems) & 0x7fff_ffff) as i32;
    let mask = e.get(this, HkMapBase::m_hashMod);
    if count.wrapping_add(count) > mask {
        let slots = mask.wrapping_add(mask).wrapping_add(2);
        typed_call!(
            FAMILY,
            0x00cb_1e70,
            crate::havok::link_ops::hkmap::hk_map_base_resize_table(
                e,
                this.cast(),
                allocator,
                slots
            )
        );
    }
    let mut slot = hash(key_low) & e.get(this, HkMapBase::m_hashMod) as u32;
    let mut added = 1u32;
    loop {
        let address = slot_address(e, this, slot);
        let (low, high) = (e.mem.u32(address), e.mem.u32(address + 4));
        if is_empty(low, high) {
            break;
        }
        if low == key_low && high == key_high {
            added = 0;
            break;
        }
        slot = slot.wrapping_add(1) & e.get(this, HkMapBase::m_hashMod) as u32;
    }
    let count_word = e.get(this, HkMapBase::m_numElems);
    e.set(this, HkMapBase::m_numElems, count_word.wrapping_add(added));
    let address = slot_address(e, this, slot);
    e.mem.set_u32(address, key_low);
    e.mem.set_u32(address + 4, key_high);
    e.mem.set_u32(address + 8, value_low);
    e.mem.set_u32(address + 0xc, value_high);
}
