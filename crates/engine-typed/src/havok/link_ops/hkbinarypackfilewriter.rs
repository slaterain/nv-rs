use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEM_SET: u32 = 0x00cb_1280;
const STRING_COPY_N: u32 = 0x00cb_10b0;
fn reserve_at_least(e: &mut Engine, array: u32, wanted: i32, element: u32) {
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let target = capacity.wrapping_add(capacity).max(wanted);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target,
                element as i32
            )
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;
const ARCHIVE_WRITE_ARRAY_32: u32 = 0x00d6_0aa0;
const HOST_ENDIAN_FLAG: u32 = 0x011b_7b89;
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const NOT_OWNED: u32 = 0x8000_0000;
const PLATFORM_WRITER_GET_LAYOUT: u32 = 0x00e0_2a70;
const SECTION_HEADER_CLASS: u32 = 0x0126_c698;
fn release_owned(e: &mut Engine, allocator: u32, data: u32, capacity: u32, element: u32) {
    if capacity & NOT_OWNED == 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn store_empty_relocation_info(e: &mut Engine, at: u32) {
    for array in [0u32, 0xc, 0x18, 0x24] {
        e.mem.set_u32(at + array, 0);
        e.mem.set_u32(at + array + 4, 0);
        e.mem.set_u32(at + array + 8, NOT_OWNED);
    }
    e.mem.set_u32(at + 0x30, 0);
}
const CRT_MEM_SET: u32 = 0x00ec_61c0;
const CLASS_OBJECTS: [u32; 4] = [0x0126_cae8, 0x0126_ca58, 0x0126_cab8, 0x0126_ca88];
const SECTION_INDEX: u32 = 0x00db_dd40;
const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
const STRING_MAP_FIND_KEY: u32 = 0x00d8_7580;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
const TYPES_TAG_POINTER: u32 = 0x011b_7aec;
const BASE_VTABLE: u32 = 0x0102_e388;
const SUB_STREAM_VTABLE: u32 = 0x010d_65ec;
// Typed from 00dbc7a0
pub fn fill_section_tags(e: &mut Engine, this: Ptr, context: u32) {
    let t = this.addr();
    let wanted = e.mem.i32(t + 0x68);
    let array = context + 4;
    reserve_at_least(e, array, wanted, 0x30);
    let size = e.mem.i32(array + 4);
    let count = wanted.wrapping_sub(size);
    let mut slot = size.wrapping_mul(3).wrapping_shl(4) as u32;
    slot = slot.wrapping_add(e.mem.u32(array));
    if count > 0 {
        for _ in 0..count {
            // The exe skips a null element (placement new of a null pointer).
            if slot != 0 {
                e.call(MEM_SET, &args![slot, 0u32, 4u32]);
            }
            slot = slot.wrapping_add(0x30);
        }
    }
    e.mem.set_u32(array + 4, wanted as u32);
    let bytes = typed_call!(
        FAMILY,
        0x00db_d720,
        crate::havok::dispatch_ops::hkbinarypackfilewriter::section_array_bytes(e, array)
    );
    let data = e.mem.u32(array);
    e.call(MEM_SET, &args![data, 0xffff_ffffu32, bytes]);
    let mut i = 0i32;
    while i < e.mem.i32(t + 0x68) {
        let name = e.mem.u32(e.mem.u32(t + 0x64).wrapping_add((i as u32) << 2));
        let data = e.mem.u32(array);
        let element = data.wrapping_add((i as u32).wrapping_mul(0x30));
        e.call(STRING_COPY_N, &args![element, name, 0x13u32]);
        i += 1;
    }
}

// Typed from 00dbc960
pub fn do_deferred_writes(e: &mut Engine, this: Ptr, context: u32, position: u32) {
    let t = this.addr();
    e.with_stack(0xa0, |e, frame| {
        let f = frame.addr();
        let array_a = f + 0x20;
        let array_b = f + 0x2c;
        let archive = f + 0x8c;
        let swap = e.mem.u8(context + 0x4c);
        let stream = e.mem.u32(context + 0x1c);
        typed_call!(FAMILY,0x00d6_0830, crate::havok::dispatch_ops::hkoarchive::hk_oarchive_constructor(e, Ptr::new(archive), Ptr::new(stream), swap.to_le_bytes()[0]));
        let mut section_index = 0i32;
        if e.mem.i32(context + 8) > 0 {
            let mut section_offset = 0u32;
            let mut info_offset = 0u32;
            loop {
                let item_array = e.mem.u32(context + 0x40).wrapping_add(info_offset) + 0xc;
                let section = e.mem.u32(context + 4).wrapping_add(section_offset);
                e.mem.set_u32(array_a, 0);
                e.mem.set_u32(array_a + 4, 0);
                e.mem.set_u32(array_a + 8, NOT_OWNED);
                let wanted = e.mem.i32(item_array + 4).wrapping_mul(3);
                reserve_at_least(e, array_a, wanted, 4);
                let size = e.mem.i32(array_a + 4);
                let data = e.mem.u32(array_a);
                let fill = wanted.wrapping_sub(size);
                if fill > 0 {
                    let first = data.wrapping_add((size as u32) << 2);
                    for k in 0..fill as u32 {
                        e.mem.set_u32(first + (k << 2), 0xffff_ffff);
                    }
                }
                e.mem.set_u32(array_a + 4, wanted as u32);
                if e.mem.i32(item_array + 4) > 0 {
                    let mut written = 0u32;
                    let mut offset = 0u32;
                    let mut j = 0i32;
                    loop {
                        let items = e.mem.u32(item_array);
                        let key = e.mem.u32(items.wrapping_add(offset) + 4);
                        let index = e
                            .call(MAP_GET_WITH_DEFAULT, &args![t + 0x14, key, -3i32])
                            .i32();
                        if index >= 0 {
                            let entries = e.mem.u32(context + 0x10);
                            let entry = entries.wrapping_add((index as u32) << 3);
                            if e.mem.i32(entry) >= 0 {
                                let items = e.mem.u32(item_array);
                                let relative = e
                                    .mem
                                    .u32(items.wrapping_add(offset))
                                    .wrapping_sub(e.mem.u32(section + 0x14));
                                let out = e.mem.u32(array_a).wrapping_add(written);
                                e.mem.set_u32(out, relative);
                                let entries = e.mem.u32(context + 0x10);
                                let entry = entries.wrapping_add((index as u32) << 3);
                                let first = e.mem.u32(entry);
                                e.mem.set_u32(out + 4, first);
                                let entries = e.mem.u32(context + 0x10);
                                let entry = entries.wrapping_add((index as u32) << 3);
                                let second = e.mem.u32(entry + 4);
                                e.mem.set_u32(out + 8, second);
                                written = written.wrapping_add(0xc);
                            }
                        }
                        j += 1;
                        offset = offset.wrapping_add(0x10);
                        if j >= e.mem.i32(item_array + 4) {
                            break;
                        }
                    }
                }
                let target = e
                    .mem
                    .u32(section + 0x1c)
                    .wrapping_add(e.mem.u32(section + 0x14));
                let stream = e.mem.u32(context + 0x1c);
                e.vcall(stream, 0x1c, &args![target, 0u32]);
                let data = e.mem.u32(array_a);
                let size = e.mem.u32(array_a + 4);
                e.call(ARCHIVE_WRITE_ARRAY_32, &args![archive, data, size]);
                let allocator = router_allocator(e);
                let capacity = e.mem.u32(array_a + 8);
                e.mem.set_u32(array_a + 4, 0);
                let data = e.mem.u32(array_a);
                release_owned(e, allocator, data, capacity, 4);

                let item_array = e.mem.u32(context + 0x40).wrapping_add(info_offset) + 0x18;
                let section = e.mem.u32(context + 4).wrapping_add(section_offset);
                e.mem.set_u32(array_b, 0);
                e.mem.set_u32(array_b + 4, 0);
                e.mem.set_u32(array_b + 8, NOT_OWNED);
                let wanted = e.mem.i32(item_array + 4).wrapping_mul(3);
                e.mem.set_u32(array_a, 0);
                e.mem.set_u32(array_a + 8, NOT_OWNED);
                reserve_at_least(e, array_b, wanted, 4);
                e.mem.set_u32(array_b + 4, wanted as u32);
                if e.mem.i32(item_array + 4) > 0 {
                    let mut offset = 0u32;
                    let mut j = 0i32;
                    loop {
                        let items = e.mem.u32(item_array);
                        let relative = e
                            .mem
                            .u32(items.wrapping_add(j as u32 * 8))
                            .wrapping_sub(e.mem.u32(section + 0x14));
                        let out = e.mem.u32(array_b).wrapping_add(offset);
                        e.mem.set_u32(out, relative);
                        e.mem.set_u32(out + 4, 0);
                        let items = e.mem.u32(item_array);
                        let name = e.mem.u32(items.wrapping_add(j as u32 * 8) + 4);
                        let value = typed_call!(FAMILY,0x00d8_7800, crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(e, Ptr::new(context + 0x30), Ptr::new(name), u32::MAX));
                        let out = e.mem.u32(array_b).wrapping_add(offset);
                        e.mem.set_u32(out + 8, value);
                        j += 1;
                        offset = offset.wrapping_add(0xc);
                        if j >= e.mem.i32(item_array + 4) {
                            break;
                        }
                    }
                }
                let target = e
                    .mem
                    .u32(section + 0x20)
                    .wrapping_add(e.mem.u32(section + 0x14));
                let stream = e.mem.u32(context + 0x1c);
                e.vcall(stream, 0x1c, &args![target, 0u32]);
                let data = e.mem.u32(array_b);
                let size = e.mem.u32(array_b + 4);
                e.call(ARCHIVE_WRITE_ARRAY_32, &args![archive, data, size]);
                let allocator = router_allocator(e);
                let capacity = e.mem.u32(array_b + 8);
                e.mem.set_u32(array_b + 4, 0);
                let data = e.mem.u32(array_b);
                release_owned(e, allocator, data, capacity, 4);

                section_index += 1;
                section_offset = section_offset.wrapping_add(0x30);
                info_offset = info_offset.wrapping_add(0x34);
                e.mem.set_u32(array_b, 0);
                e.mem.set_u32(array_b + 8, NOT_OWNED);
                if section_index >= e.mem.i32(context + 8) {
                    break;
                }
            }
        }
        let stream = e.mem.u32(context + 0x1c);
        e.vcall(stream, 0x1c, &args![position, 0u32]);
        section_index = 0;
        if e.mem.i32(context + 8) > 0 {
            let mut offset = 0u32;
            let writer = context + 0x20;
            loop {
                let section = e.mem.u32(context + 4).wrapping_add(offset);
                let info = f + 0x58;
                store_empty_relocation_info(e, info);
                let stream = e.mem.u32(context + 0x1c);
                e.vcall(
                    writer,
                    0xc,
                    &args![stream, section, SECTION_HEADER_CLASS, info],
                );
                typed_call!(FAMILY,0x00e0_28e0, crate::havok::service_ops::hkrelocationinfo::hk_relocation_info_destructor(e, Ptr::new(info)));
                section_index += 1;
                offset = offset.wrapping_add(0x30);
                if section_index >= e.mem.i32(context + 8) {
                    break;
                }
            }
        }
        let stream = e.mem.u32(context + 0x1c);
        e.vcall(stream, 0x1c, &args![0x18u32, 0u32]);
        let layout = e
            .call(PLATFORM_WRITER_GET_LAYOUT, &args![context + 0x20])
            .u32();
        let flag = (e.mem.u32(layout) >> 8).to_le_bytes()[0];
        let swap = u32::from(flag != e.mem.u8(HOST_ENDIAN_FLAG));
        let stream = e.mem.u32(context + 0x1c);
        let second = f + 0x48;
        typed_call!(FAMILY,0x00d6_0830, crate::havok::dispatch_ops::hkoarchive::hk_oarchive_constructor(e, Ptr::new(second), Ptr::new(stream), swap.to_le_bytes()[0]));
        let entry_index = e.mem.u32(t + 0x8c);
        let entries = e.mem.u32(context + 0x10);
        let word = e.mem.u32(entries.wrapping_add(entry_index << 3));
        e.call(ARCHIVE_WRITE_32, &args![second, word]);
        let entry_index = e.mem.u32(t + 0x8c);
        let entries = e.mem.u32(context + 0x10);
        let word = e.mem.u32(entries.wrapping_add(entry_index << 3) + 4);
        e.call(ARCHIVE_WRITE_32, &args![second, word]);
        let pending_index = e.mem.u32(t + 0x90);
        let pending = e.mem.u32(t + 8);
        let first = e
            .mem
            .u32(pending.wrapping_add(pending_index.wrapping_mul(3) << 3));
        e.call(ARCHIVE_WRITE_32, &args![second, 0u32]);
        let name = typed_call!(FAMILY,0x00d4_6d40, crate::havok::reflection::hk_class_get_name(e, Ptr::new(first)));
        let value = typed_call!(FAMILY,0x00d8_7800, crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(e, Ptr::new(context + 0x30), Ptr::new(name), u32::MAX));
        e.call(ARCHIVE_WRITE_32, &args![second, value]);
        typed_call!(FAMILY,0x00d6_0590, crate::havok::dispatch_ops::hkoarchive::hk_oarchive_destructor(e, Ptr::new(second)));
        typed_call!(FAMILY,0x00d6_0590, crate::havok::dispatch_ops::hkoarchive::hk_oarchive_destructor(e, Ptr::new(archive)));
    });
}

// Typed from 00dbcdd0
pub fn pad_up(e: &mut Engine, alignment: u32, stream: u32) {
    let position = e.vcall(stream, 0x20, &args![]).u32();
    e.with_stack(0x2c, |e, local| {
        let array = local.addr();
        e.mem.set_u32(array, array + 0xc);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0020);
        reserve_at_least(e, array, alignment as i32, 1);
        let size = e.mem.u32(array + 4);
        let data = e.mem.u32(array);
        let count = (alignment as i32).wrapping_sub(size as i32);
        if count > 0 {
            e.call(
                CRT_MEM_SET,
                &args![size.wrapping_add(data), 0xffff_ffffu32, count as u32],
            );
        }
        let remainder = alignment.wrapping_sub(1) & position;
        e.mem.set_u32(array + 4, alignment);
        if remainder != 0 {
            let data = e.mem.u32(array);
            e.vcall(
                stream,
                0x10,
                &args![data, alignment.wrapping_sub(remainder)],
            );
        }
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        let data = e.mem.u32(array);
        release_owned(e, allocator, data, capacity, 1);
    });
}

