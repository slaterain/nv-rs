use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn push_word(e: &mut Engine, array: u32, value: u32) {
    let allocator = router_allocator(e);
    let size = e.mem.u32(array + 4);
    if size == e.mem.u32(array + 8) & CAPACITY_MASK {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn router_allocator(e: &mut Engine) -> u32 {
    router_allocator_at(e, 0x10)
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn router_allocator_at(e: &mut Engine, offset: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + offset)
}
fn reserve_at_least(e: &mut Engine, array: u32, wanted: i32, element: u32) {
    let allocator = router_allocator(e);
    grow_to(e, allocator, array, wanted, element);
}
fn grow_to(e: &mut Engine, allocator: u32, array: u32, wanted: i32, element: u32) {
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
const EMPTY_STRING: u32 = 0x0101_1584;
const NOT_OWNED: u32 = 0x8000_0000;
fn release_array(e: &mut Engine, array: u32) {
    release_scratch_array(e, 0x10, array, 4);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
fn release_scratch_array(e: &mut Engine, allocator_offset: u32, array: u32, element: u32) {
    let allocator = router_allocator_at(e, allocator_offset);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & NOT_OWNED == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn begin_member_arrays(e: &mut Engine, this: u32, class: u32, total: u32, bits: u32, members: u32) {
    e.mem.set_u32(bits, 0);
    e.mem.set_u32(bits + 4, 0);
    e.mem.set_u32(bits + 8, NOT_OWNED);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let block = e.mem.u32(router);
    e.mem.set_u32(router, block.wrapping_add(0x80));
    e.mem.set_u32(bits, block);
    e.mem.set_u32(bits + 0xc, block);
    e.mem.set_u32(bits + 8, 0x8000_0080);
    typed_call!(
        FAMILY,
        0x00dc_5e10,
        crate::havok::link_ops::hkbinarytagfilereader::read_bitfield(e, this, total as i32, bits)
    );
    e.mem.set_u32(members, 0);
    e.mem.set_u32(members + 4, 0);
    e.mem.set_u32(members + 8, NOT_OWNED);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let block = e.mem.u32(router);
    let rounded = total.wrapping_mul(20).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, rounded.wrapping_add(block));
    let used = e.mem.u32(members + 4);
    e.mem.set_u32(members + 8, total | NOT_OWNED);
    let remaining = (total as i32).wrapping_sub(used as i32);
    e.mem.set_u32(members, block);
    e.mem.set_u32(members + 0xc, block);
    let mut record = block.wrapping_add(used.wrapping_mul(20));
    for _ in 0..remaining {
        if record != 0 {
            for word in 0..5u32 {
                e.mem.set_u32(record + word * 4, 0);
            }
        }
        record = record.wrapping_add(20);
    }
    e.mem.set_u32(members + 4, total);
    typed_call!(
        FAMILY,
        0x00db_aed0,
        crate::havok::hkdataobject_d::class_get_all_member_info(
            e,
            Ptr::new(class),
            Ptr::new(members)
        )
    );
}
fn end_member_array(e: &mut Engine, array: u32, element: u32) {
    let saved = e.mem.u32(array + 0xc);
    if saved == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, saved);
    release_scratch_array(e, 0x10, array, element);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
fn report_error(
    e: &mut Engine,
    builder: u32,
    buffer: u32,
    text: u32,
    level: u32,
    id: u32,
    line: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(builder),
            buffer,
            0x200u32
        )
    );
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(builder),
            Ptr::new(text)
        )
    );
    let sink = e.mem.u32(ERROR_SINK);
    e.vcall(sink, 0xc, &args![level, id, buffer, SOURCE_FILE, line])
        .u32()
}
const ERROR_SINK: u32 = 0x0126_8360;
const SOURCE_FILE: u32 = 0x010d_6cf8;
// Typed from 00dc5d50
pub fn tagfile_load(e: &mut Engine, _unused_0: u32, out: u32, stream: u32, builder: u32) -> u32 {
    e.with_stack(0x3c, |e, reader| {
        let reader = reader.addr();
        typed_call!(
            FAMILY,
            0x00dc_5f30,
            crate::havok::link_ops::hkbinarytagfilereader::reader_construct(
                e, reader, stream, builder
            )
        );
        e.call(0x00dc_6e50, &args![reader, out]).u32();
        typed_call!(
            FAMILY,
            0x00dc_6020,
            crate::havok::link_ops::hkbinarytagfilereader::reader_destruct(e, reader)
        );
    });
    out
}

