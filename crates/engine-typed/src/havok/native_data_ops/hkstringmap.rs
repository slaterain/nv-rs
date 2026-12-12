use super::layouts::HkCachedHashMap;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EMPTY: u32 = 0xffff_ffff;
fn hash_mod(e: &Engine, this: Ptr<HkCachedHashMap>) -> u32 {
    e.get(this, HkCachedHashMap::m_hashMod) as u32
}
fn string_hash(e: &Engine, key: u32) -> u32 {
    let mut hash = 0u32;
    let mut address = key;
    loop {
        let byte = e.mem.u8(address);
        if byte == 0 {
            break;
        }
        hash = (byte as i8 as i32 as u32).wrapping_add(hash.wrapping_mul(31));
        address = address.wrapping_add(1);
    }
    hash
}
fn word_address(e: &Engine, this: Ptr<HkCachedHashMap>, index: u32) -> u32 {
    e.get(this, HkCachedHashMap::m_elem)
        .wrapping_add(index.wrapping_mul(4))
}
const SLOT_BYTES: u32 = 0xc;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d874d0
pub fn hk_cached_hash_map_insert(e: &mut Engine, this: Ptr<HkCachedHashMap>, key: Ptr, value: u32) {
    let hash = string_hash(e, key.addr()) & 0x7fff_ffff;
    let count = e.get(this, HkCachedHashMap::m_numElems);
    let mask = e.get(this, HkCachedHashMap::m_hashMod);
    if count.wrapping_add(count) > mask {
        typed_call!(
            FAMILY,
            0x00d8_7860,
            crate::havok::native_data_ops::hkstringmap::expand_string_table(
                e,
                this.cast(),
                mask.wrapping_mul(2).wrapping_add(2)
            )
        );
    }
    let mut slot = hash_mod(e, this) & hash;
    if e.mem.u32(word_address(e, this, slot)) != EMPTY {
        loop {
            if e.mem.u32(word_address(e, this, slot)) == hash {
                let key_word = hash_mod(e, this).wrapping_add(slot).wrapping_add(1);
                let stored = e.mem.u32(word_address(e, this, key_word));
                if typed_call!(
                    FAMILY,
                    0x00cb_0fa0,
                    crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                        e,
                        key,
                        Ptr::new(stored)
                    )
                ) == 0
                {
                    break;
                }
            }
            slot = slot.wrapping_add(1) & hash_mod(e, this);
            if e.mem.u32(word_address(e, this, slot)) == EMPTY {
                let count = e.get(this, HkCachedHashMap::m_numElems);
                e.set(this, HkCachedHashMap::m_numElems, count.wrapping_add(1));
                break;
            }
        }
    } else {
        let count = e.get(this, HkCachedHashMap::m_numElems);
        e.set(this, HkCachedHashMap::m_numElems, count.wrapping_add(1));
    }
    let mask = hash_mod(e, this);
    let hash_address = word_address(e, this, slot);
    e.mem.set_u32(hash_address, hash);
    let key_address = word_address(e, this, mask.wrapping_add(slot).wrapping_add(1));
    e.mem.set_u32(key_address, key.addr());
    let value_address = word_address(
        e,
        this,
        slot.wrapping_add(mask.wrapping_mul(2)).wrapping_add(2),
    );
    e.mem.set_u32(value_address, value);
}

// Typed from 00d87580
pub fn find_existing_string(e: &mut Engine, this: Ptr<HkCachedHashMap>, key: Ptr) -> i32 {
    let hash = string_hash(e, key.addr()) & 0x7fff_ffff;
    let mut slot = hash_mod(e, this) & hash;
    let mut found = e.mem.u32(word_address(e, this, slot));
    loop {
        if found == EMPTY {
            return e.get(this, HkCachedHashMap::m_hashMod).wrapping_add(1);
        }
        if found == hash {
            let key_word = hash_mod(e, this).wrapping_add(slot).wrapping_add(1);
            let stored = e.mem.u32(word_address(e, this, key_word));
            if typed_call!(
                FAMILY,
                0x00cb_0fa0,
                crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(e, key, Ptr::new(stored))
            ) == 0
            {
                return slot as i32;
            }
        }
        slot = slot.wrapping_add(1) & hash_mod(e, this);
        found = e.mem.u32(word_address(e, this, slot));
    }
}

