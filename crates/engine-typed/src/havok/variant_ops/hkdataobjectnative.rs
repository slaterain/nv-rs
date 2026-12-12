use super::layouts::{HkDataArrayNative, HkDataObjectNative};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn element_address(e: &Engine, this: Ptr<HkDataArrayNative>, index: u32) -> u32 {
    let stride = e.get(this, HkDataArrayNative::stride);
    let data = e.get(this, HkDataArrayNative::data).addr();
    stride.wrapping_mul(index).wrapping_add(data)
}
fn new_object_array(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    data: u32,
    count: u32,
    stride: u32,
    member_type: u32,
    class: u32,
) -> Ptr<HkDataArrayNative> {
    let array = allocate(e, 0x2c);
    e.mem.set_u16(array + 4, 0x2c);
    let world = e.get(this, HkDataObjectNative::world);
    e.call(
        0x00db_bb90,
        &args![array, world, data, count, stride, member_type, class, 0,],
    )
    .ptr::<HkDataArrayNative>()
}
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
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00dbc000
pub fn hk_data_array_native_as_object(
    e: &mut Engine,
    this: Ptr<HkDataArrayNative>,
    index: u32,
) -> u32 {
    let world = e.get(this, HkDataArrayNative::world);
    let member_type = e.get(this, HkDataArrayNative::member_type);
    let (object, class) = match member_type {
        0x14 => {
            let name_registry = e.mem.u32(world.addr() + 8);
            let instance_registry = e.mem.u32(world.addr() + 0xc);
            let class = e.get(this, HkDataArrayNative::class).addr();
            let address = element_address(e, this, index);
            let object = e.mem.u32(address);
            let found = typed_call!(
                FAMILY,
                0x00db_b140,
                crate::havok::dispatch_ops::hkdataobjectnative::get_variant_with_most_derived_class(
                    e,
                    object,
                    class,
                    instance_registry,
                    name_registry
                )
            );
            (
                u32::from_le_bytes((found).to_le_bytes()[..4].try_into().unwrap()),
                (found >> 32) as u32,
            )
        }
        0x19 => {
            let name_registry = e.mem.u32(world.addr() + 8);
            let instance_registry = e.mem.u32(world.addr() + 0xc);
            let class = e.get(this, HkDataArrayNative::class).addr();
            let object = element_address(e, this, index);
            let found = typed_call!(
                FAMILY,
                0x00db_b140,
                crate::havok::dispatch_ops::hkdataobjectnative::get_variant_with_most_derived_class(
                    e,
                    object,
                    class,
                    instance_registry,
                    name_registry
                )
            );
            (
                u32::from_le_bytes((found).to_le_bytes()[..4].try_into().unwrap()),
                (found >> 32) as u32,
            )
        }
        0x1c => {
            let address = element_address(e, this, index);
            (e.mem.u32(address), e.mem.u32(address + 4))
        }
        _ => return 0,
    };
    if object == 0 || class == 0 {
        return 0;
    }
    e.with_stack(8, |e, pair| {
        e.mem.set_u32(pair.addr(), object);
        e.mem.set_u32(pair.addr() + 4, class);
        typed_call!(
            FAMILY,
            0x00db_b260,
            crate::havok::dispatch_ops::hkdataobjectnative::hk_native_data_object_impl_create(
                e,
                world.cast(),
                pair.addr()
            )
        )
    })
}

