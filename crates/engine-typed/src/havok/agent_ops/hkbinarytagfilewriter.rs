use super::layouts::{HkArrayBase, HkMapBase, MemberInfo, ObjectRecord, TagfileWriter};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEMBER_INFO_SIZE: u32 = 0x14;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
fn member_info_array_free(e: &mut Engine, array: Ptr<HkArrayBase>) {
    let allocator = router_allocator(e, 0xc);
    let capacity = e.get(array, HkArrayBase::m_capacityAndFlags);
    e.set(array, HkArrayBase::m_size, 0);
    if capacity as i32 >= 0 {
        let data = e.get(array, HkArrayBase::m_data);
        e.vcall(
            allocator,
            0x10,
            &args![
                data,
                (capacity & CAPACITY_MASK).wrapping_mul(MEMBER_INFO_SIZE)
            ],
        );
    }
}
fn member_info_array_new(e: &mut Engine, array: Ptr<HkArrayBase>, count: i32) -> i32 {
    e.set(array, HkArrayBase::m_data, Ptr::NULL);
    e.set(array, HkArrayBase::m_size, 0);
    e.set(array, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
    let allocator = router_allocator(e, 0xc);
    let mut size = 0i32;
    let mut data = 0u32;
    let mut capacity = NOT_OWNED;
    if count != 0 {
        let granted = e.with_stack(4, |e, request| {
            e.mem
                .set_i32(request.addr(), count.wrapping_mul(MEMBER_INFO_SIZE as i32));
            let block = e.vcall(allocator, 0xc, &args![request]).u32();
            (block, e.mem.i32(request.addr()))
        });
        data = granted.0;
        size = granted.1 / MEMBER_INFO_SIZE as i32;
        capacity = if size == 0 { NOT_OWNED } else { size as u32 };
    }
    e.set(array, HkArrayBase::m_data, Ptr::new(data));
    e.set(array, HkArrayBase::m_size, size);
    e.set(array, HkArrayBase::m_capacityAndFlags, capacity);

    for index in 0..size.max(0) as u32 {
        let record = data.wrapping_add(index.wrapping_mul(MEMBER_INFO_SIZE));
        if record != 0 {
            for word in 0..5 {
                e.mem.set_u32(record + 4 * word, 0);
            }
        }
    }
    size
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;
fn router_allocator(e: &mut Engine, field: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + field)
}
const DEFAULT_OBJECT_RECORD: u32 = 0x010d_6848;
fn flag_byte_count(count: i32) -> i32 {
    let rounded = count.wrapping_add(7) & !7;
    rounded.wrapping_add((rounded >> 31) & 7) >> 3
}
fn record_at(e: &Engine, this: Ptr<TagfileWriter>, index: u32) -> Ptr<ObjectRecord> {
    let records = this.at(TagfileWriter::records);
    let data = e.get(records, HkArrayBase::m_data).addr();
    Ptr::new(data.wrapping_add(index.wrapping_mul(0x18)))
}
const WRITE_32: u32 = 0x00d6_0940;
// Typed from 00dbf1a0
pub fn writer_write_class(e: &mut Engine, this: Ptr<TagfileWriter>, class: Ptr) -> i32 {
    visit_writer_write_class(e, this, class)
}

fn visit_writer_write_class(e: &mut Engine, this: Ptr<TagfileWriter>, class: Ptr) -> i32 {
    if e.mem.u32(class.addr()) == 0 {
        return 0;
    }
    let classes = this.at(TagfileWriter::classes).addr();
    let name = typed_call!(
        FAMILY,
        0x00db_a680,
        crate::havok::hkdataobject_a::hk_data_class_get_name(e, class)
    );
    let known = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(classes),
            Ptr::new(name),
            0xffff_ffffu32
        )
    ) as i32;
    if known >= 0 {
        return known;
    }
    let parent_number = e.with_stack(4, |e, parent| {
        let parent_class = typed_call!(
            FAMILY,
            0x00db_a6a0,
            crate::havok::hkdataobject_a::hk_data_class_get_parent(e, class, parent)
        );
        let number = visit_writer_write_class(e, this, parent_class);
        typed_call!(
            FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, parent)
        );
        number
    });
    let name = typed_call!(
        FAMILY,
        0x00db_a680,
        crate::havok::hkdataobject_a::hk_data_class_get_name(e, class)
    );
    let known = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(classes),
            Ptr::new(name),
            0xffff_ffffu32
        )
    ) as i32;
    if known != -1 {
        return known;
    }
    let number = e.mem.u32(this.addr() + 0x24);
    let name = typed_call!(
        FAMILY,
        0x00db_a680,
        crate::havok::hkdataobject_a::hk_data_class_get_name(e, class)
    );
    e.call(STRING_MAP_INSERT, &args![classes, name, number]);
    let member_count = typed_call!(
        FAMILY,
        0x00db_a6f0,
        crate::havok::hkdataobject_a::hk_data_class_get_num_declared_members(e, class)
    );
    e.with_stack(0xc, |e, members| {
        let members: Ptr<HkArrayBase> = members.cast();
        member_info_array_new(e, members, member_count);
        typed_call!(
            FAMILY,
            0x00db_af10,
            crate::havok::hkdataobject_d::class_get_all_declared_member_info(
                e,
                class,
                members.cast()
            )
        );
        typed_call!(
            FAMILY,
            0x00db_e790,
            crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(
                e,
                this.cast::<()>(),
                2,
                0i32
            )
        );
        let name = typed_call!(
            FAMILY,
            0x00db_a680,
            crate::havok::hkdataobject_a::hk_data_class_get_name(e, class)
        );
        typed_call!(
            FAMILY,
            0x00db_ed30,
            crate::havok::link_ops::hkbinarytagfilewriter::writer_write_string(
                e,
                this.cast(),
                name
            )
        );
        let version = typed_call!(
            FAMILY,
            0x00db_a690,
            crate::havok::hkdataobject_a::hk_data_class_get_version(e, class)
        ) as i32;
        typed_call!(
            FAMILY,
            0x00db_e790,
            crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(
                e,
                this.cast::<()>(),
                version as u32,
                version >> 31i32
            )
        );
        typed_call!(
            FAMILY,
            0x00db_e790,
            crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(
                e,
                this.cast::<()>(),
                parent_number as u32,
                parent_number >> 31i32
            )
        );
        typed_call!(
            FAMILY,
            0x00db_e790,
            crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(
                e,
                this.cast::<()>(),
                member_count as u32,
                member_count >> 31i32
            )
        );
        if member_count > 0 {
            let mut offset = 0u32;
            for _ in 0..member_count {
                let data = e.get(members, HkArrayBase::m_data).addr();
                let member: Ptr<MemberInfo> = Ptr::new(data.wrapping_add(offset));
                let member_name = e.get(member, MemberInfo::name);
                typed_call!(
                    FAMILY,
                    0x00db_ed30,
                    crate::havok::link_ops::hkbinarytagfilewriter::writer_write_string(
                        e,
                        this.cast(),
                        member_name
                    )
                );
                let type_word = e.get(member, MemberInfo::type_word);
                typed_call!(
                    FAMILY,
                    0x00db_e790,
                    crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(
                        e,
                        this.cast::<()>(),
                        type_word,
                        (type_word as i32) >> 31i32
                    )
                );
                if type_word & 0x20 != 0 {
                    let tuple_size = e.get(member, MemberInfo::tuple_size);
                    typed_call!(
                        FAMILY,
                        0x00db_e790,
                        crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(
                            e,
                            this.cast::<()>(),
                            tuple_size,
                            (tuple_size as i32) >> 31i32
                        )
                    );
                }
                let kind = type_word & 0xf;
                if kind == 9 || kind == 8 {
                    let member_class = e.get(member, MemberInfo::class);
                    if member_class != 0 {
                        e.with_stack(4, |e, handle| {
                            typed_call!(
                                FAMILY,
                                0x00db_a650,
                                crate::havok::hkdataobject_a::hk_data_class_constructor(
                                    e,
                                    handle,
                                    member_class
                                )
                            );
                            let class_name = typed_call!(
                                FAMILY,
                                0x00db_a680,
                                crate::havok::hkdataobject_a::hk_data_class_get_name(e, handle)
                            );
                            typed_call!(
                                FAMILY,
                                0x00db_ed30,
                                crate::havok::link_ops::hkbinarytagfilewriter::writer_write_string(
                                    e,
                                    this.cast(),
                                    class_name
                                )
                            );
                            typed_call!(
                                FAMILY,
                                0x00db_a660,
                                crate::havok::hkdataobject_a::hk_data_class_destructor(e, handle)
                            );
                        });
                    } else {
                        typed_call!(
                            FAMILY,
                            0x00db_e790,
                            crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(
                                e,
                                this.cast::<()>(),
                                0xffff_ffffu32,
                                -1i32
                            )
                        );
                    }
                }
                offset = offset.wrapping_add(MEMBER_INFO_SIZE);
            }
            let mut offset = 0u32;
            for _ in 0..member_count {
                let data = e.get(members, HkArrayBase::m_data).addr();
                let member_class = e.mem.u32(data.wrapping_add(offset).wrapping_add(0xc));
                if member_class != 0 {
                    e.with_stack(4, |e, handle| {
                        typed_call!(
                            FAMILY,
                            0x00db_a650,
                            crate::havok::hkdataobject_a::hk_data_class_constructor(
                                e,
                                handle,
                                member_class
                            )
                        );
                        visit_writer_write_class(e, this, handle);
                        typed_call!(
                            FAMILY,
                            0x00db_a660,
                            crate::havok::hkdataobject_a::hk_data_class_destructor(e, handle)
                        );
                    });
                }
                offset = offset.wrapping_add(MEMBER_INFO_SIZE);
            }
        }
        member_info_array_free(e, members);
    });
    number as i32
}

