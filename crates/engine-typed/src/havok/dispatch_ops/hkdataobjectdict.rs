use super::layouts::{HkDataClassDict, ObjectTracker};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
pub const MULTI_MAP_CONSTRUCT: u32 = 0x00dc_9e70;
pub const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
pub const POINTER_MAP_FIND_KEY: u32 = 0x00cb_18f0;
pub const POINTER_MAP_REMOVE: u32 = 0x00cb_19b0;
pub const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
pub const DATA_ARRAY_DESTRUCT: u32 = 0x00db_ab70;
pub const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;
pub const DATA_OBJECT_VALUE_AS_ARRAY: u32 = 0x00db_afb0;
pub const DATA_OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;
pub const DATA_OBJECT_VALUE_AS_OBJECT: u32 = 0x00db_a9d0;
pub const DATA_OBJECT_VALUE_AS_REAL: u32 = 0x00db_aa00;
pub const DATA_OBJECT_VALUE_AS_STRING: u32 = 0x00db_a9c0;
pub const DATA_OBJECT_VALUE_AS_VEC: u32 = 0x00db_a9a0;
// Typed from 00dc7fd0
pub fn tracker_constructor_makes_its_maps_and_clears_the_contents(
    e: &mut Engine,
    this: Ptr<ObjectTracker>,
) -> Ptr<ObjectTracker> {
    let address = this.addr();
    e.call(
        STRING_MAP_CONSTRUCT,
        &args![address + tracker::CLASS_MAP, 0u32],
    );
    typed_call!(FAMILY,0x00dc_9e70, crate::havok::sdk::support_98_the_object_is_cleared_and_its_map_reserves_nothing::the_object_is_cleared_and_its_map_reserves_nothing(e, address + tracker::DERIVED_MAP));
    e.mem.set_u32(address + 0x2c, 0);
    typed_call!(FAMILY,0x00dc_9e70, crate::havok::sdk::support_98_the_object_is_cleared_and_its_map_reserves_nothing::the_object_is_cleared_and_its_map_reserves_nothing(e, address + tracker::OBJECT_MAP));
    e.call(
        STRING_MAP_CONSTRUCT,
        &args![address + tracker::INTERNED_NAMES, 0u32],
    );
    e.call(
        STRING_MAP_CONSTRUCT,
        &args![address + tracker::CLASS_HANDLES, 0u32],
    );
    typed_call!(FAMILY,0x00dc_9e70, crate::havok::sdk::support_98_the_object_is_cleared_and_its_map_reserves_nothing::the_object_is_cleared_and_its_map_reserves_nothing(e, address + tracker::ARRAY_MAP));
    this
}

// Typed from 00dc9030
pub fn hk_serialize_multi_map_remove_key(e: &mut Engine, this: u32, key: u32) {
    let map = this + multi_map::MAP;
    let found = e.call(POINTER_MAP_FIND_KEY, &args![map, key]).u32();
    let table = e.mem.u32(map);
    let first = e.mem.i32(table.wrapping_add(found.wrapping_mul(8)) + 4);
    e.call(POINTER_MAP_REMOVE, &args![map, found]);
    if first == -1 {
        return;
    }
    let entries = e.mem.u32(this);
    let mut last = first;
    while e
        .mem
        .i32(entries.wrapping_add((last as u32).wrapping_mul(8)) + 4)
        != -1
    {
        last = e
            .mem
            .i32(entries.wrapping_add((last as u32).wrapping_mul(8)) + 4);
    }
    let free_head = e.mem.u32(this + multi_map::FREE_HEAD);
    e.mem.set_u32(
        entries.wrapping_add((last as u32).wrapping_mul(8)) + 4,
        free_head,
    );
    e.mem.set_i32(this + multi_map::FREE_HEAD, first);
}

