use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TEXT_NOT_A_STRUCT: u32 = 0x010e_b1ec;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn report_cannot_find_member(e: &mut Engine, name: u32) {
    report_error(
        e,
        |_| vec![TEXT_CANNOT_FIND_MEMBER, name],
        0xf032_edf1,
        0x92,
    );
}
fn report_error(e: &mut Engine, texts: impl FnOnce(&mut Engine) -> Vec<u32>, id: u32, line: u32) {
    e.with_stack(0x20c, |e, stream| {
        let buffer = stream.addr() + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e, stream, buffer, 0x200u32
            )
        );
        let mut current = stream.addr();
        for text in texts(e) {
            current = typed_call!(
                FAMILY,
                0x00cc_01c0,
                crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                    e,
                    Ptr::new(current),
                    Ptr::new(text)
                )
            )
            .addr();
        }
        let logger = e.mem.u32(LOGGER_GLOBAL);
        e.vcall(
            logger,
            0xc,
            &args![1u32, id, buffer, RESOURCE_FILE_NAME, line],
        );
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                stream.cast()
            )
        );
    });
}
const LOGGER_GLOBAL: u32 = 0x0126_8360;
const RESOURCE_FILE_NAME: u32 = 0x010e_b1c4;
const TEXT_CANNOT_FIND_MEMBER: u32 = 0x010e_b1ac;
fn free_storage(e: &mut Engine, allocator: u32, data: u32, capacity: u32, element_size: u32) {
    if (capacity as i32) >= 0 {
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(element_size)],
        );
    }
}
fn resolve_one_link(
    e: &mut Engine,
    this: Ptr,
    resolver: Ptr,
    element: u32,
    found_class_slot: u32,
) -> bool {
    let target = e.mem.u32(element + 4);
    let object = e
        .vcall(resolver.addr(), 0, &args![target, found_class_slot])
        .u32();
    if object == 0 {
        return false;
    }
    let accessor = element + 8;
    let member = typed_call!(
        FAMILY,
        0x00d8_7370,
        crate::havok::fields::hk_class_member_accessor_get_class_member(e, Ptr::new(accessor))
    );
    let member_class = typed_call!(
        FAMILY,
        0x00d8_6920,
        crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
    );
    let found_class = e.mem.u32(found_class_slot);
    if class_derives(e, member_class, found_class) == 0 && found_class != member_class {
        report_error(
            e,
            |e| {
                let member_class_name = typed_call!(
                    FAMILY,
                    0x00d4_6d40,
                    crate::havok::reflection::hk_class_get_name(e, Ptr::new(member_class))
                );
                let found_class_name = typed_call!(
                    FAMILY,
                    0x00d4_6d40,
                    crate::havok::reflection::hk_class_get_name(e, Ptr::new(found_class))
                );
                vec![
                    TEXT_CLASS_MISMATCH,
                    found_class_name,
                    TEXT_CLASS_MISMATCH_MIDDLE,
                    member_class_name,
                ]
            },
            0xf034_ed21,
            0xb2,
        );
        return false;
    }
    let own_object = e.vcall(this.addr(), 0x18, &args![]).u32();
    if object == own_object {
        return true;
    }
    let pointer = typed_call!(
        FAMILY,
        0x00d8_7210,
        crate::havok::member_access::as_pointer(e, Ptr::new(accessor), 0u32 as i32)
    );
    e.mem.set_u32(pointer, object);
    let name = e.mem.u32(member);
    e.vcall(this.addr(), 0x28, &args![name]);
    false
}
const TEXT_CLASS_MISMATCH: u32 = 0x010e_b20c;
const TEXT_CLASS_MISMATCH_MIDDLE: u32 = 0x010e_b234;
fn class_derives(e: &mut Engine, class: u32, other: u32) -> u8 {
    e.with_stack(4, |e, out| {
        let result = typed_call!(
            FAMILY,
            0x00d4_6d80,
            crate::havok::reflection::is_superclass_of(e, Ptr::new(class), out, Ptr::new(other))
        );
        e.mem.u8(result)
    })
}
fn resource_name_matches(e: &mut Engine, resource: u32, name: u32) -> bool {
    e.with_stack(0x90, |e, frame| {
        let record = frame.addr();
        let in_place = record + 0x10;
        e.mem.set_u32(record, in_place);
        e.mem.set_u32(record + 4, 0);
        e.mem.set_u32(record + 8, 0x8000_0080);
        let allocator = temporary_allocator(e);
        let capacity = (e.mem.u32(record + 8) & 0x3fff_ffff) as i32;
        if capacity < 1 {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if doubled > 1 { doubled } else { 1 };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(record),
                    wanted,
                    1u32 as i32
                )
            );
        }
        e.mem.set_u32(record + 4, 1);
        let data = e.mem.u32(record);
        e.mem.set_u8(data, 0);
        e.mem.set_u8(data, 0);
        let text = e.vcall(resource, 0x10, &args![record]).u32();
        let equal = typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                e,
                Ptr::new(name),
                Ptr::new(text)
            )
        ) == 0;
        let allocator = temporary_allocator(e);
        let capacity = e.mem.u32(record + 8);
        e.mem.set_u32(record + 4, 0);
        let data = e.mem.u32(record);
        free_storage(e, allocator, data, capacity, 1);
        equal
    })
}
fn temporary_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0xc)
}
// Typed from 00e2e0b0
pub fn hk_memory_resource_handle_get_external_links(e: &mut Engine, this: Ptr, out: Ptr) {
    let out = out.addr();
    e.mem.set_u32(out + 4, 0);
    let links = e.mem.u32(this.addr() + 0x14) as i32;
    let allocator = heap_allocator(e);
    let capacity = (e.mem.u32(out + 8) & 0x3fff_ffff) as i32;
    if capacity < links {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if links < doubled { doubled } else { links };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(out),
                wanted,
                0x10u32 as i32
            )
        );
    }
    e.with_stack(0x300, |e, frame| {
        let component = frame.addr();
        let temporary = frame.addr() + 0x2f8;
        let mut index: i32 = 0;
        if e.mem.u32(this.addr() + 0x14) as i32 <= 0 {
            return;
        }
        loop {
            let size = e.mem.u32(out + 4);
            let record = size.wrapping_mul(0x10).wrapping_add(e.mem.u32(out));
            e.mem.set_u32(out + 4, size.wrapping_add(1));
            let table = e.mem.u32(this.addr() + 0x10);
            let mut path = e
                .mem
                .u32(table.wrapping_add((index as u32).wrapping_mul(8)))
                & 0xffff_fffe;
            let mut object = e.mem.u32(this.addr() + 8);
            let mut class = typed_call!(
                FAMILY,
                0x00d4_77a0,
                crate::havok::sdk::hkrefvariant::hk_ref_variant_get_class(
                    e,
                    Ptr::new(this.addr() + 8)
                )
            );
            let mut failed = false;
            let mut dot = typed_call!(
                FAMILY,
                0x00cb_1140,
                crate::havok::query_ops::hkstring::hk_string_str_chr(
                    e,
                    Ptr::new(path),
                    0x2eu32 as i32
                )
            )
            .addr();
            while dot != 0 {
                let length = dot.wrapping_sub(path);
                typed_call!(
                    FAMILY,
                    0x00cb_1260,
                    crate::havok::callback_ops::hkstring::hk_string_mem_cpy(
                        e,
                        Ptr::new(component),
                        Ptr::new(path),
                        length
                    )
                );
                e.mem.set_u8(component.wrapping_add(length), 0);
                path = path.wrapping_add(length).wrapping_add(1);
                let member = typed_call!(
                    FAMILY,
                    0x00d4_6fe0,
                    crate::havok::reflection::hk_class_get_member_by_name(
                        e,
                        Ptr::new(class),
                        component
                    )
                );
                if member == 0 {
                    failed = true;
                    break;
                }
                if e.mem.u8(member + 0xc) != 0x19 {
                    report_error(e, |_| vec![TEXT_NOT_A_STRUCT, component], 0xf032_edfe, 0x80);
                    failed = true;
                    break;
                }
                class = typed_call!(
                    FAMILY,
                    0x00d8_6920,
                    crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
                );
                object = object.wrapping_add(u32::from(e.mem.u16(member + 0x12)));
                dot = typed_call!(
                    FAMILY,
                    0x00cb_1140,
                    crate::havok::query_ops::hkstring::hk_string_str_chr(
                        e,
                        Ptr::new(path),
                        0x2eu32 as i32
                    )
                )
                .addr();
            }
            if !failed {
                let member = typed_call!(
                    FAMILY,
                    0x00d4_6fe0,
                    crate::havok::reflection::hk_class_get_member_by_name(e, Ptr::new(class), path)
                );
                if member == 0 {
                    failed = true;
                } else {
                    e.mem.set_u32(record, path);
                    let accessor = typed_call!(
                        FAMILY,
                        0x00d8_7180,
                        crate::havok::member_access::construct(
                            e,
                            Ptr::new(temporary),
                            object,
                            Ptr::new(member)
                        )
                    )
                    .addr();
                    let data = e.mem.u32(accessor);
                    e.mem.set_u32(record + 8, data);
                    let accessor_member = e.mem.u32(accessor + 4);
                    e.mem.set_u32(record + 0xc, accessor_member);
                    let table = e.mem.u32(this.addr() + 0x10);
                    let target = e.mem.u32(
                        table
                            .wrapping_add((index as u32).wrapping_mul(8))
                            .wrapping_add(4),
                    ) & 0xffff_fffe;
                    e.mem.set_u32(record + 4, target);
                }
            }
            if failed {
                let size = e.mem.u32(out + 4);
                e.mem.set_u32(out + 4, size.wrapping_sub(1));
                report_cannot_find_member(e, path);
            }
            index += 1;
            if index >= e.mem.u32(this.addr() + 0x14) as i32 {
                break;
            }
        }
    });
}