// Typed from 00dbf450
pub fn an_object_met_twice_is_numbered_and_then_referred_to(
    e: &mut Engine,
    this: Ptr<TagfileWriter>,
    object: Ptr,
    flag: u32,
) {
    visit_an_object_met_twice_is_numbered_and_then_referred_to(e, this, object, flag)
}

fn visit_an_object_met_twice_is_numbered_and_then_referred_to(
    e: &mut Engine,
    this: Ptr<TagfileWriter>,
    object: Ptr,
    flag: u32,
) {
    // The frame the exe keeps these temporaries in: a handle for the cached object, class
    // handles, hkDataObject/hkDataArray temporaries, `Value`s, the handle words, a member record
    // and the flag array.
    const OBJECT: u32 = 0x00;
    const CLASS: u32 = 0x04;
    const ARRAY_CLASS: u32 = 0x08;
    const OBJECT_TEMP: u32 = 0x0c;
    const ARRAY_TEMP: u32 = 0x10;
    const ARRAY_TEMP_2: u32 = 0x14;
    const VALUE: u32 = 0x18;
    const HANDLE: u32 = 0x20;
    const HANDLE_2: u32 = 0x28;
    const ELEMENT: u32 = 0x30;
    const ELEMENT_2: u32 = 0x38;
    const RECORD: u32 = 0x40;
    const FLAGS: u32 = 0x58;
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        let cached = frame + OBJECT;
        let cache = this.at(TagfileWriter::cache);
        typed_call!(FAMILY,0x00db_edd0, crate::havok::link_ops::hkbinarytagfilewriter::writer_listener_cache_call_listener_and_cache(e, cache.cast(), Ptr::new(cached), object))
            ;
        if typed_call!(FAMILY,0x00db_a980, crate::havok::hkdataobject_b::hk_data_object_is_null(e, Ptr::new(cached))) {
            typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(cached)));
            return;
        }
        let handle = typed_call!(FAMILY,0x00db_a810, crate::havok::hkdataobject_a::hk_data_object_get_handle(e, Ptr::new(cached), Ptr::new(frame + HANDLE))).addr();
        let (low, high) = (e.mem.u32(handle), e.mem.u32(handle + 4));
        let object_indices = this.at(TagfileWriter::object_indices);
        let record_index = typed_call!(FAMILY,0x00db_e8c0, crate::havok::dispatch_ops::hkbinarytagfilewriter::hk_map_base_get_with_default(e, object_indices.cast(), low, high, u32::MAX));
        if record_index != 0xffff_ffff {
            let record = record_at(e, this, record_index);
            let references = e.get(record, ObjectRecord::references);
            e.set(record, ObjectRecord::references, references.wrapping_add(1));
            typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(cached)));
            return;
        }
        let mut record_index = 0xffff_ffffu32;
        if flag == 0 {
            record_index = e.get(object_indices, HkMapBase::m_numElems) & 0x7fff_ffff;
            let handle = typed_call!(FAMILY,0x00db_a810, crate::havok::hkdataobject_a::hk_data_object_get_handle(e, Ptr::new(cached), Ptr::new(frame + HANDLE_2))).addr();
            let (low, high) = (e.mem.u32(handle), e.mem.u32(handle + 4));
            let allocator = router_allocator(e, 0x10);
            typed_call!(FAMILY,0x00db_e810, crate::havok::link_ops::hkbinarytagfilewriter::insert_grows_the_empty_table_and_replaces_equal_keys(e, object_indices.cast(), Ptr::new(allocator), low, high, record_index));
            let records = this.at(TagfileWriter::records);
            let grow_allocator = router_allocator(e, 0xc);
            let size = e.get(records, HkArrayBase::m_size);
            let capacity = e.get(records, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK;
            if size as u32 == capacity {
                typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(grow_allocator), records.cast(), 0x18u32 as i32));
            }
            let size = e.get(records, HkArrayBase::m_size);
            let data = e.get(records, HkArrayBase::m_data).addr();
            let new_record = data.wrapping_add((size as u32).wrapping_mul(0x18));
            e.set(records, HkArrayBase::m_size, size.wrapping_add(1));
            for word in 0..6 {
                let value: u32 = e.global(DEFAULT_OBJECT_RECORD + 4 * word);
                e.mem.set_u32(new_record + 4 * word, value);
            }
            let size = e.get(records, HkArrayBase::m_size);
            let data = e.get(records, HkArrayBase::m_data).addr();
            let last: Ptr<ObjectRecord> = Ptr::new(
                data.wrapping_add((size as u32).wrapping_mul(0x18))
                    .wrapping_sub(0x18),
            );
            let handle = typed_call!(FAMILY,0x00db_a810, crate::havok::hkdataobject_a::hk_data_object_get_handle(e, Ptr::new(cached), Ptr::new(frame + HANDLE))).addr();
            let (low, high) = (e.mem.u32(handle), e.mem.u32(handle + 4));
            e.set(last, ObjectRecord::handle_low, low);
            e.set(last, ObjectRecord::handle_high, high);
        }
        let class = frame + CLASS;
        typed_call!(FAMILY,0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, Ptr::new(cached), Ptr::new(class)));
        typed_call!(FAMILY,0x00db_f1a0, crate::havok::agent_ops::hkbinarytagfilewriter::writer_write_class(e, this.cast(), Ptr::new(class)));
        let member_count = typed_call!(FAMILY,0x00db_a730, crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, Ptr::new(class)));
        let flags: Ptr<HkArrayBase> = Ptr::new(frame + FLAGS);
        e.call(0x00db_ef20, &args![flags, member_count])
            .ptr::<HkArrayBase>();
        let value = frame + VALUE;
        let mut iterator = typed_call!(FAMILY,0x00db_a8b0, crate::havok::hkdataobject_b::fn_00dba8b0(e, Ptr::new(cached)));
        while typed_call!(FAMILY,0x00db_a8c0, crate::havok::hkdataobject_b::fn_00dba8c0(e, Ptr::new(cached), iterator))
            != 0
        {
            typed_call!(FAMILY,0x00db_a8f0, crate::havok::hkdataobject_b::fn_00dba8f0(e, Ptr::new(cached), Ptr::new(value), iterator));
            if e.call(0x00db_e980, &args![this.cast::<()>(), value]).u32() != 0 {
                let member = typed_call!(FAMILY,0x00db_a8e0, crate::havok::hkdataobject_b::fn_00dba8e0(e, Ptr::new(cached), iterator));
                let member_index = typed_call!(FAMILY,0x00db_a740, crate::havok::hkdataobject_a::fn_00dba740(e, Ptr::new(class), member));
                let flag_data = e.get(flags, HkArrayBase::m_data).addr();
                e.mem.set_u8(flag_data.wrapping_add(member_index), 1);
                let kind = typed_call!(FAMILY,0x00db_a920, crate::havok::hkdataobject_b::hk_data_object_value_get_type(e, Ptr::new(value))) & 0xf;
                if kind == 8 || kind == 9 {
                    match typed_call!(FAMILY,0x00db_a920, crate::havok::hkdataobject_b::hk_data_object_value_get_type(e, Ptr::new(value)))
                        .wrapping_sub(8)
                    {
                        0 | 1 => {
                            let temp = frame + OBJECT_TEMP;
                            let scanned = typed_call!(FAMILY,0x00db_a9d0, crate::havok::hkdataobject_b::hk_data_object_value_as_object(e, Ptr::new(value), Ptr::new(temp)));
                            visit_an_object_met_twice_is_numbered_and_then_referred_to(e, this, scanned, 0);
                            typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(temp)));
                        }
                        0x10 | 0x20 => {
                            let temp = frame + ARRAY_TEMP;
                            let array = typed_call!(FAMILY,0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, Ptr::new(value), Ptr::new(temp))).addr();
                            let size = typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(array)));
                            typed_call!(FAMILY,0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(temp)));
                            for index in 0..size.max(0) {
                                let array = typed_call!(FAMILY,0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, Ptr::new(value), Ptr::new(frame + ARRAY_TEMP_2))).addr();
                                let element = typed_call!(FAMILY,0x00db_ab90, crate::havok::hkdataobject_c::hk_data_array_operator(e, Ptr::new(array), Ptr::new(frame + ELEMENT), index as u32)).addr();
                                let scanned = typed_call!(FAMILY,0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, Ptr::new(element), Ptr::new(frame + OBJECT_TEMP)));
                                visit_an_object_met_twice_is_numbered_and_then_referred_to(e, this, scanned, 0);
                                typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(frame + OBJECT_TEMP)));
                                typed_call!(FAMILY,0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(frame + ARRAY_TEMP_2)));
                            }
                        }
                        0x11 | 0x21 => {
                            let array_class = frame + ARRAY_CLASS;
                            let array = typed_call!(FAMILY,0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, Ptr::new(value), Ptr::new(frame + ARRAY_TEMP))).addr();
                            typed_call!(FAMILY,0x00db_ac20, crate::havok::hkdataobject_c::hk_data_array_get_class(e, Ptr::new(array), Ptr::new(array_class)));
                            typed_call!(FAMILY,0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(frame + ARRAY_TEMP)));
                            typed_call!(FAMILY,0x00db_f1a0, crate::havok::agent_ops::hkbinarytagfilewriter::writer_write_class(e, this.cast(), Ptr::new(array_class)));
                            let mut member_number = 0i32;
                            let total = typed_call!(FAMILY,0x00db_a730, crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, Ptr::new(array_class)));
                            if total > 0 {
                                loop {
                                    let record = frame + RECORD;
                                    for word in 0..5 {
                                        e.mem.set_u32(record + 4 * word, 0);
                                    }
                                    typed_call!(FAMILY,0x00db_a720, crate::havok::hkdataobject_a::fn_00dba720(e, Ptr::new(array_class), member_number as u32, record));
                                    if e.mem.u32(record + 8) == 8 {
                                        let name = e.mem.u32(record);
                                        let source = typed_call!(FAMILY,0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, Ptr::new(value), Ptr::new(frame + ARRAY_TEMP))).addr();
                                        typed_call!(FAMILY,0x00db_aea0, crate::havok::hkdataobject_d::array_slot_1c_handle(e, Ptr::new(source), Ptr::new(frame + ARRAY_TEMP_2), name));
                                        typed_call!(FAMILY,0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(frame + ARRAY_TEMP)));
                                        let size = typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(frame + ARRAY_TEMP_2)));
                                        for index in 0..size.max(0) {
                                            let element = typed_call!(FAMILY,0x00db_ab90, crate::havok::hkdataobject_c::hk_data_array_operator(e, Ptr::new(frame + ARRAY_TEMP_2), Ptr::new(frame + ELEMENT_2), index as u32)).addr();
                                            let scanned = typed_call!(FAMILY,0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, Ptr::new(element), Ptr::new(frame + OBJECT_TEMP)));
                                            visit_an_object_met_twice_is_numbered_and_then_referred_to(e, this, scanned, 0);
                                            typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(frame + OBJECT_TEMP)));
                                        }
                                        typed_call!(FAMILY,0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(frame + ARRAY_TEMP_2)));
                                    }
                                    member_number += 1;
                                    let total = typed_call!(FAMILY,0x00db_a730, crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, Ptr::new(array_class)));
                                    if member_number >= total {
                                        break;
                                    }
                                }
                            }
                            typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(array_class)));
                        }
                        _ => {}
                    }
                }
            }
            iterator = typed_call!(FAMILY,0x00db_a8d0, crate::havok::hkdataobject_b::fn_00dba8d0(e, Ptr::new(cached), iterator));
        }
        if flag == 0 {
            let record = record_at(e, this, record_index);
            let bytes = this.at(TagfileWriter::flag_bytes);
            let offset = e.get(bytes, HkArrayBase::m_size) as u32;
            e.set(record, ObjectRecord::flags_offset, offset);
            let flag_size = e.get(flags, HkArrayBase::m_size);
            let byte_count = flag_byte_count(flag_size);
            let allocator = router_allocator(e, 0xc);
            let old_size = e.get(bytes, HkArrayBase::m_size);
            let wanted = old_size.wrapping_add(byte_count);
            let capacity = (e.get(bytes, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK) as i32;
            if capacity < wanted {
                let doubled = capacity.wrapping_add(capacity);
                let new_capacity = if wanted >= doubled { wanted } else { doubled };
                typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), bytes.cast(), new_capacity, 1i32));
            }
            let data = e.get(bytes, HkArrayBase::m_data).addr();
            e.set(
                bytes,
                HkArrayBase::m_size,
                old_size.wrapping_add(byte_count),
            );
            typed_call!(FAMILY,0x00db_f0d0, crate::havok::dispatch_ops::hkbinarytagfilewriter::writer_member_write_flags_to_bytes(e, flags.cast(), data.wrapping_add(old_size as u32)));
        }
        // The flag array's storage is returned to the router's allocator and the array emptied.
        let allocator = router_allocator(e, 0xc);
        let capacity = e.get(flags, HkArrayBase::m_capacityAndFlags);
        e.set(flags, HkArrayBase::m_size, 0);
        if capacity as i32 >= 0 {
            let data = e.get(flags, HkArrayBase::m_data);
            e.vcall(allocator, 0x10, &args![data, capacity & CAPACITY_MASK]);
        }
        e.set(flags, HkArrayBase::m_data, Ptr::NULL);
        e.set(flags, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
        typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(class)));
        typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(cached)));
    });
}