// Typed from 00dc9470
pub fn hk_data_class_dict_remove_member(
    e: &mut Engine,
    this: Ptr<HkDataClassDict>,
    name: u32,
) -> bool {
    let members = e.get(this, HkDataClassDict::members).addr();
    let mut index = e.get(this, HkDataClassDict::member_count).wrapping_sub(1);
    let mut found = -1;
    if index >= 0 {
        let mut record = members.wrapping_add((index as u32).wrapping_mul(0x18));
        loop {
            if e.mem.u32(record) == name {
                found = index;
                break;
            }
            index -= 1;
            record = record.wrapping_sub(0x18);
            if index < 0 {
                break;
            }
        }
    }
    let members = e.get(this, HkDataClassDict::members).addr();
    let offset = (found as u32).wrapping_mul(0x18);
    let record = members.wrapping_add(offset);
    let handle = e.mem.u32(record + 4);
    if handle != 0 {
        e.call(REMOVE_REFERENCE, &args![handle]);
    }
    e.mem.set_u32(record + 4, 0);
    let remaining = e.get(this, HkDataClassDict::member_count).wrapping_sub(1);
    e.set(this, HkDataClassDict::member_count, remaining);
    let bytes = remaining.wrapping_sub(found).wrapping_mul(0x18);
    let data = e.get(this, HkDataClassDict::members).addr();
    let mut destination = data.wrapping_add(offset);
    if bytes > 0 {
        let mut chunks = ((bytes as u32).wrapping_sub(1) >> 3).wrapping_add(1);
        while chunks != 0 {
            let low = e.mem.u32(destination.wrapping_add(0x18));
            let high = e.mem.u32(destination.wrapping_add(0x1c));
            e.mem.set_u32(destination, low);
            e.mem.set_u32(destination + 4, high);
            destination = destination.wrapping_add(8);
            chunks -= 1;
        }
    }
    typed_call!(
        FAMILY,
        0x00dc_8e50,
        crate::havok::hkdataobjectdict_l::hk_data_class_dict_get_member_info_by_name(
            e,
            this.cast(),
            name
        )
    ) != 0
}

// Typed from 00dcaf70
pub fn hk_data_array_impl_set(
    e: &mut Engine,
    this: u32,
    index: i32,
    value_first: u32,
    value_second: u32,
) {
    e.with_stack(0x10, |e, block| {
        let value = block.addr();
        let local = value + 8;
        e.mem.set_u32(value, value_first);
        e.mem.set_u32(value + 4, value_second);
        let array_type = e.vcall(this, 4, &args![]).u8();
        if array_type & 0x20 != 0 {
            let array = typed_call!(
                FAMILY,
                0x00db_afb0,
                crate::havok::hkdataobject_d::object_value_as_array(
                    e,
                    Ptr::new(value),
                    Ptr::new(local)
                )
            )
            .addr();
            let implementation = e.mem.u32(array);
            e.vcall(this, 0x5c, &args![index, implementation]);
            typed_call!(
                FAMILY,
                0x00db_ab70,
                crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(local))
            );
            return;
        }
        let kind = e.vcall(this, 4, &args![]).u32().wrapping_sub(1);
        match kind {
            0 | 1 => {
                let int_value = typed_call!(
                    FAMILY,
                    0x00db_a990,
                    crate::havok::hkdataobject_b::hk_data_object_value_as_int(e, Ptr::new(value))
                );
                e.vcall(this, 0x44, &args![index, int_value]);
            }
            2 => {
                let real = f64::from(typed_call!(
                    FAMILY,
                    0x00db_aa00,
                    crate::havok::hkdataobject_b::hk_data_object_value_as_real(e, Ptr::new(value))
                ));
                e.vcall(this, 0x34, &args![index, crate::native::to_float(real)]);
            }
            3..=6 => {
                let array_type = e.vcall(this, 4, &args![]).u32();
                let count = array_type.wrapping_mul(4).wrapping_sub(12);
                let floats = typed_call!(
                    FAMILY,
                    0x00db_a9a0,
                    crate::havok::hkdataobject_b::hk_data_object_value_as_vec(
                        e,
                        Ptr::new(value),
                        count
                    )
                );
                e.vcall(this, 0x24, &args![index, floats]);
            }
            7 | 8 => {
                let object = typed_call!(
                    FAMILY,
                    0x00db_a9d0,
                    crate::havok::hkdataobject_b::hk_data_object_value_as_object(
                        e,
                        Ptr::new(value),
                        Ptr::new(local)
                    )
                )
                .addr();
                let implementation = e.mem.u32(object);
                e.vcall(this, 0x54, &args![index, implementation]);
                typed_call!(
                    FAMILY,
                    0x00db_a7f0,
                    crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(local))
                );
            }
            9 => {
                let text = typed_call!(
                    FAMILY,
                    0x00db_a9c0,
                    crate::havok::hkdataobject_b::hk_data_object_value_as_string(
                        e,
                        Ptr::new(value)
                    )
                );
                e.vcall(this, 0x2c, &args![index, text]);
            }
            _ => {}
        }
    });
}

