use super::layouts::HkMapBase;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SMALL_SLOT_SIZE: u32 = 12;
fn hash(key_low: u32) -> u32 {
    (key_low >> 4).wrapping_mul(HASH_MULTIPLIER)
}
const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
const NOT_OWNED: u32 = 0x8000_0000;
const LARGE_SLOT_SIZE: u32 = 16;
// Typed from 00dc36b0
pub fn hk_map_base_get_with_default(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    key_low: u32,
    key_high: u32,
    default: u32,
) -> u32 {
    let mask = e.get(this, HkMapBase::m_hashMod);
    if mask > 0 {
        let table = e.get(this, HkMapBase::m_elem);
        let mask = mask as u32;
        let mut slot = hash(key_low) & mask;
        loop {
            let address = table.wrapping_add(slot.wrapping_mul(SMALL_SLOT_SIZE));
            if e.mem.u32(address) == 0xffff_ffff {
                break;
            }
            if e.mem.u32(address) == key_low && e.mem.u32(address + 4) == key_high {
                return e.mem.u32(address + 8);
            }
            slot = slot.wrapping_add(1) & mask;
        }
    }
    default
}

// Typed from 00dc38f0
pub fn the_small_map_inserts_looks_up_clears_and_resizes(e: &mut Engine, this: Ptr<HkMapBase>) {
    let slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    let mut offset = 0u32;
    for _ in 0..slots.max(0) {
        let table = e.get(this, HkMapBase::m_elem);
        e.mem.set_u32(table.wrapping_add(offset), 0xffff_ffff);
        offset = offset.wrapping_add(SMALL_SLOT_SIZE);
    }
    let count_word = e.get(this, HkMapBase::m_numElems);
    e.set(this, HkMapBase::m_numElems, count_word & NOT_OWNED);
}

// Typed from 00dc3920
pub fn hk_map_base_find_key(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    key_low: u32,
    key_high: u32,
) -> u32 {
    let mask = e.get(this, HkMapBase::m_hashMod);
    if mask > 0 {
        let table = e.get(this, HkMapBase::m_elem);
        let mask = mask as u32;
        let mut slot = hash(key_low) & mask;
        loop {
            let address = table.wrapping_add(slot.wrapping_mul(LARGE_SLOT_SIZE));
            if e.mem.u32(address) == 0xffff_ffff {
                break;
            }
            if e.mem.u32(address) == key_low && e.mem.u32(address + 4) == key_high {
                return slot;
            }
            slot = slot.wrapping_add(1) & mask;
        }
    }
    (mask as u32).wrapping_add(1)
}

// Typed from 00dc3980
pub fn the_large_map_holds_two_value_words(e: &mut Engine, this: Ptr<HkMapBase>) {
    let slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    let mut offset = 0u32;
    for _ in 0..slots.max(0) {
        let table = e.get(this, HkMapBase::m_elem);
        e.mem.set_u32(table.wrapping_add(offset), 0xffff_ffff);
        offset = offset.wrapping_add(LARGE_SLOT_SIZE);
    }
    let count_word = e.get(this, HkMapBase::m_numElems);
    e.set(this, HkMapBase::m_numElems, count_word & NOT_OWNED);
}

// Typed from 00dc39b0
pub fn the_large_map_resizes_by_the_requested_count(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    slots: i32,
) {
    let slots = if slots > 8 { slots } else { 8 };
    let flags = e.get(this, HkMapBase::m_numElems) & NOT_OWNED;
    let old_table = e.get(this, HkMapBase::m_elem);
    let old_slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    let bytes = (slots as u32).wrapping_mul(LARGE_SLOT_SIZE);
    let table = e.vcall(allocator.addr(), 4, &args![bytes]).u32();
    e.set(this, HkMapBase::m_elem, table);
    for index in 0..slots as u32 {
        let table = e.get(this, HkMapBase::m_elem);
        e.mem.set_u32(
            table.wrapping_add(index.wrapping_mul(LARGE_SLOT_SIZE)),
            0xffff_ffff,
        );
    }
    e.set(this, HkMapBase::m_numElems, 0);
    e.set(this, HkMapBase::m_hashMod, slots.wrapping_sub(1));
    for index in 0..old_slots.max(0) as u32 {
        let slot = old_table.wrapping_add(index.wrapping_mul(LARGE_SLOT_SIZE));
        if e.mem.u32(slot) != 0xffff_ffff {
            let words = (
                e.mem.u32(slot),
                e.mem.u32(slot + 4),
                e.mem.u32(slot + 8),
                e.mem.u32(slot + 0xc),
            );
            typed_call!(
                FAMILY,
                0x00dc_3740,
                crate::havok::link_ops::hkdataobjectutil::the_large_map_holds_two_value_words(
                    e,
                    this.cast(),
                    allocator,
                    words.0,
                    words.1,
                    words.2,
                    words.3
                )
            );
        }
    }
    if flags == 0 {
        e.vcall(
            allocator.addr(),
            8,
            &args![old_table, (old_slots as u32).wrapping_mul(LARGE_SLOT_SIZE)],
        );
    }
}

