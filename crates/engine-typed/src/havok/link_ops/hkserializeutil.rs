use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn load_new_packfile_in_frame(
    e: &mut Engine,
    frame: u32,
    class_registry: u32,
    stream: u32,
    header: u32,
    error_details: u32,
    type_info_registry: u32,
) -> u32 {
    let local_registry = frame + 0x14;
    e.mem.set_u16(local_registry + 6, 1);
    e.mem.set_u32(local_registry, TYPE_INFO_REGISTRY_VTABLE);
    e.call(STRING_MAP_CONSTRUCTOR, &args![local_registry + 8, 0u32]);
    e.mem.set_u32(local_registry + 0x18, 0);
    typed_call!(
        FAMILY,
        0x00d4_7970,
        crate::havok::sdk::hkbuiltintyperegistry::hk_type_info_registry_merge(
            e,
            Ptr::new(local_registry),
            type_info_registry
        )
    );
    let resource = typed_call!(
        FAMILY,
        0x00d4_8760,
        crate::havok::service_ops::hkserializeutil::load_packfile(
            e,
            error_details,
            header,
            stream,
            local_registry
        )
    );
    let world = frame + 0x30;
    e.call(WORLD_CONSTRUCTOR, &args![world]);
    typed_call!(
        FAMILY,
        0x00db_b490,
        crate::havok::state_ops::hkdataobjectnative::hk_data_world_native_set_class_registry(
            e,
            Ptr::new(world),
            class_registry
        )
    );
    let registry_vtable = e.mem.u32(class_registry);
    let contents_type = e.vcall(resource, 0x1c, &args![]).u32();
    let lookup = e.mem.u32(registry_vtable + 0x10);
    let class = e.call(lookup, &args![class_registry, contents_type]).u32();
    if class == 0 {
        typed_call!(
            FAMILY,
            0x00db_b3f0,
            crate::havok::dispatch_ops::hkdataobjectnative::hk_data_world_native_destructor(
                e,
                Ptr::new(world)
            )
        );
        e.call(REMOVE_REFERENCE, &args![resource]);
        typed_call!(
            FAMILY,
            0x00d8_77d0,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(
                e,
                Ptr::new(local_registry + 8)
            )
        );
        0
    } else {
        let object = e
            .vcall(resource, 0x18, &args![0u32, type_info_registry])
            .u32();
        let wrapped = typed_call!(
            FAMILY,
            0x00db_b4f0,
            crate::havok::service_ops::hkdataobjectnative::hk_data_world_native_wrap_object(
                e,
                Ptr::new(world),
                object,
                class
            )
        );
        let handle = frame + 0x10;
        typed_call!(
            FAMILY,
            0x00db_a760,
            crate::havok::hkdataobject_a::hk_data_object_constructor(e, Ptr::new(handle), wrapped)
        );
        let converted = e
            .call(
                TO_OBJECT_WITH_REGISTRY,
                &args![handle, class_registry, type_info_registry],
            )
            .u32();
        typed_call!(
            FAMILY,
            0x00db_a7f0,
            crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(handle))
        );
        typed_call!(
            FAMILY,
            0x00db_b3f0,
            crate::havok::dispatch_ops::hkdataobjectnative::hk_data_world_native_destructor(
                e,
                Ptr::new(world)
            )
        );
        e.call(REMOVE_REFERENCE, &args![resource]);
        typed_call!(
            FAMILY,
            0x00d8_77d0,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(
                e,
                Ptr::new(local_registry + 8)
            )
        );
        converted
    }
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const STRING_MAP_CONSTRUCTOR: u32 = 0x00d8_7790;
const TO_OBJECT_WITH_REGISTRY: u32 = 0x00dc_32c0;
const TYPE_INFO_REGISTRY_VTABLE: u32 = 0x010c_f7b0;
const WORLD_CONSTRUCTOR: u32 = 0x00db_b360;
const MESSAGE_STREAM_NOT_OK: u32 = 0x010c_fab8;
const MESSAGE_STREAM_NULL: u32 = 0x010c_facc;
const REGISTRIES_SINGLETON: u32 = 0x0126_8b08;
fn load_in_frame(
    e: &mut Engine,
    stream: u32,
    error_details: u32,
    class_registry: u32,
    info: u32,
    world: u32,
    handle: u32,
) -> u32 {
    e.call(STRING_PTR_CONSTRUCTOR, &args![info + 4]);
    e.call(0x00d4_8af0, &args![stream, info]);
    let format = e.mem.i32(info);
    if format >= FORMAT_PACKFILE as i32 {
        if format <= FORMAT_XML_PACKFILE as i32 {
            let singleton = e.mem.u32(REGISTRIES_SINGLETON);
            let type_info_registry = e.vcall(singleton, 0xc, &args![]).u32();
            let result = typed_call!(
                FAMILY,
                0x00d4_8760,
                crate::havok::service_ops::hkserializeutil::load_packfile(
                    e,
                    error_details,
                    info,
                    stream,
                    type_info_registry
                )
            );
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(info + 4))
            );
            return result;
        }
        if format == FORMAT_BINARY_TAGFILE as i32 {
            e.call(DICT_CONSTRUCTOR, &args![world]);
            let failed = typed_call!(
                FAMILY,
                0x00d4_8a90,
                crate::havok::service_ops::hkserializeutil::load_binary_tagfile_into_world(
                    e,
                    world,
                    error_details,
                    class_registry,
                    stream
                )
            );
            if failed != 0 {
                typed_call!(
                    FAMILY,
                    0x00dc_8080,
                    crate::havok::hkdataobjectdict_k::hk_data_world_dict_destruct(
                        e,
                        Ptr::new(world)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00cb_0c00,
                    crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(info + 4))
                );
                return 0;
            }
            let contents = typed_call!(
                FAMILY,
                0x00dc_72a0,
                crate::havok::hkdataobjectdict_j::hk_data_world_dict_get_contents(
                    e,
                    Ptr::new(world),
                    handle
                )
            );
            let result = e
                .call(TO_RESOURCE_WITH_REGISTRY, &args![contents, class_registry])
                .u32();
            typed_call!(
                FAMILY,
                0x00db_a7f0,
                crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(handle))
            );
            typed_call!(
                FAMILY,
                0x00dc_8080,
                crate::havok::hkdataobjectdict_k::hk_data_world_dict_destruct(e, Ptr::new(world))
            );
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(info + 4))
            );
            return result;
        }
    }
    report_error(e, error_details, 2, MESSAGE_UNABLE_TO_DETECT);
    typed_call!(
        FAMILY,
        0x00cb_0c00,
        crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(info + 4))
    );
    0
}
fn report_error(e: &mut Engine, error_details: u32, code: u32, message: u32) {
    if error_details != 0 {
        e.mem.set_u32(error_details, code);
        e.call(STRING_PTR_ASSIGN, &args![error_details + 4, message]);
    }
}
const DICT_CONSTRUCTOR: u32 = 0x00dc_8030;
const FORMAT_BINARY_TAGFILE: u32 = 4;
const FORMAT_PACKFILE: u32 = 2;
const FORMAT_XML_PACKFILE: u32 = 3;
const MESSAGE_UNABLE_TO_DETECT: u32 = 0x010c_fa94;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
const STRING_PTR_CONSTRUCTOR: u32 = 0x00cb_0a60;
const TO_RESOURCE_WITH_REGISTRY: u32 = 0x00dc_3300;
fn load_buffer_in_frame(
    e: &mut Engine,
    frame: u32,
    buffer: u32,
    size: u32,
    error_details: u32,
    class_registry: u32,
) -> u32 {
    let local = frame + 0x10;
    e.call(MEMORY_SET, &args![local, 0xffff_ffffu32, 0x40u32]);
    e.mem.set_u32(local, PACKFILE_MAGIC_FIRST);
    e.mem.set_u32(local + 4, PACKFILE_MAGIC_SECOND);
    e.mem.set_u8(local + 0x28, 0);
    if e.mem.u32(buffer) == PACKFILE_MAGIC_FIRST
        && e.mem.u32(buffer + 4) == PACKFILE_MAGIC_SECOND
        && e.call(
            MEMORY_COMPARE,
            &args![buffer + 0x10, PLATFORM_LAYOUT_RULES, 4u32],
        )
        .u32()
            == 0
    {
        let version = typed_call!(
            FAMILY,
            0x00dc_0fb0,
            crate::havok::registry::hk_version_util_get_current_version(e)
        );
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                e,
                Ptr::new(buffer + 0x28),
                Ptr::new(version)
            )
        ) as u32
            == 0
        {
            return typed_call!(
                FAMILY,
                0x00dc_0cd0,
                crate::havok::link_ops::hknativepackfileutils::hk_native_packfile_utils_load_ov2(
                    e,
                    Ptr::new(buffer),
                    size,
                    0u32
                )
            )
            .addr();
        }
    }
    let istream = frame + 4;
    let made = typed_call!(
        FAMILY,
        0x00dc_c6a0,
        crate::havok::object_ops::hkistream::hk_istream_hk_istream(
            e,
            Ptr::new(istream),
            buffer,
            size
        )
    )
    .addr();
    let reader = e.mem.u32(made + 8);
    let result = typed_call!(
        FAMILY,
        0x00d4_8d30,
        crate::havok::link_ops::hkserializeutil::hk_serialize_util_load(
            e,
            reader,
            error_details,
            class_registry
        )
    );
    typed_call!(FAMILY,0x00dc_c160, crate::havok::dispatch_ops::support_98_the_constructors_and_the_destructor_keep_the_reader_referenced::the_constructors_and_the_destructor_keep_the_reader_referenced(e, istream));
    result
}
const MEMORY_COMPARE: u32 = 0x00cb_1290;
const MEMORY_SET: u32 = 0x00cb_1280;
const PACKFILE_MAGIC_FIRST: u32 = 0x57e0_e057;
const PACKFILE_MAGIC_SECOND: u32 = 0x10c0_c010;
const PLATFORM_LAYOUT_RULES: u32 = 0x011b_7b88;
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn load_on_heap_in_frame(
    e: &mut Engine,
    stream: u32,
    error_details: u32,
    class_registry: u32,
    type_info_registry: u32,
    info: u32,
    world: u32,
    handle: u32,
    stream_slot: u32,
) -> u32 {
    e.call(STRING_PTR_CONSTRUCTOR, &args![info + 4]);
    e.call(0x00d4_8af0, &args![stream, info]);
    let format = e.mem.u32(info);
    match format {
        FORMAT_PACKFILE => {
            let equal_at = typed_call!(FAMILY,0x00d4_93a0, crate::havok::dispatch_ops::hkserializeutil::hk_structure_layout_layout_rules_operator(e, info + 8, stream_slot, PLATFORM_LAYOUT_RULES));
            let equal = e.mem.u8(equal_at) != 0;
            if equal
                && typed_call!(
                    FAMILY,
                    0x00d4_9350,
                    crate::havok::dispatch_ops::hkserializeutil::hk_string_ptr_operator_ov3(
                        e,
                        Ptr::<()>::new(info + 4),
                        CURRENT_CONTENTS_VERSION
                    )
                )
            {
                let result = typed_call!(
                    FAMILY,
                    0x00d4_8840,
                    crate::havok::link_ops::hkserializeutil::load_new_packfile_on_heap(
                        e,
                        class_registry,
                        stream,
                        info,
                        error_details,
                        type_info_registry
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00cb_0c00,
                    crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(info + 4))
                );
                return result;
            }
        }
        FORMAT_XML_PACKFILE => {}
        FORMAT_BINARY_TAGFILE => {
            e.call(DICT_CONSTRUCTOR, &args![world]);
            let failed = typed_call!(
                FAMILY,
                0x00d4_8a90,
                crate::havok::service_ops::hkserializeutil::load_binary_tagfile_into_world(
                    e,
                    world,
                    error_details,
                    class_registry,
                    stream
                )
            );
            if failed != 0 {
                typed_call!(
                    FAMILY,
                    0x00dc_8080,
                    crate::havok::hkdataobjectdict_k::hk_data_world_dict_destruct(
                        e,
                        Ptr::new(world)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00cb_0c00,
                    crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(info + 4))
                );
                return 0;
            }
            let contents = typed_call!(
                FAMILY,
                0x00dc_72a0,
                crate::havok::hkdataobjectdict_j::hk_data_world_dict_get_contents(
                    e,
                    Ptr::new(world),
                    handle
                )
            );
            let result = e
                .call(
                    TO_OBJECT_WITH_REGISTRY,
                    &args![contents, class_registry, type_info_registry],
                )
                .u32();
            typed_call!(
                FAMILY,
                0x00db_a7f0,
                crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(handle))
            );
            typed_call!(
                FAMILY,
                0x00dc_8080,
                crate::havok::hkdataobjectdict_k::hk_data_world_dict_destruct(e, Ptr::new(world))
            );
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(info + 4))
            );
            return result;
        }
        _ => {
            report_error(e, error_details, 2, MESSAGE_UNABLE_TO_DETECT);
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(info + 4))
            );
            return 0;
        }
    }
    let singleton = e.mem.u32(DEPRECATED_LOADER_SINGLETON);
    let result = e
        .vcall(singleton, 0x18, &args![stream, info, error_details])
        .u32();
    typed_call!(
        FAMILY,
        0x00cb_0c00,
        crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(info + 4))
    );
    result
}
const CURRENT_CONTENTS_VERSION: u32 = 0x010c_f830;
const DEPRECATED_LOADER_SINGLETON: u32 = 0x0126_9b74;
fn is_loadable_in_frame(e: &mut Engine, stream: u32, frame: u32) -> u32 {
    let slot = frame + 0x14;
    e.mem.set_u32(slot, stream);
    let ok_at = e.vcall(stream, 0xc, &args![slot]).u32();
    let ok = e.mem.u8(ok_at) != 0;
    if !ok {
        return 0;
    }
    let format_at = typed_call!(
        FAMILY,
        0x00dc_ca60,
        crate::havok::sdk::hktagfilereader::hk_tagfile_reader_detect_format(e, slot, stream)
    );
    let tagfile_format = e.mem.i32(format_at);
    if tagfile_format > 1 {
        return 1;
    }
    let info = frame + 4;
    e.call(STRING_PTR_CONSTRUCTOR, &args![info + 4]);
    e.call(0x00d4_8af0, &args![stream, info]);
    let format = e.mem.u32(info);
    let mut ask_deprecated = false;
    let mut loadable = false;
    if format == FORMAT_PACKFILE
        && e.call(
            MEMORY_COMPARE,
            &args![info + 8, PLATFORM_LAYOUT_RULES, 4u32],
        )
        .u32()
            == 0
    {
        let version = typed_call!(
            FAMILY,
            0x00dc_0fb0,
            crate::havok::registry::hk_version_util_get_current_version(e)
        );
        if typed_call!(
            FAMILY,
            0x00d4_9350,
            crate::havok::dispatch_ops::hkserializeutil::hk_string_ptr_operator_ov3(
                e,
                Ptr::<()>::new(info + 4),
                version
            )
        ) {
            loadable = true;
        } else {
            ask_deprecated = true;
        }
    } else if format == FORMAT_XML_PACKFILE {
        ask_deprecated = true;
    }
    if ask_deprecated {
        let singleton = e.mem.u32(DEPRECATED_LOADER_SINGLETON);
        loadable = e.vcall(singleton, 0x10, &args![info]).u32() != 0;
    }
    typed_call!(
        FAMILY,
        0x00cb_0c00,
        crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(info + 4))
    );
    u32::from(loadable)
}
// Typed from 00d48840
pub fn load_new_packfile_on_heap(
    e: &mut Engine,
    class_registry: u32,
    stream: u32,
    header: u32,
    error_details: u32,
    type_info_registry: u32,
) -> u32 {
    // The exe's frame (`SUB ESP,0x48`, four pushes): 0x58 bytes, the data-object handle at +0x10
    // (00d488e1), the local registry at +0x14 (00d48865) and the world at +0x30 (00d4889d).
    e.with_stack(0x58, |e, frame| {
        let frame = frame.addr();
        load_new_packfile_in_frame(
            e,
            frame,
            class_registry,
            stream,
            header,
            error_details,
            type_info_registry,
        )
    })
}

