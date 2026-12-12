use super::layouts::{HkArrayBase, MemberInfo, TagfileWriter};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const MEMBER_INFO_SIZE: u32 = 0x14;
const NOT_OWNED: u32 = 0x8000_0000;
fn array_ensure_capacity(e: &mut Engine, array: Ptr<HkArrayBase>, wanted: i32, element_size: i32) {
    let allocator = router_allocator(e, 0xc);
    let capacity = (e.get(array, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                array.cast(),
                new_capacity,
                element_size
            )
        );
    }
}
fn flag_byte_count(count: i32) -> i32 {
    let rounded = count.wrapping_add(7) & !7;
    rounded.wrapping_add((rounded >> 31) & 7) >> 3
}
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
fn router_allocator(e: &mut Engine, field: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + field)
}
// Typed from 00dbf930
pub fn writer_write_array_items(e: &mut Engine, this: Ptr<TagfileWriter>, array: Ptr, count: i32) {
    visit_writer_write_array_items(e, this, array, count)
}

fn visit_writer_write_array_items(
    e: &mut Engine,
    this: Ptr<TagfileWriter>,
    array: Ptr,
    count: i32,
) {
    const ARRAY_TEMP: u32 = 0x00;
    const VALUE: u32 = 0x08;
    const OBJECT_TEMP: u32 = 0x18;
    const CLASS: u32 = 0x1c;
    const MEMBERS: u32 = 0x20;
    const FLAGS: u32 = 0x30;
    const BYTES: u32 = 0x40;
    e.with_stack(0x60, |e, frame| {
        let frame = frame.addr();
        if typed_call!(FAMILY,0x00db_ac10, crate::havok::hkdataobject_c::hk_data_array_get_type(e, array)) & 0x20 != 0 {
            for index in 0..count.max(0) {
                let element = typed_call!(FAMILY,0x00db_abb0, crate::havok::hkdataobject_c::hk_data_array_operator_ov2(e, array, Ptr::new(frame + VALUE), index as u32)).addr();
                typed_call!(FAMILY,0x00db_acd0, crate::havok::hkdataobject_d::data_array_value_as_array(e, Ptr::new(element), Ptr::new(frame + ARRAY_TEMP)));
                let size = typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(frame + ARRAY_TEMP)));
                visit_writer_write_array_items(e, this, Ptr::new(frame + ARRAY_TEMP), size);
                typed_call!(FAMILY,0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(frame + ARRAY_TEMP)));
            }
            return;
        }
        let kind = typed_call!(FAMILY,0x00db_ac10, crate::havok::hkdataobject_c::hk_data_array_get_type(e, array));
        if kind > 10 {
            return;
        }
        match kind {
            1 => {
                for index in 0..count.max(0) {
                    let element = typed_call!(FAMILY,0x00db_abb0, crate::havok::hkdataobject_c::hk_data_array_operator_ov2(e, array, Ptr::new(frame + VALUE), index as u32)).addr();
                    let number = typed_call!(FAMILY,0x00db_ac90, crate::havok::hkdataobject_c::hk_data_array_value_as_int(e, Ptr::new(element)));
                    typed_call!(FAMILY,0x00d6_05d0, crate::havok::callback_ops::hkoarchive::writes_the_low_byte(e, this.cast(), number.to_le_bytes()[0]));
                }
            }
            2 => {
                for index in 0..count.max(0) {
                    let element = typed_call!(FAMILY,0x00db_abb0, crate::havok::hkdataobject_c::hk_data_array_operator_ov2(e, array, Ptr::new(frame + VALUE), index as u32)).addr();
                    let number = typed_call!(FAMILY,0x00db_ac90, crate::havok::hkdataobject_c::hk_data_array_value_as_int(e, Ptr::new(element))) as i32;
                    typed_call!(FAMILY,0x00db_e790, crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(e, this.cast(), number as u32, number >> 31));
                }
            }
            3 => {
                for index in 0..count.max(0) {
                    let element = typed_call!(FAMILY,0x00db_abb0, crate::havok::hkdataobject_c::hk_data_array_operator_ov2(e, array, Ptr::new(frame + VALUE), index as u32)).addr();
                    let real = typed_call!(FAMILY,0x00db_ac80, crate::havok::hkdataobject_c::hk_data_array_value_as_real(e, Ptr::new(element)));
                    typed_call!(FAMILY,0x00d6_09c0, crate::havok::request_ops::hkoarchive::hk_oarchive_write_float32(e, this.cast(), x87_quiet(real).to_bits()));
                }
            }
            4 => {
                let mut width = 3i32;
                for index in 0..count.max(0) {
                    let element = typed_call!(FAMILY,0x00db_abb0, crate::havok::hkdataobject_c::hk_data_array_operator_ov2(e, array, Ptr::new(frame + VALUE), index as u32)).addr();
                    let vector = typed_call!(FAMILY,0x00db_ac50, crate::havok::hkdataobject_c::hk_data_array_value_as_vec(e, Ptr::new(element), 4u32));
                    // FLDZ / FCOMP: anything but an exact zero (a NaN included) counts.
                    if e.mem.f32(vector + 0xc) != 0.0 {
                        width = 4;
                        break;
                    }
                }
                typed_call!(FAMILY,0x00db_e790, crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(e, this.cast(), width as u32, width >> 31));
                for index in 0..count.max(0) {
                    let element = typed_call!(FAMILY,0x00db_abb0, crate::havok::hkdataobject_c::hk_data_array_operator_ov2(e, array, Ptr::new(frame + VALUE), index as u32)).addr();
                    let vector = typed_call!(FAMILY,0x00db_ac50, crate::havok::hkdataobject_c::hk_data_array_value_as_vec(e, Ptr::new(element), 4u32));
                    typed_call!(FAMILY,0x00d6_0b00, crate::havok::forward_ops::hkoarchive::hk_oarchive_write_array_float32(e, this.cast(), Ptr::new(vector), width));
                }
            }
            6 | 7 => {
                let floats = (typed_call!(FAMILY,0x00db_ac10, crate::havok::hkdataobject_c::hk_data_array_get_type(e, array)) as i32)
                    .wrapping_mul(4)
                    .wrapping_sub(12);
                for index in 0..count.max(0) {
                    let element = typed_call!(FAMILY,0x00db_abb0, crate::havok::hkdataobject_c::hk_data_array_operator_ov2(e, array, Ptr::new(frame + VALUE), index as u32)).addr();
                    let vector = typed_call!(FAMILY,0x00db_ac50, crate::havok::hkdataobject_c::hk_data_array_value_as_vec(e, Ptr::new(element), floats as u32));
                    typed_call!(FAMILY,0x00d6_0b00, crate::havok::forward_ops::hkoarchive::hk_oarchive_write_array_float32(e, this.cast(), Ptr::new(vector), floats));
                }
            }
            8 => {
                for index in 0..count.max(0) {
                    let element = typed_call!(FAMILY,0x00db_abb0, crate::havok::hkdataobject_c::hk_data_array_operator_ov2(e, array, Ptr::new(frame + VALUE), index as u32)).addr();
                    let object: Ptr = typed_call!(FAMILY,0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, Ptr::new(element), Ptr::new(frame + OBJECT_TEMP)));
                    typed_call!(FAMILY,0x00dc_00b0, crate::havok::agent_ops::hkbinarytagfilewriter::writer_write_object(e, this.cast(), object.cast()));
                    typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(frame + OBJECT_TEMP)));
                }
            }
            9 => {
                let class = frame + CLASS;
                let class_ptr = typed_call!(FAMILY,0x00db_ac20, crate::havok::hkdataobject_c::hk_data_array_get_class(e, array, Ptr::new(class))).addr();
                let member_count = typed_call!(FAMILY,0x00db_a730, crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, Ptr::new(class_ptr)));
                typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(class)));
                let members: Ptr<HkArrayBase> = Ptr::new(frame + MEMBERS);
                member_info_array_new(e, members, member_count);
                let class_ptr = typed_call!(FAMILY,0x00db_ac20, crate::havok::hkdataobject_c::hk_data_array_get_class(e, array, Ptr::new(class))).addr();
                typed_call!(FAMILY,0x00db_aed0, crate::havok::hkdataobject_d::class_get_all_member_info(e, Ptr::new(class_ptr), members.cast()));
                typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(class)));
                let flags: Ptr<HkArrayBase> = Ptr::new(frame + FLAGS);
                e.call(0x00db_ef20, &args![flags, member_count])
                    .ptr::<HkArrayBase>();
                // The members that hold something in some element are flagged.
                let mut member_offset = 0u32;
                for member_number in 0..member_count.max(0) {
                    let data = e.get(members, HkArrayBase::m_data).addr();
                    let member: Ptr<MemberInfo> = Ptr::new(data.wrapping_add(member_offset));
                    if e.get(member, MemberInfo::type_word) != 0 {
                        let name = e.get(member, MemberInfo::name);
                        typed_call!(FAMILY,0x00db_aea0, crate::havok::hkdataobject_d::array_slot_1c_handle(e, array, Ptr::new(frame + ARRAY_TEMP), name));
                        let mut index = 0i32;
                        let mut size = typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(frame + ARRAY_TEMP)));
                        while index < size {
                            let element = typed_call!(FAMILY,0x00db_ab90, crate::havok::hkdataobject_c::hk_data_array_operator(e, Ptr::new(frame + ARRAY_TEMP), Ptr::new(frame + VALUE), index as u32)).addr();
                            let worth = typed_call!(FAMILY,0x00db_eab0, crate::havok::streaming_ops::hkbinarytagfilewriter::writer_worth_writing_data_array_value(e, this.cast(), Ptr::new(element)));
                            if worth != 0 {
                                let flag_data = e.get(flags, HkArrayBase::m_data).addr();
                                e.mem
                                    .set_u8(flag_data.wrapping_add(member_number as u32), 1);
                                break;
                            }
                            index += 1;
                            size = typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(frame + ARRAY_TEMP)));
                        }
                        typed_call!(FAMILY,0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(frame + ARRAY_TEMP)));
                    }
                    member_offset = member_offset.wrapping_add(MEMBER_INFO_SIZE);
                }
                // The flags go out as raw bytes.
                let bytes: Ptr<HkArrayBase> = Ptr::new(frame + BYTES);
                e.set(bytes, HkArrayBase::m_data, Ptr::NULL);
                e.set(bytes, HkArrayBase::m_size, 0);
                e.set(bytes, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
                let byte_count = flag_byte_count(e.get(flags, HkArrayBase::m_size));
                array_ensure_capacity(e, bytes, byte_count, 1);
                let data = e.get(bytes, HkArrayBase::m_data).addr();
                e.set(bytes, HkArrayBase::m_size, byte_count);
                typed_call!(FAMILY,0x00db_f0d0, crate::havok::dispatch_ops::hkbinarytagfilewriter::writer_member_write_flags_to_bytes(e, flags.cast(), data));
                typed_call!(FAMILY,0x00d6_07b0, crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_raw(e, this.cast(), Ptr::new(data), byte_count as u32));
                let allocator = router_allocator(e, 0xc);
                let capacity = e.get(bytes, HkArrayBase::m_capacityAndFlags);
                e.set(bytes, HkArrayBase::m_size, 0);
                if capacity as i32 >= 0 {
                    let data = e.get(bytes, HkArrayBase::m_data);
                    e.vcall(allocator, 0x10, &args![data, capacity & CAPACITY_MASK]);
                }
                // The arrays of the flagged members follow.
                let mut member_offset = 0u32;
                for member_number in 0..member_count.max(0) {
                    let flag_data = e.get(flags, HkArrayBase::m_data).addr();
                    if e.mem.u8(flag_data.wrapping_add(member_number as u32)) != 0 {
                        let data = e.get(members, HkArrayBase::m_data).addr();
                        let name = e.mem.u32(data.wrapping_add(member_offset));
                        typed_call!(FAMILY,0x00db_aea0, crate::havok::hkdataobject_d::array_slot_1c_handle(e, array, Ptr::new(frame + ARRAY_TEMP), name));
                        visit_writer_write_array_items(e, this, Ptr::new(frame + ARRAY_TEMP), count);
                        typed_call!(FAMILY,0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(frame + ARRAY_TEMP)));
                    }
                    member_offset = member_offset.wrapping_add(MEMBER_INFO_SIZE);
                }
                // The flag array and the member records go back to the allocator.
                let allocator = router_allocator(e, 0xc);
                let capacity = e.get(flags, HkArrayBase::m_capacityAndFlags);
                e.set(flags, HkArrayBase::m_size, 0);
                if capacity as i32 >= 0 {
                    let data = e.get(flags, HkArrayBase::m_data);
                    e.vcall(allocator, 0x10, &args![data, capacity & CAPACITY_MASK]);
                }
                e.set(flags, HkArrayBase::m_data, Ptr::NULL);
                e.set(flags, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
                member_info_array_free(e, members);
            }
            10 => {
                for index in 0..count.max(0) {
                    let element = typed_call!(FAMILY,0x00db_abb0, crate::havok::hkdataobject_c::hk_data_array_operator_ov2(e, array, Ptr::new(frame + VALUE), index as u32)).addr();
                    let string = typed_call!(FAMILY,0x00db_ac70, crate::havok::hkdataobject_c::hk_data_array_value_as_string(e, Ptr::new(element)));
                    typed_call!(FAMILY,0x00db_ed30, crate::havok::link_ops::hkbinarytagfilewriter::writer_write_string(e, this.cast(), string));
                }
            }
            _ => {}
        }
    });
}
