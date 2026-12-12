use super::layouts::{
    ArrayOfTuplesImplementation, HkDataClassDict, HkDataObjectDict, HkDataWorldDict, ObjectTracker,
};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
pub const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;
fn array_free(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn array_init_empty(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn intern_name(e: &mut Engine, tracker_address: u32, name: u32) -> u32 {
    if name == 0 {
        0
    } else {
        intern_string(e, tracker_address + tracker::INTERNED_NAMES, name)
    }
}
fn with_two_arrays<R>(e: &mut Engine, body: impl FnOnce(&mut Engine, u32, u32) -> R) -> R {
    e.with_stack(0x18, |e, block| {
        let first = block.addr();
        let second = first + 0xc;
        body(e, first, second)
    })
}
fn world_tracker(e: &Engine, this: Ptr<HkDataWorldDict>) -> u32 {
    e.get(this, HkDataWorldDict::tracker).addr()
}
fn intern_string(e: &mut Engine, map: u32, name: u32) -> u32 {
    let mut interned = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(map),
            Ptr::new(name),
            0u32
        )
    );
    if interned == 0 {
        interned = typed_call!(
            FAMILY,
            0x00cb_1410,
            crate::havok::dispatch_ops::hkstring::hk_string_str_dup(e, name)
        );
        e.call(STRING_MAP_INSERT, &args![map, interned, interned]);
    }
    interned
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
pub const STRING_DUP: u32 = 0x00cb_1410;
pub const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
pub const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
pub const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
pub const STRING_FREE: u32 = 0x00cb_13c0;
pub const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;
fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    array_grow_if_full(e, array, 4);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn multi_map_destroy(e: &mut Engine, multi_map_address: u32) {
    let map = multi_map_address + multi_map::MAP;
    let allocator = router_allocator(e);
    typed_call!(
        FAMILY,
        0x00cb_1a90,
        crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(
            e,
            Ptr::new(map),
            Ptr::new(allocator)
        )
    );
    e.call(POINTER_MAP_AFTER_CLEAR, &args![map]);
    array_free(e, multi_map_address + multi_map::ENTRIES, 8);
}
fn release_object(e: &mut Engine, object: u32) {
    let count = e.mem.u32(object + 8).wrapping_sub(1);
    e.mem.set_u32(object + 8, count);
    if count == 0 {
        e.vcall(object, 0, &args![1u32]);
    }
}
fn string_map_for_each(e: &mut Engine, map: u32, mut body: impl FnMut(&mut Engine, u32)) {
    let mut iterator = typed_call!(
        FAMILY,
        0x00d8_7410,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_iterator(e, Ptr::new(map))
    ) as u32;
    while string_map_is_valid(e, map, iterator) {
        let value = typed_call!(
            FAMILY,
            0x00d8_7440,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_value(
                e,
                Ptr::new(map),
                iterator as i32
            )
        );
        body(e, value);
        iterator = typed_call!(
            FAMILY,
            0x00d8_7480,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_next(
                e,
                Ptr::new(map),
                iterator as i32
            )
        ) as u32;
    }
}
fn tracker_report_referenced_object(e: &mut Engine, object: u32, id: u32, line: u32) {
    e.with_stack(0x20c, |e, block| {
        let stream = block.addr();
        let buffer = stream + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                Ptr::new(stream),
                buffer,
                0x200u32
            )
        );
        let class = e.vcall(object, 8, &args![]).u32();
        let count = i32::from(e.mem.i16(object + 6));
        let name = e.vcall(class, 8, &args![]).u32();
        let stream_now = typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                Ptr::new(stream),
                Ptr::new(TEXT_THE_OBJECT_OF_CLASS)
            )
        )
        .addr();
        let stream_now = typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                Ptr::new(stream_now),
                Ptr::new(name)
            )
        )
        .addr();
        let stream_now = typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                Ptr::new(stream_now),
                Ptr::new(TEXT_ABOUT_TO_BE_REMOVED)
            )
        )
        .addr();
        let stream_now = e.call(OSTREAM_WRITE_INT, &args![stream_now, count]).u32();
        typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                Ptr::new(stream_now),
                Ptr::new(TEXT_FROM_OUTSIDE_THE_WORLD)
            )
        );
        let reporter = e.mem.u32(ERROR_REPORTER);
        e.vcall(
            reporter,
            0xc,
            &args![1u32, id, buffer, TEXT_SOURCE_FILE, line],
        );
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                Ptr::new(stream)
            )
        );
    });
}
pub const ERROR_REPORTER: u32 = 0x0126_8360;
pub const OSTREAM_CONSTRUCT: u32 = 0x00cb_1600;
pub const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
pub const OSTREAM_WRITE_INT: u32 = 0x00cc_0280;
pub const OSTREAM_WRITE_STRING: u32 = 0x00cc_01c0;
pub const POINTER_MAP_AFTER_CLEAR: u32 = 0x00a2_9680;
pub const POINTER_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
pub const STRING_MAP_GET_ITERATOR: u32 = 0x00d8_7410;
pub const STRING_MAP_GET_NEXT: u32 = 0x00d8_7480;
pub const STRING_MAP_GET_VALUE: u32 = 0x00d8_7440;
pub const TEXT_ABOUT_TO_BE_REMOVED: u32 = 0x010d_7310;
pub const TEXT_FROM_OUTSIDE_THE_WORLD: u32 = 0x010d_7378;
pub const TEXT_SOURCE_FILE: u32 = 0x010d_72d4;
pub const TEXT_THE_OBJECT_OF_CLASS: u32 = 0x010d_72f8;
fn array_grow_if_full(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}
fn string_map_is_valid(e: &mut Engine, map: u32, iterator: u32) -> bool {
    e.with_stack(4, |e, flag| {
        typed_call!(
            FAMILY,
            0x00d8_74b0,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(
                e,
                Ptr::new(map),
                Ptr::new(flag.addr()),
                iterator as i32
            )
        );
        e.mem.u8(flag.addr()) != 0
    })
}
pub const ARRAY_GROW: u32 = 0x00c9_0940;
pub const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;
pub const MULTI_MAP_INSERT: u32 = 0x00dc_9ec0;
fn add_object_reference(e: &mut Engine, object: u32) {
    let count = e.mem.u32(object + 8).wrapping_add(1);
    e.mem.set_u32(object + 8, count);
}
fn release_object_if_set(e: &mut Engine, object: u32) {
    if object != 0 {
        release_object(e, object);
    }
}
pub const ADD_REFERENCE: u32 = 0x00c9_0510;
pub const DATA_OBJECT_TYPE_NAME: u32 = 0x011b_7bfc;
pub const DEFAULT_CLASS_HANDLE: u32 = 0x011b_7c00;
pub const HK_CLASS_GET_ATTRIBUTE: u32 = 0x00d4_7260;
pub const HK_CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;
pub const HK_CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;
pub const HK_CLASS_GET_NAME: u32 = 0x00d4_6d40;
pub const HK_CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00d4_6f70;
pub const HK_CLASS_GET_PARENT: u32 = 0x00d4_6d50;
pub const HK_CLASS_MEMBER_GET_ATTRIBUTE: u32 = 0x00d8_6960;
pub const HK_CLASS_MEMBER_GET_CLASS: u32 = 0x00d8_6920;
pub const HK_CLASS_MEMBER_GET_CSTYLE_ARRAY_SIZE: u32 = 0x00d8_6940;
pub const TYPE_FROM_MEMBER_TYPE: u32 = 0x00dc_1c50;
fn adopt_class_handle(e: &mut Engine, result: u32, out: u32, handle_slot: u32) -> u32 {
    let handle = e.mem.u32(result);
    if handle != 0 {
        e.call(ADD_REFERENCE, &args![handle]);
    }
    e.call(REMOVE_REFERENCE, &args![DEFAULT_CLASS_HANDLE]);
    let held = e.mem.u32(out);
    let handle = e.mem.u32(result);
    e.mem.set_u32(handle_slot, handle);
    if held != 0 {
        e.call(REMOVE_REFERENCE, &args![held]);
    }
    e.mem.set_u32(out, 0);
    handle
}
fn wrap_class_attribute_handle(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    attribute: u32,
    accessor: u32,
    out: u32,
    handle_slot: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00d8_71a0,
        crate::havok::member_access::construct_ov2(
            e,
            Ptr::new(accessor),
            Ptr::new(attribute),
            TEXT_TYPE_NAME
        )
    );
    let text = typed_call!(
        FAMILY,
        0x00d8_7220,
        crate::havok::member_access::as_cstring(e, Ptr::new(accessor), 0u32 as i32)
    );
    let class_name = e.mem.u32(text);
    let tracker_address = world_tracker(e, this);
    let result = typed_call!(
        FAMILY,
        0x00dc_8d70,
        crate::havok::world_ops::hkdataobjectdict::object_tracker_intern_class_name_handle(
            e,
            tracker_address,
            out,
            class_name
        )
    );
    adopt_class_handle(e, result, out, handle_slot)
}
pub const CLASS_MEMBER_ACCESSOR_AS_CSTRING: u32 = 0x00d8_7220;
pub const CLASS_MEMBER_ACCESSOR_CONSTRUCT: u32 = 0x00d8_71a0;
pub const TEXT_TYPE_NAME: u32 = 0x010d_4790;
pub const DATA_CLASS_CINFO_DESTRUCT: u32 = 0x00db_a490;
pub const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;
pub const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;
pub const DATA_CLASS_GET_ALL_DECLARED_MEMBER_INFO: u32 = 0x00db_af10;
pub const DATA_CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00db_a6f0;
pub const DATA_CLASS_GET_PARENT: u32 = 0x00db_a6a0;
pub const DATA_CLASS_GET_VERSION: u32 = 0x00db_a690;
pub const DATA_CLASS_IS_NULL: u32 = 0x00db_a670;
fn array_reserve(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let new_capacity = capacity.wrapping_add(capacity).max(wanted);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity,
                element_size as i32
            )
        );
    }
}
pub const ARRAY_RESERVE: u32 = 0x00c9_08c0;
pub const UID_FROM_CLASS_VERSION_CACHE: u32 = 0x00dc_8d20;
pub const MEM_COPY: u32 = 0x00cb_1260;
fn object_dict_value_slot(e: &Engine, this: Ptr<HkDataObjectDict>, access: u32) -> u32 {
    let index = e.mem.u32(access + 4);
    let records = e.get(this, HkDataObjectDict::members).addr();
    (index << 4).wrapping_add(records) + 8
}
fn int_array_set_all_with(
    e: &mut Engine,
    this: u32,
    source: u32,
    count: i32,
    convert: impl Fn(u8) -> (u32, u32),
) {
    let array = this + 0xc;
    array_reserve(e, array, count, 8);
    e.mem.set_i32(array + 4, count);
    let mut index = 0i32;
    while index < count {
        let byte = e.mem.u8(source.wrapping_add(index as u32));
        let (low, high) = convert(byte);
        let data = e.mem.u32(array);
        let element = data.wrapping_add((index as u32).wrapping_mul(8));
        e.mem.set_u32(element, low);
        e.mem.set_u32(element + 4, high);
        index += 1;
    }
}
pub const STRING_MAP_FIND_ITERATOR: u32 = 0x00d8_7580;
fn class_member_record(e: &mut Engine, class: u32, index: i32) -> u32 {
    let total = e.vcall(class, 0x24, &args![]).i32();
    let mut remaining = index
        .wrapping_sub(total)
        .wrapping_add(e.mem.i32(class + 0x2c));
    let mut owner = class;
    loop {
        if remaining >= 0 {
            let members = e.mem.u32(owner + 0x28);
            return members.wrapping_add((remaining as u32).wrapping_mul(0x18));
        }
        owner = e.mem.u32(owner + 0x18);
        if owner == 0 {
            return e.mem.u32(class + 0x28).wrapping_sub(0x18);
        }
        remaining = remaining.wrapping_add(e.mem.i32(owner + 0x2c));
    }
}
fn release_member_handles(e: &mut Engine, records: u32, count: i32) {
    let mut handle_slot = records.wrapping_add(4);
    let mut left = count;
    while left != 0 {
        let handle = e.mem.u32(handle_slot);
        if handle != 0 {
            e.call(REMOVE_REFERENCE, &args![handle]);
        }
        e.mem.set_u32(handle_slot, 0);
        handle_slot = handle_slot.wrapping_add(0x18);
        left -= 1;
    }
}
fn read_access_make_array(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    info: u32,
    array_type: u32,
    tuple_size: u32,
) -> u32 {
    let class = e.get(this, HkDataObjectDict::class);
    let world = e.get(class, HkDataClassDict::world).addr();
    let handle = e.mem.u32(info + 4);
    let class_name = e.mem.u32(handle + 8);
    let member_class = e.vcall(world, 0x24, &args![class_name]).u32();
    e.call(0x00dc_7de0, &args![array_type, member_class, tuple_size])
        .u32()
}
pub const STRING_MAP_REMOVE: u32 = 0x00d8_7820;
// Typed from 00dc73f0
pub fn hk_data_world_dict_rename_class_member(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    class_handle: u32,
    old_name: u32,
    new_name: u32,
) {
    let class_address = e.mem.u32(class_handle);
    let tracker_address = world_tracker(e, this);
    let old_interned = intern_name(e, tracker_address, old_name);
    let tracker_address = world_tracker(e, this);
    let new_interned = intern_name(e, tracker_address, new_name);
    with_two_arrays(e, |e, objects, struct_arrays| {
        array_init_empty(e, objects);
        let name = typed_call!(
            FAMILY,
            0x00db_a680,
            crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(class_handle))
        );
        let tracker_address = world_tracker(e, this);
        typed_call!(
            FAMILY,
            0x00dc_92d0,
            crate::havok::world_ops::hkdataobjectdict::object_tracker_find_tracked_objects_by_base(
                e,
                tracker_address,
                name,
                1,
                0,
                objects
            )
        );
        let mut i = 0;
        while i < e.mem.i32(objects + 4) {
            let object = e
                .mem
                .u32(e.mem.u32(objects).wrapping_add((i as u32).wrapping_mul(4)));
            let count = e.mem.i32(object + 0x14);
            if count > 0 {
                let records = e.mem.u32(object + 0x10);
                let mut j = 0;
                while j < count {
                    let record = records.wrapping_add((j as u32).wrapping_mul(0x10));
                    if e.mem.u32(record) == old_interned {
                        e.mem.set_u32(record, new_interned);
                        break;
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        array_init_empty(e, struct_arrays);
        let tracker_address = world_tracker(e, this);
        typed_call!(
            FAMILY,
            0x00dc_9180,
            crate::havok::world_ops::hkdataobjectdict::object_tracker_get_tracked_struct_arrays(
                e,
                tracker_address,
                class_address,
                1,
                struct_arrays
            )
        );
        let mut i = 0;
        while i < e.mem.i32(struct_arrays + 4) {
            let array = e.mem.u32(
                e.mem
                    .u32(struct_arrays)
                    .wrapping_add((i as u32).wrapping_mul(4)),
            );
            let count = e.mem.i32(array + 0x10);
            if count > 0 {
                let records = e.mem.u32(array + 0xc);
                let mut j = 0;
                while j < count {
                    let record = records.wrapping_add((j as u32).wrapping_mul(8));
                    if e.mem.u32(record) == old_interned {
                        e.mem.set_u32(record, new_interned);
                        break;
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        let class: Ptr<HkDataClassDict> = Ptr::new(class_address);
        let member_count = e.get(class, HkDataClassDict::member_count);
        let mut index = member_count.wrapping_sub(1);
        let mut found = -1;
        if index >= 0 {
            let members = e.get(class, HkDataClassDict::members).addr();
            let mut record = members.wrapping_add((index as u32).wrapping_mul(0x18));
            loop {
                if e.mem.u32(record) == old_interned {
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
        let members = e.get(class, HkDataClassDict::members).addr();
        let target = members.wrapping_add((found as u32).wrapping_mul(0x18));
        e.mem.set_u32(target, new_interned);
        array_free(e, struct_arrays, 4);
        array_free(e, objects, 4);
    });
}

// Typed from 00dc7600
pub fn hk_data_world_dict_remove_class_member(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    class_handle: u32,
    member_name: u32,
) {
    let class_address = e.mem.u32(class_handle);
    let tracker_address = world_tracker(e, this);
    let interned = intern_name(e, tracker_address, member_name);
    with_two_arrays(e, |e, objects, struct_arrays| {
        array_init_empty(e, objects);
        let name = typed_call!(
            FAMILY,
            0x00db_a680,
            crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(class_handle))
        );
        let tracker_address = world_tracker(e, this);
        typed_call!(
            FAMILY,
            0x00dc_92d0,
            crate::havok::world_ops::hkdataobjectdict::object_tracker_find_tracked_objects_by_base(
                e,
                tracker_address,
                name,
                1,
                0,
                objects
            )
        );
        let mut i = 0;
        while i < e.mem.i32(objects + 4) {
            let object = e
                .mem
                .u32(e.mem.u32(objects).wrapping_add((i as u32).wrapping_mul(4)));
            typed_call!(
                FAMILY,
                0x00dc_90f0,
                crate::havok::link_ops::hkdataobjectdict::hk_data_object_dict_remove_member(
                    e,
                    Ptr::new(object),
                    interned
                )
            );
            i += 1;
        }
        array_init_empty(e, struct_arrays);
        let tracker_address = world_tracker(e, this);
        typed_call!(
            FAMILY,
            0x00dc_9180,
            crate::havok::world_ops::hkdataobjectdict::object_tracker_get_tracked_struct_arrays(
                e,
                tracker_address,
                class_address,
                1,
                struct_arrays
            )
        );
        let mut i = 0;
        while i < e.mem.i32(struct_arrays + 4) {
            let array = e.mem.u32(
                e.mem
                    .u32(struct_arrays)
                    .wrapping_add((i as u32).wrapping_mul(4)),
            );
            typed_call!(FAMILY,0x00dc_8ea0, crate::havok::world_ops::hkdataobjectdict::struct_array_implementation_remove_member(e, array, interned));
            i += 1;
        }
        typed_call!(
            FAMILY,
            0x00dc_9470,
            crate::havok::dispatch_ops::hkdataobjectdict::hk_data_class_dict_remove_member(
                e,
                Ptr::new(class_address),
                interned
            )
        );
        array_free(e, struct_arrays, 4);
        array_free(e, objects, 4);
    });
}

// Typed from 00dc7750
pub fn tracker_teardown_reports_objects_still_referenced_from_outside(
    e: &mut Engine,
    this: Ptr<ObjectTracker>,
) {
    let tracker_address = this.addr();
    e.with_stack(0x20, |e, block| {
        let objects = block.addr();
        let classes = objects + 0x10;
        array_init_empty(e, objects);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let objects_base = e.mem.u32(router);
        e.mem.set_u32(router, objects_base.wrapping_add(0x800));
        e.mem.set_u32(objects, objects_base);
        e.mem.set_u32(objects + 8, 0x8000_0200);
        e.mem.set_u32(objects + 0xc, objects_base);
        array_init_empty(e, classes);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let classes_base = e.mem.u32(router);
        e.mem.set_u32(router, classes_base.wrapping_add(0x100));
        e.mem.set_u32(classes, classes_base);
        e.mem.set_u32(classes + 0xc, classes_base);
        e.mem.set_u32(classes + 8, 0x8000_0040);
        typed_call!(
            FAMILY,
            0x00dc_8fc0,
            crate::havok::hkdataobjectdict_g::multi_map_clear(
                e,
                tracker_address + tracker::DERIVED_MAP
            )
        );
        e.mem.set_u32(tracker_address + 0x2c, 0);
        let object_map = tracker_address + tracker::OBJECT_MAP;
        string_map_for_each(e, tracker_address + tracker::CLASS_MAP, |e, class| {
            array_push_word(e, classes, class);
            let mut index = typed_call!(
                FAMILY,
                0x00dc_8e30,
                crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, object_map, class)
            );
            if index != -1 {
                loop {
                    let entries = e.mem.u32(object_map);
                    let entry = entries.wrapping_add((index as u32).wrapping_mul(8));
                    let object = e.mem.u32(entry);
                    array_push_word(e, objects, object);
                    let entries = e.mem.u32(object_map);
                    index = e
                        .mem
                        .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
                    if index == -1 {
                        break;
                    }
                }
                typed_call!(
                    FAMILY,
                    0x00dc_9030,
                    crate::havok::dispatch_ops::hkdataobjectdict::hk_serialize_multi_map_remove_key(
                        e, object_map, class
                    )
                );
            }
        });
        let mut i = 0;
        while i < e.mem.i32(objects + 4) {
            let object = e
                .mem
                .u32(e.mem.u32(objects).wrapping_add((i as u32).wrapping_mul(4)));
            if e.mem.i16(object + 6) > 0 {
                tracker_report_referenced_object(e, object, 0x760d_3795, 0x6f4);
            }
            typed_call!(
                FAMILY,
                0x00dc_90a0,
                crate::havok::hkdataobjectdict_j::hk_data_object_dict_self_destruct(
                    e,
                    Ptr::new(object)
                )
            );
            i += 1;
        }
        let mut i = 0;
        while i < e.mem.i32(objects + 4) {
            let object = e
                .mem
                .u32(e.mem.u32(objects).wrapping_add((i as u32).wrapping_mul(4)));
            release_object(e, object);
            i += 1;
        }
        let mut i = 0;
        while i < e.mem.i32(classes + 4) {
            let class = e
                .mem
                .u32(e.mem.u32(classes).wrapping_add((i as u32).wrapping_mul(4)));
            release_object(e, class);
            i += 1;
        }
        string_map_for_each(e, tracker_address + tracker::CLASS_HANDLES, |e, record| {
            e.call(REMOVE_REFERENCE, &args![record]);
        });
        string_map_for_each(e, tracker_address + tracker::INTERNED_NAMES, |e, text| {
            typed_call!(
                FAMILY,
                0x00cb_13c0,
                crate::havok::service_ops::hkstring::hk_string_str_free(e, Ptr::new(text))
            );
        });
        if classes_base == e.mem.u32(classes) {
            e.mem.set_u32(classes + 4, 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, classes_base);
        array_free(e, classes, 4);
        if objects_base == e.mem.u32(objects) {
            e.mem.set_u32(objects + 4, 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, objects_base);
        array_free(e, objects, 4);
    });
    multi_map_destroy(e, tracker_address + tracker::ARRAY_MAP);
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(
            e,
            Ptr::new(tracker_address + tracker::CLASS_HANDLES)
        )
    );
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(
            e,
            Ptr::new(tracker_address + tracker::INTERNED_NAMES)
        )
    );
    multi_map_destroy(e, tracker_address + tracker::OBJECT_MAP);
    multi_map_destroy(e, tracker_address + tracker::DERIVED_MAP);
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(
            e,
            Ptr::new(tracker_address + tracker::CLASS_MAP)
        )
    );
}

// Typed from 00dc7c40
pub fn hk_data_world_dict_new_object(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    class_handle: u32,
) -> u32 {
    let allocator = router_allocator(e);
    let object = e.vcall(allocator, 4, &args![0x1cu32]).u32();
    let object_ptr: Ptr<HkDataObjectDict> = Ptr::new(object);
    e.set(object_ptr, HkDataObjectDict::memory_size, 0x1c);
    e.set(object_ptr, HkDataObjectDict::external_count, 0);
    e.set(object_ptr, HkDataObjectDict::reference_count, 0);
    e.mem.set_u32(object, 0x010d_6ee4);
    let class = e.mem.u32(class_handle);
    if class != 0 {
        add_object_reference(e, class);
    }
    e.mem.set_u32(object + 0xc, class);
    e.mem.set_u32(object + 0x10, 0);
    e.mem.set_u32(object + 0x14, 0);
    e.mem.set_u32(object + 0x18, 0x8000_0000);
    add_object_reference(e, object);
    let tracker_address = world_tracker(e, this);
    let key = e.vcall(object, 8, &args![]).u32();
    e.with_stack(4, |e, held| {
        e.mem.set_u32(held.addr(), object);
        typed_call!(FAMILY,0x00dc_9ec0, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_insert(e, Ptr::new(tracker_address + tracker::OBJECT_MAP), key, Ptr::new(held.addr())));
    });
    if e.mem.u32(tracker_address + 0x2c) == 0 {
        e.mem.set_u32(tracker_address + 0x2c, object);
    }
    object
}

// Typed from 00dc7cc0
pub fn hk_data_world_dict_set_class_parent(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    class_handle: u32,
    parent_handle: u32,
) {
    let class_address = e.mem.u32(class_handle);
    let answer = e.vcall(class_address, 0x10, &args![]).u32();
    let class_address = e.mem.u32(class_handle);
    let parent = e.mem.u32(parent_handle);
    let parent_field = class_address + 0x18;
    if parent != 0 {
        add_object_reference(e, parent);
    }
    let old_parent = e.mem.u32(parent_field);
    release_object_if_set(e, old_parent);
    e.mem.set_u32(parent_field, parent);
    let tracker_address = world_tracker(e, this);
    let class_address = e.mem.u32(class_handle);
    e.call(0x00dc_aaf0, &args![tracker_address, answer, class_address]);
}

// Typed from 00dc7d20
pub fn hk_data_world_dict_add_class_member(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    class_handle: u32,
    name: u32,
    member_type: u32,
    class_name: u32,
    extra: u32,
) {
    let class_address = e.mem.u32(class_handle);
    let tracker_address = world_tracker(e, this);
    let interned = intern_name(e, tracker_address, name);
    let existing = e.vcall(class_address, 0x20, &args![name]).i32();
    if existing != -1 {
        typed_call!(
            FAMILY,
            0x00dc_9470,
            crate::havok::dispatch_ops::hkdataobjectdict::hk_data_class_dict_remove_member(
                e,
                Ptr::new(class_address),
                interned
            )
        );
    }
    let tracker_address = world_tracker(e, this);
    e.with_stack(4, |e, handle| {
        typed_call!(
            FAMILY,
            0x00dc_8d70,
            crate::havok::world_ops::hkdataobjectdict::object_tracker_intern_class_name_handle(
                e,
                tracker_address,
                handle.addr(),
                class_name
            )
        );
        typed_call!(
            FAMILY,
            0x00dc_9f20,
            crate::havok::world_ops::hkdataobjectdict::hk_data_class_dict_add_member(
                e,
                Ptr::new(class_address),
                interned,
                member_type,
                handle.addr(),
                extra
            )
        );
        let held = e.mem.u32(handle.addr());
        if held != 0 {
            e.call(REMOVE_REFERENCE, &args![held]);
        }
    });
}

// Typed from 00dc8030
pub fn hk_data_world_dict_construct(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
) -> Ptr<HkDataWorldDict> {
    e.set(this, HkDataWorldDict::kind, 1);
    e.mem.set_u32(this.addr(), 0x010d_7510);
    let allocator = router_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x88u32]).u32();
    let tracker_ptr = if block != 0 {
        e.call(0x00dc_7fd0, &args![block]).ptr::<ObjectTracker>()
    } else {
        Ptr::NULL
    };
    e.set(this, HkDataWorldDict::tracker, tracker_ptr);
    this
}

// Typed from 00dc80c0
pub fn hk_data_world_dict_new_class(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    description: u32,
) -> u32 {
    let world = this.addr();
    let allocator = router_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x40u32]).u32();
    e.mem.set_u16(block + 4, 0x40);
    let name = e.mem.u32(description);
    let version = e.mem.u32(description + 4);
    let class = typed_call!(
        FAMILY,
        0x00dc_abb0,
        crate::havok::link_ops::hkdataobjectdict::hk_data_class_dict_construct(
            e, block, world, name, version
        )
    );
    let parent_name = e.mem.u32(description + 8);
    if parent_name != 0 {
        let tracker_address = world_tracker(e, this);
        let parent = typed_call!(
            FAMILY,
            0x00d8_7800,
            crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
                e,
                Ptr::new(tracker_address + tracker::CLASS_MAP),
                Ptr::new(parent_name),
                0u32
            )
        );
        if parent != 0 {
            add_object_reference(e, parent);
        }
        let old_parent = e.mem.u32(class + 0x18);
        release_object_if_set(e, old_parent);
        e.mem.set_u32(class + 0x18, parent);
    }
    add_object_reference(e, class);
    let tracker_address = world_tracker(e, this);
    typed_call!(
        FAMILY,
        0x00dc_a820,
        crate::havok::world_ops::hkdataobjectdict::object_tracker_track_class(
            e,
            tracker_address,
            class
        )
    );
    let member_count = e.mem.i32(description + 0x10);
    if member_count > 0 {
        e.with_stack(4, |e, handle| {
            let mut index = 0;
            let mut offset = 0u32;
            loop {
                let member = e.mem.u32(description + 0xc).wrapping_add(offset);
                let tracker_address = world_tracker(e, this);
                let member_name = e.mem.u32(member);
                let interned = intern_name(e, tracker_address, member_name);
                let member_type = e.mem.u32(member + 4);
                let extra = e.mem.u32(member + 8);
                let class_name = e.mem.u32(member + 0xc);
                let tracker_address = world_tracker(e, this);
                typed_call!(FAMILY,0x00dc_8d70, crate::havok::world_ops::hkdataobjectdict::object_tracker_intern_class_name_handle(e, tracker_address, handle.addr(), class_name));
                typed_call!(FAMILY,0x00dc_9f20, crate::havok::world_ops::hkdataobjectdict::hk_data_class_dict_add_member(e, Ptr::new(class), interned, member_type, handle.addr(), extra));
                let held = e.mem.u32(handle.addr());
                if held != 0 {
                    e.call(REMOVE_REFERENCE, &args![held]);
                }
                offset = offset.wrapping_add(0x10);
                index += 1;
                e.mem.set_u32(handle.addr(), 0);
                if index >= member_count {
                    break;
                }
            }
        });
    }
    class
}

// Typed from 00dc8270
pub fn hk_data_world_dict_wrap_class(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    hk_class: u32,
) -> u32 {
    visit_hk_data_world_dict_wrap_class(e, this, hk_class)
}

fn visit_hk_data_world_dict_wrap_class(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    hk_class: u32,
) -> u32 {
    let world = this.addr();
    let allocator = router_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x40u32]).u32();
    e.mem.set_u16(block + 4, 0x40);
    let version = typed_call!(
        FAMILY,
        0x00d4_7120,
        crate::havok::fields::hk_class_get_described_version(e, Ptr::new(hk_class))
    );
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(hk_class))
    );
    let class = typed_call!(
        FAMILY,
        0x00dc_abb0,
        crate::havok::link_ops::hkdataobjectdict::hk_data_class_dict_construct(
            e, block, world, name, version
        )
    );
    let parent_class = typed_call!(
        FAMILY,
        0x00d4_6d50,
        crate::havok::fields::hk_class_get_parent(e, Ptr::new(hk_class))
    );
    if parent_class != 0 {
        let parent_class = typed_call!(
            FAMILY,
            0x00d4_6d50,
            crate::havok::fields::hk_class_get_parent(e, Ptr::new(hk_class))
        );
        let parent_name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(parent_class))
        );
        let tracker_address = world_tracker(e, this);
        let mut parent = 0;
        if parent_name != 0 {
            parent = typed_call!(
                FAMILY,
                0x00d8_7800,
                crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
                    e,
                    Ptr::new(tracker_address + tracker::CLASS_MAP),
                    Ptr::new(parent_name),
                    0u32
                )
            );
        }
        if parent == 0 {
            let parent_class = typed_call!(
                FAMILY,
                0x00d4_6d50,
                crate::havok::fields::hk_class_get_parent(e, Ptr::new(hk_class))
            );
            parent = visit_hk_data_world_dict_wrap_class(e, this, parent_class);
        }
        if parent != 0 {
            add_object_reference(e, parent);
        }
        let old_parent = e.mem.u32(class + 0x18);
        release_object_if_set(e, old_parent);
        e.mem.set_u32(class + 0x18, parent);
    }
    add_object_reference(e, class);
    let tracker_address = world_tracker(e, this);
    typed_call!(
        FAMILY,
        0x00dc_a820,
        crate::havok::world_ops::hkdataobjectdict::object_tracker_track_class(
            e,
            tracker_address,
            class
        )
    );
    let count = typed_call!(
        FAMILY,
        0x00d4_6f70,
        crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(hk_class))
    );
    if count <= 0 {
        return class;
    }
    // The locals the exe passes by address: the handle (+0), three out words (+0xc, +0x10,
    // +0x14) and two `hkClassMemberAccessor` objects (+0x24, +0x2c).
    e.with_stack(0x34, |e, locals| {
        let handle_slot = locals.addr();
        let mut index = 0i32;
        loop {
            let member = typed_call!(FAMILY,0x00d4_6f80, crate::havok::reflection::hk_class_get_declared_member(e, Ptr::new(hk_class), index));
            let mut member_type = 0u32;
            e.call(ADD_REFERENCE, &args![DEFAULT_CLASS_HANDLE]);
            let mut handle = DEFAULT_CLASS_HANDLE;
            e.mem.set_u32(handle_slot, handle);
            if e.mem.u16(member + 0x10) & 0x400 != 0x400 {
                let raw_type = u32::from(e.mem.u8(member + 0xc));
                let raw_subtype = u32::from(e.mem.u8(member + 0xd));
                let array_size = typed_call!(FAMILY,0x00d8_6940, crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(e, Ptr::new(member))) as u32;
                let member_class = typed_call!(FAMILY,0x00d8_6920, crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member)));
                member_type = typed_call!(FAMILY,0x00dc_1c50, crate::havok::sdk::hkdataobjectutil::hk_data_object_util_get_type_from_member_type(e, raw_type, raw_subtype, Ptr::new(member_class), array_size));
                let member_class = typed_call!(FAMILY,0x00d8_6920, crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member)));
                if member_class != 0 {
                    let attribute_name = e.mem.u32(DATA_OBJECT_TYPE_NAME);
                    let attribute = typed_call!(FAMILY,0x00d8_6960, crate::havok::object_ops::hkclassmember::hk_class_member_get_attribute(e, Ptr::new(member), attribute_name));
                    if attribute != 0 {
                        handle = wrap_class_attribute_handle(
                            e,
                            this,
                            attribute,
                            handle_slot + 0x24,
                            handle_slot + 0x0c,
                            handle_slot,
                        );
                    } else {
                        let attribute_name = e.mem.u32(DATA_OBJECT_TYPE_NAME);
                        let member_class = typed_call!(FAMILY,0x00d8_6920, crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member)));
                        let class_attribute = typed_call!(FAMILY,0x00d4_7260, crate::havok::reflection::hk_class_get_attribute(e, Ptr::new(member_class), attribute_name));
                        if class_attribute != 0 {
                            handle = wrap_class_attribute_handle(
                                e,
                                this,
                                class_attribute,
                                handle_slot + 0x2c,
                                handle_slot + 0x10,
                                handle_slot,
                            );
                        } else {
                            let member_class =
                                typed_call!(FAMILY,0x00d8_6920, crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member)));
                            let class_name = typed_call!(FAMILY,0x00d4_6d40, crate::havok::reflection::hk_class_get_name(e, Ptr::new(member_class)));
                            let tracker_address = world_tracker(e, this);
                            let out = handle_slot + 0x14;
                            let result = typed_call!(FAMILY,0x00dc_8d70, crate::havok::world_ops::hkdataobjectdict::object_tracker_intern_class_name_handle(e, tracker_address, out, class_name));
                            handle = adopt_class_handle(e, result, out, handle_slot);
                        }
                    }
                }
            }
            let member_name = e.mem.u32(member);
            let tracker_address = world_tracker(e, this);
            let interned = intern_name(e, tracker_address, member_name);
            let array_size = typed_call!(FAMILY,0x00d8_6940, crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(e, Ptr::new(member))) as u32;
            typed_call!(FAMILY,0x00dc_9f20, crate::havok::world_ops::hkdataobjectdict::hk_data_class_dict_add_member(e, Ptr::new(class), interned, member_type, handle_slot, array_size));
            if handle != 0 {
                e.call(REMOVE_REFERENCE, &args![handle]);
            }
            index += 1;
            let count = typed_call!(FAMILY,0x00d4_6f70, crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(hk_class)));
            if index >= count {
                break;
            }
        }
    });
    class
}

