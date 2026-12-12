use super::layouts::HkCachedHashMap;
use engine_core::prelude::*;
fn word_address(e: &Engine, this: Ptr<HkCachedHashMap>, index: u32) -> u32 {
    e.get(this, HkCachedHashMap::m_elem)
        .wrapping_add(index.wrapping_mul(4))
}
// Typed from 00d87430
pub fn hk_cached_hash_map_get_key(e: &mut Engine, this: Ptr<HkCachedHashMap>, index: i32) -> u32 {
    let word = e
        .get(this, HkCachedHashMap::m_hashMod)
        .wrapping_add(index)
        .wrapping_add(1);
    e.mem.u32(word_address(e, this, word as u32))
}
