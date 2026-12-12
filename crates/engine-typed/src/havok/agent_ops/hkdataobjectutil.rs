use super::layouts::{Cloner, Copier, HkArrayBase, HkClassMember, HkMapBase, MemberInfo};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARRAY_VALUE_AS_OBJECT: u32 = 0x00db_aca0;
const NOT_OWNED: u32 = 0x8000_0000;
fn alloc_elements(e: &mut Engine, dest: Ptr<HkArrayBase>, array: Ptr, element_size: u32) {
    let count = typed_call!(
        FAMILY,
        0x00db_ac00,
        crate::havok::hkdataobject_c::hk_data_array_get_size(e, array)
    );
    e.set(dest, HkArrayBase::m_size, count);
    let allocator = router_allocator(e, 0x10);
    let (block, granted) = e.with_stack(4, |e, request| {
        e.mem
            .set_i32(request.addr(), count.wrapping_mul(element_size as i32));
        let block = e.vcall(allocator, 0xc, &args![request]).u32();
        (block, e.mem.i32(request.addr()))
    });
    e.set(dest, HkArrayBase::m_size, granted / element_size as i32);
    e.set(dest, HkArrayBase::m_data, Ptr::new(block));
}
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn copy_native_array_strings(
    e: &mut Engine,
    this: Ptr<Copier>,
    dest: Ptr<HkArrayBase>,
    array: Ptr,
    subtype: u32,
    flag: u32,
    value: u32,
    result: &mut u32,
) {
    let mut index = 0i32;
    if typed_call!(
        FAMILY,
        0x00db_ac00,
        crate::havok::hkdataobject_c::hk_data_array_get_size(e, array)
    ) > 0
    {
        loop {
            if *result != 0 {
                break;
            }
            let data = e.get(dest, HkArrayBase::m_data).addr();
            let target = data.wrapping_add((index as u32).wrapping_mul(4));
            let element = typed_call!(
                FAMILY,
                0x00db_abb0,
                crate::havok::hkdataobject_c::hk_data_array_operator_ov2(
                    e,
                    array,
                    Ptr::new(value),
                    index as u32
                )
            )
            .addr();
            *result = fill_native_simple_member(
                e,
                this,
                &ARRAY_ACCESSORS,
                target,
                subtype,
                Ptr::new(element),
                0,
                flag,
            );
            index += 1;
            if index
                >= typed_call!(
                    FAMILY,
                    0x00db_ac00,
                    crate::havok::hkdataobject_c::hk_data_array_get_size(e, array)
                )
            {
                break;
            }
        }
    }
}
fn native_store(subtype: u32) -> Option<(u32, NativeStore)> {
    Some(match subtype {
        1 => (1, NativeStore::Bool),
        2..=4 => (1, NativeStore::Byte),
        5 | 6 => (2, NativeStore::Word),
        7 | 8 | 0x1e => (4, NativeStore::Dword),
        9 | 10 => (8, NativeStore::Qword),
        0xb => (4, NativeStore::Float),
        0xc | 0xd => (16, NativeStore::Vector),
        0xe => (
            0x30,
            NativeStore::Matrix {
                convert: CONVERT_MATRIX_3,
                floats: 0xc,
            },
        ),
        0xf | 0x10 => (
            0x30,
            NativeStore::Matrix {
                convert: CONVERT_MATRIX_3_B,
                floats: 0xc,
            },
        ),
        0x11 => (0x40, NativeStore::Matrix4),
        0x12 => (
            0x40,
            NativeStore::Matrix {
                convert: CONVERT_MATRIX_4,
                floats: 0x10,
            },
        ),
        0x20 => (2, NativeStore::Half),
        _ => return None,
    })
}
fn router_allocator(e: &mut Engine, field: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + field)
}
fn store_native_element(
    e: &mut Engine,
    store: NativeStore,
    element: u32,
    dest: Ptr<HkArrayBase>,
    index: i32,
    element_size: u32,
) {
    let offset = (index as u32).wrapping_mul(element_size);
    match store {
        NativeStore::Bool => {
            let number = typed_call!(
                FAMILY,
                0x00db_ac90,
                crate::havok::hkdataobject_c::hk_data_array_value_as_int(e, Ptr::new(element))
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem
                .set_u8(data.wrapping_add(offset), u8::from(number != 0));
        }
        NativeStore::Byte => {
            let number = typed_call!(
                FAMILY,
                0x00db_ac90,
                crate::havok::hkdataobject_c::hk_data_array_value_as_int(e, Ptr::new(element))
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem
                .set_u8(data.wrapping_add(offset), number.to_le_bytes()[0]);
        }
        NativeStore::Word => {
            let number = typed_call!(
                FAMILY,
                0x00db_ac90,
                crate::havok::hkdataobject_c::hk_data_array_value_as_int(e, Ptr::new(element))
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem.set_u16(
                data.wrapping_add(offset),
                u16::from_le_bytes([number.to_le_bytes()[0], number.to_le_bytes()[1]]),
            );
        }
        NativeStore::Dword => {
            let number = typed_call!(
                FAMILY,
                0x00db_ac90,
                crate::havok::hkdataobject_c::hk_data_array_value_as_int(e, Ptr::new(element))
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem.set_u32(data.wrapping_add(offset), number);
        }
        NativeStore::Qword => {
            let number = typed_call!(
                FAMILY,
                0x00db_ac90,
                crate::havok::hkdataobject_c::hk_data_array_value_as_int(e, Ptr::new(element))
            ) as i32;
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem.set_i32(data.wrapping_add(offset), number);
            e.mem
                .set_i32(data.wrapping_add(offset).wrapping_add(4), number >> 31);
        }
        NativeStore::Float => {
            let real = typed_call!(
                FAMILY,
                0x00db_ac80,
                crate::havok::hkdataobject_c::hk_data_array_value_as_real(e, Ptr::new(element))
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem.set_f32(data.wrapping_add(offset), x87_quiet(real));
        }
        NativeStore::Half => {
            let real = typed_call!(
                FAMILY,
                0x00db_ac80,
                crate::havok::hkdataobject_c::hk_data_array_value_as_real(e, Ptr::new(element))
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem.set_u16(
                data.wrapping_add(offset),
                u16::try_from(x87_quiet(real).to_bits() >> 16).expect("upper half fits in 16 bits"),
            );
        }
        NativeStore::Vector => {
            let vector = typed_call!(
                FAMILY,
                0x00db_ac50,
                crate::havok::hkdataobject_c::hk_data_array_value_as_vec(
                    e,
                    Ptr::new(element),
                    4u32
                )
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            copy_bytes(e, data.wrapping_add(offset), vector, 16);
        }
        NativeStore::Matrix { convert, floats } => {
            let vector = typed_call!(
                FAMILY,
                0x00db_ac50,
                crate::havok::hkdataobject_c::hk_data_array_value_as_vec(
                    e,
                    Ptr::new(element),
                    floats
                )
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.call(convert, &args![data.wrapping_add(offset), vector]);
        }
        NativeStore::Matrix4 => {
            let vector = typed_call!(
                FAMILY,
                0x00db_ac50,
                crate::havok::hkdataobject_c::hk_data_array_value_as_vec(
                    e,
                    Ptr::new(element),
                    0x10u32
                )
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            typed_call!(
                FAMILY,
                0x00dc_3710,
                crate::havok::dispatch_ops::hkdataobjectutil::a_matrix_copy_moves_64_bytes(
                    e,
                    Ptr::<()>::new(data.wrapping_add(offset)),
                    Ptr::new(vector)
                )
            );
        }
    }
}
const ARRAY_ACCESSORS: SimpleAccessors = SimpleAccessors {
    as_int: ARRAY_VALUE_AS_INT,
    as_real: ARRAY_VALUE_AS_REAL,
    as_vec: ARRAY_VALUE_AS_VEC,
    as_object: ARRAY_VALUE_AS_OBJECT,
    as_string: ARRAY_VALUE_AS_STRING,
};
const ARRAY_VALUE_AS_INT: u32 = 0x00db_ac90;
const ARRAY_VALUE_AS_REAL: u32 = 0x00db_ac80;
const ARRAY_VALUE_AS_VEC: u32 = 0x00db_ac50;
const CONVERT_MATRIX_3: u32 = 0x00c6_cd00;
const CONVERT_MATRIX_3_B: u32 = 0x00c6_cd30;
const CONVERT_MATRIX_4: u32 = 0x00c6_cd60;
fn copy_bytes(e: &mut Engine, destination: u32, source: u32, bytes: u32) {
    let data = e.mem.bytes(source, bytes);
    e.mem.write(destination, &data);
}
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn fill_native_simple_member(
    e: &mut Engine,
    this: Ptr<Copier>,
    accessors: &SimpleAccessors,
    target: u32,
    subtype: u32,
    value: Ptr,
    member_class: u32,
    flag: u32,
) -> u32 {
    match subtype {
        1 => {
            let number = e.call(accessors.as_int, &args![value]).u32();
            e.mem.set_u8(target, u8::from(number != 0));
            0
        }
        2..=4 => {
            let number = e.call(accessors.as_int, &args![value]).u32();
            e.mem.set_u8(target, number.to_le_bytes()[0]);
            0
        }
        5 | 6 => {
            let number = e.call(accessors.as_int, &args![value]).u32();
            e.mem.set_u16(
                target,
                u16::from_le_bytes([number.to_le_bytes()[0], number.to_le_bytes()[1]]),
            );
            0
        }
        7 | 8 | 0x1e => {
            let number = e.call(accessors.as_int, &args![value]).u32();
            e.mem.set_u32(target, number);
            0
        }
        9 | 10 => {
            let number = e.call(accessors.as_int, &args![value]).i32();
            e.mem.set_i32(target, number);
            e.mem.set_i32(target + 4, number >> 31);
            0
        }
        0xb => {
            let real = e.call(accessors.as_real, &args![value]).f32();
            e.mem.set_f32(target, x87_quiet(real));
            0
        }
        0xc | 0xd => {
            let vector = e.call(accessors.as_vec, &args![value, 4u32]).u32();
            copy_bytes(e, target, vector, 16);
            0
        }
        0xe => {
            let vector = e.call(accessors.as_vec, &args![value, 0xcu32]).u32();
            e.call(CONVERT_MATRIX_3, &args![target, vector]);
            0
        }
        0xf | 0x10 => {
            let vector = e.call(accessors.as_vec, &args![value, 0xcu32]).u32();
            e.call(CONVERT_MATRIX_3_B, &args![target, vector]);
            0
        }
        0x11 => {
            let vector = e.call(accessors.as_vec, &args![value, 0x10u32]).u32();
            typed_call!(
                FAMILY,
                0x00dc_3710,
                crate::havok::dispatch_ops::hkdataobjectutil::a_matrix_copy_moves_64_bytes(
                    e,
                    Ptr::new(target),
                    Ptr::new(vector)
                )
            );
            0
        }
        0x12 => {
            let vector = e.call(accessors.as_vec, &args![value, 0x10u32]).u32();
            e.call(CONVERT_MATRIX_4, &args![target, vector]);
            0
        }
        0x14 => {
            if member_class == 0 {
                return 0;
            }
            e.with_stack(0xc, |e, frame| {
                let object = frame.addr();
                let pair = frame.addr() + 4;
                e.call(accessors.as_object, &args![value, object]);
                if typed_call!(
                    FAMILY,
                    0x00db_a980,
                    crate::havok::hkdataobject_b::hk_data_object_is_null(e, Ptr::new(object))
                ) {
                    typed_call!(
                        FAMILY,
                        0x00db_a7f0,
                        crate::havok::hkdataobject_a::hk_data_object_destructor(
                            e,
                            Ptr::new(object)
                        )
                    );
                    return 0;
                }
                e.call(0x00dc_4430, &args![this, pair, object, flag]);
                let native = e.mem.u32(pair);
                if native == 0 {
                    typed_call!(
                        FAMILY,
                        0x00db_a7f0,
                        crate::havok::hkdataobject_a::hk_data_object_destructor(
                            e,
                            Ptr::new(object)
                        )
                    );
                    return 1;
                }
                e.mem.set_u32(target, native);
                typed_call!(
                    FAMILY,
                    0x00db_a7f0,
                    crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(object))
                );
                0
            })
        }
        0x19 => {
            if member_class == 0 {
                return 0;
            }
            e.with_stack(4, |e, object| {
                let converted = e.call(accessors.as_object, &args![value, object]);
                let failed = typed_call!(
                    FAMILY,
                    0x00dc_2d60,
                    crate::havok::agent_ops::hkdataobjectutil::copier_fill_native_members(
                        e,
                        this.cast(),
                        target,
                        converted.ptr::<()>()
                    )
                ) == 1;
                typed_call!(
                    FAMILY,
                    0x00db_a7f0,
                    crate::havok::hkdataobject_a::hk_data_object_destructor(e, object)
                );
                u32::from(failed)
            })
        }
        0x1c => {
            if e.get(this, Copier::flag) != 0 {
                return 1;
            }
            e.with_stack(0xc, |e, frame| {
                let object = frame.addr();
                let pair = frame.addr() + 4;
                e.call(accessors.as_object, &args![value, object]);
                if !typed_call!(
                    FAMILY,
                    0x00db_a980,
                    crate::havok::hkdataobject_b::hk_data_object_is_null(e, Ptr::new(object))
                ) {
                    e.call(0x00dc_4430, &args![this, pair, object, flag]);
                    let native = e.mem.u32(pair);
                    if native == 0 {
                        typed_call!(
                            FAMILY,
                            0x00db_a7f0,
                            crate::havok::hkdataobject_a::hk_data_object_destructor(
                                e,
                                Ptr::new(object)
                            )
                        );
                        return 1;
                    }
                    let class = e.mem.u32(pair + 4);
                    e.mem.set_u32(target, native);
                    e.mem.set_u32(target + 4, class);
                }
                typed_call!(
                    FAMILY,
                    0x00db_a7f0,
                    crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(object))
                );
                0
            })
        }
        0x1d => {
            if e.get(this, Copier::flag) != 0 {
                return 1;
            }
            let mut copy = 0u32;
            if e.call(accessors.as_string, &args![value]).u32() != 0 {
                let string = e.call(accessors.as_string, &args![value]).u32();
                copy = typed_call!(
                    FAMILY,
                    0x00cb_1410,
                    crate::havok::dispatch_ops::hkstring::hk_string_str_dup(e, string)
                );
                push_package_string(e, this, copy);
            }
            e.mem.set_u32(target, copy);
            0
        }
        0x20 => {
            let real = e.call(accessors.as_real, &args![value]).f32();
            e.mem.set_u16(
                target,
                u16::try_from(x87_quiet(real).to_bits() >> 16).expect("upper half fits in 16 bits"),
            );
            0
        }
        0x21 => {
            let mut copy = 0u32;
            if e.call(accessors.as_string, &args![value]).u32() != 0 {
                let string = e.call(accessors.as_string, &args![value]).u32();
                copy = typed_call!(
                    FAMILY,
                    0x00cb_1410,
                    crate::havok::dispatch_ops::hkstring::hk_string_str_dup(e, string)
                );
                push_package_string(e, this, copy);
            }
            e.mem.set_u32(target, copy);
            if e.get(this, Copier::flag) != 0 {
                e.mem.set_u32(target, copy | 1);
            }
            0
        }
        _ => 1,
    }
}
const ARRAY_VALUE_AS_STRING: u32 = 0x00db_ac70;
struct SimpleAccessors {
    as_int: u32,
    as_real: u32,
    as_vec: u32,
    as_object: u32,
    as_string: u32,
}
fn push_package_string(e: &mut Engine, this: Ptr<Copier>, copy: u32) {
    let packfile = e.get(this, Copier::packfile).addr();
    let strings: Ptr<HkArrayBase> = Ptr::new(packfile.wrapping_add(0x34));
    let allocator = router_allocator(e, 0x10);
    let size = e.get(strings, HkArrayBase::m_size);
    let capacity = e.get(strings, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK;
    if size as u32 == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), strings.cast(), 4u32 as i32)
        );
    }
    let size = e.get(strings, HkArrayBase::m_size);
    let data = e.get(strings, HkArrayBase::m_data).addr();
    e.mem
        .set_u32(data.wrapping_add((size as u32).wrapping_mul(4)), copy);
    e.set(strings, HkArrayBase::m_size, size.wrapping_add(1));
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const OBJECT_ACCESSORS: SimpleAccessors = SimpleAccessors {
    as_int: OBJECT_VALUE_AS_INT,
    as_real: OBJECT_VALUE_AS_REAL,
    as_vec: OBJECT_VALUE_AS_VEC,
    as_object: OBJECT_VALUE_AS_OBJECT,
    as_string: OBJECT_VALUE_AS_STRING,
};
const OBJECT_VALUE_AS_OBJECT: u32 = 0x00db_a9d0;
const OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;
const OBJECT_VALUE_AS_REAL: u32 = 0x00db_aa00;
const OBJECT_VALUE_AS_STRING: u32 = 0x00db_a9c0;
const OBJECT_VALUE_AS_VEC: u32 = 0x00db_a9a0;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const POINTER_MAP_INSERT: u32 = 0x00cb_1870;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SMALL_SLOT_SIZE: u32 = 12;
fn next_used_slot(e: &mut Engine, map: Ptr<HkMapBase>, from: i32) -> i32 {
    let last = e.get(map, HkMapBase::m_hashMod);
    let mut index = from;
    if index <= last {
        let table = e.get(map, HkMapBase::m_elem);
        loop {
            let slot = table.wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE));
            if e.mem.u32(slot) != 0xffff_ffff {
                break;
            }
            index += 1;
            if index > last {
                break;
            }
        }
    }
    index
}
const ATTRIBUTE_NAME: u32 = 0x010c_da84;
const MEMBER_INFO_SIZE: u32 = 0x14;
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
    zero_member_infos(e, data, 0, size);
    size
}
fn zero_member_infos(e: &mut Engine, data: u32, from: i32, to: i32) {
    for index in from..to {
        let record = data.wrapping_add((index as u32).wrapping_mul(MEMBER_INFO_SIZE));
        if record != 0 {
            for word in 0..5 {
                e.mem.set_u32(record + 4 * word, 0);
            }
        }
    }
}
const ERROR_REPORTER: u32 = 0x0126_8360;
const MESSAGE_HEAD: u32 = 0x010d_6c48;
const MESSAGE_TAIL: u32 = 0x010d_6c70;
const RESOURCE_SET_ARGUMENT: u32 = 0x00e0_4ee0;
const RESOURCE_SET_REGISTRY: u32 = 0x00e0_4eb0;
const SOURCE_FILE: u32 = 0x010d_6c24;
fn array_reserve(e: &mut Engine, array: Ptr<HkArrayBase>, wanted: i32, element_size: i32) {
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
const OBJECT_CLONE: CloneAccessors = CloneAccessors {
    get_type: OBJECT_VALUE_GET_TYPE,
    as_int: OBJECT_VALUE_AS_INT,
    as_real: OBJECT_VALUE_AS_REAL,
    as_vec: OBJECT_VALUE_AS_VEC,
    as_object: OBJECT_VALUE_AS_OBJECT,
    as_string: OBJECT_VALUE_AS_STRING,
    set_int: OBJECT_VALUE_SET_INT,
    set_real: OBJECT_VALUE_SET_REAL,
    set_vec: OBJECT_VALUE_SET_VEC,
    set_object: OBJECT_VALUE_SET_OBJECT,
    set_string: OBJECT_VALUE_SET_STRING,
};
fn copy_simple_value(
    e: &mut Engine,
    this: Ptr<Cloner>,
    accessors: &CloneAccessors,
    destination_implementation: u32,
    destination_index: u32,
    source: Ptr,
) {
    e.with_stack(0x10, |e, frame| {
        let destination = frame.addr();
        let object_a = frame.addr() + 8;
        let object_b = frame.addr() + 0xc;
        e.mem.set_u32(destination, destination_implementation);
        e.mem.set_u32(destination + 4, destination_index);
        match e.call(accessors.get_type, &args![source]).u32() {
            1 | 2 => {
                let number = e.call(accessors.as_int, &args![source]).u32();
                e.call(accessors.set_int, &args![destination, number]);
            }
            3 => {
                let real = e.call(accessors.as_real, &args![source]).f32();
                e.call(accessors.set_real, &args![destination, x87_quiet(real)]);
            }
            4..=7 => {
                let floats = e
                    .call(accessors.get_type, &args![source])
                    .i32()
                    .wrapping_mul(4)
                    .wrapping_sub(12);
                let vector = e.call(accessors.as_vec, &args![source, floats]).u32();
                e.call(accessors.set_vec, &args![destination, vector, floats]);
            }
            8 | 9 => {
                let object = e.call(accessors.as_object, &args![source, object_a]).u32();
                let copy = typed_call!(
                    FAMILY,
                    0x00dc_5970,
                    crate::havok::agent_ops::hkdataobjectutil::cloner_copy_object(
                        e,
                        this.cast(),
                        Ptr::new(object_b),
                        Ptr::new(object)
                    )
                )
                .cast::<()>();
                e.call(accessors.set_object, &args![destination, copy]);
                typed_call!(
                    FAMILY,
                    0x00db_a7f0,
                    crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(object_b))
                );
                typed_call!(
                    FAMILY,
                    0x00db_a7f0,
                    crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(object_a))
                );
            }
            10 => {
                let string = e.call(accessors.as_string, &args![source]).u32();
                e.call(accessors.set_string, &args![destination, string]);
            }
            _ => {}
        }
    });
}
struct CloneAccessors {
    get_type: u32,
    as_int: u32,
    as_real: u32,
    as_vec: u32,
    as_object: u32,
    as_string: u32,
    set_int: u32,
    set_real: u32,
    set_vec: u32,
    set_object: u32,
    set_string: u32,
}
const OBJECT_VALUE_GET_TYPE: u32 = 0x00db_a920;
const OBJECT_VALUE_SET_INT: u32 = 0x00db_aa30;
const OBJECT_VALUE_SET_OBJECT: u32 = 0x00db_aa50;
const OBJECT_VALUE_SET_REAL: u32 = 0x00db_aab0;
const OBJECT_VALUE_SET_STRING: u32 = 0x00db_ab30;
const OBJECT_VALUE_SET_VEC: u32 = 0x00db_ab10;
// Typed from 00dc1d30
pub fn copier_copy_into_native_array(
    e: &mut Engine,
    this: Ptr<Copier>,
    dest: Ptr<HkArrayBase>,
    member: Ptr<HkClassMember>,
    array: Ptr,
) -> u32 {
    const VALUE: u32 = 0x00;
    const OBJECT_TEMP: u32 = 0x08;
    const PAIR: u32 = 0x10;
    if typed_call!(
        FAMILY,
        0x00db_ac00,
        crate::havok::hkdataobject_c::hk_data_array_get_size(e, array)
    ) == 0
    {
        if e.get(member, HkClassMember::m_type) == 0x16 {
            e.set(dest, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
        }
        return 0;
    }
    e.with_stack(0x20, |e, frame| {
        let f = frame.addr();
        let flag = u32::from((!e.get(member, HkClassMember::m_flags) >> 9) & 1);
        let subtype = u32::from(e.get(member, HkClassMember::m_subtype));
        if subtype > 0x21 {
            return 1;
        }
        let mut result = 0u32;
        let mut element_size = 0i32;
        let add_chunk = match subtype {
            0 => false,
            0x14 | 0x1c => {
                let size = if subtype == 0x14 { 4 } else { 8 };
                alloc_elements(e, dest, array, size);
                element_size = size as i32;
                let count = e.get(dest, HkArrayBase::m_size);
                let data = e.get(dest, HkArrayBase::m_data).addr();
                typed_call!(FAMILY,0x00cb_1280, crate::havok::callback_ops::hkstring::hk_string_mem_set(e, Ptr::new(data), 0u32 as i32, count.wrapping_mul(size as i32) as u32));
                let mut index = 0i32;
                if typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, array)) > 0 {
                    loop {
                        let element = typed_call!(FAMILY,0x00db_abb0, crate::havok::hkdataobject_c::hk_data_array_operator_ov2(e, array, Ptr::new(f + VALUE), index as u32)).addr();
                        typed_call!(FAMILY,0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, Ptr::new(element), Ptr::new(f + OBJECT_TEMP)));
                        if !typed_call!(FAMILY,0x00db_a980, crate::havok::hkdataobject_b::hk_data_object_is_null(e, Ptr::new(f + OBJECT_TEMP))) {
                            e.call(0x00dc_4430, &args![this,
                                Ptr::<()>::new(f + PAIR),
                                Ptr::<()>::new(f + OBJECT_TEMP),
                                flag,]);
                            let native = e.mem.u32(f + PAIR);
                            if native == 0 {
                                result = 1;
                            } else {
                                let data = e.get(dest, HkArrayBase::m_data).addr();
                                let slot = data.wrapping_add((index as u32).wrapping_mul(size));
                                e.mem.set_u32(slot, native);
                                if subtype == 0x1c {
                                    let class = e.mem.u32(f + PAIR + 4);
                                    e.mem.set_u32(slot + 4, class);
                                }
                            }
                        }
                        typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + OBJECT_TEMP)));
                        index += 1;
                        if index >= typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, array)) {
                            break;
                        }
                    }
                }
                true
            }
            0x19 => {
                let first = typed_call!(FAMILY,0x00db_abb0, crate::havok::hkdataobject_c::hk_data_array_operator_ov2(e, array, Ptr::new(f + VALUE), 0u32)).addr();
                let object = typed_call!(FAMILY,0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, Ptr::new(first), Ptr::new(f + OBJECT_TEMP))).addr();
                let class = typed_call!(FAMILY,0x00dc_3a80, crate::havok::agent_ops::hkdataobjectutil::copier_get_member_class_and_check(e, this.cast(), member.cast(), Ptr::new(object)));
                typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + OBJECT_TEMP)));
                if class == 0 {
                    false
                } else {
                    let count = typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, array));
                    e.set(dest, HkArrayBase::m_size, count);
                    let object_size = typed_call!(FAMILY,0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class)));
                    let total = object_size.wrapping_mul(e.get(dest, HkArrayBase::m_size));
                    let allocator = router_allocator(e, 0x10);
                    let block = e.with_stack(4, |e, request| {
                        e.mem.set_i32(request.addr(), total);
                        e.vcall(allocator, 0xc, &args![request]).u32()
                    });
                    e.set(dest, HkArrayBase::m_data, Ptr::new(block));
                    element_size = typed_call!(FAMILY,0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class)));
                    let object_size = typed_call!(FAMILY,0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class)));
                    let count = typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, array));
                    let data = e.get(dest, HkArrayBase::m_data).addr();
                    typed_call!(FAMILY,0x00cb_1280, crate::havok::callback_ops::hkstring::hk_string_mem_set(e, Ptr::new(data), 0u32 as i32, object_size.wrapping_mul(count) as u32));
                    let mut index = 0i32;
                    if typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, array)) > 0 {
                        loop {
                            if result != 0 {
                                break;
                            }
                            let size = typed_call!(FAMILY,0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class)));
                            let data = e.get(dest, HkArrayBase::m_data).addr();
                            let target = data.wrapping_add(size.wrapping_mul(index) as u32);
                            let element = typed_call!(FAMILY,0x00db_abb0, crate::havok::hkdataobject_c::hk_data_array_operator_ov2(e, array, Ptr::new(f + VALUE), index as u32)).addr();
                            let object =
                                typed_call!(FAMILY,0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, Ptr::new(element), Ptr::new(f + OBJECT_TEMP)));
                            result = typed_call!(FAMILY,0x00dc_2d60, crate::havok::agent_ops::hkdataobjectutil::copier_fill_native_members(e, this.cast(), target, Ptr::new(object.addr())));
                            typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + OBJECT_TEMP)));
                            index += 1;
                            if index >= typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, array)) {
                                break;
                            }
                        }
                    }
                    element_size > 0
                }
            }
            0x1d => {
                alloc_elements(e, dest, array, 4);
                copy_native_array_strings(
                    e,
                    this,
                    dest,
                    array,
                    subtype,
                    flag,
                    f + VALUE,
                    &mut result,
                );
                // The exe falls through into the body of subtype 0x21.
                alloc_elements(e, dest, array, 4);
                element_size = 4;
                copy_native_array_strings(
                    e,
                    this,
                    dest,
                    array,
                    subtype,
                    flag,
                    f + VALUE,
                    &mut result,
                );
                true
            }
            0x21 => {
                alloc_elements(e, dest, array, 4);
                element_size = 4;
                copy_native_array_strings(
                    e,
                    this,
                    dest,
                    array,
                    subtype,
                    flag,
                    f + VALUE,
                    &mut result,
                );
                true
            }
            _ => match native_store(subtype) {
                Some((size, store)) => {
                    alloc_elements(e, dest, array, size);
                    element_size = size as i32;
                    let mut index = 0i32;
                    if typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, array)) > 0 {
                        loop {
                            let element = typed_call!(FAMILY,0x00db_abb0, crate::havok::hkdataobject_c::hk_data_array_operator_ov2(e, array, Ptr::new(f + VALUE), index as u32)).addr();
                            store_native_element(e, store, element, dest, index, size);
                            index += 1;
                            if index >= typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, array)) {
                                break;
                            }
                        }
                    }
                    true
                }
                None => return 1,
            },
        };
        if add_chunk {
            let size = e.get(dest, HkArrayBase::m_size);
            let data = e.get(dest, HkArrayBase::m_data).addr();
            let packfile = e.get(this, Copier::packfile);
            typed_call!(FAMILY,0x00dc_3ce0, crate::havok::dispatch_ops::hkdataobjectutil::hk_packfile_data_add_chunk(e, packfile, data, size.wrapping_mul(element_size) as u32, 0x18));
        }
        if e.get(member, HkClassMember::m_type) == 0x16 {
            let size = e.get(dest, HkArrayBase::m_size);
            e.set(dest, HkArrayBase::m_capacityAndFlags, size as u32);
            if e.get(this, Copier::flag) == 0 {
                e.set(
                    dest,
                    HkArrayBase::m_capacityAndFlags,
                    (size as u32) | NOT_OWNED,
                );
            }
        }
        result
    })
}