// Typed from 00dc5d90
pub fn read_string(e: &mut Engine, this: u32) -> u32 {
    let length = e.call(0x00dc_5bd0, &args![this]).u32() as i32;
    if length > 0 {
        let allocator = router_allocator(e);
        let size = (length as u32).wrapping_add(1);
        let text = typed_call!(
            FAMILY,
            0x00c8_5690,
            crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(
                e, allocator, size
            )
        );
        typed_call!(
            FAMILY,
            0x00dd_90d0,
            crate::havok::record_ops::hkiarchive::hk_i_archive_read_raw(
                e,
                Ptr::new(this),
                text,
                length as u32
            )
        );
        e.mem.set_u8(text.wrapping_add(length as u32), 0);
        push_word(e, this + 0x24, text);
        text
    } else {
        let table = e.mem.u32(this + 0x24);
        e.mem
            .u32(table.wrapping_sub((length as u32).wrapping_mul(4)))
    }
}

// Typed from 00dc5e10
pub fn read_bitfield(e: &mut Engine, this: u32, bit_count: i32, array: u32) {
    let padded = bit_count.wrapping_add(7) & !7;
    let byte_count = padded.wrapping_add((padded >> 31) & 7) >> 3;
    reserve_at_least(e, array, padded, 1);
    e.mem.set_u32(array + 4, padded as u32);
    e.with_stack(0x44, |e, frame| {
        let buffer = frame.addr() + 4;
        typed_call!(
            FAMILY,
            0x00dd_8fe0,
            crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(
                e,
                Ptr::new(this),
                buffer,
                1u32,
                byte_count
            )
        );
        for index in 0..byte_count {
            let index = index as u32;
            let byte = e.mem.u8(buffer + index);
            let data = e.mem.u32(array);
            for bit in 0..8u32 {
                e.mem
                    .set_u8(data.wrapping_add(index * 8 + bit), (byte >> bit) & 1);
            }
        }
    });
    reserve_at_least(e, array, bit_count, 1);
    e.mem.set_u32(array + 4, bit_count as u32);
}

// Typed from 00dc5f30
pub fn reader_construct(e: &mut Engine, this: u32, stream: u32, builder: u32) -> u32 {
    typed_call!(FAMILY,0x00dd_9130, crate::havok::sdk::support_99_the_archive_over_a_reader_references_it::the_archive_over_a_reader_references_it(e, this, stream, this & 0xffff_ff00));
    e.mem.set_u32(this + 0x10, builder);
    e.mem.set_u32(this + 0x14, 0);
    for array in [0x18u32, 0x24, 0x30] {
        e.mem.set_u32(this + array, 0);
        e.mem.set_u32(this + array + 4, 0);
        e.mem.set_u32(this + array + 8, NOT_OWNED);
    }
    push_word(e, this + 0x18, 0);
    push_word(e, this + 0x24, EMPTY_STRING);
    push_word(e, this + 0x24, 0);
    this
}

// Typed from 00dc6020
pub fn reader_destruct(e: &mut Engine, this: u32) {
    let object = e.mem.u32(this + 0x14);
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
    if e.mem.u32(this + 0x28) as i32 > 2 {
        let mut index = 2u32;
        loop {
            let table = e.mem.u32(this + 0x24);
            let text = e.mem.u32(table.wrapping_add(index * 4));
            let allocator = router_allocator(e);
            typed_call!(
                FAMILY,
                0x00c8_56c0,
                crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(
                    e, allocator, text
                )
            );
            index += 1;
            if index as i32 >= e.mem.u32(this + 0x28) as i32 {
                break;
            }
        }
    }
    release_array(e, this + 0x30);
    release_array(e, this + 0x24);
    release_array(e, this + 0x18);
    typed_call!(FAMILY,0x00dd_91f0, crate::havok::dispatch_ops::support_99_the_archive_destructor_releases_its_reader::the_archive_destructor_releases_its_reader(e, this));
}