// Typed from 00dc85a0
pub fn hk_data_world_dict_copy_class_from_world(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    class_name: u32,
    source_world: u32,
) -> u32 {
    visit_hk_data_world_dict_copy_class_from_world(e, this, class_name, source_world)
}

fn visit_hk_data_world_dict_copy_class_from_world(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    class_name: u32,
    source_world: u32,
) -> u32 {
    let world = this.addr();
    let existing = e.vcall(world, 0x24, &args![class_name]).u32();
    if existing != 0 {
        return existing;
    }
    // The locals of the exe frame: the parent handle (+0x00), the new class handle (+0x0c),
    // the member-info array (+0x14), the description (+0x20: name, version, parent name, then
    // the member array +0x2c) and the source class handle (+0x3c).
    e.with_stack(0x40, |e, frame| {
        let base = frame.addr();
        let parent_handle = base;
        let new_class_handle = base + 0x0c;
        let infos = base + 0x14;
        let description = base + 0x20;
        let members = base + 0x2c;
        let source_class = base + 0x3c;
        let source_impl = e.vcall(source_world, 0x24, &args![class_name]).u32();
        typed_call!(
            FAMILY,
            0x00db_a650,
            crate::havok::hkdataobject_a::hk_data_class_constructor(
                e,
                Ptr::new(source_class),
                source_impl
            )
        );
        e.mem.set_u32(members, 0);
        e.mem.set_u32(members + 4, 0);
        e.mem.set_u32(members + 8, 0x8000_0000);
        let name = typed_call!(
            FAMILY,
            0x00db_a680,
            crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(source_class))
        );
        e.mem.set_u32(description, name);
        let version = typed_call!(
            FAMILY,
            0x00db_a690,
            crate::havok::hkdataobject_a::hk_data_class_get_version(e, Ptr::new(source_class))
        );
        e.mem.set_u32(description + 4, version);
        typed_call!(
            FAMILY,
            0x00db_a6a0,
            crate::havok::hkdataobject_a::hk_data_class_get_parent(
                e,
                Ptr::new(source_class),
                Ptr::new(parent_handle)
            )
        );
        if !typed_call!(
            FAMILY,
            0x00db_a670,
            crate::havok::hkdataobject_a::hk_data_class_is_null(e, Ptr::new(parent_handle))
        ) {
            let parent_name = typed_call!(
                FAMILY,
                0x00db_a680,
                crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(parent_handle))
            );
            e.mem.set_u32(description + 8, parent_name);
            let own_name = e.mem.u32(description);
            let found = e.vcall(world, 0x24, &args![own_name]).u32();
            if found != 0 {
                typed_call!(
                    FAMILY,
                    0x00db_a660,
                    crate::havok::hkdataobject_a::hk_data_class_destructor(
                        e,
                        Ptr::new(parent_handle)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00db_a490,
                    crate::havok::patching_ops::hkversionpatchmanager::releases_the_record_array(
                        e,
                        Ptr::new(description)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00db_a660,
                    crate::havok::hkdataobject_a::hk_data_class_destructor(
                        e,
                        Ptr::new(source_class)
                    )
                );
                return found;
            }
        } else {
            e.mem.set_u32(description + 8, 0);
        }
        let new_class = e.vcall(world, 0xc, &args![description]).u32();
        let declared = typed_call!(
            FAMILY,
            0x00db_a6f0,
            crate::havok::hkdataobject_a::hk_data_class_get_num_declared_members(
                e,
                Ptr::new(source_class)
            )
        );
        e.mem.set_u32(infos, 0);
        e.mem.set_u32(infos + 4, 0);
        e.mem.set_u32(infos + 8, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let temp_allocator = e.mem.u32(router + 0xc);
        let (data, size, capacity_word) = if declared == 0 {
            (0, 0, 0x8000_0000)
        } else {
            e.mem.set_i32(base + 4, declared.wrapping_mul(20));
            let data = e.vcall(temp_allocator, 0xc, &args![base + 4]).u32();
            let size = e.mem.i32(base + 4) / 20;
            (
                data,
                size,
                if size != 0 { size as u32 } else { 0x8000_0000 },
            )
        };
        e.mem.set_u32(infos, data);
        e.mem.set_i32(infos + 4, size);
        e.mem.set_u32(infos + 8, capacity_word);
        if size > 0 {
            let mut element = data;
            let mut left = size;
            loop {
                if element != 0 {
                    for word in 0..5 {
                        e.mem.set_u32(element + 4 * word, 0);
                    }
                }
                element = element.wrapping_add(0x14);
                left -= 1;
                if left == 0 {
                    break;
                }
            }
        }
        typed_call!(
            FAMILY,
            0x00db_af10,
            crate::havok::hkdataobject_d::class_get_all_declared_member_info(
                e,
                Ptr::new(source_class),
                Ptr::new(infos)
            )
        );
        let info_count = e.mem.i32(infos + 4);
        array_reserve(e, members, info_count, 0x10);
        typed_call!(
            FAMILY,
            0x00db_a650,
            crate::havok::hkdataobject_a::hk_data_class_constructor(
                e,
                Ptr::new(new_class_handle),
                new_class
            )
        );
        if e.mem.i32(infos + 4) > 0 {
            let mut index = 0i32;
            let mut offset = 0u32;
            loop {
                let info = e.mem.u32(infos).wrapping_add(offset);
                let mut member_class_name = 0;
                if e.mem.u32(info + 0xc) != 0 {
                    let handle_impl = e.mem.u32(info + 0xc);
                    member_class_name = e.vcall(handle_impl, 8, &args![]).u32();
                    visit_hk_data_world_dict_copy_class_from_world(
                        e,
                        this,
                        member_class_name,
                        source_world,
                    );
                }
                let member_name = e.mem.u32(info);
                let member_type = e.mem.u32(info + 8);
                let extra = e.mem.u32(info + 0x10);
                typed_call!(
                    FAMILY,
                    0x00dc_7d20,
                    crate::havok::world_ops::hkdataobjectdict::hk_data_world_dict_add_class_member(
                        e,
                        this.cast(),
                        new_class_handle,
                        member_name,
                        member_type,
                        member_class_name,
                        extra
                    )
                );
                index += 1;
                offset = offset.wrapping_add(0x14);
                if index >= e.mem.i32(infos + 4) {
                    break;
                }
            }
        }
        typed_call!(
            FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(new_class_handle))
        );
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let temp_allocator = e.mem.u32(router + 0xc);
        let capacity_word = e.mem.u32(infos + 8);
        e.mem.set_u32(infos + 4, 0);
        if capacity_word & 0x8000_0000 == 0 {
            let bytes = (capacity_word & 0x3fff_ffff).wrapping_mul(20);
            let data = e.mem.u32(infos);
            e.vcall(temp_allocator, 0x10, &args![data, bytes]);
        }
        typed_call!(
            FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(parent_handle))
        );
        e.mem.set_u32(infos, 0);
        e.mem.set_u32(infos + 8, 0x8000_0000);
        let allocator = router_allocator(e);
        let capacity_word = e.mem.u32(members + 8);
        e.mem.set_u32(members + 4, 0);
        if capacity_word & 0x8000_0000 == 0 {
            let bytes = (capacity_word & 0x3fff_ffff) << 4;
            let data = e.mem.u32(members);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(members, 0);
        e.mem.set_u32(members + 8, 0x8000_0000);
        typed_call!(
            FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(source_class))
        );
        new_class
    })
}