// Typed from 00dc2d60
pub fn copier_fill_native_members(
    e: &mut Engine,
    this: Ptr<Copier>,
    target: u32,
    object: Ptr,
) -> u32 {
    visit_copier_fill_native_members(e, this, target, object)
}

fn visit_copier_fill_native_members(
    e: &mut Engine,
    this: Ptr<Copier>,
    target: u32,
    object: Ptr,
) -> u32 {
    const CLASS_TEMP: u32 = 0x00;
    const VALUE: u32 = 0x08;
    const ARRAY_TEMP: u32 = 0x10;
    const OBJECT_TEMP: u32 = 0x14;
    const ELEMENT: u32 = 0x18;
    const ELEMENT_2: u32 = 0x20;
    e.with_stack(0x30, |e, frame| {
        let f = frame.addr();
        let mut result = 0u32;
        let class_ret = typed_call!(FAMILY,0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, object, Ptr::new(f + CLASS_TEMP))).addr();
        let class_name = typed_call!(FAMILY,0x00db_a680, crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(class_ret)));
        typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f + CLASS_TEMP)));
        let registry = e.get(this, Copier::registry).addr();
        let mut class = e.vcall(registry, 0x10, &args![class_name]).u32();
        while class != 0 {
            let mut member_number = 0i32;
            if typed_call!(FAMILY,0x00d4_6f70, crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(class))) > 0 {
                loop {
                    let member = typed_call!(FAMILY,0x00d4_6f80, crate::havok::reflection::hk_class_get_declared_member(e, Ptr::new(class), member_number));
                    let member_ptr: Ptr<HkClassMember> = Ptr::new(member);
                    let field =
                        target.wrapping_add(u32::from(e.get(member_ptr, HkClassMember::m_offset)));
                    let name = e.get(member_ptr, HkClassMember::m_name);
                    let member_type = u32::from(e.get(member_ptr, HkClassMember::m_type));
                    if typed_call!(FAMILY,0x00db_a910, crate::havok::hkdataobject_b::hk_data_object_has_member(e, object, name)) == 0 {
                        if member_type == 0x16 {
                            e.mem.set_u32(field + 8, 0x8000_0000);
                        }
                    } else {
                        let value = f + VALUE;
                        typed_call!(FAMILY,0x00db_a870, crate::havok::hkdataobject_a::hk_data_object_operator(e, object, Ptr::new(value), name));
                        let mut array_size =
                            typed_call!(FAMILY,0x00d8_6940, crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(e, Ptr::new(member)));
                        if array_size == 0 {
                            array_size = 1;
                        }
                        let element_size =
                            typed_call!(FAMILY,0x00d8_6980, crate::havok::service_ops::hkclassmember::hk_class_member_get_size_in_bytes(e, Ptr::new(member))) / array_size;
                        let flag = u32::from((!e.get(member_ptr, HkClassMember::m_flags) >> 9) & 1);
                        match member_type {
                            1..=0x12 | 0x19 | 0x1c | 0x1d | 0x1e | 0x20 | 0x21 => {
                                if array_size == 1 {
                                    let member_class =
                                        typed_call!(FAMILY,0x00d8_6920, crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member)));
                                    result = fill_native_simple_member(
                                        e,
                                        this,
                                        &OBJECT_ACCESSORS,
                                        field,
                                        member_type,
                                        Ptr::new(value),
                                        member_class,
                                        flag,
                                    );
                                } else {
                                    typed_call!(FAMILY,0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, Ptr::new(value), Ptr::new(f + ARRAY_TEMP)));
                                    let mut element_number = 0i32;
                                    let mut destination = field;
                                    let mut size =
                                        typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(f + ARRAY_TEMP)));
                                    if size > 0 {
                                        loop {
                                            if result != 0 {
                                                break;
                                            }
                                            let member_class =
                                                typed_call!(FAMILY,0x00d8_6920, crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member)));
                                            let element = typed_call!(FAMILY,0x00db_ab90, crate::havok::hkdataobject_c::hk_data_array_operator(e, Ptr::new(f + ARRAY_TEMP), Ptr::new(f + ELEMENT), element_number as u32)).addr();
                                            let done = fill_native_simple_member(
                                                e,
                                                this,
                                                &ARRAY_ACCESSORS,
                                                destination,
                                                member_type,
                                                Ptr::new(element),
                                                member_class,
                                                flag,
                                            );
                                            element_number += 1;
                                            destination =
                                                destination.wrapping_add(element_size as u32);
                                            result = done;
                                            size = typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(f + ARRAY_TEMP)));
                                            if element_number >= size {
                                                break;
                                            }
                                        }
                                    }
                                    typed_call!(FAMILY,0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(f + ARRAY_TEMP)));
                                }
                            }
                            0x14 => {
                                let subtype =
                                    u32::from(e.get(member_ptr, HkClassMember::m_subtype));
                                if subtype == 2 {
                                    if array_size == 1 {
                                        result = fill_native_simple_member(
                                            e,
                                            this,
                                            &OBJECT_ACCESSORS,
                                            field,
                                            0x1d,
                                            Ptr::new(value),
                                            0,
                                            flag,
                                        );
                                    } else {
                                        typed_call!(FAMILY,0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, Ptr::new(value), Ptr::new(f + ARRAY_TEMP)));
                                        let mut element_number = 0i32;
                                        let mut destination = field;
                                        let size = typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(f + ARRAY_TEMP)));
                                        if size > 0 {
                                            loop {
                                                if result != 0 {
                                                    break;
                                                }
                                                let element = typed_call!(FAMILY,0x00db_ab90, crate::havok::hkdataobject_c::hk_data_array_operator(e, Ptr::new(f + ARRAY_TEMP), Ptr::new(f + ELEMENT), element_number as u32)).addr();
                                                let done = fill_native_simple_member(
                                                    e,
                                                    this,
                                                    &ARRAY_ACCESSORS,
                                                    destination,
                                                    0x1d,
                                                    Ptr::new(element),
                                                    0,
                                                    flag,
                                                );
                                                destination =
                                                    destination.wrapping_add(element_size as u32);
                                                result = done;
                                                element_number += 1;
                                                let size = typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(f + ARRAY_TEMP)));
                                                if element_number >= size {
                                                    break;
                                                }
                                            }
                                        }
                                        typed_call!(FAMILY,0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(f + ARRAY_TEMP)));
                                    }
                                } else if subtype == 0x19 {
                                    if array_size == 1 {
                                        let object_ptr = typed_call!(FAMILY,0x00db_a9d0, crate::havok::hkdataobject_b::hk_data_object_value_as_object(e, Ptr::new(value), Ptr::new(f + OBJECT_TEMP))).addr();
                                        let member_class = typed_call!(FAMILY,0x00dc_3a80, crate::havok::agent_ops::hkdataobjectutil::copier_get_member_class_and_check(e, this.cast(), member_ptr.cast(), Ptr::new(object_ptr)));
                                        result = fill_native_simple_member(
                                            e,
                                            this,
                                            &OBJECT_ACCESSORS,
                                            field,
                                            member_type,
                                            Ptr::new(value),
                                            member_class,
                                            flag,
                                        );
                                        typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + OBJECT_TEMP)));
                                    } else {
                                        typed_call!(FAMILY,0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, Ptr::new(value), Ptr::new(f + ARRAY_TEMP)));
                                        let mut element_number = 0i32;
                                        let mut destination = field;
                                        let size = typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(f + ARRAY_TEMP)));
                                        if size > 0 {
                                            loop {
                                                if result != 0 {
                                                    break;
                                                }
                                                let first = typed_call!(FAMILY,0x00db_ab90, crate::havok::hkdataobject_c::hk_data_array_operator(e, Ptr::new(f + ARRAY_TEMP), Ptr::new(f + ELEMENT), element_number as u32)).addr();
                                                let object_ptr = typed_call!(FAMILY,0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, Ptr::new(first), Ptr::new(f + OBJECT_TEMP))).addr();
                                                let member_class =
                                                    typed_call!(FAMILY,0x00dc_3a80, crate::havok::agent_ops::hkdataobjectutil::copier_get_member_class_and_check(e, this.cast(), member_ptr.cast(), Ptr::new(object_ptr)));
                                                let second = typed_call!(FAMILY,0x00db_ab90, crate::havok::hkdataobject_c::hk_data_array_operator(e, Ptr::new(f + ARRAY_TEMP), Ptr::new(f + ELEMENT_2), element_number as u32)).addr();
                                                result = fill_native_simple_member(
                                                    e,
                                                    this,
                                                    &ARRAY_ACCESSORS,
                                                    destination,
                                                    member_type,
                                                    Ptr::new(second),
                                                    member_class,
                                                    flag,
                                                );
                                                typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + OBJECT_TEMP)));
                                                element_number += 1;
                                                destination =
                                                    destination.wrapping_add(element_size as u32);
                                                let size = typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(f + ARRAY_TEMP)));
                                                if element_number >= size {
                                                    break;
                                                }
                                            }
                                        }
                                        typed_call!(FAMILY,0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(f + ARRAY_TEMP)));
                                    }
                                }
                            }
                            0x16 | 0x1a => {
                                if e.get(this, Copier::flag) != 0 {
                                    let subtype =
                                        u32::from(e.get(member_ptr, HkClassMember::m_subtype));
                                    if member_type == 0x1a || subtype == 0x1c || subtype == 0x1d {
                                        return 1;
                                    }
                                }
                                let array = typed_call!(FAMILY,0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, Ptr::new(value), Ptr::new(f + ARRAY_TEMP))).addr();
                                result = typed_call!(FAMILY,0x00dc_1d30, crate::havok::agent_ops::hkdataobjectutil::copier_copy_into_native_array(e, this.cast(), Ptr::new(field), member_ptr.cast(), Ptr::new(array)));
                                typed_call!(FAMILY,0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(f + ARRAY_TEMP)));
                            }
                            0x18 | 0x1f => {
                                result = e.call(0x00dc_1bf0, &args![field, member_ptr, value, class]).u32();
                            }
                            0x1b => {
                                if e.get(this, Copier::flag) != 0 {
                                    return 1;
                                }
                                typed_call!(FAMILY,0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, Ptr::new(value), Ptr::new(f + ARRAY_TEMP)));
                                let first = typed_call!(FAMILY,0x00db_ab90, crate::havok::hkdataobject_c::hk_data_array_operator(e, Ptr::new(f + ARRAY_TEMP), Ptr::new(f + ELEMENT), 0u32)).addr();
                                let object_ptr = typed_call!(FAMILY,0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, Ptr::new(first), Ptr::new(f + OBJECT_TEMP))).addr();
                                let member_class = typed_call!(FAMILY,0x00dc_3a80, crate::havok::agent_ops::hkdataobjectutil::copier_get_member_class_and_check(e, this.cast(), member_ptr.cast(), Ptr::new(object_ptr)));
                                e.mem.set_u32(field, member_class);
                                typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + OBJECT_TEMP)));
                                let count =
                                    typed_call!(FAMILY,0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(f + ARRAY_TEMP)));
                                e.mem.set_i32(field + 8, count);
                                let class_of_members = e.mem.u32(field);
                                let object_size = typed_call!(FAMILY,0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class_of_members)));
                                let total = e.mem.i32(field + 8).wrapping_mul(object_size);
                                let allocator = router_allocator(e, 0x10);
                                let (block, granted) = e.with_stack(4, |e, request| {
                                    e.mem.set_i32(request.addr(), total);
                                    let block = e.vcall(allocator, 0xc, &args![request]).u32();
                                    (block, e.mem.i32(request.addr()))
                                });
                                e.mem.set_u32(field + 4, block);
                                typed_call!(FAMILY,0x00cb_1280, crate::havok::callback_ops::hkstring::hk_string_mem_set(e, Ptr::new(block), 0u32 as i32, granted as u32));
                                let packfile = e.get(this, Copier::packfile);
                                let chunk_size = e.mem.i32(field + 8).wrapping_mul(object_size);
                                typed_call!(FAMILY,0x00dc_3ce0, crate::havok::dispatch_ops::hkdataobjectutil::hk_packfile_data_add_chunk(e, packfile, block, chunk_size as u32, 6));
                                let mut index = 0i32;
                                let mut offset = 0u32;
                                if e.mem.i32(field + 8) > 0 {
                                    loop {
                                        if result != 0 {
                                            break;
                                        }
                                        let native = e.mem.u32(field + 4).wrapping_add(offset);
                                        let element = typed_call!(FAMILY,0x00db_ab90, crate::havok::hkdataobject_c::hk_data_array_operator(e, Ptr::new(f + ARRAY_TEMP), Ptr::new(f + ELEMENT_2), index as u32)).addr();
                                        let converted = typed_call!(FAMILY,0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, Ptr::new(element), Ptr::new(f + OBJECT_TEMP)));
                                        result = visit_copier_fill_native_members(
                                            e,
                                            this,
                                            native,
                                            converted,
                                        );
                                        typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + OBJECT_TEMP)));
                                        offset = offset.wrapping_add(object_size as u32);
                                        index += 1;
                                        if index >= e.mem.i32(field + 8) {
                                            break;
                                        }
                                    }
                                }
                                typed_call!(FAMILY,0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(f + ARRAY_TEMP)));
                            }
                            _ => return 1,
                        }
                        if result == 1 {
                            return 1;
                        }
                    }
                    member_number += 1;
                    if member_number >= typed_call!(FAMILY,0x00d4_6f70, crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(class)))
                    {
                        break;
                    }
                }
            }
            class = typed_call!(FAMILY,0x00d4_6d50, crate::havok::fields::hk_class_get_parent(e, Ptr::new(class)));
        }
        result
    })
}