// Typed from 00dc6100
pub fn read_array_items(e: &mut Engine, this: u32, array: u32, count: i32) {
    visit_read_array_items(e, this, array, count)
}

fn visit_read_array_items(e: &mut Engine, this: u32, array: u32, count: i32) {
    let kind = typed_call!(
        FAMILY,
        0x00db_ac10,
        crate::havok::hkdataobject_c::hk_data_array_get_type(e, Ptr::new(array))
    );
    let case = kind.wrapping_sub(1);
    if case > 9 {
        return;
    }
    e.with_stack(0xac, |e, frame| {
        let f = frame.addr();
        match case {
            0 => {
                e.mem.set_u32(f, 0);
                e.mem.set_u32(f + 4, 0);
                e.mem.set_u32(f + 8, NOT_OWNED);
                let temporary = router_allocator_at(e, 0xc);
                let (data, size, capacity) = if count == 0 {
                    (0, count as u32, NOT_OWNED)
                } else {
                    e.mem.set_u32(f + 0x10, count as u32);
                    let data = e.vcall(temporary, 0xc, &args![f + 0x10]).u32();
                    let granted = e.mem.u32(f + 0x10);
                    (
                        data,
                        granted,
                        if granted == 0 { NOT_OWNED } else { granted },
                    )
                };
                e.mem.set_u32(f, data);
                e.mem.set_u32(f + 4, size);
                e.mem.set_u32(f + 8, capacity);
                let allocator = router_allocator_at(e, 0xc);
                grow_to(e, allocator, f, count, 1);
                let data = e.mem.u32(f);
                typed_call!(
                    FAMILY,
                    0x00dd_8fe0,
                    crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(
                        e,
                        Ptr::new(this),
                        data,
                        1u32,
                        count
                    )
                );
                let data = e.mem.u32(f);
                typed_call!(
                    FAMILY,
                    0x00db_ae10,
                    crate::havok::hkdataobject_d::forward_80(
                        e,
                        Ptr::new(array),
                        data,
                        count as u32
                    )
                );
                release_scratch_array(e, 0xc, f, 1);
            }
            1 => {
                for index in 0..count {
                    let value = e.call(0x00dc_5bd0, &args![this]).u32();
                    let element = typed_call!(
                        FAMILY,
                        0x00db_ab90,
                        crate::havok::hkdataobject_c::hk_data_array_operator(
                            e,
                            Ptr::new(array),
                            Ptr::new(f + 0x3c),
                            index as u32
                        )
                    )
                    .addr();
                    typed_call!(
                        FAMILY,
                        0x00db_ada0,
                        crate::havok::hkdataobject_d::data_array_value_operator_ov3(
                            e,
                            Ptr::new(element),
                            value
                        )
                    );
                }
            }
            2 => {
                e.mem.set_u32(f, 0);
                e.mem.set_u32(f + 4, 0);
                e.mem.set_u32(f + 8, NOT_OWNED);
                let temporary = router_allocator_at(e, 0xc);
                let (data, size, capacity) = if count == 0 {
                    (0, count as u32, NOT_OWNED)
                } else {
                    e.mem.set_u32(f + 0x10, (count as u32).wrapping_mul(4));
                    let data = e.vcall(temporary, 0xc, &args![f + 0x10]).u32();
                    let granted = e.mem.u32(f + 0x10) as i32;
                    let elements = granted.wrapping_add((granted >> 31) & 3) >> 2;
                    (
                        data,
                        elements as u32,
                        if elements == 0 {
                            NOT_OWNED
                        } else {
                            elements as u32
                        },
                    )
                };
                e.mem.set_u32(f, data);
                e.mem.set_u32(f + 4, size);
                e.mem.set_u32(f + 8, capacity);
                let allocator = router_allocator_at(e, 0xc);
                grow_to(e, allocator, f, count, 4);
                e.mem.set_u32(f + 4, count as u32);
                let data = e.mem.u32(f);
                typed_call!(
                    FAMILY,
                    0x00dd_8fe0,
                    crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(
                        e,
                        Ptr::new(this),
                        data,
                        4u32,
                        count
                    )
                );
                let data = e.mem.u32(f);
                let size = e.mem.u32(f + 4);
                typed_call!(
                    FAMILY,
                    0x00db_ae80,
                    crate::havok::hkdataobject_d::forward_64(e, Ptr::new(array), data, size)
                );
                release_scratch_array(e, 0xc, f, 4);
            }
            3 => {
                let width = e.call(0x00dc_5bd0, &args![this]).u32();
                e.mem.set_u32(f + 0x14, width);
                for word in 0..4u32 {
                    e.mem.set_u32(f + 0x1c + word * 4, 0);
                }
                for index in 0..count {
                    typed_call!(
                        FAMILY,
                        0x00dd_8fe0,
                        crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(
                            e,
                            Ptr::new(this),
                            f + 0x1c,
                            4u32,
                            width as i32
                        )
                    );
                    let element = typed_call!(
                        FAMILY,
                        0x00db_ab90,
                        crate::havok::hkdataobject_c::hk_data_array_operator(
                            e,
                            Ptr::new(array),
                            Ptr::new(f + 0x4c),
                            index as u32
                        )
                    )
                    .addr();
                    typed_call!(
                        FAMILY,
                        0x00db_ad60,
                        crate::havok::hkdataobject_d::data_array_value_set_vec(
                            e,
                            Ptr::new(element),
                            f + 0x1c,
                            4u32
                        )
                    );
                }
            }
            5 | 6 => {
                let floats = typed_call!(
                    FAMILY,
                    0x00db_ac10,
                    crate::havok::hkdataobject_c::hk_data_array_get_type(e, Ptr::new(array))
                )
                .wrapping_mul(4)
                .wrapping_sub(12) as i32;
                for index in 0..count {
                    for float in 0..floats {
                        typed_call!(
                            FAMILY,
                            0x00dd_8fe0,
                            crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(
                                e,
                                Ptr::new(this),
                                f + 0x14,
                                4u32,
                                1u32 as i32
                            )
                        );
                        let bits = x87_quiet_bits(e.mem.u32(f + 0x14));
                        e.mem.set_u32(f + 0x6c + float as u32 * 4, bits);
                    }
                    let element = typed_call!(
                        FAMILY,
                        0x00db_ab90,
                        crate::havok::hkdataobject_c::hk_data_array_operator(
                            e,
                            Ptr::new(array),
                            Ptr::new(f + 0x5c),
                            index as u32
                        )
                    )
                    .addr();
                    typed_call!(
                        FAMILY,
                        0x00db_ad60,
                        crate::havok::hkdataobject_d::data_array_value_set_vec(
                            e,
                            Ptr::new(element),
                            f + 0x6c,
                            floats as u32
                        )
                    );
                }
            }
            7 => {
                for index in 0..count {
                    let object = typed_call!(
                        FAMILY,
                        0x00dc_6970,
                        crate::havok::link_ops::hkbinarytagfilereader::read_object(
                            e,
                            this,
                            f + 0x38,
                            -1i32
                        )
                    );
                    let element = typed_call!(
                        FAMILY,
                        0x00db_ab90,
                        crate::havok::hkdataobject_c::hk_data_array_operator(
                            e,
                            Ptr::new(array),
                            Ptr::new(f + 0x64),
                            index as u32
                        )
                    )
                    .addr();
                    typed_call!(
                        FAMILY,
                        0x00db_ad00,
                        crate::havok::hkdataobject_d::data_array_value_operator(
                            e,
                            Ptr::new(element),
                            Ptr::new(object)
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x00db_a7f0,
                        crate::havok::hkdataobject_a::hk_data_object_destructor(
                            e,
                            Ptr::new(f + 0x38)
                        )
                    );
                }
            }
            8 => {
                typed_call!(
                    FAMILY,
                    0x00db_abe0,
                    crate::havok::hkdataobject_c::hk_data_array_set_size(
                        e,
                        Ptr::new(array),
                        count as u32
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00db_ac20,
                    crate::havok::hkdataobject_c::hk_data_array_get_class(
                        e,
                        Ptr::new(array),
                        Ptr::new(f + 0x10)
                    )
                );
                let total = typed_call!(
                    FAMILY,
                    0x00db_a730,
                    crate::havok::hkdataobject_a::hk_data_class_get_num_members(
                        e,
                        Ptr::new(f + 0x10)
                    )
                ) as u32;
                begin_member_arrays(e, this, f + 0x10, total, f + 0x1c, f);
                for member in 0..total as i32 {
                    let info = e.mem.u32(f).wrapping_add(member as u32 * 20);
                    let flags = e.mem.u32(f + 0x1c);
                    if e.mem.u8(flags.wrapping_add(member as u32)) != 0 {
                        let key = e.mem.u32(info);
                        typed_call!(
                            FAMILY,
                            0x00db_aea0,
                            crate::havok::hkdataobject_d::array_slot_1c_handle(
                                e,
                                Ptr::new(array),
                                Ptr::new(f + 0x18),
                                key
                            )
                        );
                        let dimension = e.mem.u32(info + 0x10);
                        if dimension == 0 {
                            visit_read_array_items(e, this, f + 0x18, count);
                        } else {
                            for index in 0..count {
                                let element = typed_call!(
                                    FAMILY,
                                    0x00db_ab90,
                                    crate::havok::hkdataobject_c::hk_data_array_operator(
                                        e,
                                        Ptr::new(f + 0x18),
                                        Ptr::new(f + 0x44),
                                        index as u32
                                    )
                                )
                                .addr();
                                typed_call!(
                                    FAMILY,
                                    0x00db_acd0,
                                    crate::havok::hkdataobject_d::data_array_value_as_array(
                                        e,
                                        Ptr::new(element),
                                        Ptr::new(f + 0x34)
                                    )
                                );
                                visit_read_array_items(e, this, f + 0x34, dimension as i32);
                                typed_call!(
                                    FAMILY,
                                    0x00db_ab70,
                                    crate::havok::hkdataobject_c::hk_data_array_destructor(
                                        e,
                                        Ptr::new(f + 0x34)
                                    )
                                );
                            }
                        }
                        typed_call!(
                            FAMILY,
                            0x00db_ab70,
                            crate::havok::hkdataobject_c::hk_data_array_destructor(
                                e,
                                Ptr::new(f + 0x18)
                            )
                        );
                    }
                }
                end_member_array(e, f, 0x14);
                end_member_array(e, f + 0x1c, 1);
                typed_call!(
                    FAMILY,
                    0x00db_a660,
                    crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f + 0x10))
                );
            }
            9 => {
                for index in 0..count {
                    let text = typed_call!(
                        FAMILY,
                        0x00dc_5d90,
                        crate::havok::link_ops::hkbinarytagfilereader::read_string(e, this)
                    );
                    let element = typed_call!(
                        FAMILY,
                        0x00db_ab90,
                        crate::havok::hkdataobject_c::hk_data_array_operator(
                            e,
                            Ptr::new(array),
                            Ptr::new(f + 0x54),
                            index as u32
                        )
                    )
                    .addr();
                    typed_call!(
                        FAMILY,
                        0x00db_adc0,
                        crate::havok::hkdataobject_d::data_array_value_operator_ov4(
                            e,
                            Ptr::new(element),
                            text
                        )
                    );
                }
            }
            _ => {}
        }
    });
}