// Typed from 00dc3b60
pub fn the_small_map_inserts_looks_up_clears_and_resizes_ov2(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
) {
    typed_call!(FAMILY,0x00dc_38f0, crate::havok::query_ops::hkdataobjectutil::the_small_map_inserts_looks_up_clears_and_resizes(e, this.cast()));
    if e.get(this, HkMapBase::m_numElems) & NOT_OWNED == 0 {
        let slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1) as u32;
        let table = e.get(this, HkMapBase::m_elem);
        e.vcall(
            allocator.addr(),
            8,
            &args![table, slots.wrapping_mul(SMALL_SLOT_SIZE)],
        );
    }
}

// Typed from 00dc3b90
pub fn hk_map_base_get(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    key_low: u32,
    key_high: u32,
    out: Ptr,
) -> u32 {
    let index = typed_call!(
        FAMILY,
        0x00dc_3920,
        crate::havok::query_ops::hkdataobjectutil::hk_map_base_find_key(
            e,
            this.cast(),
            key_low,
            key_high
        )
    );
    if index as i32 <= e.get(this, HkMapBase::m_hashMod) {
        let table = e.get(this, HkMapBase::m_elem);
        let slot = table.wrapping_add(index.wrapping_mul(LARGE_SLOT_SIZE));
        let (low, high) = (e.mem.u32(slot + 8), e.mem.u32(slot + 0xc));
        e.mem.set_u32(out.addr(), low);
        e.mem.set_u32(out.addr() + 4, high);
        return 0;
    }
    1
}

// Typed from 00dc3bd0
pub fn the_large_map_resizes_by_the_requested_count_ov2(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    count: i32,
) {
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
    typed_call!(
        FAMILY,
        0x00dc_39b0,
        crate::havok::query_ops::hkdataobjectutil::the_large_map_resizes_by_the_requested_count(
            e,
            this.cast(),
            allocator,
            slots
        )
    );
}

// Typed from 00dc3bf0
pub fn the_small_map_resizes_by_the_requested_count(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    slots: i32,
) {
    let slots = if slots > 8 { slots } else { 8 };
    let flags = e.get(this, HkMapBase::m_numElems) & NOT_OWNED;
    let old_table = e.get(this, HkMapBase::m_elem);
    let old_slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    let bytes = (slots as u32).wrapping_mul(SMALL_SLOT_SIZE);
    let table = e.vcall(allocator.addr(), 4, &args![bytes]).u32();
    e.set(this, HkMapBase::m_elem, table);
    for index in 0..slots as u32 {
        let table = e.get(this, HkMapBase::m_elem);
        e.mem.set_u32(
            table.wrapping_add(index.wrapping_mul(SMALL_SLOT_SIZE)),
            0xffff_ffff,
        );
    }
    e.set(this, HkMapBase::m_numElems, 0);
    e.set(this, HkMapBase::m_hashMod, slots.wrapping_sub(1));
    for index in 0..old_slots.max(0) as u32 {
        let slot = old_table.wrapping_add(index.wrapping_mul(SMALL_SLOT_SIZE));
        if e.mem.u32(slot) != 0xffff_ffff {
            let (low, high, value) = (e.mem.u32(slot), e.mem.u32(slot + 4), e.mem.u32(slot + 8));
            typed_call!(FAMILY,0x00dc_3600, crate::havok::link_ops::hkdataobjectutil::the_small_map_inserts_looks_up_clears_and_resizes(e, this.cast(), allocator, low, high, value));
        }
    }
    if flags == 0 {
        e.vcall(
            allocator.addr(),
            8,
            &args![old_table, (old_slots as u32).wrapping_mul(SMALL_SLOT_SIZE)],
        );
    }
}

// Typed from 00dc3cc0
pub fn the_small_map_resizes_by_the_requested_count_ov2(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    count: i32,
) {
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
    typed_call!(
        FAMILY,
        0x00dc_3bf0,
        crate::havok::query_ops::hkdataobjectutil::the_small_map_resizes_by_the_requested_count(
            e,
            this.cast(),
            allocator,
            slots
        )
    );
}