// Typed from 00d48d30
pub fn hk_serialize_util_load(
    e: &mut Engine,
    stream: u32,
    error_details: u32,
    class_registry: u32,
) -> u32 {
    if stream == 0 {
        report_error(e, error_details, 1, MESSAGE_STREAM_NULL);
        return 0;
    }
    // The exe's frame (`SUB ESP,0x18`, three pushes) taken with the arguments: the format
    // record at +0xc (00d48db4) and the dictionary world at +0x18 (00d48dde); the return address
    // at +0x24. The stream's own argument slot (+0x28) is both the word the "is ok" test gets
    // (00d48d63) and the contents handle (00d48dfe).
    e.with_stack(0x34, |e, frame| {
        let frame = frame.addr();
        let slot = frame + 0x28;
        e.mem.set_u32(slot, stream);
        e.mem.set_u32(frame + 0x2c, error_details);
        e.mem.set_u32(frame + 0x30, class_registry);
        let ok_at = e.vcall(stream, 0xc, &args![slot]).u32();
        if e.mem.u8(ok_at) == 0 {
            report_error(e, error_details, 1, MESSAGE_STREAM_NOT_OK);
            return 0;
        }
        let mut class_registry = class_registry;
        if class_registry == 0 {
            let singleton = e.mem.u32(REGISTRIES_SINGLETON);
            class_registry = e.vcall(singleton, 0x10, &args![]).u32();
        }
        load_in_frame(
            e,
            stream,
            error_details,
            class_registry,
            frame + 0xc,
            frame + 0x18,
            slot,
        )
    })
}