// Typed from 00dc6720
pub fn read_binary_value(
    e: &mut Engine,
    this: u32,
    value_first: u32,
    value_second: u32,
    info: u32,
) {
    let flags = e.mem.u32(info + 8);
    e.with_stack(0x68, |e, frame| {
        let f = frame.addr();
        let value = f + 0x5c;
        let slot = f + 0x64;
        e.mem.set_u32(value, value_first);
        e.mem.set_u32(value + 4, value_second);
        if flags & 0x20 != 0 {
            typed_call!(
                FAMILY,
                0x00db_a760,
                crate::havok::hkdataobject_a::hk_data_object_constructor(
                    e,
                    Ptr::new(f),
                    value_first
                )
            );
            let builder = e.mem.u32(this + 0x10);
            let array = e.vcall(builder, 0x14, &args![f, info]).u32();
            typed_call!(
                FAMILY,
                0x00db_ab50,
                crate::havok::hkdataobject_c::hk_data_array_constructor(e, Ptr::new(slot), array)
            );
            let dimension = e.mem.u32(info + 0x10);
            typed_call!(
                FAMILY,
                0x00dc_6100,
                crate::havok::link_ops::hkbinarytagfilereader::read_array_items(
                    e,
                    this,
                    slot,
                    dimension as i32
                )
            );
            typed_call!(
                FAMILY,
                0x00db_ab70,
                crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(slot))
            );
            typed_call!(
                FAMILY,
                0x00db_a7f0,
                crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f))
            );
            return;
        }
        if flags & 0x10 != 0 {
            for word in 0..5u32 {
                let copied = e.mem.u32(info + word * 4);
                e.mem.set_u32(f + 4 + word * 4, copied);
            }
            let items = e.call(0x00dc_5bd0, &args![this]).u32();
            let kind = typed_call!(
                FAMILY,
                0x00db_a920,
                crate::havok::hkdataobject_b::hk_data_object_value_get_type(e, Ptr::new(value))
            );
            if kind == 0x19 && e.mem.u32(info + 0xc) == 0 {
                let index = e.call(0x00dc_5bd0, &args![this]).u32();
                let classes = e.mem.u32(this + 0x18);
                let class = e.mem.u32(classes.wrapping_add(index.wrapping_mul(4)));
                e.mem.set_u32(f + 0x10, class);
            }
            typed_call!(
                FAMILY,
                0x00db_a760,
                crate::havok::hkdataobject_a::hk_data_object_constructor(
                    e,
                    Ptr::new(f),
                    value_first
                )
            );
            let builder = e.mem.u32(this + 0x10);
            let array = e.vcall(builder, 0x14, &args![f, f + 4]).u32();
            typed_call!(
                FAMILY,
                0x00db_ab50,
                crate::havok::hkdataobject_c::hk_data_array_constructor(e, Ptr::new(slot), array)
            );
            typed_call!(
                FAMILY,
                0x00db_abe0,
                crate::havok::hkdataobject_c::hk_data_array_set_size(e, Ptr::new(slot), items)
            );
            typed_call!(
                FAMILY,
                0x00dc_6100,
                crate::havok::link_ops::hkbinarytagfilereader::read_array_items(
                    e,
                    this,
                    slot,
                    items as i32
                )
            );
            typed_call!(
                FAMILY,
                0x00db_ab70,
                crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(slot))
            );
            typed_call!(
                FAMILY,
                0x00db_a7f0,
                crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f))
            );
            return;
        }
        match flags.wrapping_sub(1) {
            0 => {
                typed_call!(
                    FAMILY,
                    0x00dd_8fe0,
                    crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(
                        e,
                        Ptr::new(this),
                        slot,
                        1u32,
                        1u32 as i32
                    )
                );
                let byte = e.mem.u8(slot);
                typed_call!(
                    FAMILY,
                    0x00db_aa30,
                    crate::havok::hkdataobject_b::hk_data_object_value_operator(
                        e,
                        Ptr::new(value),
                        u32::from(byte) as i32
                    )
                );
            }
            1 => {
                let number = e.call(0x00dc_5c80, &args![this]).u64();
                typed_call!(
                    FAMILY,
                    0x00db_aa90,
                    crate::havok::hkdataobject_c::fn_00dbaa90(
                        e,
                        Ptr::new(value),
                        u32::from_le_bytes((number).to_le_bytes()[..4].try_into().unwrap()),
                        (number >> 32) as u32
                    )
                );
            }
            2 => {
                let number = typed_call!(
                    FAMILY,
                    0x00dc_5bb0,
                    crate::havok::dispatch_ops::hkbinarytagfilereader::read_float(e, this)
                );
                e.mem.set_f32(slot, number);
                let bits = x87_quiet_bits(e.mem.u32(slot));
                typed_call!(
                    FAMILY,
                    0x00db_aab0,
                    crate::havok::hkdataobject_c::hk_data_object_value_operator_ov3(
                        e,
                        Ptr::new(value),
                        f32::from_bits(bits)
                    )
                );
            }
            3 | 5 | 6 => {
                let floats = flags.wrapping_mul(4).wrapping_sub(12) as i32;
                for float in 0..floats {
                    typed_call!(
                        FAMILY,
                        0x00dd_8fe0,
                        crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(
                            e,
                            Ptr::new(this),
                            slot,
                            4u32,
                            1u32 as i32
                        )
                    );
                    let bits = x87_quiet_bits(e.mem.u32(slot));
                    e.mem.set_u32(f + 0x18 + float as u32 * 4, bits);
                }
                typed_call!(
                    FAMILY,
                    0x00db_ab10,
                    crate::havok::hkdataobject_c::hk_data_object_value_set_vec(
                        e,
                        Ptr::new(value),
                        f + 0x18,
                        floats as u32
                    )
                );
            }
            7 | 8 => {
                typed_call!(
                    FAMILY,
                    0x00dc_6970,
                    crate::havok::link_ops::hkbinarytagfilereader::read_object(
                        e, this, slot, -1i32
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00db_aa50,
                    crate::havok::hkdataobject_b::hk_data_object_value_operator_ov2(
                        e,
                        Ptr::new(value),
                        Ptr::new(slot)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00db_a7f0,
                    crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(slot))
                );
            }
            9 => {
                let text = typed_call!(
                    FAMILY,
                    0x00dc_5d90,
                    crate::havok::link_ops::hkbinarytagfilereader::read_string(e, this)
                );
                typed_call!(
                    FAMILY,
                    0x00db_ab30,
                    crate::havok::hkdataobject_c::hk_data_object_value_operator_ov4(
                        e,
                        Ptr::new(value),
                        text
                    )
                );
            }
            _ => {}
        }
    });
}

