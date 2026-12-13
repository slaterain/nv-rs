use engine_core::prelude::*;
const MEMORY_SYSTEM_INSTANCE: u32 = 0x0126_8418;
// Typed from 00cbbfb0
pub fn the_instance_setter_stores_its_argument_in_the_global(e: &mut Engine, instance: u32) {
    e.set_global(MEMORY_SYSTEM_INSTANCE, instance);
}

// Typed from 00cbbfc0
pub fn hk_memory_system_get_instance(e: &mut Engine) -> u32 {
    e.global::<u32>(MEMORY_SYSTEM_INSTANCE)
}
