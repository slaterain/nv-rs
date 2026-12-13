use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const OBJECT_VALUE: ValueAccessors = ValueAccessors {
    get_type: OBJECT_VALUE_GET_TYPE,
    as_int: OBJECT_VALUE_AS_INT,
    as_real: OBJECT_VALUE_AS_REAL,
    as_object: OBJECT_VALUE_AS_OBJECT,
    as_string: OBJECT_VALUE_AS_STRING,
    as_array: OBJECT_VALUE_AS_ARRAY,
};
fn worth_writing(e: &mut Engine, accessors: &ValueAccessors, value: Ptr) -> u32 {
    let first_type = e.call(accessors.get_type, &args![value]).i32();
    if first_type >= 0x10 {
        return value_array_size(e, accessors, value);
    }
    let second_type = e.call(accessors.get_type, &args![value]).u32();
    if second_type > 0x10 {
        return 0;
    }
    match second_type {
        1 | 2 => u32::from(e.call(accessors.as_int, &args![value]).u32() != 0),
        3 => {
            let real = e.call(accessors.as_real, &args![value]).f32();
            let zero: f32 = e.global(ZERO_FLOAT);
            u32::from(real != zero)
        }
        4 | 6 | 7 => 1,
        8 | 9 => e.with_stack(4, |e, object| {
            let object_ptr = e.call(accessors.as_object, &args![value, object]).u32();
            let null = typed_call!(
                FAMILY,
                0x00db_a980,
                crate::havok::hkdataobject_b::hk_data_object_is_null(e, Ptr::new(object_ptr))
            );
            typed_call!(
                FAMILY,
                0x00db_a7f0,
                crate::havok::hkdataobject_a::hk_data_object_destructor(e, object)
            );
            u32::from(!null)
        }),
        10 => u32::from(e.call(accessors.as_string, &args![value]).u32() != 0),

        0x10 => u32::from(value_array_size(e, accessors, value) != 0),
        _ => 0,
    }
}
const OBJECT_VALUE_AS_ARRAY: u32 = 0x00db_afb0;
const OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;
const OBJECT_VALUE_AS_OBJECT: u32 = 0x00db_a9d0;
const OBJECT_VALUE_AS_REAL: u32 = 0x00db_aa00;
const OBJECT_VALUE_AS_STRING: u32 = 0x00db_a9c0;
const OBJECT_VALUE_GET_TYPE: u32 = 0x00db_a920;
struct ValueAccessors {
    get_type: u32,
    as_int: u32,
    as_real: u32,
    as_object: u32,
    as_string: u32,
    as_array: u32,
}
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn value_array_size(e: &mut Engine, accessors: &ValueAccessors, value: Ptr) -> u32 {
    e.with_stack(4, |e, array| {
        let array_ptr = e.call(accessors.as_array, &args![value, array]).u32();
        let size = typed_call!(
            FAMILY,
            0x00db_ac00,
            crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(array_ptr))
        ) as u32;
        typed_call!(
            FAMILY,
            0x00db_ab70,
            crate::havok::hkdataobject_c::hk_data_array_destructor(e, array)
        );
        size
    })
}
const ARRAY_VALUE: ValueAccessors = ValueAccessors {
    get_type: ARRAY_VALUE_GET_TYPE,
    as_int: ARRAY_VALUE_AS_INT,
    as_real: ARRAY_VALUE_AS_REAL,
    as_object: ARRAY_VALUE_AS_OBJECT,
    as_string: ARRAY_VALUE_AS_STRING,
    as_array: ARRAY_VALUE_AS_ARRAY,
};
const ARRAY_VALUE_AS_ARRAY: u32 = 0x00db_acd0;
const ARRAY_VALUE_AS_INT: u32 = 0x00db_ac90;
const ARRAY_VALUE_AS_OBJECT: u32 = 0x00db_aca0;
const ARRAY_VALUE_AS_REAL: u32 = 0x00db_ac80;
const ARRAY_VALUE_AS_STRING: u32 = 0x00db_ac70;
const ARRAY_VALUE_GET_TYPE: u32 = 0x00db_ac40;
// Typed from 00dbe980
pub fn writer_worth_writing_data_object_value(e: &mut Engine, _this: Ptr, value: Ptr) -> u32 {
    worth_writing(e, &OBJECT_VALUE, value)
}

// Typed from 00dbeab0
pub fn writer_worth_writing_data_array_value(e: &mut Engine, _this: Ptr, value: Ptr) -> u32 {
    worth_writing(e, &ARRAY_VALUE, value)
}
