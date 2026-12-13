use super::layouts::{HkDataArrayNative, HkDataObjectNative};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn with_member_accessor<R>(
    e: &mut Engine,
    owner: u32,
    name: u32,
    f: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    e.with_stack(8, |e, accessor| {
        typed_call!(
            FAMILY,
            0x00d8_71a0,
            crate::havok::member_access::construct_ov2(e, accessor, Ptr::new(owner + 0xc), name)
        );
        f(e, accessor.addr())
    })
}
fn allocate(e: &mut Engine, size: u32) -> u32 {
    let allocator = router_allocator(e);
    e.vcall(allocator, 4, &args![size]).u32()
}
fn element_address(e: &Engine, this: Ptr<HkDataArrayNative>, index: u32) -> u32 {
    let stride = e.get(this, HkDataArrayNative::stride);
    let data = e.get(this, HkDataArrayNative::data).addr();
    stride.wrapping_mul(index).wrapping_add(data)
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00dbbab0
pub fn hk_data_object_native_access_by_name(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    out: Ptr,
    name: u32,
) -> Ptr {
    with_member_accessor(e, this.addr(), name, |_, _| {});
    e.mem.set_u32(out.addr() + 4, name);
    e.mem.set_u32(out.addr(), this.addr());
    out
}

// Typed from 00dbbae0
pub fn hk_data_object_native_has_member(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    name: u32,
) -> bool {
    with_member_accessor(e, this.addr(), name, |e, accessor| {
        e.with_stack(4, |e, flag| {
            let flag = typed_call!(
                FAMILY,
                0x00d8_71e0,
                crate::havok::member_access::is_ok(e, Ptr::new(accessor), flag)
            );
            e.mem.u8(flag) != 0
        })
    })
}

// Typed from 00dbbb60
pub fn hk_data_object_native_as_vec(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    name: u32,
    _unused_2: u32,
) -> u32 {
    with_member_accessor(e, this.addr(), name, |e, accessor| {
        typed_call!(
            FAMILY,
            0x00d8_7200,
            crate::havok::member_access::get_address(e, Ptr::new(accessor))
        )
    })
}

// Typed from 00dbbd90
pub fn hk_data_array_native_as_array(
    e: &mut Engine,
    this: Ptr<HkDataArrayNative>,
    index: u32,
) -> Ptr<HkDataArrayNative> {
    let element = element_address(e, this, index);
    let tuple_size = e.get(this, HkDataArrayNative::tuple_size);
    let world = e.get(this, HkDataArrayNative::world);
    if tuple_size != 0 {
        let member_type = e.get(this, HkDataArrayNative::member_type);
        let properties = typed_call!(FAMILY,0x00d8_68a0, crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_class_member_type_properties(e, member_type));
        let size = i32::from(e.mem.i16(properties + 8)) as u32;
        let array = allocate(e, 0x2c);
        e.mem.set_u16(array + 4, 0x2c);
        let member_type = e.get(this, HkDataArrayNative::member_type);
        let class = e.get(this, HkDataArrayNative::class);
        e.call(
            0x00db_bb90,
            &args![
                array,
                world,
                element,
                tuple_size,
                size,
                member_type,
                class,
                0,
            ],
        )
        .ptr::<HkDataArrayNative>()
    } else {
        let array = allocate(e, 0x2c);
        e.mem.set_u16(array + 4, 0x2c);
        let data = e.mem.u32(element);
        let count = e.mem.u32(element + 4);
        e.call(
            0x00db_bb90,
            &args![array, world, data, count, 0, 0, Ptr::<()>::NULL, 0,],
        )
        .ptr::<HkDataArrayNative>()
    }
}

// Typed from 00dbc0c0
pub fn hk_data_array_native_swizzle_object_member(
    e: &mut Engine,
    this: Ptr<HkDataArrayNative>,
    name: u32,
) -> Ptr<HkDataArrayNative> {
    let class = e.get(this, HkDataArrayNative::class).addr();
    let member = typed_call!(
        FAMILY,
        0x00d4_6fe0,
        crate::havok::reflection::hk_class_get_member_by_name(e, Ptr::new(class), name)
    );
    let offset = u32::from(e.mem.u16(member + 0x12));
    let member_type = e.mem.u8(member + 0xc);
    let data = offset.wrapping_add(e.get(this, HkDataArrayNative::data).addr());
    let element_type = if member_type == 0x18 || member_type == 0x1f {
        u32::from(e.mem.u8(member + 0xd))
    } else {
        u32::from(member_type)
    };
    let array = allocate(e, 0x2c);
    e.mem.set_u16(array + 4, 0x2c);
    let tuple_size = typed_call!(
        FAMILY,
        0x00d8_6940,
        crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(
            e,
            Ptr::new(member)
        )
    ) as u32;
    let member_class = typed_call!(
        FAMILY,
        0x00d8_6920,
        crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
    );
    let world = e.get(this, HkDataArrayNative::world);
    let count = e.get(this, HkDataArrayNative::count);
    let stride = e.get(this, HkDataArrayNative::stride);
    e.call(
        0x00db_bb90,
        &args![
            array,
            world,
            data,
            count,
            stride,
            element_type,
            member_class,
            tuple_size,
        ],
    )
    .ptr::<HkDataArrayNative>()
}
