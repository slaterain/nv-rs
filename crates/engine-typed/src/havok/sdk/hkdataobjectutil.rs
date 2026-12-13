use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEMBER_TYPE_TABLE: u32 = 0x010d_6b98;
// Typed from 00dc1c50
pub fn hk_data_object_util_get_type_from_member_type(
    e: &mut Engine,
    member_type: u32,
    subtype: u32,
    class: Ptr,
    array: u32,
) -> u32 {
    let (kind, sub) = if member_type == 0x18 || member_type == 0x1f {
        (subtype, 0)
    } else {
        (member_type, subtype)
    };
    let mut result: u32 = e.global(MEMBER_TYPE_TABLE.wrapping_add(kind.wrapping_mul(4)));
    if result == 0x10 && sub <= 0x21 {
        if sub == 4 {
            result = 0x11;
        } else if sub == 0x19 {
            let mut plain = true;
            let mut index = 0i32;
            let mut count = typed_call!(
                FAMILY,
                0x00d4_6f00,
                crate::havok::reflection::hk_class_get_num_members(e, class)
            );
            if count > 0 {
                loop {
                    let member = typed_call!(
                        FAMILY,
                        0x00d4_6f20,
                        crate::havok::reflection::hk_class_get_member(e, class, index)
                    );
                    let member_kind = u32::from(e.mem.u8(member + 0xc));
                    if member_kind == 0x16 || (member_kind > 0x19 && member_kind <= 0x1b) {
                        plain = false;
                        break;
                    }
                    index += 1;
                    count = typed_call!(
                        FAMILY,
                        0x00d4_6f00,
                        crate::havok::reflection::hk_class_get_num_members(e, class)
                    );
                    if index >= count {
                        break;
                    }
                }
            }
            result = u32::from(plain) + 0x18;
        } else {
            let value: u32 = e.global(MEMBER_TYPE_TABLE.wrapping_add(sub.wrapping_mul(4)));
            result = value | 0x10;
        }
    }
    if array != 0 {
        result |= 0x20;
    }
    result
}