// Typed from 00dcb4b0
pub fn hk_serialize_multi_map_remove_by_index(
    e: &mut Engine,
    this: u32,
    key: u32,
    index: i32,
) -> i32 {
    let entries = e.mem.u32(this);
    let slot = entries.wrapping_add((index as u32).wrapping_mul(8));
    let next = e.mem.i32(slot + 4);
    if next != -1 {
        let successor = entries.wrapping_add((next as u32).wrapping_mul(8));
        let value = e.mem.u32(successor);
        e.mem.set_u32(slot, value);
        let link = e.mem.u32(successor + 4);
        e.mem.set_u32(slot + 4, link);
        let free_head = e.mem.u32(this + multi_map::FREE_HEAD);
        let entries = e.mem.u32(this);
        e.mem.set_u32(
            entries.wrapping_add((next as u32).wrapping_mul(8)) + 4,
            free_head,
        );
        e.mem.set_i32(this + multi_map::FREE_HEAD, next);
        return index;
    }
    let map = this + multi_map::MAP;
    let found = e.call(POINTER_MAP_FIND_KEY, &args![map, key]).u32();
    let table = e.mem.u32(map);
    let head_slot = table.wrapping_add(found.wrapping_mul(8)) + 4;
    let head = e.mem.i32(head_slot);
    let freed = if head == index {
        e.mem.set_i32(head_slot, -1);
        index
    } else {
        let entries = e.mem.u32(this);
        let head_link = entries.wrapping_add((head as u32).wrapping_mul(8)) + 4;
        let following = e.mem.i32(head_link);
        if following == index {
            e.mem.set_i32(head_link, -1);
            index
        } else {
            e.mem.set_i32(head_slot, following);
            let entries = e.mem.u32(this);
            let head_value = e
                .mem
                .u32(entries.wrapping_add((head as u32).wrapping_mul(8)));
            e.mem.set_u32(
                entries.wrapping_add((index as u32).wrapping_mul(8)),
                head_value,
            );
            head
        }
    };
    let free_head = e.mem.u32(this + multi_map::FREE_HEAD);
    let entries = e.mem.u32(this);
    e.mem.set_u32(
        entries.wrapping_add((freed as u32).wrapping_mul(8)) + 4,
        free_head,
    );
    e.mem.set_i32(this + multi_map::FREE_HEAD, freed);
    next
}

pub mod tracker {
    /// `hkCachedHashMap` class name -> class implementation.
    pub const CLASS_MAP: u32 = 0x00;
    /// Multi-map, class -> its derived classes.
    pub const DERIVED_MAP: u32 = 0x10;
    /// Multi-map, class -> the objects of exactly that class.
    pub const OBJECT_MAP: u32 = 0x30;
    /// `hkCachedHashMap` of interned strings (`hkString::strDup` copies, key and value alike).
    pub const INTERNED_NAMES: u32 = 0x4c;
    /// `hkCachedHashMap` name -> small reference-counted record (`internClassNameHandle`).
    pub const CLASS_HANDLES: u32 = 0x5c;
    /// Multi-map, class -> the struct and object arrays of that class.
    pub const ARRAY_MAP: u32 = 0x6c;
}
pub mod multi_map {
    pub const ENTRIES: u32 = 0x00;
    pub const MAP: u32 = 0x0c;
    pub const FREE_HEAD: u32 = 0x18;
}
