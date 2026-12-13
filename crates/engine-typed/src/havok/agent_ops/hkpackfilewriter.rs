use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NAME_HK_CLASS: u32 = 0x010d_66fc;
const NAME_HK_CLASS_ENUM: u32 = 0x010d_6640;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
const TEXT_CONFLICTING: u32 = 0x010d_666c;
const TEXT_PERHAPS: u32 = 0x010d_6698;
fn merge_into_earlier(e: &mut Engine, base: u32, object: u32, existing: u32) {
    let index = typed_call!(
        FAMILY,
        0x00cb_1930,
        crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(
            e,
            Ptr::new(base + 0x14),
            existing,
            0xffff_ffffu32
        )
    );
    map_insert(e, base + 0x14, object, index);
    map_insert(e, base + 0x58, object, existing);
}
fn report_message(
    e: &mut Engine,
    level: u32,
    id: u32,
    line: u32,
    int3_on_result: Option<&str>,
    parts: impl FnOnce(&mut Engine) -> Vec<u32>,
) {
    e.with_stack(MESSAGE_BUFFER_SIZE, |e, buffer| {
        e.with_stack(0x20, |e, builder| {
            let text = buffer.addr();
            let builder = builder.addr();
            typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(builder), text, MESSAGE_BUFFER_SIZE));
            let mut current = builder;
            for part in parts(e) {
                current = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(current), Ptr::new(part))).addr();
            }
            let reporter = e.mem.u32(ERROR_REPORTER_GLOBAL);
            let result = e
                .vcall(
                    reporter,
                    0xc,
                    &args![level, id, text, SOURCE_FILE_NAME, line],
                )
                .u32();
            if let Some(site) = int3_on_result {
                if result != 0 {
                    panic!("INT3 at {site}");
                }
            }
            typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(builder)));
        });
    });
}
const ERROR_REPORTER_GLOBAL: u32 = 0x0126_8360;
const MESSAGE_BUFFER_SIZE: u32 = 0x200;
const SOURCE_FILE_NAME: u32 = 0x010d_664c;
fn map_insert(e: &mut Engine, map: u32, key: u32, value: u32) {
    let allocator = router_allocator(e);
    e.call(MAP_INSERT, &args![map, allocator, key, value]);
}
const MAP_INSERT: u32 = 0x00cb_1870;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn array_push(e: &mut Engine, array: u32, element: u32, write_slot: impl FnOnce(&mut Engine, u32)) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(element));
    write_slot(e, slot);
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const CLASS_OBJECT_C: u32 = 0x0126_cae8;
const MULTI_MAP_INSERT: u32 = 0x00dc_9ec0;
const TEXT_NOT_SERIALIZED: u32 = 0x010d_6760;
const TEXT_NO_WARNINGS: u32 = 0x010d_67e0;
const TEXT_POINTERS_NULL: u32 = 0x010d_67a8;
const TEXT_UNREGISTERED: u32 = 0x010d_6734;
const TYPES_TAG_POINTER: u32 = 0x011b_7aec;
fn key_absent(e: &mut Engine, map: u32, key: u32) -> bool {
    let index = typed_call!(
        FAMILY,
        0x00cb_18f0,
        crate::havok::group_ops::hkmap::hk_map_base_u32_find_key(e, Ptr::new(map), key)
    ) as i32;
    index > e.mem.i32(map + 8)
}
// Typed from 00dbdb70
pub fn hkp_packfile_writer_not_duplicate_meta_data(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    class: u32,
) -> u32 {
    let base = this.addr();
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
    );
    if typed_call!(
        FAMILY,
        0x00cb_0fa0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
            e,
            Ptr::new(name),
            Ptr::new(NAME_HK_CLASS)
        )
    ) as u32
        == 0
    {
        let name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(object))
        );
        let existing = typed_call!(
            FAMILY,
            0x00d8_7800,
            crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
                e,
                Ptr::new(base + 0x38),
                Ptr::new(name),
                0u32
            )
        );
        if existing == 0 {
            let name = typed_call!(
                FAMILY,
                0x00d4_6d40,
                crate::havok::reflection::hk_class_get_name(e, Ptr::new(object))
            );
            e.call(STRING_MAP_INSERT, &args![base + 0x38, name, object]);
            return 1;
        }
        let earlier = typed_call!(
            FAMILY,
            0x00d4_7690,
            crate::havok::reflection::hk_class_get_signature(e, Ptr::new(existing), 0u32)
        );
        let current = typed_call!(
            FAMILY,
            0x00d4_7690,
            crate::havok::reflection::hk_class_get_signature(e, Ptr::new(object), 0u32)
        );
        if current != earlier {
            report_message(
                e,
                3,
                0x2518_721c,
                0xb2,
                Some("00dbdc40 (hkPackfileWriter::notDuplicateMetaData)"),
                |e| {
                    let name = typed_call!(
                        FAMILY,
                        0x00d4_6d40,
                        crate::havok::reflection::hk_class_get_name(e, Ptr::new(object))
                    );
                    vec![TEXT_CONFLICTING, name, TEXT_PERHAPS]
                },
            );
        }
        merge_into_earlier(e, base, object, existing);
        return 0;
    }
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
    );
    if typed_call!(
        FAMILY,
        0x00cb_0fa0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
            e,
            Ptr::new(name),
            Ptr::new(NAME_HK_CLASS_ENUM)
        )
    ) as u32
        != 0
    {
        return 1;
    }
    let enum_name = e.mem.u32(object);
    let existing = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(base + 0x48),
            Ptr::new(enum_name),
            0u32
        )
    );
    if existing == 0 {
        let enum_name = e.mem.u32(object);
        e.call(STRING_MAP_INSERT, &args![base + 0x48, enum_name, object]);
        return 1;
    }
    merge_into_earlier(e, base, object, existing);
    0
}