// Typed from 00dc32c0
pub fn hk_data_object_util_to_object_with_registry(
    e: &mut Engine,
    object: Ptr,
    registry: Ptr,
    registry_argument: Ptr,
) -> u32 {
    e.with_stack(0x30, |e, block| {
        let copier: Ptr<Copier> = block.cast();
        e.call(0x00dc_4f20, &args![copier, registry, 1])
            .ptr::<Copier>();
        let result = typed_call!(
            FAMILY,
            0x00dc_4710,
            crate::havok::agent_ops::hkdataobjectutil::copier_to_object(
                e,
                copier.cast(),
                object,
                registry_argument
            )
        );
        typed_call!(
            FAMILY,
            0x00dc_43a0,
            crate::havok::agent_ops::hkdataobjectutil::copier_destructor(e, copier.cast())
        );
        result
    })
}

// Typed from 00dc3300
pub fn hk_data_object_util_to_resource_with_registry(
    e: &mut Engine,
    object: Ptr,
    registry: Ptr,
) -> u32 {
    const PAIR: u32 = 0x00;
    const CLASS: u32 = 0x08;
    const KEY: u32 = 0x10;
    const OBJECT_TEMP: u32 = 0x18;
    const CLASS_TEMP: u32 = 0x1c;
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let copier_block = f + 0x40;
        let copier: Ptr<Copier> = Ptr::new(copier_block);
        e.call(0x00dc_4f20, &args![copier, registry, 0])
            .ptr::<Copier>();
        if typed_call!(FAMILY,0x00db_a980, crate::havok::hkdataobject_b::hk_data_object_is_null(e, object)) {
            typed_call!(FAMILY,0x00dc_43a0, crate::havok::agent_ops::hkdataobjectutil::copier_destructor(e, copier.cast()));
            return 0;
        }
        let allocator = router_allocator(e, 0x10);
        let block = e.vcall(allocator, 4, &args![0x64u32]).u32();
        e.mem.set_u16(block + 4, 0x64);
        let package = typed_call!(FAMILY,0x00e0_5700, crate::havok::sdk::hkpackfiledata::hkp_packfile_data_construct(e, Ptr::new(block))).addr();
        let old = e.get(copier, Copier::packfile).addr();
        if old != 0 && old != package {
            e.call(REMOVE_REFERENCE, &args![old]);
        }
        e.set(copier, Copier::packfile, Ptr::new(package));
        e.call(0x00dc_4430, &args![copier, Ptr::<()>::new(f + PAIR), object, 0]);
        let (native, class) = (e.mem.u32(f + PAIR), e.mem.u32(f + PAIR + 4));
        if native == 0 || class == 0 {
            let old = e.get(copier, Copier::packfile).addr();
            if old != 0 {
                e.call(REMOVE_REFERENCE, &args![old]);
            }
            e.set(copier, Copier::packfile, Ptr::NULL);
            typed_call!(FAMILY,0x00dc_43a0, crate::havok::agent_ops::hkdataobjectutil::copier_destructor(e, copier.cast()));
            return 0;
        }
        let class_ret = typed_call!(FAMILY,0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, object, Ptr::new(f + CLASS))).addr();
        let world = typed_call!(FAMILY,0x00db_a6c0, crate::havok::hkdataobject_a::hk_data_class_get_world(e, Ptr::new(class_ret)));
        typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f + CLASS)));
        let objects = copier.at(Copier::objects);
        let mut index = typed_call!(FAMILY,0x00dc_35e0, crate::havok::dispatch_ops::hkdataobjectutil::the_first_used_slot_is_found_from_the_start(e, objects.cast()));
        while index <= e.get(objects, HkMapBase::m_hashMod) {
            let table = e.get(objects, HkMapBase::m_elem);
            let slot = table.wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE));
            let (key_low, key_high) = (e.mem.u32(slot), e.mem.u32(slot + 4));
            e.mem.set_u32(f + KEY, key_low);
            e.mem.set_u32(f + KEY + 4, key_high);
            e.vcall(world, 0x28, &args![f + OBJECT_TEMP, f + KEY]);
            let class_ret = typed_call!(FAMILY,0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, Ptr::new(f + OBJECT_TEMP), Ptr::new(f + CLASS_TEMP))).addr();
            let class_name = typed_call!(FAMILY,0x00db_a680, crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(class_ret)));
            typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f + CLASS_TEMP)));
            let registry = e.get(copier, Copier::registry).addr();
            let hk_class = e.vcall(registry, 0x10, &args![class_name]).u32();
            let table = e.get(objects, HkMapBase::m_elem);
            let native_object = e.mem.u32(
                table
                    .wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE))
                    .wrapping_add(8),
            );
            let package = e.get(copier, Copier::packfile).addr();
            let name = typed_call!(FAMILY,0x00d4_6d40, crate::havok::reflection::hk_class_get_name(e, Ptr::new(hk_class)));
            let allocator = router_allocator(e, 0x10);
            e.call(
                POINTER_MAP_INSERT,
                &args![package.wrapping_add(0x10), allocator, native_object, name],
            );
            typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + OBJECT_TEMP)));
            index = next_used_slot(e, objects, index + 1);
        }
        let package = e.get(copier, Copier::packfile).addr();
        let class_name = typed_call!(FAMILY,0x00d4_6d40, crate::havok::reflection::hk_class_get_name(e, Ptr::new(class)));
        typed_call!(FAMILY,0x00e0_5100, crate::havok::records::set_object_value(e, Ptr::new(package), native, class_name));
        let package = e.get(copier, Copier::packfile).addr();
        e.call(ADD_REFERENCE, &args![package]);
        let old = e.get(copier, Copier::packfile).addr();
        if old != 0 {
            e.call(REMOVE_REFERENCE, &args![old]);
        }
        e.set(copier, Copier::packfile, Ptr::NULL);
        typed_call!(FAMILY,0x00dc_43a0, crate::havok::agent_ops::hkdataobjectutil::copier_destructor(e, copier.cast()));
        package
    })
}