// Typed from 00dc8870
pub fn hk_data_world_dict_remove_class(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    class_handle: u32,
) {
    let class = e.mem.u32(class_handle);
    e.with_stack(4, |e, empty| {
        typed_call!(
            FAMILY,
            0x00db_a650,
            crate::havok::hkdataobject_a::hk_data_class_constructor(
                e,
                Ptr::new(empty.addr()),
                0u32
            )
        );
        let word = e.mem.u32(empty.addr());
        e.mem.set_u32(class_handle, word);
        typed_call!(
            FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(empty.addr()))
        );
    });
    let tracker_address = world_tracker(e, this);
    typed_call!(
        FAMILY,
        0x00dc_bdd0,
        crate::havok::world_ops::hkdataobjectdict::object_tracker_untrack_class(
            e,
            tracker_address,
            class
        )
    );
    release_object(e, class);
}

// Typed from 00dc88c0
pub fn union_clear_array(e: &mut Engine, array_type: u32, array: u32, count: i32) {
    if array_type & 0x30 != 0 {
        let first = e.mem.u32(array);
        release_object_if_set(e, first);
        return;
    }
    match array_type.wrapping_sub(4) {
        0 | 2 | 3 => {
            let mut index = 0;
            while index < count {
                let slot = array.wrapping_add((index as u32).wrapping_mul(8));
                let pointer = e.mem.u32(slot);
                if pointer != 0 {
                    let allocator = router_allocator(e);
                    let size = array_type.wrapping_sub(3) << 4;
                    e.vcall(allocator, 8, &args![pointer, size]);
                    e.mem.set_u32(slot, 0);
                }
                index += 1;
            }
        }
        4 | 5 => {
            let mut index = 0;
            while index < count {
                let slot = array.wrapping_add((index as u32).wrapping_mul(8));
                let object = e.mem.u32(slot);
                if object != 0 {
                    release_object(e, object);
                    e.mem.set_u32(slot, 0);
                }
                index += 1;
            }
        }
        6 => {
            let mut index = 0;
            while index < count {
                let slot = array.wrapping_add((index as u32).wrapping_mul(8));
                let text = e.mem.u32(slot);
                typed_call!(
                    FAMILY,
                    0x00cb_13c0,
                    crate::havok::service_ops::hkstring::hk_string_str_free(e, Ptr::new(text))
                );
                e.mem.set_u32(slot, 0);
                index += 1;
            }
        }
        _ => {}
    }
}