// Typed from 00dbdd40
pub fn hkp_packfile_writer_section_tag_to_index(e: &mut Engine, this: Ptr, tag: u32) -> u32 {
    let base = this.addr();
    let found = e.with_stack(4, |e, out| {
        let status = typed_call!(
            FAMILY,
            0x00d8_7650,
            crate::havok::link_ops::hkstringmap::get_with_default_and_the_pointer_lookup(
                e,
                Ptr::new(base + 0x70),
                Ptr::new(tag),
                out
            )
        );
        (status, e.mem.u32(out.addr()))
    });
    if found.0 == 0 {
        return found.1;
    }
    let copy = typed_call!(
        FAMILY,
        0x00cb_1410,
        crate::havok::dispatch_ops::hkstring::hk_string_str_dup(e, tag)
    );
    let index = e.mem.u32(base + 0x68);
    e.call(STRING_MAP_INSERT, &args![base + 0x70, copy, index]);
    array_push(e, base + 0x64, 4, |e, slot| e.mem.set_u32(slot, copy));
    index
}

// Typed from 00dbde40
pub fn hkp_packfile_writer_add_pending_write(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    type_object: u32,
    owner: u32,
    class: u32,
    tag: u32,
) {
    let base = this.addr();
    let section = typed_call!(
        FAMILY,
        0x00db_ddc0,
        crate::havok::link_ops::hkpackfilewriter::hkp_packfile_writer_find_section_for(
            e, this, owner, class, tag
        )
    );
    array_push(e, base + 8, 0x18, |e, slot| {
        if slot != 0 {
            e.mem.set_u32(slot, object);
            e.mem.set_u32(slot + 4, type_object);
            e.mem.set_u32(slot + 8, owner);
            e.mem.set_u32(slot + 0xc, class);
            e.mem.set_u32(slot + 0x10, section);
            e.mem.set_u32(slot + 0x14, 0xffff_ffff);
        }
    });
    let is_class_object = u32::from(type_object == CLASS_OBJECT_C);
    let total = e.mem.u32(base + 0x98).wrapping_add(is_class_object);
    e.mem.set_u32(base + 0x98, total);
    let others = e.mem.u32(base + 0x94).wrapping_add(1 - is_class_object);
    e.mem.set_u32(base + 0x94, others);
}

// Typed from 00dbe150
pub fn hkp_packfile_writer_add_object(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    class: u32,
    registry: u32,
    rewriter: u32,
    tag: u32,
) {
    visit_hkp_packfile_writer_add_object(e, this, object, class, registry, rewriter, tag)
}

