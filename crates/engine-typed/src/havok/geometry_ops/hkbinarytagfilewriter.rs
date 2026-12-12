use super::layouts::{MemberInfo, TagfileWriter};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const WRITE_ARRAY_FLOAT_32: u32 = 0x00d6_0b00;
const WRITE_FLOAT_32: u32 = 0x00d6_09c0;
// Typed from 00dbfef0
pub fn writer_write_binary_value(
    e: &mut Engine,
    this: Ptr<TagfileWriter>,
    value: Ptr,
    member: Ptr<MemberInfo>,
) {
    e.with_stack(0xc, |e, frame| {
        let array_temp = frame.addr();
        let class_temp = frame.addr() + 4;
        let object_temp = frame.addr() + 8;
        if typed_call!(
            FAMILY,
            0x00db_a920,
            crate::havok::hkdataobject_b::hk_data_object_value_get_type(e, value)
        ) & 0x20
            != 0
        {
            typed_call!(
                FAMILY,
                0x00db_afb0,
                crate::havok::hkdataobject_d::object_value_as_array(e, value, Ptr::new(array_temp))
            );
            let size = typed_call!(
                FAMILY,
                0x00db_ac00,
                crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(array_temp))
            );
            e.call(0x00db_f930, &args![this, array_temp, size]);
            typed_call!(
                FAMILY,
                0x00db_ab70,
                crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(array_temp))
            );
            return;
        }
        if typed_call!(
            FAMILY,
            0x00db_a920,
            crate::havok::hkdataobject_b::hk_data_object_value_get_type(e, value)
        ) & 0x10
            != 0
        {
            typed_call!(
                FAMILY,
                0x00db_afb0,
                crate::havok::hkdataobject_d::object_value_as_array(e, value, Ptr::new(array_temp))
            );
            let size = typed_call!(
                FAMILY,
                0x00db_ac00,
                crate::havok::hkdataobject_c::hk_data_array_get_size(e, Ptr::new(array_temp))
            );
            typed_call!(
                FAMILY,
                0x00db_e790,
                crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(
                    e,
                    this.cast::<()>(),
                    size as u32,
                    size >> 31i32
                )
            );
            if typed_call!(
                FAMILY,
                0x00db_ac10,
                crate::havok::hkdataobject_c::hk_data_array_get_type(e, Ptr::new(array_temp))
            ) == 9
                && e.get(member, MemberInfo::class) == 0
            {
                typed_call!(
                    FAMILY,
                    0x00db_ac20,
                    crate::havok::hkdataobject_c::hk_data_array_get_class(
                        e,
                        Ptr::new(array_temp),
                        Ptr::new(class_temp)
                    )
                );
                let name = typed_call!(
                    FAMILY,
                    0x00db_a680,
                    crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(class_temp))
                );
                let classes = this.at(TagfileWriter::classes).addr();
                let number = typed_call!(
                    FAMILY,
                    0x00d8_7800,
                    crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
                        e,
                        Ptr::new(classes),
                        Ptr::new(name),
                        0u32
                    )
                ) as i32;
                typed_call!(
                    FAMILY,
                    0x00db_e790,
                    crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(
                        e,
                        this.cast::<()>(),
                        number as u32,
                        number >> 31i32
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00db_a660,
                    crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(class_temp))
                );
            }
            e.call(0x00db_f930, &args![this, array_temp, size]);
            typed_call!(
                FAMILY,
                0x00db_ab70,
                crate::havok::hkdataobject_c::hk_data_array_destructor(e, Ptr::new(array_temp))
            );
            return;
        }
        match typed_call!(
            FAMILY,
            0x00db_a920,
            crate::havok::hkdataobject_b::hk_data_object_value_get_type(e, value)
        ) {
            1 => {
                let number = typed_call!(
                    FAMILY,
                    0x00db_a990,
                    crate::havok::hkdataobject_b::hk_data_object_value_as_int(e, value)
                );
                typed_call!(
                    FAMILY,
                    0x00d6_05d0,
                    crate::havok::callback_ops::hkoarchive::writes_the_low_byte(
                        e,
                        this.cast(),
                        number.to_le_bytes()[0]
                    ); words this, number
                );
            }
            2 => {
                let number = typed_call!(
                    FAMILY,
                    0x00db_a990,
                    crate::havok::hkdataobject_b::hk_data_object_value_as_int(e, value)
                ) as i32;
                typed_call!(
                    FAMILY,
                    0x00db_e790,
                    crate::havok::callback_ops::hkbinarytagfilewriter::varint_bytes(
                        e,
                        this.cast::<()>(),
                        number as u32,
                        number >> 31i32
                    )
                );
            }
            3 => {
                let real = typed_call!(
                    FAMILY,
                    0x00db_aa00,
                    crate::havok::hkdataobject_b::hk_data_object_value_as_real(e, value)
                );
                e.call(WRITE_FLOAT_32, &args![this, x87_quiet(real)]);
            }
            4 | 6 | 7 => {
                let floats = (typed_call!(
                    FAMILY,
                    0x00db_a920,
                    crate::havok::hkdataobject_b::hk_data_object_value_get_type(e, value)
                ) as i32)
                    .wrapping_mul(4)
                    .wrapping_sub(12);
                let vector = typed_call!(
                    FAMILY,
                    0x00db_a9a0,
                    crate::havok::hkdataobject_b::hk_data_object_value_as_vec(
                        e,
                        value,
                        floats as u32
                    )
                );
                e.call(WRITE_ARRAY_FLOAT_32, &args![this, vector, floats]);
            }
            8 | 9 => {
                let object: Ptr = typed_call!(
                    FAMILY,
                    0x00db_a9d0,
                    crate::havok::hkdataobject_b::hk_data_object_value_as_object(
                        e,
                        value,
                        Ptr::new(object_temp)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00dc_00b0,
                    crate::havok::agent_ops::hkbinarytagfilewriter::writer_write_object(
                        e,
                        this.cast(),
                        object
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00db_a7f0,
                    crate::havok::hkdataobject_a::hk_data_object_destructor(
                        e,
                        Ptr::new(object_temp)
                    )
                );
            }
            10 => {
                let string = typed_call!(
                    FAMILY,
                    0x00db_a9c0,
                    crate::havok::hkdataobject_b::hk_data_object_value_as_string(e, value)
                );
                typed_call!(
                    FAMILY,
                    0x00db_ed30,
                    crate::havok::link_ops::hkbinarytagfilewriter::writer_write_string(
                        e,
                        this.cast(),
                        string
                    )
                );
            }
            _ => {}
        }
    });
}
