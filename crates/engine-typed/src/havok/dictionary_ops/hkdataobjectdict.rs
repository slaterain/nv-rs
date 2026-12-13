use crate::havok::world_ops::hkdataobjectdict::tracker;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn add_object_reference(e: &mut Engine, object: u32) {
    let count = e.mem.u32(object + 8).wrapping_add(1);
    e.mem.set_u32(object + 8, count);
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
pub const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
pub const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
pub const STRING_MAP_REMOVE: u32 = 0x00d8_7820;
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
        typed_call!(
            FAMILY,
            0x00d8_74d0,
            crate::havok::native_data_ops::hkstringmap::hk_cached_hash_map_insert(
                e,
                Ptr::new(map),
                Ptr::new(interned),
                interned
            )
        );
    }
    interned
}
pub const STRING_DUP: u32 = 0x00cb_1410;
fn array_init_empty(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    array_grow_if_full(e, array, 4);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn release_object(e: &mut Engine, object: u32) {
    let count = e.mem.u32(object + 8).wrapping_sub(1);
    e.mem.set_u32(object + 8, count);
    if count == 0 {
        e.vcall(object, 0, &args![1u32]);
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
        let stream_now = typed_call!(
            FAMILY,
            0x00cc_0280,
            crate::havok::streaming_ops::hkostream::hk_ostream_shl_ov3(
                e,
                Ptr::new(stream_now),
                count as u32
            )
        )
        .addr();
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
pub const ARRAY_GROW: u32 = 0x00c9_0940;
pub const MULTI_MAP_INSERT: u32 = 0x00dc_9ec0;
// Typed from 00dc7de0
pub fn hk_data_array_dict_create(
    e: &mut Engine,
    array_type: u32,
    class: u32,
    tuple_size: u32,
) -> u32 {
    visit_hk_data_array_dict_create(e, array_type, class, tuple_size)
}

fn visit_hk_data_array_dict_create(
    e: &mut Engine,
    array_type: u32,
    class: u32,
    tuple_size: u32,
) -> u32 {
    if array_type & 0x20 != 0 {
        let inner = visit_hk_data_array_dict_create(e, array_type & 0xffff_ffdf, class, 0);
        let allocator = router_allocator(e);
        let object = e.vcall(allocator, 4, &args![0x28u32]).u32();
        e.mem.set_u16(object + 4, 0x28);
        e.mem.set_u16(object + 6, 0);
        e.mem.set_u32(object + 8, 0);
        e.mem.set_u32(object, 0x010d_6e4c);
        e.mem.set_u16(object + 0x12, 0);
        e.mem.set_u32(object + 0x14, 0);
        e.mem.set_u32(object + 0xc, 0x010d_6db4);
        e.mem.set_u32(object + 0x20, inner);
        e.mem.set_u32(object + 0x24, tuple_size);
        add_object_reference(e, inner);
        let count = e.mem.u32(object + 0x14).wrapping_add(1);
        e.mem.set_u32(object + 0x14, count);
        e.mem.set_u32(object + 0x18, object);
        return object;
    }
    let kind = (array_type & 0xf).wrapping_sub(1);
    if kind > 9 {
        return 0;
    }
    let size = match kind {
        0..=2 | 9 => 0x18u32,
        3 | 5..=7 => 0x1c,
        8 => 0x20,
        _ => return 0,
    };
    let allocator = router_allocator(e);
    let object = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        object + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    match kind {
        0 => typed_call!(
            FAMILY,
            0x00dc_a1c0,
            crate::havok::hkdataobjectdict_d::byte_array_construct(e, object)
        ),
        1 => typed_call!(
            FAMILY,
            0x00dc_a260,
            crate::havok::hkdataobjectdict_e::int_array_implementation_construct(e, object)
        ),
        2 => typed_call!(
            FAMILY,
            0x00dc_a5a0,
            crate::havok::hkdataobjectdict_e::real_array_implementation_construct(e, object)
        ),
        3 => typed_call!(
            FAMILY,
            0x00dc_9a50,
            crate::havok::hkdataobjectdict_e::vec_array_implementation_construct(e, object, 4i32)
        ),
        5 => typed_call!(
            FAMILY,
            0x00dc_9a50,
            crate::havok::hkdataobjectdict_e::vec_array_implementation_construct(e, object, 0xci32)
        ),
        6 => typed_call!(
            FAMILY,
            0x00dc_9a50,
            crate::havok::hkdataobjectdict_e::vec_array_implementation_construct(
                e, object, 0x10i32
            )
        ),
        7 => typed_call!(
            FAMILY,
            0x00dc_a040,
            crate::havok::hkdataobjectdict_h::pointer_array_implementation_construct(
                e, object, class
            )
        ),
        8 => typed_call!(
            FAMILY,
            0x00dc_aeb0,
            crate::havok::world_ops::hkdataobjectdict::struct_array_implementation_construct(
                e, object, class
            )
        ),
        _ => typed_call!(
            FAMILY,
            0x00dc_a650,
            crate::havok::hkdataobjectdict_e::cstring_array_implementation_construct(e, object)
        ),
    }
}

// Typed from 00dc8f20
pub fn clear_class_name(e: &mut Engine, this: u32, old_name: u32, new_name: u32) {
    let class = if old_name == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x00d8_7800,
            crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
                e,
                Ptr::new(this + tracker::CLASS_MAP),
                Ptr::new(old_name),
                0u32
            )
        )
    };
    let mut interned = 0;
    if new_name != 0 {
        interned = intern_string(e, this + tracker::INTERNED_NAMES, new_name);
    }
    if old_name != interned {
        let handles = this + tracker::CLASS_HANDLES;
        let record = typed_call!(
            FAMILY,
            0x00d8_7800,
            crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
                e,
                Ptr::new(handles),
                Ptr::new(old_name),
                0u32
            )
        );
        typed_call!(
            FAMILY,
            0x00d8_7820,
            crate::havok::link_ops::hkstringmap::hk_cached_hash_map_remove(
                e,
                Ptr::new(handles),
                Ptr::new(old_name)
            )
        );
        e.mem.set_u32(record + 8, interned);
        typed_call!(
            FAMILY,
            0x00d8_74d0,
            crate::havok::native_data_ops::hkstringmap::hk_cached_hash_map_insert(
                e,
                Ptr::new(handles),
                Ptr::new(interned),
                record
            )
        );
    }
    typed_call!(
        FAMILY,
        0x00d8_7820,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_remove(
            e,
            Ptr::new(this + tracker::CLASS_MAP),
            Ptr::new(old_name)
        )
    );
    typed_call!(
        FAMILY,
        0x00d8_74d0,
        crate::havok::native_data_ops::hkstringmap::hk_cached_hash_map_insert(
            e,
            Ptr::new(this + tracker::CLASS_MAP),
            Ptr::new(interned),
            class
        )
    );
}