// Typed from 00dc8cd0
pub fn array_of_tuples_implementation_deleting_destructor(
    e: &mut Engine,
    this: Ptr<ArrayOfTuplesImplementation>,
    flags: u8,
) -> Ptr<ArrayOfTuplesImplementation> {
    let address = this.addr();
    let elements = e.get(this, ArrayOfTuplesImplementation::elements).addr();
    e.mem.set_u32(address, 0x010d_6e4c);
    release_object(e, elements);
    e.mem.set_u32(address + 0xc, 0x010d_62f4);
    e.mem.set_u32(address, 0x010d_62f4);
    if flags & 1 != 0 {
        let allocator = router_allocator(e);
        let size = u32::from(e.mem.u16(address + 4));
        e.vcall(allocator, 8, &args![address, size]);
    }
    this
}

// Typed from 00dc8d70
pub fn object_tracker_intern_class_name_handle(
    e: &mut Engine,
    this: u32,
    out: u32,
    name: u32,
) -> u32 {
    e.mem.set_u32(out, 0);
    e.call(ADD_REFERENCE, &args![DEFAULT_CLASS_HANDLE]);
    let held = e.mem.u32(out);
    if held != 0 {
        e.call(REMOVE_REFERENCE, &args![held]);
    }
    e.mem.set_u32(out, DEFAULT_CLASS_HANDLE);
    if name == 0 {
        return out;
    }
    let handles = this + tracker::CLASS_HANDLES;
    let mut record = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(handles),
            Ptr::new(name),
            0u32
        )
    );
    if record == 0 {
        let allocator = router_allocator(e);
        record = e.vcall(allocator, 4, &args![0xcu32]).u32();
        e.mem.set_u16(record + 4, 0xc);
        let interned = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), name);
            let result = typed_call!(FAMILY,0x00dc_8d20, crate::havok::patching_ops::hkversionpatchmanager::hk_version_patch_manager_uid_from_class_version_cache(e, Ptr::new(this), Ptr::new(slot.addr()), name)).addr();
            e.mem.u32(result)
        });
        e.mem.set_u16(record + 6, 1);
        e.mem.set_u32(record, 0x010d_6da0);
        e.mem.set_u32(record + 8, interned);
        e.call(STRING_MAP_INSERT, &args![handles, interned, record]);
    }
    e.call(ADD_REFERENCE, &args![record]);
    let held = e.mem.u32(out);
    if held != 0 {
        e.call(REMOVE_REFERENCE, &args![held]);
    }
    e.mem.set_u32(out, record);
    out
}

