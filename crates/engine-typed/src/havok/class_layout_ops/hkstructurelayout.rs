use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn sized_by_array(e: &mut Engine, member: u32, element_size: i32) -> u32 {
    let count = typed_call!(
        FAMILY,
        0x00d8_6940,
        crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(
            e,
            Ptr::new(member)
        )
    );
    if count != 0 {
        let count = typed_call!(
            FAMILY,
            0x00d8_6940,
            crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(
                e,
                Ptr::new(member)
            )
        );
        return count.wrapping_mul(element_size) as u32;
    }
    element_size as u32
}
fn unknown_member_type(e: &mut Engine) -> u32 {
    let broke = e.with_stack(OSTREAM_FRAME, |e, stream| {
        let buffer = stream.addr() + OSTREAM_OBJECT_SIZE;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                stream,
                buffer,
                OSTREAM_BUFFER_SIZE
            )
        );
        typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                stream,
                Ptr::new(UNKNOWN_MEMBER_TYPE_MESSAGE)
            )
        );
        let handler: u32 = e.global(ERROR_HANDLER);
        let broke = e
            .vcall(
                handler,
                0xc,
                &args![
                    3u32,
                    UNKNOWN_MEMBER_TYPE_ID,
                    buffer,
                    SOURCE_FILE_NAME,
                    UNKNOWN_MEMBER_TYPE_LINE
                ],
            )
            .u32()
            != 0;
        if !broke {
            typed_call!(
                FAMILY,
                0x00cc_00e0,
                crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                    e,
                    Ptr::new(stream.addr())
                )
            );
        }
        broke
    });
    assert!(!broke, "INT3 at 00dc17eb (computeMemberSize)");
    0
}
const ERROR_HANDLER: u32 = 0x0126_8360;
const OSTREAM_BUFFER_SIZE: u32 = 0x200;
const OSTREAM_FRAME: u32 = 0x20c;
const OSTREAM_OBJECT_SIZE: u32 = 0xc;
const SOURCE_FILE_NAME: u32 = 0x010d_6b34;
const UNKNOWN_MEMBER_TYPE_ID: u32 = 0x50a1_8b58;
const UNKNOWN_MEMBER_TYPE_LINE: u32 = 0xc3;
const UNKNOWN_MEMBER_TYPE_MESSAGE: u32 = 0x010d_6b54;
fn type_byte(e: &Engine, member: u32) -> u32 {
    u32::from(e.mem.u8(member.wrapping_add(0xc)))
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const EMPTY_ARRAY_CAPACITY: u32 = 0x8000_0000;
fn allocators(e: &mut Engine) -> (u32, u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    (e.mem.u32(router + 0x10), e.mem.u32(router + 0xc))
}
fn round_up(value: i32, alignment: i32) -> i32 {
    let remainder = value % alignment;
    if remainder != 0 {
        value.wrapping_add(alignment.wrapping_sub(remainder))
    } else {
        value
    }
}
// Typed from 00dc1690
pub fn compute_member_size(e: &mut Engine, member: Ptr, rules: Ptr, kind: u32) -> u32 {
    visit_compute_member_size(e, member, rules, kind)
}

fn visit_compute_member_size(e: &mut Engine, member: Ptr, rules: Ptr, kind: u32) -> u32 {
    match kind {
        1..=0x12 | 0x18 | 0x1f | 0x20 => typed_call!(
            FAMILY,
            0x00d8_6980,
            crate::havok::service_ops::hkclassmember::hk_class_member_get_size_in_bytes(e, member)
        ) as u32,
        0x13 => {
            let sub_type = u32::from(e.mem.u8(member.addr() + 0xd));
            visit_compute_member_size(e, member, rules, sub_type)
        }
        0x14 | 0x15 | 0x1d | 0x1e | 0x21 => {
            let pointer_size = i32::from(e.mem.u8(rules.addr()));
            sized_by_array(e, member.addr(), pointer_size)
        }
        0x16 => 4 + 4 + u32::from(e.mem.u8(rules.addr())),
        0x17 => 0,
        0x19 => {
            let class = typed_call!(
                FAMILY,
                0x00d8_6910,
                crate::havok::fields::hk_class_member_get_struct_class(e, member)
            );
            let object_size = typed_call!(
                FAMILY,
                0x00d4_70d0,
                crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
            );
            sized_by_array(e, member.addr(), object_size)
        }
        0x1a => 4 + u32::from(e.mem.u8(rules.addr())),
        0x1b => u32::from(e.mem.u8(rules.addr())) * 2 + 4,
        0x1c => u32::from(e.mem.u8(rules.addr())) * 2,
        _ => unknown_member_type(e),
    }
}

// Typed from 00dc1850
pub fn get_layout_alignment(
    e: &mut Engine,
    member: Ptr,
    member_type: u32,
    pointer_size: i32,
) -> i32 {
    visit_get_layout_alignment(e, member, member_type, pointer_size)
}

fn visit_get_layout_alignment(
    e: &mut Engine,
    member: Ptr,
    member_type: u32,
    pointer_size: i32,
) -> i32 {
    let mut alignment = -1i32;
    if member_type <= 0x21 {
        match member_type {
            0..=0x12 | 0x18 | 0x1f | 0x20 => {
                alignment = typed_call!(
                    FAMILY,
                    0x00d8_6a90,
                    crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_alignment(
                        e, member
                    )
                );
            }
            0x13 => {
                let sub_type = u32::from(e.mem.u8(member.addr() + 0xd));
                alignment = visit_get_layout_alignment(e, member, sub_type, pointer_size);
            }
            0x14 | 0x15 | 0x16 | 0x1a..=0x1e | 0x21 => alignment = pointer_size,
            0x19 => {
                let class = typed_call!(
                    FAMILY,
                    0x00d8_6910,
                    crate::havok::fields::hk_class_member_get_struct_class(e, member)
                );
                let mut largest = 1i32;
                let mut index = 0i32;
                let mut count = typed_call!(
                    FAMILY,
                    0x00d4_6f00,
                    crate::havok::reflection::hk_class_get_num_members(e, Ptr::new(class))
                );
                if count > 0 {
                    loop {
                        let inner = typed_call!(
                            FAMILY,
                            0x00d4_6f20,
                            crate::havok::reflection::hk_class_get_member(
                                e,
                                Ptr::new(class),
                                index
                            )
                        );
                        let inner_type = type_byte(e, inner);
                        let found = visit_get_layout_alignment(
                            e,
                            Ptr::new(inner),
                            inner_type,
                            pointer_size,
                        );
                        if found > largest {
                            largest = found;
                        }
                        index += 1;
                        count = typed_call!(
                            FAMILY,
                            0x00d4_6f00,
                            crate::havok::reflection::hk_class_get_num_members(e, Ptr::new(class))
                        );
                        if index >= count {
                            break;
                        }
                    }
                }
                alignment = largest;
            }
            // `0x17` and anything else in range: no alignment (the -1 stays).
            _ => {}
        }
    }
    let flags = u32::from(e.mem.u16(member.addr() + 0x10)) & 0x180;
    if flags != 0 {
        let minimum = u32::from(flags == 0x100) as i32 * 8 + 8;
        if minimum > alignment {
            alignment = minimum;
        }
    }
    alignment
}

// Typed from 00dc1960
pub fn retarget_class_inplace(e: &mut Engine, class: Ptr, rules: Ptr, map: Ptr, recurse: u32) {
    visit_retarget_class_inplace(e, class, rules, map, recurse)
}

fn visit_retarget_class_inplace(e: &mut Engine, class: Ptr, rules: Ptr, map: Ptr, recurse: u32) {
    let (heap_allocator, _) = allocators(e);
    typed_call!(
        FAMILY,
        0x00cb_1870,
        crate::havok::map_storage_ops::hkmap::hk_map_base_u32_insert(
            e,
            map.cast(),
            Ptr::new(heap_allocator),
            class.addr(),
            0u32
        )
    );
    if recurse != 0 {
        let count = typed_call!(
            FAMILY,
            0x00d4_6f00,
            crate::havok::reflection::hk_class_get_num_members(e, class)
        );
        for index in 0..count {
            let member = typed_call!(
                FAMILY,
                0x00d4_6f60,
                crate::havok::reflection::hk_class_get_member_ov2(e, class, index)
            );
            if e.mem.u32(member + 4) != 0 {
                let struct_class = typed_call!(
                    FAMILY,
                    0x00d8_6910,
                    crate::havok::fields::hk_class_member_get_struct_class(e, Ptr::new(member))
                );
                let slot = typed_call!(
                    FAMILY,
                    0x00cb_18f0,
                    crate::havok::group_ops::hkmap::hk_map_base_u32_find_key(
                        e,
                        map.cast(),
                        struct_class
                    )
                ) as i32;
                if slot > e.mem.i32(map.addr() + 8) {
                    let struct_class = typed_call!(
                        FAMILY,
                        0x00d8_6910,
                        crate::havok::fields::hk_class_member_get_struct_class(e, Ptr::new(member))
                    );
                    visit_retarget_class_inplace(e, Ptr::new(struct_class), rules, map, recurse);
                }
            }
        }
    }
    e.with_stack(0xc, |e, chain| {
        let chain_address = chain.addr();
        e.mem.set_u32(chain_address, 0);
        e.mem.set_u32(chain_address + 4, 0);
        e.mem.set_u32(chain_address + 8, EMPTY_ARRAY_CAPACITY);
        // The class and its parents, base class first.
        let mut current = class.addr();
        while current != 0 {
            let (_, temp_allocator) = allocators(e);
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), current);
                typed_call!(FAMILY,0x00d1_0710, crate::havok::patching_ops::hkpcontinuoussimulation::d10710_inserts_with_the_array_function_and_a_final_1(e, chain.addr(), temp_allocator, 0u32, slot.addr()));
            });
            current = typed_call!(FAMILY,0x00d4_6d50, crate::havok::fields::hk_class_get_parent(e, Ptr::new(current)));
        }
        let pointer_size = i32::from(e.mem.u8(rules.addr()));
        let mut offset = 0i32;
        let mut largest = 1i32;
        let mut class_index = 0i32;
        if e.mem.i32(chain_address + 4) > 0 {
            loop {
                let data = e.mem.u32(chain_address);
                let current = e.mem.u32(data + 4 * class_index as u32);
                let mut slot = 0i32;
                let mut slots = typed_call!(FAMILY,0x00d4_6e20, crate::havok::fields::hkclass_read_count_12(e, Ptr::new(current)));
                if slots > 0 {
                    loop {
                        offset = round_up(offset, pointer_size).wrapping_add(pointer_size);
                        if pointer_size > largest {
                            largest = pointer_size;
                        }
                        slot += 1;
                        slots = typed_call!(FAMILY,0x00d4_6e20, crate::havok::fields::hkclass_read_count_12(e, Ptr::new(current)));
                        if slot >= slots {
                            break;
                        }
                    }
                }
                let mut member_index = 0i32;
                let mut declared = typed_call!(FAMILY,0x00d4_6f70, crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(current)));
                if declared > 0 {
                    loop {
                        let member = typed_call!(FAMILY,0x00d4_6f80, crate::havok::reflection::hk_class_get_declared_member(e, Ptr::new(current), member_index));
                        if offset == 0 && class_index != 0 && e.mem.u8(rules.addr() + 3) == 0 {
                            offset = 1;
                        }
                        let kind = type_byte(e, member);
                        let alignment =
                            typed_call!(FAMILY,0x00dc_1850, crate::havok::class_layout_ops::hkstructurelayout::get_layout_alignment(e, Ptr::new(member), kind, pointer_size));
                        if alignment > largest {
                            largest = alignment;
                        }
                        offset = round_up(offset, alignment);
                        if u32::from(e.mem.u16(member + 0x12)) != offset as u32 {
                            e.mem.set_u16(member + 0x12, u16::from_le_bytes([offset.to_le_bytes()[0],offset.to_le_bytes()[1]]));
                        }
                        let size = typed_call!(FAMILY,0x00dc_1690, crate::havok::class_layout_ops::hkstructurelayout::compute_member_size(e, Ptr::new(member), rules, kind));
                        offset = offset.wrapping_add(size as i32);
                        member_index += 1;
                        declared = typed_call!(FAMILY,0x00d4_6f70, crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(current)));
                        if member_index >= declared {
                            break;
                        }
                    }
                }
                let rounded = round_up(offset, largest);
                let object_size = if rounded == 0 { 1 } else { rounded };
                if typed_call!(FAMILY,0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, Ptr::new(current))) != object_size {
                    typed_call!(FAMILY,0x00d4_70e0, crate::havok::reflection::set_object_size(e, Ptr::new(current), object_size));
                }
                if e.mem.u8(rules.addr() + 2) == 0 {
                    offset = rounded;
                }
                class_index += 1;
                if class_index >= e.mem.i32(chain_address + 4) {
                    break;
                }
            }
        }
        let (_, temp_allocator) = allocators(e);
        let capacity_word = e.mem.u32(chain_address + 8);
        e.mem.set_u32(chain_address + 4, 0);
        if (capacity_word as i32) >= 0 {
            let data = e.mem.u32(chain_address);
            e.vcall(
                temp_allocator,
                0x10,
                &args![data, (capacity_word & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
    });
}