// Typed from 00dbc150
pub fn hk_data_object_native_as_array(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    name: u32,
) -> Ptr<HkDataArrayNative> {
    with_member_accessor(e, this.addr(), name, |e, accessor| {
        let member = typed_call!(
            FAMILY,
            0x00d8_7370,
            crate::havok::fields::hk_class_member_accessor_get_class_member(e, Ptr::new(accessor))
        );
        let member_type = e.mem.u8(member + 0xc);
        let (data, count, stride, element_type, class) = match member_type {
            1..=0x12 | 0x14 | 0x19 | 0x1e | 0x20 => {
                let data = typed_call!(
                    FAMILY,
                    0x00d8_7200,
                    crate::havok::member_access::get_address(e, Ptr::new(accessor))
                );
                let again = typed_call!(
                    FAMILY,
                    0x00d8_7370,
                    crate::havok::fields::hk_class_member_accessor_get_class_member(
                        e,
                        Ptr::new(accessor)
                    )
                );
                let count = typed_call!(FAMILY,0x00d8_6940, crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(e, Ptr::new(again))) as u32;
                let member_type = u32::from(e.mem.u8(member + 0xc));
                let class = typed_call!(
                    FAMILY,
                    0x00d8_6920,
                    crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
                );
                let stride = if member_type == 0x19 {
                    typed_call!(
                        FAMILY,
                        0x00d4_70d0,
                        crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
                    ) as u32
                } else {
                    let properties = typed_call!(FAMILY,0x00d8_68a0, crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_class_member_type_properties(e, member_type));
                    i32::from(e.mem.i16(properties + 8)) as u32
                };
                (data, count, stride, member_type, class)
            }
            0x16 | 0x1a => {
                let header = typed_call!(
                    FAMILY,
                    0x00d8_7200,
                    crate::havok::member_access::get_address(e, Ptr::new(accessor))
                );
                let data = e.mem.u32(header);
                let count = e.mem.u32(header + 4);
                let class = typed_call!(
                    FAMILY,
                    0x00d8_6920,
                    crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
                );
                let subtype = u32::from(e.mem.u8(member + 0xd));
                let properties = typed_call!(FAMILY,0x00d8_68a0, crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_class_member_type_properties(e, subtype));
                let size = i32::from(e.mem.i16(properties + 8)) as u32;
                if subtype == 0 {
                    return new_object_array(e, this, 0, 0, 0, 0, 0);
                }
                let stride = if size == 0xffff_ffff {
                    typed_call!(
                        FAMILY,
                        0x00d4_70d0,
                        crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
                    ) as u32
                } else {
                    size
                };
                (data, count, stride, subtype, class)
            }
            0x1b => {
                let header = typed_call!(
                    FAMILY,
                    0x00d8_7200,
                    crate::havok::member_access::get_address(e, Ptr::new(accessor))
                );
                let count = e.mem.u32(header + 8);
                let data = e.mem.u32(header + 4);
                let header = typed_call!(
                    FAMILY,
                    0x00d8_7200,
                    crate::havok::member_access::get_address(e, Ptr::new(accessor))
                );
                let class = e.mem.u32(header);
                if class != 0 {
                    let stride = typed_call!(
                        FAMILY,
                        0x00d4_70d0,
                        crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
                    ) as u32;
                    (data, count, stride, 0x19, class)
                } else {
                    (data, count, 0, 0, class)
                }
            }
            _ => (0, 0, 0, 0, 0),
        };
        new_object_array(e, this, data, count, stride, element_type, class)
    })
}

// Typed from 00dbc4d0
pub fn hk_data_object_native_as_object(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    name: u32,
) -> u32 {
    with_member_accessor(e, this.addr(), name, |e, accessor| {
        let member = typed_call!(
            FAMILY,
            0x00d8_7370,
            crate::havok::fields::hk_class_member_accessor_get_class_member(e, Ptr::new(accessor))
        );
        let member_type = e.mem.u8(member + 0xc);
        let world = e.get(this, HkDataObjectNative::world);
        let (object, class) = match member_type {
            0x14 => {
                let name_registry = e.mem.u32(world.addr() + 8);
                let instance_registry = e.mem.u32(world.addr() + 0xc);
                let pointer = typed_call!(
                    FAMILY,
                    0x00d8_7210,
                    crate::havok::member_access::as_pointer(e, Ptr::new(accessor), 0i32)
                );
                let class = typed_call!(
                    FAMILY,
                    0x00d8_6920,
                    crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
                );
                let object = e.mem.u32(pointer);
                let found = typed_call!(FAMILY,0x00db_b140, crate::havok::dispatch_ops::hkdataobjectnative::get_variant_with_most_derived_class(e, object, class, instance_registry, name_registry))
                    ;
                (
                    u32::from_le_bytes((found).to_le_bytes()[..4].try_into().unwrap()),
                    (found >> 32) as u32,
                )
            }
            0x19 => {
                let name_registry = e.mem.u32(world.addr() + 8);
                let instance_registry = e.mem.u32(world.addr() + 0xc);
                let object = typed_call!(
                    FAMILY,
                    0x00d8_7200,
                    crate::havok::member_access::get_address(e, Ptr::new(accessor))
                );
                let class = typed_call!(
                    FAMILY,
                    0x00d8_6920,
                    crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
                );
                let found = typed_call!(FAMILY,0x00db_b140, crate::havok::dispatch_ops::hkdataobjectnative::get_variant_with_most_derived_class(e, object, class, instance_registry, name_registry))
                    ;
                (
                    u32::from_le_bytes((found).to_le_bytes()[..4].try_into().unwrap()),
                    (found >> 32) as u32,
                )
            }
            0x1c => {
                let variant = typed_call!(
                    FAMILY,
                    0x00d8_7360,
                    crate::havok::member_access::as_variant(e, Ptr::new(accessor), 0i32)
                );
                (e.mem.u32(variant), e.mem.u32(variant + 4))
            }
            _ => return 0,
        };
        if object == 0 || class == 0 {
            return 0;
        }
        e.with_stack(8, |e, pair| {
            e.mem.set_u32(pair.addr(), object);
            e.mem.set_u32(pair.addr() + 4, class);
            typed_call!(
                FAMILY,
                0x00db_b260,
                crate::havok::dispatch_ops::hkdataobjectnative::hk_native_data_object_impl_create(
                    e,
                    world.cast(),
                    pair.addr()
                )
            )
        })
    })
}