// Typed from 00dc00b0
pub fn writer_write_object(e: &mut Engine, this: Ptr<TagfileWriter>, object: Ptr) {
    const CACHED: u32 = 0x00;
    const CLASS: u32 = 0x04;
    const HANDLE: u32 = 0x08;
    const VALUE: u32 = 0x10;
    const FLAGS: u32 = 0x18;
    const MEMBERS: u32 = 0x28;
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        let cached = frame + CACHED;
        let cache = this.at(TagfileWriter::cache);
        typed_call!(FAMILY,0x00db_ebe0, crate::havok::service_ops::hkbinarytagfilewriter::writer_listener_cache_get_cached_data_object(e, cache.cast(), Ptr::new(cached), object))
            ;
        if typed_call!(FAMILY,0x00db_a980, crate::havok::hkdataobject_b::hk_data_object_is_null(e, Ptr::new(cached))) {
            typed_call!(FAMILY,0x00db_e790, crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(e, this.cast::<()>(), 6, 0i32));
            typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(cached)));
            return;
        }
        let handle = typed_call!(FAMILY,0x00db_a810, crate::havok::hkdataobject_a::hk_data_object_get_handle(e, Ptr::new(cached), Ptr::new(frame + HANDLE))).addr();
        let (low, high) = (e.mem.u32(handle), e.mem.u32(handle + 4));
        let object_indices = this.at(TagfileWriter::object_indices);
        let index = typed_call!(FAMILY,0x00db_e8c0, crate::havok::dispatch_ops::hkbinarytagfilewriter::hk_map_base_get_with_default(e, object_indices.cast(), low, high, u32::MAX));
        let record = record_at(e, this, index);
        if e.get(record, ObjectRecord::number) >= 0 {
            typed_call!(FAMILY,0x00db_e790, crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(e, this.cast::<()>(), 5, 0i32));
            let number = e.get(record, ObjectRecord::number);
            typed_call!(FAMILY,0x00db_e790, crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(e, this.cast::<()>(), number as u32, number >> 31i32));
            typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(cached)));
            return;
        }
        let class = frame + CLASS;
        typed_call!(FAMILY,0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, Ptr::new(cached), Ptr::new(class)));
        let class_number = typed_call!(FAMILY,0x00db_f1a0, crate::havok::agent_ops::hkbinarytagfilewriter::writer_write_class(e, this.cast(), Ptr::new(class)));
        if (e.get(record, ObjectRecord::references) as i32) > 1 {
            typed_call!(FAMILY,0x00db_e790, crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(e, this.cast::<()>(), 4, 0i32));
            let next = e.get(this, TagfileWriter::next_object_number);
            e.set(record, ObjectRecord::number, next as i32);
            e.set(
                this,
                TagfileWriter::next_object_number,
                next.wrapping_add(1),
            );
        } else {
            typed_call!(FAMILY,0x00db_e790, crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(e, this.cast::<()>(), 3, 0i32));
        }
        e.set(record, ObjectRecord::written, 1);
        typed_call!(FAMILY,0x00db_e790, crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(e, this.cast::<()>(), class_number as u32, class_number >> 31i32));
        let member_count = typed_call!(FAMILY,0x00db_a730, crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, Ptr::new(class)));
        let flags: Ptr<HkArrayBase> = Ptr::new(frame + FLAGS);
        e.call(0x00db_ef20, &args![flags, member_count])
            .ptr::<HkArrayBase>();
        let bytes = this.at(TagfileWriter::flag_bytes);
        let flag_data = e
            .get(record, ObjectRecord::flags_offset)
            .wrapping_add(e.get(bytes, HkArrayBase::m_data).addr());
        let byte_count = flag_byte_count(e.get(flags, HkArrayBase::m_size));
        typed_call!(FAMILY,0x00d6_07b0, crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_raw(e, this.cast(), Ptr::new(flag_data), byte_count as u32));
        typed_call!(FAMILY,0x00db_efc0, crate::havok::dispatch_ops::hkbinarytagfilewriter::writer_member_write_flags_from_bytes(e, flags.cast(), flag_data, byte_count));
        // The flag block is never returned: its capacity word is built with bit 31 set, which
        // the exe tests (and so skips) all the same.
        let allocator = router_allocator(e, 0xc);
        let marked = byte_count as u32 | NOT_OWNED;
        if marked as i32 >= 0 {
            e.vcall(allocator, 0x10, &args![flag_data, marked & CAPACITY_MASK]);
        }
        let members: Ptr<HkArrayBase> = Ptr::new(frame + MEMBERS);
        member_info_array_new(e, members, member_count);
        typed_call!(FAMILY,0x00db_aed0, crate::havok::hkdataobject_d::class_get_all_member_info(e, Ptr::new(class), members.cast()));
        let mut member_offset = 0u32;
        for member_number in 0..member_count.max(0) {
            let flag_array = e.get(flags, HkArrayBase::m_data).addr();
            if e.mem.u8(flag_array.wrapping_add(member_number as u32)) != 0 {
                let data = e.get(members, HkArrayBase::m_data).addr();
                let member = data.wrapping_add(member_offset);
                let name = e.mem.u32(member);
                typed_call!(FAMILY,0x00db_a890, crate::havok::hkdataobject_b::hk_data_object_operator_ov2(e, Ptr::new(cached), Ptr::new(frame + VALUE), name));
                e.call(0x00db_fef0, &args![this, Ptr::<()>::new(frame + VALUE), member]);
            }
            member_offset = member_offset.wrapping_add(MEMBER_INFO_SIZE);
        }
        member_info_array_free(e, members);
        e.set(members, HkArrayBase::m_data, Ptr::NULL);
        e.set(members, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
        let allocator = router_allocator(e, 0xc);
        let capacity = e.get(flags, HkArrayBase::m_capacityAndFlags);
        e.set(flags, HkArrayBase::m_size, 0);
        if capacity & NOT_OWNED == 0 {
            let data = e.get(flags, HkArrayBase::m_data);
            e.vcall(allocator, 0x10, &args![data, capacity & CAPACITY_MASK]);
        }
        e.set(flags, HkArrayBase::m_data, Ptr::NULL);
        e.set(flags, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
        typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(class)));
        typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(cached)));
    });
}