// Typed from 00dc8ea0
pub fn struct_array_implementation_remove_member(e: &mut Engine, this: u32, name: u32) {
    let count = e.mem.i32(this + 0x10);
    if count <= 0 {
        return;
    }
    let records = e.mem.u32(this + 0xc);
    let mut index = 0i32;
    let mut record = records;
    while e.mem.u32(record) != name {
        index += 1;
        record = record.wrapping_add(8);
        if index >= count {
            return;
        }
    }
    let array = e.mem.u32(record + 4);
    release_object(e, array);
    let remaining = e.mem.i32(this + 0x10).wrapping_sub(1);
    e.mem.set_i32(this + 0x10, remaining);
    let bytes = remaining.wrapping_sub(index).wrapping_mul(8);
    let data = e.mem.u32(this + 0xc);
    let mut destination = data.wrapping_add((index as u32).wrapping_mul(8));
    if bytes > 0 {
        let mut words = ((bytes as u32).wrapping_sub(1) >> 2).wrapping_add(1);
        while words != 0 {
            let word = e.mem.u32(destination.wrapping_add(8));
            e.mem.set_u32(destination, word);
            destination = destination.wrapping_add(4);
            words -= 1;
        }
    }
}

// Typed from 00dc9180
pub fn object_tracker_get_tracked_struct_arrays(
    e: &mut Engine,
    this: u32,
    class: u32,
    include_derived: u32,
    out: u32,
) {
    visit_object_tracker_get_tracked_struct_arrays(e, this, class, include_derived, out)
}

