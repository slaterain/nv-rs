use super::layouts::{HkDataClassNative, HkDataWorldNative};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEMORY_SET: u32 = 0x00cb_1280;
const REGISTRY_SINGLETON: u32 = 0x0126_8b08;
fn allocate(e: &mut Engine, size: u32) -> u32 {
    let allocator = router_allocator(e);
    e.vcall(allocator, 4, &args![size]).u32()
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00dbb4f0
pub fn hk_data_world_native_wrap_object(
    e: &mut Engine,
    this: Ptr<HkDataWorldNative>,
    object: u32,
    class: u32,
) -> u32 {
    e.with_stack(8, |e, pair| {
        e.mem.set_u32(pair.addr(), object);
        e.mem.set_u32(pair.addr() + 4, class);
        typed_call!(
            FAMILY,
            0x00db_b260,
            crate::havok::dispatch_ops::hkdataobjectnative::hk_native_data_object_impl_create(
                e,
                this.cast(),
                pair.addr()
            )
        )
    })
}

// Typed from 00dbb680
pub fn hk_data_world_native_new_object(
    e: &mut Engine,
    this: Ptr<HkDataWorldNative>,
    class: Ptr,
) -> u32 {
    let registry = e.get(this, HkDataWorldNative::class_registry).addr();
    let registry_vtable = e.mem.u32(registry);
    let name = typed_call!(
        FAMILY,
        0x00db_a680,
        crate::havok::hkdataobject_a::hk_data_class_get_name(e, class)
    );
    let lookup = e.mem.u32(registry_vtable + 0x10);
    let hk_class = e.call(lookup, &args![registry, name]).u32();
    let size = typed_call!(
        FAMILY,
        0x00d4_70d0,
        crate::havok::fields::hk_class_get_object_size(e, Ptr::new(hk_class))
    ) as u32;
    let block = allocate(e, size);
    e.with_stack(8, |e, pair| {
        e.mem.set_u32(pair.addr(), block);
        e.mem.set_u32(pair.addr() + 4, hk_class);
        if block != 0 {
            let size = typed_call!(
                FAMILY,
                0x00d4_70d0,
                crate::havok::fields::hk_class_get_object_size(e, Ptr::new(hk_class))
            ) as u32;
            e.call(MEMORY_SET, &args![block, 0u32, size]);
            let singleton = e.mem.u32(REGISTRY_SINGLETON);
            let type_registry = e.vcall(singleton, 0xc, &args![]).u32();
            let registry_vtable = e.mem.u32(type_registry);
            let name = typed_call!(
                FAMILY,
                0x00db_a680,
                crate::havok::hkdataobject_a::hk_data_class_get_name(e, class)
            );
            let entry_lookup = e.mem.u32(registry_vtable + 0x1c);
            let entry = e.call(entry_lookup, &args![type_registry, name]).u32();
            if entry != 0 {
                let finish = e.mem.u32(entry + 4);
                if finish != 0 {
                    e.call(finish, &args![block, 0u32]);
                }
            }
        }
        typed_call!(
            FAMILY,
            0x00db_b260,
            crate::havok::dispatch_ops::hkdataobjectnative::hk_native_data_object_impl_create(
                e,
                this.cast(),
                pair.addr()
            )
        )
    })
}

// Typed from 00dbbfa0
pub fn hk_data_class_native_get_declared_member_info(
    e: &mut Engine,
    this: Ptr<HkDataClassNative>,
    index: u32,
    out: u32,
) -> u32 {
    let class = e.get(this, HkDataClassNative::class).addr();
    let member = typed_call!(
        FAMILY,
        0x00d4_6f80,
        crate::havok::reflection::hk_class_get_declared_member(e, Ptr::new(class), index as i32)
    );
    typed_call!(
        FAMILY,
        0x00db_be80,
        crate::havok::dispatch_ops::hkdataobjectnative::hk_data_class_native_fill_member_info(
            e,
            this.cast(),
            member,
            out
        )
    )
}