// Typed from 00dc3550
pub fn hk_data_object_util_deep_copy_world(e: &mut Engine, destination: Ptr, source: Ptr) -> u32 {
    e.with_stack(0x20, |e, block| {
        let f = block.addr();
        let cloner: Ptr<Cloner> = block.cast();
        e.set(cloner, Cloner::destination, destination);
        e.set(cloner, Cloner::source, source);
        let objects = cloner.at(Cloner::objects);
        e.set(objects, HkMapBase::m_elem, 0);
        e.set(objects, HkMapBase::m_numElems, 0);
        e.set(objects, HkMapBase::m_hashMod, -1);
        let allocator = router_allocator(e, 0x10);
        typed_call!(FAMILY,0x00dc_3bd0, crate::havok::query_ops::hkdataobjectutil::the_large_map_resizes_by_the_requested_count_ov2(e, objects.cast(), Ptr::new(allocator), 0i32));
        let contents = e.vcall(source.addr(), 0x1c, &args![f + 0x14]).u32();
        typed_call!(FAMILY,0x00dc_5970, crate::havok::agent_ops::hkdataobjectutil::cloner_copy_object(e, cloner.cast(), Ptr::<()>::new(f + 0x18), Ptr::new(contents))).cast::<()>();
        typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + 0x18)));
        typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + 0x14)));
        let allocator = router_allocator(e, 0x10);
        typed_call!(FAMILY,0x00d5_f640, crate::havok::sdk::support_94_frees_the_table_when_it_owns_it::frees_the_table_when_it_owns_it(e, objects.cast(), allocator));
    });
    0
}