// Typed from 00d48f00
pub fn hk_serialize_util_load_ov2(
    e: &mut Engine,
    buffer: u32,
    size: u32,
    error_details: u32,
    class_registry: u32,
) -> u32 {
    // The exe's frame (`SUB ESP,0x4c`, one push): 0x50 bytes, the stream object at +0x4
    // (00d48f83) and the 0x40-byte magic block at +0x10 (00d48f06), its magic words at +0x10 and
    // +0x14 and the zero byte at +0x38 (00d48f24..00d48f30).
    e.with_stack(0x50, |e, frame| {
        load_buffer_in_frame(e, frame.addr(), buffer, size, error_details, class_registry)
    })
}

// Typed from 00d48fc0
pub fn hk_serialize_util_load_on_heap(
    e: &mut Engine,
    stream: u32,
    error_details: u32,
    class_registry: u32,
    type_info_registry: u32,
) -> u32 {
    if stream == 0 {
        report_error(e, error_details, 1, MESSAGE_STREAM_NULL);
        return 0;
    }
    // The exe's frame (`SUB ESP,0x1c`, four pushes) taken with the arguments: the contents
    // handle at +0x10 (00d490d4), the format record at +0x14 (00d4905c) and the dictionary world
    // at +0x20 (00d490b3); the return address at +0x2c. The stream's own argument slot (+0x30) is
    // the word the "is ok" test gets (00d48ff3) and the layout-rules comparison's (00d4912f).
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        let slot = frame + 0x30;
        e.mem.set_u32(slot, stream);
        e.mem.set_u32(frame + 0x34, error_details);
        e.mem.set_u32(frame + 0x38, class_registry);
        e.mem.set_u32(frame + 0x3c, type_info_registry);
        let ok_at = e.vcall(stream, 0xc, &args![slot]).u32();
        if e.mem.u8(ok_at) == 0 {
            report_error(e, error_details, 1, MESSAGE_STREAM_NOT_OK);
            return 0;
        }
        let mut class_registry = class_registry;
        if class_registry == 0 {
            let singleton = e.mem.u32(REGISTRIES_SINGLETON);
            class_registry = e.vcall(singleton, 0x10, &args![]).u32();
        }
        let mut type_info_registry = type_info_registry;
        if type_info_registry == 0 {
            let singleton = e.mem.u32(REGISTRIES_SINGLETON);
            type_info_registry = e.vcall(singleton, 0xc, &args![]).u32();
        }
        load_on_heap_in_frame(
            e,
            stream,
            error_details,
            class_registry,
            type_info_registry,
            frame + 0x14,
            frame + 0x20,
            frame + 0x10,
            slot,
        )
    })
}

