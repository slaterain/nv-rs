use super::layouts::HkMapBase;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SLOT_SHIFT_32: u32 = 3;
fn slot_count_for(count: i32) -> i32 {
    let wanted = count.wrapping_add(count);
    let mut slots = 8i32;
    if wanted > slots {
        loop {
            slots = slots.wrapping_add(slots);
            if slots >= wanted {
                break;
            }
        }
    }
    slots
}
const EMPTY: u32 = 0xffff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;
fn find_key_word(e: &mut Engine, map: u32, key: u32, slot_shift: u32) -> u32 {
    let mask = e.mem.i32(map + 8);
    if mask > 0 {
        let slots = e.mem.u32(map);
        let mask = mask as u32;
        let mut slot = hash(key) & mask;
        let mut found = e.mem.u32(slots.wrapping_add(slot.wrapping_shl(slot_shift)));
        while found != EMPTY {
            if found == key {
                return slot;
            }
            slot = slot.wrapping_add(1) & mask;
            found = e.mem.u32(slots.wrapping_add(slot.wrapping_shl(slot_shift)));
        }
    }
    (mask as u32).wrapping_add(1)
}
fn hash(key_low: u32) -> u32 {
    (key_low >> 4).wrapping_mul(HASH_MULTIPLIER)
}
const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
fn remove_slot(e: &mut Engine, map: u32, index: u32, slot_shift: u32, value_words: u32) {
    let offset = |slot: u32| slot.wrapping_shl(slot_shift);
    let count = e.mem.u32(map + 4).wrapping_sub(1);
    e.mem.set_u32(map + 4, count);
    let slots = e.mem.u32(map);
    e.mem.set_u32(slots.wrapping_add(offset(index)), EMPTY);
    let slots = e.mem.u32(map);
    let mask = e.mem.u32(map + 8);

    let mut probe = mask.wrapping_add(index) & mask;
    if e.mem.u32(slots.wrapping_add(offset(probe))) != EMPTY {
        loop {
            probe = probe.wrapping_add(mask) & mask;
            if e.mem.u32(slots.wrapping_add(offset(probe))) == EMPTY {
                break;
            }
        }
    }
    let first_after = probe.wrapping_add(1) & mask;
    let mut hole = index;
    let mut current = index.wrapping_add(1) & mask;
    if e.mem.u32(slots.wrapping_add(offset(current))) == EMPTY {
        return;
    }
    loop {
        let slots = e.mem.u32(map);
        let key = e.mem.u32(slots.wrapping_add(offset(current)));
        let home = hash(key) & mask;
        let moves = (current < first_after || home <= hole)
            && (hole <= current || (home <= hole && current < home))
            && (home <= hole || first_after <= home);
        if moves {
            e.mem.set_u32(slots.wrapping_add(offset(hole)), key);
            let slots = e.mem.u32(map);
            for word in 1..=value_words {
                let value = e.mem.u32(slots.wrapping_add(offset(current)) + 4 * word);
                e.mem
                    .set_u32(slots.wrapping_add(offset(hole)) + 4 * word, value);
            }
            let slots = e.mem.u32(map);
            e.mem.set_u32(slots.wrapping_add(offset(current)), EMPTY);
            hole = current;
        }
        let mask = e.mem.u32(map + 8);
        current = current.wrapping_add(1) & mask;
        let slots = e.mem.u32(map);
        if e.mem.u32(slots.wrapping_add(offset(current))) == EMPTY {
            break;
        }
    }
}
const SLOT_SIZE: u32 = 0x10;
fn is_empty(low: u32, high: u32) -> bool {
    low & high == EMPTY
}
// Typed from 00cb17e0
pub fn hk_map_base_u32_get_mem_size(e: &mut Engine, this: Ptr<HkMapBase>) -> u32 {
    (e.get(this, HkMapBase::m_hashMod) as u32)
        .wrapping_mul(8)
        .wrapping_add(8)
}

// Typed from 00cb17f0
pub fn size_helpers(_e: &mut Engine, count: i32) -> u32 {
    (slot_count_for(count) as u32) << SLOT_SHIFT_32
}