// Typed from 00dca890
pub fn remove_empty_class_tree(e: &mut Engine, this: u32, class: u32) {
    visit_remove_empty_class_tree(e, this, class)
}

fn visit_remove_empty_class_tree(e: &mut Engine, this: u32, class: u32) {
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
    let derived_map = this + tracker::DERIVED_MAP;
    let mut index = typed_call!(
        FAMILY,
        0x00dc_8e30,
        crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, derived_map, class)
    );
    while index != -1 {
        let entries = e.mem.u32(derived_map);
        let child = e
            .mem
            .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
        visit_remove_empty_class_tree(e, this, child);
        let entries = e.mem.u32(derived_map);
        index = e
            .mem
            .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
    }
    let object_map = this + tracker::OBJECT_MAP;
    let mut index = typed_call!(
        FAMILY,
        0x00dc_8e30,
        crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, object_map, registered)
    );
    if index == -1 {
        return;
    }
    e.with_stack(0x10, |e, block| {
        let objects = block.addr();
        array_init_empty(e, objects);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let base = e.mem.u32(router);
        e.mem.set_u32(router, base.wrapping_add(0x800));
        e.mem.set_u32(objects, base);
        e.mem.set_u32(objects + 8, 0x8000_0200);
        e.mem.set_u32(objects + 0xc, base);
        loop {
            let entries = e.mem.u32(object_map);
            let object = e
                .mem
                .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
            array_push_word(e, objects, object);
            let entries = e.mem.u32(object_map);
            index = e
                .mem
                .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
            if index == -1 {
                break;
            }
        }
        let mut i = 0;
        while i < e.mem.i32(objects + 4) {
            let object = e
                .mem
                .u32(e.mem.u32(objects).wrapping_add((i as u32).wrapping_mul(4)));
            if e.mem.u32(this + 0x2c) == object {
                e.mem.set_u32(this + 0x2c, 0);
            }
            if e.mem.i16(object + 6) > 0 {
                tracker_report_referenced_object(e, object, 0x760d_3794, 0x7b9);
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
        typed_call!(
            FAMILY,
            0x00dc_9030,
            crate::havok::dispatch_ops::hkdataobjectdict::hk_serialize_multi_map_remove_key(
                e, object_map, registered
            )
        );
        if base == e.mem.u32(objects) {
            e.mem.set_u32(objects + 4, 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, base);
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(objects + 8);
        e.mem.set_u32(objects + 4, 0);
        if capacity & 0x8000_0000 == 0 {
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            let data = e.mem.u32(objects);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}

// Typed from 00dcaaf0
pub fn reparent_class(e: &mut Engine, this: u32, old_parent: u32, class: u32) {
    let derived_map = this + tracker::DERIVED_MAP;
    if old_parent != 0 {
        let mut index = typed_call!(
            FAMILY,
            0x00dc_8e30,
            crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, derived_map, old_parent)
        );
        if index != -1 {
            let entries = e.mem.u32(derived_map);
            loop {
                let entry = entries.wrapping_add((index as u32).wrapping_mul(8));
                if e.mem.u32(entry) == class {
                    typed_call!(FAMILY,0x00dc_b4b0, crate::havok::dispatch_ops::hkdataobjectdict::hk_serialize_multi_map_remove_by_index(e, derived_map, old_parent, index));
                    break;
                }
                index = e.mem.i32(entry + 4);
                if index == -1 {
                    break;
                }
            }
        }
    }
    let parent = e.vcall(class, 0x10, &args![]).u32();
    if parent != 0 {
        e.with_stack(4, |e, held| {
            e.mem.set_u32(held.addr(), class);
            typed_call!(FAMILY,0x00dc_9ec0, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_insert(e, Ptr::new(derived_map), parent, Ptr::new(held.addr())));
        });
    }
}

// Typed from 00dcab50
pub fn object_tracker_retract_casted_object(
    e: &mut Engine,
    this: u32,
    object: u32,
    new_class: u32,
) {
    let mut old_class = e.vcall(object, 8, &args![]).u32();
    let object_map = this + tracker::OBJECT_MAP;
    let mut index = typed_call!(
        FAMILY,
        0x00dc_8e30,
        crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, object_map, old_class)
    );
    if old_class == 0 {
        return;
    }
    while index != -1 {
        let entries = e.mem.u32(object_map);
        if e.mem
            .u32(entries.wrapping_add((index as u32).wrapping_mul(8)))
            == object
        {
            typed_call!(FAMILY,0x00dc_b4b0, crate::havok::dispatch_ops::hkdataobjectdict::hk_serialize_multi_map_remove_by_index(e, object_map, old_class, index));
            e.with_stack(4, |e, held| {
                e.mem.set_u32(held.addr(), object);
                typed_call!(FAMILY,0x00dc_9ec0, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_insert(e, Ptr::new(object_map), new_class, Ptr::new(held.addr())));
            });
            old_class = 0;
        }
        let entries = e.mem.u32(object_map);
        index = e
            .mem
            .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
        if old_class == 0 {
            break;
        }
    }
}