// Typed from 00dc0460
pub fn writer_destructor(e: &mut Engine, this: Ptr<TagfileWriter>) {
    e.call(0x00dc_03d0, &args![this.at(TagfileWriter::cache)]);
    let records = this.at(TagfileWriter::records);
    let allocator = router_allocator(e, 0xc);
    let capacity = e.get(records, HkArrayBase::m_capacityAndFlags);
    e.set(records, HkArrayBase::m_size, 0);
    if capacity as i32 >= 0 {
        let data = e.get(records, HkArrayBase::m_data);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(0x18)],
        );
    }
    e.set(records, HkArrayBase::m_data, Ptr::NULL);
    e.set(records, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
    let bytes = this.at(TagfileWriter::flag_bytes);
    let allocator = router_allocator(e, 0xc);
    let capacity = e.get(bytes, HkArrayBase::m_capacityAndFlags);
    e.set(bytes, HkArrayBase::m_size, 0);
    if capacity as i32 >= 0 {
        let data = e.get(bytes, HkArrayBase::m_data);
        e.vcall(allocator, 0x10, &args![data, capacity & CAPACITY_MASK]);
    }
    e.set(bytes, HkArrayBase::m_data, Ptr::NULL);
    e.set(bytes, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
    let allocator = router_allocator(e, 0x10);
    typed_call!(
        FAMILY,
        0x00db_e950,
        crate::havok::service_ops::hkbinarytagfilewriter::clear_and_free_returns_owned_slots_only(
            e,
            this.at(TagfileWriter::object_indices).cast(),
            Ptr::new(allocator)
        )
    );
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(
            e,
            this.at(TagfileWriter::classes).cast()
        )
    );
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(
            e,
            this.at(TagfileWriter::strings).cast()
        )
    );
    typed_call!(
        FAMILY,
        0x00d6_0590,
        crate::havok::dispatch_ops::hkoarchive::hk_oarchive_destructor(e, this.cast())
    );
}

