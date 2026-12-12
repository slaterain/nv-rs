use super::layouts::{HkArrayBase, HkMapBase, ListenerCache};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NOT_OWNED: u32 = 0x8000_0000;
const SLOT_SIZE: u32 = 12;
// Typed from 00dbe950
pub fn clear_and_free_returns_owned_slots_only(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
) {
    typed_call!(FAMILY,0x00db_e920, crate::havok::dispatch_ops::hkbinarytagfilewriter::clear_empties_every_slot_and_keeps_the_not_owned_flag(e, this.cast()));
    if e.get(this, HkMapBase::m_numElems) & NOT_OWNED == 0 {
        let slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1) as u32;
        let table = e.get(this, HkMapBase::m_elem);
        e.vcall(
            allocator.addr(),
            8,
            &args![table, slots.wrapping_mul(SLOT_SIZE)],
        );
    }
}

// Typed from 00dbebe0
pub fn writer_listener_cache_get_cached_data_object(
    e: &mut Engine,
    this: Ptr<ListenerCache>,
    out: Ptr,
    object: Ptr,
) -> Ptr {
    if e.get(this, ListenerCache::listener).addr() != 0
        && !typed_call!(
            FAMILY,
            0x00db_a980,
            crate::havok::hkdataobject_b::hk_data_object_is_null(e, object)
        )
    {
        let found = e.with_stack(8, |e, handle| {
            typed_call!(
                FAMILY,
                0x00db_a810,
                crate::havok::hkdataobject_a::hk_data_object_get_handle(e, object, handle)
            );
            let (low, high) = (e.mem.u32(handle.addr()), e.mem.u32(handle.addr() + 4));
            typed_call!(
                FAMILY,
                0x00db_e8c0,
                crate::havok::dispatch_ops::hkbinarytagfilewriter::hk_map_base_get_with_default(
                    e,
                    this.at(ListenerCache::handles),
                    low,
                    high,
                    0xffff_ffff
                )
            )
        });
        if found != 0xffff_ffff {
            let objects = this.at(ListenerCache::objects);
            let data = e.get(objects, HkArrayBase::m_data).addr();
            let cached = e.mem.u32(data.wrapping_add(found.wrapping_mul(4)));
            let implementation = e.mem.u32(cached);
            typed_call!(
                FAMILY,
                0x00db_a760,
                crate::havok::hkdataobject_a::hk_data_object_constructor(e, out, implementation)
            );
            return out;
        }
    }
    typed_call!(
        FAMILY,
        0x00db_a780,
        crate::havok::hkdataobject_a::hk_data_object_constructor_ov2(e, out, object)
    );
    out
}