fn visit_object_tracker_get_tracked_struct_arrays(
    e: &mut Engine,
    this: u32,
    class: u32,
    include_derived: u32,
    out: u32,
) {
    let array_map = this + tracker::ARRAY_MAP;
    let mut index = typed_call!(
        FAMILY,
        0x00dc_8e30,
        crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, array_map, class)
    );
    while index != -1 {
        let entries = e.mem.u32(array_map);
        let entry = entries.wrapping_add((index as u32).wrapping_mul(8));
        let array = e.mem.u32(entry);
        array_push_word(e, out, array);
        let entries = e.mem.u32(array_map);
        index = e
            .mem
            .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
    }
    if include_derived != 0 {
        let derived_map = this + tracker::DERIVED_MAP;
        let mut index = typed_call!(
            FAMILY,
            0x00dc_8e30,
            crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, derived_map, class)
        );
        while index != -1 {
            let entries = e.mem.u32(derived_map);
            let derived = e
                .mem
                .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
            visit_object_tracker_get_tracked_struct_arrays(e, this, derived, include_derived, out);
            let entries = e.mem.u32(derived_map);
            index = e
                .mem
                .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
        }
    }
}

// Typed from 00dc92d0
pub fn object_tracker_find_tracked_objects_by_base(
    e: &mut Engine,
    this: u32,
    class_name: u32,
    include_derived: u32,
    include_arrays: u32,
    out: u32,
) {
    visit_object_tracker_find_tracked_objects_by_base(
        e,
        this,
        class_name,
        include_derived,
        include_arrays,
        out,
    )
}

fn visit_object_tracker_find_tracked_objects_by_base(
    e: &mut Engine,
    this: u32,
    class_name: u32,
    include_derived: u32,
    include_arrays: u32,
    out: u32,
) {
    if class_name == 0 {
        return;
    }
    let class = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(this + tracker::CLASS_MAP),
            Ptr::new(class_name),
            0u32
        )
    );
    if class == 0 {
        return;
    }
    let object_map = this + tracker::OBJECT_MAP;
    let mut index = typed_call!(
        FAMILY,
        0x00dc_8e30,
        crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, object_map, class)
    );
    while index != -1 {
        let entries = e.mem.u32(object_map);
        let object = e
            .mem
            .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
        array_push_word(e, out, object);
        let entries = e.mem.u32(object_map);
        index = e
            .mem
            .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
    }
    if include_arrays != 0 {
        let array_map = this + tracker::ARRAY_MAP;
        let mut index = typed_call!(
            FAMILY,
            0x00dc_8e30,
            crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, array_map, class)
        );
        while index != -1 {
            let entries = e.mem.u32(array_map);
            let array = e
                .mem
                .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
            let mut element = 0i32;
            let mut size = e.vcall(array, 0x14, &args![]).i32();
            while element < size {
                let object = e.vcall(array, 0x50, &args![element]).u32();
                array_push_word(e, out, object);
                element += 1;
                size = e.vcall(array, 0x14, &args![]).i32();
            }
            let entries = e.mem.u32(array_map);
            index = e
                .mem
                .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
        }
    }
    if include_derived != 0 {
        let derived_map = this + tracker::DERIVED_MAP;
        let mut index = typed_call!(
            FAMILY,
            0x00dc_8e30,
            crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, derived_map, class)
        );
        while index != -1 {
            let entries = e.mem.u32(derived_map);
            let derived = e
                .mem
                .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
            let derived_name = e.vcall(derived, 8, &args![]).u32();
            visit_object_tracker_find_tracked_objects_by_base(
                e,
                this,
                derived_name,
                include_derived,
                include_arrays,
                out,
            );
            let entries = e.mem.u32(derived_map);
            index = e
                .mem
                .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
        }
    }
}

// Typed from 00dc9710
pub fn hk_data_object_dict_write_access(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    out: u32,
    name: u32,
    _unused_3: u32,
) -> u32 {
    let class = e.get(this, HkDataObjectDict::class);
    let info = typed_call!(
        FAMILY,
        0x00dc_8e50,
        crate::havok::hkdataobjectdict_l::hk_data_class_dict_get_member_info_by_name(
            e,
            class.cast(),
            name
        )
    );
    if info == 0 {
        e.mem.set_u32(out, 0);
        e.mem.set_i32(out + 4, -1);
        return out;
    }
    let count = e.get(this, HkDataObjectDict::member_count);
    let mut index = 0i32;
    if count > 0 {
        let records = e.get(this, HkDataObjectDict::members).addr();
        let mut record = records;
        while index < count {
            if e.mem.u32(record) == name {
                let member_type = e.mem.u32(info + 0x10);
                let value = ((index as u32) << 4).wrapping_add(records) + 8;
                typed_call!(
                    FAMILY,
                    0x00dc_88c0,
                    crate::havok::world_ops::hkdataobjectdict::union_clear_array(
                        e,
                        member_type,
                        value,
                        1i32
                    )
                );
                e.mem.set_i32(out + 4, index);
                e.mem.set_u32(out, info);
                return out;
            }
            index += 1;
            record = record.wrapping_add(0x10);
        }
    }
    let array = this.addr() + 0x10;
    array_grow_if_full(e, array, 0x10);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let slot = (size << 4).wrapping_add(data);
    if slot != 0 {
        e.mem.set_u32(slot, 0);
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let slot = (size << 4).wrapping_add(data);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.mem.set_u32(slot, name);
    e.mem.set_u32(slot + 8, 0);
    e.mem.set_u32(slot + 0xc, 0);
    e.mem.set_i32(out + 4, count);
    e.mem.set_u32(out, info);
    out
}

// Typed from 00dc9950
pub fn hk_data_object_dict_assign_ov6(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    name: u32,
    values: u32,
    count: i32,
) {
    let member_type = typed_call!(
        FAMILY,
        0x00dc_73e0,
        crate::havok::hkdataobjectdict_b::fn_00dc73e0(e, count as u32)
    );
    e.with_stack(8, |e, access| {
        typed_call!(
            FAMILY,
            0x00dc_9710,
            crate::havok::world_ops::hkdataobjectdict::hk_data_object_dict_write_access(
                e,
                this.cast(),
                access.addr(),
                name,
                member_type
            )
        );
        let allocator = router_allocator(e);
        let bytes = (count as u32).wrapping_mul(4);
        let copy = e.vcall(allocator, 4, &args![bytes]).u32();
        typed_call!(
            FAMILY,
            0x00cb_1260,
            crate::havok::callback_ops::hkstring::hk_string_mem_cpy(
                e,
                Ptr::new(copy),
                Ptr::new(values),
                bytes
            )
        );
        let slot = object_dict_value_slot(e, this, access.addr());
        e.mem.set_u32(slot, copy);
    });
}

// Typed from 00dc9c20
pub fn struct_array_implementation_add_member_impl(
    e: &mut Engine,
    this: u32,
    description: u32,
) -> i32 {
    if e.mem.u32(description + 0x10) == 0 {
        return -1;
    }
    let array = this + 0xc;
    array_grow_if_full(e, array, 8);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let slot = data.wrapping_add(size.wrapping_mul(8));
    if slot != 0 {
        e.mem.set_u32(slot, 0);
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let record = data.wrapping_add(size.wrapping_mul(8));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    let name = e.mem.u32(description);
    e.mem.set_u32(record, name);
    let class = e.mem.u32(this + 0x18);
    let class_name = e.mem.u32(e.mem.u32(description + 4) + 8);
    let owner = e.vcall(class, 4, &args![]).u32();
    let tracker_address = e.mem.u32(owner + 8);
    let class_impl = if class_name == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x00d8_7800,
            crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
                e,
                Ptr::new(tracker_address),
                Ptr::new(class_name),
                0u32
            )
        )
    };
    let member_type = e.mem.u32(description + 0x10);
    let extra = e.mem.u32(description + 0x14);
    let new_array = e
        .call(0x00dc_7de0, &args![member_type, class_impl, extra])
        .u32();
    e.mem.set_u32(record + 4, new_array);
    add_object_reference(e, new_array);
    e.mem.i32(this + 0x10).wrapping_sub(1)
}

