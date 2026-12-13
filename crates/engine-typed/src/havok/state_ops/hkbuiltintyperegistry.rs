use engine_core::prelude::*;
const CLASS_NAME_REGISTRY: u32 = 0x0126_9b14;
const VTABLE_CLASS_REGISTRY: u32 = 0x0126_9b10;
// Typed from 00d47a10
pub fn hk_default_builtin_type_registry_get_class_name_registry(e: &mut Engine) -> u32 {
    e.mem.u32(CLASS_NAME_REGISTRY)
}

// Typed from 00d47a20
pub fn hk_default_builtin_type_registry_get_vtable_class_registry(e: &mut Engine) -> u32 {
    e.mem.u32(VTABLE_CLASS_REGISTRY)
}
