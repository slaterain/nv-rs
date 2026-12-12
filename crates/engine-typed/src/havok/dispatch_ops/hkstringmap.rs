use super::layouts::HkCachedHashMap;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EMPTY: u32 = 0xffff_ffff;
fn word_address(e: &Engine, this: Ptr<HkCachedHashMap>, index: u32) -> u32 {
    e.get(this, HkCachedHashMap::m_elem)
        .wrapping_add(index.wrapping_mul(4))
}
const SLOT_BYTES: u32 = 0xc;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d87410
pub fn hk_cached_hash_map_get_iterator(e: &mut Engine, this: Ptr<HkCachedHashMap>) -> i32 {
    let hash_mod = e.get(this, HkCachedHashMap::m_hashMod);
    let mut index = 0i32;
    if hash_mod < 0 {
        return index;
    }
    loop {
        if e.mem.u32(word_address(e, this, index as u32)) != EMPTY {
            return index;
        }
        index += 1;
        if index > hash_mod {
            return index;
        }
    }
}

// Typed from 00d87440
pub fn hk_cached_hash_map_get_value(e: &mut Engine, this: Ptr<HkCachedHashMap>, index: i32) -> u32 {
    let hash_mod = e.get(this, HkCachedHashMap::m_hashMod);
    let word = index.wrapping_add(hash_mod.wrapping_mul(2)).wrapping_add(2);
    e.mem.u32(word_address(e, this, word as u32))
}

// Typed from 00d87480
pub fn hk_cached_hash_map_get_next(e: &mut Engine, this: Ptr<HkCachedHashMap>, index: i32) -> i32 {
    let hash_mod = e.get(this, HkCachedHashMap::m_hashMod);
    let mut next = index.wrapping_add(1);
    if next > hash_mod {
        return next;
    }
    loop {
        if e.mem.u32(word_address(e, this, next as u32)) != EMPTY {
            return next;
        }
        next = next.wrapping_add(1);
        if next > hash_mod {
            return next;
        }
    }
}

// Typed from 00d874b0
pub fn hk_cached_hash_map_is_valid(
    e: &mut Engine,
    this: Ptr<HkCachedHashMap>,
    out: Ptr,
    index: i32,
) -> Ptr {
    let hash_mod = e.get(this, HkCachedHashMap::m_hashMod);
    e.mem.set_u8(out.addr(), u8::from(index <= hash_mod));
    out
}

// Typed from 00d877d0
pub fn hk_cached_hash_map_dtor(e: &mut Engine, this: Ptr<HkCachedHashMap>) {
    let allocator = allocator(e);
    let slots = e.get(this, HkCachedHashMap::m_hashMod).wrapping_add(1);
    let elem = e.get(this, HkCachedHashMap::m_elem);
    e.vcall(
        allocator,
        8,
        &args![elem, slots.wrapping_mul(SLOT_BYTES as i32)],
    );
}
