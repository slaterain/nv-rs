use engine_core::prelude::*;
const STACK_TRACER_OBJECT: u32 = 0x0126_9a90;
// Typed from 00da2bc0
pub fn hk_stack_tracer_create(e: &mut Engine) -> Ptr {
    e.call(0x00da_2b90, &args![STACK_TRACER_OBJECT]).ptr::<()>()
}