// Typed from 00cb1830
pub fn hk_map_base_u32_construct(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    storage: u32,
    byte_size: u32,
) -> Ptr<HkMapBase> {
    let slots = byte_size >> 3;
    e.set(this, HkMapBase::m_hashMod, slots.wrapping_sub(1) as i32);
    e.set(this, HkMapBase::m_elem, storage);
    e.set(this, HkMapBase::m_numElems, NOT_OWNED);
    if (slots as i32) > 0 {
        for slot in 0..slots {
            let storage = e.get(this, HkMapBase::m_elem);
            e.mem
                .set_u32(storage.wrapping_add(slot.wrapping_mul(8)), EMPTY);
        }
    }
    this
}

// Typed from 00cb18f0
pub fn hk_map_base_u32_find_key(e: &mut Engine, this: Ptr<HkMapBase>, key: u32) -> u32 {
    find_key_word(e, this.addr(), key, SLOT_SHIFT_32)
}

// Typed from 00cb1930
pub fn hk_map_base_u32_get_with_default(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    key: u32,
    default: u32,
) -> u32 {
    let mask = e.get(this, HkMapBase::m_hashMod);
    if mask > 0 {
        let slots = e.get(this, HkMapBase::m_elem);
        let mask = mask as u32;
        let mut slot = hash(key) & mask;
        let mut found = e.mem.u32(slots.wrapping_add(slot.wrapping_mul(8)));
        while found != EMPTY {
            if found == key {
                return e.mem.u32(slots.wrapping_add(slot.wrapping_mul(8)) + 4);
            }
            slot = slot.wrapping_add(1) & mask;
            found = e.mem.u32(slots.wrapping_add(slot.wrapping_mul(8)));
        }
    }
    default
}

// Typed from 00cb1980
pub fn hk_map_base_u32_get(e: &mut Engine, this: Ptr<HkMapBase>, key: u32, out: Ptr) -> u32 {
    let slot = typed_call!(
        FAMILY,
        0x00cb_18f0,
        crate::havok::group_ops::hkmap::hk_map_base_u32_find_key(e, this.cast(), key)
    );
    if (slot as i32) <= e.get(this, HkMapBase::m_hashMod) {
        let slots = e.get(this, HkMapBase::m_elem);
        let value = e.mem.u32(slots.wrapping_add(slot.wrapping_mul(8)) + 4);
        e.mem.set_u32(out.addr(), value);
        return 0;
    }
    1
}

// Typed from 00cb19b0
pub fn hk_map_base_u32_remove(e: &mut Engine, this: Ptr<HkMapBase>, index: u32) {
    remove_slot(e, this.addr(), index, SLOT_SHIFT_32, 1);
}

// Typed from 00cb1a60
pub fn clear_empties_the_slots_and_keeps_the_ownership_flag(e: &mut Engine, this: Ptr<HkMapBase>) {
    let slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    let mut slot = 0i32;
    if slots > 0 {
        loop {
            let storage = e.get(this, HkMapBase::m_elem);
            e.mem
                .set_u32(storage.wrapping_add((slot as u32).wrapping_mul(8)), EMPTY);
            slot += 1;
            if slot >= slots {
                break;
            }
        }
    }
    let count_word = e.get(this, HkMapBase::m_numElems);
    e.set(this, HkMapBase::m_numElems, count_word & NOT_OWNED);
}

// Typed from 00cb1a90
pub fn hk_map_base_u32_clear_and_deallocate(e: &mut Engine, this: Ptr<HkMapBase>, allocator: Ptr) {
    typed_call!(
        FAMILY,
        0x00cb_1a60,
        crate::havok::group_ops::hkmap::clear_empties_the_slots_and_keeps_the_ownership_flag(
            e,
            this.cast()
        )
    );
    if e.get(this, HkMapBase::m_numElems) & NOT_OWNED == 0 {
        let bytes = typed_call!(
            FAMILY,
            0x00cb_17e0,
            crate::havok::group_ops::hkmap::hk_map_base_u32_get_mem_size(e, this.cast())
        );
        let storage = e.get(this, HkMapBase::m_elem);
        e.vcall(allocator.addr(), 8, &args![storage, bytes]);
    }
}

