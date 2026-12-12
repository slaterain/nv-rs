use super::layouts::HkMapBase;
use engine_core::prelude::*;
const SMALL_SLOT_SIZE: u32 = 12;
fn hash(key_low: u32) -> u32 {
    (key_low >> 4).wrapping_mul(HASH_MULTIPLIER)
}
const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
const LARGE_SLOT_SIZE: u32 = 16;
// Typed from 00dc3600
pub fn the_small_map_inserts_looks_up_clears_and_resizes(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    key_low: u32,
    key_high: u32,
    value: u32,
) {
    let count = (e.get(this, HkMapBase::m_numElems) & 0x7fff_ffff) as i32;
    let hash_mod = e.get(this, HkMapBase::m_hashMod);
    if count.wrapping_add(count) > hash_mod {
        let slots = hash_mod.wrapping_add(hash_mod).wrapping_add(2);
        e.call(0x00dc_3bf0, &args![this, allocator, slots]);
    }
    let mask = e.get(this, HkMapBase::m_hashMod) as u32;
    let table = e.get(this, HkMapBase::m_elem);
    let mut slot = hash(key_low) & mask;
    let mut added = 1u32;
    loop {
        let address = table.wrapping_add(slot.wrapping_mul(SMALL_SLOT_SIZE));
        if e.mem.u32(address) == 0xffff_ffff {
            break;
        }
        if e.mem.u32(address) == key_low && e.mem.u32(address + 4) == key_high {
            added = 0;
            break;
        }
        slot = slot.wrapping_add(1) & mask;
    }
    let count_word = e.get(this, HkMapBase::m_numElems);
    e.set(this, HkMapBase::m_numElems, count_word.wrapping_add(added));
    let address = table.wrapping_add(slot.wrapping_mul(SMALL_SLOT_SIZE));
    e.mem.set_u32(address, key_low);
    e.mem.set_u32(address + 4, key_high);
    e.mem.set_u32(address + 8, value);
}

// Typed from 00dc3740
pub fn the_large_map_holds_two_value_words(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    key_low: u32,
    key_high: u32,
    value_low: u32,
    value_high: u32,
) {
    let count = (e.get(this, HkMapBase::m_numElems) & 0x7fff_ffff) as i32;
    let hash_mod = e.get(this, HkMapBase::m_hashMod);
    if count.wrapping_add(count) > hash_mod {
        let slots = hash_mod.wrapping_add(hash_mod).wrapping_add(2);
        e.call(0x00dc_39b0, &args![this, allocator, slots]);
    }
    let mask = e.get(this, HkMapBase::m_hashMod) as u32;
    let table = e.get(this, HkMapBase::m_elem);
    let mut slot = hash(key_low) & mask;
    let mut added = 1u32;
    loop {
        let address = table.wrapping_add(slot.wrapping_mul(LARGE_SLOT_SIZE));
        if e.mem.u32(address) == 0xffff_ffff {
            break;
        }
        if e.mem.u32(address) == key_low && e.mem.u32(address + 4) == key_high {
            added = 0;
            break;
        }
        slot = slot.wrapping_add(1) & mask;
    }
    let count_word = e.get(this, HkMapBase::m_numElems);
    e.set(this, HkMapBase::m_numElems, count_word.wrapping_add(added));
    let address = table.wrapping_add(slot.wrapping_mul(LARGE_SLOT_SIZE));
    e.mem.set_u32(address, key_low);
    e.mem.set_u32(address + 4, key_high);
    let table = e.get(this, HkMapBase::m_elem);
    let address = table.wrapping_add(slot.wrapping_mul(LARGE_SLOT_SIZE));
    e.mem.set_u32(address + 8, value_low);
    e.mem.set_u32(address + 0xc, value_high);
}
