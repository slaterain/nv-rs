use super::layouts::{HkDataClassNative, HkDataWorldNative};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TEXT_AT: u32 = 0x010d_63f8;
const TEXT_MOST_DERIVED: u32 = 0x010d_63bc;
const TEXT_REPLACED_WITH_NULL: u32 = 0x010d_6400;
fn class_has_vtable(e: &mut Engine, class: u32) -> bool {
    e.with_stack(4, |e, flag| {
        let flag = typed_call!(
            FAMILY,
            0x00d4_70f0,
            crate::havok::reflection::hk_class_has_vtable(e, Ptr::new(class), flag)
        );
        e.mem.u8(flag) != 0
    })
}
fn open_message_stream(e: &mut Engine) -> MessageStream {
    let stream = e.mem.alloc(0x10);
    let buffer = e.mem.alloc(0x200);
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
    MessageStream { stream, buffer }
}
fn pair_result(object: u32, class: u32) -> u64 {
    u64::from(class) << 32 | u64::from(object)
}
fn report_and_close(e: &mut Engine, message: MessageStream, id: u32, line: u32) {
    let error_object = e.mem.u32(ERROR_OBJECT);
    e.vcall(
        error_object,
        0xc,
        &args![1u32, id, message.buffer, SOURCE_FILE_NAME, line],
    );
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(message.stream)
        )
    );
    e.mem.free(message.stream);
    e.mem.free(message.buffer);
}
fn say(e: &mut Engine, stream: u32, text: u32) -> u32 {
    e.call(STREAM_WRITE_TEXT, &args![stream, text]).u32()
}
fn say_pointer(e: &mut Engine, stream: u32, value: u32) -> u32 {
    e.call(STREAM_WRITE_POINTER, &args![stream, value]).u32()
}
const ERROR_OBJECT: u32 = 0x0126_8360;
struct MessageStream {
    stream: u32,
    buffer: u32,
}
const SOURCE_FILE_NAME: u32 = 0x010d_6394;
const STREAM_WRITE_POINTER: u32 = 0x00cc_0120;
const STREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
const OBJECT_VTABLE: u32 = 0x010d_6334;
const TEXT_CLASS_OPEN: u32 = 0x010d_64d0;
const TEXT_IGNORE_OBJECT: u32 = 0x010d_64bc;
const TEXT_NOT_REGISTERED_PROVIDED: u32 = 0x010d_64dc;
fn allocate(e: &mut Engine, size: u32) -> u32 {
    let allocator = router_allocator(e);
    e.vcall(allocator, 4, &args![size]).u32()
}
fn init_ref_counted(e: &mut Engine, object: u32, size: u16, vtable: u32) {
    e.mem.set_u16(object + 6, 0);
    e.mem.set_u32(object + 8, 0);
    e.mem.set_u16(object + 4, size);
    e.mem.set_u32(object, vtable);
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const WORLD_VTABLE: u32 = 0x010d_6518;
fn map_iterator_is_valid(e: &mut Engine, map: u32, iterator: u32) -> bool {
    e.with_stack(4, |e, flag| {
        typed_call!(
            FAMILY,
            0x00d8_74b0,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(
                e,
                Ptr::new(map),
                flag,
                iterator as i32
            )
        );
        e.mem.u8(flag.addr()) != 0
    })
}
fn remove_reference_if_set(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const DATA_OBJECT_TYPE_ATTRIBUTE: u32 = 0x011b_7958;
const TYPE_NAME_TEXT: u32 = 0x010d_4790;
// Typed from 00dbb140
pub fn get_variant_with_most_derived_class(
    e: &mut Engine,
    object: u32,
    class: u32,
    instance_registry: u32,
    name_registry: u32,
) -> u64 {
    if class == 0 || object == 0 {
        return 0;
    }
    if !class_has_vtable(e, class) {
        return pair_result(object, class);
    }
    let found = e.vcall(instance_registry, 0x10, &args![object]).u32();
    if found != 0 {
        let registry_vtable = e.mem.u32(name_registry);
        let name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(found))
        );
        let lookup = e.mem.u32(registry_vtable + 0x10);
        let derived = e.call(lookup, &args![name_registry, name]).u32();
        if derived != 0 {
            return pair_result(object, derived);
        }
    }
    let message = open_message_stream(e);
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
    );
    let stream = say(e, message.stream, TEXT_MOST_DERIVED);
    let stream = say(e, stream, name);
    let stream = say(e, stream, TEXT_AT);
    let stream = say_pointer(e, stream, object);
    say(e, stream, TEXT_REPLACED_WITH_NULL);
    report_and_close(e, message, 0x3476_d70f, 0x37);
    0
}

// Typed from 00dbb260
pub fn hk_native_data_object_impl_create(
    e: &mut Engine,
    world: Ptr<HkDataWorldNative>,
    pair: u32,
) -> u32 {
    let class = e.mem.u32(pair + 4);
    if class != 0 {
        let world_vtable = e.mem.u32(world.addr());
        let name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
        );
        let find_class = e.mem.u32(world_vtable + 0x24);
        let found = e.call(find_class, &args![world, name]).u32();
        if found == 0 {
            let message = open_message_stream(e);
            let class = e.mem.u32(pair + 4);
            let name = typed_call!(
                FAMILY,
                0x00d4_6d40,
                crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
            );
            let object = e.mem.u32(pair);
            let stream = say(e, message.stream, TEXT_IGNORE_OBJECT);
            let stream = say_pointer(e, stream, object);
            let stream = say(e, stream, TEXT_CLASS_OPEN);
            let stream = say(e, stream, name);
            say(e, stream, TEXT_NOT_REGISTERED_PROVIDED);
            report_and_close(e, message, 0x1800_473a, 0x2c7);
            e.mem.set_u32(pair, 0);
            e.mem.set_u32(pair + 4, 0);
        } else {
            let found_class = e.mem.u32(found + 0xc);
            e.mem.set_u32(pair + 4, found_class);
        }
    }
    let object = allocate(e, 0x18);
    init_ref_counted(e, object, 0x18, OBJECT_VTABLE);
    typed_call!(
        FAMILY,
        0x00d8_73d0,
        crate::havok::member_access::copy_class(e, Ptr::new(object + 0xc), Ptr::new(pair))
    );
    e.mem.set_u32(object + 0x14, world.addr());
    object
}

