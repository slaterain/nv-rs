use super::layouts::{HkArrayBase, HkMapBase, ListenerCache, TagfileWriter};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
const SLOT_SIZE: u32 = 12;
const NOT_OWNED: u32 = 0x8000_0000;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn router_allocator(e: &mut Engine, field: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + field)
}
// Typed from 00dbe810
pub fn insert_grows_the_empty_table_and_replaces_equal_keys(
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
        typed_call!(FAMILY,0x00db_ec60, crate::havok::link_ops::hkbinarytagfilewriter::resize_moves_every_element_and_frees_the_old_table(e, this.cast(), allocator, slots));
    }
    let mask = e.get(this, HkMapBase::m_hashMod) as u32;
    let table = e.get(this, HkMapBase::m_elem);
    let mut slot = (key_low >> 4).wrapping_mul(HASH_MULTIPLIER) & mask;
    let mut added = 1u32;
    loop {
        let address = table.wrapping_add(slot.wrapping_mul(SLOT_SIZE));
        if e.mem.u32(address) == 0 {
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
    let address = table.wrapping_add(slot.wrapping_mul(SLOT_SIZE));
    e.mem.set_u32(address, key_low);
    e.mem.set_u32(address + 4, key_high);
    e.mem.set_u32(address + 8, value);
}

// Typed from 00dbec60
pub fn resize_moves_every_element_and_frees_the_old_table(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    slots: i32,
) {
    let slots = if slots > 8 { slots } else { 8 };
    let flags = e.get(this, HkMapBase::m_numElems) & NOT_OWNED;
    let old_table = e.get(this, HkMapBase::m_elem);
    let old_slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    let bytes = (slots as u32).wrapping_mul(SLOT_SIZE);
    let table = e.vcall(allocator.addr(), 4, &args![bytes]).u32();
    e.set(this, HkMapBase::m_elem, table);
    for index in 0..slots as u32 {
        let table = e.get(this, HkMapBase::m_elem);
        e.mem
            .set_u32(table.wrapping_add(index.wrapping_mul(SLOT_SIZE)), 0);
    }
    e.set(this, HkMapBase::m_numElems, 0);
    e.set(this, HkMapBase::m_hashMod, slots.wrapping_sub(1));
    for index in 0..old_slots.max(0) as u32 {
        let slot = old_table.wrapping_add(index.wrapping_mul(SLOT_SIZE));
        if e.mem.u32(slot) != 0 {
            let (low, high, value) = (e.mem.u32(slot), e.mem.u32(slot + 4), e.mem.u32(slot + 8));
            typed_call!(FAMILY,0x00db_e810, crate::havok::link_ops::hkbinarytagfilewriter::insert_grows_the_empty_table_and_replaces_equal_keys(e, this.cast(), allocator, low, high, value));
        }
    }
    if flags == 0 {
        e.vcall(
            allocator.addr(),
            8,
            &args![old_table, (old_slots as u32).wrapping_mul(SLOT_SIZE)],
        );
    }
}

// Typed from 00dbed30
pub fn writer_write_string(e: &mut Engine, this: Ptr<TagfileWriter>, string: u32) {
    if string == 0 {
        e.call(0x00db_e790, &args![this.cast::<()>(), 0xffff_ffffu32, -1]);
        return;
    }
    let strings = this.at(TagfileWriter::strings).addr();
    let number = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(strings),
            Ptr::new(string),
            0xffff_ffffu32
        )
    ) as i32;
    if number == -1 {
        let length = typed_call!(
            FAMILY,
            0x00cb_10d0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(string))
        );
        e.call(
            0x00db_e790,
            &args![this.cast::<()>(), length as u32, length >> 31],
        );
        typed_call!(
            FAMILY,
            0x00d6_07b0,
            crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_raw(
                e,
                this.cast(),
                Ptr::new(string),
                length as u32
            )
        );
        let count = e.mem.u32(strings + 4);
        e.call(
            STRING_MAP_INSERT,
            &args![strings, string, count.wrapping_add(1)],
        );
    } else {
        let negated = number.wrapping_neg();
        e.call(
            0x00db_e790,
            &args![this.cast::<()>(), negated as u32, negated >> 31],
        );
    }
}

