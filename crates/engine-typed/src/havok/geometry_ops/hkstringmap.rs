use super::layouts::HkCachedHashMap;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d87790
pub fn hk_cached_hash_map_hk_cached_hash_map(
    e: &mut Engine,
    this: Ptr<HkCachedHashMap>,
    _unused: u32,
) -> Ptr<HkCachedHashMap> {
    let allocator = allocator(e);
    let block = e.vcall(allocator, 4, &args![0xc0u32]).u32();
    e.set(this, HkCachedHashMap::m_elem, block);
    typed_call!(
        FAMILY,
        0x00cb_1280,
        crate::havok::callback_ops::hkstring::hk_string_mem_set(
            e,
            Ptr::new(block),
            0xffu32 as i32,
            0x40u32
        )
    );
    e.set(this, HkCachedHashMap::m_numElems, 0);
    e.set(this, HkCachedHashMap::m_hashMod, 0xf);
    this
}