// Typed from 00dc3a80
pub fn copier_get_member_class_and_check(
    e: &mut Engine,
    this: Ptr<Copier>,
    member: Ptr<HkClassMember>,
    object: Ptr,
) -> u32 {
    if typed_call!(
        FAMILY,
        0x00db_a980,
        crate::havok::hkdataobject_b::hk_data_object_is_null(e, object)
    ) {
        return 0;
    }
    let member_class = typed_call!(
        FAMILY,
        0x00d8_6920,
        crate::havok::fields::hk_class_member_get_class(e, member.cast())
    );
    e.with_stack(8, |e, frame| {
        let handle = frame.addr();
        let base_out = frame.addr() + 4;
        let class = typed_call!(
            FAMILY,
            0x00db_a850,
            crate::havok::hkdataobject_a::hk_data_object_get_class(e, object, Ptr::new(handle))
        )
        .addr();
        let name = typed_call!(
            FAMILY,
            0x00db_a680,
            crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(class))
        );
        typed_call!(
            FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(handle))
        );
        let registry = e.get(this, Copier::registry).addr();
        let object_class = if name != 0 {
            e.vcall(registry, 0x10, &args![name]).u32()
        } else {
            0
        };
        if member_class == 0 {
            return object_class;
        }
        if object_class == 0 {
            return 0;
        }
        let member_class_name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(member_class))
        );
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                e,
                Ptr::new(member_class_name),
                Ptr::new(name)
            )
        ) as u32
            == 0
        {
            return member_class;
        }
        let is_base = typed_call!(
            FAMILY,
            0x00d4_6d80,
            crate::havok::reflection::is_superclass_of(
                e,
                Ptr::new(member_class),
                Ptr::new(base_out),
                Ptr::new(object_class)
            )
        );
        if e.mem.u8(is_base) != 0 {
            return object_class;
        }
        let attribute = typed_call!(
            FAMILY,
            0x00d8_6960,
            crate::havok::object_ops::hkclassmember::hk_class_member_get_attribute(
                e,
                member.cast(),
                ATTRIBUTE_NAME
            )
        );
        if attribute == 0 {
            return member_class;
        }
        let first = e.mem.u32(attribute);
        let attribute_name = e.mem.u32(first);
        let attribute_class = e.vcall(registry, 0x10, &args![attribute_name]).u32();
        let is_base = typed_call!(
            FAMILY,
            0x00d4_6d80,
            crate::havok::reflection::is_superclass_of(
                e,
                Ptr::new(attribute_class),
                Ptr::new(base_out),
                Ptr::new(object_class)
            )
        );
        if e.mem.u8(is_base) != 0 {
            object_class
        } else {
            attribute_class
        }
    })
}

// Typed from 00dc3d40
pub fn cloner_copy_array(
    e: &mut Engine,
    this: Ptr<Cloner>,
    destination: Ptr,
    source: Ptr,
    count: i32,
) {
    visit_cloner_copy_array(e, this, destination, source, count)
}