// Typed from 00dbcea0
pub fn write_all_objects(e: &mut Engine, this: Ptr, context: u32) {
    let t = this.addr();
    let section0 = e.mem.u32(context + 4);
    let stream = e.mem.u32(context + 0x1c);
    let tell = e.vcall(stream, 0x20, &args![]).u32();
    e.mem.set_u32(section0 + 0x14, tell);
    e.with_stack(0x90, |e, frame| {
        let f = frame.addr();
        let names = f + 0x48;
        let info = f + 0x58;
        let archive = f + 0x38;
        let flag = f + 0x13;
        e.call(STRING_MAP_CONSTRUCT, &args![names, 0u32]);
        for class in CLASS_OBJECTS {
            let name = typed_call!(
                FAMILY,
                0x00d4_6d40,
                crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
            );
            e.call(STRING_MAP_INSERT, &args![names, name, 1u32]);
            let base = e.mem.u32(section0 + 0x14);
            e.call(0x00db_c6f0, &args![t, context, class, base]);
        }
        if e.mem.i32(t + 0xc) > 0 {
            let mut j = 0i32;
            let mut offset = 0u32;
            loop {
                let pending = e.mem.u32(t + 8);
                let class = e.mem.u32(pending.wrapping_add(offset) + 4);
                let name = typed_call!(
                    FAMILY,
                    0x00d4_6d40,
                    crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
                );
                let found = e.call(STRING_MAP_FIND_KEY, &args![names, name]).u32();
                typed_call!(
                    FAMILY,
                    0x00d8_74b0,
                    crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(
                        e,
                        Ptr::new(names),
                        Ptr::new(flag),
                        found as i32
                    )
                );
                if e.mem.u8(flag) == 0 {
                    let pending = e.mem.u32(t + 8);
                    let class = e.mem.u32(pending.wrapping_add(offset) + 4);
                    let name = typed_call!(
                        FAMILY,
                        0x00d4_6d40,
                        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
                    );
                    e.call(STRING_MAP_INSERT, &args![names, name, 1u32]);
                    let pending = e.mem.u32(t + 8);
                    let base = e.mem.u32(section0 + 0x14);
                    let class = e.mem.u32(pending.wrapping_add(offset) + 4);
                    e.call(0x00db_c6f0, &args![t, context, class, base]);
                }
                j += 1;
                offset = offset.wrapping_add(0x18);
                if j >= e.mem.i32(t + 0xc) {
                    break;
                }
            }
        }
        let stream = e.mem.u32(context + 0x1c);
        typed_call!(
            FAMILY,
            0x00db_cdd0,
            crate::havok::link_ops::hkbinarypackfilewriter::pad_up(e, 0x10, stream)
        );
        let stream = e.mem.u32(context + 0x1c);
        let tell = e.vcall(stream, 0x20, &args![]).u32();
        let relative = tell.wrapping_sub(e.mem.u32(section0 + 0x14));
        for field in [0x18u32, 0x1c, 0x20, 0x24, 0x28, 0x2c] {
            e.mem.set_u32(section0 + field, relative);
        }
        typed_call!(
            FAMILY,
            0x00d8_77d0,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(names))
        );

        let pending_count = e.mem.i32(t + 0xc);
        reserve_at_least(e, context + 0x10, pending_count, 8);
        e.mem.set_u32(context + 0x14, pending_count as u32);
        let section_count = e.mem.i32(context + 8);
        reserve_at_least(e, context + 0x40, section_count, 0x34);
        // Destroy the infos past the new count, then construct the missing ones.
        let size = e.mem.i32(context + 0x44);
        let mut surplus = size.wrapping_sub(section_count);
        let mut cursor = e
            .mem
            .u32(context + 0x40)
            .wrapping_add((section_count as u32).wrapping_mul(0x34));
        if surplus > 0 {
            loop {
                typed_call!(
                    FAMILY,
                    0x00e0_28e0,
                    crate::havok::service_ops::hkrelocationinfo::hk_relocation_info_destructor(
                        e,
                        Ptr::new(cursor)
                    )
                );
                cursor = cursor.wrapping_add(0x34);
                surplus -= 1;
                if surplus == 0 {
                    break;
                }
            }
        }
        let size = e.mem.i32(context + 0x44);
        let mut missing = section_count.wrapping_sub(size);
        let mut element = e
            .mem
            .u32(context + 0x40)
            .wrapping_add((size as u32).wrapping_mul(0x34));
        if missing > 0 {
            loop {
                // The exe skips a null element (placement new of a null pointer).
                if element != 0 {
                    store_empty_relocation_info(e, element);
                }
                element = element.wrapping_add(0x34);
                missing -= 1;
                if missing == 0 {
                    break;
                }
            }
        }
        e.mem.set_u32(context + 0x44, section_count as u32);
        let tag = e.mem.u32(TYPES_TAG_POINTER);
        let types_index = e.call(SECTION_INDEX, &args![t, tag]).i32();
        let mut s = 1i32;
        if e.mem.i32(context + 8) > 1 {
            let mut info_offset = 0x34u32;
            let mut section_offset = 0x30u32;
            loop {
                let section = e.mem.u32(context + 4).wrapping_add(section_offset);
                let stream = e.mem.u32(context + 0x1c);
                let tell = e.vcall(stream, 0x20, &args![]).u32();
                e.mem.set_u32(section + 0x14, tell);
                let options = e.mem.u32(context);
                store_empty_relocation_info(e, info);
                if e.mem.u8(options + 8) == 0 && s == types_index {
                    // The pending writes of the types section get the entry (-1, -1).
                    let mut k = 0i32;
                    if e.mem.i32(t + 0xc) > 0 {
                        let mut offset = 0u32;
                        loop {
                            let pending = e.mem.u32(t + 8);
                            if e.mem.i32(pending.wrapping_add(offset) + 0x10) == types_index {
                                let entries = e.mem.u32(context + 0x10);
                                e.mem
                                    .set_u32(entries.wrapping_add((k as u32) << 3), 0xffff_ffff);
                                let entries = e.mem.u32(context + 0x10);
                                e.mem.set_u32(
                                    entries.wrapping_add((k as u32) << 3) + 4,
                                    0xffff_ffff,
                                );
                            }
                            k += 1;
                            offset = offset.wrapping_add(0x18);
                            if k >= e.mem.i32(t + 0xc) {
                                break;
                            }
                        }
                    }
                } else if e.mem.i32(t + 0xc) > 0 {
                    let mut k = 0i32;
                    let mut offset = 0u32;
                    loop {
                        let pending = e.mem.u32(t + 8).wrapping_add(offset);
                        if e.mem.i32(pending + 0x10) == s {
                            let class = e.mem.u32(pending + 4);
                            let object = e.mem.u32(pending);
                            let entries = e.mem.u32(context + 0x10);
                            let entry_offset = (k as u32) << 3;
                            e.mem.set_u32(entries.wrapping_add(entry_offset), s as u32);
                            let entry = e.mem.u32(context + 0x10).wrapping_add(entry_offset);
                            let stream = e.mem.u32(context + 0x1c);
                            let tell = e.vcall(stream, 0x20, &args![]).u32();
                            let relative = tell.wrapping_sub(e.mem.u32(section + 0x14));
                            e.mem.set_u32(entry + 4, relative);
                            let stream = e.mem.u32(context + 0x1c);
                            if class != 0 {
                                e.vcall(context + 0x20, 0xc, &args![stream, object, class, info]);
                            } else {
                                let size = e.mem.u32(pending + 0x14);
                                let data = e.mem.u32(pending);
                                e.vcall(stream, 0x10, &args![data, size]);
                            }
                        }
                        k += 1;
                        offset = offset.wrapping_add(0x18);
                        if k >= e.mem.i32(t + 0xc) {
                            break;
                        }
                    }
                }
                // Rebase the first array by the section start.
                let mut index = 0i32;
                while index < e.mem.i32(info + 4) {
                    let data = e.mem.u32(info);
                    let at = data.wrapping_add((index as u32) << 3);
                    let rebased = e.mem.u32(at).wrapping_sub(e.mem.u32(section + 0x14));
                    e.mem.set_u32(at, rebased);
                    let data = e.mem.u32(info);
                    let at = data.wrapping_add((index as u32) << 3) + 4;
                    let rebased = e.mem.u32(at).wrapping_sub(e.mem.u32(section + 0x14));
                    e.mem.set_u32(at, rebased);
                    index += 1;
                }
                // Move the second array's items that the map resolves into the fourth array.
                let mut i = e.mem.i32(info + 0x10).wrapping_sub(1);
                if i >= 0 {
                    let mut offset = (i as u32) << 4;
                    loop {
                        let data = e.mem.u32(info + 0xc);
                        let key = e.mem.u32(data.wrapping_add(offset) + 4);
                        let value = e
                            .call(MAP_GET_WITH_DEFAULT, &args![t + 0x20, key, 0u32])
                            .u32();
                        if value != 0 {
                            let item = e.mem.u32(info + 0xc).wrapping_add(offset);
                            let allocator = router_allocator(e);
                            let capacity = e.mem.u32(info + 0x2c) & CAPACITY_MASK;
                            if e.mem.u32(info + 0x28) == capacity {
                                typed_call!(
                                    FAMILY,
                                    0x00c9_0940,
                                    crate::havok::world::reserve_more(
                                        e,
                                        Ptr::new(allocator),
                                        Ptr::new(info + 0x24),
                                        8u32 as i32
                                    )
                                );
                            }
                            let count = e.mem.u32(info + 0x28);
                            let slot = e.mem.u32(info + 0x24).wrapping_add(count << 3);
                            e.mem.set_u32(info + 0x28, count.wrapping_add(1));
                            let relative = e.mem.u32(item).wrapping_sub(e.mem.u32(section + 0x14));
                            e.mem.set_u32(slot + 4, value);
                            e.mem.set_u32(slot, relative);
                            let remaining = e.mem.i32(info + 0x10).wrapping_sub(1);
                            e.mem.set_u32(info + 0x10, remaining as u32);
                            if remaining != i {
                                // Overwrite the item with the last one (four words).
                                let data = e.mem.u32(info + 0xc);
                                let source = ((remaining as u32) << 4).wrapping_add(data);
                                let target = data.wrapping_add(offset);
                                for word in 0..4u32 {
                                    let moved = e.mem.u32(source + (word << 2));
                                    e.mem.set_u32(target + (word << 2), moved);
                                }
                            }
                        }
                        i -= 1;
                        offset = offset.wrapping_sub(0x10);
                        if i < 0 {
                            break;
                        }
                    }
                }
                let swap = e.mem.u8(context + 0x4c);
                let stream = e.mem.u32(context + 0x1c);
                typed_call!(
                    FAMILY,
                    0x00d6_0830,
                    crate::havok::dispatch_ops::hkoarchive::hk_oarchive_constructor(
                        e,
                        Ptr::new(archive),
                        Ptr::new(stream),
                        swap.to_le_bytes()[0]
                    )
                );
                let tell = e.vcall(stream, 0x20, &args![]).u32();
                let relative = tell.wrapping_sub(e.mem.u32(section + 0x14));
                e.mem.set_u32(section + 0x18, relative);
                let data = e.mem.u32(info);
                let count = e.mem.u32(info + 4).wrapping_add(e.mem.u32(info + 4));
                typed_call!(
                    FAMILY,
                    0x00d6_0600,
                    crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_array_generic(
                        e,
                        Ptr::new(archive),
                        Ptr::new(data),
                        4u32 as i32,
                        count as i32
                    )
                );
                let stream = e.mem.u32(context + 0x1c);
                typed_call!(
                    FAMILY,
                    0x00db_cdd0,
                    crate::havok::link_ops::hkbinarypackfilewriter::pad_up(e, 0x10, stream)
                );
                let stream = e.mem.u32(context + 0x1c);
                let tell = e.vcall(stream, 0x20, &args![]).u32();
                let relative = tell.wrapping_sub(e.mem.u32(section + 0x14));
                e.mem.set_u32(section + 0x1c, relative);
                let skip = e.mem.u32(info + 0x10).wrapping_mul(12);
                e.vcall(stream, 0x1c, &args![skip, 1u32]);
                let infos = e.mem.u32(context + 0x40);
                typed_call!(
                    FAMILY,
                    0x00d9_ec10,
                    crate::havok::sdk::support_97_swaps_three_words::swaps_three_words(
                        e,
                        Ptr::new(infos.wrapping_add(info_offset) + 0xc),
                        Ptr::new(info + 0xc)
                    )
                );
                let stream = e.mem.u32(context + 0x1c);
                typed_call!(
                    FAMILY,
                    0x00db_cdd0,
                    crate::havok::link_ops::hkbinarypackfilewriter::pad_up(e, 0x10, stream)
                );
                let stream = e.mem.u32(context + 0x1c);
                let tell = e.vcall(stream, 0x20, &args![]).u32();
                let relative = tell.wrapping_sub(e.mem.u32(section + 0x14));
                e.mem.set_u32(section + 0x20, relative);
                let skip = e.mem.u32(info + 0x1c).wrapping_mul(12);
                e.vcall(stream, 0x1c, &args![skip, 1u32]);
                let infos = e.mem.u32(context + 0x40);
                typed_call!(
                    FAMILY,
                    0x00d9_ec10,
                    crate::havok::sdk::support_97_swaps_three_words::swaps_three_words(
                        e,
                        Ptr::new(infos.wrapping_add(info_offset) + 0x18),
                        Ptr::new(info + 0x18)
                    )
                );
                let stream = e.mem.u32(context + 0x1c);
                typed_call!(
                    FAMILY,
                    0x00db_cdd0,
                    crate::havok::link_ops::hkbinarypackfilewriter::pad_up(e, 0x10, stream)
                );
                let stream = e.mem.u32(context + 0x1c);
                let tell = e.vcall(stream, 0x20, &args![]).u32();
                let relative = tell.wrapping_sub(e.mem.u32(section + 0x14));
                e.mem.set_u32(section + 0x24, relative);
                // The exported names: the offset of each exported object of this section, then
                // its name, padded to 4.
                let mask = e.mem.i32(t + 0x34);
                let mut slot = 0i32;
                if mask >= 0 {
                    let mut at = e.mem.u32(t + 0x2c);
                    loop {
                        if e.mem.u32(at) != 0xffff_ffff {
                            break;
                        }
                        slot += 1;
                        at = at.wrapping_add(8);
                        if slot > mask {
                            break;
                        }
                    }
                }
                let mut exported = false;
                if slot <= mask {
                    loop {
                        let exports = e.mem.u32(t + 0x2c);
                        let key = e.mem.u32(exports.wrapping_add((slot as u32) << 3));
                        let index = e
                            .call(MAP_GET_WITH_DEFAULT, &args![t + 0x14, key, -1i32])
                            .i32();
                        if index >= 0 {
                            let pending = e.mem.u32(t + 8);
                            let at = pending.wrapping_add((index as u32).wrapping_mul(0x18));
                            if e.mem.i32(at + 0x10) == s {
                                let exports = e.mem.u32(t + 0x2c);
                                let name = e.mem.u32(exports.wrapping_add((slot as u32) << 3) + 4);
                                let entries = e.mem.u32(context + 0x10);
                                let offset =
                                    e.mem.u32(entries.wrapping_add((index as u32) << 3) + 4);
                                exported = true;
                                e.call(ARCHIVE_WRITE_32, &args![archive, offset]);
                                let length = typed_call!(
                                    FAMILY,
                                    0x00cb_10d0,
                                    crate::havok::dispatch_ops::hkstring::hk_string_str_len(
                                        e,
                                        Ptr::new(name)
                                    )
                                ) as u32;
                                typed_call!(
                                    FAMILY,
                                    0x00d6_07b0,
                                    crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_raw(
                                        e,
                                        Ptr::new(archive),
                                        Ptr::new(name),
                                        length.wrapping_add(1)
                                    )
                                );
                                let stream = e.mem.u32(context + 0x1c);
                                typed_call!(
                                    FAMILY,
                                    0x00db_cdd0,
                                    crate::havok::link_ops::hkbinarypackfilewriter::pad_up(
                                        e, 4, stream
                                    )
                                );
                            }
                        }
                        let mask = e.mem.i32(t + 0x34);
                        let mut next = slot.wrapping_add(1);
                        if next <= mask {
                            let mut at = e.mem.u32(t + 0x2c).wrapping_add((next as u32) << 3);
                            loop {
                                if e.mem.u32(at) != 0xffff_ffff {
                                    break;
                                }
                                next += 1;
                                at = at.wrapping_add(8);
                                if next > mask {
                                    break;
                                }
                            }
                        }
                        slot = next;
                        if slot > mask {
                            break;
                        }
                    }
                    if exported {
                        e.call(ARCHIVE_WRITE_32, &args![archive, 0xffff_ffffu32]);
                        let stream = e.mem.u32(context + 0x1c);
                        typed_call!(
                            FAMILY,
                            0x00db_cdd0,
                            crate::havok::link_ops::hkbinarypackfilewriter::pad_up(e, 0x10, stream)
                        );
                    }
                }
                let stream = e.mem.u32(context + 0x1c);
                let tell = e.vcall(stream, 0x20, &args![]).u32();
                let relative = tell.wrapping_sub(e.mem.u32(section + 0x14));
                e.mem.set_u32(section + 0x28, relative);
                // The imported names collected in the fourth array.
                let mut count = e.mem.i32(info + 0x28);
                if count > 0 {
                    let mut b = 0u32;
                    loop {
                        let data = e.mem.u32(info + 0x24);
                        let item = data.wrapping_add(b << 3);
                        let offset = e.mem.u32(item);
                        e.call(ARCHIVE_WRITE_32, &args![archive, offset]);
                        let name = e.mem.u32(item + 4);
                        let length = typed_call!(
                            FAMILY,
                            0x00cb_10d0,
                            crate::havok::dispatch_ops::hkstring::hk_string_str_len(
                                e,
                                Ptr::new(name)
                            )
                        ) as u32;
                        typed_call!(
                            FAMILY,
                            0x00d6_07b0,
                            crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_raw(
                                e,
                                Ptr::new(archive),
                                Ptr::new(name),
                                length.wrapping_add(1)
                            )
                        );
                        let stream = e.mem.u32(context + 0x1c);
                        typed_call!(
                            FAMILY,
                            0x00db_cdd0,
                            crate::havok::link_ops::hkbinarypackfilewriter::pad_up(e, 4, stream)
                        );
                        count = e.mem.i32(info + 0x28);
                        b += 1;
                        if b as i32 >= count {
                            break;
                        }
                    }
                }
                if count != 0 {
                    e.call(ARCHIVE_WRITE_32, &args![archive, 0xffff_ffffu32]);
                    let infos = e.mem.u32(context + 0x40);
                    typed_call!(
                        FAMILY,
                        0x00d9_ec10,
                        crate::havok::sdk::support_97_swaps_three_words::swaps_three_words(
                            e,
                            Ptr::new(infos.wrapping_add(info_offset) + 0x24),
                            Ptr::new(info + 0x24)
                        )
                    );
                    let stream = e.mem.u32(context + 0x1c);
                    typed_call!(
                        FAMILY,
                        0x00db_cdd0,
                        crate::havok::link_ops::hkbinarypackfilewriter::pad_up(e, 0x10, stream)
                    );
                }
                let stream = e.mem.u32(context + 0x1c);
                let tell = e.vcall(stream, 0x20, &args![]).u32();
                let relative = tell.wrapping_sub(e.mem.u32(section + 0x14));
                e.mem.set_u32(section + 0x2c, relative);
                typed_call!(
                    FAMILY,
                    0x00d6_0590,
                    crate::havok::dispatch_ops::hkoarchive::hk_oarchive_destructor(
                        e,
                        Ptr::new(archive)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00e0_28e0,
                    crate::havok::service_ops::hkrelocationinfo::hk_relocation_info_destructor(
                        e,
                        Ptr::new(info)
                    )
                );
                s += 1;
                section_offset = section_offset.wrapping_add(0x30);
                info_offset = info_offset.wrapping_add(0x34);
                if s >= e.mem.i32(context + 8) {
                    break;
                }
            }
        }
    });
}