// Typed from 00dc9f20
pub fn hk_data_class_dict_add_member(
    e: &mut Engine,
    this: Ptr<HkDataClassDict>,
    name: u32,
    member_type: u32,
    handle: u32,
    extra: u32,
) {
    e.call(ADD_REFERENCE, &args![DEFAULT_CLASS_HANDLE]);
    let held = e.mem.u32(handle);
    if held != 0 {
        e.call(ADD_REFERENCE, &args![held]);
    }
    e.call(REMOVE_REFERENCE, &args![DEFAULT_CLASS_HANDLE]);
    let held = e.mem.u32(handle);
    let array = this.addr() + 0x28;
    array_grow_if_full(e, array, 0x18);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let record = data.wrapping_add(size.wrapping_mul(0x18));
    if record != 0 {
        e.mem.set_u32(record, name);
        if held != 0 {
            e.call(ADD_REFERENCE, &args![held]);
        }
        e.mem.set_u32(record + 4, held);
        e.mem.set_u32(record + 8, 0);
        e.mem.set_u32(record + 0xc, 0);
        e.mem.set_u32(record + 0x10, member_type);
        e.mem.set_u32(record + 0x14, extra);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    if held != 0 {
        e.call(REMOVE_REFERENCE, &args![held]);
    }
}

// Typed from 00dca3c0
pub fn int_array_implementation_set_all_ov3(e: &mut Engine, this: u32, source: u32, count: i32) {
    int_array_set_all_with(e, this, source, count, |byte| (u32::from(byte), 0));
}

// Typed from 00dca6b0
pub fn cstring_array_implementation_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010d_7244);
    let mut index = 0i32;
    while index < e.mem.i32(this + 0x10) {
        let data = e.mem.u32(this + 0xc);
        let text = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        typed_call!(
            FAMILY,
            0x00cb_13c0,
            crate::havok::service_ops::hkstring::hk_string_str_free(e, Ptr::new(text))
        );
        index += 1;
    }
    array_free(e, this + 0xc, 4);
    e.mem.set_u32(this, 0x010d_62f4);
}

// Typed from 00dca820
pub fn object_tracker_track_class(e: &mut Engine, this: u32, class: u32) {
    let parent = e.vcall(class, 0x10, &args![]).u32();
    let name = e.vcall(class, 8, &args![]).u32();
    let iterator = e.call(STRING_MAP_FIND_ITERATOR, &args![this, name]).u32();
    if !string_map_is_valid(e, this, iterator) {
        let name = e.vcall(class, 8, &args![]).u32();
        e.call(STRING_MAP_INSERT, &args![this, name, class]);
        if parent != 0 {
            e.with_stack(4, |e, held| {
                e.mem.set_u32(held.addr(), class);
                typed_call!(FAMILY,0x00dc_9ec0, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_insert(e, Ptr::new(this + tracker::DERIVED_MAP), parent, Ptr::new(held.addr())));
            });
        }
    }
}

// Typed from 00dcac80
pub fn hk_data_class_dict_is_super_class(
    e: &mut Engine,
    this: Ptr<HkDataClassDict>,
    out: u32,
    other: u32,
) -> u32 {
    let mut candidate = other;
    while candidate != 0 {
        let name = e.vcall(candidate, 8, &args![]).u32();
        let world = e.get(this, HkDataClassDict::world);
        let tracker_address = world_tracker(e, world);
        let interned = intern_name(e, tracker_address, name);
        let own_handle = e.mem.u32(this.addr() + 0x10);
        if interned == e.mem.u32(own_handle + 8) {
            e.mem.set_u8(out, 1);
            return out;
        }
        candidate = e.vcall(candidate, 0x10, &args![]).u32();
    }
    e.mem.set_u8(out, 0);
    out
}

// Typed from 00dcada0
pub fn hk_data_class_dict_get_member_index_by_name(
    e: &mut Engine,
    this: Ptr<HkDataClassDict>,
    name: u32,
) -> i32 {
    let world = e.get(this, HkDataClassDict::world);
    let tracker_address = world_tracker(e, world);
    let interned = intern_name(e, tracker_address, name);
    let mut class = this;
    loop {
        let count = e.get(class, HkDataClassDict::member_count);
        let mut index = 0;
        if count > 0 {
            let mut record = e.get(class, HkDataClassDict::members).addr();
            while index < count {
                if e.mem.u32(record) == interned {
                    let declared = e.vcall(class.addr(), 0x18, &args![]).i32();
                    let total = e.vcall(class.addr(), 0x24, &args![]).i32();
                    return index.wrapping_sub(declared).wrapping_add(total);
                }
                index += 1;
                record = record.wrapping_add(0x18);
            }
        }
        class = e.get(class, HkDataClassDict::parent);
        if class.is_null() {
            return -1;
        }
    }
}

// Typed from 00dcaeb0
pub fn struct_array_implementation_construct(e: &mut Engine, this: u32, class: u32) -> u32 {
    e.mem.set_u16(this + 6, 0);
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this, 0x010d_73fc);
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this + 0x14, 0x8000_0000);
    if class != 0 {
        add_object_reference(e, class);
    }
    e.mem.set_u32(this + 0x18, class);
    e.mem.set_u32(this + 0x1c, 0);
    let class_now = e.mem.u32(this + 0x18);
    let total = e.vcall(class_now, 0x24, &args![]).i32();
    let mut index = 0i32;
    if total > 0 {
        loop {
            let class_now = e.mem.u32(this + 0x18);
            let record = class_member_record(e, class_now, index);
            typed_call!(FAMILY,0x00dc_9c20, crate::havok::world_ops::hkdataobjectdict::struct_array_implementation_add_member_impl(e, this, record));
            index += 1;
            let class_now = e.mem.u32(this + 0x18);
            let total = e.vcall(class_now, 0x24, &args![]).i32();
            if index >= total {
                break;
            }
        }
    }
    let class_now = e.mem.u32(this + 0x18);
    let owner = e.vcall(class_now, 4, &args![]).u32();
    let tracker_address = e.mem.u32(owner + 8);
    let key = e.vcall(this, 0x18, &args![]).u32();
    e.with_stack(4, |e, held| {
        e.mem.set_u32(held.addr(), this);
        typed_call!(FAMILY,0x00dc_9ec0, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_insert(e, Ptr::new(tracker_address + tracker::ARRAY_MAP), key, Ptr::new(held.addr())));
    });
    this
}

// Typed from 00dcb5d0
pub fn struct_array_implementation_find_or_add(e: &mut Engine, this: u32, name: u32) -> i32 {
    let class = e.mem.u32(this + 0x18);
    let world = e.mem.u32(class + 0xc);
    let tracker_address = e.mem.u32(world + 8);
    let interned = intern_name(e, tracker_address, name);
    let count = e.mem.i32(this + 0x10);
    let mut index = 0;
    if count > 0 {
        let mut record = e.mem.u32(this + 0xc);
        while index < count {
            if e.mem.u32(record) == interned {
                return index;
            }
            index += 1;
            record = record.wrapping_add(8);
        }
    }
    typed_call!(
        FAMILY,
        0x00dc_b550,
        crate::havok::link_ops::hkdataobjectdict::struct_array_implementation_add_member(
            e, this, interned
        )
    )
}

// Typed from 00dcb890
pub fn struct_array_destructor_body_unregisters_and_frees(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010d_73fc);
    let mut index = 0i32;
    while index < e.mem.i32(this + 0x10) {
        let records = e.mem.u32(this + 0xc);
        let array = e
            .mem
            .u32(records.wrapping_add((index as u32).wrapping_mul(8)) + 4);
        release_object(e, array);
        index += 1;
    }
    let class = e.mem.u32(this + 0x18);
    let owner = e.vcall(class, 4, &args![]).u32();
    let tracker_address = e.mem.u32(owner + 8);
    let key = e.vcall(this, 0x18, &args![]).u32();
    let array_map = tracker_address + tracker::ARRAY_MAP;
    let mut entry = typed_call!(
        FAMILY,
        0x00dc_8e30,
        crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, array_map, key)
    );
    while entry != -1 {
        let entries = e.mem.u32(array_map);
        if e.mem
            .u32(entries.wrapping_add((entry as u32).wrapping_mul(8)))
            == this
        {
            typed_call!(FAMILY,0x00dc_b4b0, crate::havok::dispatch_ops::hkdataobjectdict::hk_serialize_multi_map_remove_by_index(e, array_map, key, entry));
            break;
        }
        entry = e
            .mem
            .i32(entries.wrapping_add((entry as u32).wrapping_mul(8)) + 4);
    }
    let class = e.mem.u32(this + 0x18);
    release_object_if_set(e, class);
    e.mem.set_u32(this + 0x18, 0);
    array_free(e, this + 0xc, 8);
    e.mem.set_u32(this, 0x010d_62f4);
}

// Typed from 00dcb990
pub fn class_clear_releases_the_handles_and_the_pointer_blocks(e: &mut Engine, this: u32) {
    let member_count = e.mem.i32(this + 0x2c);
    let members = e.mem.u32(this + 0x28);
    if member_count > 0 {
        release_member_handles(e, members, member_count);
    }
    e.mem.set_u32(this + 0x2c, 0);
    let mut index = 0i32;
    while index < e.mem.i32(this + 0x20) {
        let block = e.mem.u32(
            e.mem
                .u32(this + 0x1c)
                .wrapping_add((index as u32).wrapping_mul(4)),
        );
        if block != 0 {
            let allocator = router_allocator(e);
            let capacity = e.mem.u32(block + 0xc);
            e.mem.set_u32(block + 8, 0);
            if capacity & 0x8000_0000 == 0 {
                let bytes = (capacity & 0x3fff_ffff).wrapping_mul(8);
                let data = e.mem.u32(block + 4);
                e.vcall(allocator, 0x10, &args![data, bytes]);
            }
            e.mem.set_u32(block + 4, 0);
            e.mem.set_u32(block + 0xc, 0x8000_0000);
            let allocator = router_allocator(e);
            e.vcall(allocator, 8, &args![block, 0x10u32]);
        }
        index += 1;
    }
    e.mem.set_u32(this + 0x20, 0);
    e.call(ADD_REFERENCE, &args![DEFAULT_CLASS_HANDLE]);
    let old_handle = e.mem.u32(this + 0x10);
    if old_handle != 0 {
        e.call(REMOVE_REFERENCE, &args![old_handle]);
    }
    e.mem.set_u32(this + 0x10, DEFAULT_CLASS_HANDLE);
}

