use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE_DEFAULT_REGISTRY: u32 = 0x010c_f78c;
const CLASS_NAME_REGISTRY: u32 = 0x0126_9b14;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
const TYPE_INFO_REGISTRY: u32 = 0x0126_9b18;
const VTABLE_CLASS_NAMES: u32 = 0x010c_f804;
const VTABLE_CLASS_NAMES_AUX: u32 = 0x010c_f830;
const VTABLE_CLASS_NAMES_FIRST: u32 = 0x010c_f7d4;
const VTABLE_CLASS_REGISTRY: u32 = 0x0126_9b10;
const VTABLE_TYPE_INFOS: u32 = 0x010c_f7b0;
const VTABLE_VTABLE_CLASSES: u32 = 0x010c_f844;
fn replace_registry(e: &mut Engine, global: u32, registry: u32) {
    let old = e.mem.u32(global);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.mem.set_u32(global, registry);
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const REMOVE_REFERENCE: u32 = 0x00c9_03b0;
// Typed from 00d478c0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), VTABLE_DEFAULT_REGISTRY);
    typed_call!(
        FAMILY,
        0x00d4_7860,
        crate::havok::dispatch_ops::hkbuiltintyperegistry::hk_default_builtin_type_registry_init(e)
    );
    this
}

// Typed from 00d47d70
pub fn hk_default_builtin_type_registry_reinitialize(e: &mut Engine, this: Ptr) {
    let ignored = this.addr() & 0xffff_ff00;

    let allocator = router_allocator(e);
    let names = e.vcall(allocator, 4, &args![0x20u32]).u32();
    e.mem.set_u16(names + 6, 1);
    e.mem.set_u16(names + 4, 0x20);
    e.mem.set_u32(names, VTABLE_CLASS_NAMES_FIRST);
    e.mem.set_u32(names + 8, VTABLE_CLASS_NAMES_AUX);
    e.call(STRING_MAP_CONSTRUCT, &args![names + 0xc, ignored]);
    e.mem.set_u32(names, VTABLE_CLASS_NAMES);
    replace_registry(e, CLASS_NAME_REGISTRY, names);

    let allocator = router_allocator(e);
    let type_infos = e.vcall(allocator, 4, &args![0x1cu32]).u32();
    e.mem.set_u16(type_infos + 6, 1);
    e.mem.set_u16(type_infos + 4, 0x1c);
    e.mem.set_u32(type_infos, VTABLE_TYPE_INFOS);
    e.call(STRING_MAP_CONSTRUCT, &args![type_infos + 8, ignored]);
    e.mem.set_u32(type_infos + 0x18, 1);
    replace_registry(e, TYPE_INFO_REGISTRY, type_infos);

    let allocator = router_allocator(e);
    let vtable_classes = e.vcall(allocator, 4, &args![0x14u32]).u32();
    e.mem.set_u16(vtable_classes + 4, 0x14);
    e.mem.set_u16(vtable_classes + 6, 1);
    e.mem.set_u32(vtable_classes, VTABLE_VTABLE_CLASSES);
    let map = vtable_classes + 8;
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
    let allocator = router_allocator(e);
    e.call(MAP_RESERVE, &args![map, allocator, 0u32]);
    replace_registry(e, VTABLE_CLASS_REGISTRY, vtable_classes);

    typed_call!(
        FAMILY,
        0x00d4_7860,
        crate::havok::dispatch_ops::hkbuiltintyperegistry::hk_default_builtin_type_registry_init(e)
    );
}
