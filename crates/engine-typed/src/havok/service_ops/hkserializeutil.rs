use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STRING_CHR: u32 = 0x00cb_1140;
const STRING_PTR_SET: u32 = 0x00cb_0c50;
const STRING_STR: u32 = 0x00cb_1130;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const LISTENER_VTABLE: u32 = 0x010c_f9b4;
const WORLD_CONSTRUCTOR: u32 = 0x00db_b360;
const DEPRECATED_LOADER_SINGLETON: u32 = 0x0126_9b74;
const FORMAT_PACKFILE: u32 = 2;
const MEMORY_COMPARE: u32 = 0x00cb_1290;
const MESSAGE_WRONG_PLATFORM: u32 = 0x010c_f9d8;
const NATIVE_PACKFILE_LOAD: u32 = 0x00dc_0cd0;
const PLATFORM_LAYOUT_RULES: u32 = 0x011b_7b88;
fn release_storage(e: &mut Engine, allocator: u32, data: u32, bytes: u32) {
    e.vcall(allocator, 0x10, &args![data, bytes]);
}
fn report_error(e: &mut Engine, error_details: u32, code: u32, message: u32) {
    if error_details != 0 {
        e.mem.set_u32(error_details, code);
        e.call(STRING_PTR_ASSIGN, &args![error_details + 4, message]);
    }
}
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
const APPLY_PATCHES: u32 = 0x00db_a0d0;
const PATCH_MANAGER_SINGLETON: u32 = 0x0126_9b70;
const TAGFILE_READER_LOAD: u32 = 0x00dc_5d50;
// Typed from 00d48440
pub fn find_text_value(e: &mut Engine, haystack: u32, needle: u32, destination: u32) -> u32 {
    let found = e.call(STRING_STR, &args![haystack, needle]).u32();
    if found == 0 {
        return 0;
    }
    let length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(needle))
    ) as u32;
    let after_key = found.wrapping_add(length);
    let equals = typed_call!(
        FAMILY,
        0x00d4_8420,
        crate::havok::dispatch_ops::hkserializeutil::skips_only_spaces(e, after_key)
    );
    if e.mem.u8(equals) != b'=' {
        return 0;
    }
    let quote = typed_call!(
        FAMILY,
        0x00d4_8420,
        crate::havok::dispatch_ops::hkserializeutil::skips_only_spaces(e, equals.wrapping_add(1))
    );
    if e.mem.u8(quote) != b'"' {
        return 0;
    }
    let start = quote.wrapping_add(1);
    let end = e.call(STRING_CHR, &args![start, 0x22u32]).u32();
    if end == 0 {
        return 0;
    }
    e.call(
        STRING_PTR_SET,
        &args![destination, start, end.wrapping_sub(start)],
    );
    1
}

// Typed from 00d485a0
pub fn hk_serialize_util_save_tagfile(
    e: &mut Engine,
    object: u32,
    class: u32,
    stream: u32,
    _unused_3: u32,
    forwarded_listener: u32,
) -> u32 {
    // The exe's frame (`SUB ESP,0x38`, one push): 0x3c bytes, the listener at +0x4 (00d485d7)
    // and the world at +0x14 (00d485a4). The handle is the last argument's own slot, +0x50 past
    // the return address at +0x3c (`LEA EDX,[ESP+0x50]`, 00d485ce).
    e.with_stack(0x54, |e, frame| {
        let frame = frame.addr();
        let listener = frame + 4;
        let world = frame + 0x14;
        let handle = frame + 0x50;
        for (slot, word) in [object, class, stream, _unused_3].into_iter().enumerate() {
            e.mem.set_u32(
                frame + 0x40 + u32::try_from(slot).expect("index fits in a game word") * 4,
                word,
            );
        }
        e.call(WORLD_CONSTRUCTOR, &args![world]);
        typed_call!(
            FAMILY,
            0x00db_b730,
            crate::havok::state_ops::hkdataobjectnative::hk_data_world_native_set_contents(
                e,
                Ptr::new(world),
                object,
                class
            )
        );
        e.mem.set_u32(handle, forwarded_listener);
        e.mem.set_u16(listener + 6, 1);
        e.mem.set_u32(listener, LISTENER_VTABLE);
        e.mem.set_u32(listener + 8, forwarded_listener);
        e.mem.set_u32(listener + 0xc, world);
        let contents = typed_call!(
            FAMILY,
            0x00db_b620,
            crate::havok::state_ops::hkdataobjectnative::hk_data_world_native_get_contents(
                e,
                Ptr::new(world),
                Ptr::new(handle)
            )
        )
        .addr();
        let result = typed_call!(
            FAMILY,
            0x00d4_8560,
            crate::havok::dispatch_ops::hkserializeutil::saves_through_the_writer_vtable_word(
                e, stream, listener, contents
            )
        );
        typed_call!(
            FAMILY,
            0x00db_a7f0,
            crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(handle))
        );
        e.mem.set_u32(listener, BASE_OBJECT_VTABLE);
        typed_call!(
            FAMILY,
            0x00db_b3f0,
            crate::havok::dispatch_ops::hkdataobjectnative::hk_data_world_native_destructor(
                e,
                Ptr::new(world)
            )
        );
        result
    })
}