// Typed from 00d49240
pub fn hk_serialize_util_is_loadable(e: &mut Engine, stream: u32) -> u32 {
    if stream == 0 {
        return 0;
    }
    // The exe's frame (`SUB ESP,0xc`, one push) taken with the argument: the format record at
    // +0x4 (00d49283), the return address at +0x10 and the stream's own slot at +0x14, which
    // the "is ok" test (00d49255) and the tagfile format (00d49267) both use.
    e.with_stack(0x18, |e, frame| {
        is_loadable_in_frame(e, stream, frame.addr())
    })
}

// Typed from 00d49310
pub fn hk_serialize_util_detect_format_ov2(e: &mut Engine, out: u32, stream: u32) -> u32 {
    // The exe's frame (`SUB ESP,0xc`, one push): 0x10 bytes, the format record at +0x4
    // (00d49321).
    e.with_stack(0x10, |e, frame| {
        let info = frame.addr() + 4;
        e.call(STRING_PTR_CONSTRUCTOR, &args![info + 4]);
        e.call(0x00d4_8af0, &args![stream, info]);
        let format = e.mem.u32(info);
        e.mem.set_u32(out, format);
        typed_call!(
            FAMILY,
            0x00cb_0c00,
            crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(info + 4))
        );
    });
    out
}