// Typed from 00dbd620
pub fn save(e: &mut Engine, this: Ptr, stream: u32, options: u32) -> u32 {
    e.with_stack(0x70, |e, frame| {
        let f = frame.addr();
        let sub = f + 0xc;
        let context = f + 0x1c;
        typed_call!(
            FAMILY,
            0x00db_d8a0,
            crate::havok::dispatch_ops::hkbinarypackfilewriter::save_context_save_context(
                e,
                Ptr::new(context),
                options
            )
        )
        .cast::<()>();
        e.mem.set_u16(sub + 6, 1);
        e.mem.set_u32(sub, SUB_STREAM_VTABLE);
        e.mem.set_u32(sub + 8, stream);
        let start = e.vcall(stream, 0x20, &args![]).u32();
        e.mem.set_u32(context + 0x1c, sub);
        e.mem.set_u32(sub + 0xc, start);
        typed_call!(
            FAMILY,
            0x00db_c7a0,
            crate::havok::link_ops::hkbinarypackfilewriter::fill_section_tags(e, this, context)
        );
        let section_count = e.mem.u32(context + 8);
        e.call(
            0x00db_c860,
            &args![options, context + 0x20, sub, section_count],
        );
        let after_header = e.vcall(sub, 0x20, &args![]).u32();
        let bytes = typed_call!(
            FAMILY,
            0x00db_d720,
            crate::havok::dispatch_ops::hkbinarypackfilewriter::section_array_bytes(e, context + 4)
        );
        e.vcall(sub, 0x1c, &args![bytes, 1u32]);
        typed_call!(
            FAMILY,
            0x00db_cea0,
            crate::havok::link_ops::hkbinarypackfilewriter::write_all_objects(e, this, context)
        );
        let end = e.vcall(sub, 0x20, &args![]).u32();
        typed_call!(
            FAMILY,
            0x00db_c960,
            crate::havok::link_ops::hkbinarypackfilewriter::do_deferred_writes(
                e,
                this,
                context,
                after_header
            )
        );
        e.vcall(sub, 0x1c, &args![end, 0u32]);
        e.vcall(sub, 0x14, &args![]);
        e.mem.set_u32(sub, BASE_VTABLE);
        typed_call!(
            FAMILY,
            0x00db_d910,
            crate::havok::dispatch_ops::hkbinarypackfilewriter::save_context_destructor(
                e,
                Ptr::new(context)
            )
        );
        0
    })
}

// Typed from 00dbd820
pub fn add_local(e: &mut Engine, this: Ptr, from: u32, to: u32) {
    let array = this.addr();
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 8u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size << 3);
    e.mem.set_u32(slot, from);
    e.mem.set_u32(slot + 4, to);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