// Typed from 00e2e4c0
pub fn hk_resource_handle_try_to_resolve_links(e: &mut Engine, this: Ptr, resolver: Ptr) {
    e.with_stack(0x10, |e, links| {
        let links = links.addr();
        e.mem.set_u32(links, 0);
        e.mem.set_u32(links + 4, 0);
        e.mem.set_u32(links + 8, 0x8000_0000);
        e.vcall(this.addr(), 0x2c, &args![links]);
        let mut index = (e.mem.u32(links + 4) as i32).wrapping_sub(1);
        if index >= 0 {
            let mut offset = (index as u32) << 4;
            loop {
                let element = e.mem.u32(links).wrapping_add(offset);
                let stop = e.with_stack(4, |e, class_slot| {
                    resolve_one_link(e, this, resolver, element, class_slot.addr())
                });
                if stop {
                    break;
                }
                index -= 1;
                offset = offset.wrapping_sub(0x10);
                if index < 0 {
                    break;
                }
            }
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(links + 8);
        e.mem.set_u32(links + 4, 0);
        let data = e.mem.u32(links);
        free_storage(e, allocator, data, capacity, 0x10);
    });
}

// Typed from 00e2edb0
pub fn hk_memory_resource_container_find_resource_by_name(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    class: u32,
    after: u32,
) -> u32 {
    let mut index: i32 = 0;
    while after != 0 && index < e.mem.u32(this.addr() + 0x14) as i32 {
        let slot = e
            .mem
            .u32(this.addr() + 0x10)
            .wrapping_add((index as u32).wrapping_mul(4));
        index += 1;
        if e.mem.u32(slot) == after {
            break;
        }
    }
    while index < e.mem.u32(this.addr() + 0x14) as i32 {
        let list = e.mem.u32(this.addr() + 0x10);
        let resource = e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
        let named = name == 0 || resource_name_matches(e, resource, name);
        if named {
            if class == 0 {
                return resource;
            }
            let resource_class = e.vcall(resource, 0x1c, &args![]).u32();
            if class == resource_class {
                return resource;
            }
            if class_derives(e, class, resource_class) != 0 {
                return resource;
            }
            if name != 0 {
                report_error(
                    e,
                    |e| {
                        let resource_class_name = typed_call!(
                            FAMILY,
                            0x00d4_6d40,
                            crate::havok::reflection::hk_class_get_name(
                                e,
                                Ptr::new(resource_class)
                            )
                        );
                        let class_name = typed_call!(
                            FAMILY,
                            0x00d4_6d40,
                            crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
                        );
                        vec![
                            TEXT_CLASS_MISMATCH,
                            class_name,
                            TEXT_CLASS_MISMATCH_MIDDLE,
                            resource_class_name,
                        ]
                    },
                    0xf034_ed22,
                    0x138,
                );
                return 0;
            }
        }
        index += 1;
    }
    0
}