// Typed from 00dbedd0
pub fn writer_listener_cache_call_listener_and_cache(
    e: &mut Engine,
    this: Ptr<ListenerCache>,
    out: Ptr,
    object: Ptr,
) -> Ptr {
    let listener = e.get(this, ListenerCache::listener).addr();
    if listener != 0
        && !typed_call!(
            FAMILY,
            0x00db_a980,
            crate::havok::hkdataobject_b::hk_data_object_is_null(e, object)
        )
    {
        let accepted = e.with_stack(0xc, |e, block| {
            let handle = block.addr();
            let replacement = block.addr() + 8;
            typed_call!(FAMILY,0x00db_a810, crate::havok::hkdataobject_a::hk_data_object_get_handle(e, object, Ptr::new(handle)));
            let (low, high) = (e.mem.u32(handle), e.mem.u32(handle + 4));
            let handles = this.at(ListenerCache::handles);
            let found = typed_call!(FAMILY,0x00db_e8c0, crate::havok::dispatch_ops::hkbinarytagfilewriter::hk_map_base_get_with_default(e, handles, low, high, u32::MAX));
            if found != 0xffff_ffff {
                let objects = this.at(ListenerCache::objects);
                let data = e.get(objects, HkArrayBase::m_data).addr();
                let cached = e.mem.u32(data.wrapping_add(found.wrapping_mul(4)));
                let implementation = e.mem.u32(cached);
                typed_call!(FAMILY,0x00db_a760, crate::havok::hkdataobject_a::hk_data_object_constructor(e, out, implementation));
                return true;
            }
            e.vcall(listener, 0xc, &args![replacement, object]);
            if typed_call!(FAMILY,0x00db_af90, crate::havok::hkdataobject_d::object_not_equal(e, Ptr::new(replacement), object))

            {
                let objects = this.at(ListenerCache::objects);
                let count = e.get(objects, HkArrayBase::m_size);
                let allocator = router_allocator(e, 0x10);
                typed_call!(FAMILY,0x00db_e810, crate::havok::link_ops::hkbinarytagfilewriter::insert_grows_the_empty_table_and_replaces_equal_keys(e, handles, Ptr::new(allocator), low, high, count as u32));
                let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                let heap = e.mem.u32(router + 0x10);
                let copy = e.vcall(heap, 4, &args![4u32]).u32();
                let element = if copy != 0 {
                    typed_call!(FAMILY,0x00db_a780, crate::havok::hkdataobject_a::hk_data_object_constructor_ov2(e, Ptr::new(copy), Ptr::new(replacement))).addr()
                } else {
                    0
                };
                let grow_allocator = router_allocator(e, 0xc);
                let size = e.get(objects, HkArrayBase::m_size);
                let capacity = e.get(objects, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK;
                if size as u32 == capacity {
                    typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(grow_allocator), objects.cast(), 4u32 as i32));
                }
                let size = e.get(objects, HkArrayBase::m_size);
                let data = e.get(objects, HkArrayBase::m_data).addr();
                e.set(objects, HkArrayBase::m_size, size.wrapping_add(1));
                e.mem
                    .set_u32(data.wrapping_add((size as u32).wrapping_mul(4)), element);
                typed_call!(FAMILY,0x00db_a780, crate::havok::hkdataobject_a::hk_data_object_constructor_ov2(e, out, Ptr::new(replacement)));
                typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(replacement)));
                return true;
            }
            typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(replacement)));
            false
        });
        if accepted {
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

// Typed from 00dc0380
pub fn the_cache_constructor_empties_the_map_and_the_array(
    e: &mut Engine,
    this: Ptr<ListenerCache>,
    listener: Ptr,
) -> Ptr<ListenerCache> {
    e.set(this, ListenerCache::listener, listener);
    let handles = this.at(ListenerCache::handles);
    e.set(handles, HkMapBase::m_elem, 0);
    e.set(handles, HkMapBase::m_numElems, 0);
    e.set(handles, HkMapBase::m_hashMod, -1);
    let allocator = router_allocator(e, 0x10);
    e.call(0x00db_edb0, &args![handles, allocator, 0]);
    let objects = this.at(ListenerCache::objects);
    e.set(objects, HkArrayBase::m_data, Ptr::NULL);
    e.set(objects, HkArrayBase::m_size, 0);
    e.set(objects, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
    this
}