// Typed from 00cb1cb0
pub fn hk_map_base_u64_get_with_default(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    key_low: u32,
    key_high: u32,
    default_low: u32,
    default_high: u32,
) -> u64 {
    let mask = e.get(this, HkMapBase::m_hashMod);
    if mask > 0 {
        let slots = e.get(this, HkMapBase::m_elem);
        let mask = mask as u32;
        let mut slot = hash(key_low);
        loop {
            slot &= mask;
            let address = slots.wrapping_add(slot.wrapping_mul(SLOT_SIZE));
            let (low, high) = (e.mem.u32(address), e.mem.u32(address + 4));
            if is_empty(low, high) {
                break;
            }
            if low == key_low && high == key_high {
                let value_low = e.mem.u32(address + 8);
                let value_high = e.mem.u32(address + 0xc);
                return u64::from(value_low) | u64::from(value_high) << 32;
            }
            slot = slot.wrapping_add(1);
        }
    }
    u64::from(default_low) | u64::from(default_high) << 32
}

// Typed from 00cb1f40
pub fn hk_map_base_u32_find_or_insert_key(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    key: u32,
    value: u32,
) -> u32 {
    let count = (e.get(this, HkMapBase::m_numElems) & 0x7fff_ffff) as i32;
    let mask = e.get(this, HkMapBase::m_hashMod);
    if count.wrapping_add(count) > mask {
        let slots = mask.wrapping_add(mask).wrapping_add(2);
        e.call(0x00cb_1ac0, &args![this, allocator, slots]);
    }
    let mask = e.get(this, HkMapBase::m_hashMod) as u32;
    let slots = e.get(this, HkMapBase::m_elem);
    let mut slot = hash(key) & mask;
    if e.mem.u32(slots.wrapping_add(slot.wrapping_mul(8))) == key {
        return slot; // 00cb1f81 JZ 00cb1fa9 .. 00cb1fac RET 0xc: EAX is the home slot
    }
    loop {
        if e.mem.u32(slots.wrapping_add(slot.wrapping_mul(8))) == EMPTY {
            e.mem.set_u32(slots.wrapping_add(slot.wrapping_mul(8)), key);
            let slots = e.get(this, HkMapBase::m_elem);
            e.mem
                .set_u32(slots.wrapping_add(slot.wrapping_mul(8)) + 4, value);
            let count_word = e.get(this, HkMapBase::m_numElems);
            e.set(this, HkMapBase::m_numElems, count_word.wrapping_add(1));
            return slot; // 00cb1f99 .. 00cb1fac RET 0xc: EAX is still the slot
        }
        slot = slot.wrapping_add(1) & mask;
        if e.mem.u32(slots.wrapping_add(slot.wrapping_mul(8))) == key {
            return slot; // 00cb1f91 JNZ not taken .. 00cb1f96 RET 0xc: EAX is the slot
        }
    }
}

// Typed from 00cb1fb0
pub fn remove_by_key_answers_whether_the_key_was_there(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    key: u32,
) -> u32 {
    let slot = typed_call!(
        FAMILY,
        0x00cb_18f0,
        crate::havok::group_ops::hkmap::hk_map_base_u32_find_key(e, this.cast(), key)
    );
    if (slot as i32) <= e.get(this, HkMapBase::m_hashMod) {
        typed_call!(
            FAMILY,
            0x00cb_19b0,
            crate::havok::group_ops::hkmap::hk_map_base_u32_remove(e, this.cast(), slot)
        );
        return 0;
    }
    1
}

// Typed from 00cb1fe0
pub fn hk_map_base_u32_reserve(e: &mut Engine, this: Ptr<HkMapBase>, allocator: Ptr, count: i32) {
    e.call(0x00cb_1ac0, &args![this, allocator, slot_count_for(count)]);
}

// Typed from 00cb2000
pub fn the_64_bit_remove_by_key_and_reserve(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    key_low: u32,
    key_high: u32,
) -> u32 {
    let slot = e.call(0x00cb_1c60, &args![this, key_low, key_high]).u32();
    if (slot as i32) <= e.get(this, HkMapBase::m_hashMod) {
        typed_call!(
            FAMILY,
            0x00cb_1d20,
            crate::havok::dispatch_ops::hkmap::remove_moves_displaced_elements_back(
                e,
                this.cast(),
                slot
            )
        );
        return 0;
    }
    1
}

// Typed from 00cb2030
pub fn hk_map_base_u64_reserve(e: &mut Engine, this: Ptr<HkMapBase>, allocator: Ptr, count: i32) {
    typed_call!(
        FAMILY,
        0x00cb_1e70,
        crate::havok::link_ops::hkmap::hk_map_base_resize_table(
            e,
            this.cast(),
            allocator,
            slot_count_for(count)
        )
    );
}
