use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
fn map_insert(e: &mut Engine, map: u32, class: u32, bits: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.call(MAP_INSERT, &args![map, allocator, class, bits]);
}
const MAP_INSERT: u32 = 0x00cb_1870;
const CLASS_RECORD_CLASS: u32 = 0x0126_ed90;
const NAME_HAS_VTABLE: u32 = 0x010e_a4cc;
const NAME_NUM_IMPLEMENTED_INTERFACES: u32 = 0x010e_5210;
const MEMBER_RECORD_CLASS: u32 = 0x0126_ca58;
const NAME_CONSTRAINT_INSTANCE: u32 = 0x010d_27bc;
// Typed from 00e04af0
pub fn walk_members(e: &mut Engine, class: u32, map: u32, flag: u32, callback: u32) {
    visit_walk_members(e, class, map, flag, callback)
}

fn visit_walk_members(e: &mut Engine, class: u32, map: u32, flag: u32, callback: u32) {
    let mut class = class;
    let mut bits = e.call(MAP_GET_WITH_DEFAULT, &args![map, class, 0u32]).u32();
    if flag & bits != 0 {
        return;
    }
    loop {
        map_insert(e, map, class, bits | flag);
        let mut index = 0i32;
        if typed_call!(
            FAMILY,
            0x00d4_6f70,
            crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(class))
        ) > 0
        {
            loop {
                let member = typed_call!(
                    FAMILY,
                    0x00d4_6f80,
                    crate::havok::reflection::hk_class_get_declared_member(
                        e,
                        Ptr::new(class),
                        index
                    )
                );
                let member_class = typed_call!(
                    FAMILY,
                    0x00d8_6920,
                    crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
                );
                if member_class != 0 {
                    visit_walk_members(e, member_class, map, flag, callback);
                }
                e.call(callback, &args![member]);
                index = index.wrapping_add(1);
                if index
                    >= typed_call!(
                        FAMILY,
                        0x00d4_6f70,
                        crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(class))
                    )
                {
                    break;
                }
            }
        }
        if typed_call!(
            FAMILY,
            0x00d4_6d60,
            crate::havok::fields::hk_class_get_parent_ov2(e, Ptr::new(class))
        ) == 0
        {
            return;
        }
        class = typed_call!(
            FAMILY,
            0x00d4_6d60,
            crate::havok::fields::hk_class_get_parent_ov2(e, Ptr::new(class))
        );
        bits = e.call(MAP_GET_WITH_DEFAULT, &args![map, class, 0u32]).u32();
        if flag & bits != 0 {
            return;
        }
    }
}

// Typed from 00e04bb0
pub fn update_class_version1_inplace(e: &mut Engine, class: u32, map: u32) {
    visit_update_class_version1_inplace(e, class, map)
}

fn visit_update_class_version1_inplace(e: &mut Engine, class: u32, map: u32) {
    let mut class = class;
    let mut bits = e.call(MAP_GET_WITH_DEFAULT, &args![map, class, 0u32]).u32();
    while bits & 1 == 0 {
        map_insert(e, map, class, bits | 1);
        let has_vtable = typed_call!(
            FAMILY,
            0x00d4_6fe0,
            crate::havok::reflection::hk_class_get_member_by_name(
                e,
                Ptr::new(CLASS_RECORD_CLASS),
                NAME_HAS_VTABLE
            )
        );
        let offset = u32::from(e.mem.u16(has_vtable + 0x12));
        let mut top = class;
        if typed_call!(
            FAMILY,
            0x00d4_6d60,
            crate::havok::fields::hk_class_get_parent_ov2(e, Ptr::new(class))
        ) != 0
        {
            loop {
                e.mem.set_u32(top.wrapping_add(offset), 0);
                top = typed_call!(
                    FAMILY,
                    0x00d4_6d60,
                    crate::havok::fields::hk_class_get_parent_ov2(e, Ptr::new(top))
                );
                if typed_call!(
                    FAMILY,
                    0x00d4_6d60,
                    crate::havok::fields::hk_class_get_parent_ov2(e, Ptr::new(top))
                ) == 0
                {
                    break;
                }
            }
        }
        if e.mem.u8(top.wrapping_add(offset)) != 0 {
            let interfaces = typed_call!(
                FAMILY,
                0x00d4_6fe0,
                crate::havok::reflection::hk_class_get_member_by_name(
                    e,
                    Ptr::new(CLASS_RECORD_CLASS),
                    NAME_NUM_IMPLEMENTED_INTERFACES
                )
            );
            let at = u32::from(e.mem.u16(interfaces + 0x12)).wrapping_add(top);
            let count = e.mem.u32(at);
            e.mem.set_u32(at, count.wrapping_add(1));
        }
        e.mem.set_u32(top.wrapping_add(offset), 0);
        let mut index = 0i32;
        if typed_call!(
            FAMILY,
            0x00d4_6f70,
            crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(class))
        ) > 0
        {
            loop {
                let member = typed_call!(
                    FAMILY,
                    0x00d4_6f80,
                    crate::havok::reflection::hk_class_get_declared_member(
                        e,
                        Ptr::new(class),
                        index
                    )
                );
                if e.mem.u32(member + 4) != 0 {
                    let member_class = typed_call!(
                        FAMILY,
                        0x00d8_6910,
                        crate::havok::fields::hk_class_member_get_struct_class(e, Ptr::new(member))
                    );
                    visit_update_class_version1_inplace(e, member_class, map);
                }
                index = index.wrapping_add(1);
                if index
                    >= typed_call!(
                        FAMILY,
                        0x00d4_6f70,
                        crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(class))
                    )
                {
                    break;
                }
            }
        }
        if typed_call!(
            FAMILY,
            0x00d4_6d60,
            crate::havok::fields::hk_class_get_parent_ov2(e, Ptr::new(class))
        ) == 0
        {
            return;
        }
        class = typed_call!(
            FAMILY,
            0x00d4_6d60,
            crate::havok::fields::hk_class_get_parent_ov2(e, Ptr::new(class))
        );
        bits = e.call(MAP_GET_WITH_DEFAULT, &args![map, class, 0u32]).u32();
    }
}

// Typed from 00e04cc0
pub fn update_constraint_instance300(e: &mut Engine, class: u32, map: u32) {
    let bits = e.call(MAP_GET_WITH_DEFAULT, &args![map, class, 0u32]).u32();
    if bits & 4 != 0 {
        return;
    }
    map_insert(e, map, class, bits | 4);
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
    );
    if typed_call!(
        FAMILY,
        0x00cb_0fa0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
            e,
            Ptr::new(name),
            Ptr::new(NAME_CONSTRAINT_INSTANCE)
        )
    ) != 0
    {
        return;
    }
    let member = typed_call!(
        FAMILY,
        0x00d4_6f80,
        crate::havok::reflection::hk_class_get_declared_member(e, Ptr::new(class), 2i32)
    );
    let described = typed_call!(
        FAMILY,
        0x00d4_6f20,
        crate::havok::reflection::hk_class_get_member(e, Ptr::new(MEMBER_RECORD_CLASS), 4i32)
    );
    let offset = u32::from(e.mem.u16(described + 0x12));
    e.mem.set_u8(offset.wrapping_add(member), 0x19);
}