fn visit_cloner_copy_array(
    e: &mut Engine,
    this: Ptr<Cloner>,
    destination: Ptr,
    source: Ptr,
    count: i32,
) {
    const VALUE_SOURCE: u32 = 0x00;
    const VALUE_DESTINATION: u32 = 0x08;
    const OBJECT_TEMP: u32 = 0x10;
    const OBJECT_COPY: u32 = 0x14;
    const CLASS: u32 = 0x18;
    const MEMBERS: u32 = 0x20;
    const ARRAY_A: u32 = 0x30;
    const ARRAY_B: u32 = 0x34;
    const ARRAY_C: u32 = 0x38;
    const ARRAY_D: u32 = 0x3c;
    const ARRAY_E: u32 = 0x40;
    const VALUE_A: u32 = 0x48;
    const VALUE_B: u32 = 0x50;
    const VALUE_C: u32 = 0x58;
    const VALUE_X: u32 = 0x60;
    const VALUE_Y: u32 = 0x68;
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let mut lifetime_flag = 0u32;
        match typed_call!(
            FAMILY,
            0x00db_ac10,
            crate::havok::hkdataobject_c::hk_data_array_get_type(e, source)
        ) {
            1 | 2 => {
                for index in 0..count.max(0) {
                    let element = typed_call!(
                        FAMILY,
                        0x00db_abb0,
                        crate::havok::hkdataobject_c::hk_data_array_operator_ov2(
                            e,
                            source,
                            Ptr::new(f + VALUE_SOURCE),
                            index as u32
                        )
                    )
                    .addr();
                    let number = typed_call!(
                        FAMILY,
                        0x00db_ac90,
                        crate::havok::hkdataobject_c::hk_data_array_value_as_int(
                            e,
                            Ptr::new(element)
                        )
                    );
                    let target = typed_call!(
                        FAMILY,
                        0x00db_ab90,
                        crate::havok::hkdataobject_c::hk_data_array_operator(
                            e,
                            destination,
                            Ptr::new(f + VALUE_DESTINATION),
                            index as u32
                        )
                    )
                    .addr();
                    typed_call!(
                        FAMILY,
                        0x00db_ada0,
                        crate::havok::hkdataobject_d::data_array_value_operator_ov3(
                            e,
                            Ptr::new(target),
                            number
                        )
                    );
                }
            }
            3 => {
                for index in 0..count.max(0) {
                    let element = typed_call!(
                        FAMILY,
                        0x00db_abb0,
                        crate::havok::hkdataobject_c::hk_data_array_operator_ov2(
                            e,
                            source,
                            Ptr::new(f + VALUE_SOURCE),
                            index as u32
                        )
                    )
                    .addr();
                    let real = typed_call!(
                        FAMILY,
                        0x00db_ac80,
                        crate::havok::hkdataobject_c::hk_data_array_value_as_real(
                            e,
                            Ptr::new(element)
                        )
                    );
                    let target = typed_call!(
                        FAMILY,
                        0x00db_ab90,
                        crate::havok::hkdataobject_c::hk_data_array_operator(
                            e,
                            destination,
                            Ptr::new(f + VALUE_DESTINATION),
                            index as u32
                        )
                    )
                    .addr();
                    typed_call!(
                        FAMILY,
                        0x00db_ad20,
                        crate::havok::hkdataobject_d::data_array_value_operator_ov2(
                            e,
                            Ptr::new(target),
                            x87_quiet(real)
                        )
                    );
                }
            }
            4..=7 => {
                let floats = (typed_call!(
                    FAMILY,
                    0x00db_ac10,
                    crate::havok::hkdataobject_c::hk_data_array_get_type(e, source)
                ) as i32)
                    .wrapping_mul(4)
                    .wrapping_sub(12);
                for index in 0..count.max(0) {
                    let element = typed_call!(
                        FAMILY,
                        0x00db_abb0,
                        crate::havok::hkdataobject_c::hk_data_array_operator_ov2(
                            e,
                            source,
                            Ptr::new(f + VALUE_SOURCE),
                            index as u32
                        )
                    )
                    .addr();
                    let vector = typed_call!(
                        FAMILY,
                        0x00db_ac50,
                        crate::havok::hkdataobject_c::hk_data_array_value_as_vec(
                            e,
                            Ptr::new(element),
                            floats as u32
                        )
                    );
                    let target = typed_call!(
                        FAMILY,
                        0x00db_ab90,
                        crate::havok::hkdataobject_c::hk_data_array_operator(
                            e,
                            destination,
                            Ptr::new(f + VALUE_DESTINATION),
                            index as u32
                        )
                    )
                    .addr();
                    typed_call!(
                        FAMILY,
                        0x00db_ad60,
                        crate::havok::hkdataobject_d::data_array_value_set_vec(
                            e,
                            Ptr::new(target),
                            vector,
                            floats as u32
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
                        destination,
                        count as u32
                    )
                );
                for index in 0..count.max(0) {
                    let element = typed_call!(
                        FAMILY,
                        0x00db_abb0,
                        crate::havok::hkdataobject_c::hk_data_array_operator_ov2(
                            e,
                            source,
                            Ptr::new(f + VALUE_SOURCE),
                            index as u32
                        )
                    )
                    .addr();
                    let object = typed_call!(
                        FAMILY,
                        0x00db_aca0,
                        crate::havok::hkdataobject_d::data_array_value_as_object(
                            e,
                            Ptr::new(element),
                            Ptr::new(f + OBJECT_TEMP)
                        )
                    )
                    .addr();
                    let copy = typed_call!(
                        FAMILY,
                        0x00dc_5970,
                        crate::havok::agent_ops::hkdataobjectutil::cloner_copy_object(
                            e,
                            this.cast(),
                            Ptr::<()>::new(f + OBJECT_COPY),
                            Ptr::new(object)
                        )
                    )
                    .cast::<()>();
                    let target = typed_call!(
                        FAMILY,
                        0x00db_ab90,
                        crate::havok::hkdataobject_c::hk_data_array_operator(
                            e,
                            destination,
                            Ptr::new(f + VALUE_DESTINATION),
                            index as u32
                        )
                    )
                    .addr();
                    typed_call!(
                        FAMILY,
                        0x00db_ad00,
                        crate::havok::hkdataobject_d::data_array_value_operator(
                            e,
                            Ptr::new(target),
                            copy
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x00db_a7f0,
                        crate::havok::hkdataobject_a::hk_data_object_destructor(
                            e,
                            Ptr::new(f + OBJECT_COPY)
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x00db_a7f0,
                        crate::havok::hkdataobject_a::hk_data_object_destructor(
                            e,
                            Ptr::new(f + OBJECT_TEMP)
                        )
                    );
                }
            }
            9 => {
                typed_call!(
                    FAMILY,
                    0x00db_abe0,
                    crate::havok::hkdataobject_c::hk_data_array_set_size(
                        e,
                        destination,
                        count as u32
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00db_ac20,
                    crate::havok::hkdataobject_c::hk_data_array_get_class(
                        e,
                        source,
                        Ptr::new(f + CLASS)
                    )
                );
                let member_count = typed_call!(
                    FAMILY,
                    0x00db_a730,
                    crate::havok::hkdataobject_a::hk_data_class_get_num_members(
                        e,
                        Ptr::new(f + CLASS)
                    )
                );
                let members: Ptr<HkArrayBase> = Ptr::new(f + MEMBERS);
                let size = member_info_array_new(e, members, member_count);
                let data = e.get(members, HkArrayBase::m_data).addr();
                zero_member_infos(e, data, size, member_count);
                e.set(members, HkArrayBase::m_size, member_count);
                typed_call!(
                    FAMILY,
                    0x00db_aed0,
                    crate::havok::hkdataobject_d::class_get_all_member_info(
                        e,
                        Ptr::new(f + CLASS),
                        members.cast()
                    )
                );
                if member_count > 0 {
                    let mut offset = 0u32;
                    for _ in 0..member_count {
                        let data = e.get(members, HkArrayBase::m_data).addr();
                        let member: Ptr<MemberInfo> = Ptr::new(data.wrapping_add(offset));
                        let type_word = e.get(member, MemberInfo::type_word);
                        if type_word & 0xf != 0 {
                            let name = e.get(member, MemberInfo::name);
                            typed_call!(
                                FAMILY,
                                0x00db_aea0,
                                crate::havok::hkdataobject_d::array_slot_1c_handle(
                                    e,
                                    destination,
                                    Ptr::new(f + ARRAY_A),
                                    name
                                )
                            );
                            typed_call!(
                                FAMILY,
                                0x00db_aea0,
                                crate::havok::hkdataobject_d::array_slot_1c_handle(
                                    e,
                                    source,
                                    Ptr::new(f + ARRAY_B),
                                    name
                                )
                            );
                            if type_word & 0x30 != 0 {
                                for index in 0..count.max(0) {
                                    let sub_count: i32 = if type_word & 0x10 != 0 {
                                        lifetime_flag |= 1;
                                        let element = typed_call!(
                                            FAMILY,
                                            0x00db_ab90,
                                            crate::havok::hkdataobject_c::hk_data_array_operator(
                                                e,
                                                Ptr::new(f + ARRAY_A),
                                                Ptr::new(f + VALUE_A),
                                                index as u32
                                            )
                                        )
                                        .addr();
                                        let array = typed_call!(
                                            FAMILY,
                                            0x00db_acd0,
                                            crate::havok::hkdataobject_d::data_array_value_as_array(
                                                e,
                                                Ptr::new(element),
                                                Ptr::new(f + ARRAY_C)
                                            )
                                        )
                                        .addr();
                                        typed_call!(
                                            FAMILY,
                                            0x00db_ac00,
                                            crate::havok::hkdataobject_c::hk_data_array_get_size(
                                                e,
                                                Ptr::new(array)
                                            )
                                        )
                                    } else {
                                        e.get(member, MemberInfo::tuple_size) as i32
                                    };
                                    if lifetime_flag & 1 != 0 {
                                        lifetime_flag &= !1;
                                        typed_call!(
                                            FAMILY,
                                            0x00db_ab70,
                                            crate::havok::hkdataobject_c::hk_data_array_destructor(
                                                e,
                                                Ptr::new(f + ARRAY_C)
                                            )
                                        );
                                    }
                                    let element = typed_call!(
                                        FAMILY,
                                        0x00db_ab90,
                                        crate::havok::hkdataobject_c::hk_data_array_operator(
                                            e,
                                            Ptr::new(f + ARRAY_A),
                                            Ptr::new(f + VALUE_B),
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
                                            Ptr::new(f + ARRAY_D)
                                        )
                                    );
                                    let element = typed_call!(
                                        FAMILY,
                                        0x00db_ab90,
                                        crate::havok::hkdataobject_c::hk_data_array_operator(
                                            e,
                                            Ptr::new(f + ARRAY_B),
                                            Ptr::new(f + VALUE_C),
                                            index as u32
                                        )
                                    )
                                    .addr();
                                    let source_array = typed_call!(
                                        FAMILY,
                                        0x00db_acd0,
                                        crate::havok::hkdataobject_d::data_array_value_as_array(
                                            e,
                                            Ptr::new(element),
                                            Ptr::new(f + ARRAY_E)
                                        )
                                    )
                                    .addr();
                                    visit_cloner_copy_array(
                                        e,
                                        this,
                                        Ptr::new(f + ARRAY_D),
                                        Ptr::new(source_array),
                                        sub_count,
                                    );
                                    typed_call!(
                                        FAMILY,
                                        0x00db_ab70,
                                        crate::havok::hkdataobject_c::hk_data_array_destructor(
                                            e,
                                            Ptr::new(f + ARRAY_E)
                                        )
                                    );
                                    typed_call!(
                                        FAMILY,
                                        0x00db_ab70,
                                        crate::havok::hkdataobject_c::hk_data_array_destructor(
                                            e,
                                            Ptr::new(f + ARRAY_D)
                                        )
                                    );
                                }
                            } else {
                                for index in 0..count.max(0) {
                                    let target = typed_call!(
                                        FAMILY,
                                        0x00db_ab90,
                                        crate::havok::hkdataobject_c::hk_data_array_operator(
                                            e,
                                            Ptr::new(f + ARRAY_A),
                                            Ptr::new(f + VALUE_X),
                                            index as u32
                                        )
                                    )
                                    .addr();
                                    let element = typed_call!(
                                        FAMILY,
                                        0x00db_ab90,
                                        crate::havok::hkdataobject_c::hk_data_array_operator(
                                            e,
                                            Ptr::new(f + ARRAY_B),
                                            Ptr::new(f + VALUE_Y),
                                            index as u32
                                        )
                                    )
                                    .addr();
                                    let (implementation, element_index) =
                                        (e.mem.u32(target), e.mem.u32(target + 4));
                                    e.call(
                                        0x00dc_37f0,
                                        &args![this, implementation, element_index, element,],
                                    );
                                }
                            }
                            typed_call!(
                                FAMILY,
                                0x00db_ab70,
                                crate::havok::hkdataobject_c::hk_data_array_destructor(
                                    e,
                                    Ptr::new(f + ARRAY_B)
                                )
                            );
                            typed_call!(
                                FAMILY,
                                0x00db_ab70,
                                crate::havok::hkdataobject_c::hk_data_array_destructor(
                                    e,
                                    Ptr::new(f + ARRAY_A)
                                )
                            );
                        }
                        offset = offset.wrapping_add(MEMBER_INFO_SIZE);
                    }
                }
                member_info_array_free(e, members);
                e.set(members, HkArrayBase::m_data, Ptr::NULL);
                e.set(members, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
                typed_call!(
                    FAMILY,
                    0x00db_a660,
                    crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f + CLASS))
                );
            }
            10 => {
                for index in 0..count.max(0) {
                    let element = typed_call!(
                        FAMILY,
                        0x00db_abb0,
                        crate::havok::hkdataobject_c::hk_data_array_operator_ov2(
                            e,
                            source,
                            Ptr::new(f + VALUE_SOURCE),
                            index as u32
                        )
                    )
                    .addr();
                    let string = typed_call!(
                        FAMILY,
                        0x00db_ac70,
                        crate::havok::hkdataobject_c::hk_data_array_value_as_string(
                            e,
                            Ptr::new(element)
                        )
                    );
                    let target = typed_call!(
                        FAMILY,
                        0x00db_ab90,
                        crate::havok::hkdataobject_c::hk_data_array_operator(
                            e,
                            destination,
                            Ptr::new(f + VALUE_DESTINATION),
                            index as u32
                        )
                    )
                    .addr();
                    typed_call!(
                        FAMILY,
                        0x00db_adc0,
                        crate::havok::hkdataobject_d::data_array_value_operator_ov4(
                            e,
                            Ptr::new(target),
                            string
                        )
                    );
                }
            }
            _ => {}
        }
    });
}

// Typed from 00dc4210
pub fn cloner_copy_value(
    e: &mut Engine,
    this: Ptr<Cloner>,
    destination: Ptr,
    source: Ptr,
    member: Ptr<MemberInfo>,
) {
    const VALUE: u32 = 0x00;
    const VALUE_2: u32 = 0x08;
    const CLASS: u32 = 0x10;
    const ARRAY_D: u32 = 0x14;
    const ARRAY_T: u32 = 0x18;
    e.with_stack(0x20, |e, frame| {
        let f = frame.addr();
        let type_word = e.get(member, MemberInfo::type_word);
        let name = e.get(member, MemberInfo::name);
        if type_word & 0x30 != 0 {
            let value = typed_call!(
                FAMILY,
                0x00db_a890,
                crate::havok::hkdataobject_b::hk_data_object_operator_ov2(
                    e,
                    source,
                    Ptr::new(f + VALUE),
                    name
                )
            )
            .addr();
            typed_call!(
                FAMILY,
                0x00db_afb0,
                crate::havok::hkdataobject_d::object_value_as_array(
                    e,
                    Ptr::new(value),
                    Ptr::new(f + ARRAY_T)
                )
            );
            let class = typed_call!(
                FAMILY,
                0x00db_a850,
                crate::havok::hkdataobject_a::hk_data_object_get_class(
                    e,
                    destination,
                    Ptr::new(f + CLASS)
                )
            )
            .addr();
            let world = typed_call!(
                FAMILY,
                0x00db_a6c0,
                crate::havok::hkdataobject_a::hk_data_class_get_world(e, Ptr::new(class))
            );
            let implementation = e.vcall(world, 0x14, &args![destination, member]).u32();
            typed_call!(
                FAMILY,
                0x00db_ab50,
                crate::havok::hkdataobject_c::hk_data_array_constructor(
                    e,
                    Ptr::new(f + ARRAY_D),
                    implementation
                )
            );
            typed_call!(
                FAMILY,
                0x00db_a660,
                crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f + CLASS))
            );
            if type_word & 0x20 != 0 {
                let tuple_size = e.get(member, MemberInfo::tuple_size);
                typed_call!(
                    FAMILY,
                    0x00db_abe0,
                    crate::havok::hkdataobject_c::hk_data_array_set_size(
                        e,
                        Ptr::new(f + ARRAY_D),
                        tuple_size
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00dc_3d40,
                    crate::havok::agent_ops::hkdataobjectutil::cloner_copy_array(
                        e,
                        this.cast(),
                        Ptr::<()>::new(f + ARRAY_D),
                        Ptr::<()>::new(f + ARRAY_T),
                        tuple_size as i32
                    )
                );
            } else {
                let size = typed_call!(
                    FAMILY,
                    0x00db_ac00,
                    crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(f + ARRAY_T))
                );
                typed_call!(
                    FAMILY,
                    0x00db_abe0,
                    crate::havok::hkdataobject_c::hk_data_array_set_size(
                        e,
                        Ptr::new(f + ARRAY_D),
                        size as u32
                    )
                );
                let size = typed_call!(
                    FAMILY,
                    0x00db_ac00,
                    crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(f + ARRAY_T))
                );
                typed_call!(
                    FAMILY,
                    0x00dc_3d40,
                    crate::havok::agent_ops::hkdataobjectutil::cloner_copy_array(
                        e,
                        this.cast(),
                        Ptr::<()>::new(f + ARRAY_D),
                        Ptr::<()>::new(f + ARRAY_T),
                        size
                    )
                );
            }
            typed_call!(
                FAMILY,
                0x00db_ab70,
                crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(f + ARRAY_D))
            );
            typed_call!(
                FAMILY,
                0x00db_ab70,
                crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(f + ARRAY_T))
            );
            return;
        }
        typed_call!(
            FAMILY,
            0x00db_a870,
            crate::havok::hkdataobject_a::hk_data_object_operator(
                e,
                destination,
                Ptr::new(f + VALUE),
                name
            )
        );
        let source_value = typed_call!(
            FAMILY,
            0x00db_a890,
            crate::havok::hkdataobject_b::hk_data_object_operator_ov2(
                e,
                source,
                Ptr::new(f + VALUE_2),
                name
            )
        )
        .addr();
        let (implementation, index) = (e.mem.u32(f + VALUE), e.mem.u32(f + VALUE + 4));
        typed_call!(
            FAMILY,
            0x00dc_5ab0,
            crate::havok::agent_ops::hkdataobjectutil::cloner_copy_simple_value_object_value(
                e,
                this.cast(),
                implementation,
                index,
                Ptr::new(source_value)
            )
        );
    });
}

// Typed from 00dc43a0
pub fn copier_destructor(e: &mut Engine, this: Ptr<Copier>) {
    let in_progress = this.at(Copier::in_progress);
    let allocator = router_allocator(e, 0x10);
    let capacity = e.get(in_progress, HkArrayBase::m_capacityAndFlags);
    e.set(in_progress, HkArrayBase::m_size, 0);
    if capacity as i32 >= 0 {
        let data = e.get(in_progress, HkArrayBase::m_data);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(8)],
        );
    }
    e.set(in_progress, HkArrayBase::m_data, Ptr::NULL);
    e.set(in_progress, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
    let allocator = router_allocator(e, 0x10);
    typed_call!(FAMILY,0x00dc_3b60, crate::havok::query_ops::hkdataobjectutil::the_small_map_inserts_looks_up_clears_and_resizes_ov2(e, this.at(Copier::objects).cast(), Ptr::new(allocator)));
    let allocator = router_allocator(e, 0x10);
    typed_call!(
        FAMILY,
        0x00cb_1a90,
        crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(
            e,
            this.at(Copier::native_references).cast(),
            Ptr::new(allocator)
        )
    );
    let packfile = e.get(this, Copier::packfile);
    if packfile.addr() != 0 {
        e.call(REMOVE_REFERENCE, &args![packfile]);
    }
    e.set(this, Copier::packfile, Ptr::NULL);
    let registry = e.get(this, Copier::registry);
    if registry.addr() != 0 {
        e.call(REMOVE_REFERENCE, &args![registry]);
    }
    e.set(this, Copier::registry, Ptr::NULL);
}