// Typed from 00dc6970
pub fn read_object(e: &mut Engine, this: u32, out: u32, tag: i32) -> u32 {
    let tag = if tag == -1 {
        e.call(0x00dc_5bd0, &args![this]).u32() as i32
    } else {
        tag
    };
    if tag == 5 {
        let index = e.call(0x00dc_5bd0, &args![this]).u32();
        let objects = e.mem.u32(this + 0x30);
        let object = e.mem.u32(objects.wrapping_add(index.wrapping_mul(4)));
        typed_call!(
            FAMILY,
            0x00db_a760,
            crate::havok::hkdataobject_a::hk_data_object_constructor(e, Ptr::new(out), object)
        );
        return out;
    }
    if tag == 6 {
        typed_call!(
            FAMILY,
            0x00db_a760,
            crate::havok::hkdataobject_a::hk_data_object_constructor(e, Ptr::new(out), 0u32)
        );
        return out;
    }
    e.with_stack(0x238, |e, frame| {
        let f = frame.addr();
        let index = e.call(0x00dc_5bd0, &args![this]).u32();
        let classes = e.mem.u32(this + 0x18);
        let class = e.mem.u32(classes.wrapping_add(index.wrapping_mul(4)));
        typed_call!(
            FAMILY,
            0x00db_a650,
            crate::havok::hkdataobject_a::hk_data_class_constructor(e, Ptr::new(f), class)
        );
        let total = typed_call!(
            FAMILY,
            0x00db_a730,
            crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, Ptr::new(f))
        ) as u32;
        let builder = e.mem.u32(this + 0x10);
        let created = e.vcall(builder, 0x10, &args![f]).u32();
        typed_call!(
            FAMILY,
            0x00db_a760,
            crate::havok::hkdataobject_a::hk_data_object_constructor(e, Ptr::new(f + 4), created)
        );
        match tag {
            3 => {}
            4 => {
                let object = e.mem.u32(f + 4);
                push_word(e, this + 0x30, object);
            }
            _ => {
                let answer =
                    report_error(e, f + 0x2c, f + 0x38, 0x010d_6d24, 3, 0x4849_94d5, 0x178);
                if answer != 0 {
                    panic!("INT3 at 00dc6a74");
                }
                typed_call!(
                    FAMILY,
                    0x00cc_00e0,
                    crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                        e,
                        Ptr::new(f + 0x2c)
                    )
                );
            }
        }
        begin_member_arrays(e, this, f, total, f + 0x18, f + 8);
        for member in 0..total as i32 {
            let info = e.mem.u32(f + 8).wrapping_add(member as u32 * 20);
            let flags = e.mem.u32(f + 0x18);
            if e.mem.u8(flags.wrapping_add(member as u32)) != 0 {
                let key = e.mem.u32(info);
                let proxy = typed_call!(
                    FAMILY,
                    0x00db_a870,
                    crate::havok::hkdataobject_a::hk_data_object_operator(
                        e,
                        Ptr::new(f + 4),
                        Ptr::new(f + 0x2c),
                        key
                    )
                )
                .addr();
                let first = e.mem.u32(proxy);
                let second = e.mem.u32(proxy + 4);
                typed_call!(
                    FAMILY,
                    0x00dc_6720,
                    crate::havok::link_ops::hkbinarytagfilereader::read_binary_value(
                        e, this, first, second, info
                    )
                );
            }
        }
        typed_call!(
            FAMILY,
            0x00db_a780,
            crate::havok::hkdataobject_a::hk_data_object_constructor_ov2(
                e,
                Ptr::new(out),
                Ptr::new(f + 4)
            )
        );
        end_member_array(e, f + 8, 0x14);
        end_member_array(e, f + 0x18, 1);
        typed_call!(
            FAMILY,
            0x00db_a7f0,
            crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + 4))
        );
        typed_call!(
            FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f))
        );
    });
    out
}

