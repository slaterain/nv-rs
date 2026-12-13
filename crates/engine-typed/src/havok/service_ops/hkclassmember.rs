use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn type_property(e: &Engine, kind: u32, offset: u32) -> i32 {
    i32::from(e.mem.i16(TYPE_PROPERTIES + kind.wrapping_mul(12) + offset))
}
const TYPE_PROPERTIES: u32 = 0x011b_6ab0;
// Typed from 00d86980
pub fn hk_class_member_get_size_in_bytes(e: &mut Engine, this: Ptr) -> i32 {
    let t = this.addr();
    let kind = u32::from(e.mem.u8(t + 0xc));
    match kind {
        1..=0x12 | 0x14..=0x16 | 0x1a..=0x1e | 0x20 | 0x21 => {
            if typed_call!(
                FAMILY,
                0x00d8_6940,
                crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(
                    e, this
                )
            ) == 0
            {
                type_property(e, kind, 8)
            } else {
                let count = typed_call!(FAMILY,0x00d8_6940, crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(e, this));
                type_property(e, kind, 8).wrapping_mul(count)
            }
        }
        0x18 | 0x1f => {
            let count = if typed_call!(
                FAMILY,
                0x00d8_6940,
                crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(
                    e, this
                )
            ) == 0
            {
                1
            } else {
                typed_call!(FAMILY,0x00d8_6940, crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(e, this))
            };
            let subtype = u32::from(e.mem.u8(t + 0xd));
            type_property(e, subtype, 8).wrapping_mul(count)
        }
        0x19 => {
            if typed_call!(
                FAMILY,
                0x00d8_6940,
                crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(
                    e, this
                )
            ) == 0
            {
                let class = typed_call!(
                    FAMILY,
                    0x00d8_6910,
                    crate::havok::fields::hk_class_member_get_struct_class(e, this)
                );
                typed_call!(
                    FAMILY,
                    0x00d4_70d0,
                    crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
                )
            } else {
                let count = typed_call!(FAMILY,0x00d8_6940, crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(e, this));
                let class = typed_call!(
                    FAMILY,
                    0x00d8_6910,
                    crate::havok::fields::hk_class_member_get_struct_class(e, this)
                );
                let size = typed_call!(
                    FAMILY,
                    0x00d4_70d0,
                    crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
                );
                size.wrapping_mul(count)
            }
        }
        _ => -1,
    }
}

// Typed from 00d86b40
pub fn hk_class_member_get_array_member_size(e: &mut Engine, this: Ptr) -> i32 {
    if typed_call!(
        FAMILY,
        0x00d8_6b30,
        crate::havok::dispatch_ops::hkclassmember::simple_accessors_read_their_fields(e, this)
    ) == 0x18
    {
        return -1;
    }
    if typed_call!(
        FAMILY,
        0x00d8_6b30,
        crate::havok::dispatch_ops::hkclassmember::simple_accessors_read_their_fields(e, this)
    ) == 0x1f
    {
        return -1;
    }
    if typed_call!(
        FAMILY,
        0x00d8_6b30,
        crate::havok::dispatch_ops::hkclassmember::simple_accessors_read_their_fields(e, this)
    ) == 0x19
    {
        let class = typed_call!(
            FAMILY,
            0x00d8_6910,
            crate::havok::fields::hk_class_member_get_struct_class(e, this)
        );
        return typed_call!(
            FAMILY,
            0x00d4_70d0,
            crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
        );
    }
    let subtype = typed_call!(
        FAMILY,
        0x00d8_6b30,
        crate::havok::dispatch_ops::hkclassmember::simple_accessors_read_their_fields(e, this)
    );
    type_property(e, subtype, 8)
}