// Typed from 00dc4710
pub fn copier_to_object(
    e: &mut Engine,
    this: Ptr<Copier>,
    object: Ptr,
    registry_argument: Ptr,
) -> u32 {
    const PAIR: u32 = 0x00;
    const CLASS: u32 = 0x08;
    const KEY: u32 = 0x10;
    const OBJECT_TEMP: u32 = 0x18;
    const CLASS_TEMP: u32 = 0x1c;
    const BOOL_OUT: u32 = 0x20;
    const STREAM: u32 = 0x30;
    const BUFFER: u32 = 0x40;
    let allocator = router_allocator(e, 0x10);
    let block = e.vcall(allocator, 4, &args![0x64u32]).u32();
    e.mem.set_u16(block + 4, 0x64);
    let package = typed_call!(
        FAMILY,
        0x00e0_5700,
        crate::havok::sdk::hkpackfiledata::hkp_packfile_data_construct(e, Ptr::new(block))
    )
    .addr();
    let old = e.get(this, Copier::packfile).addr();
    if old != 0 && old != package {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.set(this, Copier::packfile, Ptr::new(package));
    e.with_stack(0x250, |e, frame| {
        let f = frame.addr();
        e.call(0x00dc_4430, &args![this, Ptr::<()>::new(f + PAIR), object, 1]);
        let class_ret = typed_call!(FAMILY,0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, object, Ptr::new(f + CLASS))).addr();
        let world = typed_call!(FAMILY,0x00db_a6c0, crate::havok::hkdataobject_a::hk_data_class_get_world(e, Ptr::new(class_ret)));
        typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f + CLASS)));
        if e.mem.u32(f + PAIR) == 0 {
            let package = e.get(this, Copier::packfile).addr();
            e.mem.set_u32(package + 0x30, 0);
            let package = e.get(this, Copier::packfile).addr();
            if package != 0 {
                e.call(REMOVE_REFERENCE, &args![package]);
            }
            e.set(this, Copier::packfile, Ptr::NULL);
            return 0;
        }
        let objects = this.at(Copier::objects);
        // First every native object's header gets its size and reference count.
        let mut index = next_used_slot(e, objects, 0);
        while index <= e.get(objects, HkMapBase::m_hashMod) {
            let table = e.get(objects, HkMapBase::m_elem);
            let slot = table.wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE));
            let (key_low, key_high) = (e.mem.u32(slot), e.mem.u32(slot + 4));
            e.mem.set_u32(f + KEY, key_low);
            e.mem.set_u32(f + KEY + 4, key_high);
            e.vcall(world, 0x28, &args![f + OBJECT_TEMP, f + KEY]);
            let class_ret = typed_call!(FAMILY,0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, Ptr::new(f + OBJECT_TEMP), Ptr::new(f + CLASS_TEMP))).addr();
            let class_name = typed_call!(FAMILY,0x00db_a680, crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(class_ret)));
            typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f + CLASS_TEMP)));
            let registry = e.get(this, Copier::registry).addr();
            let class = e.vcall(registry, 0x10, &args![class_name]).u32();
            let table = e.get(objects, HkMapBase::m_elem);
            let native = e.mem.u32(
                table
                    .wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE))
                    .wrapping_add(8),
            );
            let references = this.at(Copier::native_references);
            let count = u16::from_le_bytes((typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, references.cast(), native, 0u32))).to_le_bytes()[..2].try_into().unwrap());
            if (count as i16) > 0 {
                let size = typed_call!(FAMILY,0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))) as u32;
                e.mem.set_u16(native + 4, u16::from_le_bytes([size.to_le_bytes()[0],size.to_le_bytes()[1]]));
                e.mem.set_u16(native + 6, count);
            }
            typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + OBJECT_TEMP)));
            index = next_used_slot(e, objects, index + 1);
        }
        // Then every native object is finished.
        let mut index = next_used_slot(e, objects, 0);
        while index <= e.get(objects, HkMapBase::m_hashMod) {
            let table = e.get(objects, HkMapBase::m_elem);
            let slot = table.wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE));
            let (key_low, key_high) = (e.mem.u32(slot), e.mem.u32(slot + 4));
            e.mem.set_u32(f + KEY, key_low);
            e.mem.set_u32(f + KEY + 4, key_high);
            e.vcall(world, 0x28, &args![f + OBJECT_TEMP, f + KEY]);
            let class_ret = typed_call!(FAMILY,0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, Ptr::new(f + OBJECT_TEMP), Ptr::new(f + CLASS_TEMP))).addr();
            let class_name = typed_call!(FAMILY,0x00db_a680, crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(class_ret)));
            typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f + CLASS_TEMP)));
            let registry = e.get(this, Copier::registry).addr();
            let class = e.vcall(registry, 0x10, &args![class_name]).u32();
            let table = e.get(objects, HkMapBase::m_elem);
            let native = e.mem.u32(
                table
                    .wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE))
                    .wrapping_add(8),
            );
            let name = typed_call!(FAMILY,0x00d4_6d40, crate::havok::reflection::hk_class_get_name(e, Ptr::new(class)));
            let finished = e
                .vcall(registry_argument.addr(), 0x10, &args![native, name])
                .u32();
            let has_vtable = typed_call!(FAMILY,0x00d4_70f0, crate::havok::reflection::hk_class_has_vtable(e, Ptr::new(class), Ptr::new(f + BOOL_OUT)));
            if e.mem.u8(has_vtable) != 0 && finished == 0 {
                typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(f + STREAM), f + BUFFER, 0x200u32));
                let name = typed_call!(FAMILY,0x00d4_6d40, crate::havok::reflection::hk_class_get_name(e, Ptr::new(class)));
                let first = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(f + STREAM), Ptr::new(MESSAGE_HEAD))).addr();
                let second = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(first), Ptr::new(name))).addr();
                typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(second), Ptr::new(MESSAGE_TAIL)));
                let reporter = e.global::<u32>(ERROR_REPORTER);
                e.vcall(
                    reporter,
                    0xc,
                    &args![1u32, 0x7c30_3834u32, f + BUFFER, SOURCE_FILE, 0x133u32],
                );
                typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(f + STREAM)));
            }
            typed_call!(FAMILY,0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + OBJECT_TEMP)));
            index = next_used_slot(e, objects, index + 1);
        }
        let allocator = router_allocator(e, 0x10);
        let resource_block = e.vcall(allocator, 4, &args![0x18u32]).u32();
        e.mem.set_u16(resource_block + 4, 0x18);
        let resource = typed_call!(FAMILY,0x00e0_4f10, crate::havok::object_ops::hkobjectresource::constructor_takes_the_pair_and_references_the_registry_objects(e, Ptr::new(resource_block), Ptr::new(f + PAIR))).addr();
        let registry = e.get(this, Copier::registry);
        e.call(RESOURCE_SET_REGISTRY, &args![resource, registry]);
        e.call(RESOURCE_SET_ARGUMENT, &args![resource, registry_argument]);
        let package = e.get(this, Copier::packfile).addr();
        e.mem.set_u32(package + 0x30, 0);
        e.mem.set_u32(package + 0x38, 0);
        e.mem.set_u32(package + 0x44, 0);
        let package = e.get(this, Copier::packfile).addr();
        if package != 0 {
            e.call(REMOVE_REFERENCE, &args![package]);
        }
        e.set(this, Copier::packfile, Ptr::NULL);
        resource
    })
}

// Typed from 00dc5440
pub fn cloner_find_dest_class(e: &mut Engine, this: Ptr<Cloner>, name: u32) -> u32 {
    visit_cloner_find_dest_class(e, this, name)
}

fn visit_cloner_find_dest_class(e: &mut Engine, this: Ptr<Cloner>, name: u32) -> u32 {
    let destination = e.get(this, Cloner::destination).addr();
    let source = e.get(this, Cloner::source).addr();
    let existing = e.vcall(destination, 0x24, &args![name]).u32();
    if existing != 0 {
        return existing;
    }
    const CLASS_TEMP: u32 = 0x10;
    const PARENT: u32 = 0x14;
    const PARENT_2: u32 = 0x18;
    const MEMBER: u32 = 0x1c;
    e.with_stack(0x40, |e, frame| {
        let f = frame.addr();
        let records: Ptr<HkArrayBase> = Ptr::new(f);
        e.set(records, HkArrayBase::m_data, Ptr::NULL);
        e.set(records, HkArrayBase::m_size, 0);
        e.set(records, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
        // hkArray::reserve(10) of 0x18-byte records.
        let allocator = router_allocator(e, 0xc);
        let capacity = (e.get(records, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK) as i32;
        if capacity < 10 {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if doubled > 10 { doubled } else { 10 };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    records.cast(),
                    wanted,
                    0x18i32
                )
            );
        }
        // The classes the destination lacks, from `name` upwards.
        let mut current = name;
        while current != 0 {
            if e.vcall(destination, 0x24, &args![current]).u32() != 0 {
                break;
            }
            let source_class = e.vcall(source, 0x24, &args![current]).u32();
            typed_call!(
                FAMILY,
                0x00db_a650,
                crate::havok::hkdataobject_a::hk_data_class_constructor(
                    e,
                    Ptr::new(f + CLASS_TEMP),
                    source_class
                )
            );
            let allocator = router_allocator(e, 0xc);
            let size = e.get(records, HkArrayBase::m_size);
            let capacity = e.get(records, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK;
            if size as u32 == capacity {
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        Ptr::new(allocator),
                        records.cast(),
                        0x18u32 as i32
                    )
                );
            }
            let size = e.get(records, HkArrayBase::m_size);
            let data = e.get(records, HkArrayBase::m_data).addr();
            let record = data.wrapping_add((size as u32).wrapping_mul(0x18));
            if record != 0 {
                e.mem.set_u32(record + 0xc, 0);
                e.mem.set_u32(record + 0x10, 0);
                e.mem.set_u32(record + 0x14, NOT_OWNED);
            }
            let size = e.get(records, HkArrayBase::m_size);
            let data = e.get(records, HkArrayBase::m_data).addr();
            let record = data.wrapping_add((size as u32).wrapping_mul(0x18));
            e.set(records, HkArrayBase::m_size, size.wrapping_add(1));
            typed_call!(
                FAMILY,
                0x00db_afe0,
                crate::havok::hkdataobject_d::class_get_cinfo(
                    e,
                    Ptr::new(f + CLASS_TEMP),
                    Ptr::new(record)
                )
            );
            let parent = typed_call!(
                FAMILY,
                0x00db_a6a0,
                crate::havok::hkdataobject_a::hk_data_class_get_parent(
                    e,
                    Ptr::new(f + CLASS_TEMP),
                    Ptr::new(f + PARENT)
                )
            )
            .addr();
            let mut next_name = 0u32;
            if !typed_call!(
                FAMILY,
                0x00db_a670,
                crate::havok::hkdataobject_a::hk_data_class_is_null(e, Ptr::new(parent))
            ) {
                let parent_2 = typed_call!(
                    FAMILY,
                    0x00db_a6a0,
                    crate::havok::hkdataobject_a::hk_data_class_get_parent(
                        e,
                        Ptr::new(f + CLASS_TEMP),
                        Ptr::new(f + PARENT_2)
                    )
                )
                .addr();
                next_name = typed_call!(
                    FAMILY,
                    0x00db_a680,
                    crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(parent_2))
                );
                typed_call!(
                    FAMILY,
                    0x00db_a660,
                    crate::havok::hkdataobject_a::hk_data_class_destructor(
                        e,
                        Ptr::new(f + PARENT_2)
                    )
                );
            }
            typed_call!(
                FAMILY,
                0x00db_a660,
                crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f + PARENT))
            );
            typed_call!(
                FAMILY,
                0x00db_a660,
                crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f + CLASS_TEMP))
            );
            current = next_name;
        }
        // Parent first.
        let mut index = e.get(records, HkArrayBase::m_size).wrapping_sub(1);
        while index >= 0 {
            let data = e.get(records, HkArrayBase::m_data).addr();
            let record = data.wrapping_add((index as u32).wrapping_mul(0x18));
            e.vcall(destination, 0xc, &args![record]);
            index -= 1;
        }
        // The classes of the source class's members.
        let source_class = e.vcall(source, 0x24, &args![name]).u32();
        let mut member_number = 0i32;
        if e.vcall(source_class, 0x24, &args![]).i32() > 0 {
            loop {
                for word in 0..5 {
                    e.mem.set_u32(f + MEMBER + 4 * word, 0);
                }
                e.vcall(source_class, 0x28, &args![member_number, f + MEMBER]);
                let member_class = e.mem.u32(f + MEMBER + 0xc);
                if member_class != 0 {
                    let member_class_name = e.vcall(member_class, 8, &args![]).u32();
                    visit_cloner_find_dest_class(e, this, member_class_name);
                }
                member_number += 1;
                if member_number >= e.vcall(source_class, 0x24, &args![]).i32() {
                    break;
                }
            }
        }
        let result = e.vcall(destination, 0x24, &args![name]).u32();
        // The records' member arrays, then the record array.
        let allocator = router_allocator(e, 0xc);
        let count = e.get(records, HkArrayBase::m_size);
        if count > 0 {
            let mut offset = 0u32;
            for _ in 0..count {
                let member_allocator = router_allocator(e, 0x10);
                let data = e.get(records, HkArrayBase::m_data).addr();
                let record = data.wrapping_add(offset);
                let capacity = e.mem.u32(record + 0x14);
                e.mem.set_u32(record + 0x10, 0);
                if capacity as i32 >= 0 {
                    let members = e.mem.u32(record + 0xc);
                    e.vcall(
                        member_allocator,
                        0x10,
                        &args![members, (capacity & CAPACITY_MASK) << 4],
                    );
                }
                e.mem.set_u32(record + 0xc, 0);
                e.mem.set_u32(record + 0x14, NOT_OWNED);
                offset = offset.wrapping_add(0x18);
            }
        }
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
        result
    })
}