// Typed from 00dc6c90
pub fn read_class(e: &mut Engine, this: u32) -> u32 {
    e.with_stack(0x20, |e, frame| {
        let f = frame.addr();
        let members = f + 0x10;
        e.mem.set_u32(members, 0);
        e.mem.set_u32(members + 4, 0);
        e.mem.set_u32(members + 8, NOT_OWNED);
        let name = typed_call!(
            FAMILY,
            0x00dc_5d90,
            crate::havok::link_ops::hkbinarytagfilereader::read_string(e, this)
        );
        e.mem.set_u32(f + 4, name);
        let version = e.call(0x00dc_5bd0, &args![this]).u32();
        e.mem.set_u32(f + 8, version);
        let builder = e.mem.u32(this + 0x10);
        let status = e.vcall(builder, 0x18, &args![f]).u32();
        if e.mem.u32(status) == 0 {
            release_scratch_array(e, 0x10, members, 0x10);
            return 1;
        }
        let parent_index = e.call(0x00dc_5bd0, &args![this]).u32() as i32;
        let parent = if parent_index < 0 {
            0
        } else {
            let classes = e.mem.u32(this + 0x18);
            let parent_class = e
                .mem
                .u32(classes.wrapping_add((parent_index as u32).wrapping_mul(4)));
            if parent_class == 0 {
                0
            } else {
                e.vcall(parent_class, 8, &args![]).u32()
            }
        };
        e.mem.set_u32(f + 0xc, parent);
        let count = e.call(0x00dc_5bd0, &args![this]).u32() as i32;
        reserve_at_least(e, members, count, 0x10);
        e.mem.set_u32(members + 4, count as u32);
        if count > 0 {
            let mut index = 0i32;
            let mut offset = 0u32;
            loop {
                let record = e.mem.u32(members).wrapping_add(offset);
                let member_name = typed_call!(
                    FAMILY,
                    0x00dc_5d90,
                    crate::havok::link_ops::hkbinarytagfilereader::read_string(e, this)
                );
                e.mem.set_u32(record, member_name);
                let member_flags = e.call(0x00dc_5bd0, &args![this]).u32();
                e.mem.set_u32(record + 4, member_flags);
                let extra = if member_flags & 0x20 != 0 {
                    e.call(0x00dc_5bd0, &args![this]).u32()
                } else {
                    0
                };
                e.mem.set_u32(record + 8, extra);
                let kind = e.mem.u32(record + 4) & 0xf;
                let text = if kind == 9 || kind == 8 {
                    typed_call!(
                        FAMILY,
                        0x00dc_5d90,
                        crate::havok::link_ops::hkbinarytagfilereader::read_string(e, this)
                    )
                } else {
                    0
                };
                e.mem.set_u32(record + 0xc, text);
                if text != 0 {
                    let builder = e.mem.u32(this + 0x10);
                    e.vcall(builder, 0x24, &args![text]);
                }
                index += 1;
                offset = offset.wrapping_add(0x10);
                if index >= e.mem.u32(members + 4) as i32 {
                    break;
                }
            }
        }
        let builder = e.mem.u32(this + 0x10);
        let class = e.vcall(builder, 0xc, &args![f + 4]).u32();
        push_word(e, this + 0x18, class);
        release_scratch_array(e, 0x10, members, 0x10);
        0
    })
}
