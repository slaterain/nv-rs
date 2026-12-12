use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CHUNK_KIND_NORMAL: u32 = 1;
const SLOT_ADD_CHUNK: u32 = 0x14;
const CHUNK_KIND_BLOCK: u32 = 3;
fn allocated_size(e: &mut Engine, ptr: u32, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 0x2c, &args![ptr, size]).u32()
}
const MEMBER_STRUCT: u8 = 0x19;
// Typed from 00cf5fe0
pub fn hk_statistics_collector_util_add_cstring(
    e: &mut Engine,
    member: u32,
    string: u32,
    collector: u32,
) {
    if string == 0 {
        return;
    }
    let length = (typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(string))
    ) as u32)
        .wrapping_add(1);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let allocated = e.vcall(allocator, 0x2c, &args![string, length]).u32();
    let name = e.mem.u32(member);
    e.vcall(
        collector,
        SLOT_ADD_CHUNK,
        &args![CHUNK_KIND_NORMAL, name, string, length, allocated],
    );
}

// Typed from 00cf6080
pub fn hk_statistics_collector_util_add_array_data(
    e: &mut Engine,
    name: u32,
    data: u32,
    size: i32,
    capacity: i32,
    element_size: i32,
    collector: u32,
) {
    let bytes = capacity.wrapping_mul(element_size);
    let allocated = allocated_size(e, data, bytes as u32);
    let used = size.wrapping_mul(element_size);
    e.vcall(
        collector,
        SLOT_ADD_CHUNK,
        &args![CHUNK_KIND_BLOCK, name, data, used, allocated],
    );
}

// Typed from 00cf61c0
pub fn hk_statistics_collector_util_get_array_element_size(e: &mut Engine, member: u32) -> i32 {
    let item_type = e.mem.u8(member + 0xd);
    if item_type == 0 {
        return -1;
    }
    let properties = typed_call!(
        FAMILY,
        0x00d8_68a0,
        crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_class_member_type_properties(
            e,
            u32::from(item_type)
        )
    );
    let size = e.mem.i16(properties + 8);
    if size > 0 {
        return i32::from(size);
    }
    if e.mem.u8(properties) == MEMBER_STRUCT {
        let class = typed_call!(
            FAMILY,
            0x00d8_6910,
            crate::havok::fields::hk_class_member_get_struct_class(e, Ptr::new(member))
        );
        return typed_call!(
            FAMILY,
            0x00d4_70d0,
            crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
        );
    }
    -1
}
