use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn detect_format_in_frame(e: &mut Engine, stream: u32, result: u32, frame: u32) {
    let buffer = frame + 8;
    let tail = frame + 0x88;
    let string_buf = frame + 0xc8;
    e.mem.set_u32(result, 0);
    e.call(STRING_PTR_ASSIGN, &args![result + 4, 0u32]);
    e.mem.set_u32(frame, result + 8);
    typed_call!(
        FAMILY,
        0x00d2_cab0,
        crate::havok::object_ops::hkmemutil::hk_mem_util_mem_set(
            e,
            Ptr::new(result + 8),
            0u32 as i32,
            4u32
        )
    );
    e.call(CRT_MEMSET, &args![buffer, 0u32, 0x80u32]);
    e.vcall(stream, 0x1c, &args![0x80u32]);
    let bytes_read = e.vcall(stream, 0x10, &args![buffer, 0x80u32]).i32();
    e.vcall(stream, 0x20, &args![]);
    typed_call!(
        FAMILY,
        0x00cb_1280,
        crate::havok::callback_ops::hkstring::hk_string_mem_set(
            e,
            Ptr::new(tail),
            0xffff_ffffu32 as i32,
            0x40u32
        )
    );
    let first = e.mem.u32(buffer);
    e.mem.set_u32(tail, PACKFILE_MAGIC_FIRST);
    e.mem.set_u32(tail + 4, PACKFILE_MAGIC_SECOND);
    e.mem.set_u8(tail + 0x28, 0);
    if bytes_read >= 8 {
        let second = e.mem.u32(buffer + 4);
        let magic = e.call(0x00d4_83a0, &args![frame + 7, first, second]).u32();
        if e.mem.u8(magic) != 0 {
            e.mem.set_u32(result, FORMAT_BINARY_TAGFILE);
            return;
        }
    }
    if bytes_read >= 0x40
        && first == PACKFILE_MAGIC_FIRST
        && e.mem.u32(buffer + 4) == PACKFILE_MAGIC_SECOND
    {
        e.mem.set_u32(result, FORMAT_PACKFILE);
        e.call(STRING_PTR_ASSIGN, &args![result + 4, buffer + 0x28]);
        let destination = e.mem.u32(frame);
        typed_call!(
            FAMILY,
            0x00d2_caa0,
            crate::havok::dispatch_ops::hkmemutil::hk_mem_util_mem_cpy(
                e,
                Ptr::new(destination),
                Ptr::new(buffer + 0x10),
                4u32
            )
        );
        return;
    }
    if typed_call!(
        FAMILY,
        0x00cb_1130,
        crate::havok::query_ops::hkstring::hk_string_str_str(
            e,
            Ptr::new(buffer),
            Ptr::new(TAG_PACKFILE_OPEN_SPACE)
        )
    )
    .addr()
        == 0
        && typed_call!(
            FAMILY,
            0x00cb_1130,
            crate::havok::query_ops::hkstring::hk_string_str_str(
                e,
                Ptr::new(buffer),
                Ptr::new(TAG_PACKFILE_OPEN_CLOSE)
            )
        )
        .addr()
            == 0
    {
        return;
    }
    e.mem.set_u32(result, FORMAT_XML_PACKFILE);
    let tag = typed_call!(
        FAMILY,
        0x00cb_1130,
        crate::havok::query_ops::hkstring::hk_string_str_str(
            e,
            Ptr::new(buffer),
            Ptr::new(TAG_PACKFILE_OPEN)
        )
    )
    .addr();
    e.call(STRING_BUF_CONSTRUCTOR, &args![string_buf, tag]);
    e.call(STRING_PTR_CONSTRUCTOR, &args![frame]);
    let text = e.mem.u32(string_buf);
    let found = typed_call!(
        FAMILY,
        0x00d4_8440,
        crate::havok::service_ops::hkserializeutil::find_text_value(
            e,
            text,
            KEY_CLASS_VERSION,
            frame
        )
    );

    let assign = if found == 0 {
        Some(VERSION_3_0_0)
    } else {
        let class_version_text = e.mem.u32(frame) & 0xffff_fffe;
        let class_version = typed_call!(
            FAMILY,
            0x00cb_10f0,
            crate::havok::query_ops::hkstring::hk_string_atoi(
                e,
                Ptr::new(class_version_text),
                0u32 as i32
            )
        );
        if class_version == 1 {
            Some(VERSION_3_0_0)
        } else if (class_version.wrapping_sub(2) as u32) <= 5 {
            let text = e.mem.u32(string_buf);
            if typed_call!(
                FAMILY,
                0x00d4_8440,
                crate::havok::service_ops::hkserializeutil::find_text_value(
                    e,
                    text,
                    KEY_CONTENTS_VERSION,
                    result + 4
                )
            ) != 0
            {
                None
            } else {
                Some(VERSION_3_1_0)
            }
        } else {
            Some(VERSION_ERROR)
        }
    };
    if let Some(version) = assign {
        e.call(STRING_PTR_ASSIGN, &args![result + 4, version]);
    }
    typed_call!(
        FAMILY,
        0x00cb_0c00,
        crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(frame))
    );
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    let flags = e.mem.u32(string_buf + 8);
    e.mem.set_u32(string_buf + 4, 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(string_buf);
        release_storage(e, allocator, data, flags & 0x3fff_ffff);
    }
}
const CRT_MEMSET: u32 = 0x00ec_61c0;
const FORMAT_BINARY_TAGFILE: u32 = 4;
const FORMAT_PACKFILE: u32 = 2;
const FORMAT_XML_PACKFILE: u32 = 3;
const KEY_CLASS_VERSION: u32 = 0x010c_fa58;
const KEY_CONTENTS_VERSION: u32 = 0x010c_fa48;
const PACKFILE_MAGIC_FIRST: u32 = 0x57e0_e057;
const PACKFILE_MAGIC_SECOND: u32 = 0x10c0_c010;
const STRING_BUF_CONSTRUCTOR: u32 = 0x00d6_1a50;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
const STRING_PTR_CONSTRUCTOR: u32 = 0x00cb_0a60;
const TAG_PACKFILE_OPEN: u32 = 0x010c_fa68;
const TAG_PACKFILE_OPEN_CLOSE: u32 = 0x010c_fa74;
const TAG_PACKFILE_OPEN_SPACE: u32 = 0x010c_fa84;
const VERSION_3_0_0: u32 = 0x010c_fa28;
const VERSION_3_1_0: u32 = 0x010c_fa3c;
const VERSION_ERROR: u32 = 0x010c_fa34;
fn release_storage(e: &mut Engine, allocator: u32, data: u32, bytes: u32) {
    e.vcall(allocator, 0x10, &args![data, bytes]);
}
// Typed from 00d48af0
pub fn hk_serialize_util_detect_format(e: &mut Engine, stream: u32, result: u32) {
    // The exe's frame (`SUB ESP,0x154`, four pushes) is 0x164 bytes; the locals start at +0x10
    // (the saved result address, 00d48b1b; the read buffer at +0x18, 00d48b29).
    e.with_stack(0x164, |e, frame| {
        detect_format_in_frame(e, stream, result, frame.addr() + 0x10)
    });
}
