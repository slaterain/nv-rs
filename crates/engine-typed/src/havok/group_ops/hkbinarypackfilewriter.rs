use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
const FILE_HEADER_CLASS: u32 = 0x0126_c6c8;
const STRING_COPY_N: u32 = 0x00cb_10b0;
fn store_empty_relocation_info(e: &mut Engine, at: u32) {
    for array in [0u32, 0xc, 0x18, 0x24] {
        e.mem.set_u32(at + array, 0);
        e.mem.set_u32(at + array + 4, 0);
        e.mem.set_u32(at + array + 8, NOT_OWNED);
    }
    e.mem.set_u32(at + 0x30, 0);
}
const NOT_OWNED: u32 = 0x8000_0000;
// Typed from 00dbc6f0
pub fn write_class_name(e: &mut Engine, _unused_0: u32, context: u32, class: u32, base: u32) {
    let signature = typed_call!(
        FAMILY,
        0x00d4_7690,
        crate::havok::reflection::hk_class_get_signature(e, Ptr::new(class), 0u32)
    );
    let signature = if e.mem.u8(context + 0x4c) != 0 {
        signature.swap_bytes()
    } else {
        signature
    };
    let stream = e.mem.u32(context + 0x1c);
    e.with_stack(8, |e, record| {
        let record = record.addr();
        e.mem.set_u32(record, signature);
        e.mem.set_u8(record + 4, 9);
        e.vcall(stream, 0x10, &args![record, 5u32]);
    });
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
    );
    let position = e.vcall(stream, 0x20, &args![]).u32();
    e.call(
        STRING_MAP_INSERT,
        &args![context + 0x30, name, position.wrapping_sub(base)],
    );
    let length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(name))
    ) as u32;
    let stream = e.mem.u32(context + 0x1c);
    e.vcall(stream, 0x10, &args![name, length.wrapping_add(1)]);
}

// Typed from 00dbc860
pub fn save_file_header(
    e: &mut Engine,
    options: u32,
    writer: u32,
    stream: u32,
    section_count: u32,
) {
    e.with_stack(0x74, |e, frame| {
        let info = frame.addr();
        let header = info + 0x34;
        typed_call!(
            FAMILY,
            0x00cb_1280,
            crate::havok::callback_ops::hkstring::hk_string_mem_set(
                e,
                Ptr::new(header),
                0xffff_ffffu32 as i32,
                0x40u32
            )
        );
        e.mem.set_u32(header, 0x57e0_e057);
        e.mem.set_u32(header + 4, 0x10c0_c010);
        e.mem.set_u8(header + 0x28, 0);
        let first = e.mem.u32(options);
        e.mem.set_u32(header + 8, first);
        e.mem.set_u32(header + 0xc, 7);
        typed_call!(
            FAMILY,
            0x00cb_1260,
            crate::havok::callback_ops::hkstring::hk_string_mem_cpy(
                e,
                Ptr::new(header + 0x10),
                Ptr::new(options + 4),
                4u32
            )
        );
        e.mem.set_u32(header + 0x14, section_count);
        typed_call!(
            FAMILY,
            0x00cb_1280,
            crate::havok::callback_ops::hkstring::hk_string_mem_set(
                e,
                Ptr::new(header + 0x38),
                0xffff_ffffu32 as i32,
                8u32
            )
        );
        let version = e.mem.u32(options + 0xc);
        if version == 0 {
            typed_call!(
                FAMILY,
                0x00db_da20,
                crate::havok::state_ops::hkpackfilewriter::hkp_packfile_writer_get_current_version(
                    e,
                    header + 0x28,
                    0x10u32
                )
            );
        } else {
            e.call(STRING_COPY_N, &args![header + 0x28, version, 0x10u32]);
        }
        store_empty_relocation_info(e, info);
        e.vcall(writer, 0xc, &args![stream, header, FILE_HEADER_CLASS, info]);
        typed_call!(
            FAMILY,
            0x00e0_28e0,
            crate::havok::service_ops::hkrelocationinfo::hk_relocation_info_destructor(
                e,
                Ptr::new(info)
            )
        );
    });
}
