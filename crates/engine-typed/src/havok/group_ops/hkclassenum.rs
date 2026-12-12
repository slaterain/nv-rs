use super::layouts::HkClassEnum;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARCHIVE_WRITE32: u32 = 0x00d6_0940;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00db7570
pub fn hk_class_enum_get_name_of_value(
    e: &mut Engine,
    this: Ptr<HkClassEnum>,
    value: u32,
    out: u32,
) -> u32 {
    let count = e.get(this, HkClassEnum::m_numItems);
    let items = e.get(this, HkClassEnum::m_items).addr();
    let mut index = 0;
    while index < count {
        let item = items.wrapping_add((index as u32).wrapping_mul(8));
        if e.mem.u32(item) == value {
            let name = e.mem.u32(item + 4);
            e.mem.set_u32(out, name);
            return 0;
        }
        index += 1;
    }
    1
}

// Typed from 00db75b0
pub fn hk_class_enum_get_value_of_name(
    e: &mut Engine,
    this: Ptr<HkClassEnum>,
    name: u32,
    out: u32,
) -> u32 {
    let mut index: i32 = 0;
    if e.get(this, HkClassEnum::m_numItems) > index {
        loop {
            let items = e.get(this, HkClassEnum::m_items).addr();
            let item = items.wrapping_add((index as u32).wrapping_mul(8));
            let item_name = e.mem.u32(item + 4);
            if typed_call!(
                FAMILY,
                0x00cb_0fe0,
                crate::havok::sdk::hkstring::hk_string_str_casecmp(e, name, item_name)
            ) as u32
                == 0
            {
                let items = e.get(this, HkClassEnum::m_items).addr();
                let value = e
                    .mem
                    .u32(items.wrapping_add((index as u32).wrapping_mul(8)));
                e.mem.set_u32(out, value);
                return 0;
            }
            index += 1;
            if index >= e.get(this, HkClassEnum::m_numItems) {
                break;
            }
        }
    }
    1
}

// Typed from 00db7600
pub fn hk_class_enum_write_signature(e: &mut Engine, this: Ptr<HkClassEnum>, writer: u32) {
    e.with_stack(0x10, |e, archive| {
        let archive = archive.addr();
        typed_call!(
            FAMILY,
            0x00d6_0830,
            crate::havok::dispatch_ops::hkoarchive::hk_oarchive_constructor(
                e,
                Ptr::new(archive),
                Ptr::new(writer),
                0u8
            ); words archive, writer, this.addr() & 0xffff_ff00
        );
        let name = e.get(this, HkClassEnum::m_name).addr();
        let length = typed_call!(
            FAMILY,
            0x00cb_10d0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(name))
        ) as u32;
        typed_call!(
            FAMILY,
            0x00d6_07b0,
            crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_raw(
                e,
                Ptr::new(archive),
                Ptr::new(name),
                length
            )
        );
        let count = e.get(this, HkClassEnum::m_numItems);
        let mut index: i32 = 0;
        if count > 0 {
            loop {
                let items = e.get(this, HkClassEnum::m_items).addr();
                let item = items.wrapping_add((index as u32).wrapping_mul(8));
                let item_name = e.mem.u32(item + 4);
                let length = typed_call!(
                    FAMILY,
                    0x00cb_10d0,
                    crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(item_name))
                ) as u32;
                typed_call!(
                    FAMILY,
                    0x00d6_07b0,
                    crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_raw(
                        e,
                        Ptr::new(archive),
                        Ptr::new(item_name),
                        length
                    )
                );
                let value = e.mem.u32(item);
                e.call(ARCHIVE_WRITE32, &args![archive, value]);
                index += 1;
                if index >= count {
                    break;
                }
            }
        }
        e.call(ARCHIVE_WRITE32, &args![archive, count]);
        typed_call!(
            FAMILY,
            0x00d6_0590,
            crate::havok::dispatch_ops::hkoarchive::hk_oarchive_destructor(e, Ptr::new(archive))
        );
    });
}

// Typed from 00db76c0
pub fn the_signature_crc_is_the_writer_result_after_writing_the_signature(
    e: &mut Engine,
    this: Ptr<HkClassEnum>,
) -> u32 {
    e.with_stack(0xc, |e, writer| {
        let writer = writer.addr();
        typed_call!(
            FAMILY,
            0x00db_7870,
            crate::havok::dispatch_ops::hkcrc32streamwriter::writer_computes_the_standard_crc_ov2(
                e,
                Ptr::new(writer),
                0u32
            )
        );
        typed_call!(
            FAMILY,
            0x00db_7600,
            crate::havok::group_ops::hkclassenum::hk_class_enum_write_signature(
                e,
                this.cast(),
                writer
            )
        );
        typed_call!(
            FAMILY,
            0x00db_7860,
            crate::havok::dispatch_ops::hkcrc32streamwriter::writer_computes_the_standard_crc(
                e,
                Ptr::new(writer)
            )
        )
    })
}

// Typed from 00db76f0
pub fn hk_class_enum_decompose_flags(
    e: &mut Engine,
    this: Ptr<HkClassEnum>,
    flags: u32,
    names: u32,
    rest: u32,
) -> bool {
    let mut flags = flags;
    e.mem.set_u32(names + 4, 0);
    let mut index = e.get(this, HkClassEnum::m_numItems).wrapping_sub(1);
    while index >= 0 && flags != 0 {
        let items = e.get(this, HkClassEnum::m_items).addr();
        let item = items.wrapping_add((index as u32).wrapping_mul(8));
        let value = e.mem.u32(item);
        if value & flags == value {
            let name = e.mem.u32(item + 4);
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let capacity = e.mem.u32(names + 8) & CAPACITY_MASK;
            if e.mem.u32(names + 4) == capacity {
                let allocator = e.mem.u32(router + 0x10);
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(names),
                        4u32 as i32
                    )
                );
            }
            let size = e.mem.u32(names + 4);
            let data = e.mem.u32(names);
            e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), name);
            e.mem.set_u32(names + 4, size.wrapping_add(1));
            flags &= !value;
        }
        index = index.wrapping_sub(1);
    }
    e.mem.set_u32(rest, flags);
    flags != 0
}