// Typed from 00d48760
pub fn load_packfile(
    e: &mut Engine,
    error_details: u32,
    header: u32,
    stream: u32,
    type_info_registry: u32,
) -> u32 {
    if e.mem.u32(header) == FORMAT_PACKFILE {
        let differs = e
            .call(
                MEMORY_COMPARE,
                &args![header + 8, PLATFORM_LAYOUT_RULES, 4u32],
            )
            .u32();
        if differs != 0 {
            report_error(e, error_details, 3, MESSAGE_WRONG_PLATFORM);
            return 0;
        }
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
                Ptr::<()>::new(header + 4),
                version
            )
        ) {
            // The exe's frame (`SUB ESP,0xc`, three pushes): 0x18 bytes, the buffer array at
            // +0xc (00d487a4).
            return e.with_stack(0x18, |e, frame| {
                let buffer = frame.addr() + 0xc;
                e.mem.set_u32(buffer, 0);
                e.mem.set_u32(buffer + 4, 0);
                e.mem.set_u32(buffer + 8, 0x8000_0000);
                typed_call!(
                    FAMILY,
                    0x00d4_8680,
                    crate::havok::dispatch_ops::hkserializeutil::load_stream_into_buffer(
                        e, stream, buffer
                    )
                );
                let data = e.mem.u32(buffer);
                let size = e.mem.u32(buffer + 4);
                let resource = e
                    .call(NATIVE_PACKFILE_LOAD, &args![data, size, type_info_registry])
                    .u32();
                let router =
                    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let flags = e.mem.u32(buffer + 8);
                let allocator = e.mem.u32(router + 0xc);
                e.mem.set_u32(buffer + 4, 0);
                if (flags as i32) >= 0 {
                    let data = e.mem.u32(buffer);
                    release_storage(e, allocator, data, flags & 0x3fff_ffff);
                }
                resource
            });
        }
    }
    let singleton = e.mem.u32(DEPRECATED_LOADER_SINGLETON);
    e.vcall(singleton, 0x14, &args![stream, header, error_details])
        .u32()
}

// Typed from 00d48a90
pub fn load_binary_tagfile_into_world(
    e: &mut Engine,
    world: u32,
    error_details: u32,
    class_registry: u32,
    stream: u32,
) -> u32 {
    // The exe's frame (`SUB ESP,0xc`): the handle at +0 (00d48aa2) and the reader at +0x4
    // (00d48a93).
    e.with_stack(0xc, |e, frame| {
        let handle = frame.addr();
        let reader = handle + 4;
        typed_call!(
            FAMILY,
            0x00dc_5d30,
            crate::havok::sdk::hkbinarytagfilereader::tagfile_reader_construct(e, reader)
        );
        e.call(TAGFILE_READER_LOAD, &args![reader, handle, stream, world]);
        typed_call!(
            FAMILY,
            0x00db_a7f0,
            crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(handle))
        );
    });
    if error_details != 0 {
        let patch_manager = e.mem.u32(PATCH_MANAGER_SINGLETON);
        if typed_call!(
            FAMILY,
            0x00d4_8950,
            crate::havok::dispatch_ops::hkserializeutil::check_tagfile_world(
                e,
                world,
                error_details,
                patch_manager,
                class_registry
            )
        ) == 0
        {
            return 1;
        }
    }
    let patch_manager = e.mem.u32(PATCH_MANAGER_SINGLETON);
    e.call(APPLY_PATCHES, &args![patch_manager, world, class_registry])
        .u32()
}