fn visit_hkp_packfile_writer_add_object(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    class: u32,
    registry: u32,
    rewriter: u32,
    tag: u32,
) {
    let base = this.addr();
    let objects = base + 0x14;
    if !key_absent(e, objects, object) {
        return;
    }
    let exact = typed_call!(
        FAMILY,
        0x00db_d9f0,
        crate::havok::dispatch_ops::hkpackfilewriter::get_exact_class(e, class, registry, object)
    );
    if exact == 0 {
        report_message(e, 1, 0xabba_abba, 0x121, None, |e| {
            let class_name = typed_call!(
                FAMILY,
                0x00d4_6d40,
                crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
            );
            vec![
                TEXT_UNREGISTERED,
                class_name,
                TEXT_NOT_SERIALIZED,
                TEXT_POINTERS_NULL,
                TEXT_NO_WARNINGS,
            ]
        });
        map_insert(e, objects, object, 0xffff_ffff);
        array_push(e, base + 0x80, 8, |e, slot| {
            e.mem.set_u32(slot, object);
            e.mem.set_u32(slot + 4, class);
        });
        return;
    }
    e.with_stack(12, |e, cells| {
        let object_cell = cells.addr();
        let class_cell = object_cell + 4;
        let index_cell = object_cell + 8;
        e.mem.set_u32(object_cell, object);
        e.mem.set_u32(class_cell, exact);
        if rewriter != 0 {
            e.vcall(rewriter, 0xc, &args![object_cell, class_cell]);
        }
        let written = e.mem.u32(object_cell);
        if written == 0 {
            map_insert(e, objects, object, 0xffff_ffff);
            return;
        }
        let written_class = e.mem.u32(class_cell);
        if typed_call!(FAMILY,0x00db_db70, crate::havok::agent_ops::hkpackfilewriter::hkp_packfile_writer_not_duplicate_meta_data(e, this, written, written_class)) == 0 {
            return;
        }
        if object != written && !key_absent(e, objects, written) {
            return;
        }
        let write_index = e.mem.u32(base + 0xc);
        map_insert(e, objects, object, write_index);
        let written = e.mem.u32(object_cell);
        if written != object {
            let write_index = e.mem.u32(base + 0xc);
            map_insert(e, objects, written, write_index);
            let written = e.mem.u32(object_cell);
            map_insert(e, base + 0x58, written, object);
        }
        let written = e.mem.u32(object_cell);
        let written_class = e.mem.u32(class_cell);
        typed_call!(FAMILY,0x00db_de40, crate::havok::agent_ops::hkpackfilewriter::hkp_packfile_writer_add_pending_write(e, this, written, written_class, object, class, tag));
        e.with_stack(0x40, |e, info| {
            let info = info.addr();
            typed_call!(FAMILY,0x00db_d870, crate::havok::sdk::hkbinarypackfilewriter::relocation_info_construct(e, Ptr::new(info)));
            let written = e.mem.u32(object_cell);
            let written_class = e.mem.u32(class_cell);
            typed_call!(FAMILY,0x00db_db10, crate::havok::dispatch_ops::hkpackfilewriter::chase_pointers(e, written, written_class, info));
            if e.mem.i32(info + 0x10) > 0 {
                let mut position = 0i32;
                let mut offset = 0u32;
                loop {
                    let entries = e.mem.u32(info + 0xc);
                    let entry = entries.wrapping_add(offset);
                    let target_class = e.mem.u32(entry + 8);
                    let target = e.mem.u32(entry + 4);
                    if target_class != 0 && target != 0 {
                        if e.mem.u32(entry + 0xc) != 0 {
                            let sections = base + 0x9c;
                            if key_absent(e, sections, target) {
                                let default =
                                    typed_call!(FAMILY,0x00db_dd40, crate::havok::agent_ops::hkpackfilewriter::hkp_packfile_writer_section_tag_to_index(e, this, tag));
                                let written = e.mem.u32(object_cell);
                                let section = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(sections), written, default));
                                map_insert(e, sections, target, section);
                            }
                        }
                        visit_hkp_packfile_writer_add_object(
                            e,
                            this,
                            target,
                            target_class,
                            registry,
                            rewriter,
                            tag,
                        );
                        let written = e.mem.u32(object_cell);
                        if written != target {
                            let write_index = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(objects), target, 0xffff_ffffu32));
                            e.mem.set_u32(index_cell, write_index);
                            if write_index != 0xffff_ffff {
                                e.call(MULTI_MAP_INSERT, &args![base + 0xb8, written, index_cell]);
                            }
                        }
                    }
                    position += 1;
                    offset = offset.wrapping_add(0x10);
                    if position >= e.mem.i32(info + 0x10) {
                        break;
                    }
                }
            }
            let types_tag = e.mem.u32(TYPES_TAG_POINTER);
            let written_class = e.mem.u32(class_cell);
            visit_hkp_packfile_writer_add_object(
                e,
                this,
                written_class,
                CLASS_OBJECT_C,
                registry,
                rewriter,
                types_tag,
            );
            typed_call!(FAMILY,0x00e0_28e0, crate::havok::service_ops::hkrelocationinfo::hk_relocation_info_destructor(e, Ptr::new(info)));
        });
    });
}
