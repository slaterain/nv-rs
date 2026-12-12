use super::layouts::HkClassMember;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00dc1bf0
pub fn assign_enumerated_member(
    e: &mut Engine,
    target: u32,
    member: Ptr<HkClassMember>,
    value: Ptr,
    _unused_4: u32,
) -> u32 {
    let kind = e.get(member, HkClassMember::m_type);
    if kind == 0x18 || kind == 0x1f {
        if e.get(member, HkClassMember::m_enum) != 0 {
            let number = typed_call!(
                FAMILY,
                0x00db_a990,
                crate::havok::hkdataobject_b::hk_data_object_value_as_int(e, value)
            );
            typed_call!(FAMILY,0x00d8_6bc0, crate::havok::object_ops::support_96_the_member_is_passed_to_the_size_function::the_member_is_passed_to_the_size_function(e, member.addr(), target, number));
        }
        return 0;
    }
    1
}