// Typed from 00dbb3f0
pub fn hk_data_world_native_destructor(e: &mut Engine, this: Ptr<HkDataWorldNative>) {
    let me = this.addr();
    let map = me + 0x10;
    e.mem.set_u32(me, WORLD_VTABLE);
    let mut iterator = typed_call!(
        FAMILY,
        0x00d8_7410,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_iterator(e, Ptr::new(map))
    ) as u32;
    let mut valid = map_iterator_is_valid(e, map, iterator);
    while valid {
        let value = typed_call!(
            FAMILY,
            0x00d8_7440,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_value(
                e,
                Ptr::new(map),
                iterator as i32
            )
        );
        if value != 0 {
            e.vcall(value, 0, &args![1u32]);
        }
        iterator = typed_call!(
            FAMILY,
            0x00d8_7480,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_next(
                e,
                Ptr::new(map),
                iterator as i32
            )
        ) as u32;
        valid = map_iterator_is_valid(e, map, iterator);
    }
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(map))
    );
    let held = e.get(this, HkDataWorldNative::instance_registry).addr();
    remove_reference_if_set(e, held);
    e.set(this, HkDataWorldNative::instance_registry, Ptr::NULL);
    let held = e.get(this, HkDataWorldNative::class_registry).addr();
    remove_reference_if_set(e, held);
    e.set(this, HkDataWorldNative::class_registry, Ptr::NULL);
    e.mem.set_u32(me, BASE_OBJECT_VTABLE);
}

// Typed from 00dbbe80
pub fn hk_data_class_native_fill_member_info(
    e: &mut Engine,
    this: Ptr<HkDataClassNative>,
    member: u32,
    out: u32,
) -> u32 {
    let name = e.mem.u32(member);
    e.mem.set_u32(out, name);
    e.mem.set_u32(out + 4, this.addr());
    if e.mem.u16(member + 0x10) & 0x400 == 0x400 {
        e.mem.set_u32(out + 8, 0);
        e.mem.set_u32(out + 0xc, 0);
        e.mem.set_u32(out + 0x10, 0);
        return 0;
    }
    let member_type = u32::from(e.mem.u8(member + 0xc));
    let subtype = u32::from(e.mem.u8(member + 0xd));
    let tuple_size = typed_call!(
        FAMILY,
        0x00d8_6940,
        crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(
            e,
            Ptr::new(member)
        )
    ) as u32;
    let class = typed_call!(
        FAMILY,
        0x00d8_6920,
        crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
    );
    let code = typed_call!(
        FAMILY,
        0x00dc_1c50,
        crate::havok::sdk::hkdataobjectutil::hk_data_object_util_get_type_from_member_type(
            e,
            member_type,
            subtype,
            Ptr::new(class),
            tuple_size
        )
    );
    e.mem.set_u32(out + 8, code);
    let class = typed_call!(
        FAMILY,
        0x00d8_6920,
        crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
    );
    let world = e.get(this, HkDataClassNative::world).addr();
    if class == 0 {
        e.mem.set_u32(out + 0xc, 0);
        let tuple_size = typed_call!(
            FAMILY,
            0x00d8_6940,
            crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(
                e,
                Ptr::new(member)
            )
        ) as u32;
        e.mem.set_u32(out + 0x10, tuple_size);
        return tuple_size;
    }
    let attribute_name = e.mem.u32(DATA_OBJECT_TYPE_ATTRIBUTE);
    let attribute = typed_call!(
        FAMILY,
        0x00d8_6960,
        crate::havok::object_ops::hkclassmember::hk_class_member_get_attribute(
            e,
            Ptr::new(member),
            attribute_name
        )
    );
    let found = if attribute != 0 {
        e.with_stack(8, |e, accessor| {
            typed_call!(
                FAMILY,
                0x00d8_71a0,
                crate::havok::member_access::construct_ov2(
                    e,
                    accessor,
                    Ptr::new(attribute),
                    TYPE_NAME_TEXT
                )
            );
            let world_vtable = e.mem.u32(world);
            let type_name = typed_call!(
                FAMILY,
                0x00d8_7220,
                crate::havok::member_access::as_cstring(e, accessor, 0u32 as i32)
            );
            let type_name = e.mem.u32(type_name);
            let find_class = e.mem.u32(world_vtable + 0x24);
            e.call(find_class, &args![world, type_name]).u32()
        })
    } else {
        let world_vtable = e.mem.u32(world);
        let class = typed_call!(
            FAMILY,
            0x00d8_6920,
            crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
        );
        let name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
        );
        let find_class = e.mem.u32(world_vtable + 0x24);
        e.call(find_class, &args![world, name]).u32()
    };
    e.mem.set_u32(out + 0xc, found);
    let tuple_size = typed_call!(
        FAMILY,
        0x00d8_6940,
        crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(
            e,
            Ptr::new(member)
        )
    ) as u32;
    e.mem.set_u32(out + 0x10, tuple_size);
    tuple_size
}