// Typed from 00d876a0
pub fn erase_and_relocate(e: &mut Engine, this: Ptr<HkCachedHashMap>, hole: u32) {
    let count = e.get(this, HkCachedHashMap::m_numElems);
    e.set(this, HkCachedHashMap::m_numElems, count.wrapping_sub(1));
    let hole_address = word_address(e, this, hole);
    e.mem.set_u32(hole_address, EMPTY);
    let mask = hash_mod(e, this);
    let mut walk = mask.wrapping_add(hole) & mask;
    if e.mem.u32(word_address(e, this, walk)) != EMPTY {
        loop {
            walk = walk.wrapping_add(mask) & mask;
            if e.mem.u32(word_address(e, this, walk)) == EMPTY {
                break;
            }
        }
    }
    let cluster = walk.wrapping_add(1) & mask;
    let mut hole = hole;
    let mut slot = hole.wrapping_add(1) & mask;
    if e.mem.u32(word_address(e, this, slot)) == EMPTY {
        return;
    }
    loop {
        let hash = e.mem.u32(word_address(e, this, slot));
        let home = hash & mask;
        let before_cluster = slot < cluster || home <= hole;
        let after_hole = hole <= slot || (home <= hole && slot < home);
        let outside = home <= hole || cluster <= home;
        if before_cluster && after_hole && outside {
            let hole_hash = word_address(e, this, hole);
            e.mem.set_u32(hole_hash, hash);
            let mask = hash_mod(e, this);
            let key = e.mem.u32(word_address(
                e,
                this,
                mask.wrapping_add(slot).wrapping_add(1),
            ));
            let hole_key = word_address(e, this, mask.wrapping_add(hole).wrapping_add(1));
            e.mem.set_u32(hole_key, key);
            let mask = hash_mod(e, this);
            let double = mask.wrapping_add(mask);
            let value = e.mem.u32(word_address(
                e,
                this,
                double.wrapping_add(slot).wrapping_add(2),
            ));
            let hole_value = word_address(e, this, double.wrapping_add(hole).wrapping_add(2));
            e.mem.set_u32(hole_value, value);
            let slot_hash = word_address(e, this, slot);
            e.mem.set_u32(slot_hash, EMPTY);
            hole = slot;
        }
        slot = slot.wrapping_add(1) & hash_mod(e, this);
        if e.mem.u32(word_address(e, this, slot)) == EMPTY {
            return;
        }
    }
}

// Typed from 00d87860
pub fn expand_string_table(e: &mut Engine, this: Ptr<HkCachedHashMap>, slots: i32) {
    let old_slots = e.get(this, HkCachedHashMap::m_hashMod).wrapping_add(1);
    let old = e.get(this, HkCachedHashMap::m_elem);
    let allocator = allocator(e);
    let block = e
        .vcall(allocator, 4, &args![slots.wrapping_mul(SLOT_BYTES as i32)])
        .u32();
    e.set(this, HkCachedHashMap::m_elem, block);
    typed_call!(
        FAMILY,
        0x00cb_1280,
        crate::havok::callback_ops::hkstring::hk_string_mem_set(
            e,
            Ptr::new(block),
            255i32,
            (slots as u32).wrapping_mul(4)
        )
    );
    e.set(this, HkCachedHashMap::m_hashMod, slots.wrapping_sub(1));
    e.set(this, HkCachedHashMap::m_numElems, 0);
    if old_slots > 0 {
        for index in 0..old_slots as u32 {
            let hash_address = old.wrapping_add(index.wrapping_mul(4));
            if e.mem.u32(hash_address) != EMPTY {
                let key = e.mem.u32(
                    old.wrapping_add(old_slots as u32 * 4)
                        .wrapping_add(index.wrapping_mul(4)),
                );
                let value = e.mem.u32(
                    old.wrapping_add(
                        index
                            .wrapping_add((old_slots as u32).wrapping_mul(2))
                            .wrapping_mul(4),
                    ),
                );
                typed_call!(
                    FAMILY,
                    0x00d8_74d0,
                    crate::havok::native_data_ops::hkstringmap::hk_cached_hash_map_insert(
                        e,
                        this.cast(),
                        Ptr::new(key),
                        value
                    )
                );
            }
        }
    }
    e.vcall(
        allocator,
        8,
        &args![old, old_slots.wrapping_mul(SLOT_BYTES as i32)],
    );
}