// Typed from 00dcba40
pub fn hk_data_object_dict_read_access(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    out: u32,
    name: u32,
    _unused_3: u32,
) -> u32 {
    let class = e.get(this, HkDataObjectDict::class);
    let info = typed_call!(
        FAMILY,
        0x00dc_8e50,
        crate::havok::hkdataobjectdict_l::hk_data_class_dict_get_member_info_by_name(
            e,
            class.cast(),
            name
        )
    );
    if info == 0 {
        e.mem.set_u32(out, 0);
        e.mem.set_i32(out + 4, -1);
        return out;
    }
    let count = e.get(this, HkDataObjectDict::member_count);
    let mut found = -1i32;
    let mut index = 0i32;
    if count > 0 {
        let mut record = e.get(this, HkDataObjectDict::members).addr();
        while index < count {
            if e.mem.u32(record) == name {
                found = index;
            }
            index += 1;
            record = record.wrapping_add(0x10);
        }
        if found != -1 {
            e.mem.set_u32(out, info);
            e.mem.set_i32(out + 4, found);
            return out;
        }
    }
    let array = this.addr() + 0x10;
    array_grow_if_full(e, array, 0x10);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let slot = (size << 4).wrapping_add(data);
    if slot != 0 {
        e.mem.set_u32(slot, 0);
    }
    let size = e.mem.u32(array + 4);
    let record = (size << 4).wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.mem.set_u32(record, name);
    let member_type = e.mem.u32(info + 0x10);
    if member_type & 0x10 != 0 {
        let array_object = read_access_make_array(e, this, info, member_type & 0xffff_ffef, 0);
        e.mem.set_u32(record + 8, array_object);
        add_object_reference(e, array_object);
    } else if member_type & 0x20 != 0 {
        let array_object = read_access_make_array(e, this, info, member_type & 0xffff_ffdf, 0);
        e.mem.set_u32(record + 8, array_object);
        let extra = e.mem.u32(info + 0x14);
        e.vcall(array_object, 0x10, &args![extra]);
        add_object_reference(e, array_object);
    } else if member_type == 8 {
        e.mem.set_u32(record + 8, 0);
    } else {
        e.mem.set_u32(record + 8, 0);
        e.mem.set_u32(record + 0xc, 0);
    }
    e.mem.set_u32(out, info);
    e.mem.set_i32(out + 4, count);
    out
}

// Typed from 00dcbd40
pub fn hk_data_object_dict_assign_ov8(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    name: u32,
    source: u32,
) {
    let source_object: Ptr<HkDataObjectDict> = Ptr::new(e.mem.u32(source));
    let source_name = e.mem.u32(source + 4);
    e.with_stack(8, |e, access| {
        typed_call!(
            FAMILY,
            0x00dc_ba40,
            crate::havok::world_ops::hkdataobjectdict::hk_data_object_dict_read_access(
                e,
                source_object,
                access.addr(),
                source_name,
                0
            )
        );
        let source_index = e.mem.u32(access.addr() + 4);
        let source_records = e.get(source_object, HkDataObjectDict::members).addr();
        let source_offset = source_index << 4;
        let value_low = e.mem.u32(source_records.wrapping_add(source_offset) + 8);
        let info = e.mem.u32(access.addr());
        if e.mem.u8(info + 0x10) & 0x18 != 0 && value_low != 0 {
            add_object_reference(e, value_low);
        }
        let member_type = e.mem.u32(info + 0x10);
        typed_call!(
            FAMILY,
            0x00dc_9710,
            crate::havok::world_ops::hkdataobjectdict::hk_data_object_dict_write_access(
                e,
                this.cast(),
                access.addr(),
                name,
                member_type
            )
        );
        let source_records = e.get(source_object, HkDataObjectDict::members).addr();
        let value_low = e.mem.u32(source_records.wrapping_add(source_offset) + 8);
        let destination_index = e.mem.u32(access.addr() + 4);
        let destination_records = e.get(this, HkDataObjectDict::members).addr();
        let destination = (destination_index << 4).wrapping_add(destination_records);
        e.mem.set_u32(destination + 8, value_low);
        let value_high = e.mem.u32(source_records.wrapping_add(source_offset) + 0xc);
        e.mem.set_u32(destination + 0xc, value_high);
    });
}

// Typed from 00dcbdd0
pub fn object_tracker_untrack_class(e: &mut Engine, this: u32, class: u32) {
    visit_object_tracker_untrack_class(e, this, class)
}

fn visit_object_tracker_untrack_class(e: &mut Engine, this: u32, class: u32) {
    let name = e.vcall(class, 8, &args![]).u32();
    let registered = if name != 0 {
        typed_call!(
            FAMILY,
            0x00d8_7800,
            crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
                e,
                Ptr::new(this),
                Ptr::new(name),
                0u32
            )
        )
    } else {
        0
    };
    e.call(0x00dc_a890, &args![this, class]);
    let registered_parent = e.vcall(registered, 0x10, &args![]).u32();
    if registered_parent != 0 {
        e.with_stack(4, |e, held| {
            e.mem.set_u32(held.addr(), class);
            typed_call!(
                FAMILY,
                0x00dc_8fe0,
                crate::havok::hkdataobjectdict_l::fn_00dc8fe0(
                    e,
                    this + tracker::DERIVED_MAP,
                    registered_parent,
                    held.addr()
                )
            );
        });
    }
    typed_call!(FAMILY,0x00dc_b990, crate::havok::world_ops::hkdataobjectdict::class_clear_releases_the_handles_and_the_pointer_blocks(e, class));
    let derived_map = this + tracker::DERIVED_MAP;
    e.with_stack(0x10, |e, block| {
        let children = block.addr();
        array_init_empty(e, children);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let base = e.mem.u32(router);
        e.mem.set_u32(router, base.wrapping_add(0x100));
        e.mem.set_u32(children, base);
        e.mem.set_u32(children + 0xc, base);
        e.mem.set_u32(children + 8, 0x8000_0040);
        let mut index = typed_call!(
            FAMILY,
            0x00dc_8e30,
            crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, derived_map, class)
        );
        let has_chain = index != -1;
        if has_chain {
            while index != -1 {
                let entries = e.mem.u32(derived_map);
                let child = e
                    .mem
                    .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
                array_push_word(e, children, child);
                let entries = e.mem.u32(derived_map);
                index = e
                    .mem
                    .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
            }
        }
        let mut i = 0;
        while i < e.mem.i32(children + 4) {
            let child = e
                .mem
                .u32(e.mem.u32(children).wrapping_add((i as u32).wrapping_mul(4)));
            visit_object_tracker_untrack_class(e, this, child);
            let child = e
                .mem
                .u32(e.mem.u32(children).wrapping_add((i as u32).wrapping_mul(4)));
            release_object(e, child);
            i += 1;
        }
        if has_chain {
            typed_call!(
                FAMILY,
                0x00dc_9030,
                crate::havok::dispatch_ops::hkdataobjectdict::hk_serialize_multi_map_remove_key(
                    e,
                    derived_map,
                    class
                )
            );
        }
        if base == e.mem.u32(children) {
            e.mem.set_u32(children + 4, 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, base);
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(children + 8);
        e.mem.set_u32(children + 4, 0);
        if capacity & 0x8000_0000 == 0 {
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            let data = e.mem.u32(children);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
    let handles = this + tracker::CLASS_HANDLES;
    let record = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(handles),
            Ptr::new(name),
            0u32
        )
    );
    typed_call!(
        FAMILY,
        0x00d8_7820,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_remove(
            e,
            Ptr::new(handles),
            Ptr::new(name)
        )
    );
    e.call(REMOVE_REFERENCE, &args![record]);
    typed_call!(
        FAMILY,
        0x00d8_7820,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_remove(
            e,
            Ptr::new(this),
            Ptr::new(name)
        )
    );
}

// Typed from 00dcbfc0
pub fn class_destructor_body_frees_the_arrays_and_releases_parent_and_name(
    e: &mut Engine,
    this: u32,
) {
    e.mem.set_u32(this, 0x010d_73c8);
    typed_call!(FAMILY,0x00dc_b990, crate::havok::world_ops::hkdataobjectdict::class_clear_releases_the_handles_and_the_pointer_blocks(e, this));
    for (array, element_size) in [(0x34u32, 0x18u32), (0x28, 0x18)] {
        let count = e.mem.i32(this + array + 4);
        let records = e.mem.u32(this + array);
        if count > 0 {
            release_member_handles(e, records, count);
        }
        e.mem.set_u32(this + array + 4, 0);
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(this + array + 8);
        if capacity & 0x8000_0000 == 0 {
            let data = e.mem.u32(this + array);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(this + array, 0);
        e.mem.set_u32(this + array + 8, 0x8000_0000);
    }
    array_free(e, this + 0x1c, 4);
    let parent = e.mem.u32(this + 0x18);
    release_object_if_set(e, parent);
    e.mem.set_u32(this + 0x18, 0);
    let handle = e.mem.u32(this + 0x10);
    if handle != 0 {
        e.call(REMOVE_REFERENCE, &args![handle]);
    }
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this, 0x010d_62f4);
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

/// Field offsets of a multi-map (`hkSerializeMultiMap`): an `hkArray` of 8-byte `{value, next}`
/// entries, an `hkMapBase` from key to the first entry, and the head of the free list.
pub mod multi_map {
    pub const ENTRIES: u32 = 0x00;
    pub const MAP: u32 = 0x0c;
    pub const FREE_HEAD: u32 = 0x18;
}
