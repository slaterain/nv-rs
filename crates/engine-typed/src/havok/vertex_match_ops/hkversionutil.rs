use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn struct_class_matches(e: &mut Engine, member: Ptr) -> bool {
    let struct_class = typed_call!(
        FAMILY,
        0x00d8_6910,
        crate::havok::fields::hk_class_member_get_struct_class(e, member)
    );
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(struct_class))
    );
    let record_name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(COMPARED_CLASS))
    );
    typed_call!(
        FAMILY,
        0x00cb_0fa0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
            e,
            Ptr::new(record_name),
            Ptr::new(name)
        )
    ) as u32
        == 0
}
const COMPARED_CLASS: u32 = 0x0126_8748;
// Typed from 00dc1100
pub fn packfile_object_copier_are_members_compatible(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
) -> u32 {
    let first_type = e.mem.u8(first.addr() + 0xc);
    let second_type = e.mem.u8(second.addr() + 0xc);
    let types_alike = first_type == second_type || (first_type == 0x1a && second_type == 0x16);
    let wide_pair = first_type == 0x1d && second_type == 0x21;
    let mut struct_by_type = false;
    if first_type == 0x1c
        && second_type == 0x14
        && e.mem.u8(second.addr() + 0xd) == 0x19
        && typed_call!(
            FAMILY,
            0x00d8_6920,
            crate::havok::fields::hk_class_member_get_class(e, second)
        ) != 0
    {
        struct_by_type = struct_class_matches(e, second);
    }
    let first_sub = e.mem.u8(first.addr() + 0xd);
    let second_sub = e.mem.u8(second.addr() + 0xd);
    let subtypes_alike = first_sub == second_sub || (first_sub == 0x1d && second_sub == 0x21);
    let mut struct_by_subtype = false;
    if first_sub == 0x1c
        && second_sub == 0x14
        && typed_call!(
            FAMILY,
            0x00d8_6920,
            crate::havok::fields::hk_class_member_get_class(e, second)
        ) != 0
    {
        struct_by_subtype = struct_class_matches(e, second);
    }
    let copier_says = typed_call!(
        FAMILY,
        0x00e0_32d0,
        crate::havok::scalar::are_members_compatible(e, this, first, second)
    );
    u32::from(
        copier_says != 0
            || wide_pair
            || struct_by_type
            || (types_alike && (subtypes_alike || struct_by_subtype)),
    )
}
