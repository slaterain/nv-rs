use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d9a480
pub fn the_two_fraction_getters_around_the_dispatcher(e: &mut Engine, this: Ptr, arg: u32) -> f32 {
    let word = e.mem.u32(arg + 0xc);
    typed_call!(FAMILY,0x00d9_a410, crate::havok::dispatch_ops::support_97_the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction::the_dispatching_callback_calls_the_function_the_table_picks(e, Ptr::<()>::new(this.addr().wrapping_sub(4)), word));
    let holder = e.mem.u32(this.addr() + 0xc);
    f32::from_bits(x87_quiet_bits(e.mem.u32(holder + 4)))
}

// Typed from 00d9a4a0
pub fn the_two_fraction_getters_around_the_dispatcher_ov2(
    e: &mut Engine,
    this: Ptr,
    arg: u32,
) -> f32 {
    let word = e.mem.u32(arg + 0x20);
    typed_call!(FAMILY,0x00d9_a410, crate::havok::dispatch_ops::support_97_the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction::the_dispatching_callback_calls_the_function_the_table_picks(e, this, word));
    let holder = e.mem.u32(this.addr() + 0x10);
    f32::from_bits(x87_quiet_bits(e.mem.u32(holder + 4)))
}