// Typed from 00dc05b0
pub fn hk_binary_tagfile_writer_save(
    e: &mut Engine,
    _this: u32,
    object: Ptr,
    stream: Ptr,
    listener: Ptr,
) -> u32 {
    e.with_stack(0x74, |e, block| {
        let writer: Ptr<TagfileWriter> = block.cast();
        e.call(0x00dc_0500, &args![writer, stream, listener])
            .ptr::<TagfileWriter>();
        e.call(WRITE_32, &args![writer, 0xcab0_0d1eu32]);
        e.call(WRITE_32, &args![writer, 0xd011_faceu32]);
        typed_call!(FAMILY,0x00db_e790, crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(e, writer.cast::<()>(), 1, 0i32));
        typed_call!(FAMILY,0x00db_e790, crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(e, writer.cast::<()>(), 0, 0i32));
        typed_call!(FAMILY,0x00db_f450, crate::havok::agent_ops::hkbinarytagfilewriter::an_object_met_twice_is_numbered_and_then_referred_to(e, writer.cast(), object, 0));
        typed_call!(FAMILY,0x00dc_00b0, crate::havok::agent_ops::hkbinarytagfilewriter::writer_write_object(e, writer.cast(), object));
        e.vcall(stream.addr(), 0x14, &args![]);
        typed_call!(FAMILY,0x00dc_0460, crate::havok::agent_ops::hkbinarytagfilewriter::writer_destructor(e, writer.cast()));
    });
    0
}