// Typed from 00dc56f0
pub fn cloner_get_class_member_infos(
    e: &mut Engine,
    this: Ptr<Cloner>,
    out: Ptr<HkArrayBase>,
    destination_class: Ptr,
    source_class: Ptr,
) {
    e.with_stack(0xc, |e, block| {
        let source_members: Ptr<HkArrayBase> = block.cast();
        e.set(source_members, HkArrayBase::m_data, Ptr::NULL);
        e.set(source_members, HkArrayBase::m_size, 0);
        e.set(source_members, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
        let source_count = typed_call!(
            FAMILY,
            0x00db_a730,
            crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, source_class)
        );
        array_reserve(e, source_members, source_count, MEMBER_INFO_SIZE as i32);
        let size = e.get(source_members, HkArrayBase::m_size);
        let data = e.get(source_members, HkArrayBase::m_data).addr();
        zero_member_infos(e, data, size, source_count);
        e.set(source_members, HkArrayBase::m_size, source_count);
        typed_call!(
            FAMILY,
            0x00db_aed0,
            crate::havok::hkdataobject_d::class_get_all_member_info(
                e,
                source_class,
                source_members.cast()
            )
        );
        let destination_count = typed_call!(
            FAMILY,
            0x00db_a730,
            crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, destination_class)
        );
        array_reserve(e, out, destination_count, MEMBER_INFO_SIZE as i32);
        let size = e.get(out, HkArrayBase::m_size);
        let data = e.get(out, HkArrayBase::m_data).addr();
        zero_member_infos(e, data, size, destination_count);
        e.set(out, HkArrayBase::m_size, destination_count);
        typed_call!(
            FAMILY,
            0x00db_aed0,
            crate::havok::hkdataobject_d::class_get_all_member_info(
                e,
                destination_class,
                out.cast()
            )
        );
        let mut index = 0i32;
        let mut offset = 0u32;
        if typed_call!(
            FAMILY,
            0x00db_a730,
            crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, source_class)
        ) > 0
        {
            loop {
                let source_data = e.get(source_members, HkArrayBase::m_data).addr();
                let source_member_class = e
                    .mem
                    .u32(source_data.wrapping_add(offset).wrapping_add(0xc));
                if source_member_class != 0 {
                    let data = e.get(out, HkArrayBase::m_data).addr();
                    let record = data.wrapping_add(offset);
                    if e.mem.u32(record + 0xc) == 0 {
                        let class_name = e.vcall(source_member_class, 8, &args![]).u32();
                        let found = typed_call!(
                            FAMILY,
                            0x00dc_5440,
                            crate::havok::agent_ops::hkdataobjectutil::cloner_find_dest_class(
                                e,
                                this.cast(),
                                class_name
                            )
                        );
                        e.mem.set_u32(record + 0xc, found);
                    }
                }
                index += 1;
                offset = offset.wrapping_add(MEMBER_INFO_SIZE);
                if index
                    >= typed_call!(
                        FAMILY,
                        0x00db_a730,
                        crate::havok::hkdataobject_a::hk_data_class_get_num_members(
                            e,
                            source_class
                        )
                    )
                {
                    break;
                }
            }
        }
        member_info_array_free(e, source_members);
    });
}

// Typed from 00dc58a0
pub fn cloner_copy_object_members(
    e: &mut Engine,
    this: Ptr<Cloner>,
    destination: Ptr,
    source: Ptr,
) {
    e.with_stack(0x14, |e, frame| {
        let destination_class = frame.addr();
        let source_class = frame.addr() + 4;
        let records: Ptr<HkArrayBase> = Ptr::new(frame.addr() + 8);
        typed_call!(
            FAMILY,
            0x00db_a850,
            crate::havok::hkdataobject_a::hk_data_object_get_class(
                e,
                destination,
                Ptr::new(destination_class)
            )
        );
        e.set(records, HkArrayBase::m_data, Ptr::NULL);
        e.set(records, HkArrayBase::m_size, 0);
        e.set(records, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
        let source_ret = typed_call!(
            FAMILY,
            0x00db_a850,
            crate::havok::hkdataobject_a::hk_data_object_get_class(
                e,
                source,
                Ptr::new(source_class)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x00dc_56f0,
            crate::havok::agent_ops::hkdataobjectutil::cloner_get_class_member_infos(
                e,
                this.cast(),
                records.cast(),
                Ptr::new(destination_class),
                Ptr::new(source_ret)
            )
        );
        typed_call!(
            FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(source_class))
        );
        let mut index = 0i32;
        let mut offset = 0u32;
        if e.get(records, HkArrayBase::m_size) > 0 {
            loop {
                let data = e.get(records, HkArrayBase::m_data).addr();
                typed_call!(
                    FAMILY,
                    0x00dc_4210,
                    crate::havok::agent_ops::hkdataobjectutil::cloner_copy_value(
                        e,
                        this.cast(),
                        destination,
                        source,
                        Ptr::<()>::new(data.wrapping_add(offset)).cast()
                    )
                );
                index += 1;
                offset = offset.wrapping_add(MEMBER_INFO_SIZE);
                if index >= e.get(records, HkArrayBase::m_size) {
                    break;
                }
            }
        }
        member_info_array_free(e, records);
        e.set(records, HkArrayBase::m_data, Ptr::NULL);
        e.set(records, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
        typed_call!(
            FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(destination_class))
        );
    });
}

// Typed from 00dc5970
pub fn cloner_copy_object(e: &mut Engine, this: Ptr<Cloner>, out: Ptr, source: Ptr) -> Ptr {
    if typed_call!(
        FAMILY,
        0x00db_a980,
        crate::havok::hkdataobject_b::hk_data_object_is_null(e, source)
    ) {
        typed_call!(
            FAMILY,
            0x00db_a760,
            crate::havok::hkdataobject_a::hk_data_object_constructor(e, out, 0u32)
        );
        return out;
    }
    const HANDLE: u32 = 0x00;
    const STORED: u32 = 0x08;
    const CLASS: u32 = 0x10;
    const NEW_CLASS: u32 = 0x14;
    const NEW_OBJECT: u32 = 0x18;
    const NEW_HANDLE: u32 = 0x1c;
    const SOURCE_HANDLE: u32 = 0x24;
    e.with_stack(0x30, |e, frame| {
        let f = frame.addr();
        let handle = typed_call!(
            FAMILY,
            0x00db_a810,
            crate::havok::hkdataobject_a::hk_data_object_get_handle(
                e,
                source,
                Ptr::new(f + HANDLE)
            )
        )
        .addr();
        let (low, high) = (e.mem.u32(handle), e.mem.u32(handle + 4));
        let objects = this.at(Cloner::objects);
        let destination = e.get(this, Cloner::destination).addr();
        if typed_call!(
            FAMILY,
            0x00dc_3b90,
            crate::havok::query_ops::hkdataobjectutil::hk_map_base_get(
                e,
                objects.cast(),
                low,
                high,
                Ptr::<()>::new(f + STORED)
            )
        ) == 0
        {
            e.vcall(destination, 0x28, &args![out, f + STORED]);
            return out;
        }
        let class_ret = typed_call!(
            FAMILY,
            0x00db_a850,
            crate::havok::hkdataobject_a::hk_data_object_get_class(e, source, Ptr::new(f + CLASS))
        )
        .addr();
        let class_name = typed_call!(
            FAMILY,
            0x00db_a680,
            crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(class_ret))
        );
        let destination_class = typed_call!(
            FAMILY,
            0x00dc_5440,
            crate::havok::agent_ops::hkdataobjectutil::cloner_find_dest_class(
                e,
                this.cast(),
                class_name
            )
        );
        typed_call!(
            FAMILY,
            0x00db_a650,
            crate::havok::hkdataobject_a::hk_data_class_constructor(
                e,
                Ptr::new(f + NEW_CLASS),
                destination_class
            )
        );
        typed_call!(
            FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f + CLASS))
        );
        let implementation = e.vcall(destination, 0x10, &args![f + NEW_CLASS]).u32();
        typed_call!(
            FAMILY,
            0x00db_a760,
            crate::havok::hkdataobject_a::hk_data_object_constructor(
                e,
                Ptr::new(f + NEW_OBJECT),
                implementation
            )
        );
        let new_handle = typed_call!(
            FAMILY,
            0x00db_a810,
            crate::havok::hkdataobject_a::hk_data_object_get_handle(
                e,
                Ptr::new(f + NEW_OBJECT),
                Ptr::new(f + NEW_HANDLE)
            )
        )
        .addr();
        let (new_low, new_high) = (e.mem.u32(new_handle), e.mem.u32(new_handle + 4));
        let source_handle = typed_call!(
            FAMILY,
            0x00db_a810,
            crate::havok::hkdataobject_a::hk_data_object_get_handle(
                e,
                source,
                Ptr::new(f + SOURCE_HANDLE)
            )
        )
        .addr();
        let (key_low, key_high) = (e.mem.u32(source_handle), e.mem.u32(source_handle + 4));
        let allocator = router_allocator(e, 0x10);
        typed_call!(
            FAMILY,
            0x00dc_3740,
            crate::havok::link_ops::hkdataobjectutil::the_large_map_holds_two_value_words(
                e,
                objects.cast(),
                Ptr::new(allocator),
                key_low,
                key_high,
                new_low,
                new_high
            )
        );
        typed_call!(
            FAMILY,
            0x00dc_58a0,
            crate::havok::agent_ops::hkdataobjectutil::cloner_copy_object_members(
                e,
                this.cast(),
                Ptr::<()>::new(f + NEW_OBJECT),
                source
            )
        );
        typed_call!(
            FAMILY,
            0x00db_a780,
            crate::havok::hkdataobject_a::hk_data_object_constructor_ov2(
                e,
                out,
                Ptr::new(f + NEW_OBJECT)
            )
        );
        typed_call!(
            FAMILY,
            0x00db_a7f0,
            crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(f + NEW_OBJECT))
        );
        typed_call!(
            FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(f + NEW_CLASS))
        );
        out
    })
}

// Typed from 00dc5ab0
pub fn cloner_copy_simple_value_object_value(
    e: &mut Engine,
    this: Ptr<Cloner>,
    destination_implementation: u32,
    destination_index: u32,
    source: Ptr,
) {
    copy_simple_value(
        e,
        this,
        &OBJECT_CLONE,
        destination_implementation,
        destination_index,
        source,
    );
}

#[derive(Clone, Copy)]
enum NativeStore {
    Bool,
    Byte,
    Word,
    Dword,
    Qword,
    Float,
    Half,
    Vector,
    Matrix { convert: u32, floats: u32 },
    Matrix4,
}
